use std::sync::LazyLock;

use hashbrown::HashMap;

use super::super::{Lint, LintKind, Linter, Suggestion};
use crate::{CharStringExt, Document, TokenStringExt};

/// Unaccented form -> standard accented form.
///
/// Generated from the shipped dictionary and the build-time frequency list by
/// `tools/build_spanish_accent_lexicon.py`. The generation keeps only forms
/// that are not valid unaccented lemmas, so `papa`/`papá` and
/// `sabana`/`sábana` are not confused.
static ACCENTS: LazyLock<HashMap<Vec<char>, &'static str>> = LazyLock::new(|| {
    let data = crate::decompress_static_str(include_bytes!(concat!(
        env!("OUT_DIR"),
        "/spanish_accent_lexicon.tsv.deflate"
    )));
    data.lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let (plain, accented) = line.split_once('\t')?;
            Some((plain.chars().collect(), accented))
        })
        .collect()
});

/// Whether the accent lexicon knows a standard spelling for this form.
pub(super) fn has_accent_suggestion(word: &[char]) -> bool {
    let lower = word.to_lower();
    let stripped = deaccent(lower.as_ref());
    ACCENTS.contains_key(stripped.as_slice())
}

fn is_accented(c: char) -> bool {
    matches!(c, 'á' | 'é' | 'í' | 'ó' | 'ú' | 'Á' | 'É' | 'Í' | 'Ó' | 'Ú')
}

fn deaccent(chars: &[char]) -> Vec<char> {
    chars
        .iter()
        .map(|c| match c {
            'á' | 'Á' => 'a',
            'é' | 'É' => 'e',
            'í' | 'Í' => 'i',
            'ó' | 'Ó' => 'o',
            'ú' | 'Ú' => 'u',
            _ => *c,
        })
        .collect()
}

/// Flags words whose standard spelling carries an accent.
pub struct SpanishCommonAccents;

impl Linter for SpanishCommonAccents {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        let source = document.get_source();

        for word in document.iter_words() {
            let text = word.get_ch(source);
            let lower = text.to_lower();
            let has_accent = text.iter().any(|c| is_accented(*c));

            let accented = if has_accent {
                ACCENTS.get(deaccent(lower.as_ref()).as_slice())
            } else {
                ACCENTS.get(lower.as_ref())
            };
            let Some(accented) = accented else {
                continue;
            };

            // The word may already carry an accent on the wrong vowel
            // (`cáido`, `óido`, `páis`). In that case the table still knows
            // the standard spelling, so only skip when the word already
            // matches it.
            if has_accent && accented.chars().eq(lower.iter().copied()) {
                continue;
            }

            lints.push(Lint {
                span: word.span,
                lint_kind: LintKind::Spelling,
                suggestions: vec![Suggestion::replace_with_match_case(
                    accented.chars().collect(),
                    text,
                )],
                message: format!("La palabra se escribe `{accented}`."),
                ..Default::default()
            });
        }

        lints
    }

    fn description(&self) -> &'static str {
        "Señala palabras a las que les falta la tilde."
    }
}

#[cfg(test)]
mod tests {
    use super::{ACCENTS, SpanishCommonAccents};
    use crate::linting::tests::{assert_lint_count, assert_suggestion_result};

    #[test]
    fn lexicon_is_populated() {
        assert!(ACCENTS.len() > 15_000, "accent lexicon is too small");
    }

    #[test]
    fn corrects_tambien() {
        assert_suggestion_result("Yo tambien voy.", SpanishCommonAccents, "Yo también voy.");
    }

    #[test]
    fn corrects_despues() {
        assert_suggestion_result("Llego despues.", SpanishCommonAccents, "Llego después.");
    }

    #[test]
    fn corrects_pais() {
        assert_suggestion_result(
            "Es un pais grande.",
            SpanishCommonAccents,
            "Es un país grande.",
        );
    }

    #[test]
    fn corrects_medico() {
        assert_suggestion_result("El medico vino.", SpanishCommonAccents, "El médico vino.");
    }

    #[test]
    fn corrects_caida() {
        assert_suggestion_result("Fue una caida.", SpanishCommonAccents, "Fue una caída.");
    }

    #[test]
    fn corrects_oido() {
        assert_suggestion_result("Lo he oido.", SpanishCommonAccents, "Lo he oído.");
    }

