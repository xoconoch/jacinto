use super::super::expr_linter::Chunk;
use super::super::{ExprLinter, Lint, LintKind, Suggestion};
use crate::expr::{Expr, SequenceExpr};
use crate::{CharStringExt, Person, Token};

/// Flags `él` before a noun and `el` before a finite verb.
pub struct SpanishElAccent {
    expr: SequenceExpr,
}

impl Default for SpanishElAccent {
    fn default() -> Self {
        Self {
            expr: SequenceExpr::word_set(&["él", "el"]).t_ws().then_any_word(),
        }
    }
}

impl ExprLinter for SpanishElAccent {
    type Unit = Chunk;

    fn expr(&self) -> &dyn Expr {
        &self.expr
    }

    fn match_to_lint(&self, matched_tokens: &[Token], source: &[char]) -> Option<Lint> {
        let token = matched_tokens.first()?;
        let next = matched_tokens.last()?;
        let text = token.get_ch(source);
        let lower = text.to_lower();
        let lower = lower.as_ref();
        let metadata = next.kind.as_word()?.as_ref()?;

        // The following word may itself be an unaccented spelling
        // (`medico`, `tambien`). In that case the accent linter owns the
        // correction and `el` must stay an article.
        if super::common_accents::has_accent_suggestion(next.get_ch(source)) {
            return None;
        }

        let replacement = if lower.eq_str("él") {
            if metadata.noun.is_some() {
                let third_person_verb = metadata
                    .verb
                    .and_then(|verb| verb.spanish)
                    .and_then(|spanish| spanish.person)
                    == Some(Person::Third);
                if third_person_verb {
                    return None;
                }
                "el"
            } else {
                return None;
            }
        } else if lower.eq_str("el") {
            if metadata.noun.is_some() {
                return None;
            }
            if metadata.adjective.is_some() {
                return None;
            }
            let verb = metadata.verb?;
            let spanish = verb.spanish?;
            if spanish.non_finite.is_some() {
                return None;
            }
            "él"
        } else {
            return None;
        };

        Some(Lint {
            span: token.span,
            lint_kind: LintKind::Punctuation,
            suggestions: vec![Suggestion::replace_with_match_case(
                replacement.chars().collect(),
                text,
            )],
            message: "`Él` es pronombre; `el` es artículo.".to_owned(),
            ..Default::default()
        })
    }

    fn match_to_lint_with_context(
        &self,
        matched_tokens: &[Token],
        source: &[char],
        context: Option<(&[Token], &[Token])>,
    ) -> Option<Lint> {
        let first = matched_tokens.first()?;
        let next = matched_tokens.last()?;
        if first.get_ch(source).to_lower().as_ref().eq_str("el")
            && next
                .get_ch(source)
                .to_lower()
                .as_ref()
                .eq_any_ignore_ascii_case_str(&["habla"])
        {
            let follows_with_nominal = context
                .and_then(|(_, after)| after.iter().find(|token| !token.kind.is_whitespace()))
                .is_some_and(|token| token.kind.is_adjective() || token.kind.is_noun());
            if follows_with_nominal {
                return None;
            }
        }
        self.match_to_lint(matched_tokens, source)
    }

    fn description(&self) -> &'static str {
        "Distingue el pronombre `él` del artículo `el`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishElAccent;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_el_libro_accent() {
        assert_suggestion_result(
            "Él libro es nuevo.",
            SpanishElAccent::default(),
            "El libro es nuevo.",
        );
    }

    #[test]
    fn corrects_el_problema_accent() {
        assert_suggestion_result(
            "Él problema es grave.",
            SpanishElAccent::default(),
            "El problema es grave.",
        );
    }

    #[test]
    fn corrects_el_agua_accent() {
        assert_suggestion_result(
            "Él agua está fría.",
            SpanishElAccent::default(),
            "El agua está fría.",
        );
    }

    #[test]
    fn corrects_el_es() {
        assert_suggestion_result("El es médico.", SpanishElAccent::default(), "Él es médico.");
    }

    #[test]
    fn corrects_el_habla() {
        assert_suggestion_result(
            "El habla mucho.",
            SpanishElAccent::default(),
            "Él habla mucho.",
        );
    }

    #[test]
    fn corrects_el_viene() {
        assert_suggestion_result("El viene.", SpanishElAccent::default(), "Él viene.");
    }

    #[test]
    fn no_lint_for_el_libro() {
        assert_lint_count("El libro es nuevo.", SpanishElAccent::default(), 0);
    }

    #[test]
    fn no_lint_for_el_agua() {
        assert_lint_count("El agua está fría.", SpanishElAccent::default(), 0);
    }

    #[test]
    fn no_lint_for_el_problema() {
        assert_lint_count("El problema es grave.", SpanishElAccent::default(), 0);
    }

    #[test]
    fn no_lint_for_el_es() {
        assert_lint_count("Él es médico.", SpanishElAccent::default(), 0);
    }

    #[test]
    fn no_lint_for_el_habla() {
        assert_lint_count("Él habla mucho.", SpanishElAccent::default(), 0);
    }

    #[test]
    fn no_lint_for_infinitive() {
        assert_lint_count(
            "El hacer ejercicio es bueno.",
            SpanishElAccent::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_vino_noun() {
        assert_lint_count("El vino es bueno.", SpanishElAccent::default(), 0);
    }

    #[test]
    fn no_lint_for_ambiguous_vino() {
        assert_lint_count("Él vino ayer.", SpanishElAccent::default(), 0);
    }

    #[test]
    fn no_lint_for_other_pronoun() {
        assert_lint_count("Ella es médica.", SpanishElAccent::default(), 0);
    }

    #[test]
    fn no_lint_for_article_before_adjective_noun() {
        assert_lint_count(
            "El acelerado desarrollo preocupa.",
            SpanishElAccent::default(),
            0,
        );
    }

    #[test]
    fn no_lint_for_article_before_habla_noun() {
        assert_lint_count("El habla relajada es común.", SpanishElAccent::default(), 0);
    }

    #[test]
    fn no_lint_for_article_before_participle_noun() {
        assert_lint_count(
            "El encargado de la tienda llegó.",
            SpanishElAccent::default(),
            0,
        );
    }
}
