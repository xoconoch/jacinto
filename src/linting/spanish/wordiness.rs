use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::Token;
use crate::TokenStringExt;
use crate::expr::{Expr, ExprMap, SequenceExpr};

static PAIRS: &[(&[&str], &str)] = &[
    (&["en", "el", "día", "de", "hoy"], "hoy"),
    (&["en", "el", "momento", "actual"], "ahora"),
    (&["en", "la", "actualidad"], "ahora"),
    (&["debido", "al", "hecho", "de", "que"], "porque"),
    (&["a", "pesar", "del", "hecho", "de", "que"], "aunque"),
    (&["en", "el", "caso", "de", "que"], "si"),
    (&["con", "el", "fin", "de"], "para"),
    (&["a", "fin", "de"], "para"),
    (&["con", "el", "objetivo", "de"], "para"),
    (&["en", "relación", "con"], "sobre"),
    (&["por", "lo", "que", "respecta", "a"], "sobre"),
    (&["la", "mayoría", "de", "las", "veces"], "casi siempre"),
    (&["el", "hecho", "de", "que"], "que"),
    (&["cabe", "destacar", "que"], "destaca que"),
];

/// Flags wordy phrases and suggests concise alternatives.
pub struct SpanishWordiness {
    expr: ExprMap<&'static str>,
}

impl Default for SpanishWordiness {
    fn default() -> Self {
        let mut map = ExprMap::default();
        for (phrase, replacement) in PAIRS {
            map.insert(SequenceExpr::word_seq(phrase), *replacement);
        }
        Self { expr: map }
    }
}

impl ExprLinter for SpanishWordiness {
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
            message: "La expresión se puede decir de forma más directa.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Sugiere alternativas concisas a expresiones recargadas."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishWordiness;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_en_el_dia_de_hoy() {
        assert_suggestion_result(
            "En el día de hoy, llueve.",
            SpanishWordiness::default(),
            "Hoy, llueve.",
        );
    }

    #[test]
    fn corrects_en_la_actualidad() {
        assert_suggestion_result(
            "En la actualidad, llueve.",
            SpanishWordiness::default(),
            "Ahora, llueve.",
        );
    }

    #[test]
    fn corrects_debido_al_hecho_de_que() {
        assert_suggestion_result(
            "No voy debido al hecho de que llueve.",
            SpanishWordiness::default(),
            "No voy porque llueve.",
        );
    }

    #[test]
    fn corrects_a_pesar_del_hecho_de_que() {
        assert_suggestion_result(
            "Salgo a pesar del hecho de que llueve.",
            SpanishWordiness::default(),
            "Salgo aunque llueve.",
        );
    }

    #[test]
    fn corrects_con_el_fin_de() {
        assert_suggestion_result(
            "Estudio con el fin de aprobar.",
            SpanishWordiness::default(),
            "Estudio para aprobar.",
        );
    }

    #[test]
    fn corrects_en_relacion_con() {
        assert_suggestion_result(
            "Hablamos en relación con el tema.",
            SpanishWordiness::default(),
            "Hablamos sobre el tema.",
        );
    }

    #[test]
    fn corrects_el_hecho_de_que() {
        assert_suggestion_result(
            "El hecho de que llueva no importa.",
            SpanishWordiness::default(),
            "Que llueva no importa.",
        );
    }

    #[test]
    fn no_lint_for_direct_phrase() {
        assert_lint_count("Hoy llueve.", SpanishWordiness::default(), 0);
    }
}
