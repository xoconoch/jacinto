use crate::{CharString, CharStringExt, TokenStringExt};

use super::{Lint, LintKind, Linter, Suggestion};

/// Make sure you properly capitalize `WordPress.com`.
#[derive(Default)]
pub struct WordPressDotcom;

impl Linter for WordPressDotcom {
    fn lint(&mut self, document: &crate::Document) -> Vec<Lint> {
        let correct: CharString = "WordPress.com".chars().collect();
        let correct_lower = correct.to_lower();
        let mut lints = Vec::new();

        for hostname in document.iter_hostnames() {
            let text = document.get_span_content(&hostname.span);

            if correct.as_slice() != text && text.to_lower() == correct_lower {
                lints.push(Lint {
                    span: hostname.span,
                    lint_kind: LintKind::Style,
                    suggestions: vec![Suggestion::ReplaceWith(correct.to_vec())],
                    message: "El proveedor de alojamiento WordPress se escribe `WordPress.com`."
                        .to_owned(),
                    priority: 31,
                });
            }
        }

        lints
    }

    fn description(&self) -> &str {
        "Garantiza el uso correcto de mayúsculas en WordPress.com. Esta regla verifica que se use la forma oficial `WordPress.com` al referirse al proveedor de alojamiento."
    }
}

#[cfg(test)]
mod tests {
    use crate::linting::tests::assert_suggestion_result;

    use super::WordPressDotcom;

    #[test]
    fn simple() {
        assert_suggestion_result("wordpress.com", WordPressDotcom, "WordPress.com");
    }

    #[test]
    fn sentence() {
        assert_suggestion_result(
            "wordpress.com is a great hosting provider",
            WordPressDotcom,
            "WordPress.com is a great hosting provider",
        );
    }
}
