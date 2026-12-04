use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::expr::{AnchorEnd, Expr, ExprMap, SequenceExpr};
use crate::{CharStringExt, Token};

/// Prepositions that can introduce the pronoun `mí`.
static PREPOSITIONS: &[&str] = &[
    "a", "de", "para", "por", "sin", "sobre", "entre", "hacia", "hasta", "según", "contra",
];

/// Words that follow `mí` when it is a pronoun rather than the possessive `mi`.
static FOLLOWERS: &[&str] = &[
    "me", "te", "le", "nos", "os", "les", "es", "son", "era", "eran", "fue", "fueron", "será",
    "serían", "está", "están", "estaba", "estaban", "ha", "han", "había", "habían", "gusta",
    "gustan", "importa", "importan", "parece", "parecen", "queda", "quedan", "viene", "vienen",
    "va", "van", "duele", "duelen", "y", "o", "pero", "sino", "aunque", "mientras", "porque",
];

/// Flags the possessive `mi` where the pronoun `mí` is required after a preposition.
pub struct SpanishMiAccent {
    expr: ExprMap<()>,
}

impl Default for SpanishMiAccent {
    fn default() -> Self {
        let mut map = ExprMap::default();

        map.insert(
            SequenceExpr::word_set(PREPOSITIONS)
                .t_ws()
                .t_aco("mi")
                .t_ws()
                .then_word_set(FOLLOWERS),
            (),
        );
        map.insert(
            SequenceExpr::word_set(PREPOSITIONS)
                .t_ws()
                .t_aco("mi")
                .then_punctuation(),
            (),
        );
        map.insert(
            SequenceExpr::word_set(PREPOSITIONS)
                .t_ws()
                .t_aco("mi")
                .then(AnchorEnd),
            (),
        );

        Self { expr: map }
    }
}

impl ExprLinter for SpanishMiAccent {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        self.expr.lookup(0, matched_tokens, source)?;

        let token = matched_tokens
            .iter()
            .find(|token| token.get_ch(source).eq_str("mi"))?;

        Some(Lint {
            span: token.span,
            lint_kind: LintKind::Punctuation,
            suggestions: vec![Suggestion::replace_with_match_case(
                "mí".chars().collect(),
                token.get_ch(source),
            )],
            message: "El pronombre personal `mí` lleva tilde tras una preposición.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Escribe `mí` cuando es pronombre personal tras una preposición."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishMiAccent;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn accents_para_mi_at_end() {
        assert_suggestion_result(
            "Esto es para mi.",
            SpanishMiAccent::default(),
            "Esto es para mí.",
        );
    }

    #[test]
    fn accents_a_mi_me() {
        assert_suggestion_result(
            "A mi me gusta.",
            SpanishMiAccent::default(),
            "A mí me gusta.",
        );
    }

    #[test]
    fn accents_sin_mi() {
        assert_suggestion_result("Vino sin mi.", SpanishMiAccent::default(), "Vino sin mí.");
    }

    #[test]
    fn accents_de_mi() {
        assert_suggestion_result("Habló de mi.", SpanishMiAccent::default(), "Habló de mí.");
    }

    #[test]
    fn accents_por_mi() {
        assert_suggestion_result(
            "Lo hizo por mi.",
            SpanishMiAccent::default(),
            "Lo hizo por mí.",
        );
    }

    #[test]
    fn accents_sobre_mi() {
        assert_suggestion_result(
            "Está sobre mi.",
            SpanishMiAccent::default(),
            "Está sobre mí.",
        );
    }

    #[test]
    fn accents_segun_mi() {
        assert_suggestion_result(
            "Según mi, es tarde.",
            SpanishMiAccent::default(),
            "Según mí, es tarde.",
        );
    }

    #[test]
    fn accents_contra_mi() {
        assert_suggestion_result(
            "Lo dijo contra mi.",
            SpanishMiAccent::default(),
            "Lo dijo contra mí.",
        );
    }

    #[test]
    fn accents_entre_mi() {
        assert_suggestion_result(
            "Lo guardo entre mi.",
            SpanishMiAccent::default(),
            "Lo guardo entre mí.",
        );
    }

    #[test]
    fn accents_hacia_mi() {
        assert_suggestion_result(
            "Viene hacia mi.",
            SpanishMiAccent::default(),
            "Viene hacia mí.",
        );
    }

    #[test]
    fn no_lint_for_para_mi_casa() {
        assert_lint_count("Esto es para mi casa.", SpanishMiAccent::default(), 0);
    }

    #[test]
    fn no_lint_for_de_mi_vida() {
        assert_lint_count("Es parte de mi vida.", SpanishMiAccent::default(), 0);
    }

    #[test]
    fn no_lint_for_con_mi_amigo() {
        assert_lint_count("Voy con mi amigo.", SpanishMiAccent::default(), 0);
    }

    #[test]
    fn no_lint_for_mi_casa() {
        assert_lint_count("Mi casa es grande.", SpanishMiAccent::default(), 0);
    }

    #[test]
    fn no_lint_for_a_mi_hermano() {
        assert_lint_count("Veo a mi hermano.", SpanishMiAccent::default(), 0);
    }

    #[test]
    fn no_lint_for_sin_mi_permiso() {
        assert_lint_count("Lo hizo sin mi permiso.", SpanishMiAccent::default(), 0);
    }

    #[test]
    fn no_lint_for_sobre_mi_mesa() {
        assert_lint_count("Está sobre mi mesa.", SpanishMiAccent::default(), 0);
    }

    #[test]
    fn accents_sin_mi_y() {
        assert_suggestion_result(
            "Vino sin mi y se fue.",
            SpanishMiAccent::default(),
            "Vino sin mí y se fue.",
        );
    }
}
