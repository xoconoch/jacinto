use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::infer_gender_number;
use crate::{CharStringExt, Document, Gender, GrammaticalNumber, Token, TokenStringExt};

fn article_info(text: &str) -> Option<(bool, GrammaticalNumber)> {
    match text {
        "el" | "la" => Some((true, GrammaticalNumber::Singular)),
        "los" | "las" => Some((true, GrammaticalNumber::Plural)),
        "un" | "una" => Some((false, GrammaticalNumber::Singular)),
        "unos" | "unas" => Some((false, GrammaticalNumber::Plural)),
        _ => None,
    }
}

fn expected_article(definite: bool, gender: Gender, number: GrammaticalNumber) -> &'static str {
    match (definite, gender, number) {
        (true, Gender::Masculine, GrammaticalNumber::Singular) => "el",
        (true, Gender::Feminine, GrammaticalNumber::Singular) => "la",
        (true, Gender::Masculine, GrammaticalNumber::Plural) => "los",
        (true, Gender::Feminine, GrammaticalNumber::Plural) => "las",
        (false, Gender::Masculine, GrammaticalNumber::Singular) => "un",
        (false, Gender::Feminine, GrammaticalNumber::Singular) => "una",
        (false, Gender::Masculine, GrammaticalNumber::Plural) => "unos",
        (false, Gender::Feminine, GrammaticalNumber::Plural) => "unas",
    }
}

/// Applies productive gender endings when morphology has no metadata:
/// `-ción`, `-dad`, `-tad`, `-umbre`, `-ie`, `-sis`, `-itis`, `-osis`, `-triz`
/// are feminine; a curated set of Greek `-ma` nouns and `-aje` are masculine.
pub struct SpanishGenderSuffix;

impl Linter for SpanishGenderSuffix {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();

            for (index, word) in words.iter().enumerate() {
                let Some(next) = words.get(index + 1) else {
                    continue;
                };
                let article = word.get_ch(source).to_lower();
                let Some((definite, number)) = article_info(article.as_ref().to_string().as_str())
                else {
                    continue;
                };

                let Some((gender, _inferred_number)) = infer_gender_number(next.get_ch(source))
                else {
                    continue;
                };
                let expected = expected_article(definite, gender, number);
                if article.as_ref().eq_str(expected) {
                    continue;
                }

                lints.push(Lint {
                    span: word.span,
                    lint_kind: LintKind::Agreement,
                    suggestions: vec![Suggestion::replace_with_match_case(
                        expected.chars().collect(),
                        word.get_ch(source),
                    )],
                    message: "El artículo debe concordar con el género del sustantivo.".to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Deduce el género por sufijos productivos: `-ción`, `-dad`, `-tad`, `-umbre`, `-ie`, `-sis`, `-ma`, `-aje`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishGenderSuffix;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_el_crisis() {
        assert_suggestion_result(
            "El crisis es grave.",
            SpanishGenderSuffix,
            "La crisis es grave.",
        );
    }

    #[test]
    fn corrects_los_crisis() {
        assert_suggestion_result(
            "Los crisis son graves.",
            SpanishGenderSuffix,
            "Las crisis son graves.",
        );
    }

    #[test]
    fn corrects_un_crisis() {
        assert_suggestion_result("Un crisis.", SpanishGenderSuffix, "Una crisis.");
    }

    #[test]
    fn corrects_la_analisis() {
        assert_suggestion_result(
            "La análisis es buena.",
            SpanishGenderSuffix,
            "El análisis es buena.",
        );
    }

    #[test]
    fn corrects_la_enfasis() {
        assert_suggestion_result(
            "La énfasis es importante.",
            SpanishGenderSuffix,
            "El énfasis es importante.",
        );
    }

    #[test]
    fn corrects_el_hipnosis() {
        assert_suggestion_result(
            "El hipnosis funciona.",
            SpanishGenderSuffix,
            "La hipnosis funciona.",
        );
    }

    #[test]
    fn corrects_el_tuberculosis() {
        assert_suggestion_result(
            "El tuberculosis se trata.",
            SpanishGenderSuffix,
            "La tuberculosis se trata.",
        );
    }

    #[test]
    fn corrects_el_artritis() {
        assert_suggestion_result(
            "El artritis duele.",
            SpanishGenderSuffix,
            "La artritis duele.",
        );
    }

    #[test]
    fn corrects_el_actriz() {
        assert_suggestion_result("El actriz ganó.", SpanishGenderSuffix, "La actriz ganó.");
    }

    #[test]
    fn corrects_la_alumbre() {
        assert_suggestion_result("La alumbre.", SpanishGenderSuffix, "El alumbre.");
    }

    #[test]
    fn no_lint_for_known_gender() {
        assert_lint_count("La canción es bonita.", SpanishGenderSuffix, 0);
    }

    #[test]
    fn no_lint_for_correct_suffix_gender() {
        for text in [
            "La crisis es grave.",
            "Las crisis son graves.",
            "El análisis es bueno.",
            "El énfasis es importante.",
            "La hipnosis funciona.",
            "El abad.",
            "El alumbre.",
        ] {
            assert_lint_count(text, SpanishGenderSuffix, 0);
        }
    }

    #[test]
    fn no_lint_for_unknown_suffix() {
        assert_lint_count("El xyzzy.", SpanishGenderSuffix, 0);
    }
}
