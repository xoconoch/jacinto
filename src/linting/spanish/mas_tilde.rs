use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{CharStringExt, Document, Token, TokenKind, TokenStringExt};

/// Words that, after `mas`, show that the intended word is `más`.
static COMPARATIVE_FOLLOWERS: &[&str] = &[
    "que",
    "de",
    "bien",
    "allá",
    "alla",
    "tarde",
    "temprano",
    "antes",
    "después",
    "despues",
    "lejos",
    "cerca",
    "alto",
    "bajo",
    "grande",
    "pequeño",
    "pequeno",
    "rápido",
    "rapido",
    "lento",
    "difícil",
    "dificil",
    "fácil",
    "facil",
    "importante",
    "interesante",
    "común",
    "comun",
    "frecuente",
    "probable",
    "posible",
    "seguro",
    "claro",
    "oscuro",
    "caro",
    "barato",
    "bueno",
    "malo",
    "nuevo",
    "viejo",
    "joven",
    "feliz",
    "triste",
    "contento",
    "enfadado",
    "cansado",
    "ocupado",
    "libre",
    "abierto",
    "cerrado",
    "limpio",
    "sucio",
    "fuerte",
    "débil",
    "debil",
];

/// Words that show `mas` is the literary conjunction "but".
static CONJUNCTION_FOLLOWERS: &[&str] = &[
    "no", "nunca", "nadie", "nada", "tampoco", "solo", "sólo", "sino", "aunque", "cuando",
    "mientras", "si", "como", "porque", "pues", "ya", "bien",
];

fn word_is(token: &Token, source: &[char], word: &str) -> bool {
    token.get_ch(source).eq_str(word)
}

fn is_word(token: &Token) -> bool {
    matches!(token.kind, TokenKind::Word(_))
}

fn metadata(token: &Token) -> Option<&crate::DictWordMetadata> {
    token.kind.as_word()?.as_ref()
}

fn is_verb(token: &Token) -> bool {
    metadata(token).is_some_and(|meta| meta.verb.is_some())
}

fn is_pronoun(token: &Token) -> bool {
    metadata(token).is_some_and(|meta| meta.pronoun.is_some())
}

fn is_conjunction(token: &Token) -> bool {
    metadata(token).is_some_and(|meta| meta.conjunction.is_some())
}

fn is_preposition(token: &Token) -> bool {
    metadata(token).is_some_and(|meta| meta.preposition)
}

fn is_comparative_follower(token: &Token, source: &[char]) -> bool {
    if token
        .get_ch(source)
        .eq_any_ignore_ascii_case_str(COMPARATIVE_FOLLOWERS)
    {
        return true;
    }

    matches!(token.kind, TokenKind::Number(_))
        || metadata(token).is_some_and(|meta| {
            meta.adjective.is_some()
                || meta.adverb.is_some()
                || meta.noun.is_some()
                || meta.determiner.is_some()
        })
}

fn preceded_by_comma(source: &[char], words: &[&Token], index: usize) -> bool {
    if index == 0 {
        return false;
    }
    source[words[index - 1].span.end..words[index].span.start]
        .iter()
        .any(|c| matches!(c, ',' | ';'))
}

/// Distinguishes the comparative `más` from the literary conjunction `mas`.
pub struct SpanishMasTilde;

impl SpanishMasTilde {
    fn mas_should_be_accented(words: &[&Token], index: usize, source: &[char]) -> bool {
        let Some(next) = words.get(index + 1) else {
            return false;
        };

        // Strong comparative frames.
        if next.get_ch(source).eq_any_ignore_ascii_case_str(&[
            "que", "de", "bien", "allá", "alla", "tarde", "temprano", "antes", "después",
            "despues", "lejos", "cerca",
        ]) {
            return true;
        }

        if word_is(next, source, "o")
            && words
                .get(index + 2)
                .is_some_and(|word| word_is(word, source, "menos"))
        {
            return true;
        }

        if next
            .get_ch(source)
            .eq_any_ignore_ascii_case_str(CONJUNCTION_FOLLOWERS)
        {
            return false;
        }

        if is_verb(next) || is_pronoun(next) || is_conjunction(next) || is_preposition(next) {
            return false;
        }

        // A comma before `mas` makes the literary conjunction reading much
        // more likely, so only the strong frames above are safe there.
        if preceded_by_comma(source, words, index) {
            return false;
        }

        is_comparative_follower(next, source)
    }
}

