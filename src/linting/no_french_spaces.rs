use super::{Lint, LintKind, Linter, Suggestion};
use crate::{Document, TokenStringExt};

#[derive(Debug, Default)]
pub struct NoFrenchSpaces;

impl Linter for NoFrenchSpaces {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut output = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            if !crate::zones::is_prose(sentence, source) {
                continue;
            }
            let Some(span) = sentence.span() else {
                continue;
            };
            for index in span.start..span.end {
                if !matches!(source[index], ' ' | '\t') {
                    continue;
                }
                if index > span.start && source[index - 1] == '\n' {
                    continue;
                }
                let mut end = index;
                while end < span.end && matches!(source[end], ' ' | '\t') {
                    end += 1;
                }
                let Some(next) = source.get(end) else {
                    continue;
                };
                if !matches!(next, '?' | '!' | ':' | ';' | '»' | ')' | ']' | ',' | '.') {
                    continue;
                }
                output.push(Lint {
                    span: crate::Span::new(index, end),
                    lint_kind: LintKind::Formatting,
                    suggestions: vec![Suggestion::Remove],
                    message: "No se recomienda usar espacios a la francesa.".to_owned(),
                    priority: 15,
                });
            }
        }

        output
    }

    fn description(&self) -> &str {
        "Evita insertar espacios a la francesa por accidente."
    }
}

#[cfg(test)]
mod tests {
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    use super::NoFrenchSpaces;

    #[test]
    fn fixes_space_before_question_mark() {
        assert_suggestion_result("¿Qué pasa ?", NoFrenchSpaces, "¿Qué pasa?");
    }

    #[test]
    fn fixes_space_before_colon() {
        assert_suggestion_result("Dijo : hola.", NoFrenchSpaces, "Dijo: hola.");
    }

    #[test]
    fn no_lint_for_double_space_between_sentences() {
        assert_lint_count("Esto es una frase.  Esto es otra frase.", NoFrenchSpaces, 0);
    }
}
