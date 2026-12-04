use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{Document, Punctuation, Span, TokenKind, TokenStringExt};

/// Flags questions/exclamations that are missing their opening `¿`/`¡`.
pub struct SpanishOpeningMarks;

impl Linter for SpanishOpeningMarks {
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

            if !has_question && !has_bang {
                continue;
            }

            // Avoid mixed-mark cases like `¿Qué pasa?!`; only handle sentences with
            // no opening mark at all.
            if has_open_question || has_open_bang {
                continue;
            }

            let Some(first) = sentence.iter().find(|token| {
                !token.kind.is_whitespace()
                    && !matches!(
                        token.kind,
                        TokenKind::HeadingStart | TokenKind::ParagraphBreak
                    )
            }) else {
                continue;
            };

            if matches!(
                first.kind,
                TokenKind::Punctuation(
                    Punctuation::Question | Punctuation::Bang | Punctuation::Period
                )
            ) {
                continue;
            }

            let mark = if has_question { '¿' } else { '¡' };
            let message = if has_question {
                "Las preguntas en español se abren con `¿`."
            } else {
                "Las exclamaciones en español se abren con `¡`."
            };

            lints.push(Lint {
                span: Span::new(first.span.start, first.span.start),
                lint_kind: LintKind::Punctuation,
                suggestions: vec![Suggestion::InsertAfter(vec![mark])],
                message: message.to_owned(),
                ..Default::default()
            });
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Añade el signo de apertura `¿` o `¡` a preguntas y exclamaciones."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishOpeningMarks;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn adds_opening_question_mark() {
        assert_suggestion_result("Que es esto?", SpanishOpeningMarks, "¿Que es esto?");
    }

    #[test]
    fn adds_opening_question_mark_with_accent() {
        assert_suggestion_result("Dónde estás?", SpanishOpeningMarks, "¿Dónde estás?");
    }

    #[test]
    fn adds_opening_bang() {
        assert_suggestion_result("Hola!", SpanishOpeningMarks, "¡Hola!");
    }

    #[test]
    fn adds_opening_bang_with_accent() {
        assert_suggestion_result("Qué alegría!", SpanishOpeningMarks, "¡Qué alegría!");
    }

    #[test]
    fn adds_opening_question_mark_after_newline() {
        assert_suggestion_result(
            "Texto.\nQue es esto?",
            SpanishOpeningMarks,
            "Texto.\n¿Que es esto?",
        );
    }

    #[test]
    fn no_lint_for_correct_question() {
        assert_lint_count("¿Qué es esto?", SpanishOpeningMarks, 0);
    }

    #[test]
    fn no_lint_for_correct_exclamation() {
        assert_lint_count("¡Hola!", SpanishOpeningMarks, 0);
    }

    #[test]
    fn no_lint_for_statement() {
        assert_lint_count("Esto es una prueba.", SpanishOpeningMarks, 0);
    }

    #[test]
    fn no_lint_for_mixed_marks() {
        assert_lint_count("¿Qué pasa?!", SpanishOpeningMarks, 0);
    }

    #[test]
    fn no_lint_for_quoted_question() {
        assert_lint_count("Dijo: «¿Qué pasa?».", SpanishOpeningMarks, 0);
    }

    #[test]
    fn no_lint_for_empty_sentence() {
        assert_lint_count("", SpanishOpeningMarks, 0);
    }

    #[test]
    fn no_lint_for_lone_terminator() {
        assert_lint_count("!?", SpanishOpeningMarks, 0);
    }
}
