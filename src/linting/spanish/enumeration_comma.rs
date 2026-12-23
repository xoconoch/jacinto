use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::{is_determiner, is_noun, word_is};
use crate::{Document, Token, TokenStringExt};

/// Adds the missing comma in a three-item enumeration: `pan fruta y verduras`.
pub struct SpanishEnumerationComma;

impl Linter for SpanishEnumerationComma {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();

            for index in 0..words.len().saturating_sub(3) {
                let first = words[index];
                let second = words[index + 1];
                let conjunction = words[index + 2];
                let third = words[index + 3];

                if !word_is(conjunction, source, "y")
                    || !is_noun(first)
                    || !is_noun(second)
                    || !is_noun(third)
                    || first.kind.is_proper_noun()
                    || second.kind.is_proper_noun()
                    || third.kind.is_proper_noun()
                {
                    continue;
                }
                if index > 0 && is_determiner(words[index - 1], source) {
                    continue;
                }
                let between = &source[first.span.end..second.span.start];
                if between.iter().any(|c| matches!(c, ',' | ';' | '.' | ':')) {
                    continue;
                }

                let original = &source[first.span.start..second.span.end];
                let replacement = format!(
                    "{}, {}",
                    first.get_ch(source).iter().collect::<String>(),
                    second.get_ch(source).iter().collect::<String>()
                );
                lints.push(Lint {
                    span: crate::Span::new(first.span.start, second.span.end),
                    lint_kind: LintKind::Punctuation,
                    suggestions: vec![Suggestion::replace_with_match_case(
                        replacement.chars().collect(),
                        original,
                    )],
                    message: "Los elementos de una enumeración se separan con coma.".to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Añade comas en enumeraciones: `pan fruta y verduras` → `pan, fruta y verduras`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishEnumerationComma;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_enumeration() {
        assert_suggestion_result(
            "Compré pan fruta y verduras.",
            SpanishEnumerationComma,
            "Compré pan, fruta y verduras.",
        );
    }

    #[test]
    fn corrects_plural_enumeration() {
        assert_suggestion_result(
            "Tengo perros gatos y aves.",
            SpanishEnumerationComma,
            "Tengo perros, gatos y aves.",
        );
    }

    #[test]
    fn no_lint_for_two_items() {
        assert_lint_count("Compré pan y leche.", SpanishEnumerationComma, 0);
    }

    #[test]
    fn no_lint_for_existing_comma() {
        assert_lint_count("Compré pan, fruta y verduras.", SpanishEnumerationComma, 0);
    }

    #[test]
    fn no_lint_for_proper_nouns() {
        assert_lint_count("Vi a Juan María y Pedro.", SpanishEnumerationComma, 0);
    }

    #[test]
    fn no_lint_for_determined_first_item() {
        assert_lint_count(
            "Compré el pan fruta y verduras.",
            SpanishEnumerationComma,
            0,
        );
    }
}
