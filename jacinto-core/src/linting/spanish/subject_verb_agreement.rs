use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::{
    Subject, change_verb_number, is_clitic, is_haber_form, is_relative_pronoun, subject_after,
    subject_before, verb_agreement, word_in, word_is,
};
use crate::{CharStringExt, Document, GrammaticalNumber, Person, Token, TokenStringExt};

/// Singular collective nouns that normally take a singular verb.
static INVERTED_SUBJECT_VERBS: &[&str] = &[
    "llega",
    "llegan",
    "llegó",
    "llegaron",
    "viene",
    "vienen",
    "vino",
    "vinieron",
    "sale",
    "salen",
    "salió",
    "salieron",
    "entra",
    "entran",
    "entró",
    "entraron",
    "nace",
    "nacen",
    "nació",
    "nacieron",
    "muere",
    "mueren",
    "murió",
    "murieron",
    "ocurre",
    "ocurren",
    "ocurrió",
    "ocurrieron",
    "sucede",
    "suceden",
    "sucedió",
    "sucedieron",
    "pasa",
    "pasan",
    "pasó",
    "pasaron",
    "queda",
    "quedan",
    "quedó",
    "quedaron",
    "falta",
    "faltan",
    "faltó",
    "faltaron",
    "sobra",
    "sobran",
    "sobró",
    "sobraron",
    "existe",
    "existen",
    "existió",
    "existieron",
    "aparece",
    "aparecen",
    "apareció",
    "aparecieron",
    "desaparece",
    "desaparecen",
    "desapareció",
    "desaparecieron",
    "es",
    "son",
    "era",
    "eran",
    "fue",
    "fueron",
    "está",
    "están",
    "estaba",
    "estaban",
    "parece",
    "parecen",
    "parecía",
    "parecían",
    "resulta",
    "resultan",
    "resultó",
    "resultaron",
    "gusta",
    "gustan",
    "encanta",
    "encantan",
    "duele",
    "duelen",
    "interesa",
    "interesan",
    "importa",
    "importan",
];

static COLLECTIVES: &[&str] = &[
    "equipo",
    "equipos",
    "grupo",
    "grupos",
    "familia",
    "familias",
    "gente",
    "público",
    "públicos",
    "ejército",
    "ejércitos",
    "comité",
    "comités",
    "jurado",
    "jurados",
    "clase",
    "clases",
    "banda",
    "bandas",
    "pareja",
    "parejas",
    "matrimonio",
    "matrimonios",
    "gobierno",
    "gobiernos",
    "empresa",
    "empresas",
    "organización",
    "organizaciones",
    "asociación",
    "asociaciones",
    "instituto",
    "institutos",
    "club",
    "clubes",
    "sindicato",
    "sindicatos",
    "delegación",
    "delegaciones",
    "tribu",
    "tribus",
    "manada",
    "manadas",
    "rebaño",
    "rebaños",
    "enjambre",
    "enjambres",
    "montón",
    "montones",
    "mayoría",
    "mayorías",
    "minoría",
    "minorías",
    "mitad",
    "mitades",
    "resto",
    "restos",
    "totalidad",
    "totalidades",
    "serie",
    "series",
    "conjunto",
    "conjuntos",
];

static QUANTITY_COLLECTIVES: &[&str] = &[
    "mayoría",
    "mayorías",
    "minoría",
    "minorías",
    "mitad",
    "mitades",
    "resto",
    "restos",
    "totalidad",
    "totalidades",
    "montón",
    "montones",
    "cantidad",
    "cantidades",
    "serie",
    "series",
    "conjunto",
    "conjuntos",
];

fn is_quantity_collective(token: &Token, source: &[char]) -> bool {
    token
        .get_ch(source)
        .to_lower()
        .as_ref()
        .eq_any_ignore_ascii_case_str(QUANTITY_COLLECTIVES)
}

fn is_collective(token: &Token, source: &[char]) -> bool {
    token
        .get_ch(source)
        .to_lower()
        .as_ref()
        .eq_any_ignore_ascii_case_str(COLLECTIVES)
}

fn has_de_complement(words: &[&Token], subject: &Subject, source: &[char]) -> bool {
    words
        .get(subject.index + 1)
        .is_some_and(|word| word_is(word, source, "de"))
}

