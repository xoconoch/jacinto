use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::expr::{Expr, SequenceExpr};
use crate::{CharStringExt, Gender, GrammaticalNumber, Token};

static ARTICLES: &[&str] = &["el", "la", "los", "las", "un", "una", "unos", "unas"];

/// Feminine nouns that take `el`/`un` in the singular.
/// Nouns whose grammatical gender varies by region or reading.
static AMBIGUOUS_GENDER: &[&str] = &[
    "sartén",
    "sartenes",
    "arte",
    "artes",
    "mar",
    "mares",
    "azúcar",
    "azúcares",
    "orden",
    "órdenes",
    "capital",
    "capitales",
    "cura",
    "curas",
    "policía",
    "policías",
    "modelo",
    "modelos",
    "guía",
    "guías",
    "testigo",
    "testigos",
    "espía",
    "espías",
    "colega",
    "colegas",
    "artista",
    "artistas",
    "piloto",
    "pilotos",
    "joven",
    "jóvenes",
    "estudiante",
    "estudiantes",
    "cantante",
    "cantantes",
    "presidente",
    "presidentes",
    "gerente",
    "gerentes",
    "cliente",
    "clientes",
    "paciente",
    "pacientes",
    "docente",
    "docentes",
    "agente",
    "agentes",
    "detective",
    "detectives",
    "periodista",
    "periodistas",
    "deportista",
    "deportistas",
    "turista",
    "turistas",
    "dentista",
    "dentistas",
    "app",
    "apps",
    "web",
    "webs",
    "demo",
    "demos",
    "review",
    "reviews",
    "sauna",
    "saunas",
    "selfie",
    "selfies",
    "test",
    "tests",
    "software",
    "hardware",
    "marketing",
    "lunes",
    "martes",
    "miércoles",
    "jueves",
    "viernes",
    "sábado",
    "domingo",
    "estatus",
    "robot",
    "robots",
];

static EL_SINGULAR_EXCEPTIONS: &[&str] = &[
    "agua", "águila", "aula", "ala", "alma", "arma", "hambre", "hada", "hacha", "área", "ánima",
    "asa", "asta", "haba", "ánfora", "áncora", "álgebra", "alga", "alba", "acta", "actas",
];

/// Fixed locutions where a masculine noun legitimately follows `la`.
/// The noun is masculine on its own (`el par`), but the phrase is invariable:
/// `a la par`, `a la par que`.
static FEMININE_ARTICLE_LOCUTIONS: &[(&str, &str)] = &[("par", "a")];

fn is_fixed_feminine_locution(
    matched_tokens: &[Token],
    source: &[char],
    context: Option<(&[Token], &[Token])>,
) -> bool {
    let (Some(article), Some(noun)) = (matched_tokens.first(), matched_tokens.last()) else {
        return false;
    };
    if !article.get_ch(source).eq_str("la") {
        return false;
    }
    let Some((before, _)) = context else {
        return false;
    };
    let Some(previous_word) = before.iter().rev().find(|token| token.kind.is_word_like()) else {
        return false;
    };
    let previous_text = previous_word.get_ch(source).to_lower();
    let noun_text = noun.get_ch(source).to_lower();

    FEMININE_ARTICLE_LOCUTIONS
        .iter()
        .any(|(expected_noun, expected_previous)| {
            noun_text.eq_str(expected_noun) && previous_text.eq_str(expected_previous)
        })
}

/// Checks determiner gender/number against the noun's dictionary metadata.
pub struct SpanishDeterminerAgreement {
    expr: SequenceExpr,
}

impl Default for SpanishDeterminerAgreement {
    fn default() -> Self {
        Self {
            expr: SequenceExpr::word_set(ARTICLES).t_ws().then_any_word(),
        }
    }
}

