use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::Token;
use crate::expr::{Expr, SequenceExpr};

/// Determiners, quantifiers, and nouns that commonly start an impersonal object phrase.
static QUANTIFIERS: &[&str] = &[
    "muchos",
    "muchas",
    "varios",
    "varias",
    "tantos",
    "tantas",
    "algunos",
    "algunas",
    "ninguno",
    "ninguna",
    "pocos",
    "pocas",
    "demasiados",
    "demasiadas",
    "dos",
    "tres",
    "cuatro",
    "cinco",
    "seis",
    "siete",
    "ocho",
    "nueve",
    "diez",
    "cientos",
    "miles",
    "millones",
    "personas",
    "problemas",
    "cosas",
    "casos",
    "estudiantes",
    "niños",
    "niñas",
    "hombres",
    "mujeres",
    "libros",
    "coches",
    "autos",
    "países",
    "ciudades",
    "errores",
    "razones",
    "motivos",
    "oportunidades",
    "posibilidades",
];

/// Flags the impersonal plural `habían` when it introduces a plural object.
pub struct SpanishHabianImpersonal {
    expr: SequenceExpr,
}

impl Default for SpanishHabianImpersonal {
    fn default() -> Self {
        Self {
            expr: SequenceExpr::aco("habían")
                .t_ws()
                .then_word_set(QUANTIFIERS),
        }
    }
}

impl ExprLinter for SpanishHabianImpersonal {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let token = matched_tokens.first()?;

        Some(Lint {
            span: token.span,
            lint_kind: LintKind::Grammar,
            suggestions: vec![Suggestion::replace_with_match_case(
                "había".chars().collect(),
                token.get_ch(source),
            )],
            message: "El verbo impersonal `haber` va en singular: `había`.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Corrige el plural impersonal `habían` a `había`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishHabianImpersonal;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_habian_muchas_personas() {
        assert_suggestion_result(
            "Habían muchas personas.",
            SpanishHabianImpersonal::default(),
            "Había muchas personas.",
        );
    }

    #[test]
    fn corrects_habian_varios_problemas() {
        assert_suggestion_result(
            "Habían varios problemas.",
            SpanishHabianImpersonal::default(),
            "Había varios problemas.",
        );
    }

    #[test]
    fn corrects_habian_dos_ninos() {
        assert_suggestion_result(
            "Habían dos niños.",
            SpanishHabianImpersonal::default(),
            "Había dos niños.",
        );
    }

    #[test]
    fn corrects_habian_cientos() {
        assert_suggestion_result(
            "Habían cientos de personas.",
            SpanishHabianImpersonal::default(),
            "Había cientos de personas.",
        );
    }

    #[test]
    fn corrects_habian_muchos_coches() {
        assert_suggestion_result(
            "Ayer habían muchos coches.",
            SpanishHabianImpersonal::default(),
            "Ayer había muchos coches.",
        );
    }

    #[test]
    fn corrects_habian_algunas_dudas() {
        assert_suggestion_result(
            "Habían algunas dudas.",
            SpanishHabianImpersonal::default(),
            "Había algunas dudas.",
        );
    }

    #[test]
    fn corrects_habian_tres_libros() {
        assert_suggestion_result(
            "Habían tres libros.",
            SpanishHabianImpersonal::default(),
            "Había tres libros.",
        );
    }

    #[test]
    fn corrects_habian_miles() {
        assert_suggestion_result(
            "Habían miles de visitantes.",
            SpanishHabianImpersonal::default(),
            "Había miles de visitantes.",
        );
    }

    #[test]
    fn corrects_habian_demasiados_errores() {
        assert_suggestion_result(
            "Habían demasiados errores.",
            SpanishHabianImpersonal::default(),
            "Había demasiados errores.",
        );
    }

    #[test]
    fn corrects_habian_pocos_recursos() {
        assert_suggestion_result(
            "Habían pocos recursos.",
            SpanishHabianImpersonal::default(),
            "Había pocos recursos.",
        );
    }

    #[test]
    fn no_lint_for_auxiliary_habian_llegado() {
        assert_lint_count(
            "Ellos habían llegado.",
            SpanishHabianImpersonal::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_auxiliary_habian_comido() {
        assert_lint_count("Habían comido.", SpanishHabianImpersonal::default(), 0);
    }

    #[test]
    fn no_lint_for_singular_habia() {
        assert_lint_count(
            "Había muchas personas.",
            SpanishHabianImpersonal::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_auxiliary_habian_salido() {
        assert_lint_count("Habían salido.", SpanishHabianImpersonal::default(), 0);
    }

    #[test]
    fn no_lint_for_auxiliary_habian_estado() {
        assert_lint_count("Habían estado allí.", SpanishHabianImpersonal::default(), 0);
    }

    #[test]
    fn no_lint_for_hubieron() {
        assert_lint_count(
            "Hubieron muchos problemas.",
            SpanishHabianImpersonal::default(),
            0,
        );
    }
}
