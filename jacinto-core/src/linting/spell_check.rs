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
        for dist in 1..5 {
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

    /// Whether the dictionary has a correction within a single edit.
    ///
    /// Absence of a near correction means the word is more likely a proper
    /// name, a loanword, a technical term or a regionalism than a typo, so it
    /// should not be reported.
    fn has_near_correction(&self, word: &[char]) -> bool {
        self.dictionary
            .fuzzy_match(word, 1, 64)
            .into_iter()
            .any(|matched| matched.metadata.dialects.is_dialect_enabled(self.dialect))
    }
}

impl<T: Dictionary> Linter for SpellCheck<T> {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();

        let source = document.get_source();
        for sentence in document.iter_sentences() {
            if self.dialect.language() == Language::Spanish
                && (!crate::zones::is_prose(sentence, source)
                    || crate::zones::mentions_foreign_language(sentence, source))
            {
                continue;
            }
            let name_spans = crate::names::strong_name_char_spans(sentence, source);
            let words: Vec<&crate::Token> = sentence.iter_words().collect();
            for (index, word) in words.iter().enumerate() {
                if name_spans.iter().any(|span| span.overlaps_with(word.span)) {
                    continue;
                }
                let word_chars = document.get_span_content(&word.span);
                if crate::zones::is_abbreviation(word, source)
                    || crate::zones::is_symbol_like(word, source)
                    || crate::zones::has_non_spanish_letters(word, source)
                    || crate::zones::is_word_artifact(word, source)
                    || word_chars.contains(&'/')
                    || word_chars.iter().any(|c| c.is_ascii_digit())
                {
                    continue;
                }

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

                if self.dialect.language() == Language::Spanish {
                    // Capitalized unknown words are treated as proper names.
                    // Spanish names are an open class and suppressing them is
                    // preferable to flagging `Galatea`, `Villena` or `Chiapas`.
                    if word_chars.first().is_some_and(|c| c.is_uppercase()) {
                        continue;
                    }
                    // Short unknown tokens are notation, abbreviations or
                    // phonetic fragments, not reviewable prose words.
                    if word_chars.len() <= 3 {
                        continue;
                    }
                    if word_chars.contains(&'\'')
                        || crate::zones::inside_quotation_or_parenthesis(sentence, source, word)
                        || crate::zones::is_hyphen_chain_member(word, source)
                        || crate::zones::is_marked_form(word, source)
                        || crate::zones::is_in_domain(word, source)
                    {
                        continue;
                    }

                    // Lowercase parts of a binomial or personal name, such as
                    // `Vitis vinifera` or `Ahura Mazda`.
                    let adjacent_name = |offset: isize| -> bool {
                        let Some(other_index) = index.checked_add_signed(offset) else {
                            return false;
                        };
                        let Some(other) = words.get(other_index) else {
                            return false;
                        };
                        let other_chars = other.get_ch(source);
                        let other_is_sentence_initial = offset == -1 && other_index == 0;
                        other_chars.first().is_some_and(|c| c.is_uppercase())
                            && !self.dictionary.contains_exact_word(other_chars)
                            && !self.dictionary.contains_exact_word(&other_chars.to_lower())
                            && !(other_is_sentence_initial && self.has_near_correction(other_chars))
                    };
                    if adjacent_name(-1) || adjacent_name(1) {
                        continue;
                    }

                    // Accept productive Spanish morphology: inflection,
                    // derivation, clitics, compounds and prefixed forms.
                    if crate::lexicon::is_known_spanish_form(word_chars, &self.dictionary)
                        || crate::lexicon::is_likely_foreign(word_chars)
                    {
                        continue;
                    }

                    // Only report a word when we can offer a correction one
                    // edit away. Otherwise it is an unknown lexical item, not a
                    // demonstrable misspelling.
                    if !self.has_near_correction(word_chars) {
                        continue;
                    }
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
                        "¿Querías decir `{}`?",
                        possibilities.first().unwrap().iter().collect::<String>()
                    )
                } else {
                    format!(
                        "¿Seguro que `{}` se escribe así?",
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
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Busca palabras mal escritas y ofrece correcciones."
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
    fn ignores_unknown_gibberish_without_a_near_correction() {
        assert_lint_count("xyzzy", spanish(), 0);
    }

    #[test]
    fn ignores_unknown_capitalized_word_as_name() {
        assert_lint_count("Galatea es una novela.", spanish(), 0);
    }

    #[test]
    fn ignores_foreign_quotation() {
        assert_lint_count("Publicó su obra De lingua latina.", spanish(), 0);
    }

    #[test]
    fn ignores_domain_fragment() {
        assert_lint_count(
            "Visite oesi.cervantes.es para más información.",
            spanish(),
            0,
        );
    }

    #[test]
    fn ignores_regionalism_derived_from_known_word() {
        assert_lint_count("Preparó cochinita pibil.", spanish(), 0);
    }

    #[test]
    fn ignores_technical_term_with_suffix() {
        assert_lint_count("El rasgo es continuante.", spanish(), 0);
    }

    #[test]
    fn flags_double_letter() {
        assert_lint_count("La pruebba es grave.", spanish(), 1);
    }

    #[test]
    fn suggests_word_with_extra_letter() {
        assert_suggestion_result("Una pruebba.", spanish(), "Una prueba.");
    }

    #[test]
    fn accepts_toponym() {
        assert_no_lints("Vivió en Jalisco.", spanish());
    }

    #[test]
    fn accepts_multiword_institution() {
        assert_no_lints(
            "La Real Academia Española publicó el diccionario.",
            spanish(),
        );
    }

    #[test]
    fn accepts_acronym() {
        assert_no_lints("La ASALE publicó el diccionario.", spanish());
    }

    #[test]
    fn accepts_mixed_case_brand() {
        assert_no_lints("ChatGPT es útil.", spanish());
    }

    #[test]
    fn still_flags_lowercase_typo_next_to_capitalized_word() {
        assert_lint_count("Quieroh acer algo.", spanish(), 1);
    }
}
