use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::{
    change_verb_number, is_adverb, is_determiner, is_noun, noun_agreement, verb_agreement, word_in,
    word_is,
};
use crate::{CharStringExt, Document, GrammaticalNumber, Person, Token, TokenStringExt};

/// Verbs whose `se` is usually reflexive/pronominal, not impersonal.
static REFLEXIVE_VERBS: &[&str] = &[
    "lava",
    "lavan",
    "lavaba",
    "lavaban",
    "cepilla",
    "cepillan",
    "peina",
    "peinan",
    "afeita",
    "afeitan",
    "viste",
    "visten",
    "pone",
    "ponen",
    "quita",
    "quitan",
    "rompe",
    "rompen",
    "rompió",
    "rompieron",
    "corta",
    "cortan",
    "cortó",
    "cortaron",
    "quema",
    "queman",
    "quemó",
    "quemaron",
    "mira",
    "miran",
    "miró",
    "miraron",
    "seca",
    "secan",
    "limpia",
    "limpian",
    "ducha",
    "duchan",
    "baña",
    "bañan",
    "sienta",
    "sientan",
    "levanta",
    "levantan",
    "acuesta",
    "acuestan",
    "duerme",
    "duermen",
    "despierta",
    "despiertan",
    "mueve",
    "mueven",
    "vuelve",
    "vuelven",
    "queda",
    "quedan",
    "acuerda",
    "acuerdan",
    "olvida",
    "olvidan",
    "arrepiente",
    "arrepienten",
    "queja",
    "quejan",
    "ríe",
    "ríen",
    "sonríe",
    "sonríen",
    "refiere",
    "refieren",
    "convierte",
    "convierten",
];

/// Body parts and clothing that commonly appear with reflexive `se`.
static BODY_OR_CLOTHING: &[&str] = &[
    "mano",
    "manos",
    "cara",
    "caras",
    "pelo",
    "pelos",
    "diente",
    "dientes",
    "pie",
    "pies",
    "brazo",
    "brazos",
    "pierna",
    "piernas",
    "ojo",
    "ojos",
    "nariz",
    "narices",
    "boca",
    "bocas",
    "oreja",
    "orejas",
    "cabeza",
    "cabezas",
    "espalda",
    "espaldas",
    "uña",
    "uñas",
    "ropa",
    "ropas",
    "zapato",
    "zapatos",
    "camisa",
    "camisas",
    "pantalón",
    "pantalones",
    "vestido",
    "vestidos",
    "abrigo",
    "abrigos",
];

fn text_is(token: &Token, source: &[char], words: &[&str]) -> bool {
    token
        .get_ch(source)
        .to_lower()
        .as_ref()
        .eq_any_ignore_ascii_case_str(words)
}

fn has_human_subject_before(words: &[&Token], se_index: usize, source: &[char]) -> bool {
    for word in words.iter().take(se_index).skip(se_index.saturating_sub(2)) {
        if word_in(
            word,
            source,
            &[
                "yo", "tú", "él", "ella", "usted", "nosotros", "nosotras", "vosotros", "vosotras",
                "ellos", "ellas", "ustedes",
            ],
        ) {
            return true;
        }
        if is_noun(word) {
            return true;
        }
    }
    false
}

/// Checks agreement in impersonal/passive `se` constructions.
pub struct SpanishImpersonalSeAgreement;

impl Linter for SpanishImpersonalSeAgreement {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();

