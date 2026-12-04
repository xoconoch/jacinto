use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{CharStringExt, Document, Token, TokenKind, TokenStringExt};

/// Verbs that normally introduce a reported `sí` (yes).
static SAYING_VERBS: &[&str] = &[
    "dijo",
    "dice",
    "decir",
    "dije",
    "dijeron",
    "creo",
    "cree",
    "creía",
    "pensé",
    "pienso",
    "piensa",
    "opinó",
    "opino",
    "respondió",
    "respondo",
    "contestó",
    "contesto",
    "aseguró",
    "aseguro",
    "confirmó",
    "confirmo",
    "juró",
    "juro",
    "repitió",
    "repito",
    "gritó",
    "grito",
    "exclamó",
    "exclamo",
    "señaló",
    "señalo",
    "indicó",
    "indico",
    "afirmó",
    "afirmo",
];

/// Verbs that introduce an indirect question with unaccented `si` (whether).
static ASKING_VERBS: &[&str] = &[
    "preguntó",
    "pregunto",
    "pregunté",
    "preguntaron",
    "preguntar",
    "pregunta",
    "saber",
    "sé",
    "sabe",
    "sabemos",
    "saben",
    "sabía",
    "sabían",
];

/// Prepositions after which `sí` is the reflexive pronoun.
static PRONOUN_PREPOSITIONS: &[&str] = &[
    "para", "sobre", "de", "en", "hacia", "hasta", "según", "contra", "sin",
];

