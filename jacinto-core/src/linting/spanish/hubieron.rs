use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::Token;
use crate::expr::{Expr, SequenceExpr};

/// Flags the nonstandard impersonal plural `hubieron`.
pub struct SpanishHubieron {
    expr: SequenceExpr,
}

impl Default for SpanishHubieron {
    fn default() -> Self {
        Self {
            expr: SequenceExpr::aco("hubieron"),
        }
    }
}

impl ExprLinter for SpanishHubieron {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let token = matched_tokens.first()?;

        Some(Lint {
            span: token.span,
            lint_kind: LintKind::Grammar,
            suggestions: vec![Suggestion::replace_with_match_case(
                "hubo".chars().collect(),
                token.get_ch(source),
            )],
            message: "El verbo impersonal `haber` va en singular: `hubo`.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Corrige el plural no estándar `hubieron` a `hubo`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishHubieron;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_hubieron() {
        assert_suggestion_result(
            "Hubieron muchos problemas.",
            SpanishHubieron::default(),
            "Hubo muchos problemas.",
        );
    }

    #[test]
    fn corrects_hubieron_lowercase() {
        assert_suggestion_result(
            "Ayer hubieron muchas visitas.",
            SpanishHubieron::default(),
            "Ayer hubo muchas visitas.",
        );
    }

    #[test]
    fn corrects_hubieron_at_end() {
        assert_suggestion_result(
            "Los problemas que hubieron.",
            SpanishHubieron::default(),
            "Los problemas que hubo.",
        );
    }

    #[test]
    fn corrects_hubieron_with_comma() {
        assert_suggestion_result(
            "Hubieron, sin duda, problemas.",
            SpanishHubieron::default(),
            "Hubo, sin duda, problemas.",
        );
    }

    #[test]
    fn corrects_hubieron_with_newline() {
        assert_suggestion_result(
            "Hubieron\nmuchos problemas.",
            SpanishHubieron::default(),
            "Hubo\nmuchos problemas.",
        );
    }

    #[test]
    fn no_lint_for_hubo() {
        assert_lint_count("Hubo muchos problemas.", SpanishHubieron::default(), 0);
    }

    #[test]
    fn no_lint_for_habia() {
        assert_lint_count("Había muchos problemas.", SpanishHubieron::default(), 0);
    }

    #[test]
    fn no_lint_for_habian_auxiliary() {
        assert_lint_count("Ellos habían llegado.", SpanishHubieron::default(), 0);
    }

    #[test]
    fn no_lint_for_habran() {
        assert_lint_count("Habrán llegado.", SpanishHubieron::default(), 0);
    }

    #[test]
    fn no_lint_for_haber() {
        assert_lint_count("Debe haber problemas.", SpanishHubieron::default(), 0);
    }

    #[test]
    fn no_lint_for_habiendo() {
        assert_lint_count(
            "Habiendo problemas, se canceló.",
            SpanishHubieron::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_haber_singular() {
        assert_lint_count("Hay un problema.", SpanishHubieron::default(), 0);
    }

    #[test]
    fn no_lint_for_hubiese() {
        assert_lint_count("Si hubiese problemas.", SpanishHubieron::default(), 0);
    }

    #[test]
    fn no_lint_for_hubiera() {
        assert_lint_count("Si hubiera problemas.", SpanishHubieron::default(), 0);
    }

    #[test]
    fn no_lint_for_hubieron_inside_word() {
        assert_lint_count("Los hubierones.", SpanishHubieron::default(), 0);
    }
}
