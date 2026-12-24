use std::sync::LazyLock;

use hashbrown::HashMap;

use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::{verb_mood, word_is};
use crate::{CharStringExt, Document, Mood, Token, TokenStringExt};

/// Words that may appear between `si` and the verb.
static PREVERBAL_WORDS: &[&str] = &[
    "no", "nunca", "jamás", "tampoco", "ya", "siempre", "también", "aún", "todavía", "me", "te",
    "se", "nos", "os", "lo", "la", "los", "las", "le", "les",
];

/// Contexts where `si` introduces an indirect question rather than a condition.
static INDIRECT_QUESTION_TRIGGERS: &[&[&str]] = &[
    &["no", "sé"],
    &["no", "sabe"],
    &["no", "sabemos"],
    &["no", "saben"],
    &["no", "recuerdo"],
    &["no", "recuerda"],
    &["me", "pregunto"],
    &["pregunté"],
    &["preguntó"],
    &["preguntaron"],
    &["pregunta"],
    &["dime"],
    &["dile"],
    &["averigua"],
    &["dijo"],
    &["dice"],
    &["no", "sabía"],
    &["no", "sabíamos"],
    &["no", "sabían"],
];

/// Conditional form -> imperfect subjunctive forms.
static CONDITIONAL_SUBJUNCTIVE: LazyLock<HashMap<Vec<char>, Vec<&'static str>>> =
    LazyLock::new(|| {
        let data = crate::decompress_static_str(include_bytes!(concat!(
            env!("OUT_DIR"),
            "/spanish_conditional_subjunctive.tsv.deflate"
        )));
        data.lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .filter_map(|line| {
                let mut parts = line.split('\t');
                let conditional = parts.next()?;
                let first = parts.next()?;
                let second = parts.next().unwrap_or("");
                let mut forms = vec![first];
                if !second.is_empty() {
                    forms.push(second);
                }
                Some((conditional.chars().collect(), forms))
            })
            .collect()
    });

fn is_indirect_question(words: &[&Token], index: usize, source: &[char]) -> bool {
    for trigger in INDIRECT_QUESTION_TRIGGERS {
        let Some(start) = index.checked_sub(trigger.len()) else {
            continue;
        };
        if trigger
            .iter()
            .enumerate()
            .all(|(offset, word)| word_is(words[start + offset], source, word))
        {
            return true;
        }
    }
    false
}

/// Flags conditional forms in the protasis of a `si` clause.
pub struct SpanishConditionalProtasis;

impl Linter for SpanishConditionalProtasis {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();

            for (index, word) in words.iter().enumerate() {
                if !word_is(word, source, "si") {
                    continue;
                }
                if is_indirect_question(&words, index, source) {
                    continue;
                }
                if index > 0 && word_is(words[index - 1], source, "por") {
                    continue;
                }

                let mut verb_index = index + 1;
                let mut skipped = 0;
                while verb_index < words.len() && skipped < 5 {
                    if PREVERBAL_WORDS
                        .iter()
                        .any(|preverbal| word_is(words[verb_index], source, preverbal))
                    {
                        verb_index += 1;
                        skipped += 1;
                        continue;
                    }
                    break;
                }
                let Some(verb) = words.get(verb_index) else {
                    continue;
                };
                if verb_mood(verb) != Some(Mood::Conditional) {
                    continue;
                }

                let text = verb.get_ch(source);
                let lower = text.to_lower();
                let suggestions = CONDITIONAL_SUBJUNCTIVE
                    .get(lower.as_ref())
                    .map(|forms| {
                        forms
                            .iter()
                            .map(|form| {
                                Suggestion::replace_with_match_case(form.chars().collect(), text)
                            })
                            .collect()
                    })
                    .unwrap_or_default();

                lints.push(Lint {
                    span: verb.span,
                    lint_kind: LintKind::Grammar,
                    suggestions,
                    message: "En la prótasis con `si` se usa el imperfecto de subjuntivo, no el condicional."
                        .to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Corrige el condicional en prótasis: `Si tendría` → `Si tuviera`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishConditionalProtasis;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_si_tendria() {
        assert_suggestion_result(
            "Si tendría dinero, iría.",
            SpanishConditionalProtasis,
            "Si tuviera dinero, iría.",
        );
    }

    #[test]
    fn corrects_si_podria() {
        assert_suggestion_result(
            "Si podría, iría.",
            SpanishConditionalProtasis,
            "Si pudiera, iría.",
        );
    }

    #[test]
    fn corrects_si_seria() {
        assert_suggestion_result(
            "Si sería posible, lo haría.",
            SpanishConditionalProtasis,
            "Si fuera posible, lo haría.",
        );
    }

    #[test]
    fn corrects_si_querria() {
        assert_suggestion_result(
            "Si querría, lo haría.",
            SpanishConditionalProtasis,
            "Si quisiera, lo haría.",
        );
    }

    #[test]
    fn corrects_como_si_tendria() {
        assert_suggestion_result(
            "Como si tendría dinero.",
            SpanishConditionalProtasis,
            "Como si tuviera dinero.",
        );
    }

    #[test]
    fn corrects_with_negation() {
        assert_suggestion_result(
            "Si no tendría dinero, no iría.",
            SpanishConditionalProtasis,
            "Si no tuviera dinero, no iría.",
        );
    }

    #[test]
    fn no_lint_for_imperfect_subjunctive() {
        assert_lint_count("Si tuviera dinero, iría.", SpanishConditionalProtasis, 0);
    }

    #[test]
    fn no_lint_for_present_condition() {
        assert_lint_count("Si tengo dinero, voy.", SpanishConditionalProtasis, 0);
    }

    #[test]
    fn no_lint_for_indirect_question() {
        assert_lint_count("No sé si vendría.", SpanishConditionalProtasis, 0);
    }

    #[test]
    fn no_lint_for_reported_question() {
        assert_lint_count("Dijo si vendría.", SpanishConditionalProtasis, 0);
    }

    #[test]
    fn no_lint_for_answer_si() {
        assert_lint_count("Sí, quiero.", SpanishConditionalProtasis, 0);
    }

    #[test]
    fn no_lint_for_por_si() {
        assert_lint_count(
            "Por si vendría, preparé todo.",
            SpanishConditionalProtasis,
            0,
        );
    }
}
