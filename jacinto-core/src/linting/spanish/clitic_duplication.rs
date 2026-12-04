use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::{word_in, word_is};
use crate::{CharStringExt, Document, Token, TokenStringExt};

static AFFECTION_VERBS: &[&str] = &[
    "gusta",
    "gustan",
    "gustaba",
    "gustaban",
    "gustó",
    "gustaron",
    "encanta",
    "encantan",
    "encantaba",
    "encantaban",
    "encantó",
    "encantaron",
    "duele",
    "duelen",
    "dolía",
    "dolían",
    "dolió",
    "dolieron",
    "interesa",
    "interesan",
    "interesaba",
    "interesaban",
    "importa",
    "importan",
    "importaba",
    "importaban",
    "falta",
    "faltan",
    "faltaba",
    "faltaban",
    "sobra",
    "sobran",
    "parece",
    "parecen",
    "parecía",
    "parecían",
    "molesta",
    "molestan",
    "preocupa",
    "preocupan",
    "apetece",
    "apetecen",
    "cuesta",
    "cuestan",
];

static SKIPPED_WORDS: &[&str] = &[
    "no", "nunca", "jamás", "tampoco", "ya", "siempre", "también", "aún", "todavía",
];

fn clitic_for(pronoun: &str) -> Option<&'static str> {
    match pronoun {
        "mí" => Some("me"),
        "ti" => Some("te"),
        "él" | "ella" | "usted" => Some("le"),
        "nosotros" | "nosotras" => Some("nos"),
        "vosotros" | "vosotras" => Some("os"),
        "ellos" | "ellas" | "ustedes" => Some("les"),
        _ => None,
    }
}

/// Adds the duplicated indirect object pronoun in affection constructions:
/// `A mí gusta` → `A mí me gusta`.
pub struct SpanishCliticDuplication;

impl Linter for SpanishCliticDuplication {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();

            for (index, word) in words.iter().enumerate() {
                if !word_is(word, source, "a") {
                    continue;
                }
                let Some(pronoun) = words.get(index + 1) else {
                    continue;
                };
                let pronoun_text = pronoun.get_ch(source).to_lower();
                let Some(clitic) = clitic_for(pronoun_text.as_ref().to_string().as_str()) else {
                    continue;
                };

                let mut cursor = index + 2;
                while cursor < words.len() && word_in(words[cursor], source, SKIPPED_WORDS) {
                    cursor += 1;
                }
                let Some(verb) = words.get(cursor) else {
                    continue;
                };
                if !word_in(verb, source, AFFECTION_VERBS) {
                    continue;
                }

                // A pronoun already present means the duplication is correct.
                let has_clitic = words[index + 2..cursor]
                    .iter()
                    .any(|word| word_in(word, source, &["me", "te", "le", "nos", "os", "les"]));
                if has_clitic {
                    continue;
                }

                let insertion_after = if cursor > index + 2 {
                    words[cursor - 1]
                } else {
                    pronoun
                };
                let mut insertion = vec![' '];
                insertion.extend(clitic.chars());

                lints.push(Lint {
                    span: insertion_after.span,
                    lint_kind: LintKind::Grammar,
                    suggestions: vec![Suggestion::InsertAfter(insertion)],
                    message: "El pronombre de objeto indirecto debe duplicarse: `a mí me gusta`."
                        .to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Añade el pronombre duplicado en construcciones de afección: `A mí gusta` → `A mí me gusta`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishCliticDuplication;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_a_mi_gusta() {
        assert_suggestion_result(
            "A mí gusta el café.",
            SpanishCliticDuplication,
            "A mí me gusta el café.",
        );
    }

    #[test]
    fn corrects_a_ti_encantan() {
        assert_suggestion_result(
            "A ti encantan los libros.",
            SpanishCliticDuplication,
            "A ti te encantan los libros.",
        );
    }

    #[test]
    fn corrects_a_el_duele() {
        assert_suggestion_result(
            "A él duele la cabeza.",
            SpanishCliticDuplication,
            "A él le duele la cabeza.",
        );
    }

    #[test]
    fn corrects_a_nosotros_parece() {
        assert_suggestion_result(
            "A nosotros parece bien.",
            SpanishCliticDuplication,
            "A nosotros nos parece bien.",
        );
    }

    #[test]
    fn corrects_a_ellos_faltan() {
        assert_suggestion_result(
            "A ellos faltan recursos.",
            SpanishCliticDuplication,
            "A ellos les faltan recursos.",
        );
    }

    #[test]
    fn corrects_with_negation() {
        assert_suggestion_result(
            "A mí no gusta.",
            SpanishCliticDuplication,
            "A mí no me gusta.",
        );
    }

    #[test]
    fn no_lint_for_correct_duplication() {
        for text in [
            "A mí me gusta el café.",
            "A ti te encantan los libros.",
            "A él le duele la cabeza.",
            "A nosotros nos parece bien.",
            "A ellos les faltan recursos.",
        ] {
            assert_lint_count(text, SpanishCliticDuplication, 0);
        }
    }

    #[test]
    fn no_lint_for_other_verb() {
        assert_lint_count("A mí me llamó.", SpanishCliticDuplication, 0);
    }

    #[test]
    fn no_lint_without_affection_verb() {
        assert_lint_count("A mí me vieron.", SpanishCliticDuplication, 0);
    }

    #[test]
    fn no_lint_for_plain_prepositional_phrase() {
        assert_lint_count("Voy a mí casa.", SpanishCliticDuplication, 0);
    }
}
