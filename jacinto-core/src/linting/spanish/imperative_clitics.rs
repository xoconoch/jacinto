use super::super::{Lint, LintKind, Linter, Suggestion};
use super::agreement::word_in;
use crate::syllables::syllabify;
use crate::{CharStringExt, Document, Token, TokenStringExt};

static IMPERATIVES: &[&str] = &[
    "da", "di", "haz", "pon", "sal", "ten", "ven", "ve", "sé", "compra", "come", "bebe", "escribe",
    "lee", "mira", "escucha", "abre", "cierra", "busca", "llama", "toma", "deja", "espera",
    "sigue", "repite", "empieza", "termina", "prueba", "usa", "pide", "sirve", "lleva", "trae",
    "vamos", "vayamos", "cuenta", "dime",
];

static CLITICS: &[&str] = &[
    "me", "te", "se", "nos", "os", "lo", "la", "los", "las", "le", "les",
];

static DIRECT: &[&str] = &["lo", "la", "los", "las"];

fn accent_vowel(c: char) -> Option<char> {
    Some(match c {
        'a' => 'á',
        'e' => 'é',
        'i' => 'í',
        'o' => 'ó',
        'u' => 'ú',
        _ => return None,
    })
}

fn add_stress_accent(joined: &[char], desired_stress: usize) -> Option<Vec<char>> {
    let lower: Vec<char> = joined
        .iter()
        .map(|c| c.to_lowercase().next().unwrap_or(*c))
        .collect();
    let syllabification = syllabify(&lower)?;
    if syllabification.stress == desired_stress {
        return None;
    }

    let syllable = syllabification
        .syllables
        .get(desired_stress.checked_sub(1)?)?;
    let vowel_index = lower[syllable.clone()]
        .iter()
        .position(|c| matches!(c, 'a' | 'e' | 'o' | 'á' | 'é' | 'ó'))
        .or_else(|| {
            lower[syllable.clone()]
                .iter()
                .position(|c| matches!(c, 'i' | 'u' | 'í' | 'ú'))
        })?;
    let absolute = syllable.start + vowel_index;
    let original = *joined.get(absolute)?;
    let accented = accent_vowel(original.to_lowercase().next().unwrap_or(original))?;
    let accented = if original.is_uppercase() {
        accented.to_uppercase().next().unwrap_or(accented)
    } else {
        accented
    };

    let mut out = joined.to_vec();
    out[absolute] = accented;
    Some(out)
}

/// Joins separated clitics to affirmative imperatives and places the accent:
/// `da me lo` → `dámelo`, `compra lo` → `cómpralo`, `vamos nos` → `vámonos`.
pub struct SpanishImperativeClitics;

impl Linter for SpanishImperativeClitics {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for sentence in document.iter_sentences() {
            let words: Vec<&Token> = sentence.iter().filter(|t| t.kind.is_word_like()).collect();

            for (index, word) in words.iter().enumerate() {
                if !word_in(word, source, IMPERATIVES) {
                    continue;
                }
                if index > 0 {
                    let punctuation = source[words[index - 1].span.end..word.span.start]
                        .iter()
                        .any(|c| matches!(c, ',' | '.' | ';' | ':' | '?' | '!' | '\n'));
                    if !punctuation {
                        continue;
                    }
                }
                let Some(first_clitic) = words.get(index + 1) else {
                    continue;
                };
                if !word_in(first_clitic, source, CLITICS) {
                    continue;
                }

                let mut cursor = index + 1;
                let mut clitics: Vec<String> = Vec::new();
                while cursor < words.len() && word_in(words[cursor], source, CLITICS) {
                    clitics.push(
                        words[cursor]
                            .get_ch(source)
                            .to_lower()
                            .iter()
                            .collect::<String>(),
                    );
                    cursor += 1;
                }

                // The existing clitic-order rule handles direct + indirect.
                if clitics.len() >= 2
                    && DIRECT.contains(&clitics[0].as_str())
                    && clitics[1..].iter().any(|clitic| {
                        matches!(clitic.as_str(), "me" | "te" | "nos" | "os" | "le" | "les")
                    })
                {
                    continue;
                }

                // `le/les` becomes `se` before a direct object.
                if clitics.len() >= 2
                    && matches!(clitics[0].as_str(), "le" | "les")
                    && DIRECT.contains(&clitics[1].as_str())
                {
                    clitics[0] = "se".to_owned();
                }

                let imperative = word.get_ch(source);
                let Some(imperative_syllables) = syllabify(imperative) else {
                    continue;
                };
                let desired_stress = imperative_syllables.stress;

                let mut joined: Vec<char> = imperative.to_vec();
                if clitics.first().is_some_and(|clitic| clitic == "nos")
                    && imperative.last().is_some_and(|c| *c == 's')
                {
                    joined.pop();
                }
                for clitic in &clitics {
                    joined.extend(clitic.chars());
                }
                let replacement = add_stress_accent(&joined, desired_stress).unwrap_or(joined);
                let span = crate::Span::new(word.span.start, words[cursor - 1].span.end);

                lints.push(Lint {
                    span,
                    lint_kind: LintKind::WordOrder,
                    suggestions: vec![Suggestion::replace_with_match_case(
                        replacement,
                        &source[span.start..span.end],
                    )],
                    message:
                        "Los pronombres se unen al imperativo y se acentúa la forma resultante."
                            .to_owned(),
                    ..Default::default()
                });
            }
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Une pronombres al imperativo: `da me lo` → `dámelo`, `compra lo` → `cómpralo`."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishImperativeClitics;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_da_me_lo() {
        assert_suggestion_result("Da me lo.", SpanishImperativeClitics, "Dámelo.");
    }

    #[test]
    fn corrects_compra_lo() {
        assert_suggestion_result("Compra lo.", SpanishImperativeClitics, "Cómpralo.");
    }

    #[test]
    fn corrects_vamos_nos() {
        assert_suggestion_result("Vamos nos.", SpanishImperativeClitics, "Vámonos.");
    }

    #[test]
    fn corrects_di_me_lo() {
        assert_suggestion_result("Di me lo.", SpanishImperativeClitics, "Dímelo.");
    }

    #[test]
    fn corrects_haz_lo() {
        assert_suggestion_result("Haz lo.", SpanishImperativeClitics, "Hazlo.");
    }

    #[test]
    fn corrects_pon_lo() {
        assert_suggestion_result("Pon lo.", SpanishImperativeClitics, "Ponlo.");
    }

    #[test]
    fn corrects_ven_te() {
        assert_suggestion_result("Ven te.", SpanishImperativeClitics, "Vente.");
    }

    #[test]
    fn corrects_da_se_lo() {
        assert_suggestion_result("Da se lo.", SpanishImperativeClitics, "Dáselo.");
    }

    #[test]
    fn no_lint_for_joined_forms() {
        for text in [
            "Dámelo.",
            "Cómpralo.",
            "Vámonos.",
            "Dímelo.",
            "Hazlo.",
            "Ponlo.",
            "Vente.",
        ] {
            assert_lint_count(text, SpanishImperativeClitics, 0);
        }
    }

    #[test]
    fn no_lint_for_noun_compra() {
        assert_lint_count("La compra lo incluye.", SpanishImperativeClitics, 0);
    }

    #[test]
    fn corrects_after_vocative() {
        assert_suggestion_result(
            "Por favor, compra lo.",
            SpanishImperativeClitics,
            "Por favor, cómpralo.",
        );
    }
}
