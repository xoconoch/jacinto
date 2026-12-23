use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::Token;
use crate::expr::{Expr, ExprMap, SequenceExpr};

/// (verb phrase, required preposition)
static PAIRS: &[(&[&str], &str)] = &[
    (&["insiste"], "en"),
    (&["insisten"], "en"),
    (&["insistía"], "en"),
    (&["insistían"], "en"),
    (&["insistió"], "en"),
    (&["insistieron"], "en"),
    (&["confío"], "en"),
    (&["confías"], "en"),
    (&["confía"], "en"),
    (&["confían"], "en"),
    (&["confiaba"], "en"),
    (&["confiaban"], "en"),
    (&["confió"], "en"),
    (&["confiaron"], "en"),
    (&["se", "fija"], "en"),
    (&["se", "fijan"], "en"),
    (&["se", "fijaba"], "en"),
    (&["se", "fijó"], "en"),
    (&["trato"], "de"),
    (&["tratas"], "de"),
    (&["trata"], "de"),
    (&["tratan"], "de"),
    (&["trataba"], "de"),
    (&["trataban"], "de"),
    (&["trató"], "de"),
    (&["trataron"], "de"),
];

/// Flags queísmo with verbs that require a specific preposition before `que`.
pub struct SpanishRegimeQueismo {
    expr: ExprMap<&'static str>,
}

impl Default for SpanishRegimeQueismo {
    fn default() -> Self {
        let mut map = ExprMap::default();
        for (phrase, preposition) in PAIRS {
            map.insert(
                SequenceExpr::word_seq(phrase).t_ws().t_aco("que"),
                *preposition,
            );
        }
        Self { expr: map }
    }
}

impl ExprLinter for SpanishRegimeQueismo {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let preposition = *self.expr.lookup(0, matched_tokens, source)?;
        let que = matched_tokens.last()?;
        Some(Lint {
            span: que.span,
            lint_kind: LintKind::Grammar,
            suggestions: vec![Suggestion::replace_with_match_case(
                format!("{preposition} que").chars().collect(),
                que.get_ch(source),
            )],
            message: format!("Este verbo rige `{preposition} que`."),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Corrige queísmo de régimen: `insiste que` → `insiste en que`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishRegimeQueismo;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_insiste_que() {
        assert_suggestion_result(
            "Insiste que vayamos.",
            SpanishRegimeQueismo::default(),
            "Insiste en que vayamos.",
        );
    }

    #[test]
    fn corrects_confia_que() {
        assert_suggestion_result(
            "Confío que salga bien.",
            SpanishRegimeQueismo::default(),
            "Confío en que salga bien.",
        );
    }

    #[test]
    fn corrects_se_fija_que() {
        assert_suggestion_result(
            "Se fijó que faltaba algo.",
            SpanishRegimeQueismo::default(),
            "Se fijó en que faltaba algo.",
        );
    }

    #[test]
    fn corrects_trata_que() {
        assert_suggestion_result(
            "Trato que estés cómodo.",
            SpanishRegimeQueismo::default(),
            "Trato de que estés cómodo.",
        );
    }

    #[test]
    fn no_lint_for_correct_regime() {
        for text in [
            "Insiste en que vayamos.",
            "Confío en que salga bien.",
            "Se fijó en que faltaba algo.",
            "Trato de que estés cómodo.",
        ] {
            assert_lint_count(text, SpanishRegimeQueismo::default(), 0);
        }
    }

    #[test]
    fn no_lint_for_other_verb() {
        assert_lint_count("Pienso que es tarde.", SpanishRegimeQueismo::default(), 0);
    }
}
