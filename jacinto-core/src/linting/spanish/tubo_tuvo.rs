use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::{word_in, word_is};
use crate::{Document, Token, TokenStringExt};

static FOLLOWERS: &[&str] = &[
    "problemas",
    "dificultades",
    "éxito",
    "éxitos",
    "razón",
    "miedo",
    "tiempo",
    "lugar",
    "oportunidad",
    "oportunidades",
    "suerte",
    "hijos",
    "hijas",
    "que",
];

fn is_determiner(token: &Token, source: &[char]) -> bool {
    word_in(
        token,
        source,
        &[
            "el", "la", "los", "las", "un", "una", "unos", "unas", "este", "esta", "estos", "estas",
        ],
    )
}

/// Distinguishes `tubo` (tube) from `tuvo` (tener, preterite).
pub struct SpanishTuboTuvo;

impl Linter for SpanishTuboTuvo {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();

            for (index, word) in words.iter().enumerate() {
                if !word_is(word, source, "tubo") {
                    continue;
                }
                if index > 0 && is_determiner(words[index - 1], source) {
                    continue;
                }
                let Some(next) = words.get(index + 1) else {
                    continue;
                };
                if !(word_is(next, source, "que")
                    || word_in(next, source, &["un", "una", "unos", "unas"])
                    || word_in(next, source, FOLLOWERS))
                {
                    continue;
                }

                lints.push(Lint {
                    span: word.span,
                    lint_kind: LintKind::WordChoice,
                    suggestions: vec![Suggestion::replace_with_match_case(
                        "tuvo".chars().collect(),
                        word.get_ch(source),
                    )],
                    message: "`Tuvo` es el pretérito de tener; `tubo` es un objeto cilíndrico."
                        .to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Distingue `tubo` (sustantivo) de `tuvo` (verbo tener)."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishTuboTuvo;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_tubo_que() {
        assert_suggestion_result("Tubo que irse.", SpanishTuboTuvo, "Tuvo que irse.");
    }

    #[test]
    fn corrects_tubo_un() {
        assert_suggestion_result("Tubo un accidente.", SpanishTuboTuvo, "Tuvo un accidente.");
    }

    #[test]
    fn corrects_tubo_problemas() {
        assert_suggestion_result("Tubo problemas.", SpanishTuboTuvo, "Tuvo problemas.");
    }

    #[test]
    fn corrects_tubo_lugar() {
        assert_suggestion_result("Tubo lugar.", SpanishTuboTuvo, "Tuvo lugar.");
    }

    #[test]
    fn no_lint_for_tube() {
        assert_lint_count("El tubo está roto.", SpanishTuboTuvo, 0);
    }

    #[test]
    fn no_lint_for_de_tubo() {
        assert_lint_count("Un tubo de metal.", SpanishTuboTuvo, 0);
    }

    #[test]
    fn no_lint_for_tuvo() {
        assert_lint_count("Tuvo que irse.", SpanishTuboTuvo, 0);
    }
}
