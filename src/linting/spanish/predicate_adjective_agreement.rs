use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::{
    inflect_gender_number, is_adjective, is_adverb, is_linking_verb, metadata, subject_before,
    word_in,
};
use crate::{CharStringExt, Document, GrammaticalNumber, Token, TokenStringExt};

/// Degree adverbs that can sit between a linking verb and its adjective.
static DEGREE_ADVERBS: &[&str] = &[
    "muy",
    "bastante",
    "tan",
    "tanto",
    "demasiado",
    "poco",
    "más",
    "menos",
    "realmente",
    "completamente",
    "absolutamente",
    "verdaderamente",
    "ciertamente",
    "prácticamente",
    "casi",
    "algo",
    "nada",
    "siempre",
    "nunca",
    "también",
    "tampoco",
    "aún",
    "todavía",
    "bien",
    "mal",
    "mejor",
    "peor",
];

fn is_degree_adverb(token: &Token, source: &[char]) -> bool {
    word_in(token, source, DEGREE_ADVERBS) || is_adverb(token)
}

fn is_participle(token: &Token) -> bool {
    metadata(token)
        .and_then(|meta| meta.verb)
        .and_then(|verb| verb.spanish)
        .is_some_and(|spanish| spanish.non_finite.is_some())
}

fn check_adjective(
    adjective: &Token,
    source: &[char],
    subject_gender: Option<crate::Gender>,
    subject_number: GrammaticalNumber,
) -> Option<Lint> {
    if !is_adjective(adjective) || is_participle(adjective) {
        return None;
    }

    let adjective_text = adjective.get_ch(source);
    let replacement = inflect_gender_number(adjective_text, subject_gender, subject_number)?;

    Some(Lint {
        span: adjective.span,
        lint_kind: LintKind::Agreement,
        suggestions: vec![Suggestion::replace_with_match_case(
            replacement,
            adjective_text,
        )],
        message: "El adjetivo predicativo debe concordar con el sujeto.".to_owned(),
        ..Default::default()
    })
}

/// Checks predicate adjectives after `ser`, `estar`, `parecer` and similar
/// linking verbs, including relative clauses and long-distance subjects.
pub struct SpanishPredicateAdjectiveAgreement;

impl Linter for SpanishPredicateAdjectiveAgreement {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();

            for (index, word) in words.iter().enumerate() {
                if !is_linking_verb(word, source) {
                    continue;
                }
                let Some(subject) = subject_before(&words, index, source) else {
                    continue;
                };
                if subject.index.abs_diff(index) > 6 {
                    continue;
                }

                let mut adjective_index = index + 1;
                while adjective_index < words.len()
                    && is_degree_adverb(words[adjective_index], source)
                {
                    adjective_index += 1;
                }
                let Some(adjective) = words.get(adjective_index) else {
                    continue;
                };

                if let Some(lint) =
                    check_adjective(adjective, source, subject.gender, subject.number)
                {
                    lints.push(lint);
                }

                // Coordinated predicate adjectives: "Las casas son grandes y
                // cómodas".
                let mut cursor = adjective_index + 1;
                while cursor + 1 < words.len() {
                    if !words[cursor].get_ch(source).to_lower().as_ref().eq_str("y")
                        && !words[cursor].get_ch(source).to_lower().as_ref().eq_str("o")
                    {
                        break;
                    }
                    let next = words[cursor + 1];
                    if !is_adjective(next) {
                        break;
                    }
                    if let Some(lint) =
                        check_adjective(next, source, subject.gender, subject.number)
                    {
                        lints.push(lint);
                    }
                    cursor += 2;
                }
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Concuerda adjetivos predicativos y atributos con el sujeto a través de verbos copulativos."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishPredicateAdjectiveAgreement;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_las_casas_son_grande() {
        assert_suggestion_result(
            "Las casas son grande.",
            SpanishPredicateAdjectiveAgreement,
            "Las casas son grandes.",
        );
    }

    #[test]
    fn corrects_los_libros_estan_viejo() {
        assert_suggestion_result(
            "Los libros están viejo.",
            SpanishPredicateAdjectiveAgreement,
            "Los libros están viejos.",
        );
    }

    #[test]
    fn corrects_la_casa_es_bonito() {
        assert_suggestion_result(
            "La casa es bonito.",
            SpanishPredicateAdjectiveAgreement,
            "La casa es bonita.",
        );
    }

    #[test]
    fn corrects_el_nino_es_alta() {
        assert_suggestion_result(
            "El niño es alta.",
            SpanishPredicateAdjectiveAgreement,
            "El niño es alto.",
        );
    }

    #[test]
    fn corrects_with_degree_adverb() {
        assert_suggestion_result(
            "Las niñas están muy contento.",
            SpanishPredicateAdjectiveAgreement,
            "Las niñas están muy contentas.",
        );
    }

    #[test]
    fn corrects_relative_clause_subject() {
        assert_suggestion_result(
            "Las casas que es blanca son grandes.",
            SpanishPredicateAdjectiveAgreement,
            "Las casas que es blancas son grandes.",
        );
    }

    #[test]
    fn corrects_object_relative_long_distance() {
        assert_suggestion_result(
            "Los libros que compré son bueno.",
            SpanishPredicateAdjectiveAgreement,
            "Los libros que compré son buenos.",
        );
    }

    #[test]
    fn corrects_coordinated_predicate_adjectives() {
        assert_suggestion_result(
            "Las casas son grandes y cómodo.",
            SpanishPredicateAdjectiveAgreement,
            "Las casas son grandes y cómodas.",
        );
    }

    #[test]
    fn corrects_feminine_pronoun_subject() {
        assert_suggestion_result(
            "Ella es alto.",
            SpanishPredicateAdjectiveAgreement,
            "Ella es alta.",
        );
    }

    #[test]
    fn corrects_plural_pronoun_subject() {
        assert_suggestion_result(
            "Ellos están alto.",
            SpanishPredicateAdjectiveAgreement,
            "Ellos están altos.",
        );
    }

    #[test]
    fn corrects_feminine_plural_pronoun_subject() {
        assert_suggestion_result(
            "Nosotras somos altos.",
            SpanishPredicateAdjectiveAgreement,
            "Nosotras somos altas.",
        );
    }

    #[test]
    fn no_lint_for_agreeing_predicate() {
        assert_lint_count(
            "Las casas son grandes y cómodas.",
            SpanishPredicateAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_invariable_adjective() {
        assert_lint_count("La casa es grande.", SpanishPredicateAdjectiveAgreement, 0);
    }

    #[test]
    fn no_lint_for_plural_invariable_adjective() {
        assert_lint_count(
            "Las casas son grandes.",
            SpanishPredicateAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_impersonal_ser() {
        assert_lint_count(
            "Es importante estudiar.",
            SpanishPredicateAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_noun_predicate() {
        assert_lint_count("Él es médico.", SpanishPredicateAdjectiveAgreement, 0);
    }

    #[test]
    fn no_lint_for_prepositional_complement() {
        assert_lint_count(
            "La casa es de madera.",
            SpanishPredicateAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_subject_after_infinitive_and_possessive() {
        assert_lint_count(
            "La barrera de entrada a crear tus propias herramientas es ahora prácticamente inexistente.",
            SpanishPredicateAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_subject_in_prepositional_phrase() {
        assert_lint_count(
            "El padre de los niños es alto.",
            SpanishPredicateAdjectiveAgreement,
            0,
        );
    }
}
