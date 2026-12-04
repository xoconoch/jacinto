use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::Token;
use crate::TokenStringExt;
use crate::expr::{Expr, ExprMap, SequenceExpr};

/// The object pronouns that must follow `se`.
static PRONOUNS: &[(&str, &str)] = &[
    ("me", "se me"),
    ("te", "se te"),
    ("nos", "se nos"),
    ("os", "se os"),
];

/// Flags the nonstandard order `me se` / `te se` and swaps it to `se me` / `se te`.
pub struct SpanishPronounOrder {
    expr: ExprMap<&'static str>,
}

impl Default for SpanishPronounOrder {
    fn default() -> Self {
        let mut map = ExprMap::default();

        for (pronoun, replacement) in PRONOUNS {
            map.insert(SequenceExpr::aco(pronoun).t_ws().t_aco("se"), *replacement);
        }

        Self { expr: map }
    }
}

impl ExprLinter for SpanishPronounOrder {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let replacement = *self.expr.lookup(0, matched_tokens, source)?;
        let span = matched_tokens[0..].span()?;

        Some(Lint {
            span,
            lint_kind: LintKind::WordOrder,
            suggestions: vec![Suggestion::replace_with_match_case(
                replacement.chars().collect(),
                span.get_content(source),
            )],
            message: "El pronombre `se` va antes de `me`, `te`, `nos` u `os`.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Corrige el orden `me se` a `se me` y variantes."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishPronounOrder;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_me_se() {
        assert_suggestion_result(
            "Me se olvidó.",
            SpanishPronounOrder::default(),
            "Se me olvidó.",
        );
    }

    #[test]
    fn corrects_te_se() {
        assert_suggestion_result(
            "Te se ocurrió.",
            SpanishPronounOrder::default(),
            "Se te ocurrió.",
        );
    }

    #[test]
    fn corrects_nos_se() {
        assert_suggestion_result(
            "Nos se perdió.",
            SpanishPronounOrder::default(),
            "Se nos perdió.",
        );
    }

    #[test]
    fn corrects_os_se() {
        assert_suggestion_result(
            "Os se olvidó.",
            SpanishPronounOrder::default(),
            "Se os olvidó.",
        );
    }

    #[test]
    fn corrects_me_se_rompio() {
        assert_suggestion_result(
            "Me se rompió.",
            SpanishPronounOrder::default(),
            "Se me rompió.",
        );
    }

    #[test]
    fn corrects_te_se_cayo() {
        assert_suggestion_result("Te se cayó.", SpanishPronounOrder::default(), "Se te cayó.");
    }

    #[test]
    fn corrects_nos_se_acabo() {
        assert_suggestion_result(
            "Nos se acabó.",
            SpanishPronounOrder::default(),
            "Se nos acabó.",
        );
    }

    #[test]
    fn corrects_me_se_newline() {
        assert_suggestion_result(
            "Me\nse olvidó.",
            SpanishPronounOrder::default(),
            "Se me olvidó.",
        );
    }

    #[test]
    fn corrects_uppercase() {
        assert_suggestion_result(
            "ME SE OLVIDÓ.",
            SpanishPronounOrder::default(),
            "SE ME OLVIDÓ.",
        );
    }

    #[test]
    fn no_lint_for_se_me() {
        assert_lint_count("Se me olvidó.", SpanishPronounOrder::default(), 0);
    }

    #[test]
    fn no_lint_for_se_te() {
        assert_lint_count("Se te ocurrió.", SpanishPronounOrder::default(), 0);
    }

    #[test]
    fn no_lint_for_me_lo() {
        assert_lint_count("Me lo dijo.", SpanishPronounOrder::default(), 0);
    }

    #[test]
    fn no_lint_for_nos_vemos() {
        assert_lint_count("Nos vemos.", SpanishPronounOrder::default(), 0);
    }

    #[test]
    fn no_lint_for_mesero() {
        assert_lint_count("El mesero llegó.", SpanishPronounOrder::default(), 0);
    }

    #[test]
    fn no_lint_for_me_senté() {
        assert_lint_count("Me senté.", SpanishPronounOrder::default(), 0);
    }
}
