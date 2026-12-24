use std::sync::LazyLock;

use hashbrown::HashMap;

use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::{verb_mood, word_is};
use crate::{CharStringExt, Document, Mood, Token, TokenStringExt};

/// Base phrases that require the subjunctive in the following verb.
static TRIGGER_PHRASES: &[&[&str]] = &[
    &["quiero", "que"],
    &["quieres", "que"],
    &["quiere", "que"],
    &["queremos", "que"],
    &["queréis", "que"],
    &["quieren", "que"],
    &["quería", "que"],
    &["querían", "que"],
    &["espero", "que"],
    &["esperas", "que"],
    &["espera", "que"],
    &["esperamos", "que"],
    &["esperáis", "que"],
    &["esperan", "que"],
    &["esperaba", "que"],
    &["esperaban", "que"],
    &["esperé", "que"],
    &["esperaste", "que"],
    &["esperó", "que"],
    &["esperaron", "que"],
    &["deseo", "que"],
    &["deseas", "que"],
    &["desea", "que"],
    &["deseamos", "que"],
    &["desean", "que"],
    &["pido", "que"],
    &["pides", "que"],
    &["pide", "que"],
    &["pedimos", "que"],
    &["piden", "que"],
    &["necesito", "que"],
    &["necesitas", "que"],
    &["necesita", "que"],
    &["necesitamos", "que"],
    &["necesitan", "que"],
    &["prefiero", "que"],
    &["prefieres", "que"],
    &["prefiere", "que"],
    &["preferimos", "que"],
    &["prefieren", "que"],
    &["sugiero", "que"],
    &["sugiere", "que"],
    &["sugerimos", "que"],
    &["sugieren", "que"],
    &["recomiendo", "que"],
    &["recomienda", "que"],
    &["recomendamos", "que"],
    &["recomiendan", "que"],
    &["ruego", "que"],
    &["ruegas", "que"],
    &["ruega", "que"],
    &["rogamos", "que"],
    &["ruegan", "que"],
    &["prohíbo", "que"],
    &["prohíbe", "que"],
    &["prohibimos", "que"],
    &["prohíben", "que"],
    &["permito", "que"],
    &["permite", "que"],
    &["permitimos", "que"],
    &["permiten", "que"],
    &["haz", "que"],
    &["puede", "que"],
    &["pueden", "que"],
    &["es", "importante", "que"],
    &["es", "necesario", "que"],
    &["es", "posible", "que"],
    &["es", "imposible", "que"],
    &["es", "mejor", "que"],
    &["es", "bueno", "que"],
    &["es", "malo", "que"],
    &["es", "raro", "que"],
    &["es", "normal", "que"],
    &["es", "natural", "que"],
    &["es", "lógico", "que"],
    &["es", "probable", "que"],
    &["es", "improbable", "que"],
    &["es", "una", "pena", "que"],
    &["es", "una", "lástima", "que"],
    &["es", "hora", "de", "que"],
    &["conviene", "que"],
    &["hace", "falta", "que"],
    &["basta", "con", "que"],
    &["para", "que"],
    &["antes", "de", "que"],
    &["sin", "que"],
    &["a", "menos", "que"],
    &["en", "caso", "de", "que"],
    &["a", "fin", "de", "que"],
    &["con", "tal", "de", "que"],
    &["a", "condición", "de", "que"],
    &["no", "creo", "que"],
    &["no", "creía", "que"],
    &["no", "pensaba", "que"],
    &["no", "parecía", "que"],
    &["no", "era", "cierto", "que"],
    &["no", "era", "verdad", "que"],
    &["era", "importante", "que"],
    &["era", "necesario", "que"],
    &["era", "posible", "que"],
    &["era", "mejor", "que"],
    &["deseaba", "que"],
    &["pedía", "que"],
    &["necesitaba", "que"],
    &["prefería", "que"],
    &["no", "pienso", "que"],
    &["no", "parece", "que"],
    &["no", "es", "cierto", "que"],
    &["no", "es", "verdad", "que"],
    &["no", "estoy", "seguro", "de", "que"],
    &["no", "está", "claro", "que"],
];

