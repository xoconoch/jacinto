use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{CharStringExt, Document, GrammaticalNumber, Token, TokenStringExt};

static PRONOUNS: &[&str] = &["me", "te", "le", "nos", "os", "les"];

/// singular -> plural pairs for verbs of affection.
static VERBS: &[(&str, &str)] = &[
    ("gusta", "gustan"),
    ("encanta", "encantan"),
    ("duele", "duelen"),
    ("interesa", "interesan"),
    ("falta", "faltan"),
    ("molesta", "molestan"),
    ("importa", "importan"),
];

/// Checks `gustar`-type verbs against the number of their subject noun.
pub struct SpanishGustarAgreement;

impl Linter for SpanishGustarAgreement {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<Token> = sentence.iter_words().cloned().collect();

            for i in 0..words.len().saturating_sub(1) {
                let pronoun = words[i].get_ch(source);
                if !PRONOUNS.iter().any(|p| pronoun.eq_str(p)) {
                    continue;
                }

                let verb = &words[i + 1];
                let verb_text = verb.get_ch(source);
                let Some((singular, plural)) = VERBS
                    .iter()
                    .find(|(s, p)| verb_text.eq_str(s) || verb_text.eq_str(p))
                else {
                    continue;
                };

                let mut noun_number = None;
                for candidate in words.iter().skip(i + 2).take(4) {
                    let Some(metadata) = candidate.kind.as_word() else {
                        continue;
                    };
                    let Some(metadata) = metadata.as_ref() else {
                        continue;
                    };
                    if metadata.noun.is_some() {
                        noun_number = metadata.grammatical_number;
                        break;
                    }
                }

                let Some(number) = noun_number else {
                    continue;
                };

                let replacement =
                    if number == GrammaticalNumber::Plural && verb_text.eq_str(singular) {
                        plural
                    } else if number == GrammaticalNumber::Singular && verb_text.eq_str(plural) {
                        singular
                    } else {
                        continue;
                    };

                lints.push(Lint {
                    span: verb.span,
                    lint_kind: LintKind::Agreement,
                    suggestions: vec![Suggestion::replace_with_match_case(
                        replacement.chars().collect(),
                        verb_text,
                    )],
                    message: "El verbo debe concordar con el sustantivo que funciona como sujeto."
                        .to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Concuerda verbos como `gustar`, `encantar` y `doler` con su sujeto."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishGustarAgreement;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_gusta_las_manzanas() {
        assert_suggestion_result(
            "Me gusta las manzanas.",
            SpanishGustarAgreement,
            "Me gustan las manzanas.",
        );
    }

    #[test]
    fn corrects_encanta_los_libros() {
        assert_suggestion_result(
            "Le encanta los libros.",
            SpanishGustarAgreement,
            "Le encantan los libros.",
        );
    }

    #[test]
    fn corrects_duele_las_piernas() {
        assert_suggestion_result(
            "Nos duele las piernas.",
            SpanishGustarAgreement,
            "Nos duelen las piernas.",
        );
    }

    #[test]
    fn corrects_interesan_el_libro() {
        assert_suggestion_result(
            "Me interesan el libro.",
            SpanishGustarAgreement,
            "Me interesa el libro.",
        );
    }

    #[test]
    fn corrects_faltan_el_dinero() {
        assert_suggestion_result(
            "Nos faltan el dinero.",
            SpanishGustarAgreement,
            "Nos falta el dinero.",
        );
    }

    #[test]
    fn corrects_molestan_el_ruido() {
        assert_suggestion_result(
            "Te molestan el ruido.",
            SpanishGustarAgreement,
            "Te molesta el ruido.",
        );
    }

    #[test]
    fn corrects_gustan_la_casa() {
        assert_suggestion_result(
            "Me gustan la casa.",
            SpanishGustarAgreement,
            "Me gusta la casa.",
        );
    }

    #[test]
    fn no_lint_for_gustan_las_manzanas() {
        assert_lint_count("Me gustan las manzanas.", SpanishGustarAgreement, 0);
    }

    #[test]
    fn no_lint_for_gusta_la_casa() {
        assert_lint_count("Me gusta la casa.", SpanishGustarAgreement, 0);
    }

    #[test]
    fn no_lint_for_encantan_los_libros() {
        assert_lint_count("Le encantan los libros.", SpanishGustarAgreement, 0);
    }

    #[test]
    fn no_lint_for_duelen_las_piernas() {
        assert_lint_count("Nos duelen las piernas.", SpanishGustarAgreement, 0);
    }

    #[test]
    fn no_lint_for_gusta_infinitive() {
        assert_lint_count("Me gusta comer.", SpanishGustarAgreement, 0);
    }

    #[test]
    fn no_lint_for_gusta_clause() {
        assert_lint_count("Me gusta que vengas.", SpanishGustarAgreement, 0);
    }

    #[test]
    fn no_lint_without_pronoun() {
        assert_lint_count("Gusta las manzanas.", SpanishGustarAgreement, 0);
    }

    #[test]
    fn no_lint_for_other_verb() {
        assert_lint_count("Me habla las personas.", SpanishGustarAgreement, 0);
    }
}
