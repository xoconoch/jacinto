use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::char_string::char_string;
use crate::expr::{Expr, ExprMap, SequenceExpr};
use crate::{CharString, CharStringExt, NonFiniteVerbForm, Token, TokenStringExt};

/// Words that turn `el` into an article even though they are not nouns.
///
/// `del que` and `al cual` are perfectly standard relative phrases.
const RELATIVE_WORDS: &[&str] = &["que", "cual", "cuales"];

/// The two readings of `a el` / `de el`.
struct Contraction {
    /// `al` or `del`.
    contracted: CharString,
    /// Message shown when `el` reads as an article.
    contraction_message: &'static str,
    /// Message shown when `el` reads as the pronoun `él`.
    pronoun_message: &'static str,
}

/// Contracts `a el` to `al` and `de el` to `del` when `el` is an article.
///
/// When `el` is the pronoun `él` (`Eres hermano de el`), the contraction
/// would be ungrammatical, so the linter suggests the accented form instead.
pub struct SpanishContractions {
    expr: ExprMap<Contraction>,
}

impl Default for SpanishContractions {
    fn default() -> Self {
        let mut map = ExprMap::default();

        map.insert(
            SequenceExpr::aco("a").t_ws().t_aco("el"),
            Contraction {
                contracted: char_string!("al"),
                contraction_message: "Contrae `a` + `el` en `al`.",
                pronoun_message: "Aquí `el` es pronombre personal: escribe `a él`.",
            },
        );
        map.insert(
            SequenceExpr::aco("de").t_ws().t_aco("el"),
            Contraction {
                contracted: char_string!("del"),
                contraction_message: "Contrae `de` + `el` en `del`.",
                pronoun_message: "Aquí `el` es pronombre personal: escribe `de él`.",
            },
        );

        Self { expr: map }
    }
}

/// Checks whether the word after `el` starts a noun phrase, which makes `el`
/// an article and allows the contraction.
///
/// At the end of a chunk, before punctuation, or before a finite verb,
/// adverb, conjunction or preposition, `el` can only be the pronoun `él`.
fn el_is_article(context: Option<(&[Token], &[Token])>, source: &[char]) -> bool {
    let Some((_, after)) = context else {
        // Without context assume the common reading, which is the article.
        return true;
    };

    let Some(next) = after.iter().find(|token| !token.kind.is_whitespace()) else {
        return false;
    };

    if !next.kind.is_word_like() {
        return false;
    }

    if next
        .get_ch(source)
        .eq_any_ignore_ascii_case_str(RELATIVE_WORDS)
    {
        return true;
    }

    let Some(metadata) = next.kind.as_word().and_then(|word| word.as_ref()) else {
        // Unknown words are usually names or misspelled nouns.
        return true;
    };

    if metadata.noun.is_some()
        || metadata.adjective.is_some()
        || metadata.determiner.is_some()
        || metadata.pronoun.is_some()
    {
        return true;
    }

    if let Some(verb) = &metadata.verb {
        // An infinitive after the article is a nominalized verb: `al hacer`.
        return verb.spanish.as_ref().and_then(|spanish| spanish.non_finite)
            == Some(NonFiniteVerbForm::Infinitive);
    }

    !(metadata.adverb.is_some() || metadata.conjunction.is_some() || metadata.preposition)
}

impl ExprLinter for SpanishContractions {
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
        let contraction = self.expr.lookup(0, matched_tokens, source)?;
        let span = matched_tokens.span()?;
        let first = matched_tokens.first()?;
        let last = matched_tokens.last()?;

        let (replacement, message) = if el_is_article(context, source) {
            (
                contraction.contracted.to_vec(),
                contraction.contraction_message,
            )
        } else {
            // Keep the original preposition, whitespace and casing; only add the
            // accent to the pronoun. `replace_with_match_case` below copies the
            // casing of the matched span, so `él` may be built lowercase.
            let mut replacement: Vec<char> = source[first.span.start..first.span.end].to_vec();
            replacement.extend(source[first.span.end..last.span.start].iter().copied());
            replacement.extend("él".chars());
            (replacement, contraction.pronoun_message)
        };

