use jacinto_core::syllables::syllabify;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Vector {
    word: String,
    split: String,
    stress: usize,
    accent_syllable: Option<usize>,
    accent_char: Option<usize>,
    kind: String,
    also_valid: Vec<String>,
    obsolete: Option<String>,
    tags: Vec<String>,
}

#[test]
fn matches_syllabification_vectors() {
    let vectors: Vec<Vector> =
        serde_json::from_str(include_str!("syllables/vectors.json")).expect("valid vectors");

    let mut failures = Vec::new();

    for vector in vectors {
        // Legacy spellings deliberately describe the pre-2010 accentuation and
        // conflict with the modern monosyllabic forms we target.
        if vector.tags.iter().any(|tag| tag == "legacy") {
            continue;
        }

        let word: Vec<char> = vector.word.chars().collect();
        let Some(syllabification) = syllabify(&word) else {
            failures.push(format!("{}: no syllabification", vector.word));
            continue;
        };

        let actual_split = syllabification
            .syllables
            .iter()
            .map(|range| word[range.clone()].iter().collect::<String>())
            .collect::<Vec<_>>()
            .join("-");

        let split_ok =
            actual_split == vector.split || vector.also_valid.iter().any(|v| v == &actual_split);
        let stress_ok = syllabification.stress == vector.stress;
        let accent_syllable_ok = syllabification.accent_syllable == vector.accent_syllable;
        let accent_char_ok = syllabification.accent_char == vector.accent_char;
        let kind_ok = syllabification.stress_class().as_str() == vector.kind;

        if !(split_ok && stress_ok && accent_syllable_ok && accent_char_ok && kind_ok) {
            failures.push(format!(
                "{}: got split={actual_split:?} stress={} accent_syllable={:?} accent_char={:?} kind={}; expected split={:?} (also {:?}) stress={} accent_syllable={:?} accent_char={:?} kind={} (obsolete={:?})",
                vector.word,
                syllabification.stress,
                syllabification.accent_syllable,
                syllabification.accent_char,
                syllabification.stress_class().as_str(),
                vector.split,
                vector.also_valid,
                vector.stress,
                vector.accent_syllable,
                vector.accent_char,
                vector.kind,
                vector.obsolete,
            ));
        }
    }

    if !failures.is_empty() {
        panic!(
            "{} syllabification failures:\n{}",
            failures.len(),
            failures.join("\n")
        );
    }
}
