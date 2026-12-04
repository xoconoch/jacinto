use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::{is_adjective, is_noun, is_preposition};
use crate::{CharStringExt, Document, Token, TokenStringExt};

fn is_nominalization(token: &Token, source: &[char]) -> bool {
    let lower = token.get_ch(source).to_lower();
    let text: String = lower.iter().collect();
    ["ción", "sión", "ión", "miento", "aje", "idad"]
        .iter()
        .any(|suffix| text.ends_with(suffix))
}

/// Flags three-noun chains where the first noun needs `de`.
pub struct SpanishLongNounChain;

impl Linter for SpanishLongNounChain {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();

            for index in 0..words.len().saturating_sub(2) {
                let first = words[index];
                let second = words[index + 1];
                let third = words[index + 2];
                if !is_nominalization(first, source)
                    || !is_noun(second)
                    || !(is_noun(third) || is_adjective(third))
                    || first.kind.is_proper_noun()
                    || second.kind.is_proper_noun()
                    || third.kind.is_proper_noun()
                {
                    continue;
                }
                if index > 0 && is_preposition(words[index - 1]) {
                    continue;
                }

                lints.push(Lint {
                    span: first.span,
                    lint_kind: LintKind::Style,
                    suggestions: vec![Suggestion::InsertAfter(vec![' ', 'd', 'e'])],
                    message: "La cadena nominal necesita una preposición: `gestión de recursos`."
                        .to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Señala cadenas de tres sustantivos sin preposición."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishLongNounChain;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_gestion_recursos_humanos() {
        assert_lint_count(
            "La gestión recursos humanos mejora.",
            SpanishLongNounChain,
            1,
        );
    }

    #[test]
    fn corrects_investigacion_mercado_global() {
        assert_suggestion_result(
            "La investigación mercado global avanza.",
            SpanishLongNounChain,
            "La investigación de mercado global avanza.",
        );
    }

    #[test]
    fn no_lint_for_preposition() {
        assert_lint_count(
            "La gestión de recursos humanos mejora.",
            SpanishLongNounChain,
            0,
        );
    }

    #[test]
    fn no_lint_for_two_nouns() {
        assert_lint_count("La gestión mejora.", SpanishLongNounChain, 0);
    }
}
