use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{Document, Punctuation, TokenKind, TokenStringExt};

/// Flags `¿`/`¡` that are never closed, or are closed with the wrong mark.
pub struct SpanishClosingMarks;

impl Linter for SpanishClosingMarks {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();

        for sentence in document.iter_sentences() {
            let mut has_question = false;
            let mut has_bang = false;
            let mut has_open_question = false;
            let mut has_open_bang = false;

            for token in sentence {
                match token.kind {
                    TokenKind::Punctuation(Punctuation::Question) => has_question = true,
                    TokenKind::Punctuation(Punctuation::Bang) => has_bang = true,
                    TokenKind::Punctuation(Punctuation::InvertedQuestion) => {
                        has_open_question = true
                    }
                    TokenKind::Punctuation(Punctuation::InvertedBang) => has_open_bang = true,
                    _ => {}
                }
            }

            let Some(last) = sentence
                .iter()
                .rev()
                .find(|token| !token.kind.is_whitespace())
            else {
                continue;
            };

            if has_open_question && !has_question {
                let replacement = match last.kind {
                    TokenKind::Punctuation(Punctuation::Period | Punctuation::Bang) => {
                        Some(('?', last.span))
                    }
                    _ => None,
                };
                if let Some((mark, span)) = replacement {
                    lints.push(Lint {
                        span,
                        lint_kind: LintKind::Punctuation,
                        suggestions: vec![Suggestion::ReplaceWith(vec![mark])],
                        message: "La pregunta abierta con `¿` debe cerrarse con `?`.".to_owned(),
                        ..Default::default()
                    });
                }
            } else if has_open_bang && !has_bang {
                let replacement = match last.kind {
                    TokenKind::Punctuation(Punctuation::Period | Punctuation::Question) => {
                        Some(('!', last.span))
                    }
                    _ => None,
                };
                if let Some((mark, span)) = replacement {
                    lints.push(Lint {
                        span,
                        lint_kind: LintKind::Punctuation,
                        suggestions: vec![Suggestion::ReplaceWith(vec![mark])],
                        message: "La exclamación abierta con `¡` debe cerrarse con `!`.".to_owned(),
                        ..Default::default()
                    });
                }
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Cierra las preguntas y exclamaciones abiertas con `¿` o `¡`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishClosingMarks;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_question_period() {
        assert_suggestion_result("¿Qué es esto.", SpanishClosingMarks, "¿Qué es esto?");
    }

    #[test]
    fn corrects_donde_period() {
        assert_suggestion_result("¿Dónde estás.", SpanishClosingMarks, "¿Dónde estás?");
    }

    #[test]
    fn corrects_question_bang() {
        assert_suggestion_result("¿Qué pasa!", SpanishClosingMarks, "¿Qué pasa?");
    }

    #[test]
    fn corrects_exclamation_period() {
        assert_suggestion_result("¡Hola.", SpanishClosingMarks, "¡Hola!");
    }

    #[test]
    fn corrects_exclamation_question() {
        assert_suggestion_result("¡Qué pasa?", SpanishClosingMarks, "¡Qué pasa!");
    }

    #[test]
    fn corrects_question_at_end_of_line() {
        assert_suggestion_result("¿Vienes.\nSí.", SpanishClosingMarks, "¿Vienes?\nSí.");
    }

    #[test]
    fn corrects_exclamation_at_end_of_line() {
        assert_suggestion_result("¡Hola.\nAdiós.", SpanishClosingMarks, "¡Hola!\nAdiós.");
    }

    #[test]
    fn no_lint_for_correct_question() {
        assert_lint_count("¿Qué es esto?", SpanishClosingMarks, 0);
    }

    #[test]
    fn no_lint_for_correct_exclamation() {
        assert_lint_count("¡Hola!", SpanishClosingMarks, 0);
    }

    #[test]
    fn no_lint_for_statement() {
        assert_lint_count("Esto es una prueba.", SpanishClosingMarks, 0);
    }

    #[test]
    fn no_lint_for_question_then_statement() {
        assert_lint_count("¿Vienes? Sí.", SpanishClosingMarks, 0);
    }

    #[test]
    fn no_lint_for_exclamation_then_question() {
        assert_lint_count("¡Hola! ¿Qué tal?", SpanishClosingMarks, 0);
    }

    #[test]
    fn no_lint_for_empty() {
        assert_lint_count("", SpanishClosingMarks, 0);
    }

    #[test]
    fn no_lint_for_lone_open_question() {
        assert_lint_count("¿", SpanishClosingMarks, 0);
    }

    #[test]
    fn no_lint_for_lone_open_bang() {
        assert_lint_count("¡", SpanishClosingMarks, 0);
    }
}
