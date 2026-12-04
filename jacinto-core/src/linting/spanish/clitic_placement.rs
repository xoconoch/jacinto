use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::{verb_mood, word_in};
use crate::{Document, Mood, NonFiniteVerbForm, Token, TokenStringExt};

static CLITICS: &[&str] = &[
    "me", "te", "se", "nos", "os", "lo", "la", "los", "las", "le", "les",
];

static PREPOSITIONS: &[&str] = &["a", "de", "por", "para", "con"];

fn is_placement_target(token: &Token) -> bool {
    token
        .kind
        .as_word()
        .and_then(|word| word.as_ref())
        .and_then(|meta| meta.verb)
        .and_then(|verb| verb.spanish)
        .and_then(|spanish| spanish.non_finite)
        .is_some_and(|non_finite| {
            matches!(
                non_finite,
                NonFiniteVerbForm::Infinitive | NonFiniteVerbForm::Gerund
            )
        })
}

/// Flags clitics placed between a finite verb and a non-finite verb.
///
/// `Quiero lo ver` → `Lo quiero ver`; `Voy a lo ver` → `Lo voy a ver`.
pub struct SpanishCliticPlacement;

impl Linter for SpanishCliticPlacement {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();

            for (index, auxiliary) in words.iter().enumerate() {
                let Some(mood) = verb_mood(auxiliary) else {
                    continue;
                };
                if mood == Mood::Imperative {
                    continue;
                }

                let mut cursor = index + 1;
                let mut preposition: Option<&Token> = None;
                if let Some(candidate) = words.get(cursor)
                    && word_in(candidate, source, PREPOSITIONS)
                {
                    preposition = Some(candidate);
                    cursor += 1;
                }

                let clitic_start = cursor;
                while cursor < words.len() && word_in(words[cursor], source, CLITICS) {
                    cursor += 1;
                }
                if cursor == clitic_start {
                    continue;
                }

                let Some(non_finite) = words.get(cursor) else {
                    continue;
                };
                if !is_placement_target(non_finite) {
                    continue;
                }

                let clitics: Vec<String> = words[clitic_start..cursor]
                    .iter()
                    .map(|word| word.get_ch(source).iter().collect())
                    .collect();
                let span = crate::Span::new(auxiliary.span.start, words[cursor - 1].span.end);
                let mut replacement = clitics.join(" ");
                replacement.push(' ');
                replacement.push_str(&auxiliary.get_ch(source).iter().collect::<String>());
                if let Some(preposition) = preposition {
                    replacement.push(' ');
                    replacement.push_str(&preposition.get_ch(source).iter().collect::<String>());
                }

                lints.push(Lint {
                    span,
                    lint_kind: LintKind::WordOrder,
                    suggestions: vec![Suggestion::replace_with_match_case(
                        replacement.chars().collect(),
                        &source[span.start..span.end],
                    )],
                    message: "El pronombre átono va antes del verbo conjugado, no entre el auxiliar y el no finito."
                        .to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Coloca los pronombres átonos antes del verbo conjugado: `Quiero lo ver` → `Lo quiero ver`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishCliticPlacement;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_quiero_lo_ver() {
        assert_suggestion_result("Quiero lo ver.", SpanishCliticPlacement, "Lo quiero ver.");
    }

    #[test]
    fn corrects_puedo_te_ayudar() {
        assert_suggestion_result(
            "Puedo te ayudar.",
            SpanishCliticPlacement,
            "Te puedo ayudar.",
        );
    }

    #[test]
    fn corrects_voy_a_lo_ver() {
        assert_suggestion_result("Voy a lo ver.", SpanishCliticPlacement, "Lo voy a ver.");
    }

    #[test]
    fn corrects_estoy_lo_haciendo() {
        assert_suggestion_result(
            "Estoy lo haciendo.",
            SpanishCliticPlacement,
            "Lo estoy haciendo.",
        );
    }

    #[test]
    fn corrects_debo_le_decir() {
        assert_suggestion_result("Debo le decir.", SpanishCliticPlacement, "Le debo decir.");
    }

    #[test]
    fn corrects_two_clitics() {
        assert_suggestion_result(
            "Quiero me lo dar.",
            SpanishCliticPlacement,
            "Me lo quiero dar.",
        );
    }

    #[test]
    fn no_lint_for_lo_quiero_ver() {
        assert_lint_count("Lo quiero ver.", SpanishCliticPlacement, 0);
    }

    #[test]
    fn no_lint_for_quiero_verlo() {
        assert_lint_count("Quiero verlo.", SpanishCliticPlacement, 0);
    }

    #[test]
    fn no_lint_for_lo_voy_a_ver() {
        assert_lint_count("Lo voy a ver.", SpanishCliticPlacement, 0);
    }

    #[test]
    fn no_lint_for_me_lo_dio() {
        assert_lint_count("Me lo dio.", SpanishCliticPlacement, 0);
    }

    #[test]
    fn no_lint_for_damelo() {
        assert_lint_count("Dámelo.", SpanishCliticPlacement, 0);
    }

    #[test]
    fn no_lint_for_lo_que_dije() {
        assert_lint_count("Lo que dije.", SpanishCliticPlacement, 0);
    }
}
