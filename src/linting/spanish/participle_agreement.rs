use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::{
    inflect_gender_number, is_adverb, is_haber_form, subject_after, subject_before, word_in,
    word_is,
};
use crate::{Document, NonFiniteVerbForm, Token, TokenStringExt};

static SER_ESTAR_FORMS: &[&str] = &[
    "es",
    "son",
    "era",
    "eran",
    "fue",
    "fueron",
    "será",
    "serán",
    "sería",
    "serían",
    "sea",
    "sean",
    "fuera",
    "fueran",
    "fuese",
    "fuesen",
    "está",
    "están",
    "estaba",
    "estaban",
    "estuvo",
    "estuvieron",
    "estará",
    "estarán",
    "estaría",
    "estarían",
    "esté",
    "estén",
    "estuviera",
    "estuvieran",
    "estuviese",
    "estuviesen",
];

fn is_participle(token: &Token) -> bool {
    let Some(meta) = token.kind.as_word().and_then(|word| word.as_ref()) else {
        return false;
    };
    let Some(spanish) = meta.verb.and_then(|verb| verb.spanish) else {
        return false;
    };
    spanish.non_finite == Some(NonFiniteVerbForm::PastParticiple)
        && meta.gender.is_some()
        && meta.grammatical_number.is_some()
}

fn auxiliary_chain(
    words: &[&Token],
    participle_index: usize,
    source: &[char],
) -> Option<(usize, bool)> {
    let mut earliest = None;
    let mut has_participle_aux = false;

    for index in (participle_index.saturating_sub(3)..participle_index).rev() {
        let word = words[index];
        if is_adverb(word) {
            continue;
        }
        if word_is(word, source, "sido") || word_is(word, source, "estado") {
            has_participle_aux = true;
            earliest = Some(index);
            continue;
        }
        if word_in(word, source, SER_ESTAR_FORMS) {
            earliest = Some(index);
            continue;
        }
        if is_haber_form(word, source) {
            earliest = Some(index);
            continue;
        }
        break;
    }

    let earliest = earliest?;
    let ser_estar = word_in(words[earliest], source, SER_ESTAR_FORMS);
    let passive_chain = ser_estar || has_participle_aux;
    Some((earliest, passive_chain))
}

/// Collective and quantity nouns whose agreement can follow the implied
/// referent rather than the noun itself: `la mitad están hechos`.
static COLLECTIVE_SUBJECTS: &[&str] = &[
    "mitad",
    "mitades",
    "mayoría",
    "mayorías",
    "minoría",
    "minorías",
    "resto",
    "restos",
    "totalidad",
    "totalidades",
    "cantidad",
    "cantidades",
    "montón",
    "montones",
    "serie",
    "series",
    "conjunto",
    "conjuntos",
    "parte",
    "partes",
];

/// Checks participle agreement in passive and resultative constructions.
///
/// Compound tenses with `haber` alone do not agree: `He escrito cartas`.
pub struct SpanishParticipleAgreement;

impl Linter for SpanishParticipleAgreement {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();

            for (index, word) in words.iter().enumerate() {
                if !is_participle(word) {
                    continue;
                }
                let Some((auxiliary, agrees)) = auxiliary_chain(&words, index, source) else {
                    continue;
                };
                if !agrees {
                    continue;
                }
                let Some(subject) = subject_before(&words, auxiliary, source)
                    .or_else(|| subject_after(&words, auxiliary, source))
                else {
                    continue;
                };
                if subject.index.abs_diff(auxiliary) > 6 {
                    continue;
                }
                if word_in(words[subject.index], source, COLLECTIVE_SUBJECTS) {
                    continue;
                }

                let participle_text = word.get_ch(source);
                let Some(replacement) =
                    inflect_gender_number(participle_text, subject.gender, subject.number)
                else {
                    continue;
                };
                lints.push(Lint {
                    span: word.span,
                    lint_kind: LintKind::Agreement,
                    suggestions: vec![Suggestion::replace_with_match_case(
                        replacement,
                        participle_text,
                    )],
                    message: "El participio debe concordar con el sujeto en pasiva o con `estar`."
                        .to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Concuerda participios en pasivas y construcciones con `estar`, sin tocar los tiempos compuestos con `haber`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishParticipleAgreement;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_passive_participle() {
        assert_suggestion_result(
            "Las cartas fueron escrito.",
            SpanishParticipleAgreement,
            "Las cartas fueron escritas.",
        );
    }

    #[test]
    fn corrects_plural_passive_participle() {
        assert_suggestion_result(
            "Los libros fueron escrito.",
            SpanishParticipleAgreement,
            "Los libros fueron escritos.",
        );
    }

    #[test]
    fn corrects_estar_participle() {
        assert_suggestion_result(
            "Las puertas están abierto.",
            SpanishParticipleAgreement,
            "Las puertas están abiertas.",
        );
    }

    #[test]
    fn corrects_compound_passive() {
        assert_suggestion_result(
            "Las cartas han sido escrito.",
            SpanishParticipleAgreement,
            "Las cartas han sido escritas.",
        );
    }

    #[test]
    fn corrects_resultative_with_adverb() {
        assert_suggestion_result(
            "Las niñas están muy cansado.",
            SpanishParticipleAgreement,
            "Las niñas están muy cansadas.",
        );
    }

    #[test]
    fn corrects_postverbal_passive_subject() {
        assert_suggestion_result(
            "Fue escrito una carta.",
            SpanishParticipleAgreement,
            "Fue escrita una carta.",
        );
    }

    #[test]
    fn no_lint_for_agreeing_passive() {
        assert_lint_count("Las cartas fueron escritas.", SpanishParticipleAgreement, 0);
    }

    #[test]
    fn no_lint_for_haber_compound() {
        assert_lint_count("He escrito cartas.", SpanishParticipleAgreement, 0);
    }

    #[test]
    fn no_lint_for_haber_plural_compound() {
        assert_lint_count("Han escrito cartas.", SpanishParticipleAgreement, 0);
    }

    #[test]
    fn no_lint_for_no_auxiliary() {
        assert_lint_count("Escribió cartas.", SpanishParticipleAgreement, 0);
    }

    #[test]
    fn no_lint_for_collective_subject() {
        assert_lint_count("La mitad están hechos.", SpanishParticipleAgreement, 0);
    }

    #[test]
    fn no_lint_for_collective_subject_with_phrase_before() {
        assert_lint_count(
            "Por lo menos la mitad están hechos.",
            SpanishParticipleAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_collective_subject_in_clause() {
        assert_lint_count(
            "No entiendes que la mitad están hechos.",
            SpanishParticipleAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_exact_collective_sentence() {
        assert_lint_count(
            "Chingada madre, por lo menos la mitad están _hechos_ al 100% con esta misma.",
            SpanishParticipleAgreement,
            0,
        );
    }
}