            for (index, word) in words.iter().enumerate() {
                if !word_is(word, source, "se") {
                    continue;
                }
                if has_human_subject_before(&words, index, source) {
                    continue;
                }

                let Some(verb) = words.get(index + 1) else {
                    continue;
                };
                let Some((person, verb_number)) = verb_agreement(verb) else {
                    continue;
                };
                if person != Person::Third {
                    continue;
                }
                if text_is(verb, source, REFLEXIVE_VERBS) {
                    continue;
                }

                let mut noun_index = index + 2;
                let mut determiner_seen = false;
                if let Some(candidate) = words.get(noun_index)
                    && is_determiner(candidate, source)
                {
                    determiner_seen = true;
                    noun_index += 1;
                } else if words.get(noun_index).is_some_and(|word| is_adverb(word)) {
                    continue;
                }

                let Some(noun) = words.get(noun_index) else {
                    continue;
                };
                if !is_noun(noun) {
                    continue;
                }
                if determiner_seen && text_is(noun, source, BODY_OR_CLOTHING) {
                    continue;
                }

                let Some((_gender, noun_number)) = noun_agreement(noun) else {
                    continue;
                };
                if noun_number == verb_number {
                    continue;
                }

                let replacement = change_verb_number(
                    verb.get_ch(source),
                    noun_number == GrammaticalNumber::Plural,
                );
                let noun_text: String = noun.get_ch(source).iter().collect();

                lints.push(Lint {
                    span: verb.span,
                    lint_kind: LintKind::Agreement,
                    suggestions: replacement
                        .map(|replacement| {
                            vec![Suggestion::replace_with_match_case(
                                replacement,
                                verb.get_ch(source),
                            )]
                        })
                        .unwrap_or_default(),
                    message: format!(
                        "En la pasiva refleja, el verbo debe concordar con «{noun_text}»."
                    ),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Concuerda el verbo con el sustantivo en construcciones de pasiva refleja con `se`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishImpersonalSeAgreement;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_se_vende_casas() {
        assert_suggestion_result(
            "Se vende casas.",
            SpanishImpersonalSeAgreement,
            "Se venden casas.",
        );
    }

    #[test]
    fn corrects_se_venden_casa() {
        assert_suggestion_result(
            "Se venden casa.",
            SpanishImpersonalSeAgreement,
            "Se vende casa.",
        );
    }

    #[test]
    fn corrects_se_necesita_ayudantes() {
        assert_suggestion_result(
            "Se necesita ayudantes.",
            SpanishImpersonalSeAgreement,
            "Se necesitan ayudantes.",
        );
    }

    #[test]
    fn corrects_se_alquila_habitaciones() {
        assert_suggestion_result(
            "Se alquila habitaciones.",
            SpanishImpersonalSeAgreement,
            "Se alquilan habitaciones.",
        );
    }

    #[test]
    fn corrects_se_prohibe_drogas() {
        assert_suggestion_result(
            "Se prohíbe drogas.",
            SpanishImpersonalSeAgreement,
            "Se prohíben drogas.",
        );
    }

    #[test]
    fn corrects_se_vende_los_libros() {
        assert_suggestion_result(
            "Se vende los libros.",
            SpanishImpersonalSeAgreement,
            "Se venden los libros.",
        );
    }

    #[test]
    fn corrects_plural_verb_with_singular_noun() {
        assert_suggestion_result(
            "Se venden libro.",
            SpanishImpersonalSeAgreement,
            "Se vende libro.",
        );
    }

    #[test]
    fn no_lint_for_plural_agreement() {
        assert_lint_count("Se venden casas.", SpanishImpersonalSeAgreement, 0);
    }

    #[test]
    fn no_lint_for_singular_agreement() {
        assert_lint_count("Se vende casa.", SpanishImpersonalSeAgreement, 0);
    }

    #[test]
    fn no_lint_for_infinitive() {
        assert_lint_count("Se prohíbe fumar.", SpanishImpersonalSeAgreement, 0);
    }

    #[test]
    fn no_lint_for_reflexive_body_part() {
        assert_lint_count("Se lava las manos.", SpanishImpersonalSeAgreement, 0);
    }

    #[test]
    fn no_lint_for_reflexive_verb() {
        assert_lint_count("Se rompió las piernas.", SpanishImpersonalSeAgreement, 0);
    }

    #[test]
    fn no_lint_for_explicit_subject() {
        assert_lint_count("Juan se lava las manos.", SpanishImpersonalSeAgreement, 0);
    }

    #[test]
    fn no_lint_for_pronoun_object() {
        assert_lint_count("Se lo dije.", SpanishImpersonalSeAgreement, 0);
    }

    #[test]
    fn no_lint_for_no_se() {
        assert_lint_count("Vende casas.", SpanishImpersonalSeAgreement, 0);
    }
}
