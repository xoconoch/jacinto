use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::spell::Dictionary;
use crate::{Document, TokenKind, TokenStringExt};

/// Flags spaces that ended up one character off across a word boundary.
///
/// For example, `Quieroh acer algo` should be `Quiero hacer algo`, and
/// `N opuede serc ierto` should be `No puede ser cierto`.
pub struct SpanishMisplacedSpaces<T>
where
    T: Dictionary,
{
    dictionary: T,
}

impl<T: Dictionary> SpanishMisplacedSpaces<T> {
    pub fn new(dictionary: T) -> Self {
        Self { dictionary }
    }

    fn is_known(&self, word: &[char]) -> bool {
        !word.is_empty() && self.dictionary.contains_word(word)
    }

    /// Whether the fragment is a normal Spanish form, including inflections,
    /// clitics and derived words. If both sides are plausible, the space is not
    /// misplaced, even when shifting a letter would produce two dictionary
    /// words by coincidence (`colocarlos en` → `colocarlo sen`).
    fn is_plausible(&self, word: &[char]) -> bool {
        crate::lexicon::is_known_spanish_form(word, &self.dictionary)
    }
}

impl<T: Dictionary> Linter for SpanishMisplacedSpaces<T> {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            if !crate::zones::is_prose(sentence, source) {
                continue;
            }
            let name_spans = crate::names::strong_name_char_spans(sentence, source);
            for window in sentence.windows(3) {
                let [left, space, right] = window else {
                    continue;
                };

                if !matches!(left.kind, TokenKind::Word(_))
                    || !matches!(right.kind, TokenKind::Word(_))
                    || !matches!(space.kind, TokenKind::Space(1))
                {
                    continue;
                }
                if name_spans
                    .iter()
                    .any(|span| span.overlaps_with(left.span) || span.overlaps_with(right.span))
                {
                    continue;
                }

                let left_chars = left.get_ch(source);
                let right_chars = right.get_ch(source);

                if left_chars.is_empty() || right_chars.is_empty() {
                    continue;
                }

                // If both fragments are normal Spanish forms, there is no
                // misspelling to fix.
                if self.is_known(left_chars) && self.is_known(right_chars) {
                    continue;
                }
                if self.is_plausible(left_chars)
                    && self.is_plausible(right_chars)
                    && (left_chars.len() >= 4 || right_chars.len() >= 4)
                {
                    continue;
                }

                // If the pair already forms a known word when joined, the space is
                // inside a word rather than between two words.
                let mut joined = left_chars.to_vec();
                joined.extend_from_slice(right_chars);
                if self.is_known(&joined) {
                    continue;
                }

                let corrected = self.correct_pair(left_chars, right_chars);
                let Some((new_left, new_right)) = corrected else {
                    continue;
                };

                let mut replacement = new_left;
                replacement.push(' ');
                replacement.extend(new_right);

                let span = crate::Span::new(left.span.start, right.span.end);
                lints.push(Lint {
                    span,
                    lint_kind: LintKind::BoundaryError,
                    suggestions: vec![Suggestion::replace_with_match_case(
                        replacement,
                        span.get_content(source),
                    )],
                    message: "Hay un espacio mal colocado entre estas palabras.".to_owned(),
                    priority: 63,
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Detecta espacios desplazados un carácter entre dos palabras, como `Quieroh acer` → `Quiero hacer`."
    }
}

impl<T: Dictionary> SpanishMisplacedSpaces<T> {
    /// Try moving a single character across the word boundary in either
    /// direction. Returns the corrected pair when both resulting words exist.
    fn correct_pair(&self, left: &[char], right: &[char]) -> Option<(Vec<char>, Vec<char>)> {
        // Move the last character of the left word to the front of the right word.
        if left.len() >= 2 {
            let last = *left.last().unwrap();
            if last.is_alphabetic() {
                let new_left = left[..left.len() - 1].to_vec();
                let mut new_right = Vec::with_capacity(right.len() + 1);
                new_right.push(last);
                new_right.extend_from_slice(right);
                if self.is_known(&new_left) && self.is_known(&new_right) {
                    return Some((new_left, new_right));
                }
            }
        }

        // Move the first character of the right word to the end of the left word.
        if right.len() >= 2 {
            let first = right[0];
            if first.is_alphabetic() {
                let mut new_left = left.to_vec();
                new_left.push(first);
                let new_right = right[1..].to_vec();
                if self.is_known(&new_left) && self.is_known(&new_right) {
                    return Some((new_left, new_right));
                }
            }
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishMisplacedSpaces;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};
    use crate::spell::FstDictionary;

    fn linter() -> SpanishMisplacedSpaces<std::sync::Arc<FstDictionary>> {
        SpanishMisplacedSpaces::new(FstDictionary::curated())
    }

    #[test]
    fn corrects_quieroh_acer() {
        assert_suggestion_result("Quieroh acer algo.", linter(), "Quiero hacer algo.");
    }

    #[test]
    fn corrects_n_opuede_serc_ierto() {
        assert_suggestion_result("N opuede serc ierto.", linter(), "No puede ser cierto.");
    }

    #[test]
    fn corrects_mi_cas_aes() {
        assert_suggestion_result("Mi cas aes bonita.", linter(), "Mi casa es bonita.");
    }

    #[test]
    fn corrects_el_perro_com_ecarne() {
        assert_suggestion_result("El perro com ecarne.", linter(), "El perro come carne.");
    }

    #[test]
    fn corrects_la_gent_eviene() {
        assert_suggestion_result("La gent eviene.", linter(), "La gente viene.");
    }

    #[test]
    fn corrects_el_coc_hecorre() {
        assert_suggestion_result("El coch ecorre.", linter(), "El coche corre.");
    }

    #[test]
    fn corrects_quier_ohacer() {
        assert_suggestion_result("Quier ohacer algo.", linter(), "Quiero hacer algo.");
    }

    #[test]
    fn corrects_la_cas_aes() {
        assert_suggestion_result("La cas aes grande.", linter(), "La casa es grande.");
    }

    #[test]
    fn corrects_el_perr_ocome() {
        assert_suggestion_result("El perr ocome.", linter(), "El perro come.");
    }

    #[test]
    fn corrects_los_niño_sjuegan() {
        assert_suggestion_result("Los niño sjuegan.", linter(), "Los niños juegan.");
    }

    #[test]
    fn corrects_el_libr_oesta() {
        assert_suggestion_result("El libr oestá aquí.", linter(), "El libro está aquí.");
    }

    #[test]
    fn corrects_la_mes_a_es() {
        assert_suggestion_result("La mes aes nueva.", linter(), "La mesa es nueva.");
    }

    #[test]
    fn corrects_el_gat_oduerme() {
        assert_suggestion_result("El gat oduerme.", linter(), "El gato duerme.");
    }

    #[test]
    fn corrects_quiero_hace_ralgo() {
        assert_suggestion_result("Quiero hace ralgo.", linter(), "Quiero hacer algo.");
    }

    #[test]
    fn corrects_no_pued_ovenir() {
        assert_suggestion_result("No pued ovenir.", linter(), "No puedo venir.");
    }

    #[test]
    fn does_not_flag_joinable_word() {
        assert_lint_count("Vam os al parque.", linter(), 0);
    }

    #[test]
    fn does_not_flag_known_pair() {
        assert_lint_count("Quiero hacer algo.", linter(), 0);
    }

    #[test]
    fn does_not_flag_single_misspelling() {
        assert_lint_count("Quiero acer algo.", linter(), 0);
    }

    #[test]
    fn does_not_flag_names() {
        assert_lint_count("Juan Pablo llegó.", linter(), 0);
    }
}
