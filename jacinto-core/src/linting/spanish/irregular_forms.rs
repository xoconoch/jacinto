use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{CharStringExt, Document, TokenStringExt};

/// Nonstandard forms -> standard Spanish forms.
static FORMS: &[(&str, &str)] = &[
    ("sabo", "sé"),
    ("haiga", "haya"),
    ("andé", "anduve"),
    ("tení", "tuve"),
    ("hací", "hice"),
    ("dijé", "dije"),
    ("vini", "vine"),
    ("poní", "puse"),
    ("quisi", "quise"),
    ("conducí", "conduje"),
    ("satisfací", "satisfice"),
    ("satisfació", "satisfizo"),
    ("rompido", "roto"),
    ("escribido", "escrito"),
    ("abrido", "abierto"),
    ("ponido", "puesto"),
    ("hacido", "hecho"),
    ("dicido", "dicho"),
    ("morido", "muerto"),
    ("volvido", "vuelto"),
    ("dijistes", "dijiste"),
    ("vinistes", "viniste"),
    ("cantastes", "cantaste"),
    ("comistes", "comiste"),
    ("fuistes", "fuiste"),
    ("hicistes", "hiciste"),
    ("hablastes", "hablaste"),
    ("hubistes", "hubiste"),
    ("dijieron", "dijeron"),
    ("trajieron", "trajeron"),
];

/// Flags common nonstandard Spanish verb forms.
pub struct SpanishIrregularForms;

impl Linter for SpanishIrregularForms {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for word in document.iter_words() {
            let text = word.get_ch(source);
            let Some((_, standard)) = FORMS.iter().find(|(wrong, _)| text.eq_str(wrong)) else {
                continue;
            };

            lints.push(Lint {
                span: word.span,
                lint_kind: LintKind::Nonstandard,
                suggestions: vec![Suggestion::replace_with_match_case(
                    standard.chars().collect(),
                    text,
                )],
                message: format!("La forma estándar es `{standard}`."),
                ..Default::default()
            });
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Corrige formas verbales no estándar como `sabo`, `andé` o `rompido`."
    }
}

#[cfg(test)]
mod tests {
    use super::{FORMS, SpanishIrregularForms};
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_all_listed_forms() {
        for (wrong, right) in FORMS {
            assert_suggestion_result(wrong, SpanishIrregularForms, right);
        }
    }

    #[test]
    fn corrects_sabo() {
        assert_suggestion_result(
            "Yo sabo la respuesta.",
            SpanishIrregularForms,
            "Yo sé la respuesta.",
        );
    }

    #[test]
    fn corrects_andé() {
        assert_suggestion_result(
            "Ayer andé mucho.",
            SpanishIrregularForms,
            "Ayer anduve mucho.",
        );
    }

    #[test]
    fn corrects_rompido() {
        assert_suggestion_result(
            "He rompido el vaso.",
            SpanishIrregularForms,
            "He roto el vaso.",
        );
    }

    #[test]
    fn corrects_dijistes() {
        assert_suggestion_result("Tú dijistes eso.", SpanishIrregularForms, "Tú dijiste eso.");
    }

    #[test]
    fn corrects_dijieron() {
        assert_suggestion_result(
            "Ellos dijieron eso.",
            SpanishIrregularForms,
            "Ellos dijeron eso.",
        );
    }

    #[test]
    fn no_lint_for_standard_forms() {
        for (_, right) in FORMS {
            assert_lint_count(right, SpanishIrregularForms, 0);
        }
    }

    #[test]
    fn no_lint_for_other_words() {
        assert_lint_count("La casa es grande.", SpanishIrregularForms, 0);
    }
}
