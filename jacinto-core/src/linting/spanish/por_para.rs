use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::expr::{Expr, ExprMap, SequenceExpr};
use crate::{Token, TokenStringExt};

/// Fixed expressions where `por` must replace `para` (or vice versa).
static PAIRS: &[(&[&str], &str)] = &[
    (&["gracias", "para"], "gracias por"),
    (&["disculpa", "para"], "disculpa por"),
    (&["disculpas", "para"], "disculpas por"),
    (&["perdón", "para"], "perdón por"),
    (&["felicidades", "para"], "felicidades por"),
    (&["felicitaciones", "para"], "felicitaciones por"),
    (&["por", "lo", "tanto"], ""),
    (&["para", "lo", "tanto"], "por lo tanto"),
    (&["por", "supuesto"], ""),
    (&["para", "supuesto"], "por supuesto"),
    (&["por", "ejemplo"], ""),
    (&["para", "ejemplo"], "por ejemplo"),
    (&["por", "fin"], ""),
    (&["para", "fin"], "por fin"),
    (&["por", "lo", "menos"], ""),
    (&["para", "lo", "menos"], "por lo menos"),
    (&["por", "desgracia"], ""),
    (&["para", "desgracia"], "por desgracia"),
    (&["por", "suerte"], ""),
    (&["para", "suerte"], "por suerte"),
];

/// Flags fixed `para` expressions that require `por` and a few reverse cases.
pub struct SpanishPorPara {
    expr: ExprMap<&'static str>,
}

impl Default for SpanishPorPara {
    fn default() -> Self {
        let mut map = ExprMap::default();
        for (words, replacement) in PAIRS {
            if replacement.is_empty() {
                continue;
            }
            map.insert(SequenceExpr::word_seq(words), *replacement);
        }
        Self { expr: map }
    }
}

impl ExprLinter for SpanishPorPara {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let replacement = *self.expr.lookup(0, matched_tokens, source)?;
        let span = matched_tokens[0..].span()?;
        Some(Lint {
            span,
            lint_kind: LintKind::WordChoice,
            suggestions: vec![Suggestion::replace_with_match_case(
                replacement.chars().collect(),
                span.get_content(source),
            )],
            message: "La expresión fija usa otra preposición.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Corrige usos fijos de `por` y `para`: `gracias para` → `gracias por`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishPorPara;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_gracias_para() {
        assert_suggestion_result(
            "Gracias para venir.",
            SpanishPorPara::default(),
            "Gracias por venir.",
        );
    }

    #[test]
    fn corrects_disculpa_para() {
        assert_suggestion_result(
            "Disculpa para el retraso.",
            SpanishPorPara::default(),
            "Disculpa por el retraso.",
        );
    }

    #[test]
    fn corrects_perdon_para() {
        assert_suggestion_result(
            "Perdón para el ruido.",
            SpanishPorPara::default(),
            "Perdón por el ruido.",
        );
    }

    #[test]
    fn corrects_para_lo_tanto() {
        assert_suggestion_result(
            "Para lo tanto, no voy.",
            SpanishPorPara::default(),
            "Por lo tanto, no voy.",
        );
    }

    #[test]
    fn corrects_para_supuesto() {
        assert_suggestion_result(
            "Para supuesto, iré.",
            SpanishPorPara::default(),
            "Por supuesto, iré.",
        );
    }

    #[test]
    fn corrects_para_ejemplo() {
        assert_suggestion_result(
            "Para ejemplo, esto.",
            SpanishPorPara::default(),
            "Por ejemplo, esto.",
        );
    }

    #[test]
    fn corrects_para_fin() {
        assert_suggestion_result(
            "Para fin, llegó.",
            SpanishPorPara::default(),
            "Por fin, llegó.",
        );
    }

    #[test]
    fn corrects_para_suerte() {
        assert_suggestion_result(
            "Para suerte, no llovió.",
            SpanishPorPara::default(),
            "Por suerte, no llovió.",
        );
    }

    #[test]
    fn no_lint_for_correct_por() {
        for text in [
            "Gracias por venir.",
            "Disculpa por el retraso.",
            "Por lo tanto, no voy.",
            "Por supuesto, iré.",
            "Por ejemplo, esto.",
            "Por fin, llegó.",
            "Por suerte, no llovió.",
        ] {
            assert_lint_count(text, SpanishPorPara::default(), 0);
        }
    }

    #[test]
    fn no_lint_for_purpose_para() {
        assert_lint_count("Estudio para aprobar.", SpanishPorPara::default(), 0);
    }
}
