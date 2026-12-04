use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{CharStringExt, Document, TokenStringExt};

/// Common unaccented spellings -> accented standard forms.
static ACCENTS: &[(&str, &str)] = &[
    ("tambien", "también"),
    ("despues", "después"),
    ("ademas", "además"),
    ("quizas", "quizás"),
    ("cancion", "canción"),
    ("pais", "país"),
    ("arbol", "árbol"),
    ("lapiz", "lápiz"),
    ("facil", "fácil"),
    ("movil", "móvil"),
    ("util", "útil"),
    ("telefono", "teléfono"),
    ("musica", "música"),
    ("pagina", "página"),
    ("baul", "baúl"),
    ("oido", "oído"),
    ("caida", "caída"),
    ("leido", "leído"),
    ("reir", "reír"),
    ("sonreir", "sonreír"),
    ("corazon", "corazón"),
    ("razon", "razón"),
    ("nacion", "nación"),
    ("estacion", "estación"),
    ("educacion", "educación"),
    ("informacion", "información"),
    ("album", "álbum"),
    ("cancer", "cáncer"),
    ("caracter", "carácter"),
    ("regimen", "régimen"),
    ("fosil", "fósil"),
    ("automovil", "automóvil"),
];

/// Flags common unaccented spellings of Spanish words.
pub struct SpanishCommonAccents;

impl Linter for SpanishCommonAccents {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for word in document.iter_words() {
            let text = word.get_ch(source);
            let Some((_, accented)) = ACCENTS.iter().find(|(plain, _)| text.eq_str(plain)) else {
                continue;
            };

            lints.push(Lint {
                span: word.span,
                lint_kind: LintKind::Spelling,
                suggestions: vec![Suggestion::replace_with_match_case(
                    accented.chars().collect(),
                    text,
                )],
                message: format!("La palabra se escribe `{accented}`."),
                ..Default::default()
            });
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Señala palabras frecuentes a las que les falta la tilde."
    }
}

#[cfg(test)]
mod tests {
    use super::{ACCENTS, SpanishCommonAccents};
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_all_listed_words() {
        for (plain, accented) in ACCENTS {
            assert_suggestion_result(plain, SpanishCommonAccents, accented);
        }
    }

    #[test]
    fn corrects_tambien() {
        assert_suggestion_result("Yo tambien voy.", SpanishCommonAccents, "Yo también voy.");
    }

    #[test]
    fn corrects_despues() {
        assert_suggestion_result("Llego despues.", SpanishCommonAccents, "Llego después.");
    }

    #[test]
    fn corrects_pais() {
        assert_suggestion_result(
            "Es un pais grande.",
            SpanishCommonAccents,
            "Es un país grande.",
        );
    }

    #[test]
    fn corrects_caida() {
        assert_suggestion_result("Fue una caida.", SpanishCommonAccents, "Fue una caída.");
    }

    #[test]
    fn no_lint_for_accented_forms() {
        for (_, accented) in ACCENTS {
            assert_lint_count(accented, SpanishCommonAccents, 0);
        }
    }

    #[test]
    fn no_lint_for_other_words() {
        assert_lint_count("La casa es grande.", SpanishCommonAccents, 0);
    }
}
