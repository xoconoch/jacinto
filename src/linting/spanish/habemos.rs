use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::Token;
use crate::expr::{Expr, SequenceExpr};

/// Flags the nonstandard first-person plural `habemos`.
pub struct SpanishHabemos {
    expr: SequenceExpr,
}

impl Default for SpanishHabemos {
    fn default() -> Self {
        Self {
            expr: SequenceExpr::aco("habemos"),
        }
    }
}

impl ExprLinter for SpanishHabemos {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let token = matched_tokens.first()?;

        Some(Lint {
            span: token.span,
            lint_kind: LintKind::Grammar,
            suggestions: vec![Suggestion::replace_with_match_case(
                "hemos".chars().collect(),
                token.get_ch(source),
            )],
            message: "La primera persona del plural de `haber` es `hemos`.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Corrige el uso no estándar de `habemos` a `hemos`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishHabemos;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_habemos_terminado() {
        assert_suggestion_result(
            "Habemos terminado.",
            SpanishHabemos::default(),
            "Hemos terminado.",
        );
    }

    #[test]
    fn corrects_habemos_visto() {
        assert_suggestion_result(
            "Habemos visto la película.",
            SpanishHabemos::default(),
            "Hemos visto la película.",
        );
    }

    #[test]
    fn corrects_habemos_llegado() {
        assert_suggestion_result(
            "Habemos llegado tarde.",
            SpanishHabemos::default(),
            "Hemos llegado tarde.",
        );
    }

    #[test]
    fn corrects_habemos_comido() {
        assert_suggestion_result(
            "Habemos comido.",
            SpanishHabemos::default(),
            "Hemos comido.",
        );
    }

    #[test]
    fn corrects_habemos_hablado() {
        assert_suggestion_result(
            "Habemos hablado.",
            SpanishHabemos::default(),
            "Hemos hablado.",
        );
    }

    #[test]
    fn corrects_habemos_hecho() {
        assert_suggestion_result(
            "Habemos hecho mucho.",
            SpanishHabemos::default(),
            "Hemos hecho mucho.",
        );
    }

    #[test]
    fn corrects_habemos_dicho() {
        assert_suggestion_result(
            "Habemos dicho la verdad.",
            SpanishHabemos::default(),
            "Hemos dicho la verdad.",
        );
    }

    #[test]
    fn corrects_habemos_aprendido() {
        assert_suggestion_result(
            "Habemos aprendido.",
            SpanishHabemos::default(),
            "Hemos aprendido.",
        );
    }

    #[test]
    fn corrects_habemos_podido() {
        assert_suggestion_result(
            "Habemos podido.",
            SpanishHabemos::default(),
            "Hemos podido.",
        );
    }

    #[test]
    fn corrects_uppercase() {
        assert_suggestion_result(
            "HABEMOS TERMINADO.",
            SpanishHabemos::default(),
            "HEMOS TERMINADO.",
        );
    }

    #[test]
    fn no_lint_for_hemos() {
        assert_lint_count("Hemos terminado.", SpanishHabemos::default(), 0);
    }

    #[test]
    fn no_lint_for_habeis() {
        assert_lint_count("Habéis terminado.", SpanishHabemos::default(), 0);
    }

    #[test]
    fn no_lint_for_han() {
        assert_lint_count("Han terminado.", SpanishHabemos::default(), 0);
    }

    #[test]
    fn no_lint_for_haber() {
        assert_lint_count("Debe haber terminado.", SpanishHabemos::default(), 0);
    }

    #[test]
    fn no_lint_for_habemos_inside_word() {
        assert_lint_count("Los habemosos.", SpanishHabemos::default(), 0);
    }
}
