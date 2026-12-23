use super::{Lint, LintKind, Linter};
use crate::TokenStringExt;
use crate::{Document, Span};

/// Default word count above which [`LongSentences`] warns.
pub const DEFAULT_MAX_SENTENCE_WORDS: usize = 60;

/// Detect and warn that the sentence is too long.
#[derive(Debug, Clone, Copy)]
pub struct LongSentences {
    max_words: usize,
}

impl LongSentences {
    /// Create a linter that warns on sentences longer than `max_words`.
    pub fn new(max_words: usize) -> Self {
        Self {
            max_words: max_words.max(1),
        }
    }
}

impl Default for LongSentences {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_SENTENCE_WORDS)
    }
}

impl Linter for LongSentences {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut output = Vec::new();

        for sentence in document.iter_sentences() {
            let word_count = sentence.iter_words().count();

            if word_count > self.max_words {
                output.push(Lint {
                    span: Span::new(
                        sentence.first_word().unwrap().span.start,
                        sentence.last().unwrap().span.end,
                    ),
                    lint_kind: LintKind::Readability,
                    message: format!("Esta oración tiene {word_count} palabras."),
                    ..Default::default()
                })
            }
        }

        output
    }

    fn description(&self) -> &'static str {
        "Busca oraciones demasiado largas, que pueden dificultar la lectura."
    }
}

#[cfg(test)]
mod tests {
    use super::LongSentences;
    use crate::linting::tests::assert_lint_count;

    fn sentence_with_words(count: usize) -> String {
        vec!["palabra"; count].join(" ")
    }

    #[test]
    fn default_allows_sixty_words() {
        assert_lint_count(&sentence_with_words(60), LongSentences::default(), 0);
    }

    #[test]
    fn default_flags_sixty_one_words() {
        assert_lint_count(&sentence_with_words(61), LongSentences::default(), 1);
    }

    #[test]
    fn custom_threshold_allows_its_limit() {
        assert_lint_count(&sentence_with_words(10), LongSentences::new(10), 0);
    }

    #[test]
    fn custom_threshold_flags_over_its_limit() {
        assert_lint_count(&sentence_with_words(11), LongSentences::new(10), 1);
    }

    #[test]
    fn zero_threshold_is_treated_as_one() {
        assert_lint_count(&sentence_with_words(1), LongSentences::new(0), 0);
        assert_lint_count(&sentence_with_words(2), LongSentences::new(0), 1);
    }
}
