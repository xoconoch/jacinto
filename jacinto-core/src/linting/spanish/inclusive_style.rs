use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::Token;
use crate::TokenStringExt;
use crate::expr::{Expr, ExprMap, SequenceExpr};

/// Optional inclusive-language suggestions for generic plural groups.
static PAIRS: &[(&[&str], &str)] = &[
    (&["los", "alumnos"], "las personas estudiantes"),
    (&["los", "profesores"], "las personas docentes"),
    (&["los", "trabajadores"], "las personas trabajadoras"),
    (&["los", "ciudadanos"], "las personas ciudadanas"),
    (&["los", "niños"], "las personas menores"),
    (&["los", "jóvenes"], "las personas jóvenes"),
    (&["los", "mayores"], "las personas mayores"),
    (&["los", "políticos"], "las personas políticas"),
    (&["los", "empresarios"], "las personas empresarias"),
    (&["los", "médicos"], "las personas médicas"),
];

/// Optional style-policy suggestions for gender-neutral collective nouns.
pub struct SpanishInclusiveStyle {
    expr: ExprMap<&'static str>,
}

impl Default for SpanishInclusiveStyle {
    fn default() -> Self {
        let mut map = ExprMap::default();
        for (phrase, replacement) in PAIRS {
            map.insert(SequenceExpr::word_seq(phrase), *replacement);
        }
        Self { expr: map }
    }
}

impl ExprLinter for SpanishInclusiveStyle {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let replacement = *self.expr.lookup(0, matched_tokens, source)?;
        let span = matched_tokens[0..].span()?;
        Some(Lint {
            span,
            lint_kind: LintKind::Style,
            suggestions: vec![Suggestion::replace_with_match_case(
                replacement.chars().collect(),
                span.get_content(source),
            )],
            message: "Alternativa inclusiva para un colectivo genérico.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Sugiere colectivos inclusivos para grupos genéricos."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishInclusiveStyle;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_los_alumnos() {
        assert_suggestion_result(
            "Los alumnos aprobaron.",
            SpanishInclusiveStyle::default(),
            "Las personas estudiantes aprobaron.",
        );
    }

    #[test]
    fn corrects_los_ciudadanos() {
        assert_suggestion_result(
            "Los ciudadanos votaron.",
            SpanishInclusiveStyle::default(),
            "Las personas ciudadanas votaron.",
        );
    }

    #[test]
    fn no_lint_for_specific_group() {
        assert_lint_count(
            "Los alumnos de Juan aprobaron.",
            SpanishInclusiveStyle::default(),
            1,
        );
    }
}
