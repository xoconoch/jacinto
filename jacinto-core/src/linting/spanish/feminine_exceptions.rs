use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::CharStringExt;
use crate::Token;
use crate::expr::{Expr, SequenceExpr};

static ARTICLES: &[&str] = &["el", "la", "un", "una", "los", "las", "unos", "unas"];

/// Common feminine nouns that end in `-o`.
static NOUNS: &[&str] = &[
    "mano", "manos", "moto", "motos", "foto", "fotos", "libido", "libidos", "dinamo", "dinamos",
    "magneto", "magnetos", "virago", "viragos",
];

/// Flags masculine-looking articles before common feminine `-o` nouns.
pub struct SpanishFeminineExceptions {
    expr: SequenceExpr,
}

impl Default for SpanishFeminineExceptions {
    fn default() -> Self {
        Self {
            expr: SequenceExpr::word_set(ARTICLES).t_ws().then_word_set(NOUNS),
        }
    }
}

impl ExprLinter for SpanishFeminineExceptions {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let article = matched_tokens.first()?;
        let text = article.get_ch(source);

        let replacement = if text.eq_str("el") {
            "la"
        } else if text.eq_str("un") {
            "una"
        } else if text.eq_str("los") {
            "las"
        } else if text.eq_str("unos") {
            "unas"
        } else {
            return None;
        };

        Some(Lint {
            span: article.span,
            lint_kind: LintKind::Agreement,
            suggestions: vec![Suggestion::replace_with_match_case(
                replacement.chars().collect(),
                text,
            )],
            message: "Este sustantivo es femenino aunque termine en `-o`.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Concuerda el artículo con sustantivos femeninos terminados en `-o`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishFeminineExceptions;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_el_mano() {
        assert_suggestion_result(
            "El mano está sucio.",
            SpanishFeminineExceptions::default(),
            "La mano está sucio.",
        );
    }

    #[test]
    fn corrects_un_mano() {
        assert_suggestion_result(
            "Tengo un mano.",
            SpanishFeminineExceptions::default(),
            "Tengo una mano.",
        );
    }

    #[test]
    fn corrects_el_moto() {
        assert_suggestion_result(
            "El moto es rápida.",
            SpanishFeminineExceptions::default(),
            "La moto es rápida.",
        );
    }

    #[test]
    fn corrects_un_moto() {
        assert_suggestion_result(
            "Quiero un moto.",
            SpanishFeminineExceptions::default(),
            "Quiero una moto.",
        );
    }

    #[test]
    fn corrects_el_foto() {
        assert_suggestion_result(
            "El foto es antigua.",
            SpanishFeminineExceptions::default(),
            "La foto es antigua.",
        );
    }

    #[test]
    fn corrects_un_foto() {
        assert_suggestion_result(
            "Voy a sacar un foto.",
            SpanishFeminineExceptions::default(),
            "Voy a sacar una foto.",
        );
    }

    #[test]
    fn corrects_el_libido() {
        assert_suggestion_result(
            "El libido es alta.",
            SpanishFeminineExceptions::default(),
            "La libido es alta.",
        );
    }

    #[test]
    fn corrects_el_dinamo() {
        assert_suggestion_result(
            "El dinamo gira.",
            SpanishFeminineExceptions::default(),
            "La dinamo gira.",
        );
    }

    #[test]
    fn corrects_los_manos() {
        assert_suggestion_result(
            "Los manos están sucios.",
            SpanishFeminineExceptions::default(),
            "Las manos están sucios.",
        );
    }

    #[test]
    fn corrects_unos_manos() {
        assert_suggestion_result(
            "Unos manos sucias.",
            SpanishFeminineExceptions::default(),
            "Unas manos sucias.",
        );
    }

    #[test]
    fn no_lint_for_la_mano() {
        assert_lint_count(
            "La mano está sucia.",
            SpanishFeminineExceptions::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_una_mano() {
        assert_lint_count("Tengo una mano.", SpanishFeminineExceptions::default(), 0);
    }

    #[test]
    fn no_lint_for_las_manos() {
        assert_lint_count(
            "Las manos están sucias.",
            SpanishFeminineExceptions::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_el_libro() {
        assert_lint_count(
            "El libro es bueno.",
            SpanishFeminineExceptions::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_la_casa() {
        assert_lint_count(
            "La casa es grande.",
            SpanishFeminineExceptions::default(),
            0,
        );
    }
}
