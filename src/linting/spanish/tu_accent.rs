use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::Token;
use crate::expr::{Expr, SequenceExpr};

/// Common second-person singular verb forms.
static VERBS: &[&str] = &[
    "eres",
    "estás",
    "tienes",
    "puedes",
    "quieres",
    "sabes",
    "haces",
    "dices",
    "vas",
    "vienes",
    "ves",
    "das",
    "pones",
    "sales",
    "llegas",
    "pasas",
    "tomas",
    "hablas",
    "comes",
    "vives",
    "trabajas",
    "estudias",
    "escribes",
    "lees",
    "oyes",
    "duermes",
    "juegas",
    "piensas",
    "crees",
    "sientes",
    "sigues",
    "empiezas",
    "entiendes",
    "conoces",
    "pareces",
    "buscas",
    "encuentras",
    "necesitas",
    "usas",
    "llevas",
    "dejas",
    "miras",
    "escuchas",
    "preguntas",
    "respondes",
    "abres",
    "cierras",
    "pierdes",
    "ganas",
];

/// Flags the possessive `tu` where the pronoun `tú` is required before a verb.
pub struct SpanishTuAccent {
    expr: SequenceExpr,
}

impl Default for SpanishTuAccent {
    fn default() -> Self {
        Self {
            expr: SequenceExpr::aco("tu").t_ws().then_word_set(VERBS),
        }
    }
}

impl ExprLinter for SpanishTuAccent {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let token = matched_tokens.first()?;

        Some(Lint {
            span: token.span,
            lint_kind: LintKind::Punctuation,
            suggestions: vec![Suggestion::replace_with_match_case(
                "tú".chars().collect(),
                token.get_ch(source),
            )],
            message: "El pronombre personal `tú` lleva tilde; `tu` es el posesivo.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Escribe `tú` cuando es pronombre personal antes de un verbo."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishTuAccent;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn accents_tu_eres() {
        assert_suggestion_result(
            "Tu eres mi amigo.",
            SpanishTuAccent::default(),
            "Tú eres mi amigo.",
        );
    }

    #[test]
    fn accents_tu_tienes() {
        assert_suggestion_result(
            "Tu tienes razón.",
            SpanishTuAccent::default(),
            "Tú tienes razón.",
        );
    }

    #[test]
    fn accents_tu_puedes() {
        assert_suggestion_result(
            "Tu puedes hacerlo.",
            SpanishTuAccent::default(),
            "Tú puedes hacerlo.",
        );
    }

    #[test]
    fn accents_tu_sabes() {
        assert_suggestion_result(
            "Tu sabes la respuesta.",
            SpanishTuAccent::default(),
            "Tú sabes la respuesta.",
        );
    }

    #[test]
    fn accents_tu_vas() {
        assert_suggestion_result(
            "Tu vas al mercado.",
            SpanishTuAccent::default(),
            "Tú vas al mercado.",
        );
    }

    #[test]
    fn accents_tu_quieres() {
        assert_suggestion_result(
            "Tu quieres venir.",
            SpanishTuAccent::default(),
            "Tú quieres venir.",
        );
    }

    #[test]
    fn accents_tu_haces() {
        assert_suggestion_result(
            "Tu haces la cena.",
            SpanishTuAccent::default(),
            "Tú haces la cena.",
        );
    }

    #[test]
    fn accents_tu_dices() {
        assert_suggestion_result(
            "Tu dices la verdad.",
            SpanishTuAccent::default(),
            "Tú dices la verdad.",
        );
    }

    #[test]
    fn accents_tu_vienes() {
        assert_suggestion_result(
            "Tu vienes conmigo.",
            SpanishTuAccent::default(),
            "Tú vienes conmigo.",
        );
    }

    #[test]
    fn accents_tu_estas() {
        assert_suggestion_result(
            "Tu estás aquí.",
            SpanishTuAccent::default(),
            "Tú estás aquí.",
        );
    }

    #[test]
    fn no_lint_for_possessive_tu_casa() {
        assert_lint_count("Tu casa es grande.", SpanishTuAccent::default(), 0);
    }

    #[test]
    fn no_lint_for_possessive_tu_amigo() {
        assert_lint_count("Tu amigo llegó.", SpanishTuAccent::default(), 0);
    }

    #[test]
    fn no_lint_for_possessive_tu_trabajo() {
        assert_lint_count("Tu trabajo es importante.", SpanishTuAccent::default(), 0);
    }

    #[test]
    fn no_lint_when_accented() {
        assert_lint_count("Tú eres mi amigo.", SpanishTuAccent::default(), 0);
    }

    #[test]
    fn no_lint_for_possessive_tu_vida() {
        assert_lint_count("Tu vida es tuya.", SpanishTuAccent::default(), 0);
    }

    #[test]
    fn no_lint_for_possessive_tu_idea() {
        assert_lint_count("Tu idea es buena.", SpanishTuAccent::default(), 0);
    }
}
