use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{CharStringExt, Document, TokenKind, TokenStringExt};

/// Adds the period in Spanish ordinal marks: `1o` → `1.º`, `2a` → `2.ª`.
pub struct SpanishOrdinalMarks;

impl Linter for SpanishOrdinalMarks {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let tokens: Vec<_> = sentence.iter().collect();
            for window in tokens.windows(2) {
                let number = window[0];
                let suffix = window[1];
                if !matches!(number.kind, TokenKind::Number(_))
                    || number.span.end != suffix.span.start
                    || !suffix.kind.is_word_like()
                {
                    continue;
                }
                let suffix_text = suffix.get_ch(source).to_lower();
                let mark = match suffix_text.as_ref().to_string().as_str() {
                    "o" | "º" | "ro" | "do" | "to" | "mo" | "vo" | "no" => "º",
                    "a" | "ª" | "ra" | "da" | "ta" | "ma" | "va" | "na" => "ª",
                    _ => continue,
                };
                if suffix_text.as_ref().eq_str(mark) {
                    // Bare `º`/`ª` still needs the period.
                }

                let number_text: String = number.get_ch(source).iter().collect();
                let replacement = format!("{number_text}.{mark}");
                let span = crate::Span::new(number.span.start, suffix.span.end);
                lints.push(Lint {
                    span,
                    lint_kind: LintKind::Punctuation,
                    suggestions: vec![Suggestion::replace_with_match_case(
                        replacement.chars().collect(),
                        &source[span.start..span.end],
                    )],
                    message: "Los ordinales se escriben con punto: `1.º`, `2.ª`.".to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Corrige marcas ordinales: `1o` → `1.º`, `2a` → `2.ª`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishOrdinalMarks;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_1o() {
        assert_suggestion_result("1o lugar.", SpanishOrdinalMarks, "1.º lugar.");
    }

    #[test]
    fn corrects_2a() {
        assert_suggestion_result("2a vez.", SpanishOrdinalMarks, "2.ª vez.");
    }

    #[test]
    fn corrects_bare_masculine_mark() {
        assert_suggestion_result("3º piso.", SpanishOrdinalMarks, "3.º piso.");
    }

    #[test]
    fn corrects_bare_feminine_mark() {
        assert_suggestion_result("4ª planta.", SpanishOrdinalMarks, "4.ª planta.");
    }

    #[test]
    fn corrects_1ro() {
        assert_suggestion_result("1ro lugar.", SpanishOrdinalMarks, "1.º lugar.");
    }

    #[test]
    fn corrects_2do() {
        assert_suggestion_result("2do piso.", SpanishOrdinalMarks, "2.º piso.");
    }

    #[test]
    fn corrects_3ra() {
        assert_suggestion_result("3ra vez.", SpanishOrdinalMarks, "3.ª vez.");
    }

    #[test]
    fn no_lint_for_correct_ordinal() {
        for text in ["1.º lugar.", "2.ª vez.", "3.º piso."] {
            assert_lint_count(text, SpanishOrdinalMarks, 0);
        }
    }
}
