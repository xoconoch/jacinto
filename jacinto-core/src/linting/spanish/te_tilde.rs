use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::CharStringExt;
use crate::Token;
use crate::expr::{Expr, ExprMap, SequenceExpr};

/// Determiners that commonly precede the noun `té`.
static DETERMINERS: &[&str] = &["un", "el", "este", "ese", "aquel"];

/// Verbs that commonly precede the noun `té`.
static VERBS: &[&str] = &["tomar", "beber"];

/// Flags `te` where the noun `té` is intended.
pub struct SpanishTeTilde {
    expr: ExprMap<()>,
}

impl Default for SpanishTeTilde {
    fn default() -> Self {
        let mut map = ExprMap::default();

        map.insert(SequenceExpr::word_set(DETERMINERS).t_ws().t_aco("te"), ());
        map.insert(SequenceExpr::word_set(VERBS).t_ws().t_aco("te"), ());

        Self { expr: map }
    }
}

impl ExprLinter for SpanishTeTilde {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        self.expr.lookup(0, matched_tokens, source)?;

        let token = matched_tokens
            .iter()
            .find(|token| token.get_ch(source).eq_str("te"))?;

        Some(Lint {
            span: token.span,
            lint_kind: LintKind::WordChoice,
            suggestions: vec![Suggestion::replace_with_match_case(
                "té".chars().collect(),
                token.get_ch(source),
            )],
            message: "El sustantivo `té` lleva tilde; `te` es el pronombre.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Escribe `té` cuando se refiere a la bebida."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishTeTilde;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_un_te() {
        assert_suggestion_result("Quiero un te.", SpanishTeTilde::default(), "Quiero un té.");
    }

    #[test]
    fn corrects_el_te() {
        assert_suggestion_result(
            "El te está caliente.",
            SpanishTeTilde::default(),
            "El té está caliente.",
        );
    }

    #[test]
    fn corrects_este_te() {
        assert_suggestion_result(
            "Este te es rico.",
            SpanishTeTilde::default(),
            "Este té es rico.",
        );
    }

    #[test]
    fn corrects_ese_te() {
        assert_suggestion_result(
            "Ese te me gusta.",
            SpanishTeTilde::default(),
            "Ese té me gusta.",
        );
    }

    #[test]
    fn corrects_aquel_te() {
        assert_suggestion_result(
            "Aquel te era mejor.",
            SpanishTeTilde::default(),
            "Aquel té era mejor.",
        );
    }

    #[test]
    fn corrects_tomar_te() {
        assert_suggestion_result(
            "Voy a tomar te.",
            SpanishTeTilde::default(),
            "Voy a tomar té.",
        );
    }

    #[test]
    fn corrects_beber_te() {
        assert_suggestion_result(
            "Prefiero beber te.",
            SpanishTeTilde::default(),
            "Prefiero beber té.",
        );
    }

    #[test]
    fn corrects_te_at_end() {
        assert_suggestion_result("Un te.", SpanishTeTilde::default(), "Un té.");
    }

    #[test]
    fn corrects_te_with_comma() {
        assert_suggestion_result(
            "Un te, por favor.",
            SpanishTeTilde::default(),
            "Un té, por favor.",
        );
    }

    #[test]
    fn corrects_uppercase() {
        assert_suggestion_result("Quiero un TE.", SpanishTeTilde::default(), "Quiero un TÉ.");
    }

    #[test]
    fn no_lint_for_te_quiero() {
        assert_lint_count("Te quiero.", SpanishTeTilde::default(), 0);
    }

    #[test]
    fn no_lint_for_no_te_vayas() {
        assert_lint_count("No te vayas.", SpanishTeTilde::default(), 0);
    }

    #[test]
    fn no_lint_for_accented_te() {
        assert_lint_count("Quiero un té.", SpanishTeTilde::default(), 0);
    }

    #[test]
    fn no_lint_for_tema() {
        assert_lint_count("Un tema interesante.", SpanishTeTilde::default(), 0);
    }

    #[test]
    fn no_lint_for_tenis() {
        assert_lint_count("El tenis es divertido.", SpanishTeTilde::default(), 0);
    }
}