impl ExprLinter for SpanishDeterminerAgreement {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint_with_context(
        &self,
        matched_tokens: &[Token],
        source: &[char],
        context: Option<(&[Token], &[Token])>,
    ) -> Option<Lint> {
        if is_fixed_feminine_locution(matched_tokens, source, context) {
            return None;
        }
        self.match_to_lint(matched_tokens, source)
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let article = matched_tokens.first()?;
        let noun = matched_tokens.last()?;

        let metadata = noun.kind.as_word()?.as_ref()?;
        metadata.noun?;
        if metadata.adjective.is_some() {
            return None;
        }
        let noun_text = noun.get_ch(source);
        if noun_text.first().is_some_and(|c| c.is_uppercase()) {
            return None;
        }
        if EL_SINGULAR_EXCEPTIONS
            .iter()
            .any(|word| noun_text.eq_str(word))
            || AMBIGUOUS_GENDER.iter().any(|word| noun_text.eq_str(word))
        {
            return None;
        }
        let gender = metadata.gender?;
        let number = metadata.grammatical_number?;

        let article_text = article.get_ch(source);
        let definite = article_text.eq_str("el")
            || article_text.eq_str("la")
            || article_text.eq_str("los")
            || article_text.eq_str("las");

        let expected = match (definite, gender, number) {
            (true, Gender::Masculine, GrammaticalNumber::Singular) => "el",
            (true, Gender::Feminine, GrammaticalNumber::Singular) => "la",
            (true, Gender::Masculine, GrammaticalNumber::Plural) => "los",
            (true, Gender::Feminine, GrammaticalNumber::Plural) => "las",
            (false, Gender::Masculine, GrammaticalNumber::Singular) => "un",
            (false, Gender::Feminine, GrammaticalNumber::Singular) => "una",
            (false, Gender::Masculine, GrammaticalNumber::Plural) => "unos",
            (false, Gender::Feminine, GrammaticalNumber::Plural) => "unas",
        };

        if article_text.eq_str(expected) {
            return None;
        }

        Some(Lint {
            span: article.span,
            lint_kind: LintKind::Agreement,
            suggestions: vec![Suggestion::replace_with_match_case(
                expected.chars().collect(),
                article_text,
            )],
            message: "El artículo debe concordar en género y número con el sustantivo.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Concuerda el artículo con el género y número del sustantivo."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishDeterminerAgreement;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_la_libro() {
        assert_suggestion_result(
            "La libro es bueno.",
            SpanishDeterminerAgreement::default(),
            "El libro es bueno.",
        );
    }

    #[test]
    fn corrects_el_casa() {
        assert_suggestion_result(
            "El casa es grande.",
            SpanishDeterminerAgreement::default(),
            "La casa es grande.",
        );
    }

    #[test]
    fn corrects_un_casa() {
        assert_suggestion_result(
            "Quiero un casa.",
            SpanishDeterminerAgreement::default(),
            "Quiero una casa.",
        );
    }

    #[test]
    fn corrects_una_libro() {
        assert_suggestion_result(
            "Quiero una libro.",
            SpanishDeterminerAgreement::default(),
            "Quiero un libro.",
        );
    }

    #[test]
    fn corrects_los_casas() {
        assert_suggestion_result(
            "Los casas son grandes.",
            SpanishDeterminerAgreement::default(),
            "Las casas son grandes.",
        );
    }

    #[test]
    fn corrects_las_libros() {
        assert_suggestion_result(
            "Las libros son buenos.",
            SpanishDeterminerAgreement::default(),
            "Los libros son buenos.",
        );
    }

    #[test]
    fn corrects_unos_casas() {
        assert_suggestion_result(
            "Unos casas grandes.",
            SpanishDeterminerAgreement::default(),
            "Unas casas grandes.",
        );
    }

    #[test]
    fn corrects_unas_libros() {
        assert_suggestion_result(
            "Unas libros buenos.",
            SpanishDeterminerAgreement::default(),
            "Unos libros buenos.",
        );
    }

    #[test]
    fn corrects_el_libros() {
        assert_suggestion_result(
            "El libros son buenos.",
            SpanishDeterminerAgreement::default(),
            "Los libros son buenos.",
        );
    }

    #[test]
    fn corrects_la_casas() {
        assert_suggestion_result(
            "La casas son grandes.",
            SpanishDeterminerAgreement::default(),
            "Las casas son grandes.",
        );
    }

    #[test]
    fn corrects_un_libros() {
        assert_suggestion_result(
            "Un libros nuevos.",
            SpanishDeterminerAgreement::default(),
            "Unos libros nuevos.",
        );
    }

    #[test]
    fn corrects_una_casas() {
        assert_suggestion_result(
            "Una casas grandes.",
            SpanishDeterminerAgreement::default(),
            "Unas casas grandes.",
        );
    }

    #[test]
    fn no_lint_for_el_libro() {
        assert_lint_count(
            "El libro es bueno.",
            SpanishDeterminerAgreement::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_la_casa() {
        assert_lint_count(
            "La casa es grande.",
            SpanishDeterminerAgreement::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_un_libro() {
        assert_lint_count("Quiero un libro.", SpanishDeterminerAgreement::default(), 0);
    }

    #[test]
    fn no_lint_for_una_casa() {
        assert_lint_count("Quiero una casa.", SpanishDeterminerAgreement::default(), 0);
    }

    #[test]
    fn no_lint_for_los_libros() {
        assert_lint_count(
            "Los libros son buenos.",
            SpanishDeterminerAgreement::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_las_casas() {
        assert_lint_count(
            "Las casas son grandes.",
            SpanishDeterminerAgreement::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_la_mano() {
        assert_lint_count(
            "La mano es pequeña.",
            SpanishDeterminerAgreement::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_el_problema() {
        assert_lint_count(
            "El problema es grave.",
            SpanishDeterminerAgreement::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_unknown_noun() {
        assert_lint_count("El xyzzy.", SpanishDeterminerAgreement::default(), 0);
    }

    #[test]
    fn no_lint_for_foreign_borrowing_app() {
        assert_lint_count("La app es buena.", SpanishDeterminerAgreement::default(), 0);
    }

    #[test]
    fn no_lint_for_ambiguous_day_number() {
        assert_lint_count(
            "El lunes no hay clase.",
            SpanishDeterminerAgreement::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_proper_noun() {
        assert_lint_count(
            "El CES 2012 fue importante.",
            SpanishDeterminerAgreement::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_adjective_used_as_noun() {
        assert_lint_count(
            "La catalana es una modalidad.",
            SpanishDeterminerAgreement::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_a_la_par() {
        assert_lint_count(
            "Corrí a la par del conejo.",
            SpanishDeterminerAgreement::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_a_la_par_que() {
        assert_lint_count(
            "A la par que estudiaba, trabajaba.",
            SpanishDeterminerAgreement::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_a_la_par_in_sentence() {
        assert_lint_count(
            "Iban a la par por la carretera.",
            SpanishDeterminerAgreement::default(),
            0,
        );
    }

    #[test]
    fn still_corrects_la_par_outside_locution() {
        assert_suggestion_result(
            "La par de zapatos es nueva.",
            SpanishDeterminerAgreement::default(),
            "El par de zapatos es nueva.",
        );
    }
}