        Some(Lint {
            span,
            lint_kind: LintKind::WordChoice,
            suggestions: vec![Suggestion::replace_with_match_case(
                replacement,
                span.get_content(source),
            )],
            message: message.to_owned(),
            ..Default::default()
        })
    }

    fn description(&self) -> &'static str {
        "Contrae `a el` en `al` y `de el` en `del`; escribe `a él`/`de él` cuando es pronombre."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishContractions;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn contracts_a_el() {
        assert_suggestion_result(
            "Voy a el mercado.",
            SpanishContractions::default(),
            "Voy al mercado.",
        );
    }

    #[test]
    fn contracts_de_el() {
        assert_suggestion_result(
            "Vengo de el trabajo.",
            SpanishContractions::default(),
            "Vengo del trabajo.",
        );
    }

    #[test]
    fn contracts_capitalized() {
        assert_suggestion_result(
            "A el le gusta.",
            SpanishContractions::default(),
            "Al le gusta.",
        );
    }

    #[test]
    fn contracts_across_line() {
        assert_suggestion_result(
            "Voy a\nel mercado.",
            SpanishContractions::default(),
            "Voy al mercado.",
        );
    }

    #[test]
    fn contracts_before_relative_que() {
        assert_suggestion_result(
            "Hablo de el que vino.",
            SpanishContractions::default(),
            "Hablo del que vino.",
        );
    }

    #[test]
    fn contracts_before_relative_cual() {
        assert_suggestion_result(
            "Se refiere a el cual llegó antes.",
            SpanishContractions::default(),
            "Se refiere al cual llegó antes.",
        );
    }

    #[test]
    fn contracts_before_nominalized_infinitive() {
        assert_suggestion_result(
            "Se dedica a el hacer ejercicio.",
            SpanishContractions::default(),
            "Se dedica al hacer ejercicio.",
        );
    }

    #[test]
    fn accents_pronoun_at_end() {
        assert_suggestion_result(
            "Eres hermano de el.",
            SpanishContractions::default(),
            "Eres hermano de él.",
        );
    }

    #[test]
    fn accents_pronoun_without_punctuation() {
        assert_suggestion_result(
            "Eres hermano de el",
            SpanishContractions::default(),
            "Eres hermano de él",
        );
    }

    #[test]
    fn accents_pronoun_before_punctuation() {
        assert_suggestion_result(
            "El precio de el.",
            SpanishContractions::default(),
            "El precio de él.",
        );
    }

    #[test]
    fn accents_pronoun_before_comma() {
        assert_suggestion_result(
            "Habló de el, y se fue.",
            SpanishContractions::default(),
            "Habló de él, y se fue.",
        );
    }

    #[test]
    fn accents_pronoun_before_finite_verb() {
        assert_suggestion_result(
            "Todo depende de el ahora.",
            SpanishContractions::default(),
            "Todo depende de él ahora.",
        );
    }

    #[test]
    fn accents_pronoun_before_conjunction() {
        assert_suggestion_result(
            "Habló de el y de ella.",
            SpanishContractions::default(),
            "Habló de él y de ella.",
        );
    }

    #[test]
    fn accents_pronoun_before_gerund() {
        assert_suggestion_result(
            "Se acordó de el hablando de ti.",
            SpanishContractions::default(),
            "Se acordó de él hablando de ti.",
        );
    }

    #[test]
    fn accents_a_el_pronoun() {
        assert_suggestion_result(
            "Quiero a el.",
            SpanishContractions::default(),
            "Quiero a él.",
        );
    }

    #[test]
    fn accents_capitalized_pronoun() {
        assert_suggestion_result(
            "De el depende todo.",
            SpanishContractions::default(),
            "De él depende todo.",
        );
    }

    #[test]
    fn no_lint_when_already_contracted() {
        assert_lint_count("Voy al mercado.", SpanishContractions::default(), 0);
    }

    #[test]
    fn no_lint_for_de_la() {
        assert_lint_count("Vengo de la casa.", SpanishContractions::default(), 0);
    }

    #[test]
    fn no_lint_for_a_la() {
        assert_lint_count("Voy a la casa.", SpanishContractions::default(), 0);
    }

    #[test]
    fn no_lint_for_accented_pronoun() {
        assert_lint_count("Quiero a él.", SpanishContractions::default(), 0);
    }

    #[test]
    fn no_lint_for_de_el_pronoun() {
        assert_lint_count("Eres hermano de él.", SpanishContractions::default(), 0);
    }

    #[test]
    fn no_lint_for_de_ella() {
        assert_lint_count("Vengo de ella.", SpanishContractions::default(), 0);
    }

    #[test]
    fn no_lint_for_de_ellos() {
        assert_lint_count("Hablo de ellos.", SpanishContractions::default(), 0);
    }

    #[test]
    fn no_lint_for_a_ellas() {
        assert_lint_count("Veo a ellas.", SpanishContractions::default(), 0);
    }

    #[test]
    fn no_lint_for_de_esto() {
        assert_lint_count("Hablo de esto.", SpanishContractions::default(), 0);
    }

    #[test]
    fn no_lint_for_de_eso() {
        assert_lint_count("Hablo de eso.", SpanishContractions::default(), 0);
    }

    #[test]
    fn no_lint_for_de_aquel() {
        assert_lint_count("Hablo de aquel.", SpanishContractions::default(), 0);
    }

    #[test]
    fn no_lint_for_a_este() {
        assert_lint_count("Veo a este.", SpanishContractions::default(), 0);
    }

    #[test]
    fn no_lint_for_de_el_with_punctuation() {
        assert_lint_count("Hablo de, el.", SpanishContractions::default(), 0);
    }

    #[test]
    fn no_lint_for_a_el_with_punctuation() {
        assert_lint_count("Voy a, el.", SpanishContractions::default(), 0);
    }
}
