use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::expr::{Expr, ExprMap, SequenceExpr};
use crate::{Token, TokenStringExt};

static OBJECT_PRONOUNS: &[&str] = &["lo", "la", "los", "las"];
static INDIRECT_PRONOUNS: &[&str] = &["me", "te", "nos", "os"];

/// Flags object + indirect clitic order such as `lo me` and swaps it to `me lo`.
pub struct SpanishCliticOrder {
    expr: ExprMap<String>,
}

impl Default for SpanishCliticOrder {
    fn default() -> Self {
        let mut map = ExprMap::default();

        for object in OBJECT_PRONOUNS {
            for indirect in INDIRECT_PRONOUNS {
                map.insert(
                    SequenceExpr::aco(object).t_ws().t_aco(indirect),
                    format!("{indirect} {object}"),
                );
            }
        }

        Self { expr: map }
    }
}

impl ExprLinter for SpanishCliticOrder {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let replacement = self.expr.lookup(0, matched_tokens, source)?;
        let span = matched_tokens[0..].span()?;

        Some(Lint {
            span,
            lint_kind: LintKind::WordOrder,
            suggestions: vec![Suggestion::replace_with_match_case(
                replacement.chars().collect(),
                span.get_content(source),
            )],
            message: "El pronombre indirecto va antes del objeto directo: `me lo`, `te la`, etc."
                .to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Corrige el orden de los pronombres átonos: `lo me` → `me lo`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishCliticOrder;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_lo_me() {
        assert_suggestion_result("Lo me dio.", SpanishCliticOrder::default(), "Me lo dio.");
    }

    #[test]
    fn corrects_la_me() {
        assert_suggestion_result("La me dio.", SpanishCliticOrder::default(), "Me la dio.");
    }

    #[test]
    fn corrects_los_me() {
        assert_suggestion_result("Los me dio.", SpanishCliticOrder::default(), "Me los dio.");
    }

    #[test]
    fn corrects_las_me() {
        assert_suggestion_result("Las me dio.", SpanishCliticOrder::default(), "Me las dio.");
    }

    #[test]
    fn corrects_lo_te() {
        assert_suggestion_result("Lo te dije.", SpanishCliticOrder::default(), "Te lo dije.");
    }

    #[test]
    fn corrects_la_te() {
        assert_suggestion_result("La te dije.", SpanishCliticOrder::default(), "Te la dije.");
    }

    #[test]
    fn corrects_lo_nos() {
        assert_suggestion_result("Lo nos dio.", SpanishCliticOrder::default(), "Nos lo dio.");
    }

    #[test]
    fn corrects_las_nos() {
        assert_suggestion_result(
            "Las nos dio.",
            SpanishCliticOrder::default(),
            "Nos las dio.",
        );
    }

    #[test]
    fn corrects_lo_os() {
        assert_suggestion_result("Lo os dije.", SpanishCliticOrder::default(), "Os lo dije.");
    }

    #[test]
    fn corrects_los_os() {
        assert_suggestion_result(
            "Los os dije.",
            SpanishCliticOrder::default(),
            "Os los dije.",
        );
    }

    #[test]
    fn corrects_capitalized() {
        assert_suggestion_result("Lo me dio.", SpanishCliticOrder::default(), "Me lo dio.");
    }

    #[test]
    fn no_lint_for_me_lo() {
        assert_lint_count("Me lo dio.", SpanishCliticOrder::default(), 0);
    }

    #[test]
    fn no_lint_for_te_la() {
        assert_lint_count("Te la dije.", SpanishCliticOrder::default(), 0);
    }

    #[test]
    fn no_lint_for_nos_los() {
        assert_lint_count("Nos los dio.", SpanishCliticOrder::default(), 0);
    }

    #[test]
    fn no_lint_for_lo_que() {
        assert_lint_count("Lo que me dijiste.", SpanishCliticOrder::default(), 0);
    }

    #[test]
    fn no_lint_for_la_casa() {
        assert_lint_count("La casa es grande.", SpanishCliticOrder::default(), 0);
    }
}
