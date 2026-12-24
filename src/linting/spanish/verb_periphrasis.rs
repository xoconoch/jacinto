use std::sync::LazyLock;

use hashbrown::HashMap;

use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{CharStringExt, Document, NonFiniteVerbForm, Token, TokenStringExt};

static AUXILIARY_LEMMAS: LazyLock<HashMap<Vec<char>, Vec<&'static str>>> = LazyLock::new(|| {
    let data = crate::decompress_static_str(include_bytes!(concat!(
        env!("OUT_DIR"),
        "/spanish_periphrasis.tsv.deflate"
    )));
    data.lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let (form, lemmas) = line.split_once('\t')?;
            Some((form.chars().collect(), lemmas.split(',').collect()))
        })
        .collect()
});

static GERUNDS: LazyLock<HashMap<Vec<char>, &'static str>> = LazyLock::new(|| {
    let data = crate::decompress_static_str(include_bytes!(concat!(
        env!("OUT_DIR"),
        "/spanish_gerund_map.tsv.deflate"
    )));
    data.lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let (infinitive, gerund) = line.split_once('\t')?;
            Some((infinitive.chars().collect(), gerund))
        })
        .collect()
});

fn non_finite(token: &Token) -> Option<NonFiniteVerbForm> {
    token.kind.as_word()?.as_ref()?.verb?.spanish?.non_finite
}

fn lemmas_for(token: &Token, source: &[char]) -> Option<&'static [&'static str]> {
    let lower = token.get_ch(source).to_lower();
    AUXILIARY_LEMMAS
        .get(lower.as_ref())
        .map(|lemmas| lemmas.as_slice())
}

fn required_preposition(lemma: &str) -> Option<&'static str> {
    match lemma {
        "ir" | "volver" | "poner" | "empezar" | "comenzar" | "aprender" | "enseñar" => Some("a"),
        "acabar" | "terminar" => Some("de"),
        _ => None,
    }
}

fn gerund_for(infinitive: &[char]) -> Option<&'static str> {
    let lower = infinitive.to_lower();
    GERUNDS.get(lower.as_ref()).copied()
}

/// Checks common Spanish verbal periphrases.
pub struct SpanishVerbPeriphrasis;

impl Linter for SpanishVerbPeriphrasis {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();

            for (index, aux) in words.iter().enumerate() {
                let Some(next) = words.get(index + 1) else {
                    continue;
                };
                let Some(lemmas) = lemmas_for(aux, source) else {
                    continue;
                };
                let next_non_finite = non_finite(next);

                if next_non_finite == Some(NonFiniteVerbForm::Infinitive) {
                    if lemmas.contains(&"estar") {
                        let Some(gerund) = gerund_for(next.get_ch(source)) else {
                            continue;
                        };
                        let span = crate::Span::new(aux.span.start, next.span.end);
                        let replacement = format!(
                            "{} {}",
                            aux.get_ch(source).iter().collect::<String>(),
                            gerund
                        );
                        lints.push(Lint {
                            span,
                            lint_kind: LintKind::Grammar,
                            suggestions: vec![Suggestion::replace_with_match_case(
                                replacement.chars().collect(),
                                &source[span.start..span.end],
                            )],
                            message: "Con `estar` se usa el gerundio: `estoy comiendo`.".to_owned(),
                            ..Default::default()
                        });
                        continue;
                    }

                    if lemmas.contains(&"seguir") {
                        let Some(gerund) = gerund_for(next.get_ch(source)) else {
                            continue;
                        };
                        lints.push(Lint {
                            span: next.span,
                            lint_kind: LintKind::Grammar,
                            suggestions: vec![Suggestion::replace_with_match_case(
                                gerund.chars().collect(),
                                next.get_ch(source),
                            )],
                            message: "Con `seguir` se usa el gerundio: `sigo trabajando`."
                                .to_owned(),
                            ..Default::default()
                        });
                        continue;
                    }

                    for lemma in lemmas {
                        if let Some(preposition) = required_preposition(lemma) {
                            let mut insertion = vec![' '];
                            insertion.extend(preposition.chars());
                            lints.push(Lint {
                                span: aux.span,
                                lint_kind: LintKind::Grammar,
                                suggestions: vec![Suggestion::InsertAfter(insertion)],
                                message: format!(
                                    "La perífrasis verbal necesita la preposición `{preposition}`."
                                ),
                                ..Default::default()
                            });
                            break;
                        }
                    }
                }
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Corrige perífrasis verbales: `voy comer` → `voy a comer`, `estoy comer` → `estoy comiendo`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishVerbPeriphrasis;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_voy_comer() {
        assert_suggestion_result("Voy comer.", SpanishVerbPeriphrasis, "Voy a comer.");
    }

    #[test]
    fn corrects_vamos_estudiar() {
        assert_suggestion_result(
            "Vamos estudiar.",
            SpanishVerbPeriphrasis,
            "Vamos a estudiar.",
        );
    }

    #[test]
    fn corrects_acabo_comer() {
        assert_suggestion_result("Acabo comer.", SpanishVerbPeriphrasis, "Acabo de comer.");
    }

    #[test]
    fn corrects_vuelvo_comer() {
        assert_suggestion_result("Vuelvo comer.", SpanishVerbPeriphrasis, "Vuelvo a comer.");
    }

    #[test]
    fn corrects_empiezo_trabajar() {
        assert_suggestion_result(
            "Empiezo trabajar.",
            SpanishVerbPeriphrasis,
            "Empiezo a trabajar.",
        );
    }

    #[test]
    fn corrects_aprendo_nadar() {
        assert_suggestion_result("Aprendo nadar.", SpanishVerbPeriphrasis, "Aprendo a nadar.");
    }

    #[test]
    fn corrects_ensena_nadar() {
        assert_suggestion_result("Enseño nadar.", SpanishVerbPeriphrasis, "Enseño a nadar.");
    }

    #[test]
    fn corrects_termino_comer() {
        assert_suggestion_result(
            "Termino comer.",
            SpanishVerbPeriphrasis,
            "Termino de comer.",
        );
    }

    #[test]
    fn corrects_estoy_comer() {
        assert_suggestion_result("Estoy comer.", SpanishVerbPeriphrasis, "Estoy comiendo.");
    }

    #[test]
    fn corrects_estamos_estudiar() {
        assert_suggestion_result(
            "Estamos estudiar.",
            SpanishVerbPeriphrasis,
            "Estamos estudiando.",
        );
    }

    #[test]
    fn corrects_sigo_trabajar() {
        assert_suggestion_result("Sigo trabajar.", SpanishVerbPeriphrasis, "Sigo trabajando.");
    }

    #[test]
    fn no_lint_for_correct_periphrasis() {
        for text in [
            "Voy a comer.",
            "Acabo de comer.",
            "Vuelvo a comer.",
            "Empiezo a trabajar.",
            "Aprendo a nadar.",
            "Termino de comer.",
            "Estoy comiendo.",
            "Sigo trabajando.",
        ] {
            assert_lint_count(text, SpanishVerbPeriphrasis, 0);
        }
    }

    #[test]
    fn no_lint_for_plain_infinitive() {
        assert_lint_count("Quiero comer.", SpanishVerbPeriphrasis, 0);
    }

    #[test]
    fn no_lint_for_modal_infinitive() {
        assert_lint_count("Puedo comer.", SpanishVerbPeriphrasis, 0);
    }

    #[test]
    fn no_lint_for_estar_preposition() {
        assert_lint_count("Estoy por comer.", SpanishVerbPeriphrasis, 0);
    }
}
