use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::Token;
use crate::expr::{Expr, SequenceExpr};

/// Common past participles used to distinguish `ha` from the preposition `a`.
static PARTICIPLES: &[&str] = &[
    "llegado",
    "comido",
    "bebido",
    "vivido",
    "hablado",
    "trabajado",
    "estudiado",
    "escrito",
    "hecho",
    "dicho",
    "visto",
    "puesto",
    "vuelto",
    "muerto",
    "abierto",
    "cerrado",
    "roto",
    "ido",
    "sido",
    "estado",
    "tenido",
    "podido",
    "querido",
    "sabido",
    "venido",
    "salido",
    "dado",
    "traído",
    "leído",
    "oído",
    "dormido",
    "sentido",
    "pedido",
    "empezado",
    "terminado",
    "comprado",
    "vendido",
    "perdido",
    "ganado",
    "encontrado",
    "buscado",
    "llamado",
    "pasado",
    "quedado",
    "dejado",
    "tomado",
    "mirado",
    "escuchado",
    "pensado",
    "creído",
    "entendido",
    "conocido",
    "parecido",
    "seguido",
    "conseguido",
];

/// Flags `a` before a past participle where the auxiliary `ha` is required.
pub struct SpanishHaParticiple {
    expr: SequenceExpr,
}

impl Default for SpanishHaParticiple {
    fn default() -> Self {
        Self {
            expr: SequenceExpr::aco("a").t_ws().then_word_set(PARTICIPLES),
        }
    }
}

impl ExprLinter for SpanishHaParticiple {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let token = matched_tokens.first()?;
        let text = token.get_ch(source);
        let replacement = if text.first().is_some_and(|c| c.is_uppercase()) {
            "Ha"
        } else {
            "ha"
        };

        Some(Lint {
            span: token.span,
            lint_kind: LintKind::WordChoice,
            suggestions: vec![Suggestion::ReplaceWith(replacement.chars().collect())],
            message: "El verbo auxiliar es `ha`; `a` es una preposición.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Distingue el auxiliar `ha` de la preposición `a` antes de un participio."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishHaParticiple;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_a_llegado() {
        assert_suggestion_result(
            "A llegado tarde.",
            SpanishHaParticiple::default(),
            "Ha llegado tarde.",
        );
    }

    #[test]
    fn corrects_a_comido() {
        assert_suggestion_result(
            "A comido mucho.",
            SpanishHaParticiple::default(),
            "Ha comido mucho.",
        );
    }

    #[test]
    fn corrects_a_escrito() {
        assert_suggestion_result(
            "A escrito una carta.",
            SpanishHaParticiple::default(),
            "Ha escrito una carta.",
        );
    }

    #[test]
    fn corrects_a_hecho() {
        assert_suggestion_result(
            "A hecho la tarea.",
            SpanishHaParticiple::default(),
            "Ha hecho la tarea.",
        );
    }

    #[test]
    fn corrects_a_dicho() {
        assert_suggestion_result(
            "A dicho la verdad.",
            SpanishHaParticiple::default(),
            "Ha dicho la verdad.",
        );
    }

    #[test]
    fn corrects_a_visto() {
        assert_suggestion_result(
            "A visto la película.",
            SpanishHaParticiple::default(),
            "Ha visto la película.",
        );
    }

    #[test]
    fn corrects_a_ido() {
        assert_suggestion_result(
            "A ido al mercado.",
            SpanishHaParticiple::default(),
            "Ha ido al mercado.",
        );
    }

    #[test]
    fn corrects_a_venido() {
        assert_suggestion_result(
            "A venido pronto.",
            SpanishHaParticiple::default(),
            "Ha venido pronto.",
        );
    }

    #[test]
    fn corrects_a_trabajado() {
        assert_suggestion_result(
            "A trabajado todo el día.",
            SpanishHaParticiple::default(),
            "Ha trabajado todo el día.",
        );
    }

    #[test]
    fn corrects_a_comprado() {
        assert_suggestion_result(
            "A comprado pan.",
            SpanishHaParticiple::default(),
            "Ha comprado pan.",
        );
    }

    #[test]
    fn no_lint_for_ha_llegado() {
        assert_lint_count("Ha llegado tarde.", SpanishHaParticiple::default(), 0);
    }

    #[test]
    fn no_lint_for_a_casa() {
        assert_lint_count("Voy a casa.", SpanishHaParticiple::default(), 0);
    }

    #[test]
    fn no_lint_for_a_trabajar() {
        assert_lint_count("Va a trabajar.", SpanishHaParticiple::default(), 0);
    }

    #[test]
    fn no_lint_for_a_mano() {
        assert_lint_count("Lo hizo a mano.", SpanishHaParticiple::default(), 0);
    }

    #[test]
    fn no_lint_for_ha_sido() {
        assert_lint_count("Ha sido difícil.", SpanishHaParticiple::default(), 0);
    }
}
