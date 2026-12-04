use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::Token;
use crate::TokenStringExt;
use crate::expr::{Expr, ExprMap, SequenceExpr};

static PAIRS: &[(&[&str], &str)] = &[
    (&["hacer", "una", "pregunta"], "preguntar"),
    (&["hacer", "una", "llamada"], "llamar"),
    (&["hacer", "una", "decisión"], "decidir"),
    (&["hacer", "un", "análisis"], "analizar"),
    (&["hacer", "una", "investigación"], "investigar"),
    (&["hacer", "una", "contribución"], "contribuir"),
    (&["hacer", "una", "sugerencia"], "sugerir"),
    (&["hacer", "una", "comparación"], "comparar"),
    (&["hacer", "una", "elección"], "elegir"),
    (&["hacer", "un", "cambio"], "cambiar"),
    (&["dar", "un", "paseo"], "pasear"),
    (&["dar", "una", "respuesta"], "responder"),
    (&["dar", "un", "consejo"], "aconsejar"),
    (&["tener", "la", "capacidad", "de"], "poder"),
    (&["tengo", "la", "capacidad", "de"], "puedo"),
    (&["tienes", "la", "capacidad", "de"], "puedes"),
    (&["tiene", "la", "capacidad", "de"], "puede"),
    (&["tenemos", "la", "capacidad", "de"], "podemos"),
    (&["tienen", "la", "capacidad", "de"], "pueden"),
];

/// Flags light-verb constructions with a more direct verb alternative.
pub struct SpanishLightVerb {
    expr: ExprMap<&'static str>,
}

impl Default for SpanishLightVerb {
    fn default() -> Self {
        let mut map = ExprMap::default();
        for (phrase, replacement) in PAIRS {
            map.insert(SequenceExpr::word_seq(phrase), *replacement);
        }
        Self { expr: map }
    }
}

impl ExprLinter for SpanishLightVerb {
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
            message: "Hay un verbo más directo para esta expresión.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Sugiere verbos directos en lugar de construcciones con `hacer`, `dar` o `tener`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishLightVerb;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_hacer_una_pregunta() {
        assert_suggestion_result(
            "Voy a hacer una pregunta.",
            SpanishLightVerb::default(),
            "Voy a preguntar.",
        );
    }

    #[test]
    fn corrects_hacer_una_llamada() {
        assert_suggestion_result(
            "Voy a hacer una llamada.",
            SpanishLightVerb::default(),
            "Voy a llamar.",
        );
    }

    #[test]
    fn corrects_hacer_una_decision() {
        assert_suggestion_result(
            "Hay que hacer una decisión.",
            SpanishLightVerb::default(),
            "Hay que decidir.",
        );
    }

    #[test]
    fn corrects_dar_un_paseo() {
        assert_suggestion_result(
            "Vamos a dar un paseo.",
            SpanishLightVerb::default(),
            "Vamos a pasear.",
        );
    }

    #[test]
    fn corrects_dar_una_respuesta() {
        assert_suggestion_result(
            "Voy a dar una respuesta.",
            SpanishLightVerb::default(),
            "Voy a responder.",
        );
    }

    #[test]
    fn corrects_tener_la_capacidad_de() {
        assert_suggestion_result(
            "Tengo la capacidad de ayudar.",
            SpanishLightVerb::default(),
            "Puedo ayudar.",
        );
    }

    #[test]
    fn no_lint_for_direct_verb() {
        assert_lint_count("Voy a preguntar.", SpanishLightVerb::default(), 0);
    }
}
