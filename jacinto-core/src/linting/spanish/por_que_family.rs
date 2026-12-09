use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{CharStringExt, Document, Punctuation, Span, Token, TokenKind, TokenStringExt};

/// Multi-word triggers that introduce an indirect question.
static INDIRECT_TRIGGERS: &[&[&str]] = &[
    &["no", "sé"],
    &["no", "sabe"],
    &["no", "sabes"],
    &["no", "sabemos"],
    &["no", "saben"],
    &["no", "sabía"],
    &["no", "sabían"],
    &["no", "recuerdo"],
    &["no", "recuerda"],
    &["no", "recuerdan"],
    &["no", "importa"],
    &["no", "entiendo"],
    &["no", "entiende"],
    &["me", "pregunto"],
    &["me", "preguntó"],
    &["quisiera", "saber"],
    &["me", "gustaría", "saber"],
];

/// Single-word triggers that introduce an indirect question.
static INDIRECT_TRIGGER_WORDS: &[&str] = &[
    "dime",
    "dile",
    "cuéntame",
    "explícame",
    "pregunté",
    "preguntó",
    "preguntaron",
    "pregunta",
    "preguntar",
    "averigua",
    "averigüé",
];

/// Verbs that take `por que` as a preposition plus a conjunction.
static PREPOSITIONAL_VERBS: &[&str] = &[
    "voto",
    "voté",
    "votamos",
    "votaron",
    "votar",
    "apuesto",
    "apostamos",
    "apostar",
    "abogo",
    "abogamos",
    "abogar",
    "opto",
    "optamos",
    "optar",
    "lucho",
    "luchamos",
    "luchar",
    "trabajo",
    "trabajamos",
    "trabajar",
    "pido",
    "pedimos",
    "pedir",
    "ruego",
    "rogamos",
    "rogar",
    "insisto",
    "insistimos",
    "insistir",
    "preocupo",
    "preocupamos",
    "preocuparse",
    "estoy",
    "está",
    "estamos",
    "están",
    "estaba",
    "estaban",
    "estar",
    "inclino",
    "inclina",
    "inclinamos",
    "inclinarse",
    "velo",
    "vela",
    "velamos",
    "velar",
];

static DETERMINERS: &[&str] = &[
    "el", "la", "los", "las", "un", "una", "unos", "unas", "este", "esta", "estos", "estas", "ese",
    "esa", "esos", "esas", "aquel", "aquella", "aquellos", "aquellas", "mi", "mis", "tu", "tus",
    "su", "sus", "nuestro", "nuestra", "nuestros", "nuestras", "vuestro", "vuestra", "vuestros",
    "vuestras",
];

