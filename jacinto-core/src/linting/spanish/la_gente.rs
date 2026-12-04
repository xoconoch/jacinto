use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind};
use crate::expr::{Expr, SequenceExpr};
use crate::{GrammaticalNumber, Token};

/// Flags plural verbs with the collective singular `la gente`.
pub struct SpanishLaGente {
    expr: SequenceExpr,
}

impl Default for SpanishLaGente {
    fn default() -> Self {
        Self {
            expr: SequenceExpr::word_set(&["la"])
                .t_ws()
                .t_aco("gente")
                .t_ws()
                .then_any_word(),
        }
    }
}

impl ExprLinter for SpanishLaGente {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], _source: &[char]) -> Option<Lint> {
        let verb = matched_tokens.last()?;
        let metadata = verb.kind.as_word()?.as_ref()?;
        let spanish = metadata.verb?.spanish?;

        if spanish.number != Some(GrammaticalNumber::Plural) {
            return None;
        }

        Some(Lint {
            span: verb.span,
            lint_kind: LintKind::Agreement,
            suggestions: Vec::new(),
            message: "`La gente` es singular y exige un verbo en singular.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Concuerda `la gente` con un verbo en singular."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishLaGente;
    use crate::linting::tests::assert_lint_count;

    #[test]
    fn lints_gente_piensan() {
        assert_lint_count(
            "La gente piensan que es fácil.",
            SpanishLaGente::default(),
            1,
        );
    }

    #[test]
    fn lints_gente_son() {
        assert_lint_count("La gente son amables.", SpanishLaGente::default(), 1);
    }

    #[test]
    fn lints_gente_viven() {
        assert_lint_count("La gente viven aquí.", SpanishLaGente::default(), 1);
    }

    #[test]
    fn lints_gente_tienen() {
        assert_lint_count("La gente tienen razón.", SpanishLaGente::default(), 1);
    }

    #[test]
    fn lints_gente_hacen() {
        assert_lint_count("La gente hacen ruido.", SpanishLaGente::default(), 1);
    }

    #[test]
    fn lints_gente_van() {
        assert_lint_count("La gente van al mercado.", SpanishLaGente::default(), 1);
    }

    #[test]
    fn lints_gente_estan() {
        assert_lint_count("La gente están contentos.", SpanishLaGente::default(), 1);
    }

    #[test]
    fn lints_gente_hablan() {
        assert_lint_count("La gente hablan mucho.", SpanishLaGente::default(), 1);
    }

    #[test]
    fn no_lint_for_gente_piensa() {
        assert_lint_count(
            "La gente piensa que es fácil.",
            SpanishLaGente::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_gente_es() {
        assert_lint_count("La gente es amable.", SpanishLaGente::default(), 0);
    }

    #[test]
    fn no_lint_for_gente_vive() {
        assert_lint_count("La gente vive aquí.", SpanishLaGente::default(), 0);
    }

    #[test]
    fn no_lint_for_gente_tiene() {
        assert_lint_count("La gente tiene razón.", SpanishLaGente::default(), 0);
    }

    #[test]
    fn no_lint_for_gente_hace() {
        assert_lint_count("La gente hace ruido.", SpanishLaGente::default(), 0);
    }

    #[test]
    fn no_lint_for_gente_va() {
        assert_lint_count("La gente va al mercado.", SpanishLaGente::default(), 0);
    }

    #[test]
    fn no_lint_for_gente_esta() {
        assert_lint_count("La gente está contenta.", SpanishLaGente::default(), 0);
    }

    #[test]
    fn no_lint_for_gente_habla() {
        assert_lint_count("La gente habla mucho.", SpanishLaGente::default(), 0);
    }
}
