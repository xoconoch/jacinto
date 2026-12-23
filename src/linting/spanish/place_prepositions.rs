use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::{word_in, word_is};
use crate::{Document, Token, TokenStringExt};

static MOVEMENT_VERBS: &[&str] = &[
    "voy",
    "vas",
    "va",
    "vamos",
    "vais",
    "van",
    "ir",
    "iré",
    "irás",
    "irá",
    "iremos",
    "iréis",
    "irán",
    "iría",
    "irías",
    "iríamos",
    "iríais",
    "irían",
    "fui",
    "fuiste",
    "fue",
    "fuimos",
    "fuisteis",
    "fueron",
    "llegué",
    "llegaste",
    "llegó",
    "llegamos",
    "llegasteis",
    "llegaron",
    "llego",
    "llegas",
    "llega",
    "llegamos",
    "llegáis",
    "llegan",
    "vuelvo",
    "vuelves",
    "vuelve",
    "volvemos",
    "volvéis",
    "vuelven",
    "volví",
    "volviste",
    "volvió",
    "volvimos",
    "volvieron",
    "vengo",
    "vienes",
    "viene",
    "venimos",
    "venís",
    "vienen",
    "vine",
    "viniste",
    "vino",
    "vinimos",
    "vinieron",
];

static LOCATION_VERBS: &[&str] = &[
    "vivo",
    "vives",
    "vive",
    "vivimos",
    "vivís",
    "viven",
    "vivía",
    "vivías",
    "vivíamos",
    "vivíais",
    "vivían",
    "viví",
    "viviste",
    "vivió",
    "vivimos",
    "vivisteis",
    "vivieron",
    "vivo",
    "estoy",
    "estás",
    "está",
    "estamos",
    "estáis",
    "están",
    "estaba",
    "estabas",
    "estábamos",
    "estabais",
    "estaban",
    "estuve",
    "estuviste",
    "estuvo",
    "estuvimos",
    "estuvieron",
    "trabajo",
    "trabajas",
    "trabaja",
    "trabajamos",
    "trabajáis",
    "trabajan",
    "trabajaba",
    "trabajé",
    "trabajó",
    "estudio",
    "estudias",
    "estudia",
    "estudiamos",
    "estudiáis",
    "estudian",
];

fn is_proper_place(token: &Token) -> bool {
    token.kind.is_proper_noun()
}

/// Corrects `ir/llegar + en` and `vivir/estar/trabajar/estudiar + a` before
/// proper place names.
pub struct SpanishPlacePrepositions;

impl Linter for SpanishPlacePrepositions {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();

            for index in 0..words.len().saturating_sub(2) {
                let verb = words[index];
                let preposition = words[index + 1];
                let place = words[index + 2];
                if !is_proper_place(place) {
                    continue;
                }

                let replacement = if word_in(verb, source, MOVEMENT_VERBS)
                    && word_is(preposition, source, "en")
                {
                    "a"
                } else if word_in(verb, source, LOCATION_VERBS) && word_is(preposition, source, "a")
                {
                    "en"
                } else {
                    continue;
                };

                lints.push(Lint {
                    span: preposition.span,
                    lint_kind: LintKind::Usage,
                    suggestions: vec![Suggestion::replace_with_match_case(
                        replacement.chars().collect(),
                        preposition.get_ch(source),
                    )],
                    message: "La preposición no corresponde al verbo y al lugar.".to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Corrige `voy en Madrid` → `voy a Madrid` y `vivo a Madrid` → `vivo en Madrid`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishPlacePrepositions;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_voy_en_madrid() {
        assert_suggestion_result("Voy en Madrid.", SpanishPlacePrepositions, "Voy a Madrid.");
    }

    #[test]
    fn corrects_llegue_en_madrid() {
        assert_suggestion_result(
            "Llegué en Madrid.",
            SpanishPlacePrepositions,
            "Llegué a Madrid.",
        );
    }

    #[test]
    fn corrects_vivo_a_madrid() {
        assert_suggestion_result(
            "Vivo a Madrid.",
            SpanishPlacePrepositions,
            "Vivo en Madrid.",
        );
    }

    #[test]
    fn corrects_estoy_a_madrid() {
        assert_suggestion_result(
            "Estoy a Madrid.",
            SpanishPlacePrepositions,
            "Estoy en Madrid.",
        );
    }

    #[test]
    fn corrects_trabajo_a_madrid() {
        assert_suggestion_result(
            "Trabajo a Madrid.",
            SpanishPlacePrepositions,
            "Trabajo en Madrid.",
        );
    }

    #[test]
    fn corrects_estudio_a_madrid() {
        assert_suggestion_result(
            "Estudio a Madrid.",
            SpanishPlacePrepositions,
            "Estudio en Madrid.",
        );
    }

    #[test]
    fn no_lint_for_correct_place() {
        for text in [
            "Voy a Madrid.",
            "Vivo en Madrid.",
            "Estoy en Madrid.",
            "Trabajo en Madrid.",
            "Estudio en Madrid.",
            "Llegué a Madrid.",
        ] {
            assert_lint_count(text, SpanishPlacePrepositions, 0);
        }
    }

    #[test]
    fn no_lint_for_common_noun() {
        assert_lint_count("Voy en coche.", SpanishPlacePrepositions, 0);
    }

    #[test]
    fn no_lint_for_other_verb() {
        assert_lint_count("Pienso en Madrid.", SpanishPlacePrepositions, 0);
    }
}
