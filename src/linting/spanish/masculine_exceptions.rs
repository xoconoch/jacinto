use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::CharStringExt;
use crate::Token;
use crate::expr::{Expr, SequenceExpr};

static ARTICLES: &[&str] = &["el", "la", "un", "una", "los", "las", "unos", "unas"];

/// Common masculine nouns that end in `-a`.
static NOUNS: &[&str] = &[
    "problema",
    "problemas",
    "tema",
    "temas",
    "sistema",
    "sistemas",
    "programa",
    "programas",
    "idioma",
    "idiomas",
    "clima",
    "climas",
    "drama",
    "dramas",
    "mapa",
    "mapas",
    "planeta",
    "planetas",
    "poema",
    "poemas",
    "telegrama",
    "telegramas",
    "dilema",
    "dilemas",
    "esquema",
    "esquemas",
    "síntoma",
    "síntomas",
    "trauma",
    "traumas",
    "emblema",
    "emblemas",
    "lema",
    "lemas",
    "fantasma",
    "fantasmas",
    "día",
    "días",
    "tranvía",
    "tranvías",
    "sofá",
    "sofás",
    "teorema",
    "teoremas",
    "panorama",
    "panoramas",
    "enigma",
    "enigmas",
    "estigma",
    "estigmas",
    "axioma",
    "axiomas",
    "diploma",
    "diplomas",
    "carisma",
    "carismas",
];

/// Flags feminine-looking articles before common masculine `-a` nouns.
pub struct SpanishMasculineExceptions {
    expr: SequenceExpr,
}

impl Default for SpanishMasculineExceptions {
    fn default() -> Self {
        Self {
            expr: SequenceExpr::word_set(ARTICLES).t_ws().then_word_set(NOUNS),
        }
    }
}

impl ExprLinter for SpanishMasculineExceptions {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let article = matched_tokens.first()?;
        let text = article.get_ch(source);

        let replacement = if text.eq_str("la") {
            "el"
        } else if text.eq_str("una") {
            "un"
        } else if text.eq_str("las") {
            "los"
        } else if text.eq_str("unas") {
            "unos"
        } else {
            return None;
        };

        Some(Lint {
            span: article.span,
            lint_kind: LintKind::Agreement,
            suggestions: vec![Suggestion::replace_with_match_case(
                replacement.chars().collect(),
                text,
            )],
            message: "Este sustantivo es masculino aunque termine en `-a`.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Concuerda el artículo con sustantivos masculinos terminados en `-a`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishMasculineExceptions;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_la_problema() {
        assert_suggestion_result(
            "La problema es grave.",
            SpanishMasculineExceptions::default(),
            "El problema es grave.",
        );
    }

    #[test]
    fn corrects_una_problema() {
        assert_suggestion_result(
            "Es una problema.",
            SpanishMasculineExceptions::default(),
            "Es un problema.",
        );
    }

    #[test]
    fn corrects_la_tema() {
        assert_suggestion_result(
            "La tema es difícil.",
            SpanishMasculineExceptions::default(),
            "El tema es difícil.",
        );
    }

    #[test]
    fn corrects_la_sistema() {
        assert_suggestion_result(
            "La sistema falla.",
            SpanishMasculineExceptions::default(),
            "El sistema falla.",
        );
    }

    #[test]
    fn corrects_la_programa() {
        assert_suggestion_result(
            "La programa es nuevo.",
            SpanishMasculineExceptions::default(),
            "El programa es nuevo.",
        );
    }

    #[test]
    fn corrects_la_idioma() {
        assert_suggestion_result(
            "La idioma es rica.",
            SpanishMasculineExceptions::default(),
            "El idioma es rica.",
        );
    }

    #[test]
    fn corrects_la_dia() {
        assert_suggestion_result(
            "La día es soleado.",
            SpanishMasculineExceptions::default(),
            "El día es soleado.",
        );
    }

    #[test]
    fn corrects_la_mapa() {
        assert_suggestion_result(
            "La mapa está roto.",
            SpanishMasculineExceptions::default(),
            "El mapa está roto.",
        );
    }

    #[test]
    fn corrects_la_planeta() {
        assert_suggestion_result(
            "La planeta es grande.",
            SpanishMasculineExceptions::default(),
            "El planeta es grande.",
        );
    }

    #[test]
    fn corrects_las_problemas() {
        assert_suggestion_result(
            "Las problemas son graves.",
            SpanishMasculineExceptions::default(),
            "Los problemas son graves.",
        );
    }

    #[test]
    fn corrects_unas_problemas() {
        assert_suggestion_result(
            "Unas problemas surgieron.",
            SpanishMasculineExceptions::default(),
            "Unos problemas surgieron.",
        );
    }

    #[test]
    fn no_lint_for_el_problema() {
        assert_lint_count(
            "El problema es grave.",
            SpanishMasculineExceptions::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_un_problema() {
        assert_lint_count("Es un problema.", SpanishMasculineExceptions::default(), 0);
    }

    #[test]
    fn no_lint_for_los_problemas() {
        assert_lint_count(
            "Los problemas son graves.",
            SpanishMasculineExceptions::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_la_casa() {
        assert_lint_count(
            "La casa es grande.",
            SpanishMasculineExceptions::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_un_libro() {
        assert_lint_count("Es un libro.", SpanishMasculineExceptions::default(), 0);
    }
}
