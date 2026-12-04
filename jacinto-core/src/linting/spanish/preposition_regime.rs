use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::Token;
use crate::expr::{Expr, ExprMap, SequenceExpr};

/// (verb, incorrect preposition, correct preposition)
static PAIRS: &[(&str, &str, &str)] = &[
    ("depende", "en", "de"),
    ("dependen", "en", "de"),
    ("consiste", "de", "en"),
    ("consisten", "de", "en"),
    ("insiste", "de", "en"),
    ("insisten", "de", "en"),
    ("confía", "de", "en"),
    ("confían", "de", "en"),
    ("soñó", "de", "con"),
    ("soñaron", "de", "con"),
    ("enamoró", "con", "de"),
    ("enamoraron", "con", "de"),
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
