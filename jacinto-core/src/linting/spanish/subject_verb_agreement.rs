use super::super::{Lint, LintKind, Linter};
use crate::{CharStringExt, Document, GrammaticalNumber, Person, Token, TokenStringExt};

fn expected_agreement(subject: &str) -> Option<(Person, GrammaticalNumber)> {
    match subject {
        "yo" => Some((Person::First, GrammaticalNumber::Singular)),
        "tú" => Some((Person::Second, GrammaticalNumber::Singular)),
        "él" | "ella" | "usted" => Some((Person::Third, GrammaticalNumber::Singular)),
        "nosotros" | "nosotras" => Some((Person::First, GrammaticalNumber::Plural)),
        "vosotros" | "vosotras" => Some((Person::Second, GrammaticalNumber::Plural)),
        "ellos" | "ellas" | "ustedes" => Some((Person::Third, GrammaticalNumber::Plural)),
        _ => None,
    }
}

/// Flags explicit subject pronouns that disagree with the following verb.
pub struct SpanishSubjectVerbAgreement;

impl Linter for SpanishSubjectVerbAgreement {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<Token> = sentence.iter_words().cloned().collect();

            for pair in words.windows(2) {
                let subject = pair[0].get_ch(source);
                let Some((expected_person, expected_number)) =
                    expected_agreement(&subject.to_string().to_lowercase())
                else {
                    continue;
                };

                let verb = &pair[1];
                let Some(verb_meta) = verb.kind.as_word() else {
                    continue;
                };
                let Some(verb_meta) = verb_meta.as_ref() else {
                    continue;
                };
                if verb_meta.noun.is_some() {
                    continue;
                }
                let Some(spanish) = verb_meta.verb.and_then(|verb| verb.spanish) else {
                    continue;
                };
                let (Some(person), Some(number)) = (spanish.person, spanish.number) else {
                    continue;
                };

                if person == expected_person && number == expected_number {
                    continue;
                }

                lints.push(Lint {
                    span: verb.span,
                    lint_kind: LintKind::Agreement,
                    suggestions: Vec::new(),
                    message: format!(
                        "El verbo no concuerda con el sujeto «{}».",
                        subject.iter().collect::<String>()
                    ),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Comprueba la concordancia entre pronombres sujeto y verbos."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishSubjectVerbAgreement;
    use crate::linting::tests::assert_lint_count;

    #[test]
    fn no_lint_for_yo_hablo() {
        assert_lint_count("Yo hablo.", SpanishSubjectVerbAgreement, 0);
    }

    #[test]
    fn lints_yo_hablas() {
        assert_lint_count("Yo hablas.", SpanishSubjectVerbAgreement, 1);
    }

    #[test]
    fn lints_yo_hablan() {
        assert_lint_count("Yo hablan.", SpanishSubjectVerbAgreement, 1);
    }

    #[test]
    fn no_lint_for_tu_hablas() {
        assert_lint_count("Tú hablas.", SpanishSubjectVerbAgreement, 0);
    }

    #[test]
    fn lints_tu_hablo() {
        assert_lint_count("Tú hablo.", SpanishSubjectVerbAgreement, 1);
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
    fn lints_ella_hablas() {
        assert_lint_count("Ella hablas.", SpanishSubjectVerbAgreement, 1);
    }

    #[test]
    fn no_lint_for_nosotros_hablamos() {
        assert_lint_count("Nosotros hablamos.", SpanishSubjectVerbAgreement, 0);
    }

    #[test]
    fn lints_nosotros_hablo() {
        assert_lint_count("Nosotros hablo.", SpanishSubjectVerbAgreement, 1);
    }

    #[test]
    fn no_lint_for_vosotros_hablais() {
        assert_lint_count("Vosotros habláis.", SpanishSubjectVerbAgreement, 0);
    }

    #[test]
    fn lints_vosotros_hablo() {
        assert_lint_count("Vosotros hablo.", SpanishSubjectVerbAgreement, 1);
    }

    #[test]
    fn no_lint_for_ellos_hablan() {
        assert_lint_count("Ellos hablan.", SpanishSubjectVerbAgreement, 0);
    }

    #[test]
    fn lints_ellos_hablo() {
        assert_lint_count("Ellos hablo.", SpanishSubjectVerbAgreement, 1);
    }

    #[test]
    fn lints_ustedes_hablo() {
        assert_lint_count("Ustedes hablo.", SpanishSubjectVerbAgreement, 1);
    }

    #[test]
    fn no_lint_for_ustedes_hablan() {
        assert_lint_count("Ustedes hablan.", SpanishSubjectVerbAgreement, 0);
    }

    #[test]
    fn no_lint_without_explicit_subject() {
        assert_lint_count("Hablo.", SpanishSubjectVerbAgreement, 0);
    }
}
