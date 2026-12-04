use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{CharStringExt, Document, TokenStringExt};

/// Flags `se que` where the verb `sé` (I know) is required.
pub struct SpanishSeQue;

impl Linter for SpanishSeQue {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<_> = sentence.iter_words().collect();

            let candidate = if words
                .first()
                .is_some_and(|word| word.get_ch(source).eq_str("se"))
                && words
                    .get(1)
                    .is_some_and(|word| word.get_ch(source).eq_str("que"))
            {
                words.first()
            } else if words
                .first()
                .is_some_and(|word| word.get_ch(source).eq_str("no"))
                && words
                    .get(1)
                    .is_some_and(|word| word.get_ch(source).eq_str("se"))
                && words
                    .get(2)
                    .is_some_and(|word| word.get_ch(source).eq_str("que"))
            {
                words.get(1)
            } else {
                None
            };

            let Some(token) = candidate else {
                continue;
            };

            lints.push(Lint {
                span: token.span,
                lint_kind: LintKind::Punctuation,
                suggestions: vec![Suggestion::replace_with_match_case(
                    "sé".chars().collect(),
                    token.get_ch(source),
                )],
                message: "`Sé` (verbo saber) lleva tilde; `se` es el pronombre.".to_owned(),
                ..Default::default()
            });
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Escribe `sé que` con tilde cuando significa «yo sé»."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishSeQue;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_se_que_at_start() {
        assert_suggestion_result("Se que es tarde.", SpanishSeQue, "Sé que es tarde.");
    }

    #[test]
    fn corrects_se_que_vendras() {
        assert_suggestion_result("Se que vendrás.", SpanishSeQue, "Sé que vendrás.");
    }

    #[test]
    fn corrects_se_que_lo_sabes() {
        assert_suggestion_result("Se que lo sabes.", SpanishSeQue, "Sé que lo sabes.");
    }

    #[test]
    fn corrects_se_que_no_es_facil() {
        assert_suggestion_result("Se que no es fácil.", SpanishSeQue, "Sé que no es fácil.");
    }

    #[test]
    fn corrects_se_que_si() {
        assert_suggestion_result("Se que sí.", SpanishSeQue, "Sé que sí.");
    }

    #[test]
    fn corrects_no_se_que_hacer() {
        assert_suggestion_result("No se que hacer.", SpanishSeQue, "No sé que hacer.");
    }

    #[test]
    fn corrects_no_se_que_decir() {
        assert_suggestion_result("No se que decir.", SpanishSeQue, "No sé que decir.");
    }

    #[test]
    fn corrects_no_se_que_paso() {
        assert_suggestion_result("No se que pasó.", SpanishSeQue, "No sé que pasó.");
    }

    #[test]
    fn corrects_no_se_que_mas() {
        assert_suggestion_result("No se que más decir.", SpanishSeQue, "No sé que más decir.");
    }

    #[test]
    fn no_lint_when_accented() {
        assert_lint_count("Sé que es tarde.", SpanishSeQue, 0);
    }

    #[test]
    fn no_lint_for_no_se_que_accents() {
        assert_lint_count("No sé qué hacer.", SpanishSeQue, 0);
    }

    #[test]
    fn no_lint_for_se_queja() {
        assert_lint_count("Se queja mucho.", SpanishSeQue, 0);
    }

    #[test]
    fn no_lint_for_no_se_queja() {
        assert_lint_count("No se queja.", SpanishSeQue, 0);
    }

    #[test]
    fn no_lint_for_se_queda() {
        assert_lint_count("Se queda en casa.", SpanishSeQue, 0);
    }

    #[test]
    fn no_lint_for_mid_sentence() {
        assert_lint_count("Creo que se queja.", SpanishSeQue, 0);
    }
}