/// Triggers that take an optional `que`.
static OPTIONAL_QUE_TRIGGERS: &[&[&str]] = &[
    &["ojalá"],
    &["ojala"],
    &["quizá"],
    &["quizás"],
    &["tal", "vez"],
];

/// Words that may appear between `que` and the verb.
static PREVERBAL_WORDS: &[&str] = &[
    "no", "nunca", "jamás", "tampoco", "ya", "siempre", "también", "aún", "todavía", "me", "te",
    "se", "nos", "os", "lo", "la", "los", "las", "le", "les", "nos",
];

static SUBJUNCTIVE: LazyLock<HashMap<Vec<char>, &'static str>> = LazyLock::new(|| {
    let data = crate::decompress_static_str(include_bytes!(concat!(
        env!("OUT_DIR"),
        "/spanish_subjunctive_map.tsv.deflate"
    )));
    data.lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let (indicative, subjunctive) = line.split_once('\t')?;
            Some((indicative.chars().collect(), subjunctive))
        })
        .collect()
});

fn trigger_at(words: &[&Token], index: usize, source: &[char]) -> Option<usize> {
    for phrase in TRIGGER_PHRASES {
        let Some(start) = index.checked_sub(phrase.len() - 1) else {
            continue;
        };
        if phrase
            .iter()
            .enumerate()
            .all(|(offset, word)| word_is(words[start + offset], source, word))
        {
            return Some(index + 1);
        }
    }

    for phrase in OPTIONAL_QUE_TRIGGERS {
        let Some(start) = index.checked_sub(phrase.len() - 1) else {
            continue;
        };
        if phrase
            .iter()
            .enumerate()
            .all(|(offset, word)| word_is(words[start + offset], source, word))
        {
            let next = index + 1;
            if words
                .get(next)
                .is_some_and(|word| word_is(word, source, "que"))
            {
                return Some(next + 1);
            }
            return Some(next);
        }
    }

    None
}

fn verb_index_after(words: &[&Token], mut index: usize, source: &[char]) -> Option<usize> {
    let mut skipped = 0;
    while index < words.len() && skipped < 5 {
        let word = words[index];
        if PREVERBAL_WORDS
            .iter()
            .any(|preverbal| word_is(word, source, preverbal))
        {
            index += 1;
            skipped += 1;
            continue;
        }
        return Some(index);
    }
    None
}

/// Flags indicative verbs after subjunctive triggers.
pub struct SpanishSubjunctiveMood;

impl Linter for SpanishSubjunctiveMood {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();

