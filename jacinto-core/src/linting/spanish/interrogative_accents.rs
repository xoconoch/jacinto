use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::expr::{Expr, ExprMap, SequenceExpr};
use crate::{CharStringExt, Punctuation, Token, TokenKind};

static INTERROGATIVES: &[&str] = &[
    "que", "quien", "quienes", "cual", "cuales", "donde", "cuando", "como", "cuanto", "cuanta",
    "cuantos", "cuantas",
];

fn after_inverted_mark() -> SequenceExpr {
    SequenceExpr::default()
        .then_kind_where(|kind| {
            matches!(
                kind,
                TokenKind::Punctuation(Punctuation::InvertedQuestion | Punctuation::InvertedBang)
            )
        })
        .then_optional_whitespace()
}

/// Adds the written accent to interrogatives right after `¿` or `¡`.
pub struct SpanishInterrogativeAccents {
    expr: ExprMap<()>,
}

impl Default for SpanishInterrogativeAccents {
    fn default() -> Self {
        let mut map = ExprMap::default();

        for word in INTERROGATIVES {
            map.insert(after_inverted_mark().t_aco(word), ());
        }

        // "¿Por que?" / "¡Por que!" -> "por qué".
        map.insert(after_inverted_mark().t_aco("por").t_ws().t_aco("que"), ());

        Self { expr: map }
    }
}

impl ExprLinter for SpanishInterrogativeAccents {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        self.expr.lookup(0, matched_tokens, source)?;
        let token = matched_tokens.last()?;
        let word = token.get_ch(source);

        let suggestion = if word.eq_str("que") {
            "qué"
        } else if word.eq_str("quien") {
            "quién"
        } else if word.eq_str("quienes") {
            "quiénes"
        } else if word.eq_str("cual") {
            "cuál"
        } else if word.eq_str("cuales") {
            "cuáles"
        } else if word.eq_str("donde") {
            "dónde"
        } else if word.eq_str("cuando") {
            "cuándo"
        } else if word.eq_str("como") {
            "cómo"
        } else if word.eq_str("cuanto") {
            "cuánto"
        } else if word.eq_str("cuanta") {
            "cuánta"
        } else if word.eq_str("cuantos") {
            "cuántos"
        } else if word.eq_str("cuantas") {
            "cuántas"
        } else {
            return None;
        };

        Some(Lint {
            span: token.span,
            lint_kind: LintKind::Punctuation,
            suggestions: vec![Suggestion::replace_with_match_case(
                suggestion.chars().collect(),
                word,
            )],
            message: "Los interrogativos y exclamativos llevan tilde.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Añade la tilde a `que`, `quien`, `cual`, `donde`, `cuando`, `como`, `cuanto` y `por que` tras `¿` o `¡`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishInterrogativeAccents;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn accents_que_after_question_mark() {
        assert_suggestion_result(
            "¿Que es esto?",
            SpanishInterrogativeAccents::default(),
            "¿Qué es esto?",
        );
    }

    #[test]
    fn accents_quien_after_question_mark() {
        assert_suggestion_result(
            "¿Quien es?",
            SpanishInterrogativeAccents::default(),
            "¿Quién es?",
        );
    }

    #[test]
    fn accents_cual_after_question_mark() {
        assert_suggestion_result(
            "¿Cual prefieres?",
            SpanishInterrogativeAccents::default(),
            "¿Cuál prefieres?",
        );
    }

    #[test]
    fn accents_donde_after_question_mark() {
        assert_suggestion_result(
            "¿Donde estás?",
            SpanishInterrogativeAccents::default(),
            "¿Dónde estás?",
        );
    }

    #[test]
    fn accents_cuando_after_question_mark() {
        assert_suggestion_result(
            "¿Cuando llegas?",
            SpanishInterrogativeAccents::default(),
            "¿Cuándo llegas?",
        );
    }

    #[test]
    fn accents_como_after_question_mark() {
        assert_suggestion_result(
            "¿Como estás?",
            SpanishInterrogativeAccents::default(),
            "¿Cómo estás?",
        );
    }

    #[test]
    fn accents_cuanto_after_question_mark() {
        assert_suggestion_result(
            "¿Cuanto cuesta?",
            SpanishInterrogativeAccents::default(),
            "¿Cuánto cuesta?",
        );
    }

    #[test]
    fn accents_que_after_exclamation_mark() {
        assert_suggestion_result(
            "¡Que alegría!",
            SpanishInterrogativeAccents::default(),
            "¡Qué alegría!",
        );
    }

    #[test]
    fn accents_como_after_exclamation_mark() {
        assert_suggestion_result(
            "¡Como llueve!",
            SpanishInterrogativeAccents::default(),
            "¡Cómo llueve!",
        );
    }

    #[test]
    fn accents_por_que() {
        assert_suggestion_result(
            "¿Por que no vienes?",
            SpanishInterrogativeAccents::default(),
            "¿Por qué no vienes?",
        );
    }

    #[test]
    fn accents_por_que_exclamation() {
        assert_suggestion_result(
            "¡Por que!",
            SpanishInterrogativeAccents::default(),
            "¡Por qué!",
        );
    }

    #[test]
    fn accents_without_space() {
        assert_suggestion_result("¿Que?", SpanishInterrogativeAccents::default(), "¿Qué?");
    }

    #[test]
    fn accents_across_newline() {
        assert_suggestion_result(
            "¿\nDonde estás?",
            SpanishInterrogativeAccents::default(),
            "¿\nDónde estás?",
        );
    }

    #[test]
    fn accents_uppercase() {
        assert_suggestion_result(
            "¿QUE ES ESTO?",
            SpanishInterrogativeAccents::default(),
            "¿QUÉ ES ESTO?",
        );
    }

    #[test]
    fn no_lint_when_accented() {
        assert_lint_count("¿Qué es esto?", SpanishInterrogativeAccents::default(), 0);
    }

    #[test]
    fn no_lint_for_accented_por_que() {
        assert_lint_count("¿Por qué?", SpanishInterrogativeAccents::default(), 0);
    }

    #[test]
    fn no_lint_for_porque() {
        assert_lint_count("Porque llueve.", SpanishInterrogativeAccents::default(), 0);
    }

    #[test]
    fn no_lint_for_relative_que() {
        assert_lint_count(
            "Creo que es tarde.",
            SpanishInterrogativeAccents::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_plain_exclamation() {
        assert_lint_count("¡Hola!", SpanishInterrogativeAccents::default(), 0);
    }

    #[test]
    fn no_lint_for_non_interrogative_after_mark() {
        assert_lint_count("¿Esto es?", SpanishInterrogativeAccents::default(), 0);
    }
}
