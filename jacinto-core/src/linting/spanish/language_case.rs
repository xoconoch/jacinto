use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{CharStringExt, Document, TokenStringExt};

static LANGUAGES: &[&str] = &[
    "español",
    "inglés",
    "francés",
    "alemán",
    "italiano",
    "portugués",
    "catalán",
    "gallego",
    "euskera",
    "chino",
    "japonés",
    "ruso",
    "árabe",
    "coreano",
    "holandés",
    "griego",
    "latín",
];

/// Lowercases language names in the middle of a sentence.
pub struct SpanishLanguageCase;

impl Linter for SpanishLanguageCase {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let mut words = sentence.iter_words();
            let _ = words.next();

            for word in words {
                let text = word.get_ch(source);

                if !LANGUAGES.iter().any(|name| text.eq_str(name)) {
                    continue;
                }

                let Some(first) = text.first() else {
                    continue;
                };

                if !first.is_uppercase() || text.iter().all(|c| c.is_uppercase()) {
                    continue;
                }

                let lowercase: Vec<char> = text.iter().flat_map(|c| c.to_lowercase()).collect();

                lints.push(Lint {
                    span: word.span,
                    lint_kind: LintKind::Capitalization,
                    suggestions: vec![Suggestion::ReplaceWith(lowercase)],
                    message: "Los nombres de idiomas se escriben con minúscula.".to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Escribe los nombres de idiomas en minúscula."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishLanguageCase;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn lowercases_ingles() {
        assert_suggestion_result(
            "Estudio Inglés todos los días.",
            SpanishLanguageCase,
            "Estudio inglés todos los días.",
        );
    }

    #[test]
    fn lowercases_espanol() {
        assert_suggestion_result(
            "Hablo Español con mis amigos.",
            SpanishLanguageCase,
            "Hablo español con mis amigos.",
        );
    }

    #[test]
    fn lowercases_frances() {
        assert_suggestion_result(
            "Aprendo Francés en la escuela.",
            SpanishLanguageCase,
            "Aprendo francés en la escuela.",
        );
    }

    #[test]
    fn lowercases_aleman() {
        assert_suggestion_result(
            "El idioma Alemán es difícil.",
            SpanishLanguageCase,
            "El idioma alemán es difícil.",
        );
    }

    #[test]
    fn lowercases_portugues() {
        assert_suggestion_result(
            "Traduje el texto al Portugués.",
            SpanishLanguageCase,
            "Traduje el texto al portugués.",
        );
    }

    #[test]
    fn lowercases_catalan() {
        assert_suggestion_result(
            "La novela está en Catalán.",
            SpanishLanguageCase,
            "La novela está en catalán.",
        );
    }

    #[test]
    fn lowercases_japones() {
        assert_suggestion_result(
            "Estudia Japonés desde niño.",
            SpanishLanguageCase,
            "Estudia japonés desde niño.",
        );
    }

    #[test]
    fn lowercases_chino() {
        assert_suggestion_result(
            "El curso de Chino es nuevo.",
            SpanishLanguageCase,
            "El curso de chino es nuevo.",
        );
    }

    #[test]
    fn no_lint_at_sentence_start() {
        assert_lint_count("Inglés es útil.", SpanishLanguageCase, 0);
    }

    #[test]
    fn no_lint_for_lowercase() {
        assert_lint_count("Estudio inglés.", SpanishLanguageCase, 0);
    }

    #[test]
    fn no_lint_for_all_caps() {
        assert_lint_count("Estudio INGLÉS.", SpanishLanguageCase, 0);
    }

    #[test]
    fn no_lint_for_other_words() {
        assert_lint_count("Estudio matemáticas.", SpanishLanguageCase, 0);
    }

    #[test]
    fn no_lint_for_language_inside_word() {
        assert_lint_count("El inglesado llegó.", SpanishLanguageCase, 0);
    }
}
