use super::{Lint, LintKind, Linter};
use crate::document::Document;
use crate::{Punctuation, Quote, TokenKind};

#[derive(Debug, Clone, Copy, Default)]
pub struct UnclosedQuotes;

impl Linter for UnclosedQuotes {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();

        // TODO: Try zipping quote positions
        for token in document.tokens() {
            if let TokenKind::Punctuation(Punctuation::Quote(Quote { twin_loc: None })) = token.kind
            {
                lints.push(Lint {
                    span: token.span,
                    lint_kind: LintKind::Formatting,
                    suggestions: vec![],
                    message: "Esta comilla no tiene cierre.".to_owned(),
                    priority: 255,
                })
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Las comillas siempre deben cerrarse. Una comilla sin pareja es señal de descuido."
    }
}

#[cfg(test)]
mod tests {
    use super::UnclosedQuotes;
    use crate::linting::tests::{assert_lint_count, assert_no_lints};

    #[test]
    fn allows_dialogue_with_em_dash_interruption() {
        assert_no_lints(
            "\"It'll be our\"—she leaned to his ear—\"shared secret.\"",
            UnclosedQuotes,
        );
    }

    #[test]
    fn still_flags_unclosed_quotes() {
        assert_lint_count("\"It'll be our", UnclosedQuotes, 1);
    }
}
