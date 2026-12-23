use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::Token;
use crate::TokenStringExt;
use crate::expr::{Expr, ExprMap, SequenceExpr};

static PAIRS: &[(&[&str], &str)] = &[
    (&["realizar", "una", "investigación"], "investigar"),
    (&["realizar", "un", "estudio"], "estudiar"),
    (&["realizar", "un", "análisis"], "analizar"),
    (&["realizar", "una", "encuesta"], "hacer una encuesta"),
    (&["realizar", "una", "reunión"], "celebrar una reunión"),
    (&["realizar", "un", "viaje"], "hacer un viaje"),
    (&["realizar", "una", "inversión"], "hacer una inversión"),
    (&["aplicar", "para"], "solicitar"),
    (&["asumir", "que"], "suponer que"),
    (&["asumo", "que"], "supongo que"),
    (&["asumes", "que"], "supones que"),
    (&["asume", "que"], "supone que"),
    (&["asumimos", "que"], "suponemos que"),
    (&["asumen", "que"], "suponen que"),
    (&["asumió", "que"], "supuso que"),
    (&["hacer", "sentido"], "tener sentido"),
    (&["hace", "sentido"], "tiene sentido"),
    (&["hacen", "sentido"], "tienen sentido"),
    (&["hacía", "sentido"], "tenía sentido"),
    (&["hizo", "sentido"], "tuvo sentido"),
    (&["tomar", "lugar"], "tener lugar"),
    (&["toma", "lugar"], "tiene lugar"),
    (&["toman", "lugar"], "tienen lugar"),
    (&["tomó", "lugar"], "tuvo lugar"),
    (&["tomaron", "lugar"], "tuvieron lugar"),
    (&["en", "adición"], "además"),
    (&["en", "orden", "de"], "para"),
    (&["chequear"], "comprobar"),
    (&["email"], "correo electrónico"),
    (&["link"], "enlace"),
    (&["click"], "clic"),
    (&["online"], "en línea"),
];

/// Flags common English-influenced Spanish usage.
pub struct SpanishAnglicisms {
    expr: ExprMap<&'static str>,
}

impl Default for SpanishAnglicisms {
    fn default() -> Self {
        let mut map = ExprMap::default();
        for (phrase, replacement) in PAIRS {
            map.insert(SequenceExpr::word_seq(phrase), *replacement);
        }
        Self { expr: map }
    }
}

impl ExprLinter for SpanishAnglicisms {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let replacement = *self.expr.lookup(0, matched_tokens, source)?;
        let span = matched_tokens[0..].span()?;
        Some(Lint {
            span,
            lint_kind: LintKind::Style,
            suggestions: vec![Suggestion::replace_with_match_case(
                replacement.chars().collect(),
                span.get_content(source),
            )],
            message: "Uso influido por el inglés; hay una opción más natural en español."
                .to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Señala anglicismos frecuentes: `asumir que` → `suponer que`, `hacer sentido` → `tener sentido`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishAnglicisms;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_realizar_estudio() {
        assert_suggestion_result(
            "Vamos a realizar un estudio.",
            SpanishAnglicisms::default(),
            "Vamos a estudiar.",
        );
    }

    #[test]
    fn corrects_aplicar_para() {
        assert_suggestion_result(
            "Voy a aplicar para un trabajo.",
            SpanishAnglicisms::default(),
            "Voy a solicitar un trabajo.",
        );
    }

    #[test]
    fn corrects_asumir_que() {
        assert_suggestion_result(
            "Asumo que es verdad.",
            SpanishAnglicisms::default(),
            "Supongo que es verdad.",
        );
    }

    #[test]
    fn corrects_hacer_sentido() {
        assert_suggestion_result(
            "Eso hace sentido.",
            SpanishAnglicisms::default(),
            "Eso tiene sentido.",
        );
    }

    #[test]
    fn corrects_tomar_lugar() {
        assert_suggestion_result(
            "El acto tomó lugar ayer.",
            SpanishAnglicisms::default(),
            "El acto tuvo lugar ayer.",
        );
    }

    #[test]
    fn corrects_en_adicion() {
        assert_suggestion_result(
            "En adición, llueve.",
            SpanishAnglicisms::default(),
            "Además, llueve.",
        );
    }

    #[test]
    fn corrects_chequear() {
        assert_suggestion_result(
            "Voy a chequear el correo.",
            SpanishAnglicisms::default(),
            "Voy a comprobar el correo.",
        );
    }

    #[test]
    fn no_lint_for_natural_spanish() {
        for text in [
            "Vamos a estudiar.",
            "Voy a solicitar un trabajo.",
            "Supongo que es verdad.",
            "Eso tiene sentido.",
            "El acto tuvo lugar ayer.",
            "Además, llueve.",
            "Voy a comprobar el correo.",
        ] {
            assert_lint_count(text, SpanishAnglicisms::default(), 0);
        }
    }
}