impl Linter for SpanishMasTilde {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|token| is_word(token)).collect();

            for (index, word) in words.iter().enumerate() {
                let text = word.get_ch(source);
                if !text.eq_str("mas") || !Self::mas_should_be_accented(&words, index, source) {
                    continue;
                }

                lints.push(Lint {
                    span: word.span,
                    lint_kind: LintKind::Punctuation,
                    suggestions: vec![Suggestion::replace_with_match_case(
                        "más".chars().collect(),
                        text,
                    )],
                    message: "El comparativo `más` lleva tilde; `mas` significa «pero».".to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Distingue el comparativo `más` de la conjunción literaria `mas`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishMasTilde;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_mas_cafe() {
        assert_suggestion_result("Quiero mas café.", SpanishMasTilde, "Quiero más café.");
    }

    #[test]
    fn corrects_mas_grande() {
        assert_suggestion_result("Es mas grande.", SpanishMasTilde, "Es más grande.");
    }

    #[test]
    fn corrects_mas_que() {
        assert_suggestion_result(
            "Es mas que suficiente.",
            SpanishMasTilde,
            "Es más que suficiente.",
        );
    }

    #[test]
    fn corrects_mas_de() {
        assert_suggestion_result("Hay mas de diez.", SpanishMasTilde, "Hay más de diez.");
    }

    #[test]
    fn corrects_mas_o_menos() {
        assert_suggestion_result(
            "Son mas o menos iguales.",
            SpanishMasTilde,
            "Son más o menos iguales.",
        );
    }

    #[test]
    fn corrects_mas_bien() {
        assert_suggestion_result("Es mas bien alto.", SpanishMasTilde, "Es más bien alto.");
    }

    #[test]
    fn corrects_mas_alla() {
        assert_suggestion_result("Ve mas allá.", SpanishMasTilde, "Ve más allá.");
    }

    #[test]
    fn corrects_mas_tarde() {
        assert_suggestion_result("Llega mas tarde.", SpanishMasTilde, "Llega más tarde.");
    }

    #[test]
    fn corrects_mas_dinero() {
        assert_suggestion_result(
            "Necesito mas dinero.",
            SpanishMasTilde,
            "Necesito más dinero.",
        );
    }

    #[test]
    fn corrects_mas_diez() {
        assert_suggestion_result("Tengo mas de diez.", SpanishMasTilde, "Tengo más de diez.");
    }

    #[test]
    fn corrects_sentence_initial_mas() {
        assert_suggestion_result(
            "Mas café, por favor.",
            SpanishMasTilde,
            "Más café, por favor.",
        );
    }

    #[test]
    fn corrects_uppercase() {
        assert_suggestion_result("Quiero MAS café.", SpanishMasTilde, "Quiero MÁS café.");
    }

    #[test]
    fn no_lint_for_mas_no() {
        assert_lint_count("Lo intentó, mas no pudo.", SpanishMasTilde, 0);
    }

    #[test]
    fn no_lint_for_mas_nunca() {
        assert_lint_count("Lo intentó, mas nunca lo logró.", SpanishMasTilde, 0);
    }

    #[test]
    fn no_lint_for_mas_sin_embargo() {
        assert_lint_count("Lo intentó, mas sin embargo falló.", SpanishMasTilde, 0);
    }

    #[test]
    fn no_lint_for_mas_after_comma() {
        assert_lint_count("No lo hizo, mas lo intentó.", SpanishMasTilde, 0);
    }

    #[test]
    fn no_lint_for_accented_mas() {
        assert_lint_count("Quiero más café.", SpanishMasTilde, 0);
    }

    #[test]
    fn no_lint_for_mas_verb() {
        assert_lint_count("Lo intentó, mas llegó tarde.", SpanishMasTilde, 0);
    }

    #[test]
    fn no_lint_for_mas_pronoun() {
        assert_lint_count("No fue Juan, mas él lo intentó.", SpanishMasTilde, 0);
    }

    #[test]
    fn no_lint_for_other_words() {
        assert_lint_count("La casa es grande.", SpanishMasTilde, 0);
    }
}
