use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::{word_in, word_is};
use crate::{Document, NonFiniteVerbForm, Token, TokenStringExt};

static FOLLOWERS: &[&str] = &[
    "el", "la", "los", "las", "un", "una", "unos", "unas", "este", "esta", "estos", "estas", "ese",
    "esa", "esos", "esas", "mucho", "mucha", "muchos", "muchas", "poco", "poca", "pocos", "pocas",
    "alguno", "alguna", "algunos", "algunas", "ninguno", "ninguna",
];

fn is_infinitive(token: &Token) -> bool {
    token
        .kind
        .as_word()
        .and_then(|word| word.as_ref())
        .and_then(|meta| meta.verb)
        .and_then(|verb| verb.spanish)
        .and_then(|spanish| spanish.non_finite)
        == Some(NonFiniteVerbForm::Infinitive)
}

/// Corrects `ahí` where existential `hay` is required.
pub struct SpanishAhiHay;

impl Linter for SpanishAhiHay {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();

            for (index, word) in words.iter().enumerate() {
                if !word_is(word, source, "ahí") {
                    continue;
                }
                let Some(next) = words.get(index + 1) else {
                    continue;
                };

                let requires_hay = word_in(next, source, FOLLOWERS)
                    || next.kind.is_number()
                    || (word_is(next, source, "que")
                        && words
                            .get(index + 2)
                            .is_some_and(|token| is_infinitive(token)));
                if !requires_hay {
                    continue;
                }

                lints.push(Lint {
                    span: word.span,
                    lint_kind: LintKind::WordChoice,
                    suggestions: vec![Suggestion::replace_with_match_case(
                        "hay".chars().collect(),
                        word.get_ch(source),
                    )],
                    message: "`Hay` es el verbo haber; `ahí` indica lugar.".to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Distingue `hay` (verbo) de `ahí` (lugar)."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishAhiHay;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_ahi_muchos() {
        assert_suggestion_result("Ahí muchos libros.", SpanishAhiHay, "Hay muchos libros.");
    }

    #[test]
    fn corrects_ahi_un_problema() {
        assert_suggestion_result("Ahí un problema.", SpanishAhiHay, "Hay un problema.");
    }

    #[test]
    fn corrects_ahi_que_estudiar() {
        assert_suggestion_result("Ahí que estudiar.", SpanishAhiHay, "Hay que estudiar.");
    }

    #[test]
    fn no_lint_for_ahi_esta() {
        assert_lint_count("Ahí está el libro.", SpanishAhiHay, 0);
    }

    #[test]
    fn no_lint_for_hay() {
        assert_lint_count("Hay muchos libros.", SpanishAhiHay, 0);
    }

    #[test]
    fn no_lint_for_ahi_solo() {
        assert_lint_count("Vamos ahí.", SpanishAhiHay, 0);
    }
}
