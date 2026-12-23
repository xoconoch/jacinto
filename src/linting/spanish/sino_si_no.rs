use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::Token;
use crate::expr::{Expr, SequenceExpr};

/// Common verbs that reveal `sino` should be `si no`.
static VERBS: &[&str] = &[
    "quieres", "quiero", "quiere", "puedes", "puedo", "puede", "vas", "voy", "va", "vienes",
    "viene", "sabes", "sabe", "tienes", "tiene", "haces", "hace", "dices", "dice", "eres", "es",
    "estás", "está", "estamos", "hay", "hubiera", "hubiese", "fuera", "fuese", "tuviera",
    "tuviese", "pudiera", "pudiese", "debes", "debe", "comes", "come", "vives", "vive", "llegas",
    "llega", "sales", "sale",
];

/// Flags `sino` before a verb, where `si no` is required.
pub struct SpanishSinoSiNo {
    expr: SequenceExpr,
}

impl Default for SpanishSinoSiNo {
    fn default() -> Self {
        Self {
            expr: SequenceExpr::aco("sino").t_ws().then_word_set(VERBS),
        }
    }
}

impl ExprLinter for SpanishSinoSiNo {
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
                "si no".chars().collect(),
                token.get_ch(source),
            )],
            message: "Antes de un verbo se escribe `si no` (condición), no `sino`.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Distingue `sino` (sino que) de `si no` (condición) antes de un verbo."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishSinoSiNo;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_sino_quieres() {
        assert_suggestion_result(
            "Sino quieres, no vayas.",
            SpanishSinoSiNo::default(),
            "Si no quieres, no vayas.",
        );
    }

    #[test]
    fn corrects_sino_puedes() {
        assert_suggestion_result(
            "Sino puedes, avísame.",
            SpanishSinoSiNo::default(),
            "Si no puedes, avísame.",
        );
    }

    #[test]
    fn corrects_sino_vienes() {
        assert_suggestion_result(
            "Sino vienes, lo haré yo.",
            SpanishSinoSiNo::default(),
            "Si no vienes, lo haré yo.",
        );
    }

    #[test]
    fn corrects_sino_es() {
        assert_suggestion_result(
            "Sino es así, dilo.",
            SpanishSinoSiNo::default(),
            "Si no es así, dilo.",
        );
    }

    #[test]
    fn corrects_sino_estas() {
        assert_suggestion_result(
            "Sino estás seguro, espera.",
            SpanishSinoSiNo::default(),
            "Si no estás seguro, espera.",
        );
    }

    #[test]
    fn corrects_sino_hay() {
        assert_suggestion_result(
            "Sino hay tiempo, volvemos.",
            SpanishSinoSiNo::default(),
            "Si no hay tiempo, volvemos.",
        );
    }

    #[test]
    fn corrects_sino_tienes() {
        assert_suggestion_result(
            "Sino tienes dinero, pide.",
            SpanishSinoSiNo::default(),
            "Si no tienes dinero, pide.",
        );
    }

    #[test]
    fn corrects_sino_sabes() {
        assert_suggestion_result(
            "Sino sabes, pregunta.",
            SpanishSinoSiNo::default(),
            "Si no sabes, pregunta.",
        );
    }

    #[test]
    fn corrects_sino_vas() {
        assert_suggestion_result(
            "Sino vas, avisa.",
            SpanishSinoSiNo::default(),
            "Si no vas, avisa.",
        );
    }

    #[test]
    fn corrects_capitalized_sino() {
        assert_suggestion_result(
            "Sino quieres, no vayas.",
            SpanishSinoSiNo::default(),
            "Si no quieres, no vayas.",
        );
    }

    #[test]
    fn no_lint_for_sino_noun() {
        assert_lint_count(
            "No quiero esto, sino aquello.",
            SpanishSinoSiNo::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_sino_que() {
        assert_lint_count(
            "No lo hizo, sino que lo intentó.",
            SpanishSinoSiNo::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_si_no() {
        assert_lint_count("Si no quieres, no vayas.", SpanishSinoSiNo::default(), 0);
    }

    #[test]
    fn no_lint_for_sino_pronoun() {
        assert_lint_count("No fue Juan, sino él.", SpanishSinoSiNo::default(), 0);
    }

    #[test]
    fn no_lint_for_sino_adverb() {
        assert_lint_count("No habló, sino que gritó.", SpanishSinoSiNo::default(), 0);
    }
}
