use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::Token;
use crate::TokenStringExt;
use crate::expr::{Expr, ExprMap, SequenceExpr};

/// Common redundant Spanish expressions and their concise replacements.
static REDUNDANCIES: &[(&[&str], &str)] = &[
    (&["subir", "arriba"], "subir"),
    (&["bajar", "abajo"], "bajar"),
    (&["entrar", "dentro"], "entrar"),
    (&["salir", "fuera"], "salir"),
    (&["volver", "a", "repetir"], "repetir"),
    (&["repetir", "de", "nuevo"], "repetir"),
    (&["más", "mejor"], "mejor"),
    (&["más", "peor"], "peor"),
    (&["muy", "óptimo"], "óptimo"),
    (&["muy", "perfecto"], "perfecto"),
    (&["principal", "protagonista"], "protagonista"),
    (&["prever", "con", "antelación"], "prever"),
    (&["colaborar", "juntos"], "colaborar"),
    (&["compartir", "en", "común"], "compartir"),
    (&["actualmente", "en", "la", "actualidad"], "actualmente"),
    (&["periodo", "de", "tiempo"], "periodo"),
    (&["rondar", "alrededor", "de"], "rondar"),
    (&["reiterar", "de", "nuevo"], "reiterar"),
];

/// Flags common redundant expressions and suggests the concise form.
pub struct SpanishRedundancy {
    expr: ExprMap<&'static str>,
}

impl Default for SpanishRedundancy {
    fn default() -> Self {
        let mut map = ExprMap::default();

        for (phrase, replacement) in REDUNDANCIES {
            map.insert(SequenceExpr::word_seq(*phrase), *replacement);
        }

        Self { expr: map }
    }
}

impl ExprLinter for SpanishRedundancy {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let replacement = *self.expr.lookup(0, matched_tokens, source)?;
        let span = matched_tokens[0..].span()?;

        Some(Lint {
            span,
            lint_kind: LintKind::Redundancy,
            suggestions: vec![Suggestion::replace_with_match_case(
                replacement.chars().collect(),
                span.get_content(source),
            )],
            message: "La expresión es redundante.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Señala expresiones redundantes como `subir arriba` o `más mejor`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishRedundancy;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_subir_arriba() {
        assert_suggestion_result(
            "Vamos a subir arriba.",
            SpanishRedundancy::default(),
            "Vamos a subir.",
        );
    }

    #[test]
    fn corrects_bajar_abajo() {
        assert_suggestion_result(
            "Voy a bajar abajo.",
            SpanishRedundancy::default(),
            "Voy a bajar.",
        );
    }

    #[test]
    fn corrects_entrar_dentro() {
        assert_suggestion_result(
            "Voy a entrar dentro.",
            SpanishRedundancy::default(),
            "Voy a entrar.",
        );
    }

    #[test]
    fn corrects_salir_fuera() {
        assert_suggestion_result(
            "Voy a salir fuera.",
            SpanishRedundancy::default(),
            "Voy a salir.",
        );
    }

    #[test]
    fn corrects_volver_a_repetir() {
        assert_suggestion_result(
            "No quiero volver a repetir.",
            SpanishRedundancy::default(),
            "No quiero repetir.",
        );
    }

    #[test]
    fn corrects_repetir_de_nuevo() {
        assert_suggestion_result(
            "Voy a repetir de nuevo.",
            SpanishRedundancy::default(),
            "Voy a repetir.",
        );
    }

    #[test]
    fn corrects_mas_mejor() {
        assert_suggestion_result("Es más mejor.", SpanishRedundancy::default(), "Es mejor.");
    }

    #[test]
    fn corrects_mas_peor() {
        assert_suggestion_result("Es más peor.", SpanishRedundancy::default(), "Es peor.");
    }

    #[test]
    fn corrects_muy_optimo() {
        assert_suggestion_result("Es muy óptimo.", SpanishRedundancy::default(), "Es óptimo.");
    }

    #[test]
    fn corrects_principal_protagonista() {
        assert_suggestion_result(
            "Es el principal protagonista.",
            SpanishRedundancy::default(),
            "Es el protagonista.",
        );
    }

    #[test]
    fn corrects_prever_con_antelacion() {
        assert_suggestion_result(
            "Hay que prever con antelación.",
            SpanishRedundancy::default(),
            "Hay que prever.",
        );
    }

    #[test]
    fn corrects_colaborar_juntos() {
        assert_suggestion_result(
            "Vamos a colaborar juntos.",
            SpanishRedundancy::default(),
            "Vamos a colaborar.",
        );
    }

    #[test]
    fn corrects_compartir_en_comun() {
        assert_suggestion_result(
            "Vamos a compartir en común.",
            SpanishRedundancy::default(),
            "Vamos a compartir.",
        );
    }

    #[test]
    fn corrects_actualmente_en_la_actualidad() {
        assert_suggestion_result(
            "Actualmente en la actualidad, llueve.",
            SpanishRedundancy::default(),
            "Actualmente, llueve.",
        );
    }

    #[test]
    fn corrects_periodo_de_tiempo() {
        assert_suggestion_result(
            "Fue un periodo de tiempo largo.",
            SpanishRedundancy::default(),
            "Fue un periodo largo.",
        );
    }

    #[test]
    fn no_lint_for_clean_phrase() {
        assert_lint_count("Voy a subir.", SpanishRedundancy::default(), 0);
    }

    #[test]
    fn no_lint_for_mas_mejor_separated() {
        assert_lint_count("Más y mejor.", SpanishRedundancy::default(), 0);
    }
}