            for index in 0..words.len() {
                let Some(verb_start) = trigger_at(&words, index, source) else {
                    continue;
                };
                let Some(verb_index) = verb_index_after(&words, verb_start, source) else {
                    continue;
                };
                let verb = words[verb_index];

                if verb_mood(verb) != Some(Mood::Indicative) {
                    continue;
                }

                let text = verb.get_ch(source);
                let lower = text.to_lower();
                let suggestion = SUBJUNCTIVE.get(lower.as_ref()).copied();

                lints.push(Lint {
                    span: verb.span,
                    lint_kind: LintKind::Grammar,
                    suggestions: suggestion
                        .map(|suggestion| {
                            vec![Suggestion::replace_with_match_case(
                                suggestion.chars().collect(),
                                text,
                            )]
                        })
                        .unwrap_or_default(),
                    message: "Este contexto exige el subjuntivo.".to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Comprueba el modo subjuntivo tras expresiones como `quiero que`, `ojalá` o `para que`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishSubjunctiveMood;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_espero_que_vienes() {
        assert_suggestion_result(
            "Espero que vienes.",
            SpanishSubjunctiveMood,
            "Espero que vengas.",
        );
    }

    #[test]
    fn corrects_quiero_que_lo_haces() {
        assert_suggestion_result(
            "Quiero que lo haces.",
            SpanishSubjunctiveMood,
            "Quiero que lo hagas.",
        );
    }

    #[test]
    fn corrects_ojala_llueve() {
        assert_suggestion_result("Ojalá llueve.", SpanishSubjunctiveMood, "Ojalá llueva.");
    }

    #[test]
    fn corrects_ojala_que_llueve() {
        assert_suggestion_result(
            "Ojalá que llueve.",
            SpanishSubjunctiveMood,
            "Ojalá que llueva.",
        );
    }

    #[test]
    fn corrects_para_que_entiendes() {
        assert_suggestion_result(
            "Para que lo entiendes.",
            SpanishSubjunctiveMood,
            "Para que lo entiendas.",
        );
    }

    #[test]
    fn corrects_antes_de_que_sales() {
        assert_suggestion_result(
            "Antes de que sales.",
            SpanishSubjunctiveMood,
            "Antes de que salgas.",
        );
    }

    #[test]
    fn corrects_no_creo_que_es() {
        assert_suggestion_result(
            "No creo que es verdad.",
            SpanishSubjunctiveMood,
            "No creo que sea verdad.",
        );
    }

    #[test]
    fn corrects_es_importante_que_vienes() {
        assert_suggestion_result(
            "Es importante que vienes.",
            SpanishSubjunctiveMood,
            "Es importante que vengas.",
        );
    }

    #[test]
    fn corrects_necesito_que_me_ayudas() {
        assert_suggestion_result(
            "Necesito que me ayudas.",
            SpanishSubjunctiveMood,
            "Necesito que me ayudes.",
        );
    }

    #[test]
    fn corrects_con_clitic_and_negation() {
        assert_suggestion_result(
            "Quiero que no me lo dices.",
            SpanishSubjunctiveMood,
            "Quiero que no me lo digas.",
        );
    }

    #[test]
    fn corrects_puede_que_llueve() {
        assert_suggestion_result(
            "Puede que llueve.",
            SpanishSubjunctiveMood,
            "Puede que llueva.",
        );
    }

    #[test]
    fn corrects_quizas_viene() {
        assert_suggestion_result("Quizás viene.", SpanishSubjunctiveMood, "Quizás venga.");
    }

    #[test]
    fn corrects_past_trigger_imperfect_indicative() {
        assert_suggestion_result(
            "Esperaba que venías.",
            SpanishSubjunctiveMood,
            "Esperaba que vinieras.",
        );
    }

    #[test]
    fn corrects_past_trigger_preterite() {
        assert_suggestion_result(
            "Esperé que viniste.",
            SpanishSubjunctiveMood,
            "Esperé que vinieras.",
        );
    }

    #[test]
    fn corrects_no_creia_que() {
        assert_suggestion_result(
            "No creía que era verdad.",
            SpanishSubjunctiveMood,
            "No creía que fuera verdad.",
        );
    }

    #[test]
    fn no_lint_for_correct_subjunctive() {
        for text in [
            "Espero que vengas.",
            "Quiero que lo hagas.",
            "Ojalá llueva.",
            "Para que lo entiendas.",
            "Antes de que salgas.",
            "No creo que sea verdad.",
            "Es importante que vengas.",
            "Puede que llueva.",
        ] {
            assert_lint_count(text, SpanishSubjunctiveMood, 0);
        }
    }

    #[test]
    fn no_lint_for_hace_que_indicative() {
        assert_lint_count("Hace que llueve.", SpanishSubjunctiveMood, 0);
    }

    #[test]
    fn no_lint_for_siempre_que_habitual() {
        assert_lint_count("Siempre que viene, trae algo.", SpanishSubjunctiveMood, 0);
    }

    #[test]
    fn no_lint_for_factual_indicative() {
        for text in [
            "Creo que viene.",
            "Es verdad que viene.",
            "Aunque llueve, salgo.",
            "Cuando viene, hablamos.",
            "Sé que viene.",
        ] {
            assert_lint_count(text, SpanishSubjunctiveMood, 0);
        }
    }

    #[test]
    fn no_lint_without_trigger() {
        assert_lint_count("Viene mañana.", SpanishSubjunctiveMood, 0);
    }
}
