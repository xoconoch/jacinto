use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::{verb_mood, word_in};
use crate::{CharStringExt, Document, Mood, Token, TokenStringExt};

static PREVERBAL: &[&str] = &[
    "no", "nunca", "jamás", "tampoco", "ya", "siempre", "también", "aún", "todavía", "me", "te",
    "se", "nos", "os", "lo", "la", "los", "las", "le", "les",
];

/// Corrects sentence-initial `Con que` to `Conque` when it means "so".
pub struct SpanishConque;

impl Linter for SpanishConque {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();
            if words.len() < 3 {
                continue;
            }
            if !words[0].get_ch(source).to_lower().as_ref().eq_str("con")
                || !words[1].get_ch(source).to_lower().as_ref().eq_str("que")
            {
                continue;
            }

            let mut cursor = 2;
            while cursor < words.len() && word_in(words[cursor], source, PREVERBAL) {
                cursor += 1;
            }
            let Some(verb) = words.get(cursor) else {
                continue;
            };
            if verb_mood(verb) != Some(Mood::Indicative) {
                continue;
            }

            let span = crate::Span::new(words[0].span.start, words[1].span.end);
            lints.push(Lint {
                span,
                lint_kind: LintKind::WordChoice,
                suggestions: vec![Suggestion::replace_with_match_case(
                    "conque".chars().collect(),
                    &source[span.start..span.end],
                )],
                message: "`Conque` (así que) se escribe junto.".to_owned(),
                ..Default::default()
            });
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Distingue `conque` (así que) de `con que` (con el cual)."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishConque;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_con_que_no_vienes() {
        assert_suggestion_result("Con que no vienes.", SpanishConque, "Conque no vienes.");
    }

    #[test]
    fn corrects_con_que_llueve() {
        assert_suggestion_result("Con que llueve.", SpanishConque, "Conque llueve.");
    }

    #[test]
    fn corrects_con_que_capitalized() {
        assert_suggestion_result("CON QUE NO VIENES.", SpanishConque, "CONQUE NO VIENES.");
    }

    #[test]
    fn no_lint_for_subjunctive() {
        assert_lint_count("Con que me ayudes, basta.", SpanishConque, 0);
    }

    #[test]
    fn no_lint_for_correct_conque() {
        assert_lint_count("Conque no vienes.", SpanishConque, 0);
    }

    #[test]
    fn no_lint_for_relative_con_que() {
        assert_lint_count("La herramienta con que trabajo.", SpanishConque, 0);
    }
}
