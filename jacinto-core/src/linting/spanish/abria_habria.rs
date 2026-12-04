use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{CharStringExt, Document, NonFiniteVerbForm, Token, TokenStringExt};

static PARTICIPLES: &[&str] = &[
    "sido",
    "podido",
    "querido",
    "tenido",
    "hecho",
    "dicho",
    "visto",
    "ido",
    "estado",
    "dado",
    "puesto",
    "vuelto",
    "muerto",
    "abierto",
    "cerrado",
    "roto",
    "escrito",
    "venido",
    "salido",
    "llegado",
    "comido",
    "bebido",
    "vivido",
    "hablado",
    "trabajado",
    "estudiado",
];

fn is_participle(token: &Token) -> bool {
    token
        .kind
        .as_word()
        .and_then(|word| word.as_ref())
        .and_then(|meta| meta.verb)
        .and_then(|verb| verb.spanish)
        .is_some_and(|spanish| spanish.non_finite == Some(NonFiniteVerbForm::PastParticiple))
}

/// Distinguishes `abría` (abrir, imperfect) from `habría` (haber, conditional).
pub struct SpanishAbriaHabria;

impl Linter for SpanishAbriaHabria {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();

            for (index, word) in words.iter().enumerate() {
                if !word.get_ch(source).to_lower().as_ref().eq_str("abría") {
                    continue;
                }
                let Some(next) = words.get(index + 1) else {
                    continue;
                };
                let next_text = next.get_ch(source).to_lower();
                if !(next_text.as_ref().eq_str("que")
                    || is_participle(next)
                    || PARTICIPLES
                        .iter()
                        .any(|participle| next_text.as_ref().eq_str(participle)))
                {
                    continue;
                }

                lints.push(Lint {
                    span: word.span,
                    lint_kind: LintKind::WordChoice,
                    suggestions: vec![Suggestion::replace_with_match_case(
                        "habría".chars().collect(),
                        word.get_ch(source),
                    )],
                    message: "`Habría` es el condicional de haber; `abría` es de abrir.".to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Distingue `abría` (abrir) de `habría` (haber)."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishAbriaHabria;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_abria_que() {
        assert_suggestion_result(
            "Abría que estudiar.",
            SpanishAbriaHabria,
            "Habría que estudiar.",
        );
    }

    #[test]
    fn corrects_abria_sido() {
        assert_suggestion_result(
            "Abría sido mejor.",
            SpanishAbriaHabria,
            "Habría sido mejor.",
        );
    }

    #[test]
    fn corrects_abria_podido() {
        assert_suggestion_result("Abría podido ir.", SpanishAbriaHabria, "Habría podido ir.");
    }

    #[test]
    fn corrects_abria_hecho() {
        assert_suggestion_result(
            "Abría hecho falta.",
            SpanishAbriaHabria,
            "Habría hecho falta.",
        );
    }

    #[test]
    fn no_lint_for_open_verb() {
        assert_lint_count("Abría la puerta.", SpanishAbriaHabria, 0);
    }

    #[test]
    fn no_lint_for_habria() {
        assert_lint_count("Habría que estudiar.", SpanishAbriaHabria, 0);
    }
}
