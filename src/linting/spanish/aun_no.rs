use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::Token;
use crate::expr::{Expr, SequenceExpr};

/// Verbs that make `aun no` mean "still not" rather than "even not".
static VERBS: &[&str] = &[
    "ha", "he", "has", "hemos", "habéis", "han", "había", "habían", "está", "estás", "estamos",
    "están", "es", "eres", "somos", "son", "era", "eran", "fue", "fueron", "puedo", "puedes",
    "puede", "podemos", "podéis", "pueden", "sé", "sabes", "sabe", "sabemos", "sabéis", "saben",
    "tengo", "tienes", "tiene", "tenemos", "tenéis", "tienen", "queda", "quedan", "llega",
    "llegan", "llegó", "llegaron", "viene", "vienen", "vino", "vinieron",
];

/// Flags `aun no` before a verb where `aún no` (still not) is required.
pub struct SpanishAunNo {
    expr: SequenceExpr,
}

impl Default for SpanishAunNo {
    fn default() -> Self {
        Self {
            expr: SequenceExpr::aco("aun")
                .t_ws()
                .t_aco("no")
                .t_ws()
                .then_word_set(VERBS),
        }
    }
}

impl ExprLinter for SpanishAunNo {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let token = matched_tokens.first()?;

        Some(Lint {
            span: token.span,
            lint_kind: LintKind::Punctuation,
            suggestions: vec![Suggestion::replace_with_match_case(
                "aún".chars().collect(),
                token.get_ch(source),
            )],
            message: "`Aún` (todavía) lleva tilde; `aun` significa «incluso».".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Escribe `aún no` cuando significa «todavía no»."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishAunNo;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_aun_no_ha() {
        assert_suggestion_result(
            "Aun no ha llegado.",
            SpanishAunNo::default(),
            "Aún no ha llegado.",
        );
    }

    #[test]
    fn corrects_aun_no_he() {
        assert_suggestion_result(
            "Aun no he comido.",
            SpanishAunNo::default(),
            "Aún no he comido.",
        );
    }

    #[test]
    fn corrects_aun_no_hemos() {
        assert_suggestion_result(
            "Aun no hemos terminado.",
            SpanishAunNo::default(),
            "Aún no hemos terminado.",
        );
    }

    #[test]
    fn corrects_aun_no_estan() {
        assert_suggestion_result(
            "Aun no están listos.",
            SpanishAunNo::default(),
            "Aún no están listos.",
        );
    }

    #[test]
    fn corrects_aun_no_es() {
        assert_suggestion_result(
            "Aun no es tarde.",
            SpanishAunNo::default(),
            "Aún no es tarde.",
        );
    }

    #[test]
    fn corrects_aun_no_puedo() {
        assert_suggestion_result(
            "Aun no puedo salir.",
            SpanishAunNo::default(),
            "Aún no puedo salir.",
        );
    }

    #[test]
    fn corrects_aun_no_se() {
        assert_suggestion_result(
            "Aun no sé qué hacer.",
            SpanishAunNo::default(),
            "Aún no sé qué hacer.",
        );
    }

    #[test]
    fn corrects_aun_no_tengo() {
        assert_suggestion_result(
            "Aun no tengo dinero.",
            SpanishAunNo::default(),
            "Aún no tengo dinero.",
        );
    }

    #[test]
    fn corrects_aun_no_llega() {
        assert_suggestion_result(
            "Aun no llega el tren.",
            SpanishAunNo::default(),
            "Aún no llega el tren.",
        );
    }

    #[test]
    fn no_lint_for_aun_asi() {
        assert_lint_count("Aun así, vamos.", SpanishAunNo::default(), 0);
    }

    #[test]
    fn no_lint_for_aun_cuando() {
        assert_lint_count("Aun cuando llueva.", SpanishAunNo::default(), 0);
    }

    #[test]
    fn no_lint_for_aun_sin() {
        assert_lint_count("Aun sin dinero.", SpanishAunNo::default(), 0);
    }

    #[test]
    fn no_lint_for_accented() {
        assert_lint_count("Aún no ha llegado.", SpanishAunNo::default(), 0);
    }

    #[test]
    fn no_lint_for_aun_no_siendo() {
        assert_lint_count("Aun no siendo cierto.", SpanishAunNo::default(), 0);
    }
}
