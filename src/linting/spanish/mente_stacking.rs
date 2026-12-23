use super::super::{Lint, LintKind, Linter};
use crate::{CharStringExt, Document, Token, TokenStringExt};

fn is_mente_adverb(token: &Token, source: &[char]) -> bool {
    let lower = token.get_ch(source).to_lower();
    let text: String = lower.iter().collect();
    text.ends_with("mente") && text.chars().count() > 6
}

/// Flags two or more `-mente` adverbs close together.
pub struct SpanishMenteStacking;

impl Linter for SpanishMenteStacking {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();
            for index in 0..words.len() {
                if !is_mente_adverb(words[index], source) {
                    continue;
                }
                if words[index + 1..(index + 5).min(words.len())]
                    .iter()
                    .any(|word| is_mente_adverb(word, source))
                {
                    lints.push(Lint {
                        span: words[index].span,
                        lint_kind: LintKind::Style,
                        suggestions: Vec::new(),
                        message: "Evita acumular varios adverbios en `-mente` en la misma frase."
                            .to_owned(),
                        ..Default::default()
                    });
                    break;
                }
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Señala la acumulación de adverbios en `-mente`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishMenteStacking;
    use crate::linting::tests::assert_lint_count;

    #[test]
    fn flags_two_mente_adverbs() {
        assert_lint_count("Habló lenta y claramente.", SpanishMenteStacking, 0);
        assert_lint_count("Habló lentamente y claramente.", SpanishMenteStacking, 1);
    }

    #[test]
    fn no_lint_for_one_mente_adverb() {
        assert_lint_count("Habló claramente.", SpanishMenteStacking, 0);
    }
}
