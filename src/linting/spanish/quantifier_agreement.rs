use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::expr::{Expr, SequenceExpr};
use crate::pos::brill::UPOS;
use crate::{Gender, GrammaticalNumber, Token};

static QUANTIFIERS: &[&str] = &[
    "mucho",
    "mucha",
    "muchos",
    "muchas",
    "poco",
    "poca",
    "pocos",
    "pocas",
    "todo",
    "toda",
    "todos",
    "todas",
    "doscientos",
    "doscientas",
    "trescientos",
    "trescientas",
    "cuatrocientos",
    "cuatrocientas",
    "quinientos",
    "quinientas",
    "seiscientos",
    "seiscientas",
    "setecientos",
    "setecientas",
    "ochocientos",
    "ochocientas",
    "novecientos",
    "novecientas",
];

fn target_suffix(gender: Gender, number: GrammaticalNumber) -> &'static str {
    match (gender, number) {
        (Gender::Masculine, GrammaticalNumber::Singular) => "o",
        (Gender::Feminine, GrammaticalNumber::Singular) => "a",
        (Gender::Masculine, GrammaticalNumber::Plural) => "os",
        (Gender::Feminine, GrammaticalNumber::Plural) => "as",
    }
}

fn with_suffix(word: &[char], suffix: &str) -> Option<Vec<char>> {
    let text: String = word.iter().collect();
    let (stem, current) = text
        .strip_suffix("os")
        .map(|stem| (stem, "os"))
        .or_else(|| text.strip_suffix("as").map(|stem| (stem, "as")))
        .or_else(|| text.strip_suffix('o').map(|stem| (stem, "o")))
        .or_else(|| text.strip_suffix('a').map(|stem| (stem, "a")))?;

    if current == suffix {
        return None;
    }

    Some(format!("{stem}{suffix}").chars().collect())
}

/// Checks quantifier gender/number against the following noun.
pub struct SpanishQuantifierAgreement {
    expr: SequenceExpr,
}

impl Default for SpanishQuantifierAgreement {
    fn default() -> Self {
        Self {
            expr: SequenceExpr::word_set(QUANTIFIERS).t_ws().then_any_word(),
        }
    }
}

impl ExprLinter for SpanishQuantifierAgreement {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let quantifier = matched_tokens.first()?;
        let noun = matched_tokens.last()?;

        // Words like `carga` are both a noun and a verb. Trust the POS tagger
        // when it identifies the following word as a verb, so adverbial uses
        // (`poco a poco carga…`) are not treated as quantifier + noun.
        if noun.kind.is_upos(UPOS::VERB) || noun.kind.is_upos(UPOS::AUX) {
            return None;
        }

        let metadata = noun.kind.as_word()?.as_ref()?;
        metadata.noun?;
        let (Some(gender), Some(number)) = (metadata.gender, metadata.grammatical_number) else {
            return None;
        };

        let text = quantifier.get_ch(source);
        let replacement = with_suffix(text, target_suffix(gender, number))?;

        Some(Lint {
            span: quantifier.span,
            lint_kind: LintKind::Agreement,
            suggestions: vec![Suggestion::replace_with_match_case(replacement, text)],
            message: "El cuantificador debe concordar con el sustantivo.".to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Concuerda cuantificadores como `mucho`, `poco` y `todo` con el sustantivo."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishQuantifierAgreement;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_mucho_gente() {
        assert_suggestion_result(
            "Mucho gente vino.",
            SpanishQuantifierAgreement::default(),
            "Mucha gente vino.",
        );
    }

    #[test]
    fn corrects_poco_personas() {
        assert_suggestion_result(
            "Poco personas.",
            SpanishQuantifierAgreement::default(),
            "Pocas personas.",
        );
    }

    #[test]
    fn corrects_todo_casa() {
        assert_suggestion_result(
            "Todo casa es grande.",
            SpanishQuantifierAgreement::default(),
            "Toda casa es grande.",
        );
    }

    #[test]
    fn corrects_todos_casa() {
        assert_suggestion_result(
            "Todos casa son grandes.",
            SpanishQuantifierAgreement::default(),
            "Toda casa son grandes.",
        );
    }

    #[test]
    fn corrects_muchos_casa() {
        assert_suggestion_result(
            "Muchos casa.",
            SpanishQuantifierAgreement::default(),
            "Mucha casa.",
        );
    }

    #[test]
    fn corrects_muchas_libro() {
        assert_suggestion_result(
            "Muchas libro.",
            SpanishQuantifierAgreement::default(),
            "Mucho libro.",
        );
    }

    #[test]
    fn corrects_toda_libros() {
        assert_suggestion_result(
            "Toda libros.",
            SpanishQuantifierAgreement::default(),
            "Todos libros.",
        );
    }

    #[test]
    fn no_lint_for_varios_libros() {
        assert_lint_count("Varios libros.", SpanishQuantifierAgreement::default(), 0);
    }

    #[test]
    fn no_lint_for_mucha_gente() {
        assert_lint_count(
            "Mucha gente vino.",
            SpanishQuantifierAgreement::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_pocas_personas() {
        assert_lint_count("Pocas personas.", SpanishQuantifierAgreement::default(), 0);
    }

    #[test]
    fn no_lint_for_todos_libros() {
        assert_lint_count(
            "Todos los libros.",
            SpanishQuantifierAgreement::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_adverb_mucho() {
        assert_lint_count("Trabaja mucho.", SpanishQuantifierAgreement::default(), 0);
    }

    #[test]
    fn no_lint_for_poco_a_poco_with_verb() {
        assert_lint_count(
            "Un cable que poco a poco carga el dispositivo.",
            SpanishQuantifierAgreement::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_todo_before_verb_carga() {
        assert_lint_count(
            "Todo carga el dispositivo.",
            SpanishQuantifierAgreement::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_poco_before_verb_suma() {
        assert_lint_count("Poco suma.", SpanishQuantifierAgreement::default(), 0);
    }

    #[test]
    fn still_corrects_mucha_trabajo_as_noun() {
        assert_suggestion_result(
            "Mucha trabajo hoy.",
            SpanishQuantifierAgreement::default(),
            "Mucho trabajo hoy.",
        );
    }

    #[test]
    fn no_lint_for_mucho_mejor() {
        assert_lint_count("Es mucho mejor.", SpanishQuantifierAgreement::default(), 0);
    }

    #[test]
    fn no_lint_for_unknown_noun() {
        assert_lint_count("Mucho xyzzy.", SpanishQuantifierAgreement::default(), 0);
    }

    #[test]
    fn corrects_doscientos_personas() {
        assert_suggestion_result(
            "Doscientos personas vinieron.",
            SpanishQuantifierAgreement::default(),
            "Doscientas personas vinieron.",
        );
    }

    #[test]
    fn corrects_quinientos_casas() {
        assert_suggestion_result(
            "Quinientos casas.",
            SpanishQuantifierAgreement::default(),
            "Quinientas casas.",
        );
    }

    #[test]
    fn no_lint_for_doscientas_personas() {
        assert_lint_count(
            "Doscientas personas.",
            SpanishQuantifierAgreement::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_doscientos_libros() {
        assert_lint_count(
            "Doscientos libros.",
            SpanishQuantifierAgreement::default(),
            0,
        );
    }
}
