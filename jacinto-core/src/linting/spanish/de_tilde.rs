use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{CharStringExt, Document, Token, TokenKind, TokenStringExt};

/// Verbs and expressions that introduce a subjunctive clause.
static SUBJUNCTIVE_TRIGGERS: &[&str] = &[
    "espero",
    "esperas",
    "espera",
    "esperamos",
    "esperan",
    "esperaba",
    "esperábamos",
    "esperaron",
    "quiero",
    "quieres",
    "quiere",
    "queremos",
    "quieren",
    "quería",
    "queríamos",
    "querían",
    "deseo",
    "deseas",
    "desea",
    "deseamos",
    "desean",
    "ojalá",
    "prefiero",
    "prefieres",
    "prefiere",
    "preferimos",
    "prefieren",
    "pido",
    "pides",
    "pide",
    "pedimos",
    "piden",
    "ruego",
    "ruegas",
    "ruega",
    "rogamos",
    "necesito",
    "necesitas",
    "necesita",
    "necesitamos",
    "necesitan",
    "sugiero",
    "sugiere",
    "recomiendo",
    "recomienda",
    "importante",
    "necesario",
    "posible",
    "mejor",
    "conviene",
    "hace",
    "falta",
    "para",
    "aunque",
    "cuando",
    "mientras",
    "sin",
    "antes",
    "después",
    "a",
];

/// Words that can introduce a subjunctive clause directly before `de`.
static DIRECT_TRIGGERS: &[&str] = &["ojalá", "quizás", "quizá", "acaso"];

static CLITICS: &[&str] = &[
    "me", "te", "le", "nos", "os", "les", "se", "lo", "la", "los", "las",
];

