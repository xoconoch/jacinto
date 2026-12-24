use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{CharStringExt, Document, Punctuation, Token, TokenKind, TokenStringExt};

/// Prepositions that can precede a relative `quien`/`quienes`.
static PREPOSITIONS: &[&str] = &[
    "a", "de", "con", "para", "por", "en", "sin", "sobre", "entre", "hacia", "hasta", "contra",
    "según", "como",
];

/// Words close before `quién` that introduce direct or indirect questions.
static INTERROGATIVE_TRIGGERS: &[&str] = &[
    "sé",
    "sabe",
    "sabes",
    "sabemos",
    "saben",
    "sabía",
    "sabían",
    "recuerdo",
    "recuerda",
    "recuerdan",
    "entiendo",
    "entiende",
    "entienden",
    "importa",
    "pregunto",
    "pregunté",
    "preguntaste",
    "preguntó",
    "preguntaron",
    "preguntaba",
    "preguntaban",
    "pregunta",
    "dime",
    "dile",
    "cuéntame",
    "explícame",
    "averigua",
    "averigüé",
    "averiguar",
    "ignoro",
    "ignora",
    "dudo",
    "duda",
    "sospecho",
    "sospecha",
    "quisiera",
    "querría",
    "gustaría",
    "saber",
    "conocer",
    "seguro",
    "segura",
    "claro",
    "evidente",
    "desconozco",
    "adivina",
];

/// Forms that typically keep the accent in the interrogative idiom `quién sabe`.
static INTERROGATIVE_FOLLOWERS: &[&str] = &["sabe", "sabrá", "sabrán"];

fn is_word(token: &Token) -> bool {
    matches!(token.kind, TokenKind::Word(_))
}

fn is_comma(token: &Token) -> bool {
    matches!(token.kind, TokenKind::Punctuation(Punctuation::Comma))
}

fn word_in(token: &Token, source: &[char], words: &[&str]) -> bool {
    token
        .get_ch(source)
        .to_lower()
        .as_ref()
        .eq_any_ignore_ascii_case_str(words)
}

fn previous_non_whitespace(tokens: &[&Token], index: usize) -> Option<usize> {
    tokens[..index]
        .iter()
        .rposition(|token| !token.kind.is_whitespace())
}

fn next_non_whitespace(tokens: &[&Token], index: usize) -> Option<usize> {
    tokens[index + 1..]
        .iter()
        .position(|token| !token.kind.is_whitespace())
        .map(|offset| index + 1 + offset)
}

fn has_question_or_exclamation_punctuation(tokens: &[&Token]) -> bool {
    tokens.iter().any(|token| {
        matches!(
            token.kind,
            TokenKind::Punctuation(
                Punctuation::Question
                    | Punctuation::InvertedQuestion
                    | Punctuation::Bang
                    | Punctuation::InvertedBang
            )
        )
    })
}

fn has_interrogative_trigger_before(tokens: &[&Token], index: usize, source: &[char]) -> bool {
    let mut words_seen = 0usize;
    for token in tokens[..index].iter().rev() {
        if !is_word(token) {
            continue;
        }
        if word_in(token, source, INTERROGATIVE_TRIGGERS) {
            return true;
        }
        words_seen += 1;
        if words_seen >= 5 {
            break;
        }
    }
    false
}

fn is_nominal(token: &Token) -> bool {
    token.kind.is_noun() || token.kind.is_pronoun()
}

fn has_relative_context(tokens: &[&Token], index: usize, source: &[char]) -> bool {
    let Some(prev_index) = previous_non_whitespace(tokens, index) else {
        return false;
    };
    let prev = tokens[prev_index];

    if is_comma(prev) {
        return true;
    }

    if !is_word(prev) {
        return false;
    }

    if word_in(prev, source, PREPOSITIONS) {
        return previous_non_whitespace(tokens, prev_index).is_some_and(|before_index| {
            let before = tokens[before_index];
            is_comma(before) || is_nominal(before)
        });
    }

    is_nominal(prev)
}

