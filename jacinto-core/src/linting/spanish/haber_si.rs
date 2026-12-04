use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::expr::{Expr, ExprMap, SequenceExpr};
use crate::{Token, TokenStringExt};

/// Flags `haber si` / `haber ver` where `a ver` is required.
pub struct SpanishHaberSi {
    expr: ExprMap<&'static str>,
}

impl Default for SpanishHaberSi {
    fn default() -> Self {
        let mut map = ExprMap::default();

        // Handle the common `a haber ...` sequence first so we replace the
        // whole expression instead of producing `a a ver`.
        map.insert(
            SequenceExpr::aco("a")
                .t_ws()
                .t_aco("haber")
                .t_ws()
                .t_aco("si"),
            "a ver si",
        );
        map.insert(
            SequenceExpr::aco("a")
                .t_ws()
                .t_aco("haber")
                .t_ws()
                .t_aco("ver"),
            "a ver",
        );
        map.insert(SequenceExpr::aco("haber").t_ws().t_aco("si"), "a ver si");
        map.insert(SequenceExpr::aco("haber").t_ws().t_aco("ver"), "a ver");

        Self { expr: map }
    }
}

impl ExprLinter for SpanishHaberSi {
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
            message: "La expresión es `a ver`; `haber` es el verbo auxiliar.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Distingue `a ver` de `haber` en `haber si` y `haber ver`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishHaberSi;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_haber_si() {
        assert_suggestion_result(
            "Haber si vienes.",
            SpanishHaberSi::default(),
            "A ver si vienes.",
        );
    }

    #[test]
    fn corrects_haber_si_llueve() {
        assert_suggestion_result(
            "Haber si llueve.",
            SpanishHaberSi::default(),
            "A ver si llueve.",
        );
    }

    #[test]
    fn corrects_haber_si_ganamos() {
        assert_suggestion_result(
            "Haber si ganamos.",
            SpanishHaberSi::default(),
            "A ver si ganamos.",
        );
    }

    #[test]
    fn corrects_haber_si_termina() {
        assert_suggestion_result(
            "Haber si termina pronto.",
            SpanishHaberSi::default(),
            "A ver si termina pronto.",
        );
    }

    #[test]
    fn corrects_haber_si_lowercase() {
        assert_suggestion_result(
            "Vamos a haber si funciona.",
            SpanishHaberSi::default(),
            "Vamos a ver si funciona.",
        );
    }

    #[test]
    fn corrects_haber_ver() {
        assert_suggestion_result(
            "Haber ver qué pasa.",
            SpanishHaberSi::default(),
            "A ver qué pasa.",
        );
    }

    #[test]
    fn corrects_haber_ver_lowercase() {
        assert_suggestion_result(
            "Voy a haber ver qué pasa.",
            SpanishHaberSi::default(),
            "Voy a ver qué pasa.",
        );
    }

    #[test]
    fn corrects_haber_ver_capitalized() {
        assert_suggestion_result("Haber ver.", SpanishHaberSi::default(), "A ver.");
    }

    #[test]
    fn no_lint_for_a_ver_si() {
        assert_lint_count("A ver si vienes.", SpanishHaberSi::default(), 0);
    }

    #[test]
    fn no_lint_for_debe_haber() {
        assert_lint_count("Debe haber llegado.", SpanishHaberSi::default(), 0);
    }

    #[test]
    fn no_lint_for_haber_solo() {
        assert_lint_count("Puede haber problemas.", SpanishHaberSi::default(), 0);
    }

    #[test]
    fn no_lint_for_haber_sido() {
        assert_lint_count("Puede haber sido.", SpanishHaberSi::default(), 0);
    }

    #[test]
    fn no_lint_for_si_condition() {
        assert_lint_count("Si vienes, avísame.", SpanishHaberSi::default(), 0);
    }

    #[test]
    fn no_lint_for_haber_sin() {
        assert_lint_count("Puede haber sin problema.", SpanishHaberSi::default(), 0);
    }

    #[test]
    fn no_lint_for_haber_ver_inside_word() {
        assert_lint_count("El habervero llegó.", SpanishHaberSi::default(), 0);
    }
}
