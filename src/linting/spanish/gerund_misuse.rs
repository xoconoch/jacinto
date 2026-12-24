use std::sync::LazyLock;

use hashbrown::HashMap;

use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{CharStringExt, Document, NonFiniteVerbForm, Token, TokenStringExt};

static SER_ESTAR: LazyLock<HashMap<Vec<char>, &'static str>> = LazyLock::new(|| {
    let data = crate::decompress_static_str(include_bytes!(concat!(
        env!("OUT_DIR"),
        "/spanish_ser_estar.tsv.deflate"
    )));
    data.lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let (ser, estar) = line.split_once('\t')?;
            Some((ser.chars().collect(), estar))
        })
        .collect()
});

fn is_gerund(token: &Token) -> bool {
    token
        .kind
        .as_word()
        .and_then(|word| word.as_ref())
        .and_then(|meta| meta.verb)
        .and_then(|verb| verb.spanish)
        .and_then(|spanish| spanish.non_finite)
        == Some(NonFiniteVerbForm::Gerund)
}

/// Flags `ser` + gerund where the progressive uses `estar`.
pub struct SpanishGerundMisuse;

impl Linter for SpanishGerundMisuse {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();

            for pair in words.windows(2) {
                let auxiliary = pair[0];
                let gerund = pair[1];
                if !is_gerund(gerund) {
                    continue;
                }
                let lower = auxiliary.get_ch(source).to_lower();
                let Some(estar) = SER_ESTAR.get(lower.as_ref()) else {
                    continue;
                };

                lints.push(Lint {
                    span: auxiliary.span,
                    lint_kind: LintKind::Grammar,
                    suggestions: vec![Suggestion::replace_with_match_case(
                        estar.chars().collect(),
                        auxiliary.get_ch(source),
                    )],
                    message: "La perífrasis progresiva se forma con `estar`, no con `ser`."
                        .to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Corrige `ser` + gerundio: `es estudiando` → `está estudiando`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishGerundMisuse;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_es_estudiando() {
        assert_suggestion_result("Es estudiando.", SpanishGerundMisuse, "Está estudiando.");
    }

    #[test]
    fn corrects_son_trabajando() {
        assert_suggestion_result("Son trabajando.", SpanishGerundMisuse, "Están trabajando.");
    }

    #[test]
    fn corrects_era_estudiando() {
        assert_suggestion_result("Era estudiando.", SpanishGerundMisuse, "Estaba estudiando.");
    }

    #[test]
    fn corrects_fue_estudiando() {
        assert_suggestion_result("Fue estudiando.", SpanishGerundMisuse, "Estuvo estudiando.");
    }

    #[test]
    fn no_lint_for_esta_estudiando() {
        assert_lint_count("Está estudiando.", SpanishGerundMisuse, 0);
    }

    #[test]
    fn no_lint_for_ser_noun() {
        assert_lint_count("Es estudiante.", SpanishGerundMisuse, 0);
    }

    #[test]
    fn no_lint_for_gerund_with_other_verb() {
        assert_lint_count("Sigue estudiando.", SpanishGerundMisuse, 0);
    }
}
