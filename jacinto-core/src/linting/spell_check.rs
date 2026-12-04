use std::num::NonZero;

use lru::LruCache;
use smallvec::ToSmallVec;

use super::Suggestion;
use super::{Lint, LintKind, Linter};
use crate::document::Document;
use crate::spell::{Dictionary, suggest_correct_spelling};
use crate::{CharString, CharStringExt, Dialect, Language, TokenStringExt};

pub struct SpellCheck<T>
where
    T: Dictionary,
{
    dictionary: T,
    suggestion_cache: LruCache<CharString, Vec<CharString>>,
    dialect: Dialect,
}

impl<T: Dictionary> SpellCheck<T> {
    pub fn new(dictionary: T, dialect: Dialect) -> Self {
        Self {
            dictionary,
            suggestion_cache: LruCache::new(NonZero::new(10000).unwrap()),
            dialect,
        }
    }

    const MAX_SUGGESTIONS: usize = 3;

    fn suggest_correct_spelling(&mut self, word: &[char]) -> Vec<CharString> {
        if let Some(hit) = self.suggestion_cache.get(word) {
            hit.clone()
        } else {
            let suggestions = self.uncached_suggest_correct_spelling(word);
            self.suggestion_cache.put(word.into(), suggestions.clone());
            suggestions
        }
    }
    fn uncached_suggest_correct_spelling(&self, word: &[char]) -> Vec<CharString> {
        // Back off until we find a match.
        for dist in 2..5 {
            let suggestions: Vec<CharString> =
                suggest_correct_spelling(word, 200, dist, &self.dictionary)
                    .into_iter()
                    .filter(|v| {
                        // Ignore entries outside the configured dialect
                        self.dictionary
                            .get_word_metadata(v)
                            .unwrap()
                            .dialects
                            .is_dialect_enabled(self.dialect)
                    })
                    .map(|v| v.to_smallvec())
                    .take(Self::MAX_SUGGESTIONS)
                    .collect();

            if !suggestions.is_empty() {
                return suggestions;
            }
        }

        // no suggestions found
        Vec::new()
    }
}

/// Return whether `word` is a plausible Spanish plural whose singular is known.
///
/// This is deliberately conservative: it only checks common plural endings and
/// requires the singular to already exist in the dictionary.
fn is_known_spanish_plural(word: &[char], dictionary: &impl Dictionary) -> bool {
    let lower = word.to_lower();
    let lower = lower.as_ref();

    if lower.last() != Some(&'s') || lower.len() < 2 {
        return false;
    }

    let without_s = &lower[..lower.len() - 1];
    if dictionary.contains_exact_word(without_s) {
        return true;
    }

    if lower.len() >= 3 && lower[lower.len() - 2..].eq_str("es") {
        let without_es = &lower[..lower.len() - 2];
        if !without_es.is_empty() && dictionary.contains_exact_word(without_es) {
            return true;
        }

        if lower.len() >= 4 && lower[lower.len() - 3..].eq_str("ces") {
            let mut singular = lower[..lower.len() - 3].to_vec();
            singular.push('z');
            if dictionary.contains_exact_word(&singular) {
                return true;
            }
        }
    }

    false
}

impl<T: Dictionary> Linter for SpellCheck<T> {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();

        for word in document.iter_words() {
            let word_chars = document.get_span_content(&word.span);

            // Ordinal marks `º` and `ª` are valid even though they are not
            // standalone dictionary words.
            if word_chars == ['º'] || word_chars == ['ª'] {
                continue;
            }

            if let Some(metadata) = word.kind.as_word().unwrap()
                && metadata.dialects.is_dialect_enabled(self.dialect)
                && (self.dictionary.contains_exact_word(word_chars)
                    || self.dictionary.contains_exact_word(&word_chars.to_lower()))
            {
                continue;
            };

            // Spanish nouns, adjectives, and determiners commonly inflect for plural.
            // Accept a plural when its singular is in the dictionary, rather than
            // expanding every plural form into the curated word list.
            if self.dialect.language() == Language::Spanish
                && is_known_spanish_plural(word_chars, &self.dictionary)
            {
                continue;
            }

            let mut possibilities = self.suggest_correct_spelling(word_chars);

            // If the misspelled word is capitalized, capitalize the results too.
            if let Some(mis_f) = word_chars.first()
                && mis_f.is_uppercase()
            {
                for sug_f in possibilities.iter_mut().filter_map(|w| {
                    // Skip words that have uppercase chars in any position except the first.
                    // (For words with specific capitalization, like 'macOS')
                    w.iter()
                        .skip(1)
                        .all(|c| !c.is_uppercase())
                        .then_some(w.first_mut())
                        .flatten()
                }) {
                    *sug_f = sug_f.to_uppercase().next().unwrap();
                }
            }

            let suggestions: Vec<_> = possibilities
                .iter()
                .map(|sug| Suggestion::ReplaceWith(sug.to_vec()))
                .collect();

            // If there's only one suggestion, save the user a step in the GUI
            let message = if suggestions.len() == 1 {
                format!(
                    "Did you mean `{}`?",
                    possibilities.first().unwrap().iter().collect::<String>()
                )
            } else {
                format!(
                    "Did you mean to spell `{}` this way?",
                    document.get_span_content_str(&word.span)
                )
            };

            lints.push(Lint {
                span: word.span,
                lint_kind: LintKind::Spelling,
                suggestions,
                message,
                priority: 63,
            })
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Looks and provides corrections for misspelled words."
    }
}

#[cfg(test)]
mod tests {
    use super::SpellCheck;
    use crate::Dialect;
    use crate::linting::tests::{assert_lint_count, assert_no_lints, assert_suggestion_result};
    use crate::spell::FstDictionary;

    fn spanish() -> SpellCheck<std::sync::Arc<FstDictionary>> {
        SpellCheck::new(FstDictionary::curated(), Dialect::Spain)
    }

    #[test]
    fn accepts_known_word() {
        assert_no_lints("hola", spanish());
    }

    #[test]
    fn accepts_accented_word() {
        assert_no_lints("español", spanish());
    }

    #[test]
    fn accepts_sentence() {
        assert_no_lints("Esto es una prueba.", spanish());
    }

    #[test]
    fn accepts_question() {
        assert_no_lints("¿Qué es esto?", spanish());
    }

    #[test]
    fn accepts_plural_s() {
        assert_no_lints("manzanas", spanish());
    }

    #[test]
    fn accepts_plural_es() {
        assert_no_lints("ciudades", spanish());
    }

    #[test]
    fn accepts_plural_ces() {
        assert_no_lints("lápices", spanish());
    }

    #[test]
    fn accepts_common_verb() {
        assert_no_lints("comemos", spanish());
    }

    #[test]
    fn accepts_infinitive() {
        assert_no_lints("hablar", spanish());
    }

    #[test]
    fn accepts_uppercase() {
        assert_no_lints("Hola", spanish());
    }

    #[test]
    fn flags_misspelling() {
        assert_lint_count("pruebba", spanish(), 1);
    }

    #[test]
    fn flags_unknown_word() {
        assert_lint_count("xyzzy", spanish(), 1);
    }

    #[test]
    fn flags_double_letter() {
        assert_lint_count("La pruebba es grave.", spanish(), 1);
    }

    #[test]
    fn suggests_word_with_extra_letter() {
        assert_suggestion_result("Una pruebba.", spanish(), "Una prueba.");
    }
}
