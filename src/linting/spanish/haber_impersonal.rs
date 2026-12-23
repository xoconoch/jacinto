use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::{is_haber_form, word_is};
use crate::{CharStringExt, Document, NonFiniteVerbForm, Token, TokenStringExt};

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

/// Flags standalone `haber que` where the impersonal present `hay que` is required.
pub struct SpanishHaberImpersonal;

impl Linter for SpanishHaberImpersonal {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();

            for (index, word) in words.iter().enumerate() {
                let lower = word.get_ch(source).to_lower();
                if !lower.as_ref().eq_str("haber") {
                    continue;
                }
                let Some(que) = words.get(index + 1) else {
                    continue;
                };
                if !word_is(que, source, "que") {
                    continue;
                }
                let Some(infinitive) = words.get(index + 2) else {
                    continue;
                };
                if !is_infinitive(infinitive) {
                    continue;
                }

                // `puede haber que`, `va a haber que`, `debe haber que` are
                // valid: an auxiliary governs the infinitive.
                if index > 0 {
                    let previous = words[index - 1];
                    if is_haber_form(previous, source)
                        || previous.get_ch(source).to_lower().as_ref().eq_str("a")
                        || super::agreement::verb_agreement(previous).is_some()
                    {
                        continue;
                    }
                }

                lints.push(Lint {
                    span: word.span,
                    lint_kind: LintKind::Grammar,
                    suggestions: vec![Suggestion::replace_with_match_case(
                        "hay".chars().collect(),
                        word.get_ch(source),
                    )],
                    message: "La impersonal de obligación es `hay que` + infinitivo.".to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Corrige `haber que` a `hay que` cuando no hay auxiliar."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishHaberImpersonal;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_haber_que_estudiar() {
        assert_suggestion_result(
            "Haber que estudiar.",
            SpanishHaberImpersonal,
            "Hay que estudiar.",
        );
    }

    #[test]
    fn corrects_haber_que_trabajar() {
        assert_suggestion_result(
            "Haber que trabajar.",
            SpanishHaberImpersonal,
            "Hay que trabajar.",
        );
    }

    #[test]
    fn no_lint_for_hay_que() {
        assert_lint_count("Hay que estudiar.", SpanishHaberImpersonal, 0);
    }

    #[test]
    fn no_lint_for_va_a_haber_que() {
        assert_lint_count("Va a haber que estudiar.", SpanishHaberImpersonal, 0);
    }

    #[test]
    fn no_lint_for_puede_haber_que() {
        assert_lint_count("Puede haber que estudiar.", SpanishHaberImpersonal, 0);
    }

    #[test]
    fn no_lint_for_haber_de() {
        assert_lint_count("He de estudiar.", SpanishHaberImpersonal, 0);
    }

    #[test]
    fn no_lint_for_haber_noun() {
        assert_lint_count("El haber que recibí.", SpanishHaberImpersonal, 0);
    }
}
