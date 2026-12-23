use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::Token;
use crate::expr::{Expr, SequenceExpr};

/// Flags `han habido`, which is always impersonal singular: `ha habido`.
pub struct SpanishHanHabido {
    expr: SequenceExpr,
}

impl Default for SpanishHanHabido {
    fn default() -> Self {
        Self {
            expr: SequenceExpr::aco("han").t_ws().t_aco("habido"),
        }
    }
}

impl ExprLinter for SpanishHanHabido {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let token = matched_tokens.first()?;

        Some(Lint {
            span: token.span,
            lint_kind: LintKind::Agreement,
            suggestions: vec![Suggestion::replace_with_match_case(
                "ha".chars().collect(),
                token.get_ch(source),
            )],
            message: "El verbo impersonal `haber` va en singular: `ha habido`.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Corrige `han habido` a `ha habido`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishHanHabido;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_han_habido() {
        assert_suggestion_result(
            "Han habido problemas.",
            SpanishHanHabido::default(),
            "Ha habido problemas.",
        );
    }

    #[test]
    fn corrects_han_habido_muchas() {
        assert_suggestion_result(
            "Han habido muchas quejas.",
            SpanishHanHabido::default(),
            "Ha habido muchas quejas.",
        );
    }

    #[test]
    fn corrects_han_habido_dos() {
        assert_suggestion_result(
            "Han habido dos accidentes.",
            SpanishHanHabido::default(),
            "Ha habido dos accidentes.",
        );
    }

    #[test]
    fn corrects_han_habido_capitalized() {
        assert_suggestion_result(
            "Han habido cambios.",
            SpanishHanHabido::default(),
            "Ha habido cambios.",
        );
    }

    #[test]
    fn no_lint_for_ha_habido() {
        assert_lint_count("Ha habido problemas.", SpanishHanHabido::default(), 0);
    }

    #[test]
    fn no_lint_for_han_comido() {
        assert_lint_count("Han comido.", SpanishHanHabido::default(), 0);
    }

    #[test]
    fn no_lint_for_han_sido() {
        assert_lint_count("Han sido días difíciles.", SpanishHanHabido::default(), 0);
    }

    #[test]
    fn no_lint_for_haber_habido() {
        assert_lint_count(
            "Puede haber habido un error.",
            SpanishHanHabido::default(),
            0,
        );
    }
}
