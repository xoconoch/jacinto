use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{Document, TokenKind};

/// Converts English-style decimal points to Spanish decimal commas.
pub struct SpanishDecimalComma;

impl Linter for SpanishDecimalComma {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for token in document.tokens() {
            if !matches!(token.kind, TokenKind::Number(_)) {
                continue;
            }
            let next_is_dot_digit = source.get(token.span.end) == Some(&'.')
                && source
                    .get(token.span.end + 1)
                    .is_some_and(|c| c.is_ascii_digit());
            let previous_is_dot_digit = token.span.start >= 2
                && source.get(token.span.start - 1) == Some(&'.')
                && source
                    .get(token.span.start - 2)
                    .is_some_and(|c| c.is_ascii_digit());
            if next_is_dot_digit || previous_is_dot_digit {
                continue;
            }
            let text: String = token.get_ch(source).iter().collect();
            if text.matches('.').count() != 1 {
                continue;
            }
            let Some((left, right)) = text.split_once('.') else {
                continue;
            };
            if left.is_empty()
                || right.is_empty()
                || right.len() > 2
                || !left.chars().all(|c| c.is_ascii_digit())
                || !right.chars().all(|c| c.is_ascii_digit())
            {
                continue;
            }
            let replacement = format!("{left},{right}");
            lints.push(Lint {
                span: token.span,
                lint_kind: LintKind::Formatting,
                suggestions: vec![Suggestion::ReplaceWith(replacement.chars().collect())],
                message: "En español, la coma es el separador decimal.".to_owned(),
                ..Default::default()
            });
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Corrige decimales con punto: `3.14` → `3,14`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishDecimalComma;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_decimal_point() {
        assert_suggestion_result(
            "El valor es 3.14.",
            SpanishDecimalComma,
            "El valor es 3,14.",
        );
    }

    #[test]
    fn corrects_short_decimal() {
        assert_suggestion_result("Mide 2.5 metros.", SpanishDecimalComma, "Mide 2,5 metros.");
    }

    #[test]
    fn no_lint_for_decimal_comma() {
        assert_lint_count("El valor es 3,14.", SpanishDecimalComma, 0);
    }

    #[test]
    fn no_lint_for_thousands() {
        assert_lint_count("Son 1.000 euros.", SpanishDecimalComma, 0);
    }

    #[test]
    fn no_lint_for_multiple_points() {
        assert_lint_count("La IP es 192.168.1.1.", SpanishDecimalComma, 0);
    }
}