static PLURAL_DETERMINERS: &[&str] = &[
    "los", "las", "unos", "unas", "estos", "estas", "esos", "esas", "aquellos", "aquellas", "mis",
    "tus", "sus", "nuestros", "nuestras", "vuestros", "vuestras",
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

fn is_finite_verb(token: &Token) -> bool {
    metadata(token)
        .and_then(|meta| meta.verb)
        .and_then(|verb| verb.spanish)
        .is_some_and(|spanish| spanish.non_finite.is_none())
}

fn is_noun(token: &Token) -> bool {
    metadata(token).is_some_and(|meta| meta.noun.is_some())
}

fn is_adverb(token: &Token) -> bool {
    metadata(token).is_some_and(|meta| meta.adverb.is_some())
}

fn is_pronoun(token: &Token) -> bool {
    metadata(token).is_some_and(|meta| meta.pronoun.is_some())
}

fn direct_question(tokens: &[&Token], token_index: usize) -> bool {
    tokens[token_index..]
        .iter()
        .any(|token| matches!(token.kind, TokenKind::Punctuation(Punctuation::Question)))
}

fn indirect_trigger(words: &[&Token], index: usize, source: &[char]) -> bool {
    for trigger in INDIRECT_TRIGGERS {
        let Some(start) = index.checked_sub(trigger.len()) else {
            continue;
        };
        if trigger
            .iter()
            .enumerate()
            .all(|(offset, word)| word_is(words[start + offset], source, word))
        {
            return true;
        }
    }

    let start = index.saturating_sub(4);
    words[start..index].iter().any(|word| {
        word.get_ch(source)
            .eq_any_ignore_ascii_case_str(INDIRECT_TRIGGER_WORDS)
    })
}

fn determiner_before(words: &[&Token], index: usize, source: &[char]) -> Option<bool> {
    let previous = index.checked_sub(1).and_then(|index| words.get(index))?;
    let text = previous.get_ch(source);

    if text.eq_any_ignore_ascii_case_str(PLURAL_DETERMINERS) {
        Some(true)
    } else if text.eq_any_ignore_ascii_case_str(DETERMINERS) {
        Some(false)
    } else {
        None
    }
}

fn antecedent_before(words: &[&Token], index: usize) -> bool {
    for offset in 1..=3 {
        let Some(word) = index.checked_sub(offset).and_then(|index| words.get(index)) else {
            break;
        };
        if is_noun(word) {
            return true;
        }
        if is_finite_verb(word) || is_pronoun(word) || is_adverb(word) {
            return false;
        }
    }
    false
}

fn prepositional_verb_before(words: &[&Token], index: usize, source: &[char]) -> bool {
    index
        .checked_sub(1)
        .and_then(|index| words.get(index))
        .is_some_and(|word| {
            word.get_ch(source)
                .eq_any_ignore_ascii_case_str(PREPOSITIONAL_VERBS)
        })
}

fn form_kind(words: &[&Token], index: usize, source: &[char]) -> Option<(usize, Form)> {
    let text = words[index].get_ch(source);

    if text.eq_str("por") {
        let next = words.get(index + 1)?;
        if word_is(next, source, "que") {
            return Some((index + 1, Form::Separated));
        }
        if word_is(next, source, "qué") {
            return Some((index + 1, Form::SeparatedAccented));
        }
        return None;
    }

    if text.eq_str("porque") {
        Some((index, Form::Porque))
    } else if text.eq_str("porqué") {
        Some((index, Form::PorqueAccented))
    } else if text.eq_str("porques") {
        Some((index, Form::Porques))
    } else if text.eq_str("porqués") {
        Some((index, Form::PorquesAccented))
    } else {
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Form {
    Porque,
    PorqueAccented,
    Porques,
    PorquesAccented,
    Separated,
    SeparatedAccented,
}

fn suggestion_for(
    form: Form,
    words: &[&Token],
    start: usize,
    end: usize,
    source: &[char],
    tokens: &[&Token],
    token_index: usize,
) -> Option<&'static str> {
    let question = direct_question(tokens, token_index) || indirect_trigger(words, start, source);
    let determiner = determiner_before(words, start, source);
    let antecedent = antecedent_before(words, start);
    let next = words.get(end + 1);

    match form {
        Form::Porque => {
            if determiner == Some(true) {
                Some("porqués")
            } else if determiner.is_some() {
                Some("porqué")
            } else if question {
                Some("por qué")
            } else {
                None
            }
        }
        Form::PorqueAccented => {
            if determiner.is_some() {
                None
            } else if question {
                Some("por qué")
            } else if antecedent {
                Some("por que")
            } else if next.is_some_and(|token| is_finite_verb(token)) {
                Some("porque")
            } else {
                None
            }
        }
        Form::Porques => {
            if determiner == Some(false) {
                Some("porqué")
            } else if question {
                Some("por qué")
            } else {
                Some("porqués")
            }
        }
        Form::PorquesAccented => None,
        Form::Separated => {
            if determiner.is_some() {
                Some("porqué")
            } else if question {
                Some("por qué")
            } else if antecedent || prepositional_verb_before(words, start, source) {
                None
            } else if next.is_some_and(|token| is_finite_verb(token)) {
                Some("porque")
            } else {
                None
            }
        }
        Form::SeparatedAccented => {
            if determiner.is_some() {
                Some("porqué")
            } else if antecedent {
                Some("por que")
            } else {
                None
            }
        }
    }
}

fn message_for(suggestion: &str) -> &'static str {
    match suggestion {
        "por qué" => {
            "En preguntas directas e indirectas se escribe `por qué`, separado y con tilde."
        }
        "porque" => "`Porque` es la conjunción causal; se escribe junto y sin tilde.",
        "porqué" => "`Porqué` es el sustantivo («el motivo»); se escribe junto y con tilde.",
        "porqués" => "El plural del sustantivo `porqué` es `porqués`.",
        _ => {
            "`Por que` es la preposición `por` más el relativo `que`; se escribe separado y sin tilde."
        }
    }
}

/// Handles the four forms `por qué`, `porque`, `porqué` and `por que`.
pub struct SpanishPorQueFamily;

impl Linter for SpanishPorQueFamily {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let tokens: Vec<&Token> = sentence.iter().collect();
            let words: Vec<&Token> = tokens
                .iter()
                .copied()
                .filter(|token| is_word(token))
                .collect();
            let token_indices: Vec<usize> = tokens
                .iter()
                .enumerate()
                .filter_map(|(index, token)| is_word(token).then_some(index))
                .collect();

            let mut index = 0;
            while index < words.len() {
                let Some((end, form)) = form_kind(&words, index, source) else {
                    index += 1;
                    continue;
                };

                let span = Span::new(words[index].span.start, words[end].span.end);
                let suggestion = suggestion_for(
                    form,
                    &words,
                    index,
                    end,
                    source,
                    &tokens,
                    token_indices[index],
                );

                if let Some(suggestion) = suggestion {
                    lints.push(Lint {
                        span,
                        lint_kind: LintKind::Punctuation,
                        suggestions: vec![Suggestion::replace_with_match_case(
                            suggestion.chars().collect(),
                            &source[span.start..span.end],
                        )],
                        message: message_for(suggestion).to_owned(),
                        ..Default::default()
                    });
                }

                index = end + 1;
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Distingue `por qué`, `porque`, `porqué` y `por que`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishPorQueFamily;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_direct_question() {
        assert_suggestion_result(
            "¿Porque no vienes?",
            SpanishPorQueFamily,
            "¿Por qué no vienes?",
        );
    }

    #[test]
    fn corrects_direct_question_without_opening_mark() {
        assert_suggestion_result(
            "Porque no vienes?",
            SpanishPorQueFamily,
            "Por qué no vienes?",
        );
    }

    #[test]
    fn corrects_separated_question() {
        assert_suggestion_result(
            "¿Por que no vienes?",
            SpanishPorQueFamily,
            "¿Por qué no vienes?",
        );
    }

    #[test]
    fn corrects_accented_noun_in_question() {
        assert_suggestion_result(
            "¿Porqué no vienes?",
            SpanishPorQueFamily,
            "¿Por qué no vienes?",
        );
    }

    #[test]
    fn corrects_indirect_question() {
        assert_suggestion_result(
            "No sé porque vino.",
            SpanishPorQueFamily,
            "No sé por qué vino.",
        );
    }

    #[test]
    fn corrects_indirect_question_separated() {
        assert_suggestion_result(
            "Dime por que vienes.",
            SpanishPorQueFamily,
            "Dime por qué vienes.",
        );
    }

    #[test]
    fn corrects_noun_after_determiner() {
        assert_suggestion_result("No sé el porque.", SpanishPorQueFamily, "No sé el porqué.");
    }

    #[test]
    fn corrects_noun_plural() {
        assert_suggestion_result(
            "Los porques no importan.",
            SpanishPorQueFamily,
            "Los porqués no importan.",
        );
    }

    #[test]
    fn corrects_relative_to_noun() {
        assert_suggestion_result(
            "El motivo porqué vino.",
            SpanishPorQueFamily,
            "El motivo por que vino.",
        );
    }

    #[test]
    fn corrects_causal_separated() {
        assert_suggestion_result(
            "No voy por que llueve.",
            SpanishPorQueFamily,
            "No voy porque llueve.",
        );
    }

    #[test]
    fn corrects_accented_noun_after_determiner() {
        assert_suggestion_result("No sé el por qué.", SpanishPorQueFamily, "No sé el porqué.");
    }

    #[test]
    fn corrects_relative_accented() {
        assert_suggestion_result(
            "El motivo por qué vino.",
            SpanishPorQueFamily,
            "El motivo por que vino.",
        );
    }

    #[test]
    fn corrects_uppercase_question() {
        assert_suggestion_result(
            "¿PORQUE NO VIENES?",
            SpanishPorQueFamily,
            "¿POR QUÉ NO VIENES?",
        );
    }

    #[test]
    fn corrects_porque_without_space() {
        assert_suggestion_result("¿Porque?", SpanishPorQueFamily, "¿Por qué?");
    }

    #[test]
    fn no_lint_for_accented_question() {
        assert_lint_count("¿Por qué no vienes?", SpanishPorQueFamily, 0);
    }

    #[test]
    fn no_lint_for_causal_porque() {
        assert_lint_count("No voy porque llueve.", SpanishPorQueFamily, 0);
    }

    #[test]
    fn no_lint_for_sentence_initial_porque() {
        assert_lint_count("Porque llueve, no voy.", SpanishPorQueFamily, 0);
    }

    #[test]
    fn no_lint_for_exclamatory_porque() {
        assert_lint_count("¡Porque sí!", SpanishPorQueFamily, 0);
    }

    #[test]
    fn no_lint_for_noun_porque() {
        assert_lint_count("El porqué de su decisión.", SpanishPorQueFamily, 0);
    }

    #[test]
    fn no_lint_for_relative_por_que() {
        assert_lint_count("La razón por que vino.", SpanishPorQueFamily, 0);
    }

    #[test]
    fn no_lint_for_prepositional_por_que() {
        assert_lint_count("Voto por que gane.", SpanishPorQueFamily, 0);
    }

    #[test]
    fn corrects_singular_porques() {
        assert_suggestion_result(
            "El porques no importa.",
            SpanishPorQueFamily,
            "El porqué no importa.",
        );
    }

    #[test]
    fn corrects_porque_after_plural_determiner() {
        assert_suggestion_result(
            "Los porque no importan.",
            SpanishPorQueFamily,
            "Los porqués no importan.",
        );
    }

    #[test]
    fn no_lint_for_relative_with_adjective() {
        assert_lint_count("La razón principal por que vino.", SpanishPorQueFamily, 0);
    }

    #[test]
    fn no_lint_for_estoy_por_que() {
        assert_lint_count("Estoy por que llueva.", SpanishPorQueFamily, 0);
    }

    #[test]
    fn no_lint_for_plural_noun() {
        assert_lint_count("Los porqués no importan.", SpanishPorQueFamily, 0);
    }
}
