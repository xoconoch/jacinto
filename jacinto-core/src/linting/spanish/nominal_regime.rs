use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::Token;
use crate::expr::{Expr, ExprMap, SequenceExpr};

/// (adjective/noun, wrong preposition, correct preposition)
static PAIRS: &[(&str, &str, &str)] = &[
    ("dependiente", "en", "de"),
    ("dependientes", "en", "de"),
    ("consciente", "en", "de"),
    ("conscientes", "en", "de"),
    ("capaz", "en", "de"),
    ("capaces", "en", "de"),
    ("incapaz", "en", "de"),
    ("incapaces", "en", "de"),
    ("orgulloso", "en", "de"),
    ("orgullosa", "en", "de"),
    ("orgullosos", "en", "de"),
    ("orgullosas", "en", "de"),
    ("culpable", "por", "de"),
    ("culpables", "por", "de"),
    ("interesado", "de", "en"),
    ("interesada", "de", "en"),
    ("interesados", "de", "en"),
    ("interesadas", "de", "en"),
    ("dispuesto", "de", "a"),
    ("dispuesta", "de", "a"),
    ("dispuestos", "de", "a"),
    ("dispuestas", "de", "a"),
    ("listo", "de", "para"),
    ("lista", "de", "para"),
    ("listos", "de", "para"),
    ("listas", "de", "para"),
    ("propenso", "de", "a"),
    ("propensa", "de", "a"),
    ("propensos", "de", "a"),
    ("propensas", "de", "a"),
    ("contrario", "de", "a"),
    ("contraria", "de", "a"),
    ("contrarios", "de", "a"),
    ("contrarias", "de", "a"),
    ("favorable", "de", "a"),
    ("favorables", "de", "a"),
    ("similar", "de", "a"),
    ("similares", "de", "a"),
    ("lleno", "con", "de"),
    ("llena", "con", "de"),
    ("llenos", "con", "de"),
    ("llenas", "con", "de"),
    ("vacío", "en", "de"),
    ("vacía", "en", "de"),
    ("vacíos", "en", "de"),
    ("vacías", "en", "de"),
    ("basado", "de", "en"),
    ("basada", "de", "en"),
    ("basados", "de", "en"),
    ("basadas", "de", "en"),
    ("centrado", "de", "en"),
    ("centrada", "de", "en"),
    ("centrados", "de", "en"),
    ("centradas", "de", "en"),
    ("especializado", "de", "en"),
    ("especializada", "de", "en"),
    ("especializados", "de", "en"),
    ("especializadas", "de", "en"),
    ("experto", "de", "en"),
    ("experta", "de", "en"),
    ("expertos", "de", "en"),
    ("expertas", "de", "en"),
    ("fiel", "con", "a"),
    ("fieles", "con", "a"),
    ("adicto", "de", "a"),
    ("adicta", "de", "a"),
    ("adictos", "de", "a"),
    ("adictas", "de", "a"),
    ("acostumbrado", "de", "a"),
    ("acostumbrada", "de", "a"),
    ("acostumbrados", "de", "a"),
    ("acostumbradas", "de", "a"),
    ("obligado", "de", "a"),
    ("obligada", "de", "a"),
    ("obligados", "de", "a"),
    ("obligadas", "de", "a"),
];

/// Flags high-confidence nominal and adjectival prepositional régime errors.
pub struct SpanishNominalRegime {
    expr: ExprMap<&'static str>,
}

impl Default for SpanishNominalRegime {
    fn default() -> Self {
        let mut map = ExprMap::default();
        for (word, wrong, right) in PAIRS {
            map.insert(SequenceExpr::aco(word).t_ws().t_aco(wrong), *right);
        }
        Self { expr: map }
    }
}

impl ExprLinter for SpanishNominalRegime {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let replacement = *self.expr.lookup(0, matched_tokens, source)?;
        let preposition = matched_tokens.last()?;
        Some(Lint {
            span: preposition.span,
            lint_kind: LintKind::Usage,
            suggestions: vec![Suggestion::replace_with_match_case(
                replacement.chars().collect(),
                preposition.get_ch(source),
            )],
            message: "Este adjetivo o sustantivo rige otra preposición.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Corrige regímenes nominales y adjetivales: `dependiente en` → `dependiente de`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishNominalRegime;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_dependiente_en() {
        assert_suggestion_result(
            "Es dependiente en su familia.",
            SpanishNominalRegime::default(),
            "Es dependiente de su familia.",
        );
    }

    #[test]
    fn corrects_consciente_en() {
        assert_suggestion_result(
            "Es consciente en un riesgo.",
            SpanishNominalRegime::default(),
            "Es consciente de un riesgo.",
        );
    }

    #[test]
    fn corrects_capaz_en() {
        assert_suggestion_result(
            "Es capaz en hacerlo.",
            SpanishNominalRegime::default(),
            "Es capaz de hacerlo.",
        );
    }

    #[test]
    fn corrects_orgulloso_en() {
        assert_suggestion_result(
            "Está orgulloso en su trabajo.",
            SpanishNominalRegime::default(),
            "Está orgulloso de su trabajo.",
        );
    }

    #[test]
    fn corrects_interesado_de() {
        assert_suggestion_result(
            "Está interesado de aprender.",
            SpanishNominalRegime::default(),
            "Está interesado en aprender.",
        );
    }

    #[test]
    fn corrects_dispuesto_de() {
        assert_suggestion_result(
            "Está dispuesto de ayudar.",
            SpanishNominalRegime::default(),
            "Está dispuesto a ayudar.",
        );
    }

    #[test]
    fn corrects_basado_de() {
        assert_suggestion_result(
            "Está basado de hechos reales.",
            SpanishNominalRegime::default(),
            "Está basado en hechos reales.",
        );
    }

    #[test]
    fn corrects_fiel_con() {
        assert_suggestion_result(
            "Es fiel con sus principios.",
            SpanishNominalRegime::default(),
            "Es fiel a sus principios.",
        );
    }

    #[test]
    fn corrects_acostumbrado_de() {
        assert_suggestion_result(
            "Está acostumbrado de madrugar.",
            SpanishNominalRegime::default(),
            "Está acostumbrado a madrugar.",
        );
    }

    #[test]
    fn no_lint_for_correct_regime() {
        for text in [
            "Es dependiente de su familia.",
            "Es consciente del riesgo.",
            "Es capaz de hacerlo.",
            "Está orgulloso de su trabajo.",
            "Está interesado en aprender.",
            "Está dispuesto a ayudar.",
            "Está basado en hechos reales.",
            "Es fiel a sus principios.",
            "Está acostumbrado a madrugar.",
        ] {
            assert_lint_count(text, SpanishNominalRegime::default(), 0);
        }
    }

    #[test]
    fn no_lint_for_other_word() {
        assert_lint_count("Piensa en ti.", SpanishNominalRegime::default(), 0);
    }
}
