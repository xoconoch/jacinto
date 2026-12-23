use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::syllables::{StressClass, syllabify};
use crate::{Document, Span, TokenStringExt};

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'á' | 'é' | 'í' | 'ó' | 'ú')
}

fn unaccented(c: char) -> Option<char> {
    Some(match c {
        'á' => 'a',
        'é' => 'e',
        'í' => 'i',
        'ó' => 'o',
        'ú' => 'u',
        _ => return None,
    })
}

/// Accented spellings that the RAE accepts alongside the unaccented form.
static ACCEPTED_VARIANTS: &[&str] = &["guión", "truhán"];

/// Old hypercorrect spellings of monosyllables.
static HYPERCORRECTED: &[&str] = &["fuí", "fué", "dió", "vió"];

/// Interrogative and exclamative words keep their accent even when the general
/// stress rule would not require it.
static KEEP_ACCENT: &[&str] = &[
    "cómo", "cuándo", "dónde", "adónde", "qué", "quién", "quiénes", "cuál", "cuáles", "cuánto",
    "cuánta", "cuántos", "cuántas", "porqué",
];

fn is_unnecessary_accent(word: &[char], accent_index: usize) -> bool {
    let lower: Vec<char> = word.iter().flat_map(|c| c.to_lowercase()).collect();

    // Old hypercorrect spellings of monosyllables.
    let lower_string: String = lower.iter().collect();
    if KEEP_ACCENT.contains(&lower_string.as_str()) {
        return false;
    }
    if HYPERCORRECTED.iter().any(|word| lower_string == *word) {
        return true;
    }

    if ACCEPTED_VARIANTS
        .iter()
        .any(|variant| lower_string == *variant)
    {
        return false;
    }

    let Some(syllabification) = syllabify(&lower) else {
        return false;
    };
    if syllabification.syllables.len() <= 1 {
        return false;
    }

    let accent = lower[accent_index];
    let last = lower.last().copied().unwrap_or(' ');
    let class = syllabification.stress_class();

    let mut required = match class {
        StressClass::Monosilaba => false,
        StressClass::Esdrujula | StressClass::Sobresdrujula => true,
        StressClass::Aguda => is_vowel(last) || matches!(last, 'n' | 's'),
        StressClass::Llana => {
            let ends_in_vowel_or_ns = is_vowel(last) || matches!(last, 'n' | 's');
            if ends_in_vowel_or_ns {
                // `bíceps`, `cómics`: -s preceded by a consonant still takes the accent.
                last == 's'
                    && lower
                        .get(lower.len().saturating_sub(2))
                        .is_some_and(|previous| !is_vowel(*previous) && *previous != 's')
            } else {
                true
            }
        }
    };

    // A tonic closed vowel in hiatus always keeps its accent: prohíbo, búho, país.
    if !required && matches!(accent, 'í' | 'ú') {
        let before = lower[..accent_index]
            .iter()
            .rev()
            .find(|c| **c != 'h')
            .copied();
        let after = lower[accent_index + 1..]
            .iter()
            .find(|c| **c != 'h')
            .copied();
        if before.is_some_and(is_vowel) || after.is_some_and(is_vowel) {
            required = true;
        }
    }

    !required
}

/// Removes written accents that the stress rules do not require.
pub struct SpanishStressAccent;

impl Linter for SpanishStressAccent {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for word in document.iter_words() {
            let text = word.get_ch(source);
            let Some(syllabification) = syllabify(text) else {
                continue;
            };
            let Some(accent_char) = syllabification.accent_char else {
                continue;
            };
            let accent_index = accent_char - 1;
            let Some(accent) = text.get(accent_index).copied() else {
                continue;
            };
            let Some(lowercase_accent) = accent.to_lowercase().next() else {
                continue;
            };
            let Some(plain) = unaccented(lowercase_accent) else {
                continue;
            };
            let plain = if accent.is_uppercase() {
                plain.to_ascii_uppercase()
            } else {
                plain
            };

            if !is_unnecessary_accent(text, accent_index) {
                continue;
            }

            lints.push(Lint {
                span: Span::new(
                    word.span.start + accent_index,
                    word.span.start + accent_index + 1,
                ),
                lint_kind: LintKind::Spelling,
                suggestions: vec![Suggestion::ReplaceWith(vec![plain])],
                message: "El acento no es necesario según las reglas de acentuación.".to_owned(),
                ..Default::default()
            });
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Señala tildes que no corresponden a la sílaba tónica."
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishStressAccent;
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn corrects_casa_accent() {
        assert_suggestion_result("cása", SpanishStressAccent, "casa");
    }

