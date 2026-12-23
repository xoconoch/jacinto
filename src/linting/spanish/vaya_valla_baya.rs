use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::{word_in, word_is};
use crate::{CharStringExt, Document, Punctuation, Token, TokenKind, TokenStringExt};

static TRIGGERS: &[&str] = &[
    "espero",
    "esperaba",
    "quiero",
    "quería",
    "deseo",
    "deseaba",
    "necesito",
    "prefiero",
    "pido",
    "ruego",
    "sugiero",
    "recomiendo",
    "ojalá",
    "puede",
    "pueden",
];

fn trigger_before(words: &[&Token], index: usize, source: &[char]) -> bool {
    for offset in 1..=3 {
        if let Some(word) = index.checked_sub(offset).and_then(|index| words.get(index))
            && word_in(word, source, TRIGGERS)
        {
            return true;
        }
    }
    false
}

fn is_exclamation_start(words: &[&Token], index: usize, source: &[char]) -> bool {
    if index == 0 {
        return true;
    }
    let previous = words[index - 1];
    word_is(previous, source, "¡")
        || previous.kind == TokenKind::Punctuation(Punctuation::InvertedBang)
}

fn next_is_infinitive_like(token: &Token) -> bool {
    token
        .kind
        .as_word()
        .and_then(|word| word.as_ref())
        .and_then(|meta| meta.verb)
        .and_then(|verb| verb.spanish)
        .is_some_and(|spanish| spanish.non_finite.is_some())
}

/// Distinguishes `vaya` (ir/subjunctive/interjection), `valla` (fence) and
/// `baya` (berry).
pub struct SpanishVayaVallaBaya;

impl Linter for SpanishVayaVallaBaya {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();

            for (index, word) in words.iter().enumerate() {
                let text = word.get_ch(source).to_lower();
                let previous = index.checked_sub(1).and_then(|index| words.get(index));
                let next = words.get(index + 1);

                let subjunctive = matches!(text.as_ref().to_string().as_str(), "valla" | "baya")
                    && previous.is_some_and(|previous| word_is(previous, source, "que"))
                    && trigger_before(&words, index - 1, source);

                let interjection = matches!(text.as_ref().to_string().as_str(), "valla" | "baya")
                    && is_exclamation_start(&words, index, source)
                    && (next.is_none()
                        || next.is_some_and(|next| {
                            next.kind.is_sentence_terminator()
                                || (word_is(next, source, "a")
                                    && words
                                        .get(index + 2)
                                        .is_some_and(|token| next_is_infinitive_like(token)))
                        }));

                if !subjunctive && !interjection {
                    continue;
                }

                lints.push(Lint {
                    span: word.span,
                    lint_kind: LintKind::WordChoice,
                    suggestions: vec![Suggestion::replace_with_match_case(
                        "vaya".chars().collect(),
                        word.get_ch(source),
                    )],
                    message: "`Vaya` es el verbo ir o la interjección; `valla` es una cerca y `baya` un fruto."
                        .to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Distingue `vaya`, `valla` y `baya`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishVayaVallaBaya;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_espero_que_valla() {
        assert_suggestion_result(
            "Espero que valla.",
            SpanishVayaVallaBaya,
            "Espero que vaya.",
        );
    }

    #[test]
    fn corrects_espero_que_baya() {
        assert_suggestion_result("Espero que baya.", SpanishVayaVallaBaya, "Espero que vaya.");
    }

    #[test]
    fn corrects_exclamation_valla() {
        assert_suggestion_result("¡Valla!", SpanishVayaVallaBaya, "¡Vaya!");
    }

    #[test]
    fn corrects_exclamation_baya() {
        assert_suggestion_result("¡Baya!", SpanishVayaVallaBaya, "¡Vaya!");
    }

    #[test]
    fn corrects_valla_a_saber() {
        assert_suggestion_result("Valla a saber.", SpanishVayaVallaBaya, "Vaya a saber.");
    }

    #[test]
    fn no_lint_for_fence() {
        assert_lint_count("La valla es alta.", SpanishVayaVallaBaya, 0);
    }

    #[test]
    fn no_lint_for_berry() {
        assert_lint_count("La baya es dulce.", SpanishVayaVallaBaya, 0);
    }

    #[test]
    fn no_lint_for_correct_vaya() {
        assert_lint_count("Espero que vaya.", SpanishVayaVallaBaya, 0);
    }

    #[test]
    fn no_lint_for_interjection_vaya() {
        assert_lint_count("¡Vaya!", SpanishVayaVallaBaya, 0);
    }
}
