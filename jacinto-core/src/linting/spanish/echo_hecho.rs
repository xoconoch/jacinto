use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::expr::{Expr, ExprMap, SequenceExpr};
use crate::{Token, TokenStringExt};

static DETERMINERS: &[&str] = &[
    "el", "un", "los", "unos", "este", "estos", "ese", "esos", "aquel", "aquellos",
];

/// Flags `echo` where the noun/participle `hecho` is required.
pub struct SpanishEchoHecho {
    expr: ExprMap<&'static str>,
}

impl Default for SpanishEchoHecho {
    fn default() -> Self {
        let mut map = ExprMap::default();

        map.insert(
            SequenceExpr::word_set(DETERMINERS).t_ws().t_aco("echo"),
            "hecho",
        );
        map.insert(
            SequenceExpr::word_set(DETERMINERS).t_ws().t_aco("echos"),
            "hechos",
        );
        map.insert(SequenceExpr::aco("de").t_ws().t_aco("echo"), "hecho");
        map.insert(SequenceExpr::aco("bien").t_ws().t_aco("echo"), "bien hecho");
        map.insert(SequenceExpr::aco("mal").t_ws().t_aco("echo"), "mal hecho");
        map.insert(
            SequenceExpr::aco("dicho")
                .t_ws()
                .t_aco("y")
                .t_ws()
                .t_aco("echo"),
            "dicho y hecho",
        );
        map.insert(
            SequenceExpr::aco("una")
                .t_ws()
                .t_aco("vez")
                .t_ws()
                .t_aco("echo"),
            "una vez hecho",
        );

        Self { expr: map }
    }
}

impl ExprLinter for SpanishEchoHecho {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let replacement = *self.expr.lookup(0, matched_tokens, source)?;
        let token = matched_tokens.last()?;
        let span = if replacement.contains(' ') {
            matched_tokens[0..].span()?
        } else {
            token.span
        };

        Some(Lint {
            span,
            lint_kind: LintKind::WordChoice,
            suggestions: vec![Suggestion::replace_with_match_case(
                replacement.chars().collect(),
                token.get_ch(source),
            )],
            message: "`Hecho` es el participio y el sustantivo; `echo` es el verbo echar."
                .to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Distingue `hecho` (participio/sustantivo) de `echo` (verbo echar)."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishEchoHecho;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_un_echo() {
        assert_suggestion_result("Es un echo.", SpanishEchoHecho::default(), "Es un hecho.");
    }

    #[test]
    fn corrects_el_echo() {
        assert_suggestion_result(
            "El echo es importante.",
            SpanishEchoHecho::default(),
            "El hecho es importante.",
        );
    }

    #[test]
    fn corrects_los_echos() {
        assert_suggestion_result(
            "Los echos son claros.",
            SpanishEchoHecho::default(),
            "Los hechos son claros.",
        );
    }

    #[test]
    fn corrects_unos_echos() {
        assert_suggestion_result(
            "Unos echos extraños.",
            SpanishEchoHecho::default(),
            "Unos hechos extraños.",
        );
    }

    #[test]
    fn corrects_este_echo() {
        assert_suggestion_result(
            "Este echo es raro.",
            SpanishEchoHecho::default(),
            "Este hecho es raro.",
        );
    }

    #[test]
    fn corrects_estos_echos() {
        assert_suggestion_result(
            "Estos echos importan.",
            SpanishEchoHecho::default(),
            "Estos hechos importan.",
        );
    }

    #[test]
    fn corrects_ese_echo() {
        assert_suggestion_result(
            "Ese echo es cierto.",
            SpanishEchoHecho::default(),
            "Ese hecho es cierto.",
        );
    }

    #[test]
    fn corrects_aquel_echo() {
        assert_suggestion_result(
            "Aquel echo fue famoso.",
            SpanishEchoHecho::default(),
            "Aquel hecho fue famoso.",
        );
    }

    #[test]
    fn corrects_de_echo() {
        assert_suggestion_result(
            "De echo, es verdad.",
            SpanishEchoHecho::default(),
            "De hecho, es verdad.",
        );
    }

    #[test]
    fn corrects_de_echo_capitalized() {
        assert_suggestion_result("De echo, sí.", SpanishEchoHecho::default(), "De hecho, sí.");
    }

    #[test]
    fn corrects_bien_echo() {
        assert_suggestion_result(
            "Está bien echo.",
            SpanishEchoHecho::default(),
            "Está bien hecho.",
        );
    }

    #[test]
    fn corrects_mal_echo() {
        assert_suggestion_result(
            "Está mal echo.",
            SpanishEchoHecho::default(),
            "Está mal hecho.",
        );
    }

    #[test]
    fn corrects_dicho_y_echo() {
        assert_lint_count("Dicho y echo.", SpanishEchoHecho::default(), 1);
    }

    #[test]
    fn corrects_una_vez_echo() {
        assert_lint_count(
            "Una vez echo, no hay vuelta.",
            SpanishEchoHecho::default(),
            1,
        );
    }

    #[test]
    fn no_lint_for_echo_verb() {
        assert_lint_count("Echo la pelota.", SpanishEchoHecho::default(), 0);
    }

    #[test]
    fn no_lint_for_echo_de_menos() {
        assert_lint_count(
            "Echo de menos a mi familia.",
            SpanishEchoHecho::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_hecho() {
        assert_lint_count("Es un hecho.", SpanishEchoHecho::default(), 0);
    }

    #[test]
    fn no_lint_for_los_hechos() {
        assert_lint_count("Los hechos son claros.", SpanishEchoHecho::default(), 0);
    }

    #[test]
    fn no_lint_for_de_hecho() {
        assert_lint_count("De hecho, es verdad.", SpanishEchoHecho::default(), 0);
    }
}
