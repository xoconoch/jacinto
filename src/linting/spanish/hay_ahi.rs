use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::Token;
use crate::expr::{Expr, SequenceExpr};

static VERB_FORMS: &[&str] = &[
    "está",
    "están",
    "estaba",
    "estaban",
    "estuvo",
    "estuvieron",
    "es",
    "son",
    "era",
    "eran",
    "fue",
    "fueron",
    "queda",
    "quedan",
    "viene",
    "vienen",
];

/// Flags `hay` followed by a locative verb where `ahí` is required.
pub struct SpanishHayAhi {
    expr: SequenceExpr,
}

impl Default for SpanishHayAhi {
    fn default() -> Self {
        Self {
            expr: SequenceExpr::aco("hay").t_ws().then_word_set(VERB_FORMS),
        }
    }
}

impl ExprLinter for SpanishHayAhi {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let token = matched_tokens.first()?;

        Some(Lint {
            span: token.span,
            lint_kind: LintKind::WordChoice,
            suggestions: vec![Suggestion::replace_with_match_case(
                "ahí".chars().collect(),
                token.get_ch(source),
            )],
            message: "`Ahí` indica lugar; `hay` es el verbo haber.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Distingue `ahí` (lugar) de `hay` (verbo haber)."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishHayAhi;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_hay_esta() {
        assert_suggestion_result(
            "Hay está el libro.",
            SpanishHayAhi::default(),
            "Ahí está el libro.",
        );
    }

    #[test]
    fn corrects_hay_estan() {
        assert_suggestion_result(
            "Hay están los libros.",
            SpanishHayAhi::default(),
            "Ahí están los libros.",
        );
    }

    #[test]
    fn corrects_hay_estaba() {
        assert_suggestion_result(
            "Hay estaba el coche.",
            SpanishHayAhi::default(),
            "Ahí estaba el coche.",
        );
    }

    #[test]
    fn corrects_hay_estaban() {
        assert_suggestion_result(
            "Hay estaban las llaves.",
            SpanishHayAhi::default(),
            "Ahí estaban las llaves.",
        );
    }

    #[test]
    fn corrects_hay_estuvo() {
        assert_suggestion_result(
            "Hay estuvo el problema.",
            SpanishHayAhi::default(),
            "Ahí estuvo el problema.",
        );
    }

    #[test]
    fn corrects_hay_es() {
        assert_suggestion_result(
            "Hay es donde vive.",
            SpanishHayAhi::default(),
            "Ahí es donde vive.",
        );
    }

    #[test]
    fn corrects_hay_son() {
        assert_suggestion_result(
            "Hay son los problemas.",
            SpanishHayAhi::default(),
            "Ahí son los problemas.",
        );
    }

    #[test]
    fn corrects_hay_era() {
        assert_suggestion_result(
            "Hay era la casa.",
            SpanishHayAhi::default(),
            "Ahí era la casa.",
        );
    }

    #[test]
    fn corrects_hay_queda() {
        assert_suggestion_result(
            "Hay queda el museo.",
            SpanishHayAhi::default(),
            "Ahí queda el museo.",
        );
    }

    #[test]
    fn corrects_hay_viene() {
        assert_suggestion_result(
            "Hay viene el tren.",
            SpanishHayAhi::default(),
            "Ahí viene el tren.",
        );
    }

    #[test]
    fn no_lint_for_hay_problemas() {
        assert_lint_count("Hay problemas.", SpanishHayAhi::default(), 0);
    }

    #[test]
    fn no_lint_for_hay_que() {
        assert_lint_count("Hay que estudiar.", SpanishHayAhi::default(), 0);
    }

    #[test]
    fn no_lint_for_ahi_esta() {
        assert_lint_count("Ahí está el libro.", SpanishHayAhi::default(), 0);
    }

    #[test]
    fn no_lint_for_hay_muchos() {
        assert_lint_count("Hay muchos libros.", SpanishHayAhi::default(), 0);
    }

    #[test]
    fn no_lint_for_hay_una() {
        assert_lint_count("Hay una casa.", SpanishHayAhi::default(), 0);
    }
}
