use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{CharStringExt, Document, TokenStringExt};

static MONTHS_AND_DAYS: &[&str] = &[
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "octubre",
    "noviembre",
    "diciembre",
    "lunes",
    "martes",
    "miércoles",
    "jueves",
    "viernes",
    "sábado",
    "domingo",
];

/// Lowercases months and weekdays in the middle of a sentence.
pub struct SpanishMonthDayCase;

impl Linter for SpanishMonthDayCase {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let mut words = sentence.iter_words();
            // The first word of a sentence may legitimately start with a capital.
            let _ = words.next();

            for word in words {
                let text = word.get_ch(source);

                if !MONTHS_AND_DAYS.iter().any(|name| text.eq_str(name)) {
                    continue;
                }

                let Some(first) = text.first() else {
                    continue;
                };

                if !first.is_uppercase() || text.iter().all(|c| c.is_uppercase()) {
                    continue;
                }

                let lowercase: Vec<char> = text.iter().flat_map(|c| c.to_lowercase()).collect();

                lints.push(Lint {
                    span: word.span,
                    lint_kind: LintKind::Capitalization,
                    suggestions: vec![Suggestion::ReplaceWith(lowercase)],
                    message: "Los meses y los días de la semana se escriben con minúscula."
                        .to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Escribe los meses y los días de la semana en minúscula."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishMonthDayCase;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn lowercases_lunes() {
        assert_suggestion_result("Hoy es Lunes.", SpanishMonthDayCase, "Hoy es lunes.");
    }

    #[test]
    fn lowercases_enero() {
        assert_suggestion_result(
            "El mes de Enero es frío.",
            SpanishMonthDayCase,
            "El mes de enero es frío.",
        );
    }

    #[test]
    fn lowercases_viernes() {
        assert_suggestion_result(
            "Nos vemos el Viernes.",
            SpanishMonthDayCase,
            "Nos vemos el viernes.",
        );
    }

    #[test]
    fn lowercases_sabado() {
        assert_suggestion_result(
            "El Sábado vamos al cine.",
            SpanishMonthDayCase,
            "El sábado vamos al cine.",
        );
    }

    #[test]
    fn lowercases_miercoles() {
        assert_suggestion_result(
            "Llega el Miércoles.",
            SpanishMonthDayCase,
            "Llega el miércoles.",
        );
    }

    #[test]
    fn lowercases_marzo() {
        assert_suggestion_result(
            "En Marzo llueve mucho.",
            SpanishMonthDayCase,
            "En marzo llueve mucho.",
        );
    }

    #[test]
    fn lowercases_diciembre() {
        assert_suggestion_result(
            "Volveré en Diciembre.",
            SpanishMonthDayCase,
            "Volveré en diciembre.",
        );
    }

    #[test]
    fn lowercases_multiple_names() {
        assert_suggestion_result(
            "Lunes, Martes y Miércoles.",
            SpanishMonthDayCase,
            "Lunes, martes y miércoles.",
        );
    }

    #[test]
    fn no_lint_at_sentence_start() {
        assert_lint_count("Lunes es un día.", SpanishMonthDayCase, 0);
    }

    #[test]
    fn no_lint_for_lowercase() {
        assert_lint_count("Hoy es lunes.", SpanishMonthDayCase, 0);
    }

    #[test]
    fn no_lint_for_all_caps() {
        assert_lint_count("Hoy es LUNES.", SpanishMonthDayCase, 0);
    }

    #[test]
    fn no_lint_for_other_words() {
        assert_lint_count("Hoy es un día bonito.", SpanishMonthDayCase, 0);
    }

    #[test]
    fn no_lint_for_month_inside_word() {
        assert_lint_count("El lunero llegó.", SpanishMonthDayCase, 0);
    }

    #[test]
    fn no_lint_for_english_month() {
        assert_lint_count("We met in January.", SpanishMonthDayCase, 0);
    }
}
