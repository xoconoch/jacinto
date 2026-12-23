use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::{infer_gender_number, is_noun, metadata};
use crate::{CharStringExt, Document, Gender, GrammaticalNumber, Token, TokenStringExt};

fn next_noun<'a>(words: &'a [&Token], index: usize) -> Option<&'a Token> {
    let next = words.get(index + 1)?;
    is_noun(next).then_some(next)
}

fn noun_number(noun: &Token, source: &[char]) -> Option<GrammaticalNumber> {
    let meta = metadata(noun)?;
    if let Some(number) = meta.grammatical_number {
        return Some(number);
    }
    infer_gender_number(noun.get_ch(source))
        .map(|(_, number)| number)
        .or_else(|| {
            Some(if noun.get_ch(source).to_lower().last() == Some(&'s') {
                GrammaticalNumber::Plural
            } else {
                GrammaticalNumber::Singular
            })
        })
}

fn noun_gender(noun: &Token, source: &[char]) -> Option<Gender> {
    metadata(noun)?
        .gender
        .or_else(|| infer_gender_number(noun.get_ch(source)).map(|(gender, _)| gender))
}

fn find_replacement(
    word: &Token,
    words: &[&Token],
    index: usize,
    source: &[char],
) -> Option<&'static str> {
    let text = word.get_ch(source).to_lower();
    let noun = next_noun(words, index)?;
    let number = noun_number(noun, source)?;
    let gender = noun_gender(noun, source);

    if text.as_ref().eq_str("ciento") {
        return Some("cien");
    }
    if text.as_ref().eq_str("cualquiera") && number == GrammaticalNumber::Singular {
        return Some("cualquier");
    }
    if text.as_ref().eq_str("grande") && number == GrammaticalNumber::Singular {
        return Some("gran");
    }
    if text.as_ref().eq_str("veintiuno") {
        return match gender {
            Some(Gender::Masculine) => Some("veintiún"),
            Some(Gender::Feminine) => Some("veintiuna"),
            None => None,
        };
    }
    if text.as_ref().eq_str("veintiuna") && gender == Some(Gender::Masculine) {
        return Some("veintiún");
    }
    if number != GrammaticalNumber::Singular {
        return None;
    }
    let word: String = text.iter().collect();
    match (word.as_str(), gender) {
        ("primero", Some(Gender::Masculine)) => Some("primer"),
        ("primero", Some(Gender::Feminine)) => Some("primera"),
        ("tercero", Some(Gender::Masculine)) => Some("tercer"),
        ("tercero", Some(Gender::Feminine)) => Some("tercera"),
        ("postrero", Some(Gender::Masculine)) => Some("postrer"),
        ("postrero", Some(Gender::Feminine)) => Some("postrera"),
        ("alguno", Some(Gender::Masculine)) => Some("algún"),
        ("alguno", Some(Gender::Feminine)) => Some("alguna"),
        ("ninguno", Some(Gender::Masculine)) => Some("ningún"),
        ("ninguno", Some(Gender::Feminine)) => Some("ninguna"),
        ("uno", Some(Gender::Masculine)) => Some("un"),
        ("uno", Some(Gender::Feminine)) => Some("una"),
        ("bueno", Some(Gender::Masculine)) => Some("buen"),
        ("bueno", Some(Gender::Feminine)) => Some("buena"),
        ("malo", Some(Gender::Masculine)) => Some("mal"),
        ("malo", Some(Gender::Feminine)) => Some("mala"),
        _ => None,
    }
}

/// Applies Spanish apocope before masculine singular nouns and related forms.
pub struct SpanishApocope;

impl Linter for SpanishApocope {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();