/// Deterimers and pronouns that can start the object of `dé`.
static OBJECT_STARTERS: &[&str] = &[
    "el", "la", "los", "las", "un", "una", "unos", "unas", "lo", "algo", "nada", "esto", "eso",
    "aquello", "este", "esta", "estos", "estas", "ese", "esa", "esos", "esas", "aquel", "aquella",
    "aquellos", "aquellas", "mi", "mis", "tu", "tus", "su", "sus", "nuestro", "nuestra",
    "nuestros", "nuestras", "vuestro", "vuestra", "vuestros", "vuestras", "me", "te", "le", "nos",
    "os", "les", "se",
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

fn is_nominal(token: &Token) -> bool {
    metadata(token).is_some_and(|meta| {
        meta.noun.is_some() || meta.pronoun.is_some() || meta.determiner.is_some()
    })
}

fn is_verb(token: &Token) -> bool {
    metadata(token).is_some_and(|meta| meta.verb.is_some())
}

fn is_adj_or_adv(token: &Token) -> bool {
    metadata(token).is_some_and(|meta| meta.adjective.is_some() || meta.adverb.is_some())
}

fn is_preposition(token: &Token) -> bool {
    metadata(token).is_some_and(|meta| meta.preposition)
}

fn is_object_starter(token: &Token, source: &[char]) -> bool {
    token
        .get_ch(source)
        .eq_any_ignore_ascii_case_str(OBJECT_STARTERS)
        || is_nominal(token)
}

fn has_comma_between(source: &[char], left: &Token, right: &Token) -> bool {
    source[left.span.end..right.span.start]
        .iter()
        .any(|c| matches!(c, ',' | ';'))
}

fn trigger_before(words: &[&Token], before: usize, source: &[char]) -> bool {
    if before == 0 {
        return false;
    }

    let previous = words[before - 1];
    if previous
        .get_ch(source)
        .eq_any_ignore_ascii_case_str(SUBJUNCTIVE_TRIGGERS)
    {
        return true;
    }

    if before >= 2 {
        let previous_two = words[before - 2];
        if previous_two.get_ch(source).eq_str("hace") && previous.get_ch(source).eq_str("falta") {
            return true;
        }
        if previous_two.get_ch(source).eq_str("es")
            && previous.get_ch(source).eq_any_ignore_ascii_case_str(&[
                "importante",
                "necesario",
                "posible",
                "mejor",
            ])
        {
            return true;
        }
    }

    false
}

/// Distinguishes the verb `dé` from the preposition `de`.
pub struct SpanishDeTilde;

impl SpanishDeTilde {
    fn subjunctive_de(words: &[&Token], index: usize, source: &[char]) -> bool {
        let mut cursor = index;

        // Skip clitics between a `que` and the verb: "que me lo dé".
        while cursor > 0
            && words[cursor - 1]
                .get_ch(source)
                .eq_any_ignore_ascii_case_str(CLITICS)
        {
            cursor -= 1;
        }

        if cursor == 0 {
            return false;
        }

        let before = words[cursor - 1];
        if !before.get_ch(source).eq_str("que") {
            return false;
        }

        // "Que me dé..." at the start of a sentence is an imperative wish.
        cursor == 1 || trigger_before(words, cursor - 1, source)
    }

    fn object_follows(words: &[&Token], index: usize, source: &[char]) -> bool {
        words
            .get(index + 1)
            .is_some_and(|next| is_object_starter(next, source))
    }

    fn de_should_be_accented(words: &[&Token], index: usize, source: &[char]) -> bool {
        if Self::subjunctive_de(words, index, source) {
            return true;
        }

        if index > 0 {
            let previous = words[index - 1];
            if previous.get_ch(source).eq_str("que") && trigger_before(words, index - 1, source) {
                return true;
            }
            if previous
                .get_ch(source)
                .eq_any_ignore_ascii_case_str(DIRECT_TRIGGERS)
                && Self::object_follows(words, index, source)
            {
                return true;
            }
        }

        false
    }

    fn accented_should_be_plain(words: &[&Token], index: usize, source: &[char]) -> bool {
        let Some(next) = words.get(index + 1) else {
            return false;
        };

        // Fixed adverbial locutions that are frequently written with an
        // unnecessary accent.
        if next.get_ch(source).eq_any_ignore_ascii_case_str(&[
            "acuerdo", "repente", "nuevo", "hecho", "verdad", "memoria", "moda", "pronto",
            "frente", "lado", "manera", "modo", "forma",
        ]) {
            return true;
        }
        if next.get_ch(source).eq_str("vez")
            && words.get(index + 2).is_some_and(|word| {
                word.get_ch(source).eq_str("en")
                    && words
                        .get(index + 3)
                        .is_some_and(|word| word.get_ch(source).eq_str("cuando"))
            })
        {
            return true;
        }

        if index == 0 {
            return is_adj_or_adv(next) || is_preposition(next);
        }

        let previous = words[index - 1];
        let previous_text = previous.get_ch(source);
        if previous_text.eq_str("que") || previous_text.eq_any_ignore_ascii_case_str(CLITICS) {
            return false;
        }
        if previous_text.eq_str("no") {
            return false;
        }
        if has_comma_between(source, previous, words[index]) {
            return false;
        }

        // "Se dé cuenta" and "dé que hablar" are verbal, not prepositional.
        if next.get_ch(source).eq_str("que") {
            return false;
        }

        if !Self::object_follows(words, index, source)
            && !is_adj_or_adv(next)
            && !is_preposition(next)
        {
            return false;
        }

        is_verb(previous)
            || is_nominal(previous)
            || is_adj_or_adv(previous)
            || is_preposition(previous)
    }
}

impl Linter for SpanishDeTilde {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|token| is_word(token)).collect();

            for (index, word) in words.iter().enumerate() {
                let text = word.get_ch(source);

                if text.eq_str("de") && Self::de_should_be_accented(&words, index, source) {
                    let (span, replacement) = match words.get(index + 1) {
                        Some(next) if next.get_ch(source).eq_str("el") => {
                            let span = crate::Span::new(word.span.start, next.span.end);
                            let between: String =
                                source[word.span.end..next.span.start].iter().collect();
                            (span, format!("dé{between}el"))
                        }
                        _ => (word.span, "dé".to_owned()),
                    };

                    lints.push(Lint {
                        span,
                        lint_kind: LintKind::Punctuation,
                        suggestions: vec![Suggestion::replace_with_match_case(
                            replacement.chars().collect(),
                            &source[span.start..span.end],
                        )],
                        message: "El verbo `dar` se escribe `dé` con tilde.".to_owned(),
                        priority: 100,
                    });
                } else if text.eq_str("dé") && Self::accented_should_be_plain(&words, index, source)
                {
                    lints.push(Lint {
                        span: word.span,
                        lint_kind: LintKind::Punctuation,
                        suggestions: vec![Suggestion::replace_with_match_case(
                            "de".chars().collect(),
                            text,
                        )],
                        message: "La preposición `de` no lleva tilde.".to_owned(),
                        priority: 100,
                    });
                }
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Distingue el verbo `dé` de la preposición `de`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishDeTilde;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_que_me_de() {
        assert_suggestion_result(
            "Espero que me de el libro.",
            SpanishDeTilde,
            "Espero que me dé el libro.",
        );
    }

    #[test]
    fn corrects_que_de_una_respuesta() {
        assert_suggestion_result(
            "Quiero que de una respuesta.",
            SpanishDeTilde,
            "Quiero que dé una respuesta.",
        );
    }

    #[test]
    fn corrects_para_que_de_tiempo() {
        assert_suggestion_result(
            "Para que de tiempo, sal ahora.",
            SpanishDeTilde,
            "Para que dé tiempo, sal ahora.",
        );
    }

    #[test]
    fn corrects_ojala_de() {
        assert_suggestion_result("Ojalá de tiempo.", SpanishDeTilde, "Ojalá dé tiempo.");
    }

    #[test]
    fn corrects_que_me_lo_de() {
        assert_suggestion_result(
            "Espero que me lo de.",
            SpanishDeTilde,
            "Espero que me lo dé.",
        );
    }

    #[test]
    fn corrects_sentence_initial_que_de() {
        assert_suggestion_result("Que de lo mejor.", SpanishDeTilde, "Que dé lo mejor.");
    }

    #[test]
    fn corrects_vengo_de_with_accent() {
        assert_suggestion_result("Vengo dé casa.", SpanishDeTilde, "Vengo de casa.");
    }

    #[test]
    fn corrects_es_de_with_accent() {
        assert_suggestion_result("Es dé Madrid.", SpanishDeTilde, "Es de Madrid.");
    }

    #[test]
    fn corrects_noun_de_with_accent() {
        assert_suggestion_result(
            "La casa dé mi padre.",
            SpanishDeTilde,
            "La casa de mi padre.",
        );
    }

    #[test]
    fn corrects_antes_de_with_accent() {
        assert_suggestion_result("Antes dé la cena.", SpanishDeTilde, "Antes de la cena.");
    }

    #[test]
    fn corrects_de_acuerdo_with_accent() {
        assert_suggestion_result("Dé acuerdo.", SpanishDeTilde, "De acuerdo.");
    }

    #[test]
    fn corrects_de_repente_with_accent() {
        assert_suggestion_result("Dé repente.", SpanishDeTilde, "De repente.");
    }

    #[test]
    fn corrects_de_lejos() {
        assert_suggestion_result("Vengo dé lejos.", SpanishDeTilde, "Vengo de lejos.");
    }

    #[test]
    fn corrects_sentence_initial_de_lejos() {
        assert_suggestion_result("Dé lejos.", SpanishDeTilde, "De lejos.");
    }

    #[test]
    fn corrects_de_tonto() {
        assert_suggestion_result("Es dé tonto.", SpanishDeTilde, "Es de tonto.");
    }

    #[test]
    fn corrects_de_nuevo() {
        assert_suggestion_result("Lo hizo dé nuevo.", SpanishDeTilde, "Lo hizo de nuevo.");
    }

    #[test]
    fn no_lint_for_imperative_de() {
        assert_lint_count("Dé el libro.", SpanishDeTilde, 0);
    }

    #[test]
    fn no_lint_for_accented_subjunctive() {
        assert_lint_count("Espero que me dé el libro.", SpanishDeTilde, 0);
    }

    #[test]
    fn no_lint_for_negative_imperative() {
        assert_lint_count("No dé el libro a nadie.", SpanishDeTilde, 0);
    }

    #[test]
    fn no_lint_for_vocative_imperative() {
        assert_lint_count("Juan, dé el libro.", SpanishDeTilde, 0);
    }

    #[test]
    fn no_lint_for_plain_preposition() {
        assert_lint_count("Vengo de casa.", SpanishDeTilde, 0);
    }

    #[test]
    fn no_lint_for_de_que() {
        assert_lint_count("Habló de que era tarde.", SpanishDeTilde, 0);
    }

    #[test]
    fn no_lint_for_que_de_relative() {
        assert_lint_count("El hombre que de verdad importa.", SpanishDeTilde, 0);
    }

    #[test]
    fn no_lint_for_dame() {
        assert_lint_count("Dame el libro.", SpanishDeTilde, 0);
    }

    #[test]
    fn no_lint_after_despues() {
        assert_lint_count("Después de México llegó.", SpanishDeTilde, 0);
    }

    #[test]
    fn no_lint_after_antes() {
        assert_lint_count("Antes de la cena.", SpanishDeTilde, 0);
    }
}
