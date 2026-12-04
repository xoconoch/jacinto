use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::CharStringExt;
use crate::Token;
use crate::expr::{Expr, SequenceExpr};

/// Singular articles used before feminine nouns that begin with stressed `a`/`ha`.
static ARTICLES: &[&str] = &["la", "una"];

/// Feminine nouns that take `el`/`un` in the singular.
static NOUNS: &[&str] = &[
    "agua", "águila", "aula", "ala", "alma", "arma", "hambre", "hada", "hacha", "área", "ánima",
    "asa", "asta", "haba", "ánfora", "áncora", "álgebra", "alga", "alba",
];

/// Flags `la`/`una` before feminine nouns that require `el`/`un` in the singular.
pub struct SpanishElAgua {
    expr: SequenceExpr,
}

impl Default for SpanishElAgua {
    fn default() -> Self {
        Self {
            expr: SequenceExpr::word_set(ARTICLES).t_ws().then_word_set(NOUNS),
        }
    }
}

impl ExprLinter for SpanishElAgua {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let article = matched_tokens.first()?;
        let text = article.get_ch(source);

        let replacement = if text.eq_str("la") {
            "el"
        } else if text.eq_str("una") {
            "un"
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
            message: "Estos femeninos llevan `el`/`un` en singular por comenzar con `a` tónica."
                .to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Usa `el agua`, `el águila`, `el aula`, etc. en singular."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishElAgua;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_la_agua() {
        assert_suggestion_result(
            "La agua está fría.",
            SpanishElAgua::default(),
            "El agua está fría.",
        );
    }

    #[test]
    fn corrects_una_agua() {
        assert_suggestion_result(
            "Quiero una agua.",
            SpanishElAgua::default(),
            "Quiero un agua.",
        );
    }

    #[test]
    fn corrects_la_aguila() {
        assert_suggestion_result(
            "La águila vuela.",
            SpanishElAgua::default(),
            "El águila vuela.",
        );
    }

    #[test]
    fn corrects_una_aguila() {
        assert_suggestion_result("Vi una águila.", SpanishElAgua::default(), "Vi un águila.");
    }

    #[test]
    fn corrects_la_aula() {
        assert_suggestion_result(
            "La aula está llena.",
            SpanishElAgua::default(),
            "El aula está llena.",
        );
    }

    #[test]
    fn corrects_la_alma() {
        assert_suggestion_result(
            "La alma descansa.",
            SpanishElAgua::default(),
            "El alma descansa.",
        );
    }

    #[test]
    fn corrects_la_arma() {
        assert_suggestion_result(
            "La arma es antigua.",
            SpanishElAgua::default(),
            "El arma es antigua.",
        );
    }

    #[test]
    fn corrects_la_hambre() {
        assert_suggestion_result(
            "La hambre es grande.",
            SpanishElAgua::default(),
            "El hambre es grande.",
        );
    }

    #[test]
    fn corrects_la_hada() {
        assert_suggestion_result(
            "La hada apareció.",
            SpanishElAgua::default(),
            "El hada apareció.",
        );
    }

    #[test]
    fn corrects_la_hacha() {
        assert_suggestion_result(
            "La hacha corta.",
            SpanishElAgua::default(),
            "El hacha corta.",
        );
    }

    #[test]
    fn corrects_la_area() {
        assert_suggestion_result(
            "La área es pequeña.",
            SpanishElAgua::default(),
            "El área es pequeña.",
        );
    }

    #[test]
    fn no_lint_for_el_agua() {
        assert_lint_count("El agua está fría.", SpanishElAgua::default(), 0);
    }

    #[test]
    fn no_lint_for_un_agua() {
        assert_lint_count("Quiero un agua.", SpanishElAgua::default(), 0);
    }

    #[test]
    fn no_lint_for_plural_aguas() {
        assert_lint_count("Las aguas están frías.", SpanishElAgua::default(), 0);
    }

    #[test]
    fn no_lint_for_la_casa() {
        assert_lint_count("La casa es grande.", SpanishElAgua::default(), 0);
    }

    #[test]
    fn no_lint_for_la_aurora() {
        assert_lint_count("La aurora llega.", SpanishElAgua::default(), 0);
    }

    #[test]
    fn no_lint_for_el_aguila() {
        assert_lint_count("El águila vuela.", SpanishElAgua::default(), 0);
    }
}
