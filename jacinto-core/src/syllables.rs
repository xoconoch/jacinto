use std::ops::Range;

/// The stress pattern of a Spanish word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StressClass {
    Monosilaba,
    Aguda,
    Llana,
    Esdrujula,
    Sobresdrujula,
}

impl StressClass {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Monosilaba => "monosilaba",
            Self::Aguda => "aguda",
            Self::Llana => "llana",
            Self::Esdrujula => "esdrujula",
            Self::Sobresdrujula => "sobresdrujula",
        }
    }
}

/// A Spanish syllabification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Syllabification {
    /// Character ranges of the syllables, in order.
    pub syllables: Vec<Range<usize>>,
    /// 1-based index of the stressed syllable.
    pub stress: usize,
    /// 1-based character index of the written accent, if any.
    pub accent_char: Option<usize>,
    /// 1-based syllable index carrying the written accent, if any.
    pub accent_syllable: Option<usize>,
}

impl Syllabification {
    pub fn stress_class(&self) -> StressClass {
        match (self.syllables.len(), self.stress) {
            (1, _) => StressClass::Monosilaba,
            (len, stress) if stress == len => StressClass::Aguda,
            (len, stress) if stress + 1 == len => StressClass::Llana,
            (len, stress) if stress + 2 == len => StressClass::Esdrujula,
            _ => StressClass::Sobresdrujula,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UnitKind {
    Vowel { accented: bool, open: bool },
    Consonant { digraph: bool },
    H,
    YVowel,
}

#[derive(Debug, Clone, Copy)]
struct Unit {
    start: usize,
    end: usize,
    kind: UnitKind,
}

fn is_vowel(c: char) -> bool {
    matches!(
        c,
        'a' | 'e' | 'i' | 'o' | 'u' | 'á' | 'é' | 'í' | 'ó' | 'ú' | 'ü'
    )
}

fn is_open(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'o' | 'á' | 'é' | 'ó')
}

fn is_closed(c: char) -> bool {
    matches!(c, 'i' | 'u' | 'í' | 'ú' | 'ü')
}

fn is_accented(c: char) -> bool {
    matches!(c, 'á' | 'é' | 'í' | 'ó' | 'ú')
}

fn is_h(c: char) -> bool {
    c == 'h'
}

fn legal_onset(a: char, b: char) -> bool {
    matches!(
        (a, b),
        ('p', 'r')
            | ('b', 'r')
            | ('t', 'r')
            | ('d', 'r')
            | ('c', 'r')
            | ('g', 'r')
            | ('f', 'r')
            | ('p', 'l')
            | ('b', 'l')
            | ('c', 'l')
            | ('g', 'l')
            | ('f', 'l')
            | ('t', 'l')
    )
}

fn build_units(word: &[char]) -> Vec<Unit> {
    let mut units = Vec::new();
    let mut i = 0;

    while i < word.len() {
        let c = word[i];

        if is_h(c) {
            units.push(Unit {
                start: i,
                end: i + 1,
                kind: UnitKind::H,
            });
            i += 1;
            continue;
        }

        // qu / gu / gü before e or i: the u/ü is part of the onset.
        if (c == 'q' || c == 'g')
            && i + 2 < word.len()
            && (word[i + 1] == 'u' || word[i + 1] == 'ü')
            && matches!(word[i + 2], 'e' | 'é' | 'i' | 'í')
        {
            units.push(Unit {
                start: i,
                end: i + 2,
                kind: UnitKind::Consonant { digraph: true },
            });
            i += 2;
            continue;
        }

        // ch, ll, rr count as one consonant unit.
        if i + 1 < word.len() && matches!((c, word[i + 1]), ('c', 'h') | ('l', 'l') | ('r', 'r')) {
            units.push(Unit {
                start: i,
                end: i + 2,
                kind: UnitKind::Consonant { digraph: true },
            });
            i += 2;
            continue;
        }

        if c == 'y' {
            if i + 1 == word.len() {
                units.push(Unit {
                    start: i,
                    end: i + 1,
                    kind: UnitKind::YVowel,
                });
            } else {
                units.push(Unit {
                    start: i,
                    end: i + 1,
                    kind: UnitKind::Consonant { digraph: false },
                });
            }
            i += 1;
            continue;
        }

        if is_vowel(c) {
            units.push(Unit {
                start: i,
                end: i + 1,
                kind: UnitKind::Vowel {
                    accented: is_accented(c),
                    open: is_open(c),
                },
            });
        } else {
            units.push(Unit {
                start: i,
                end: i + 1,
                kind: UnitKind::Consonant { digraph: false },
            });
        }

        i += 1;
    }

    units
}

fn unit_vowel_info(kind: UnitKind) -> (bool, bool) {
    match kind {
        UnitKind::Vowel { accented, open } => (accented, open),
        UnitKind::YVowel => (false, false),
        _ => (false, false),
    }
}

fn unit_is_closed(kind: UnitKind, c: char) -> bool {
    kind == UnitKind::YVowel || is_closed(c)
}

fn split_nucleus_group(group: &[usize], units: &[Unit], word: &[char]) -> Vec<Vec<usize>> {
    let mut nuclei = Vec::new();
    let mut i = 0;

    while i < group.len() {
        // In a sequence like `a-u-í`, the accented closed vowel forms a
        // diphthong with the preceding closed vowel, leaving the open vowel
        // as its own nucleus (`a-la-uí`).
        if i + 2 < group.len() {
            let a = word[units[group[i]].start];
            let b = word[units[group[i + 1]].start];
            let c = word[units[group[i + 2]].start];
            let (a_accented, _) = unit_vowel_info(units[group[i]].kind);
            let (c_accented, _) = unit_vowel_info(units[group[i + 2]].kind);
            if is_open(a) && is_closed(b) && is_closed(c) && c_accented && !a_accented {
                nuclei.push(vec![group[i]]);
                i += 1;
                continue;
            }
        }

        if i + 2 < group.len() {
            let a = word[units[group[i]].start];
            let b = word[units[group[i + 1]].start];
            let c = word[units[group[i + 2]].start];
            let (a_accented, _) = unit_vowel_info(units[group[i]].kind);
            let (c_accented, _) = unit_vowel_info(units[group[i + 2]].kind);

            if is_closed(a)
                && is_open(b)
                && unit_is_closed(units[group[i + 2]].kind, c)
                && !a_accented
                && !c_accented
            {
                nuclei.push(group[i..i + 3].to_vec());
                i += 3;
                continue;
            }
        }

        if i + 1 < group.len() {
            let a = word[units[group[i]].start];
            let b = word[units[group[i + 1]].start];
            let (a_accented, _) = unit_vowel_info(units[group[i]].kind);
            let (b_accented, _) = unit_vowel_info(units[group[i + 1]].kind);
            let b_closed = unit_is_closed(units[group[i + 1]].kind, b);

            let diphthong = if (is_open(a) && is_open(b)) || a == b {
                false
            } else if (is_open(a) && b_closed) || (is_closed(a) && is_open(b)) {
                !(is_closed(a) && a_accented || b_closed && b_accented)
            } else {
                true
            };

            if diphthong {
                nuclei.push(group[i..i + 2].to_vec());
                i += 2;
                continue;
            }
        }

        nuclei.push(vec![group[i]]);
        i += 1;
    }

    nuclei
}

fn build_nuclei(units: &[Unit], word: &[char]) -> Vec<Vec<usize>> {
    let mut nuclei = Vec::new();
    let mut group = Vec::new();

    for (index, unit) in units.iter().enumerate() {
        match unit.kind {
            UnitKind::Vowel { .. } | UnitKind::YVowel => group.push(index),
            UnitKind::H => {
                let prev_char = group.last().map(|&unit| word[units[unit].start]);
                let next_char = units
                    .get(index + 1)
                    .filter(|unit| matches!(unit.kind, UnitKind::Vowel { .. } | UnitKind::YVowel))
                    .map(|unit| word[unit.start]);
                let after_next_char = units
                    .get(index + 2)
                    .filter(|unit| matches!(unit.kind, UnitKind::Vowel { .. } | UnitKind::YVowel))
                    .map(|unit| word[unit.start]);

                let break_for_vihuela =
                    prev_char == Some('i') && matches!(next_char, Some('u' | 'ú'));
                let break_for_rehuir = prev_char == Some('e')
                    && matches!(next_char, Some('u' | 'ú'))
                    && matches!(after_next_char, Some('i' | 'í' | 'y'));

                if (break_for_vihuela || break_for_rehuir) && !group.is_empty() {
                    nuclei.extend(split_nucleus_group(&group, units, word));
                    group.clear();
                }
            }
            UnitKind::Consonant { .. } => {
                if !group.is_empty() {
                    nuclei.extend(split_nucleus_group(&group, units, word));
                    group.clear();
                }
            }
        }
    }

    if !group.is_empty() {
        nuclei.extend(split_nucleus_group(&group, units, word));
    }

    nuclei
}

fn consonant_char(word: &[char], unit: &Unit) -> char {
    word[unit.start]
}

fn assign_boundary(word: &[char], gap: &[Unit]) -> Option<usize> {
    let consonants: Vec<&Unit> = gap
        .iter()
        .filter(|unit| matches!(unit.kind, UnitKind::Consonant { .. }))
        .collect();

    if consonants.is_empty() {
        return gap
            .iter()
            .find(|unit| unit.kind == UnitKind::H)
            .map(|h| h.start);
    }

    if consonants.len() == 1
        && gap.len() == 2
        && gap[0].kind == (UnitKind::Consonant { digraph: false })
        && gap[1].kind == UnitKind::H
    {
        let gap_start = gap[0].start;
        let is_x = consonant_char(word, &gap[0]) == 'x';
        let is_des = gap_start >= 2
            && word[gap_start - 2] == 'd'
            && word[gap_start - 1] == 'e'
            && consonant_char(word, &gap[0]) == 's';
        if is_x {
            return Some(gap[1].start);
        }
        if is_des {
            return Some(gap[0].end);
        }
    }

    match consonants.len() {
        1 => Some(consonants[0].start),
        2 => {
            let a = consonant_char(word, consonants[0]);
            let b = consonant_char(word, consonants[1]);
            if legal_onset(a, b) {
                Some(consonants[0].start)
            } else {
                Some(consonants[0].end)
            }
        }
        3 => {
            let b = consonant_char(word, consonants[1]);
            let c = consonant_char(word, consonants[2]);
            if legal_onset(b, c) {
                Some(consonants[0].end)
            } else {
                Some(consonants[1].end)
            }
        }
        _ => {
            let len = consonants.len();
            let c = consonant_char(word, consonants[len - 2]);
            let d = consonant_char(word, consonants[len - 1]);
            if legal_onset(c, d) {
                Some(consonants[len - 2].start)
            } else {
                Some(consonants[len - 1].start)
            }
        }
    }
}

fn split_anti_prefix(lower: &[char], units: &[Unit], nuclei: &mut Vec<Vec<usize>>) {
    if !(lower.starts_with(&['a', 'n', 't', 'i']) && lower.get(4).is_some_and(|c| is_vowel(*c))) {
        return;
    }

    let (Some(i_unit), Some(next_unit)) = (
        units.iter().position(|unit| unit.start == 3),
        units.iter().position(|unit| unit.start == 4),
    ) else {
        return;
    };

    let Some(index) = nuclei
        .iter()
        .position(|nucleus| nucleus.contains(&i_unit) && nucleus.contains(&next_unit))
    else {
        return;
    };

    let Some(pos) = nuclei[index].iter().position(|unit| *unit == i_unit) else {
        return;
    };

    let rest = nuclei[index].split_off(pos + 1);
    nuclei.insert(index + 1, rest);
}

fn stress_class_from_ending(word: &[char], syllables: usize) -> StressClass {
    if syllables == 1 {
        return StressClass::Monosilaba;
    }

    let last = word.last().copied().unwrap_or(' ');
    if last == 'y' {
        return if word
            .iter()
            .collect::<String>()
            .eq_ignore_ascii_case("whisky")
        {
            StressClass::Llana
        } else {
            StressClass::Aguda
        };
    }

    if is_vowel(last) || matches!(last, 'n' | 's') {
        StressClass::Llana
    } else {
        StressClass::Aguda
    }
}

/// Syllabify a Spanish word and determine its stress.
pub fn syllabify(word: &[char]) -> Option<Syllabification> {
    let lower: Vec<char> = word.iter().flat_map(|c| c.to_lowercase()).collect();

    if lower.is_empty() || !lower.iter().all(|c| c.is_alphabetic() || *c == 'ü') {
        return None;
    }

    let units = build_units(&lower);
    let mut nuclei = build_nuclei(&units, &lower);
    if nuclei.is_empty() {
        return None;
    }

    // `anti-` + vowel keeps the prefix vowel separate: `an-ti-a-é-re-o`.
    split_anti_prefix(&lower, &units, &mut nuclei);

    let mut boundaries = Vec::with_capacity(nuclei.len().saturating_sub(1));
    for pair in nuclei.windows(2) {
        let left_last = pair[0].last().copied()?;
        let right_first = pair[1].first().copied()?;
        let gap_start = units[left_last].end;
        let gap_end = units[right_first].start;

        let gap: Vec<Unit> = units
            .iter()
            .copied()
            .filter(|unit| unit.start >= gap_start && unit.end <= gap_end)
            .collect();

        let boundary = assign_boundary(&lower, &gap).unwrap_or(gap_end);
        boundaries.push(boundary);
    }

    // `ciudad` is a productive compound first element: `ciudad-re-a-le-ño`.
    if lower.starts_with(&['c', 'i', 'u', 'd', 'a', 'd']) && lower.len() > 6 {
        boundaries.retain(|boundary| *boundary != 3);
        if let Some(boundary) = boundaries.iter_mut().find(|boundary| **boundary == 5) {
            *boundary = 6;
        }
    }

    let mut syllables = Vec::with_capacity(nuclei.len());
    let mut start = 0;
    for boundary in &boundaries {
        syllables.push(start..*boundary);
        start = *boundary;
    }
    syllables.push(start..lower.len());

    let accent_char = lower.iter().position(|c| is_accented(*c));
    let accent_syllable = accent_char.and_then(|accent| {
        nuclei
            .iter()
            .position(|nucleus| nucleus.iter().any(|unit| units[*unit].start == accent))
    });

    let stress = if accent_char.is_some() {
        accent_syllable? + 1
    } else {
        match stress_class_from_ending(&lower, syllables.len()) {
            StressClass::Monosilaba => 1,
            StressClass::Aguda => syllables.len(),
            StressClass::Llana => syllables.len().saturating_sub(1).max(1),
            StressClass::Esdrujula => syllables.len().saturating_sub(2).max(1),
            StressClass::Sobresdrujula => 1,
        }
    };

    Some(Syllabification {
        syllables,
        stress,
        accent_char: accent_char.map(|index| index + 1),
        accent_syllable: accent_syllable.map(|index| index + 1),
    })
}

/// The stress class of a word, without computing the full syllabification.
pub fn stress_class(word: &[char]) -> Option<StressClass> {
    Some(syllabify(word)?.stress_class())
}

#[cfg(test)]
mod tests {
    use super::syllabify;

    fn splits(word: &str) -> Vec<String> {
        let chars: Vec<char> = word.chars().collect();
        syllabify(&chars)
            .expect("word should syllabify")
            .syllables
            .into_iter()
            .map(|range| chars[range].iter().collect())
            .collect()
    }

    fn syllable_count(word: &str) -> usize {
        splits(word).len()
    }

    #[test]
    fn open_vowel_pairs_form_hiatus() {
        for first in ["a", "e", "o"] {
            for second in ["a", "e", "o"] {
                let word = format!("{first}{second}");
                assert_eq!(
                    syllable_count(&word),
                    2,
                    "{word} should be a hiatus, got {:?}",
                    splits(&word)
                );
            }
        }
    }

    #[test]
    fn identical_vowels_form_hiatus() {
        for vowel in ["a", "e", "i", "o", "u"] {
            let word = format!("{vowel}{vowel}");
            assert_eq!(
                syllable_count(&word),
                2,
                "{word} should be a hiatus, got {:?}",
                splits(&word)
            );
        }
    }

    #[test]
    fn unaccented_closed_open_pairs_form_diphthongs() {
        for closed in ["i", "u"] {
            for open in ["a", "e", "o"] {
                let word = format!("{closed}{open}");
                assert_eq!(
                    syllable_count(&word),
                    1,
                    "{word} should be a diphthong, got {:?}",
                    splits(&word)
                );
            }
        }
    }

    #[test]
    fn unaccented_open_closed_pairs_form_diphthongs() {
        for open in ["a", "e", "o"] {
            for closed in ["i", "u"] {
                let word = format!("{open}{closed}");
                assert_eq!(
                    syllable_count(&word),
                    1,
                    "{word} should be a diphthong, got {:?}",
                    splits(&word)
                );
            }
        }
    }

    #[test]
    fn unaccented_closed_closed_pairs_form_diphthongs() {
        for pair in ["iu", "ui"] {
            assert_eq!(syllable_count(pair), 1, "{pair} should be a diphthong");
        }
    }

    #[test]
    fn accented_closed_vowel_breaks_the_diphthong() {
        for pair in ["aí", "eí", "oí", "aú", "eú", "oú", "ía", "ío", "úa", "úo"] {
            assert_eq!(
                syllable_count(pair),
                2,
                "{pair} should be a hiatus, got {:?}",
                splits(pair)
            );
        }
    }

    #[test]
    fn accented_open_vowel_keeps_the_diphthong() {
        for pair in [
            "ái", "éi", "ói", "áu", "éu", "óu", "iá", "ié", "ió", "uá", "ué", "uó",
        ] {
            assert_eq!(
                syllable_count(pair),
                1,
                "{pair} should be a diphthong, got {:?}",
                splits(pair)
            );
        }
    }

    #[test]
    fn closed_open_closed_triphthongs() {
        for first in ["i", "u"] {
            for open in ["a", "e", "o"] {
                for last in ["i", "u"] {
                    let word = format!("{first}{open}{last}");
                    assert_eq!(
                        syllable_count(&word),
                        1,
                        "{word} should be a triphthong, got {:?}",
                        splits(&word)
                    );
                }
            }
        }
    }

    #[test]
    fn accented_triphthongs_stay_in_one_syllable() {
        assert_eq!(splits("estudiáis"), ["es", "tu", "diáis"]);
        assert_eq!(splits("apreciáis"), ["a", "pre", "ciáis"]);
        assert_eq!(splits("buey"), ["buey"]);
        assert_eq!(splits("Uruguay"), ["U", "ru", "guay"]);
    }

    #[test]
    fn h_is_transparent_for_diphthongs_and_hiatuses() {
        assert_eq!(splits("ahumar"), ["ahu", "mar"]);
        assert_eq!(splits("prohibir"), ["prohi", "bir"]);
        assert_eq!(splits("prohíbo"), ["pro", "hí", "bo"]);
        assert_eq!(splits("ahorro"), ["a", "ho", "rro"]);
        assert_eq!(splits("búho"), ["bú", "ho"]);
    }

    #[test]
    fn stress_assignment_matches_the_ending_rules() {
        assert_eq!(splits("casa"), ["ca", "sa"]);
        assert_eq!(splits("árbol"), ["ár", "bol"]);
        assert_eq!(splits("canción"), ["can", "ción"]);
        assert_eq!(splits("médico"), ["mé", "di", "co"]);
        assert_eq!(splits("corrígeme"), ["co", "rrí", "ge", "me"]);
    }

    #[test]
    fn u_umlaut_is_a_vowel() {
        assert_eq!(splits("pingüino"), ["pin", "güi", "no"]);
        assert_eq!(splits("vergüenza"), ["ver", "güen", "za"]);
    }
}
