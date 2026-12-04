use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::{word_in, word_is};
use crate::{CharStringExt, Document, Token, TokenStringExt};

static GREETINGS: &[&str] = &[
    "hola", "adiós", "gracias", "perdón", "disculpa", "disculpe", "oye", "oiga", "mira", "escucha",
];
static TITLES: &[&str] = &[
    "señor",
    "señora",
    "señorita",
    "doctor",
    "doctora",
    "profesor",
    "profesora",
    "amigo",
    "amiga",
    "chicos",
    "chicas",
    "familia",
    "todos",
    "amigos",
    "amigas",
    "compañeros",
    "compañeras",
];
static IMPERATIVES: &[&str] = &[
    "ven", "venga", "mira", "escucha", "oye", "oiga", "espera", "dime", "dile", "haz", "pon",
    "sal", "ten", "da", "ve", "compra", "come", "bebe", "lee", "escribe", "abre", "cierra", "toma",
    "deja",
];

fn is_name_or_title(token: &Token, source: &[char]) -> bool {
    token.kind.is_proper_noun() || word_in(token, source, TITLES)
}

fn has_separator(source: &[char], left: &Token, right: &Token) -> bool {
    source[left.span.end..right.span.start]
        .iter()
        .any(|c| matches!(c, ',' | ':' | ';'))
}

/// Adds the vocative comma after greetings and before imperative clauses.
pub struct SpanishVocativeComma;

impl Linter for SpanishVocativeComma {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();

            // Hola Juan; Buenos días señor; Gracias María.
            for (index, word) in words.iter().enumerate() {
                let text = word.get_ch(source).to_lower();
                let text = text.as_ref();

                let greeting = GREETINGS.iter().any(|greeting| text.eq_str(greeting));
                let multiword = (word_is(word, source, "buenos")
                    || word_is(word, source, "buenas"))
                    && words
                        .get(index + 1)
                        .is_some_and(|next| word_in(next, source, &["días", "tardes", "noches"]));
                if !greeting && !multiword {
                    continue;
                }

                let name_index = if multiword { index + 2 } else { index + 1 };
                let Some(name) = words.get(name_index) else {
                    continue;
                };
                if !is_name_or_title(name, source)
                    || has_separator(source, words[name_index - 1], name)
                {
                    continue;
                }

                lints.push(Lint {
                    span: words[name_index - 1].span,
                    lint_kind: LintKind::Punctuation,
                    suggestions: vec![Suggestion::InsertAfter(vec![','])],
                    message: "El vocativo se separa con coma.".to_owned(),
                    ..Default::default()
                });
            }

            // Juan, ven aquí.
            if words.len() >= 2
                && is_name_or_title(words[0], source)
                && word_in(words[1], source, IMPERATIVES)
                && !has_separator(source, words[0], words[1])
            {
                lints.push(Lint {
                    span: words[0].span,
                    lint_kind: LintKind::Punctuation,
                    suggestions: vec![Suggestion::InsertAfter(vec![','])],
                    message: "El vocativo se separa con coma.".to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Añade la coma del vocativo: `Hola Juan` → `Hola, Juan`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishVocativeComma;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_hola_juan() {
        assert_suggestion_result("Hola Juan.", SpanishVocativeComma, "Hola, Juan.");
    }

    #[test]
    fn corrects_gracias_maria() {
        assert_suggestion_result("Gracias María.", SpanishVocativeComma, "Gracias, María.");
    }

    #[test]
    fn corrects_buenos_dias_senor() {
        assert_suggestion_result(
            "Buenos días señor.",
            SpanishVocativeComma,
            "Buenos días, señor.",
        );
    }

    #[test]
    fn corrects_buenas_noches_amigos() {
        assert_suggestion_result(
            "Buenas noches amigos.",
            SpanishVocativeComma,
            "Buenas noches, amigos.",
        );
    }

    #[test]
    fn corrects_name_imperative() {
        assert_suggestion_result("Juan ven aquí.", SpanishVocativeComma, "Juan, ven aquí.");
    }

    #[test]
    fn no_lint_for_existing_comma() {
        for text in ["Hola, Juan.", "Buenos días, señor.", "Juan, ven aquí."] {
            assert_lint_count(text, SpanishVocativeComma, 0);
        }
    }

    #[test]
    fn no_lint_for_statement() {
        assert_lint_count("Juan viene hoy.", SpanishVocativeComma, 0);
    }

    #[test]
    fn no_lint_for_plain_greeting() {
        assert_lint_count("Hola.", SpanishVocativeComma, 0);
    }
}
