use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::{verb_mood, word_is};
use crate::{CharStringExt, Document, Token, TokenStringExt};

/// Wrong locution -> correct locution.
static LOCUTIONS: &[(&[&str], &str)] = &[
    (&["antes", "que"], "antes de que"),
    (&["después", "que"], "después de que"),
    (&["en", "caso", "que"], "en caso de que"),
    (&["a", "pesar", "que"], "a pesar de que"),
    (&["por", "miedo", "que"], "por miedo a que"),
    (&["por", "miedo", "de", "que"], "por miedo a que"),
    (&["a", "fin", "que"], "a fin de que"),
    (&["a", "condición", "que"], "a condición de que"),
    (&["en", "vez", "que"], "en vez de que"),
    (&["con", "el", "objeto", "que"], "con el objeto de que"),
    (
        &["con", "la", "finalidad", "que"],
        "con la finalidad de que",
    ),
    (&["a", "menos", "de", "que"], "a menos que"),
    (&["a", "no", "ser", "de", "que"], "a no ser que"),
    (&["una", "vez", "de", "que"], "una vez que"),
    (&["a", "medida", "de", "que"], "a medida que"),
    (&["de", "manera", "de", "que"], "de manera que"),
    (&["así", "es", "de", "que"], "así es que"),
    (&["as", "í", "es", "de", "que"], "así es que"),
];

static PREVERBAL: &[&str] = &[
    "me", "te", "se", "nos", "os", "lo", "la", "los", "las", "le", "les", "no", "nunca", "jamás",
    "tampoco", "ya", "siempre", "también", "aún", "todavía",
];

fn clause_starts_after(words: &[&Token], index: usize, source: &[char]) -> bool {
    let mut cursor = index;
    while cursor < words.len() && word_is_any(words[cursor], source, PREVERBAL) {
        cursor += 1;
    }
    words
        .get(cursor)
        .is_some_and(|token| verb_mood(token).is_some())
}

fn word_is_any(token: &Token, source: &[char], words: &[&str]) -> bool {
    token
        .get_ch(source)
        .to_lower()
        .as_ref()
        .eq_any_ignore_ascii_case_str(words)
}

/// Fixes missing prepositions in high-confidence Spanish locutions.
pub struct SpanishPrepositionalLocutions;

impl Linter for SpanishPrepositionalLocutions {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();

            for (index, word) in words.iter().enumerate() {
                for (phrase, replacement) in LOCUTIONS {
                    if index + phrase.len() >= words.len() {
                        continue;
                    }
                    let matches = phrase
                        .iter()
                        .enumerate()
                        .all(|(offset, part)| word_is(words[index + offset], source, part));
                    if !matches {
                        continue;
                    }

                    if !clause_starts_after(&words, index + phrase.len(), source) {
                        continue;
                    }

                    let span =
                        crate::Span::new(word.span.start, words[index + phrase.len() - 1].span.end);
                    lints.push(Lint {
                        span,
                        lint_kind: LintKind::Grammar,
                        suggestions: vec![Suggestion::replace_with_match_case(
                            replacement.chars().collect(),
                            &source[span.start..span.end],
                        )],
                        message: format!("La locución correcta es `{replacement}`."),
                        ..Default::default()
                    });
                    break;
                }
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Corrige locuciones prepositivas: `antes que` → `antes de que`, `en caso que` → `en caso de que`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishPrepositionalLocutions;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_antes_que() {
        assert_suggestion_result(
            "Antes que llegues, avísame.",
            SpanishPrepositionalLocutions,
            "Antes de que llegues, avísame.",
        );
    }

    #[test]
    fn corrects_despues_que() {
        assert_suggestion_result(
            "Después que salgas, llámame.",
            SpanishPrepositionalLocutions,
            "Después de que salgas, llámame.",
        );
    }

    #[test]
    fn corrects_en_caso_que() {
        assert_suggestion_result(
            "En caso que vengas, avisa.",
            SpanishPrepositionalLocutions,
            "En caso de que vengas, avisa.",
        );
    }

    #[test]
    fn corrects_a_pesar_que() {
        assert_suggestion_result(
            "A pesar que llueve, salgo.",
            SpanishPrepositionalLocutions,
            "A pesar de que llueve, salgo.",
        );
    }

    #[test]
    fn corrects_por_miedo_que() {
        assert_suggestion_result(
            "No voy por miedo que me vean.",
            SpanishPrepositionalLocutions,
            "No voy por miedo a que me vean.",
        );
    }

    #[test]
    fn corrects_por_miedo_de_que() {
        assert_suggestion_result(
            "No voy por miedo de que me vean.",
            SpanishPrepositionalLocutions,
            "No voy por miedo a que me vean.",
        );
    }

    #[test]
    fn corrects_a_fin_que() {
        assert_suggestion_result(
            "A fin que apruebes, estudia.",
            SpanishPrepositionalLocutions,
            "A fin de que apruebes, estudia.",
        );
    }

    #[test]
    fn corrects_a_condicion_que() {
        assert_suggestion_result(
            "A condición que vengas, iré.",
            SpanishPrepositionalLocutions,
            "A condición de que vengas, iré.",
        );
    }

    #[test]
    fn corrects_en_vez_que() {
        assert_suggestion_result(
            "En vez que estudies, juegas.",
            SpanishPrepositionalLocutions,
            "En vez de que estudies, juegas.",
        );
    }

    #[test]
    fn corrects_inverse_dequeismo() {
        for (wrong, right) in [
            ("A menos de que llueva.", "A menos que llueva."),
            ("A no ser de que vengas.", "A no ser que vengas."),
            ("Una vez de que termine.", "Una vez que termine."),
            ("A medida de que crece.", "A medida que crece."),
            ("De manera de que funcione.", "De manera que funcione."),
            ("Así es de que vamos.", "Así es que vamos."),
        ] {
            assert_suggestion_result(wrong, SpanishPrepositionalLocutions, right);
        }
    }

    #[test]
    fn no_lint_for_correct_locutions() {
        for text in [
            "Antes de que llegues, avísame.",
            "Después de que salgas, llámame.",
            "En caso de que vengas, avisa.",
            "A pesar de que llueve, salgo.",
            "No voy por miedo a que me vean.",
            "A fin de que apruebes, estudia.",
            "A condición de que vengas, iré.",
            "En vez de que estudies, juegas.",
        ] {
            assert_lint_count(text, SpanishPrepositionalLocutions, 0);
        }
    }

    #[test]
    fn no_lint_for_antes_que_nada() {
        assert_lint_count(
            "Antes que nada, descansa.",
            SpanishPrepositionalLocutions,
            0,
        );
    }

    #[test]
    fn no_lint_for_other_phrase() {
        assert_lint_count("Antes de salir, avisa.", SpanishPrepositionalLocutions, 0);
    }
}
