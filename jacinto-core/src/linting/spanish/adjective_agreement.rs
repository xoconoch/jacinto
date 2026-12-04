use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{Document, Gender, GrammaticalNumber, Token, TokenStringExt};

/// Checks gender/number agreement between a noun and a following adjective.
pub struct SpanishAdjectiveAgreement;

fn target_suffix(gender: Gender, number: GrammaticalNumber) -> &'static str {
    match (gender, number) {
        (Gender::Masculine, GrammaticalNumber::Singular) => "o",
        (Gender::Feminine, GrammaticalNumber::Singular) => "a",
        (Gender::Masculine, GrammaticalNumber::Plural) => "os",
        (Gender::Feminine, GrammaticalNumber::Plural) => "as",
    }
}

fn with_suffix(adjective: &[char], suffix: &str) -> Option<Vec<char>> {
    let text: String = adjective.iter().collect();

    let (stem, current_suffix) = if let Some(stem) = text.strip_suffix("os") {
        (stem, "os")
    } else if let Some(stem) = text.strip_suffix("as") {
        (stem, "as")
    } else if let Some(stem) = text.strip_suffix('o') {
        (stem, "o")
    } else if let Some(stem) = text.strip_suffix('a') {
        (stem, "a")
    } else {
        return None;
    };

    if current_suffix == suffix {
        return None;
    }

    Some(format!("{stem}{suffix}").chars().collect())
}

fn check_pair(noun: &Token, adjective: &Token, source: &[char]) -> Option<Lint> {
    let noun_meta = noun.kind.as_word()?.as_ref()?;
    let adjective_meta = adjective.kind.as_word()?.as_ref()?;

    if noun_meta.noun.is_none() || adjective_meta.adjective.is_none() {
        return None;
    }

    let (Some(noun_gender), Some(noun_number)) = (noun_meta.gender, noun_meta.grammatical_number)
    else {
        return None;
    };
    let (Some(adj_gender), Some(adj_number)) =
        (adjective_meta.gender, adjective_meta.grammatical_number)
    else {
        return None;
    };

    if noun_gender == adj_gender && noun_number == adj_number {
        return None;
    }

    let adjective_text = adjective.get_ch(source);
    let Some(replacement) = with_suffix(adjective_text, target_suffix(noun_gender, noun_number))
    else {
        return None;
    };

    Some(Lint {
        span: adjective.span,
        lint_kind: LintKind::Agreement,
        suggestions: vec![Suggestion::replace_with_match_case(
            replacement,
            adjective_text,
        )],
        message: "El adjetivo debe concordar en género y número con el sustantivo.".to_owned(),
        ..Default::default()
    })
}

impl Linter for SpanishAdjectiveAgreement {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for chunk in document.iter_chunks() {
            let words: Vec<Token> = chunk.iter_words().cloned().collect();

            for pair in words.windows(2) {
                if let Some(lint) = check_pair(&pair[0], &pair[1], source) {
                    lints.push(lint);
                }
                if let Some(lint) = check_pair(&pair[1], &pair[0], source) {
                    lints.push(lint);
                }
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Concuerda el adjetivo con el género y número del sustantivo."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishAdjectiveAgreement;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_casa_blanco() {
        assert_suggestion_result(
            "La casa blanco es grande.",
            SpanishAdjectiveAgreement,
            "La casa blanca es grande.",
        );
    }

    #[test]
    fn corrects_casa_blancos() {
        assert_suggestion_result(
            "La casa blancos es grande.",
            SpanishAdjectiveAgreement,
            "La casa blanca es grande.",
        );
    }

    #[test]
    fn corrects_casas_blanco() {
        assert_suggestion_result(
            "Las casas blanco son grandes.",
            SpanishAdjectiveAgreement,
            "Las casas blancas son grandes.",
        );
    }

    #[test]
    fn corrects_libro_blanca() {
        assert_suggestion_result(
            "El libro blanca es bueno.",
            SpanishAdjectiveAgreement,
            "El libro blanco es bueno.",
        );
    }

    #[test]
    fn corrects_libros_blancas() {
        assert_suggestion_result(
            "Los libros blancas son buenos.",
            SpanishAdjectiveAgreement,
            "Los libros blancos son buenos.",
        );
    }

    #[test]
    fn corrects_coche_nueva() {
        assert_suggestion_result(
            "El coche nueva es rápido.",
            SpanishAdjectiveAgreement,
            "El coche nuevo es rápido.",
        );
    }

    #[test]
    fn corrects_coches_nueva() {
        assert_suggestion_result(
            "Los coches nueva son rápidos.",
            SpanishAdjectiveAgreement,
            "Los coches nuevos son rápidos.",
        );
    }

    #[test]
    fn corrects_mesa_pequeno() {
        assert_suggestion_result(
            "La mesa pequeño es bonita.",
            SpanishAdjectiveAgreement,
            "La mesa pequeña es bonita.",
        );
    }

    #[test]
    fn corrects_mesas_pequeno() {
        assert_suggestion_result(
            "Las mesas pequeño son bonitas.",
            SpanishAdjectiveAgreement,
            "Las mesas pequeñas son bonitas.",
        );
    }

    #[test]
    fn corrects_problema_nueva() {
        assert_suggestion_result(
            "El problema nueva es grave.",
            SpanishAdjectiveAgreement,
            "El problema nuevo es grave.",
        );
    }

    #[test]
    fn no_lint_for_casa_blanca() {
        assert_lint_count("La casa blanca es grande.", SpanishAdjectiveAgreement, 0);
    }

    #[test]
    fn no_lint_for_libro_nuevo() {
        assert_lint_count("El libro nuevo es bueno.", SpanishAdjectiveAgreement, 0);
    }

    #[test]
    fn no_lint_for_casas_blancas() {
        assert_lint_count(
            "Las casas blancas son grandes.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_mano_pequena() {
        assert_lint_count("La mano pequeña es bonita.", SpanishAdjectiveAgreement, 0);
    }

    #[test]
    fn no_lint_for_adjective_before_noun() {
        assert_lint_count("La blanca casa es grande.", SpanishAdjectiveAgreement, 0);
    }

    #[test]
    fn corrects_prenominal_blanco() {
        assert_suggestion_result(
            "La blanco casa es grande.",
            SpanishAdjectiveAgreement,
            "La blanca casa es grande.",
        );
    }

    #[test]
    fn corrects_prenominal_pequeno() {
        assert_suggestion_result(
            "La pequeño mesa es bonita.",
            SpanishAdjectiveAgreement,
            "La pequeña mesa es bonita.",
        );
    }

    #[test]
    fn corrects_prenominal_nueva() {
        assert_suggestion_result(
            "Los nueva libros son buenos.",
            SpanishAdjectiveAgreement,
            "Los nuevos libros son buenos.",
        );
    }

    #[test]
    fn no_lint_for_unknown_adjective() {
        assert_lint_count(
            "La casa interesante es grande.",
            SpanishAdjectiveAgreement,
            0,
        );
    }

    #[test]
    fn no_lint_for_unknown_noun() {
        assert_lint_count("El xyz nuevo es bueno.", SpanishAdjectiveAgreement, 0);
    }
}
