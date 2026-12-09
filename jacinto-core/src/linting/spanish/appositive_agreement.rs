use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::{inflect_gender_number, is_adjective, is_adverb, noun_agreement, word_in};
use crate::syntax::SentenceSyntax;
use crate::{Document, Gender, GrammaticalNumber, Token, TokenStringExt};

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
    "casi",
    "algo",
    "nada",
    "siempre",
    "nunca",
    "también",
    "tampoco",
];

fn comma_between(source: &[char], left: &Token, right: &Token) -> bool {
    source[left.span.end..right.span.start].contains(&',')
}

fn check_adjective(
    adjective: &Token,
    source: &[char],
    gender: Gender,
    number: GrammaticalNumber,
) -> Option<Lint> {
    if !is_adjective(adjective) {
        return None;
    }
    let text = adjective.get_ch(source);
    if text.first().is_some_and(|first| first.is_uppercase())
        || adjective
            .kind
            .as_word()
            .and_then(|word| word.as_ref())
            .is_some_and(|meta| meta.noun.is_some())
    {
        return None;
    }
    let replacement = inflect_gender_number(text, Some(gender), number)?;
    Some(Lint {
        span: adjective.span,
        lint_kind: LintKind::Agreement,
        suggestions: vec![Suggestion::replace_with_match_case(replacement, text)],
        message: "El adjetivo en aposición debe concordar con el sustantivo.".to_owned(),
        ..Default::default()
    })
}

/// Checks gender/number agreement in adjective appositives set off by commas.
pub struct SpanishAppositiveAgreement;

impl Linter for SpanishAppositiveAgreement {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();
            let syntax = SentenceSyntax::new(&words, source);

            for (index, noun) in words.iter().enumerate() {
                let Some((gender, number)) = noun_agreement(noun) else {
                    continue;
                };
                let Some(next) = words.get(index + 1) else {
                    continue;
                };
                if !comma_between(source, noun, next) {
                    continue;
                }

                let mut cursor = index + 1;
                while cursor < words.len() && is_adverb(words[cursor]) {
                    cursor += 1;
                }
                let Some(adjective) = words.get(cursor) else {
                    continue;
                };
                if !comma_between(source, words[cursor - 1], adjective) && cursor == index + 1 {
                    // The comma must separate the noun from the adjective.
                    continue;
                }
                if word_in(adjective, source, DEGREE_ADVERBS) {
                    continue;
                }
                if syntax.appositive_head(cursor).is_none() {
                    continue;
                }

                // A true appositive is set off by commas on both sides (or
                // closes the sentence). This rejects unrelated adjectives
                // later in the same sentence.
                let mut last_adjective = cursor;
                let mut probe = cursor + 1;
                while probe + 1 < words.len()
                    && word_in(words[probe], source, &["y", "e", "o", "u", "ni"])
                    && is_adjective(words[probe + 1])
                {
                    last_adjective = probe + 1;
                    probe += 2;
                }
                if let Some(after) = words.get(last_adjective + 1)
                    && !comma_between(source, words[last_adjective], after)
                {
                    continue;
                }

                if let Some(lint) = check_adjective(adjective, source, gender, number) {
                    lints.push(lint);
                }

                // "El niño, cansado y hambriento, durmió."
                let mut after = cursor + 1;
                while after + 1 < words.len() {
                    if !word_in(words[after], source, &["y", "e", "o", "u", "ni"]) {
                        break;
                    }
                    if let Some(next_adjective) = words.get(after + 1)
                        && let Some(lint) = check_adjective(next_adjective, source, gender, number)
                    {
                        lints.push(lint);
                    }
                    after += 2;
                }
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Concuerda adjetivos en aposición: `La niña, cansada, durmió`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishAppositiveAgreement;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_feminine_appositive() {
        assert_suggestion_result(
            "La niña, cansado, durmió.",
            SpanishAppositiveAgreement,
            "La niña, cansada, durmió.",
        );
    }

    #[test]
    fn corrects_masculine_appositive() {
        assert_suggestion_result(
            "El niño, cansada, durmió.",
            SpanishAppositiveAgreement,
            "El niño, cansado, durmió.",
        );
    }

    #[test]
    fn corrects_plural_appositive() {
        assert_suggestion_result(
            "Los libros, nuevo, llegaron.",
            SpanishAppositiveAgreement,
            "Los libros, nuevos, llegaron.",
        );
    }

    #[test]
    fn corrects_feminine_plural_appositive() {
        assert_suggestion_result(
            "Las casas, nuevo, son grandes.",
            SpanishAppositiveAgreement,
            "Las casas, nuevas, son grandes.",
        );
    }

    #[test]
    fn corrects_appositive_with_adverb() {
        assert_suggestion_result(
            "La niña, muy cansado, durmió.",
            SpanishAppositiveAgreement,
            "La niña, muy cansada, durmió.",
        );
    }

    #[test]
    fn corrects_coordinated_appositive() {
        assert_suggestion_result(
            "La niña, cansado y hambriento, durmió.",
            SpanishAppositiveAgreement,
            "La niña, cansada y hambrienta, durmió.",
        );
    }

    #[test]
    fn corrects_elliptical_second_subject() {
        assert_suggestion_result(
            "El niño es alto y la niña, alto.",
            SpanishAppositiveAgreement,
            "El niño es alto y la niña, alta.",
        );
    }

    #[test]
    fn no_lint_for_agreeing_appositive() {
        assert_lint_count("La niña, cansada, durmió.", SpanishAppositiveAgreement, 0);
    }

    #[test]
    fn no_lint_for_invariable_appositive() {
        assert_lint_count("La casa, grande, es bonita.", SpanishAppositiveAgreement, 0);
    }

    #[test]
    fn no_lint_for_attributive_adjective() {
        assert_lint_count("La niña cansada durmió.", SpanishAppositiveAgreement, 0);
    }

    #[test]
    fn no_lint_for_non_appositive_comma() {
        assert_lint_count(
            "La niña, según su madre, durmió.",
            SpanishAppositiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_coordinated_language_names() {
        assert_lint_count(
            "El inglés, francés y portugués son idiomas.",
            SpanishAppositiveAgreement,
            0,
        );
    }
}
