use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::char_string::char_string;
use crate::expr::{Expr, ExprMap, SequenceExpr};
use crate::{CharString, Token, TokenStringExt};

/// Contracts `a el` to `al` and `de el` to `del`.
pub struct SpanishContractions {
    expr: ExprMap<(CharString, &'static str)>,
}

impl Default for SpanishContractions {
    fn default() -> Self {
        let mut map = ExprMap::default();

        map.insert(
            SequenceExpr::aco("a").t_ws().t_aco("el"),
            (char_string!("al"), "Contrae `a` + `el` en `al`."),
        );
        map.insert(
            SequenceExpr::aco("de").t_ws().t_aco("el"),
            (char_string!("del"), "Contrae `de` + `el` en `del`."),
        );

        Self { expr: map }
    }
}

impl ExprLinter for SpanishContractions {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let &(ref suggestion, message) = self.expr.lookup(0, matched_tokens, source)?;
        let span = matched_tokens[0..].span()?;

        Some(Lint {
            span,
            lint_kind: LintKind::WordChoice,
            suggestions: vec![Suggestion::replace_with_match_case(
                suggestion.to_vec(),
                span.get_content(source),
            )],
            message: message.to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Contrae `a el` en `al` y `de el` en `del`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishContractions;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn contracts_a_el() {
        assert_suggestion_result(
            "Voy a el mercado.",
            SpanishContractions::default(),
            "Voy al mercado.",
        );
    }

    #[test]
    fn contracts_de_el() {
        assert_suggestion_result(
            "Vengo de el trabajo.",
            SpanishContractions::default(),
            "Vengo del trabajo.",
        );
    }

    #[test]
    fn contracts_capitalized() {
        assert_suggestion_result(
            "A el le gusta.",
            SpanishContractions::default(),
            "Al le gusta.",
        );
    }

    #[test]
    fn contracts_across_line() {
        assert_suggestion_result(
            "Voy a\nel mercado.",
            SpanishContractions::default(),
            "Voy al mercado.",
        );
    }

    #[test]
    fn contracts_de_el_at_end() {
        assert_suggestion_result(
            "El precio de el.",
            SpanishContractions::default(),
            "El precio del.",
        );
    }

    #[test]
    fn no_lint_when_already_contracted() {
        assert_lint_count("Voy al mercado.", SpanishContractions::default(), 0);
    }

    #[test]
    fn no_lint_for_de_la() {
        assert_lint_count("Vengo de la casa.", SpanishContractions::default(), 0);
    }

    #[test]
    fn no_lint_for_a_la() {
        assert_lint_count("Voy a la casa.", SpanishContractions::default(), 0);
    }

    #[test]
    fn no_lint_for_accented_pronoun() {
        assert_lint_count("Quiero a él.", SpanishContractions::default(), 0);
    }

    #[test]
    fn no_lint_for_de_ella() {
        assert_lint_count("Vengo de ella.", SpanishContractions::default(), 0);
    }

    #[test]
    fn no_lint_for_de_ellos() {
        assert_lint_count("Hablo de ellos.", SpanishContractions::default(), 0);
    }

    #[test]
    fn no_lint_for_a_ellas() {
        assert_lint_count("Veo a ellas.", SpanishContractions::default(), 0);
    }

    #[test]
    fn no_lint_for_de_esto() {
        assert_lint_count("Hablo de esto.", SpanishContractions::default(), 0);
    }

    #[test]
    fn no_lint_for_de_eso() {
        assert_lint_count("Hablo de eso.", SpanishContractions::default(), 0);
    }

    #[test]
    fn no_lint_for_de_aquel() {
        assert_lint_count("Hablo de aquel.", SpanishContractions::default(), 0);
    }

    #[test]
    fn no_lint_for_a_este() {
        assert_lint_count("Veo a este.", SpanishContractions::default(), 0);
    }

    #[test]
    fn no_lint_for_de_el_with_punctuation() {
        assert_lint_count("Hablo de, el.", SpanishContractions::default(), 0);
    }

    #[test]
    fn no_lint_for_a_el_with_punctuation() {
        assert_lint_count("Voy a, el.", SpanishContractions::default(), 0);
    }
}