fn mismatch(
    subject: &Subject,
    verb_person: Person,
    verb_number: GrammaticalNumber,
) -> Option<String> {
    if subject.number != verb_number {
        return Some(match subject.number {
            GrammaticalNumber::Singular => "El verbo debe ir en singular.".to_owned(),
            GrammaticalNumber::Plural => "El verbo debe ir en plural.".to_owned(),
        });
    }

    if let Some(person) = subject.person
        && person != verb_person
    {
        return Some("El verbo debe concordar con la persona del sujeto.".to_owned());
    }

    None
}

/// Checks number/person agreement between a verb and its subject.
///
/// Covers explicit pronouns, noun phrases, postverbal subjects, coordinated
/// subjects, object relative clauses, and long-distance prepositional
/// complements. Ambiguous collective + `de` constructions are skipped.
pub struct SpanishSubjectVerbAgreement;

impl Linter for SpanishSubjectVerbAgreement {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();

            for (index, word) in words.iter().enumerate() {
                let Some((verb_person, verb_number)) = verb_agreement(word) else {
                    continue;
                };
                if is_haber_form(word, source) {
                    continue;
                }

                // In a `que` relative clause the antecedent may be the object,
                // not the subject. Only trust third-person verbs there.
                let relative_direct = index > 0 && is_relative_pronoun(words[index - 1], source);
                if relative_direct && verb_person != Person::Third {
                    continue;
                }

                let subject = subject_before(&words, index, source).or_else(|| {
                    if verb_person != Person::Third
                        || !word_in(word, source, INVERTED_SUBJECT_VERBS)
                        || (index > 0
                            && (is_clitic(words[index - 1], source)
                                || word_is(words[index - 1], source, "se")))
                    {
                        None
                    } else {
                        subject_after(&words, index, source)
                    }
                });
                let Some(subject) = subject else {
                    continue;
                };

                // A noun subject requires a third-person verb; otherwise the
                // preceding noun is almost certainly an object in a pro-drop
                // clause.
                if subject.is_noun && verb_person != Person::Third {
                    continue;
                }

                if is_quantity_collective(words[subject.index], source) {
                    continue;
                }
                if is_collective(words[subject.index], source)
                    && has_de_complement(&words, &subject, source)
                {
                    continue;
                }

                let Some(message) = mismatch(&subject, verb_person, verb_number) else {
                    continue;
                };

                let replacement = if subject.number != verb_number {
                    change_verb_number(
                        word.get_ch(source),
                        subject.number == GrammaticalNumber::Plural,
                    )
                } else {
                    None
                };

                let subject_text: String = words[subject.index].get_ch(source).iter().collect();
                lints.push(Lint {
                    span: word.span,
                    lint_kind: LintKind::Agreement,
                    suggestions: replacement
                        .map(|replacement| {
                            vec![Suggestion::replace_with_match_case(
                                replacement,
                                word.get_ch(source),
                            )]
                        })
                        .unwrap_or_default(),
                    message: format!("{message} Sujeto: «{subject_text}»."),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Comprueba la concordancia entre el sujeto y el verbo: pronombres, sustantivos, sujetos pospuestos, coordinados y a distancia."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishSubjectVerbAgreement;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn no_lint_for_yo_hablo() {
        assert_lint_count("Yo hablo.", SpanishSubjectVerbAgreement, 0);
    }

    #[test]
    fn lints_yo_hablas() {
        assert_lint_count("Yo hablas.", SpanishSubjectVerbAgreement, 1);
    }

    #[test]
    fn no_lint_for_tu_hablas() {
        assert_lint_count("Tú hablas.", SpanishSubjectVerbAgreement, 0);
    }

    #[test]
    fn lints_el_hablo() {
        assert_lint_count("Él hablo.", SpanishSubjectVerbAgreement, 1);
    }

    #[test]
    fn no_lint_for_ella_habla() {
        assert_lint_count("Ella habla.", SpanishSubjectVerbAgreement, 0);
    }

    #[test]
    fn lints_nosotros_hablo() {
        assert_lint_count("Nosotros hablo.", SpanishSubjectVerbAgreement, 1);
    }

    #[test]
    fn lints_ellos_hablo() {
        assert_lint_count("Ellos hablo.", SpanishSubjectVerbAgreement, 1);
    }

    #[test]
    fn no_lint_for_ellos_hablan() {
        assert_lint_count("Ellos hablan.", SpanishSubjectVerbAgreement, 0);
    }

    #[test]
    fn lints_ustedes_hablo() {
        assert_lint_count("Ustedes hablo.", SpanishSubjectVerbAgreement, 1);
    }

    #[test]
    fn lints_noun_subject_singular_verb_plural() {
        assert_suggestion_result(
            "El niño juegan.",
            SpanishSubjectVerbAgreement,
            "El niño juega.",
        );
    }

    #[test]
    fn lints_noun_subject_plural_verb_singular() {
        assert_suggestion_result(
            "Los niños juega.",
            SpanishSubjectVerbAgreement,
            "Los niños juegan.",
        );
    }

    #[test]
    fn no_lint_for_plural_subject_plural_verb() {
        assert_lint_count("Los niños juegan.", SpanishSubjectVerbAgreement, 0);
    }

    #[test]
    fn lints_inverted_subject() {
        assert_suggestion_result(
            "Ayer llegó los niños.",
            SpanishSubjectVerbAgreement,
            "Ayer llegaron los niños.",
        );
    }

    #[test]
    fn no_lint_for_inverted_subject_agreement() {
        assert_lint_count("Ayer llegaron los niños.", SpanishSubjectVerbAgreement, 0);
    }

    #[test]
    fn lints_collective_subject() {
        assert_suggestion_result(
            "El equipo ganaron.",
            SpanishSubjectVerbAgreement,
            "El equipo ganó.",
        );
    }

    #[test]
    fn lints_metonymic_team_subject() {
        assert_suggestion_result(
            "El Real Madrid ganaron.",
            SpanishSubjectVerbAgreement,
            "El Real Madrid ganó.",
        );
    }

    #[test]
    fn lints_metonymic_singular_subject() {
        assert_suggestion_result(
            "España ganaron.",
            SpanishSubjectVerbAgreement,
            "España ganó.",
        );
    }

    #[test]
    fn no_lint_for_quantity_collective_plural_verb() {
        assert_lint_count("La mayoría aprobaron.", SpanishSubjectVerbAgreement, 0);
    }

    #[test]
    fn no_lint_for_collective_with_de_complement() {
        assert_lint_count(
            "La mayoría de los estudiantes aprobaron.",
            SpanishSubjectVerbAgreement,
            0,
        );
    }

    #[test]
    fn lints_coordinated_subject() {
        assert_suggestion_result(
            "Juan y María llegó.",
            SpanishSubjectVerbAgreement,
            "Juan y María llegaron.",
        );
    }

    #[test]
    fn no_lint_for_coordinated_subject_agreement() {
        assert_lint_count("Juan y María llegaron.", SpanishSubjectVerbAgreement, 0);
    }

    #[test]
    fn lints_mixed_first_person_coordination() {
        assert_lint_count("Tú y yo hablan.", SpanishSubjectVerbAgreement, 1);
    }

    #[test]
    fn no_lint_for_first_person_coordination() {
        assert_lint_count("Tú y yo hablamos.", SpanishSubjectVerbAgreement, 0);
    }

    #[test]
    fn no_lint_for_object_relative_clause() {
        assert_lint_count(
            "El libro que compré es bueno.",
            SpanishSubjectVerbAgreement,
            0,
        );
    }

    #[test]
    fn lints_subject_relative_clause() {
        assert_suggestion_result(
            "Las casas que es blanca son grandes.",
            SpanishSubjectVerbAgreement,
            "Las casas que son blanca son grandes.",
        );
    }

    #[test]
    fn no_lint_for_long_distance_subject() {
        assert_lint_count("El niño de la casa juega.", SpanishSubjectVerbAgreement, 0);
    }

    #[test]
    fn lints_long_distance_subject() {
        assert_suggestion_result(
            "Los niños de la casa juega.",
            SpanishSubjectVerbAgreement,
            "Los niños de la casa juegan.",
        );
    }

    #[test]
    fn no_lint_for_nested_prepositional_subject() {
        assert_lint_count(
            "El padre de los niños es alto.",
            SpanishSubjectVerbAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_impersonal_hay() {
        assert_lint_count("Hay muchos libros.", SpanishSubjectVerbAgreement, 0);
    }

    #[test]
    fn no_lint_for_se_passive() {
        assert_lint_count("Se vende casas.", SpanishSubjectVerbAgreement, 0);
    }

    #[test]
    fn no_lint_without_explicit_subject() {
        assert_lint_count("Hablo.", SpanishSubjectVerbAgreement, 0);
    }
}
