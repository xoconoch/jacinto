use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::expr::{Expr, SequenceExpr};
use crate::{Punctuation, Token, TokenKind};

/// Flags `porque` at the start of a question, where `por qué` is required.
pub struct SpanishPorqueQuestion {
    expr: SequenceExpr,
}

impl Default for SpanishPorqueQuestion {
    fn default() -> Self {
        Self {
            expr: SequenceExpr::default()
                .then_kind_where(|kind| {
                    matches!(kind, TokenKind::Punctuation(Punctuation::InvertedQuestion))
                })
                .then_optional_whitespace()
                .then_any_capitalization_of("porque"),
        }
    }
}

impl ExprLinter for SpanishPorqueQuestion {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let token = matched_tokens.last()?;

        Some(Lint {
            span: token.span,
            lint_kind: LintKind::Punctuation,
            suggestions: vec![Suggestion::replace_with_match_case(
                "por qué".chars().collect(),
                token.get_ch(source),
            )],
            message: "En una pregunta, `por qué` se escribe separado y con tilde.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Corrige `¿Porque...?` a `¿Por qué...?`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishPorqueQuestion;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_porque_question() {
        assert_suggestion_result(
            "¿Porque no vienes?",
            SpanishPorqueQuestion::default(),
            "¿Por qué no vienes?",
        );
    }

    #[test]
    fn corrects_porque_question_no_space() {
        assert_suggestion_result("¿Porque?", SpanishPorqueQuestion::default(), "¿Por qué?");
    }

    #[test]
    fn corrects_porque_question_newline() {
        assert_suggestion_result(
            "¿\nPorque no vienes?",
            SpanishPorqueQuestion::default(),
            "¿\nPor qué no vienes?",
        );
    }

    #[test]
    fn corrects_uppercase_porque() {
        assert_suggestion_result(
            "¿PORQUE NO VIENES?",
            SpanishPorqueQuestion::default(),
            "¿POR QUÉ NO VIENES?",
        );
    }

    #[test]
    fn no_lint_for_accented_por_que() {
        assert_lint_count("¿Por qué no vienes?", SpanishPorqueQuestion::default(), 0);
    }

    #[test]
    fn no_lint_for_statement_porque() {
        assert_lint_count("Porque llueve.", SpanishPorqueQuestion::default(), 0);
    }

    #[test]
    fn no_lint_for_exclamation_porque() {
        assert_lint_count("¡Porque sí!", SpanishPorqueQuestion::default(), 0);
    }

    #[test]
    fn no_lint_for_relative_porque() {
        assert_lint_count("No sé porque llueve.", SpanishPorqueQuestion::default(), 0);
    }

    #[test]
    fn no_lint_for_plain_question() {
        assert_lint_count("¿Vienes?", SpanishPorqueQuestion::default(), 0);
    }

    #[test]
    fn no_lint_for_porque_inside_word() {
        assert_lint_count("¿Porquero?", SpanishPorqueQuestion::default(), 0);
    }

    #[test]
    fn no_lint_for_por_que_separate() {
        assert_lint_count("¿Por que vienes?", SpanishPorqueQuestion::default(), 0);
    }

    #[test]
    fn no_lint_for_porque_with_punctuation_between() {
        assert_lint_count("¿, porque vienes?", SpanishPorqueQuestion::default(), 0);
    }

    #[test]
    fn no_lint_for_period_before_porque() {
        assert_lint_count(
            "¿Vienes? Porque llueve.",
            SpanishPorqueQuestion::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_accented_uppercase() {
        assert_lint_count("¿POR QUÉ NO VIENES?", SpanishPorqueQuestion::default(), 0);
    }
}
