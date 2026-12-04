use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{CharStringExt, Document, TokenStringExt};

/// Flags the epenthetic `-jieron` preterite ending.
pub struct SpanishPreteriteEndings;

impl Linter for SpanishPreteriteEndings {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for word in document.iter_words() {
            let text = word.get_ch(source);
            let lower = text.to_lower();
            let lower_string: String = lower.iter().collect();

            if let Some(stem) = lower_string.strip_suffix("jieron") {
                let replacement: Vec<char> = format!("{stem}jeron").chars().collect();
                lints.push(Lint {
                    span: word.span,
                    lint_kind: LintKind::Nonstandard,
                    suggestions: vec![Suggestion::replace_with_match_case(replacement, text)],
                    message: "La tercera persona del pretérito es `-jeron`, no `-jieron`."
                        .to_owned(),
                    priority: 50,
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Corrige la terminación no estándar `-jieron`: `dijieron` → `dijeron`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishPreteriteEndings;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_dijieron() {
        assert_suggestion_result("Ellos dijieron.", SpanishPreteriteEndings, "Ellos dijeron.");
    }

    #[test]
    fn corrects_trajieron() {
        assert_suggestion_result(
            "Ellos trajieron.",
            SpanishPreteriteEndings,
            "Ellos trajeron.",
        );
    }

    #[test]
    fn corrects_produjieron() {
        assert_suggestion_result(
            "Ellos produjieron.",
            SpanishPreteriteEndings,
            "Ellos produjeron.",
        );
    }

    #[test]
    fn no_lint_for_standard_preterite() {
        for text in [
            "Tú hablaste.",
            "Tú comiste.",
            "Ellos dijeron.",
            "Ellos trajeron.",
        ] {
            assert_lint_count(text, SpanishPreteriteEndings, 0);
        }
    }

    #[test]
    fn no_lint_for_valid_subjunctive() {
        assert_lint_count("No quiero que cuestes tanto.", SpanishPreteriteEndings, 0);
    }

    #[test]
    fn no_lint_for_present_vistes() {
        assert_lint_count("Tú vistes bien.", SpanishPreteriteEndings, 0);
    }

    #[test]
    fn no_lint_for_nouns() {
        assert_lint_count("Los huéspedes llegaron.", SpanishPreteriteEndings, 0);
    }
}
