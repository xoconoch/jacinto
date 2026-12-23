use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{Document, Span, TokenStringExt};

/// Removes the space before an ellipsis: `Hola ...` → `Hola...`.
pub struct SpanishEllipsisSpacing;

impl Linter for SpanishEllipsisSpacing {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for token in document.iter_ellipsiss() {
            if token.span.start == 0 {
                continue;
            }
            if source[token.span.start - 1] != ' ' {
                continue;
            }
            lints.push(Lint {
                span: Span::new(token.span.start - 1, token.span.start),
                lint_kind: LintKind::Formatting,
                suggestions: vec![Suggestion::Remove],
                message: "No se deja espacio antes de los puntos suspensivos.".to_owned(),
                ..Default::default()
            });
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Elimina el espacio anterior a los puntos suspensivos."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishEllipsisSpacing;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_space_before_ellipsis() {
        assert_suggestion_result("Hola ...", SpanishEllipsisSpacing, "Hola...");
    }

    #[test]
    fn no_lint_for_tight_ellipsis() {
        assert_lint_count("Hola...", SpanishEllipsisSpacing, 0);
    }

    #[test]
    fn no_lint_for_ellipsis_after_space_in_quote() {
        assert_lint_count("— ...", SpanishEllipsisSpacing, 1);
    }
}
