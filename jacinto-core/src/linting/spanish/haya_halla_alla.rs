use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::{word_in, word_is};
use crate::{CharStringExt, Document, Token, TokenStringExt};

static LOCATION_PREPOSITIONS: &[&str] = &["más", "por", "hacia", "para", "desde", "hasta"];

static SUBJUNCTIVE_TRIGGERS: &[&str] = &[
    "espero",
    "esperaba",
    "quiero",
    "quería",
    "deseo",
    "deseaba",
    "necesito",
    "necesitaba",
    "prefiero",
    "prefería",
    "pido",
    "pedía",
    "ruego",
    "sugiero",
    "recomiendo",
    "ojalá",
    "puede",
    "pueden",
    "importante",
    "posible",
    "mejor",
    "conviene",
    "antes",
    "para",
    "sin",
];

fn lower_text(token: &Token, source: &[char]) -> String {
    token.get_ch(source).to_lower().iter().collect()
}

fn trigger_before(words: &[&Token], index: usize, source: &[char]) -> bool {
    for offset in 1..=3 {
        if let Some(word) = index.checked_sub(offset).and_then(|index| words.get(index))
            && word_in(word, source, SUBJUNCTIVE_TRIGGERS)
        {
            return true;
        }
    }
    false
}

/// Distinguishes `haya` (haber/subjunctive), `halla` (hallar) and `allá` (place).
pub struct SpanishHayaHallaAlla;

impl Linter for SpanishHayaHallaAlla {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();

            for (index, word) in words.iter().enumerate() {
                let text = lower_text(word, source);
                let previous = index.checked_sub(1).and_then(|index| words.get(index));

                if (text == "allá" || text == "halla" || text == "haya")
                    && let Some(previous) = previous
                    && word_in(previous, source, LOCATION_PREPOSITIONS)
                    && text != "allá"
                {
                    lints.push(Lint {
                        span: word.span,
                        lint_kind: LintKind::WordChoice,
                        suggestions: vec![Suggestion::replace_with_match_case(
                            "allá".chars().collect(),
                            word.get_ch(source),
                        )],
                        message: "Para expresar lugar se escribe `allá`.".to_owned(),
                        ..Default::default()
                    });
                    continue;
                }

                let direct_trigger = previous.is_some_and(|previous| {
                    word_in(previous, source, &["ojalá", "ojala", "quizá", "quizás"])
                });
                let que_trigger = previous.is_some_and(|previous| word_is(previous, source, "que"))
                    && trigger_before(&words, index - 1, source);
                if (text == "halla" || text == "allá") && (direct_trigger || que_trigger) {
                    lints.push(Lint {
                        span: word.span,
                        lint_kind: LintKind::WordChoice,
                        suggestions: vec![Suggestion::replace_with_match_case(
                            "haya".chars().collect(),
                            word.get_ch(source),
                        )],
                        message: "El subjuntivo de `haber` es `haya`.".to_owned(),
                        ..Default::default()
                    });
                }
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Distingue `haya`, `halla` y `allá`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishHayaHallaAlla;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_mas_halla() {
        assert_suggestion_result("Más halla.", SpanishHayaHallaAlla, "Más allá.");
    }

    #[test]
    fn corrects_mas_haya() {
        assert_suggestion_result("Más haya.", SpanishHayaHallaAlla, "Más allá.");
    }

    #[test]
    fn corrects_por_halla() {
        assert_suggestion_result("Por halla.", SpanishHayaHallaAlla, "Por allá.");
    }

    #[test]
    fn corrects_hacia_haya() {
        assert_suggestion_result("Hacia haya.", SpanishHayaHallaAlla, "Hacia allá.");
    }

    #[test]
    fn corrects_espero_que_halla() {
        assert_suggestion_result(
            "Espero que halla llegado.",
            SpanishHayaHallaAlla,
            "Espero que haya llegado.",
        );
    }

    #[test]
    fn corrects_ojala_halla() {
        assert_suggestion_result(
            "Ojalá halla venido.",
            SpanishHayaHallaAlla,
            "Ojalá haya venido.",
        );
    }

    #[test]
    fn corrects_espero_que_alla() {
        assert_suggestion_result(
            "Espero que allá llegado.",
            SpanishHayaHallaAlla,
            "Espero que haya llegado.",
        );
    }

    #[test]
    fn no_lint_for_correct_forms() {
        for text in [
            "Más allá.",
            "Por allá.",
            "Espero que haya llegado.",
            "Ojalá haya venido.",
            "Se halla en Madrid.",
            "Allá en la montaña.",
        ] {
            assert_lint_count(text, SpanishHayaHallaAlla, 0);
        }
    }

    #[test]
    fn no_lint_for_hallar_verb() {
        assert_lint_count("Halla la solución.", SpanishHayaHallaAlla, 0);
    }
}