    #[test]
    fn corrects_hiatus_words() {
        for (wrong, right) in [
            ("baul", "baúl"),
            ("ataud", "ataúd"),
            ("raiz", "raíz"),
            ("maiz", "maíz"),
            ("buho", "búho"),
            ("prohibo", "prohíbo"),
            ("tahur", "tahúr"),
            ("rehuso", "rehúso"),
            ("auna", "aúna"),
        ] {
            assert_suggestion_result(wrong, SpanishCommonAccents, right);
        }
    }

    #[test]
    fn corrects_verb_hiatus_words() {
        for (wrong, right) in [
            ("salio", "salió"),
            ("prometio", "prometió"),
            ("oi", "oí"),
            ("rei", "reí"),
            ("cai", "caí"),
        ] {
            assert_suggestion_result(wrong, SpanishCommonAccents, right);
        }
    }

    #[test]
    fn corrects_reir() {
        assert_suggestion_result("Quiero reir.", SpanishCommonAccents, "Quiero reír.");
    }

    #[test]
    fn corrects_sonreir() {
        assert_suggestion_result("Voy a sonreir.", SpanishCommonAccents, "Voy a sonreír.");
    }

    #[test]
    fn corrects_cancion() {
        assert_suggestion_result(
            "Es una cancion bonita.",
            SpanishCommonAccents,
            "Es una canción bonita.",
        );
    }

    #[test]
    fn corrects_arbol() {
        assert_suggestion_result("El arbol crece.", SpanishCommonAccents, "El árbol crece.");
    }

    #[test]
    fn corrects_facil() {
        assert_suggestion_result("Es muy facil.", SpanishCommonAccents, "Es muy fácil.");
    }

    #[test]
    fn corrects_jovenes() {
        assert_suggestion_result(
            "Los jovenes llegaron.",
            SpanishCommonAccents,
            "Los jóvenes llegaron.",
        );
    }

    #[test]
    fn corrects_enclitic_imperative() {
        assert_suggestion_result("Damelo.", SpanishCommonAccents, "Dámelo.");
    }

    #[test]
    fn corrects_reflexive_imperative() {
        assert_suggestion_result("Callate.", SpanishCommonAccents, "Cállate.");
    }

    #[test]
    fn corrects_misplaced_hiatus_accent() {
        for (wrong, right) in [
            ("cáido", "caído"),
            ("óido", "oído"),
            ("páis", "país"),
            ("raiz", "raíz"),
        ] {
            assert_suggestion_result(wrong, SpanishCommonAccents, right);
        }
    }

    #[test]
    fn no_lint_for_correct_hiatus_accent() {
        for word in ["caído", "oído", "país", "raíz", "médico", "música"] {
            assert_lint_count(word, SpanishCommonAccents, 0);
        }
    }

    #[test]
    fn corrects_proper_name() {
        assert_suggestion_result("Vive en Paris.", SpanishCommonAccents, "Vive en París.");
    }

    #[test]
    fn corrects_capitalized() {
        assert_suggestion_result("Tambien voy.", SpanishCommonAccents, "También voy.");
    }

    #[test]
    fn preserves_all_caps() {
        assert_suggestion_result("TAMBIEN VOY.", SpanishCommonAccents, "TAMBIÉN VOY.");
    }

    #[test]
    fn no_lint_for_accented_forms() {
        let data = crate::decompress_str(include_bytes!(concat!(
            env!("OUT_DIR"),
            "/spanish_accent_lexicon.tsv.deflate"
        )));
        for line in data.lines() {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (_, accented) = line.split_once('\t').unwrap();
            assert_lint_count(accented, SpanishCommonAccents, 0);
        }
    }

    #[test]
    fn no_lint_for_valid_unaccented_homographs() {
        for word in [
            "papa", "sabana", "solo", "esta", "paso", "sera", "sabia", "rio", "periodo", "guion",
            "sonrio",
        ] {
            assert_lint_count(word, SpanishCommonAccents, 0);
        }
    }

    #[test]
    fn no_lint_for_other_words() {
        assert_lint_count("La casa es grande.", SpanishCommonAccents, 0);
    }
}

#[cfg(test)]
mod mente_tests {
    use super::SpanishCommonAccents;
    use crate::linting::tests::assert_suggestion_result;

    #[test]
    fn corrects_accented_mente_adverbs() {
        for (wrong, right) in [
            ("Lo dijo publicamente.", "Lo dijo públicamente."),
            ("Habló claramente.", "Habló claramente."),
            ("Lo hizo dificilmente.", "Lo hizo difícilmente."),
            ("Actuó automaticamente.", "Actuó automáticamente."),
        ] {
            if wrong == right {
                continue;
            }
            assert_suggestion_result(wrong, SpanishCommonAccents, right);
        }
    }
}
