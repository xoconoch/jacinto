use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{CharStringExt, Document, TokenStringExt};

/// Fixed multiword expressions that are commonly fused or split incorrectly.
static COMPOUNDS: &[(&str, &str)] = &[
    ("através", "a través"),
    ("aveces", "a veces"),
    ("denuevo", "de nuevo"),
    ("osea", "o sea"),
    ("asique", "así que"),
    ("porlo", "por lo"),
    ("porel", "por el"),
    ("porla", "por la"),
    ("porlos", "por los"),
    ("porlas", "por las"),
];

/// Flags fused fixed expressions: `através` → `a través`, `osea` → `o sea`.
pub struct SpanishCompoundWords;

impl Linter for SpanishCompoundWords {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for word in document.iter_words() {
            let text = word.get_ch(source);
            let Some((_, replacement)) = COMPOUNDS.iter().find(|(wrong, _)| text.eq_str(wrong))
            else {
                continue;
            };
            lints.push(Lint {
                span: word.span,
                lint_kind: LintKind::Spelling,
                suggestions: vec![Suggestion::replace_with_match_case(
                    replacement.chars().collect(),
                    text,
                )],
                message: "Esta expresión se escribe separada.".to_owned(),
                ..Default::default()
            });
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Separa expresiones fijas mal escritas: `através` → `a través`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishCompoundWords;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_atraves() {
        assert_suggestion_result(
            "Pasó através del parque.",
            SpanishCompoundWords,
            "Pasó a través del parque.",
        );
    }

    #[test]
    fn corrects_aveces() {
        assert_suggestion_result("Aveces llueve.", SpanishCompoundWords, "A veces llueve.");
    }

    #[test]
    fn corrects_osea() {
        assert_suggestion_result("Osea, no vino.", SpanishCompoundWords, "O sea, no vino.");
    }

    #[test]
    fn corrects_asique() {
        assert_suggestion_result("Asique no vino.", SpanishCompoundWords, "Así que no vino.");
    }

    #[test]
    fn no_lint_for_separated_expression() {
        assert_lint_count("Pasó a través del parque.", SpanishCompoundWords, 0);
    }

    #[test]
    fn no_lint_for_correct_ous() {
        assert_lint_count("O sea, no vino.", SpanishCompoundWords, 0);
    }
}
