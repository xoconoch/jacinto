use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::expr::{Expr, ExprMap, SequenceExpr};
use crate::{CharStringExt, Token};

static TRIGGERS: &[&[&str]] = &[
    &["no", "sé"],
    &["no", "sabe"],
    &["no", "sabemos"],
    &["no", "saben"],
    &["dime"],
    &["dile"],
    &["cuéntame"],
    &["pregunté"],
    &["preguntaste"],
    &["preguntó"],
    &["preguntaron"],
    &["pregúntale"],
    &["no", "importa"],
    &["no", "recuerdo"],
    &["no", "recuerda"],
    &["me", "pregunto"],
    &["me", "preguntó"],
    &["no", "entiendo"],
    &["no", "entiende"],
];

static INTERROGATIVES: &[&str] = &[
    "que", "quien", "quienes", "cual", "cuales", "donde", "cuando", "como", "cuanto", "cuanta",
    "cuantos", "cuantas",
];

fn accented(word: &[char]) -> Option<&'static str> {
    if word.eq_str("que") {
        Some("qué")
    } else if word.eq_str("quien") {
        Some("quién")
    } else if word.eq_str("quienes") {
        Some("quiénes")
    } else if word.eq_str("cual") {
        Some("cuál")
    } else if word.eq_str("cuales") {
        Some("cuáles")
    } else if word.eq_str("donde") {
        Some("dónde")
    } else if word.eq_str("cuando") {
        Some("cuándo")
    } else if word.eq_str("como") {
        Some("cómo")
    } else if word.eq_str("cuanto") {
        Some("cuánto")
    } else if word.eq_str("cuanta") {
        Some("cuánta")
    } else if word.eq_str("cuantos") {
        Some("cuántos")
    } else if word.eq_str("cuantas") {
        Some("cuántas")
    } else {
        None
    }
}

/// Adds the written accent to interrogatives after verbs of asking/knowing.
pub struct SpanishIndirectInterrogatives {
    expr: ExprMap<()>,
}

impl Default for SpanishIndirectInterrogatives {
    fn default() -> Self {
        let mut map = ExprMap::default();

        for trigger in TRIGGERS {
            map.insert(
                SequenceExpr::word_seq(*trigger)
                    .t_ws()
                    .then_word_set(INTERROGATIVES),
                (),
            );
        }

        Self { expr: map }
    }
}

impl ExprLinter for SpanishIndirectInterrogatives {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        self.expr.lookup(0, matched_tokens, source)?;
        let token = matched_tokens.last()?;
        let word = token.get_ch(source);
        let suggestion = accented(word)?;

        Some(Lint {
            span: token.span,
            lint_kind: LintKind::Punctuation,
            suggestions: vec![Suggestion::replace_with_match_case(
                suggestion.chars().collect(),
                word,
            )],
            message: "En una interrogativa indirecta, el interrogativo lleva tilde.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Acentúa interrogativos en preguntas indirectas: `No sé qué hacer`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishIndirectInterrogatives;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn accents_no_se_que() {
        assert_suggestion_result(
            "No sé que hacer.",
            SpanishIndirectInterrogatives::default(),
            "No sé qué hacer.",
        );
    }

    #[test]
    fn accents_dime_cuando() {
        assert_suggestion_result(
            "Dime cuando vienes.",
            SpanishIndirectInterrogatives::default(),
            "Dime cuándo vienes.",
        );
    }

    #[test]
    fn accents_no_importa_como() {
        assert_suggestion_result(
            "No importa como lo hagas.",
            SpanishIndirectInterrogatives::default(),
            "No importa cómo lo hagas.",
        );
    }

    #[test]
    fn accents_pregunte_donde() {
        assert_suggestion_result(
            "Le pregunté donde vivía.",
            SpanishIndirectInterrogatives::default(),
            "Le pregunté dónde vivía.",
        );
    }

    #[test]
    fn accents_no_recuerdo_quien() {
        assert_suggestion_result(
            "No recuerdo quien era.",
            SpanishIndirectInterrogatives::default(),
            "No recuerdo quién era.",
        );
    }

    #[test]
    fn accents_me_pregunto_cual() {
        assert_suggestion_result(
            "Me pregunto cual es.",
            SpanishIndirectInterrogatives::default(),
            "Me pregunto cuál es.",
        );
    }

    #[test]
    fn accents_no_sabemos_cuanto() {
        assert_suggestion_result(
            "No sabemos cuanto cuesta.",
            SpanishIndirectInterrogatives::default(),
            "No sabemos cuánto cuesta.",
        );
    }

    #[test]
    fn accents_no_entiendo_que() {
        assert_suggestion_result(
            "No entiendo que quieres.",
            SpanishIndirectInterrogatives::default(),
            "No entiendo qué quieres.",
        );
    }

    #[test]
    fn accents_preguntale_quien() {
        assert_suggestion_result(
            "Pregúntale quien es.",
            SpanishIndirectInterrogatives::default(),
            "Pregúntale quién es.",
        );
    }

    #[test]
    fn no_lint_for_accented() {
        assert_lint_count(
            "No sé qué hacer.",
            SpanishIndirectInterrogatives::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_relative_que() {
        assert_lint_count(
            "Creo que es tarde.",
            SpanishIndirectInterrogatives::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_si() {
        assert_lint_count(
            "No sé si venir.",
            SpanishIndirectInterrogatives::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_plain_statement() {
        assert_lint_count(
            "Dime la verdad.",
            SpanishIndirectInterrogatives::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_no_importa_el_precio() {
        assert_lint_count(
            "No importa el precio.",
            SpanishIndirectInterrogatives::default(),
            0,
        );
    }
}
