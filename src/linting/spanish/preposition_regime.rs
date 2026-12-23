use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::Token;
use crate::expr::{Expr, ExprMap, SequenceExpr};

/// (verb, incorrect preposition, correct preposition)
static PAIRS: &[(&str, &str, &str)] = &[
    ("depende", "en", "de"),
    ("dependen", "en", "de"),
    ("dependía", "en", "de"),
    ("dependían", "en", "de"),
    ("dependió", "en", "de"),
    ("dependieron", "en", "de"),
    ("depender", "en", "de"),
    ("consiste", "de", "en"),
    ("consisten", "de", "en"),
    ("consistía", "de", "en"),
    ("consistían", "de", "en"),
    ("consistió", "de", "en"),
    ("consistieron", "de", "en"),
    ("consistir", "de", "en"),
    ("insiste", "de", "en"),
    ("insisten", "de", "en"),
    ("insistía", "de", "en"),
    ("insistían", "de", "en"),
    ("insistió", "de", "en"),
    ("insistieron", "de", "en"),
    ("insistir", "de", "en"),
    ("confía", "de", "en"),
    ("confían", "de", "en"),
    ("confiaba", "de", "en"),
    ("confiaban", "de", "en"),
    ("confió", "de", "en"),
    ("confiaron", "de", "en"),
    ("confiar", "de", "en"),
    ("soñó", "de", "con"),
    ("soñaron", "de", "con"),
    ("sueña", "de", "con"),
    ("sueñan", "de", "con"),
    ("soñaba", "de", "con"),
    ("soñaban", "de", "con"),
    ("soñar", "de", "con"),
    ("enamoró", "con", "de"),
    ("enamoraron", "con", "de"),
    ("enamora", "con", "de"),
    ("enamoran", "con", "de"),
    ("enamoraba", "con", "de"),
    ("enamoraban", "con", "de"),
    ("enamorarse", "con", "de"),
    ("acuerda", "en", "de"),
    ("acuerdan", "en", "de"),
    ("acordaba", "en", "de"),
    ("acordaban", "en", "de"),
    ("acordó", "en", "de"),
    ("acordaron", "en", "de"),
    ("olvida", "en", "de"),
    ("olvidan", "en", "de"),
    ("olvidaba", "en", "de"),
    ("olvidaban", "en", "de"),
    ("olvidó", "en", "de"),
    ("olvidaron", "en", "de"),
    ("fija", "de", "en"),
    ("fijan", "de", "en"),
    ("fijaba", "de", "en"),
    ("fijaban", "de", "en"),
    ("fijó", "de", "en"),
    ("fijaron", "de", "en"),
    ("adapta", "con", "a"),
    ("adaptan", "con", "a"),
    ("adaptaba", "con", "a"),
    ("adaptaban", "con", "a"),
    ("adaptó", "con", "a"),
    ("adaptaron", "con", "a"),
    ("renuncia", "de", "a"),
    ("renuncian", "de", "a"),
    ("renunciaba", "de", "a"),
    ("renunciaban", "de", "a"),
    ("renunció", "de", "a"),
    ("renunciaron", "de", "a"),
    ("dedica", "en", "a"),
    ("dedican", "en", "a"),
    ("dedicaba", "en", "a"),
    ("dedicaban", "en", "a"),
    ("dedicó", "en", "a"),
    ("dedicaron", "en", "a"),
    ("limita", "en", "a"),
    ("limitan", "en", "a"),
    ("limitaba", "en", "a"),
    ("limitaban", "en", "a"),
    ("limitó", "en", "a"),
    ("limitaron", "en", "a"),
    ("opone", "en", "a"),
    ("oponen", "en", "a"),
    ("oponía", "en", "a"),
    ("oponían", "en", "a"),
    ("opuso", "en", "a"),
    ("opusieron", "en", "a"),
    ("resiste", "en", "a"),
    ("resisten", "en", "a"),
    ("resistía", "en", "a"),
    ("resistían", "en", "a"),
    ("resistió", "en", "a"),
    ("resistieron", "en", "a"),
    ("aspira", "de", "a"),
    ("aspiran", "de", "a"),
    ("aspiraba", "de", "a"),
    ("aspiraban", "de", "a"),
    ("aspiró", "de", "a"),
    ("aspiraron", "de", "a"),
    ("parece", "con", "a"),
    ("parecen", "con", "a"),
    ("parecía", "con", "a"),
    ("parecían", "con", "a"),
    ("pareció", "con", "a"),
    ("parecieron", "con", "a"),
];

