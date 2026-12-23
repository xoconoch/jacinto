use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::expr::{Expr, ExprMap, SequenceExpr};
use crate::{CharStringExt, Token};

/// Flags `si` where the pronoun `sí` is required.
pub struct SpanishSiMismo {
    expr: ExprMap<()>,
}

impl Default for SpanishSiMismo {
    fn default() -> Self {
        let mut map = ExprMap::default();

        map.insert(
            SequenceExpr::aco("si")
                .t_ws()
                .then_word_set(&["mismo", "misma", "mismos", "mismas"]),
            (),
        );
        map.insert(SequenceExpr::aco("entre").t_ws().t_aco("si"), ());

        Self { expr: map }
    }
}

impl ExprLinter for SpanishSiMismo {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        self.expr.lookup(0, matched_tokens, source)?;

        let token = matched_tokens
            .iter()
            .find(|token| token.get_ch(source).eq_str("si"))?;

        Some(Lint {
            span: token.span,
            lint_kind: LintKind::Punctuation,
            suggestions: vec![Suggestion::replace_with_match_case(
                "sí".chars().collect(),
                token.get_ch(source),
            )],
            message: "El pronombre reflexivo `sí` lleva tilde.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Escribe `sí mismo`, `sí misma` y `entre sí` con tilde."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishSiMismo;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn accents_si_mismo() {
        assert_suggestion_result(
            "Lo hizo si mismo.",
            SpanishSiMismo::default(),
            "Lo hizo sí mismo.",
        );
    }

    #[test]
    fn accents_si_misma() {
        assert_suggestion_result(
            "Ella lo dijo si misma.",
            SpanishSiMismo::default(),
            "Ella lo dijo sí misma.",
        );
    }

    #[test]
    fn accents_si_mismos() {
        assert_suggestion_result(
            "Hablaron entre si mismos.",
            SpanishSiMismo::default(),
            "Hablaron entre sí mismos.",
        );
    }

    #[test]
    fn accents_si_mismas() {
        assert_suggestion_result(
            "Se miraron si mismas.",
            SpanishSiMismo::default(),
            "Se miraron sí mismas.",
        );
    }

    #[test]
    fn accents_entre_si() {
        assert_suggestion_result(
            "Hablaron entre si.",
            SpanishSiMismo::default(),
            "Hablaron entre sí.",
        );
    }

    #[test]
    fn accents_capitalized() {
        assert_suggestion_result(
            "Si mismo lo hizo.",
            SpanishSiMismo::default(),
            "Sí mismo lo hizo.",
        );
    }

    #[test]
    fn accents_with_newline() {
        assert_suggestion_result(
            "Si\nmismo lo hizo.",
            SpanishSiMismo::default(),
            "Sí\nmismo lo hizo.",
        );
    }

    #[test]
    fn no_lint_when_accented() {
        assert_lint_count("Lo hizo sí mismo.", SpanishSiMismo::default(), 0);
    }

    #[test]
    fn no_lint_for_conditional_si() {
        assert_lint_count("Si vienes, avísame.", SpanishSiMismo::default(), 0);
    }

    #[test]
    fn no_lint_for_si_with_other_words() {
        assert_lint_count("Si quieres, vamos.", SpanishSiMismo::default(), 0);
    }

    #[test]
    fn no_lint_for_entre_sin_si() {
        assert_lint_count("Entre nosotros, no.", SpanishSiMismo::default(), 0);
    }

    #[test]
    fn no_lint_for_si_acaso() {
        assert_lint_count("Por si acaso.", SpanishSiMismo::default(), 0);
    }

    #[test]
    fn no_lint_for_si_quiera() {
        assert_lint_count("Si quiera venir.", SpanishSiMismo::default(), 0);
    }

    #[test]
    fn no_lint_for_mismo_alone() {
        assert_lint_count("Lo hizo mismo.", SpanishSiMismo::default(), 0);
    }

    #[test]
    fn no_lint_for_si_mismo_with_punctuation() {
        assert_lint_count("Si, mismo.", SpanishSiMismo::default(), 0);
    }
}
