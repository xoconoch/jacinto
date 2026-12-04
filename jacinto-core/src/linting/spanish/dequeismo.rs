use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::Token;
use crate::TokenStringExt;
use crate::expr::{Expr, SequenceExpr};

/// Verbs of thought or speech that take `que` directly, without `de`.
static TRIGGER_VERBS: &[&str] = &[
    "pienso",
    "piensas",
    "piensa",
    "pensamos",
    "pensáis",
    "piensan",
    "creo",
    "crees",
    "cree",
    "creemos",
    "creéis",
    "creen",
    "opino",
    "opinas",
    "opina",
    "opinamos",
    "opináis",
    "opinan",
    "considero",
    "consideras",
    "considera",
    "consideramos",
    "consideráis",
    "consideran",
    "digo",
    "dices",
    "dice",
    "decimos",
    "decís",
    "dicen",
    "sostengo",
    "sostienes",
    "sostiene",
    "sostenemos",
    "sostenéis",
    "sostienen",
    "afirmo",
    "afirmas",
    "afirma",
    "afirmamos",
    "afirmáis",
    "afirman",
    "aseguro",
    "aseguras",
    "asegura",
    "aseguramos",
    "aseguráis",
    "aseguran",
    "supongo",
    "supones",
    "supone",
    "suponemos",
    "suponéis",
    "suponen",
    "imagino",
    "imaginas",
    "imagina",
    "imaginamos",
    "imagináis",
    "imaginan",
    "intuyo",
    "intuyes",
    "intuye",
    "intuimos",
    "intuís",
    "intuyen",
    "deduzco",
    "deduces",
    "deduce",
    "deducimos",
    "deducís",
    "deducen",
    "concluyo",
    "concluyes",
    "concluye",
    "concluimos",
    "concluís",
    "concluyen",
    "comento",
    "comentas",
    "comenta",
    "comentamos",
    "comentáis",
    "comentan",
    "señalo",
    "señalas",
    "señala",
    "señalamos",
    "señaláis",
    "señalan",
    "indico",
    "indicas",
    "indica",
    "indicamos",
    "indicáis",
    "indican",
    "reconozco",
    "reconoces",
    "reconoce",
    "reconocemos",
    "reconocéis",
    "reconocen",
    "confieso",
    "confiesas",
    "confiesa",
    "confesamos",
    "confesáis",
    "confiesan",
    "declaro",
    "declaras",
    "declara",
    "declaramos",
    "declaráis",
    "declaran",
    "manifiesto",
    "manifiestas",
    "manifiesta",
    "manifestamos",
    "manifestáis",
    "manifiestan",
];

/// Flags `dequeísmo`: `de que` after a verb that takes `que` directly.
pub struct SpanishDequeismo {
    expr: SequenceExpr,
}

impl Default for SpanishDequeismo {
    fn default() -> Self {
        Self {
            expr: SequenceExpr::word_set(TRIGGER_VERBS)
                .t_ws()
                .t_aco("de")
                .t_ws()
                .t_aco("que"),
        }
    }
}

impl ExprLinter for SpanishDequeismo {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let span = matched_tokens[2..].span()?;

        Some(Lint {
            span,
            lint_kind: LintKind::Grammar,
            suggestions: vec![Suggestion::replace_with_match_case(
                "que".chars().collect(),
                span.get_content(source),
            )],
            message: "Este verbo rige `que`, no `de que` (dequeísmo).".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Elimina `de` en construcciones como `pienso de que` (dequeísmo)."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishDequeismo;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_pienso_de_que() {
        assert_suggestion_result(
            "Pienso de que es correcto.",
            SpanishDequeismo::default(),
            "Pienso que es correcto.",
        );
    }

    #[test]
    fn corrects_creo_de_que() {
        assert_suggestion_result(
            "Creo de que vendrá.",
            SpanishDequeismo::default(),
            "Creo que vendrá.",
        );
    }

    #[test]
    fn corrects_opino_de_que() {
        assert_suggestion_result(
            "Opino de que es mejor.",
            SpanishDequeismo::default(),
            "Opino que es mejor.",
        );
    }

    #[test]
    fn corrects_considero_de_que() {
        assert_suggestion_result(
            "Considero de que es válido.",
            SpanishDequeismo::default(),
            "Considero que es válido.",
        );
    }

    #[test]
    fn corrects_digo_de_que() {
        assert_suggestion_result(
            "Digo de que es tarde.",
            SpanishDequeismo::default(),
            "Digo que es tarde.",
        );
    }

    #[test]
    fn corrects_afirmo_de_que() {
        assert_suggestion_result(
            "Afirmo de que es cierto.",
            SpanishDequeismo::default(),
            "Afirmo que es cierto.",
        );
    }

    #[test]
    fn corrects_supongo_de_que() {
        assert_suggestion_result(
            "Supongo de que llegará.",
            SpanishDequeismo::default(),
            "Supongo que llegará.",
        );
    }

    #[test]
    fn corrects_imagino_de_que() {
        assert_suggestion_result(
            "Imagino de que está bien.",
            SpanishDequeismo::default(),
            "Imagino que está bien.",
        );
    }

    #[test]
    fn corrects_sostengo_de_que() {
        assert_suggestion_result(
            "Sostengo de que es falso.",
            SpanishDequeismo::default(),
            "Sostengo que es falso.",
        );
    }

    #[test]
    fn corrects_aseguro_de_que() {
        assert_suggestion_result(
            "Aseguro de que es verdad.",
            SpanishDequeismo::default(),
            "Aseguro que es verdad.",
        );
    }

    #[test]
    fn corrects_intuyo_de_que() {
        assert_suggestion_result(
            "Intuyo de que es cierto.",
            SpanishDequeismo::default(),
            "Intuyo que es cierto.",
        );
    }

    #[test]
    fn corrects_deduzco_de_que() {
        assert_suggestion_result(
            "Deduzco de que es falso.",
            SpanishDequeismo::default(),
            "Deduzco que es falso.",
        );
    }

    #[test]
    fn corrects_concluyo_de_que() {
        assert_suggestion_result(
            "Concluyo de que es válido.",
            SpanishDequeismo::default(),
            "Concluyo que es válido.",
        );
    }

    #[test]
    fn corrects_comento_de_que() {
        assert_suggestion_result(
            "Comento de que es interesante.",
            SpanishDequeismo::default(),
            "Comento que es interesante.",
        );
    }

    #[test]
    fn corrects_senalo_de_que() {
        assert_suggestion_result(
            "Señalo de que es importante.",
            SpanishDequeismo::default(),
            "Señalo que es importante.",
        );
    }

    #[test]
    fn no_lint_for_correct_que() {
        assert_lint_count("Pienso que es correcto.", SpanishDequeismo::default(), 0);
    }

    #[test]
    fn no_lint_for_me_alegro_de_que() {
        assert_lint_count(
            "Me alegro de que hayas venido.",
            SpanishDequeismo::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_estoy_seguro_de_que() {
        assert_lint_count(
            "Estoy seguro de que vendrá.",
            SpanishDequeismo::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_antes_de_que() {
        assert_lint_count("Antes de que llegue.", SpanishDequeismo::default(), 0);
    }

    #[test]
    fn no_lint_for_a_pesar_de_que() {
        assert_lint_count("A pesar de que llueve.", SpanishDequeismo::default(), 0);
    }

    #[test]
    fn no_lint_for_de_que_alone() {
        assert_lint_count(
            "Hablo de que es importante.",
            SpanishDequeismo::default(),
            0,
        );
    }
}