static CLITICS: &[&str] = &[
    "me", "te", "le", "nos", "os", "les", "se", "lo", "la", "los", "las",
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

fn is_pronoun(token: &Token) -> bool {
    metadata(token).is_some_and(|meta| meta.pronoun.is_some())
}

fn is_finite_verb(token: &Token) -> bool {
    metadata(token)
        .and_then(|meta| meta.verb)
        .and_then(|verb| verb.spanish)
        .is_some_and(|spanish| spanish.non_finite.is_none())
}

fn has_punctuation_between(source: &[char], left: &Token, right: &Token) -> bool {
    source[left.span.end..right.span.start]
        .iter()
        .any(|c| matches!(c, ',' | ';' | '.' | '?' | '!' | '…'))
}

fn has_comma_after(words: &[&Token], index: usize, source: &[char]) -> bool {
    let Some(word) = words.get(index) else {
        return false;
    };
    let end = words
        .last()
        .map(|word| word.span.end)
        .unwrap_or(word.span.end);
    source[word.span.end..end].contains(&',')
}

/// Distinguishes the pronoun/adverb `sí` from the conjunction `si`.
pub struct SpanishSiTilde;

impl SpanishSiTilde {
    fn si_should_be_accented(words: &[&Token], index: usize, source: &[char]) -> bool {
        let word = words[index];
        let previous = index.checked_sub(1).and_then(|index| words.get(index));
        let next = words.get(index + 1);

        // "Dijo que sí" / "Espero que sí": `que si` at the end of a clause.
        if previous.is_some_and(|word| word_is(word, source, "que")) {
            let clause_ends = next.is_none()
                || next.is_some_and(|next| has_punctuation_between(source, word, next));
            if clause_ends {
                let reported = index
                    .checked_sub(2)
                    .and_then(|index| words.get(index))
                    .is_some_and(|word| {
                        word.get_ch(source)
                            .eq_any_ignore_ascii_case_str(SAYING_VERBS)
                    });
                let asked = index
                    .checked_sub(2)
                    .and_then(|index| words.get(index))
                    .is_some_and(|word| {
                        word.get_ch(source)
                            .eq_any_ignore_ascii_case_str(ASKING_VERBS)
                    });
                return reported || !asked;
            }
        }

        // Sentence-initial "Sí, ..." as an answer.
        if index == 0 {
            if let Some(next) = next {
                if has_punctuation_between(source, word, next)
                    && (is_finite_verb(next)
                        || is_pronoun(next)
                        || next.get_ch(source).eq_any_ignore_ascii_case_str(&[
                            "claro", "supuesto", "no", "también", "tambien", "vale", "señor",
                            "señora", "amigo", "amiga", "hombre", "mujer",
                        ])
                        || (next.get_ch(source).eq_str("por")
                            && words
                                .get(index + 2)
                                .is_some_and(|word| word_is(word, source, "supuesto"))))
                {
                    return true;
                }
            } else {
                return true;
            }
        }

        // Preposition + pronoun: "para sí", "sobre sí", "en sí".
        let after_pronoun_preposition = previous.is_some_and(|previous| {
            previous
                .get_ch(source)
                .eq_any_ignore_ascii_case_str(PRONOUN_PREPOSITIONS)
        });
        if after_pronoun_preposition {
            let followed_by_mismo = next.is_some_and(|next| {
                next.get_ch(source)
                    .eq_any_ignore_ascii_case_str(&["mismo", "misma", "mismos", "mismas"])
            });
            if !followed_by_mismo
                && (next.is_none()
                    || next.is_some_and(|next| has_punctuation_between(source, word, next)))
            {
                return true;
            }
        }

        // "Sí que lo sabía" / "Sí que es verdad": emphatic affirmation, not a
        // condition. Conditional clauses use "si" without "que".
        if index == 0
            && next.is_some_and(|next| word_is(next, source, "que"))
            && words.get(2).is_some_and(|word| {
                is_finite_verb(word) || word.get_ch(source).eq_any_ignore_ascii_case_str(CLITICS)
            })
        {
            return true;
        }

        false
    }

    fn accented_should_be_plain(words: &[&Token], index: usize, source: &[char]) -> bool {
        let word = words[index];

        // "como si" is always the conditional conjunction.
        if index > 0 && word_is(words[index - 1], source, "como") {
            return true;
        }

        let clause_starts = index == 0
            || index
                .checked_sub(1)
                .is_some_and(|previous| has_punctuation_between(source, words[previous], word));
        if !clause_starts {
            return false;
        }

        let Some(next) = words.get(index + 1) else {
            return false;
        };

        // "Sí, llueve" is an answer, not a condition.
        if has_punctuation_between(source, word, next) {
            return false;
        }

        // A conditional protasis is followed by the main clause.
        if !has_comma_after(words, index, source) {
            return false;
        }

        if word_is(next, source, "no") {
            return words
                .get(index + 2)
                .is_some_and(|token| is_finite_verb(token));
        }

        if is_finite_verb(next) {
            return true;
        }

        is_pronoun(next)
            && words
                .get(index + 2)
                .is_some_and(|token| is_finite_verb(token))
    }
}

impl Linter for SpanishSiTilde {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|token| is_word(token)).collect();

            for (index, word) in words.iter().enumerate() {
                let text = word.get_ch(source);

                if text.eq_str("si") && Self::si_should_be_accented(&words, index, source) {
                    lints.push(Lint {
                        span: word.span,
                        lint_kind: LintKind::Punctuation,
                        suggestions: vec![Suggestion::replace_with_match_case(
                            "sí".chars().collect(),
                            text,
                        )],
                        message: "El pronombre o adverbio `sí` lleva tilde.".to_owned(),
                        ..Default::default()
                    });
                } else if text.eq_str("sí") && Self::accented_should_be_plain(&words, index, source)
                {
                    lints.push(Lint {
                        span: word.span,
                        lint_kind: LintKind::Punctuation,
                        suggestions: vec![Suggestion::replace_with_match_case(
                            "si".chars().collect(),
                            text,
                        )],
                        message: "La conjunción condicional `si` no lleva tilde.".to_owned(),
                        ..Default::default()
                    });
                }
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Distingue el pronombre/adverbio `sí` de la conjunción `si`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishSiTilde;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_dijo_que_si() {
        assert_suggestion_result("Dijo que si.", SpanishSiTilde, "Dijo que sí.");
    }

    #[test]
    fn corrects_creo_que_si() {
        assert_suggestion_result("Creo que si.", SpanishSiTilde, "Creo que sí.");
    }

    #[test]
    fn corrects_answer_si() {
        assert_suggestion_result("Si, quiero.", SpanishSiTilde, "Sí, quiero.");
    }

    #[test]
    fn corrects_lone_si() {
        assert_suggestion_result("Si.", SpanishSiTilde, "Sí.");
    }

    #[test]
    fn corrects_para_si() {
        assert_suggestion_result("Lo guardo para si.", SpanishSiTilde, "Lo guardo para sí.");
    }

    #[test]
    fn corrects_sobre_si() {
        assert_suggestion_result("Lo puso sobre si.", SpanishSiTilde, "Lo puso sobre sí.");
    }

    #[test]
    fn corrects_en_si() {
        assert_suggestion_result(
            "La medida es buena en si.",
            SpanishSiTilde,
            "La medida es buena en sí.",
        );
    }

    #[test]
    fn corrects_de_si() {
        assert_suggestion_result("Habla de si.", SpanishSiTilde, "Habla de sí.");
    }

    #[test]
    fn corrects_si_que_lo_sabia() {
        assert_suggestion_result("Si que lo sabía.", SpanishSiTilde, "Sí que lo sabía.");
    }

    #[test]
    fn corrects_si_que_es_verdad() {
        assert_suggestion_result("Si que es verdad.", SpanishSiTilde, "Sí que es verdad.");
    }

    #[test]
    fn corrects_uppercase_si() {
        assert_suggestion_result("SI, QUIERO.", SpanishSiTilde, "SÍ, QUIERO.");
    }

    #[test]
    fn corrects_como_si() {
        assert_suggestion_result("Habló como sí nada.", SpanishSiTilde, "Habló como si nada.");
    }

    #[test]
    fn corrects_si_llueve() {
        assert_suggestion_result("Sí llueve, no voy.", SpanishSiTilde, "Si llueve, no voy.");
    }

    #[test]
    fn corrects_si_no_llueve() {
        assert_suggestion_result("Sí no llueve, voy.", SpanishSiTilde, "Si no llueve, voy.");
    }

    #[test]
    fn corrects_si_tuviera() {
        assert_suggestion_result(
            "Sí tuviera dinero, iría.",
            SpanishSiTilde,
            "Si tuviera dinero, iría.",
        );
    }

    #[test]
    fn no_lint_for_conditional() {
        assert_lint_count("Si llueve, no voy.", SpanishSiTilde, 0);
    }

    #[test]
    fn no_lint_for_indirect_question() {
        assert_lint_count("Me preguntó que si venía.", SpanishSiTilde, 0);
    }

    #[test]
    fn no_lint_for_no_se_si() {
        assert_lint_count("No sé si venir.", SpanishSiTilde, 0);
    }

    #[test]
    fn no_lint_for_answer_with_comma() {
        assert_lint_count("Sí, quiero.", SpanishSiTilde, 0);
    }

    #[test]
    fn no_lint_for_por_si_acaso() {
        assert_lint_count("Por si acaso, llévate paraguas.", SpanishSiTilde, 0);
    }

    #[test]
    fn no_lint_for_si_mismo() {
        assert_lint_count("Lo hizo si mismo.", SpanishSiTilde, 0);
    }

    #[test]
    fn no_lint_for_si_por_ejemplo() {
        assert_lint_count("Si, por ejemplo, llueve, no voy.", SpanishSiTilde, 0);
    }

    #[test]
    fn no_lint_for_si_por_supuesto() {
        assert_lint_count("Sí, por supuesto.", SpanishSiTilde, 0);
    }

    #[test]
    fn no_lint_for_plain_answer() {
        assert_lint_count("Sí.", SpanishSiTilde, 0);
    }

    #[test]
    fn no_lint_for_plain_condition() {
        assert_lint_count("Si vienes, avísame.", SpanishSiTilde, 0);
    }
}