            for (index, word) in words.iter().enumerate() {
                let text = word.get_ch(source);
                let lower = text.to_lower();

                if lower.as_ref().eq_str("ciento")
                    && words.get(index + 1).is_some_and(|next| {
                        next.get_ch(source)
                            .to_lower()
                            .as_ref()
                            .eq_any_ignore_ascii_case_str(&[
                                "mil", "millón", "millones", "millon", "millones",
                            ])
                    })
                {
                    lints.push(Lint {
                        span: word.span,
                        lint_kind: LintKind::Agreement,
                        suggestions: vec![Suggestion::replace_with_match_case(
                            "cien".chars().collect(),
                            text,
                        )],
                        message: "Ante `mil` o `millón`, `ciento` se apocopa en `cien`.".to_owned(),
                        ..Default::default()
                    });
                    continue;
                }

                let Some(replacement) = find_replacement(word, &words, index, source) else {
                    continue;
                };

                lints.push(Lint {
                    span: word.span,
                    lint_kind: LintKind::Agreement,
                    suggestions: vec![Suggestion::replace_with_match_case(
                        replacement.chars().collect(),
                        text,
                    )],
                    message: "La forma apocopada es obligatoria antes del sustantivo.".to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Aplica la apócope: `cualquier`, `gran`, `veintiún`, `cien`, `primer`, `algún`, `ningún`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishApocope;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_cualquiera_persona() {
        assert_suggestion_result(
            "Cualquiera persona puede hacerlo.",
            SpanishApocope,
            "Cualquier persona puede hacerlo.",
        );
    }

    #[test]
    fn corrects_grande_hombre() {
        assert_suggestion_result("Grande hombre.", SpanishApocope, "Gran hombre.");
    }

    #[test]
    fn corrects_veintiuno_libros() {
        assert_suggestion_result("Veintiuno libros.", SpanishApocope, "Veintiún libros.");
    }

    #[test]
    fn corrects_veintiuno_casas() {
        assert_suggestion_result("Veintiuno casas.", SpanishApocope, "Veintiuna casas.");
    }

    #[test]
    fn corrects_veintiuna_libros() {
        assert_suggestion_result("Veintiuna libros.", SpanishApocope, "Veintiún libros.");
    }

    #[test]
    fn corrects_ciento_libros() {
        assert_suggestion_result("Ciento libros.", SpanishApocope, "Cien libros.");
    }

    #[test]
    fn corrects_ciento_mil() {
        assert_suggestion_result("Ciento mil.", SpanishApocope, "Cien mil.");
    }

    #[test]
    fn corrects_primero_dia() {
        assert_suggestion_result("Primero día.", SpanishApocope, "Primer día.");
    }

    #[test]
    fn corrects_tercero_ano() {
        assert_suggestion_result("Tercero año.", SpanishApocope, "Tercer año.");
    }

    #[test]
    fn corrects_alguno_problema() {
        assert_suggestion_result("Alguno problema.", SpanishApocope, "Algún problema.");
    }

    #[test]
    fn corrects_ninguno_problema() {
        assert_suggestion_result("Ninguno problema.", SpanishApocope, "Ningún problema.");
    }

    #[test]
    fn corrects_uno_libro() {
        assert_suggestion_result("Uno libro.", SpanishApocope, "Un libro.");
    }

    #[test]
    fn corrects_bueno_hombre() {
        assert_suggestion_result("Bueno hombre.", SpanishApocope, "Buen hombre.");
    }

    #[test]
    fn corrects_malo_dia() {
        assert_suggestion_result("Malo día.", SpanishApocope, "Mal día.");
    }

    #[test]
    fn corrects_feminine_uno() {
        assert_suggestion_result("Uno casa.", SpanishApocope, "Una casa.");
    }

    #[test]
    fn corrects_feminine_alguno() {
        assert_suggestion_result("Alguno casa.", SpanishApocope, "Alguna casa.");
    }

    #[test]
    fn corrects_feminine_ninguno() {
        assert_suggestion_result("Ninguno casa.", SpanishApocope, "Ninguna casa.");
    }

    #[test]
    fn corrects_feminine_primero() {
        assert_suggestion_result("Primero casa.", SpanishApocope, "Primera casa.");
    }

    #[test]
    fn corrects_feminine_bueno() {
        assert_suggestion_result("Bueno casa.", SpanishApocope, "Buena casa.");
    }

    #[test]
    fn corrects_feminine_malo() {
        assert_suggestion_result("Malo casa.", SpanishApocope, "Mala casa.");
    }

    #[test]
    fn corrects_feminine_tercero() {
        assert_suggestion_result("Tercero casa.", SpanishApocope, "Tercera casa.");
    }

    #[test]
    fn no_lint_for_correct_apocope() {
        for text in [
            "Cualquier persona puede hacerlo.",
            "Gran hombre.",
            "Veintiún libros.",
            "Veintiuna casas.",
            "Cien libros.",
            "Primer día.",
            "Algún problema.",
            "Ningún problema.",
            "Un libro.",
        ] {
            assert_lint_count(text, SpanishApocope, 0);
        }
    }

    #[test]
    fn no_lint_for_predicative_grande() {
        assert_lint_count("El hombre es grande.", SpanishApocope, 0);
    }

    #[test]
    fn no_lint_for_cualquiera_pronoun() {
        assert_lint_count("Cualquiera de ellos puede.", SpanishApocope, 0);
    }

    #[test]
    fn no_lint_for_ciento_veinte() {
        assert_lint_count("Ciento veinte personas.", SpanishApocope, 0);
    }

    #[test]
    fn no_lint_for_primero_de_mayo() {
        assert_lint_count("El primero de mayo.", SpanishApocope, 0);
    }
}