    #[test]
    fn corrects_examen_accent() {
        assert_suggestion_result("exámen", SpanishStressAccent, "examen");
    }

    #[test]
    fn corrects_solo_accent() {
        assert_suggestion_result("sólo", SpanishStressAccent, "solo");
    }

    #[test]
    fn corrects_este_accent() {
        assert_suggestion_result("éste", SpanishStressAccent, "este");
    }

    #[test]
    fn corrects_aquel_accent() {
        assert_suggestion_result("aquél", SpanishStressAccent, "aquel");
    }

    #[test]
    fn no_lint_for_arbol() {
        assert_lint_count("árbol", SpanishStressAccent, 0);
    }

    #[test]
    fn no_lint_for_cafe() {
        assert_lint_count("café", SpanishStressAccent, 0);
    }

    #[test]
    fn no_lint_for_medico() {
        assert_lint_count("médico", SpanishStressAccent, 0);
    }

    #[test]
    fn no_lint_for_prohibo() {
        assert_lint_count("prohíbo", SpanishStressAccent, 0);
    }

    #[test]
    fn no_lint_for_buho() {
        assert_lint_count("búho", SpanishStressAccent, 0);
    }

    #[test]
    fn no_lint_for_pais() {
        assert_lint_count("país", SpanishStressAccent, 0);
    }

    #[test]
    fn no_lint_for_rehen() {
        assert_lint_count("rehén", SpanishStressAccent, 0);
    }

    #[test]
    fn no_lint_for_biceps() {
        assert_lint_count("bíceps", SpanishStressAccent, 0);
    }

    #[test]
    fn no_lint_for_dia() {
        assert_lint_count("día", SpanishStressAccent, 0);
    }

    #[test]
    fn no_lint_for_aun() {
        assert_lint_count("aún", SpanishStressAccent, 0);
    }

    #[test]
    fn no_lint_for_monosyllables() {
        for word in ["sí", "más", "tú", "él", "dé", "té", "mí", "sé"] {
            assert_lint_count(word, SpanishStressAccent, 0);
        }
    }

    #[test]
    fn corrects_hypercorrect_fui() {
        assert_suggestion_result("Yo fuí.", SpanishStressAccent, "Yo fui.");
    }

    #[test]
    fn corrects_hypercorrect_fue() {
        assert_suggestion_result("Él fué.", SpanishStressAccent, "Él fue.");
    }

    #[test]
    fn corrects_hypercorrect_dio() {
        assert_suggestion_result("Él dió.", SpanishStressAccent, "Él dio.");
    }

    #[test]
    fn corrects_hypercorrect_vio() {
        assert_suggestion_result("Él vió.", SpanishStressAccent, "Él vio.");
    }

    #[test]
    fn corrects_uppercase_accent() {
        assert_suggestion_result("CÁSA", SpanishStressAccent, "CASA");
    }

    #[test]
    fn no_lint_for_hiatus_accents() {
        for word in [
            "raíz",
            "maíz",
            "baúl",
            "ataúd",
            "oído",
            "caída",
            "leído",
            "reír",
            "oír",
            "sonreír",
            "sonríe",
            "aún",
            "día",
            "país",
            "prohíbo",
            "búho",
            "rehén",
            "vehículo",
        ] {
            assert_lint_count(word, SpanishStressAccent, 0);
        }
    }

    #[test]
    fn no_lint_for_guion() {
        assert_lint_count("El guión es útil.", SpanishStressAccent, 0);
    }

    #[test]
    fn no_lint_for_truhan() {
        assert_lint_count("Es un truhán.", SpanishStressAccent, 0);
    }

    #[test]
    fn no_lint_for_interrogative_como() {
        assert_lint_count("No sé cómo hacerlo.", SpanishStressAccent, 0);
    }

    #[test]
    fn no_lint_for_interrogative_quien() {
        assert_lint_count("¿Quién vino?", SpanishStressAccent, 0);
    }

    #[test]
    fn no_lint_for_interrogative_donde() {
        assert_lint_count("¿Dónde está?", SpanishStressAccent, 0);
    }
}