/// Removes the accent from `quién`/`quiénes` when they are relative pronouns.
pub struct SpanishRelativeQuienAccent;

impl Linter for SpanishRelativeQuienAccent {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let tokens: Vec<&Token> = sentence.iter().collect();

            if has_question_or_exclamation_punctuation(&tokens) {
                continue;
            }

            for (index, token) in tokens.iter().enumerate() {
                if !is_word(token) {
                    continue;
                }

                let text = token.get_ch(source);
                let lower = text.to_lower();
                let suggestion = if lower.as_ref().eq_str("quién") {
                    "quien"
                } else if lower.as_ref().eq_str("quiénes") {
                    "quienes"
                } else {
                    continue;
                };

                if has_interrogative_trigger_before(&tokens, index, source) {
                    continue;
                }

                let Some(next_index) = next_non_whitespace(&tokens, index) else {
                    continue;
                };
                let next = tokens[next_index];
                if !is_word(next) || word_in(next, source, INTERROGATIVE_FOLLOWERS) {
                    continue;
                }

                if !has_relative_context(&tokens, index, source) {
                    continue;
                }

                lints.push(Lint {
                    span: token.span,
                    lint_kind: LintKind::Punctuation,
                    suggestions: vec![Suggestion::replace_with_match_case(
                        suggestion.chars().collect(),
                        text,
                    )],
                    message: "El relativo `quien` se escribe sin tilde.".to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Quita la tilde de `quién`/`quiénes` cuando son pronombres relativos: `Ella es Martha, quien mató a José`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishRelativeQuienAccent;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_relative_quien_after_comma() {
        assert_suggestion_result(
            "Ella es Martha, quién mató a José.",
            SpanishRelativeQuienAccent,
            "Ella es Martha, quien mató a José.",
        );
    }

    #[test]
    fn corrects_uppercase_relative_quien() {
        assert_suggestion_result(
            "Ella es Martha, Quién mató a José.",
            SpanishRelativeQuienAccent,
            "Ella es Martha, Quien mató a José.",
        );
    }

    #[test]
    fn corrects_all_caps_relative_quien() {
        assert_suggestion_result(
            "ELLA ES MARTHA, QUIÉN MATÓ A JOSÉ.",
            SpanishRelativeQuienAccent,
            "ELLA ES MARTHA, QUIEN MATÓ A JOSÉ.",
        );
    }

    #[test]
    fn corrects_plural_relative_quienes() {
        assert_suggestion_result(
            "Ellos son Marta y José, quiénes llegaron tarde.",
            SpanishRelativeQuienAccent,
            "Ellos son Marta y José, quienes llegaron tarde.",
        );
    }

    #[test]
    fn corrects_relative_quien_after_noun() {
        assert_suggestion_result(
            "La persona quién vino era conocida.",
            SpanishRelativeQuienAccent,
            "La persona quien vino era conocida.",
        );
    }

    #[test]
    fn corrects_relative_quien_after_preposition() {
        assert_suggestion_result(
            "La persona a quién vi ayer era famosa.",
            SpanishRelativeQuienAccent,
            "La persona a quien vi ayer era famosa.",
        );
    }

    #[test]
    fn corrects_relative_quien_after_comma_and_preposition() {
        assert_suggestion_result(
            "Ella es Martha, a quién vi ayer.",
            SpanishRelativeQuienAccent,
            "Ella es Martha, a quien vi ayer.",
        );
    }

    #[test]
    fn corrects_relative_quien_after_con() {
        assert_suggestion_result(
            "La mujer con quién vive es médica.",
            SpanishRelativeQuienAccent,
            "La mujer con quien vive es médica.",
        );
    }

    #[test]
    fn corrects_relative_quien_after_de() {
        assert_suggestion_result(
            "El libro de quién te hablé es interesante.",
            SpanishRelativeQuienAccent,
            "El libro de quien te hablé es interesante.",
        );
    }

    #[test]
    fn corrects_relative_quien_in_parenthetical() {
        assert_suggestion_result(
            "María, quién dirige el proyecto, llegó tarde.",
            SpanishRelativeQuienAccent,
            "María, quien dirige el proyecto, llegó tarde.",
        );
    }

    #[test]
    fn corrects_multiple_relative_quienes() {
        assert_lint_count(
            "Marta, quién lo vio, y José, quién lo oyó, llegaron.",
            SpanishRelativeQuienAccent,
            2,
        );
    }

    #[test]
    fn corrects_plural_relative_quienes_after_preposition() {
        assert_suggestion_result(
            "Los estudiantes, con quiénes hablé, aprobaron.",
            SpanishRelativeQuienAccent,
            "Los estudiantes, con quienes hablé, aprobaron.",
        );
    }

    #[test]
    fn no_lint_for_accented_interrogative() {
        assert_lint_count("¿Quién mató a José?", SpanishRelativeQuienAccent, 0);
    }

    #[test]
    fn no_lint_for_accented_prepositional_interrogative() {
        assert_lint_count("¿A quién buscas?", SpanishRelativeQuienAccent, 0);
    }

    #[test]
    fn no_lint_for_indirect_interrogative() {
        assert_lint_count("No sé quién mató a José.", SpanishRelativeQuienAccent, 0);
    }

    #[test]
    fn no_lint_for_indirect_interrogative_with_preposition() {
        assert_lint_count("No sé a quién buscar.", SpanishRelativeQuienAccent, 0);
    }

    #[test]
    fn no_lint_for_imperative_indirect_interrogative() {
        assert_lint_count("Dime quién vino.", SpanishRelativeQuienAccent, 0);
    }

    #[test]
    fn no_lint_for_reporting_indirect_interrogative() {
        assert_lint_count("Le pregunté quién era.", SpanishRelativeQuienAccent, 0);
    }

    #[test]
    fn no_lint_for_reporting_indirect_interrogative_with_preposition() {
        assert_lint_count(
            "Le pregunté a quién había visto.",
            SpanishRelativeQuienAccent,
            0,
        );
    }

    #[test]
    fn no_lint_for_quiz_indirect_interrogative() {
        assert_lint_count("Me pregunto quién lo hizo.", SpanishRelativeQuienAccent, 0);
    }

    #[test]
    fn no_lint_for_infinitive_indirect_interrogative() {
        assert_lint_count(
            "Quisiera saber quién lo hizo.",
            SpanishRelativeQuienAccent,
            0,
        );
    }

    #[test]
    fn no_lint_for_quien_sabe_idiom() {
        assert_lint_count("Quién sabe.", SpanishRelativeQuienAccent, 0);
    }

    #[test]
    fn no_lint_for_quien_sabe_after_comma() {
        assert_lint_count("Ella es Martha, quién sabe.", SpanishRelativeQuienAccent, 0);
    }

    #[test]
    fn no_lint_for_exclamation_with_quien() {
        assert_lint_count("¡Quién lo diría!", SpanishRelativeQuienAccent, 0);
    }

    #[test]
    fn no_lint_for_unaccented_relative_quien() {
        assert_lint_count(
            "Ella es Martha, quien mató a José.",
            SpanishRelativeQuienAccent,
            0,
        );
    }

    #[test]
    fn no_lint_for_unaccented_plural_relative() {
        assert_lint_count(
            "Ellos son Marta y José, quienes llegaron tarde.",
            SpanishRelativeQuienAccent,
            0,
        );
    }

    #[test]
    fn no_lint_for_question_after_comma() {
        assert_lint_count(
            "Ella es Martha, ¿quién mató a José?",
            SpanishRelativeQuienAccent,
            0,
        );
    }
}