/// Flags high-confidence verb + preposition errors.
pub struct SpanishPrepositionRegime {
    expr: ExprMap<&'static str>,
}

impl Default for SpanishPrepositionRegime {
    fn default() -> Self {
        let mut map = ExprMap::default();

        for (verb, wrong, right) in PAIRS {
            map.insert(SequenceExpr::aco(verb).t_ws().t_aco(wrong), *right);
        }

        Self { expr: map }
    }
}

impl ExprLinter for SpanishPrepositionRegime {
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
            message: "Este verbo rige otra preposición.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Corrige regímenes preposicionales como `depende en` → `depende de`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishPrepositionRegime;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_depende_en() {
        assert_suggestion_result(
            "Depende en ti.",
            SpanishPrepositionRegime::default(),
            "Depende de ti.",
        );
    }

    #[test]
    fn corrects_dependen_en() {
        assert_suggestion_result(
            "Dependen en ti.",
            SpanishPrepositionRegime::default(),
            "Dependen de ti.",
        );
    }

    #[test]
    fn corrects_consiste_de() {
        assert_suggestion_result(
            "Consiste de agua.",
            SpanishPrepositionRegime::default(),
            "Consiste en agua.",
        );
    }

    #[test]
    fn corrects_consisten_de() {
        assert_suggestion_result(
            "Consisten de piezas.",
            SpanishPrepositionRegime::default(),
            "Consisten en piezas.",
        );
    }

    #[test]
    fn corrects_insiste_de() {
        assert_suggestion_result(
            "Insiste de venir.",
            SpanishPrepositionRegime::default(),
            "Insiste en venir.",
        );
    }

    #[test]
    fn corrects_insisten_de() {
        assert_suggestion_result(
            "Insisten de venir.",
            SpanishPrepositionRegime::default(),
            "Insisten en venir.",
        );
    }

    #[test]
    fn corrects_confia_de() {
        assert_suggestion_result(
            "Confía de mí.",
            SpanishPrepositionRegime::default(),
            "Confía en mí.",
        );
    }

    #[test]
    fn corrects_confian_de() {
        assert_suggestion_result(
            "Confían de mí.",
            SpanishPrepositionRegime::default(),
            "Confían en mí.",
        );
    }

    #[test]
    fn corrects_sono_de() {
        assert_suggestion_result(
            "Soñó de ti.",
            SpanishPrepositionRegime::default(),
            "Soñó con ti.",
        );
    }

    #[test]
    fn corrects_enamoro_con() {
        assert_suggestion_result(
            "Se enamoró con ella.",
            SpanishPrepositionRegime::default(),
            "Se enamoró de ella.",
        );
    }

    #[test]
    fn no_lint_for_depende_de() {
        assert_lint_count("Depende de ti.", SpanishPrepositionRegime::default(), 0);
    }

    #[test]
    fn no_lint_for_consiste_en() {
        assert_lint_count("Consiste en agua.", SpanishPrepositionRegime::default(), 0);
    }

    #[test]
    fn no_lint_for_insiste_en() {
        assert_lint_count("Insiste en venir.", SpanishPrepositionRegime::default(), 0);
    }

    #[test]
    fn no_lint_for_confia_en() {
        assert_lint_count("Confía en mí.", SpanishPrepositionRegime::default(), 0);
    }

    #[test]
    fn no_lint_for_other_verb() {
        assert_lint_count("Piensa en ti.", SpanishPrepositionRegime::default(), 0);
    }
}
