use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::{
    Subject, change_verb_number, is_clitic, is_dative_clitic, is_haber_form, is_psych_verb,
    is_relative_pronoun, subject_after, subject_after_clitic, subject_before, verb_agreement,
    word_in, word_is,
};
use crate::syntax::{PhraseKind, SentenceSyntax};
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

/// First- and third-person singular share these endings (`yo tenía`,
/// `él tenía`), so a person mismatch there is not a reliable error.
fn is_first_third_syncretic(verb: &Token, source: &[char]) -> bool {
    let text: String = verb.get_ch(source).iter().collect();
    text.ends_with("ía")
}

fn mismatch(
    subject: &Subject,
    verb_person: Person,
    verb_number: GrammaticalNumber,
    verb: &Token,
    source: &[char],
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
        if subject.number == verb_number && is_first_third_syncretic(verb, source) {
            return None;
        }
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
            let syntax = SentenceSyntax::new(&words, source);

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

                // With a dative clitic and an affection verb, the subject is
                // normally postverbal: `me sorprenden los límites`. Prefer it
                // over a preceding noun that may belong to an adverbial, as in
                // `cada día me sorprenden los límites`.
                let psych_inversion = index > 0
                    && is_dative_clitic(words[index - 1], source)
                    && is_psych_verb(word, source);
                let subject = if psych_inversion {
                    subject_after_clitic(&words, index, source)
                        .or_else(|| subject_before(&words, index, source))
                } else {
                    subject_before(&words, index, source).or_else(|| {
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
                    })
                };
                let Some(subject) = subject else {
                    continue;
                };

                if syntax
                    .phrase_containing(subject.index)
                    .is_some_and(|phrase| phrase.kind == PhraseKind::Preposition)
                {
                    continue;
                }
                let clause = syntax.clause_containing(index);
                let relative_antecedent = subject.index < clause.start
                    && clause.start > 0
                    && word_is(words[clause.start], source, "que");
                if (subject.index < clause.start && !relative_antecedent)
                    || subject.index >= clause.end
                {
                    continue;
                }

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

                let Some(message) = mismatch(&subject, verb_person, verb_number, word, source)
                else {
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

    #[test]
    fn lints_psych_verb_with_adverbial_and_postverbal_subject() {
        assert_suggestion_result(
            "Cada día me sorprende más los límites.",
            SpanishSubjectVerbAgreement,
            "Cada día me sorprenden más los límites.",
        );
    }

    #[test]
    fn no_lint_for_psych_verb_with_adverbial_and_plural_subject() {
        assert_lint_count(
            "Cada día me sorprenden más los límites.",
            SpanishSubjectVerbAgreement,
            0,
        );
    }

    #[test]
    fn lints_psych_verb_with_preverbal_plural_subject() {
        assert_suggestion_result(
            "Los límites me sorprende.",
            SpanishSubjectVerbAgreement,
            "Los límites me sorprenden.",
        );
    }

    #[test]
    fn no_lint_for_psych_verb_with_preverbal_plural_subject() {
        assert_lint_count("Los límites me sorprenden.", SpanishSubjectVerbAgreement, 0);
    }

    #[test]
    fn no_lint_for_psych_verb_with_singular_subject() {
        assert_lint_count("Me sorprende el resultado.", SpanishSubjectVerbAgreement, 0);
    }

    #[test]
    fn no_lint_for_non_psych_verb_with_dative_clitic() {
        assert_lint_count("El niño me habla.", SpanishSubjectVerbAgreement, 0);
    }

    #[test]
    fn no_lint_for_proper_name_ending_in_s() {
        assert_lint_count(
            "Santos recibe en su casa a niños y adolescentes.",
            SpanishSubjectVerbAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_prepositional_time_phrase() {
        assert_lint_count(
            "En solo dos semanas llegará el estreno.",
            SpanishSubjectVerbAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_clause_after_comma() {
        assert_lint_count(
            "Como no podía ser de otra manera, terminamos el trabajo.",
            SpanishSubjectVerbAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_relative_clause_with_non_linking_verb() {
        assert_lint_count(
            "Las imágenes del macrojuicio que comenzó en El Salvador contra más de 500 miembros.",
            SpanishSubjectVerbAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_de_complement_before_head_noun() {
        assert_lint_count(
            "La riqueza combinada de los multimillonarios del mundo asciende.",
            SpanishSubjectVerbAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_ni_coordination() {
        assert_lint_count(
            "Ni Tom Cruise, ni los superhéroes, ni una aventura lograron atraer al público.",
            SpanishSubjectVerbAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_psych_verb_with_infinitive_subject() {
        assert_lint_count(
            "Me interesa considerar que los caracteres sean válidos.",
            SpanishSubjectVerbAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_first_person_conditional() {
        assert_lint_count(
            "Yo esperaría hacer algo como esto.",
            SpanishSubjectVerbAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_appositive_coordination() {
        assert_lint_count(
            "La escritora y activista canadiense cree que es posible.",
            SpanishSubjectVerbAgreement,
            0,
        );
    }

    #[test]
    fn lints_plural_consideraciones_with_deberia() {
        assert_suggestion_result(
            "¿Qué consideraciones debería tener en cuenta?",
            SpanishSubjectVerbAgreement,
            "¿Qué consideraciones deberían tener en cuenta?",
        );
    }

    #[test]
    fn lints_singular_postverbal_object_with_importan() {
        assert_suggestion_result(
            "Acá importan un archivo.",
            SpanishSubjectVerbAgreement,
            "Acá importa un archivo.",
        );
    }

    #[test]
    fn no_lint_for_coordinated_nouns_with_one_possessive() {
        assert_lint_count(
            "Su vegetación y paisaje cambian.",
            SpanishSubjectVerbAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_second_noun_phrase_after_first() {
        assert_lint_count(
            "Este carnaval tus hijos llevarán los trajes.",
            SpanishSubjectVerbAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_fronted_prepositional_phrase() {
        assert_lint_count(
            "Bajo el techo de la Catedral yacen los restos.",
            SpanishSubjectVerbAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_pronoun_after_de() {
        assert_lint_count(
            "Una de ellas es importante.",
            SpanishSubjectVerbAgreement,
            0,
        );
    }

    #[test]
    fn lints_plural_predicate_with_singular_precio() {
        assert_suggestion_result(
            "El precio serían 100 euros.",
            SpanishSubjectVerbAgreement,
            "El precio sería 100 euros.",
        );
    }

    #[test]
    fn no_lint_for_interrogative_clause_after_importar() {
        assert_lint_count(
            "No importa cuántas veces te lo diga.",
            SpanishSubjectVerbAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_possessive_adjective_after_infinitive() {
        assert_lint_count(
            "Para mí es claro que la barrera de entrada a crear tus propias herramientas es ahora prácticamente inexistente.",
            SpanishSubjectVerbAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_exact_importar_sentence() {
        assert_lint_count(
            "No importa cuántas veces te lo diga, no entiendes que la mitad están hechos al 100% con la sal.",
            SpanishSubjectVerbAgreement,
            0,
        );
    }
}
