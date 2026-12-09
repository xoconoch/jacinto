//! Spanish lexical plausibility helpers.
//!
//! `SpellCheck` should only report a word when there is positive evidence that
//! it is a misspelling. Spanish has a productive morphology and borrows words
//! freely, so "not in the dictionary" is not evidence of an error. These
//! helpers recognize inflected, derived and clitic forms, and identify tokens
//! that look foreign rather than Spanish.

use crate::spell::Dictionary;

fn lower(word: &[char]) -> Vec<char> {
    word.iter()
        .map(|c| c.to_lowercase().next().unwrap_or(*c))
        .collect()
}

fn known(word: &[char], dictionary: &impl Dictionary) -> bool {
    !word.is_empty() && dictionary.contains_exact_word(word)
}

fn deaccent(word: &[char]) -> Vec<char> {
    word.iter()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            _ => *c,
        })
        .collect()
}

fn with_ending(stem: &[char], ending: &str) -> Vec<char> {
    let mut out = stem.to_vec();
    out.extend(ending.chars());
    out
}

fn ends_with(word: &[char], suffix: &str) -> bool {
    let suffix: Vec<char> = suffix.chars().collect();
    word.ends_with(&suffix)
}

fn strip(word: &[char], suffix: &str) -> Vec<char> {
    let suffix_len = suffix.chars().count();
    word[..word.len() - suffix_len].to_vec()
}

fn strip_prefix(word: &[char], prefix: &str) -> Vec<char> {
    word[prefix.chars().count()..].to_vec()
}

/// Recognize a Spanish clitic form such as `usándose` or `rescatarle`.
fn is_known_clitic_form(word: &[char], dictionary: &impl Dictionary) -> bool {
    const CLITICS: &[&str] = &[
        "me", "te", "se", "lo", "la", "le", "nos", "os", "los", "las", "les", "selos", "selas",
        "melos", "melas", "telos", "telas",
    ];

    for clitic in CLITICS {
        if !ends_with(word, clitic) || word.len() <= clitic.chars().count() + 1 {
            continue;
        }
        let stem = strip(word, clitic);
        let verb_like = [
            "ar", "er", "ir", "ando", "endo", "iendo", "ándo", "éndo", "iéndo",
        ]
        .iter()
        .any(|ending| ends_with(&stem, ending));
        if !verb_like {
            continue;
        }
        if known(&stem, dictionary) {
            return true;
        }
        let plain = deaccent(&stem);
        if known(&plain, dictionary) || is_known_derivation(&plain, dictionary, 1) {
            return true;
        }
    }

    false
}

/// Recognize a plural whose singular is known, including `-ces`/`-z` pairs.
fn is_known_plural(word: &[char], dictionary: &impl Dictionary) -> bool {
    if !ends_with(word, "s") || word.len() < 2 {
        return false;
    }
    let without_s = strip(word, "s");
    if known(&without_s, dictionary) {
        return true;
    }
    if ends_with(word, "es") && word.len() >= 4 {
        let without_es = strip(word, "es");
        if known(&without_es, dictionary) {
            return true;
        }
        if ends_with(word, "ces") {
            let mut singular = strip(word, "ces");
            singular.push('z');
            if known(&singular, dictionary) {
                return true;
            }
        }
    }
    false
}

/// Recognize finite, non-finite and accented verb forms whose infinitive is
/// known. Spanish surface forms are numerous and the dictionary only carries
/// the most frequent ones, so `archivó`, `recaudó` or `anticipaba` must be
/// accepted compositionally.
fn is_known_verb_form(word: &[char], dictionary: &impl Dictionary) -> bool {
    const ENDINGS: &[&str] = &[
        "aríamos", "eríamos", "iríamos", "ábamos", "ábais", "abais", "abamos", "aban", "abas",
        "aba", "aremos", "aréis", "areis", "arán", "aran", "ará", "ara", "aremos", "eremos",
        "eréis", "ereis", "erán", "eran", "erá", "era", "iremos", "iréis", "ireis", "irán", "iran",
        "irá", "ira", "asteis", "isteis", "aron", "ieron", "aste", "iste", "ado", "ada", "ados",
        "adas", "ido", "ida", "idos", "idas", "ando", "iendo", "yendo", "iera", "ieras", "iéramos",
        "ierais", "ieran", "iese", "ieses", "iésemos", "ieseis", "iesen", "ió", "ó", "é", "í", "á",
        "amos", "áis", "éis", "an", "en", "as", "es", "a", "e",
    ];

    for ending in ENDINGS {
        if !ends_with(word, ending) || word.len() <= ending.chars().count() + 2 {
            continue;
        }
        let stem = strip(word, ending);
        for infinitive in ["ar", "er", "ir"] {
            if known(&with_ending(&stem, infinitive), dictionary) {
                return true;
            }
        }
    }
    false
}

fn is_known_derivation(word: &[char], dictionary: &impl Dictionary, depth: u8) -> bool {
    if depth > 3 || word.len() < 3 {
        return false;
    }

    if is_known_verb_form(word, dictionary) {
        return true;
    }

    // Gender inflection of adjectives and nouns.
    if let Some(last) = word.last()
        && matches!(last, 'a' | 'o')
    {
        let mut swapped = word[..word.len() - 1].to_vec();
        swapped.push(if *last == 'a' { 'o' } else { 'a' });
        if known(&swapped, dictionary) {
            return true;
        }
    }

    // Reverse plural: the dictionary may only carry the plural form. Also
    // accepts feminine plurals whose masculine singular is known, such as
    // `televisoras` → `televisor`.
    if known(&with_ending(word, "s"), dictionary) || known(&with_ending(word, "es"), dictionary) {
        return true;
    }
    for ending in ["as", "os"] {
        if ends_with(word, ending) && word.len() > ending.len() + 2 {
            let stem = strip(word, ending);
            if known(&stem, dictionary) {
                return true;
            }
        }
    }

    // Gerunds whose infinitive is known (satirizando → satirizar).
    for ending in ["ando", "endo", "iendo"] {
        if ends_with(word, ending) && word.len() > ending.len() + 2 {
            let stem = strip(word, ending);
            for infinitive in ["ar", "er", "ir"] {
                if known(&with_ending(&stem, infinitive), dictionary) {
                    return true;
                }
            }
        }
    }

    // Finite verb forms whose infinitive is known (enlistan → enlistar).
    for ending in ["an", "en"] {
        if ends_with(word, ending) && word.len() > ending.len() + 2 {
            let stem = strip(word, ending);
            for infinitive in ["ar", "er", "ir"] {
                if known(&with_ending(&stem, infinitive), dictionary) {
                    return true;
                }
            }
        }
    }

    if is_known_clitic_form(word, dictionary) {
        return true;
    }

    // Adverbs in -mente.
    if ends_with(word, "mente") && word.len() >= 8 {
        let stem = strip(word, "mente");
        if known(&stem, dictionary)
            || known(&with_ending(&stem, "o"), dictionary)
            || known(&with_ending(&stem, "a"), dictionary)
            || is_known_derivation(&stem, dictionary, depth + 1)
        {
            return true;
        }
    }

    // Superlatives in -ísimo.
    for suffix in ["ísimo", "ísima", "ísimos", "ísimas"] {
        if ends_with(word, suffix) {
            let stem = strip(word, suffix);
            if known(&stem, dictionary)
                || known(&with_ending(&stem, "o"), dictionary)
                || known(&with_ending(&stem, "a"), dictionary)
                || known(&with_ending(&stem, "e"), dictionary)
            {
                return true;
            }
        }
    }

    // Agent and quality adjectives derived from verbs.
    for suffix in ["ante", "antes", "ente", "entes"] {
        if ends_with(word, suffix) && word.len() > suffix.len() + 1 {
            let stem = strip(word, suffix);
            for ending in ["ar", "er", "ir"] {
                if known(&with_ending(&stem, ending), dictionary) {
                    return true;
                }
            }
        }
    }

    // -ción / -ización formations.
    if ends_with(word, "ización") || ends_with(word, "izacion") {
        let stem = strip(
            word,
            if ends_with(word, "ización") {
                "ización"
            } else {
                "izacion"
            },
        );
        if known(&with_ending(&stem, "o"), dictionary)
            || known(&with_ending(&stem, "a"), dictionary)
            || known(&with_ending(&stem, "ar"), dictionary)
        {
            return true;
        }
    }
    for suffix in ["ción", "ciones", "sión", "siones"] {
        if ends_with(word, suffix) {
            let stem = strip(word, suffix);
            for ending in ["r", "ar", "er", "ir"] {
                if known(&with_ending(&stem, ending), dictionary) {
                    return true;
                }
            }
        }
    }

    // Diminutives and similar derived nouns.
    for suffix in [
        "ito", "ita", "itos", "itas", "illo", "illa", "illos", "illas",
    ] {
        if ends_with(word, suffix) && word.len() > suffix.len() + 2 {
            let stem = strip(word, suffix);
            if known(&with_ending(&stem, "o"), dictionary)
                || known(&with_ending(&stem, "a"), dictionary)
                || known(&with_ending(&stem, "e"), dictionary)
            {
                return true;
            }
        }
    }

    // -eo / -ea denominal verbs and nouns (ustedeo, coqueteo...).
    for suffix in ["eo", "ea", "eos", "eas"] {
        if ends_with(word, suffix) && word.len() > suffix.len() + 2 {
            let stem = strip(word, suffix);
            if known(&stem, dictionary)
                || known(&with_ending(&stem, "ear"), dictionary)
                || known(&with_ending(&stem, "o"), dictionary)
            {
                return true;
            }
        }
    }

    // Learned adjectives and nouns: -ico, -ivo, -oso, -al, -ar, -ble.
    for suffix in ["ico", "ica", "icos", "icas"] {
        if ends_with(word, suffix) && word.len() > suffix.len() + 2 {
            let stem = strip(word, suffix);
            let plain = deaccent(&stem);
            for root in [&stem, &plain] {
                for ending in ["a", "o", "e", "ía", "ismo", "ista"] {
                    if known(&with_ending(root, ending), dictionary) {
                        return true;
                    }
                }
            }
        }
    }
    for suffix in ["ivo", "iva", "ivos", "ivas"] {
        if ends_with(word, suffix) && word.len() > suffix.len() + 2 {
            let stem = strip(word, suffix);
            for ending in ["ar", "ir", "ión", "o", "a"] {
                if known(&with_ending(&stem, ending), dictionary) {
                    return true;
                }
            }
        }
    }
    for suffix in ["oso", "osa", "osos", "osas"] {
        if ends_with(word, suffix) && word.len() > suffix.len() + 2 {
            let stem = strip(word, suffix);
            if known(&stem, dictionary)
                || known(&with_ending(&stem, "o"), dictionary)
                || known(&with_ending(&stem, "a"), dictionary)
            {
                return true;
            }
        }
    }
    for suffix in ["al", "ales", "ar", "ares"] {
        if ends_with(word, suffix) && word.len() > suffix.len() + 2 {
            let stem = strip(word, suffix);
            if known(&with_ending(&stem, "o"), dictionary)
                || known(&with_ending(&stem, "a"), dictionary)
                || known(&with_ending(&stem, "ón"), dictionary)
                || known(&with_ending(&stem, "ión"), dictionary)
            {
                return true;
            }
        }
    }
    for suffix in ["able", "ables", "ible", "ibles"] {
        if ends_with(word, suffix) && word.len() > suffix.len() + 2 {
            let stem = strip(word, suffix);
            for ending in ["ar", "er", "ir"] {
                if known(&with_ending(&stem, ending), dictionary) {
                    return true;
                }
            }
        }
    }

    // Agent nouns and adjectives: agregador, impulsora.
    for suffix in [
        "ador", "adora", "adores", "adoras", "edor", "edora", "idor", "idora", "or", "ora", "ores",
        "oras",
    ] {
        if ends_with(word, suffix) && word.len() > suffix.len() + 2 {
            let stem = strip(word, suffix);
            for infinitive in ["ar", "er", "ir"] {
                if known(&with_ending(&stem, infinitive), dictionary) {
                    return true;
                }
            }
        }
    }

    // -ismo / -ista formations.
    for suffix in ["ismo", "ismos", "ista", "istas"] {
        if ends_with(word, suffix) && word.len() > suffix.len() + 2 {
            let stem = strip(word, suffix);
            if known(&stem, dictionary)
                || known(&with_ending(&stem, "o"), dictionary)
                || known(&with_ending(&stem, "a"), dictionary)
                || known(&with_ending(&stem, "ico"), dictionary)
                || known(&with_ending(&stem, "ar"), dictionary)
            {
                return true;
            }
        }
    }

    // Productive prefixes. Require a long enough remainder to avoid accepting
    // arbitrary short strings.
    const PREFIXES: &[&str] = &[
        "ultra", "anti", "auto", "metafic", "meta", "proto", "neo", "pan", "trans", "post", "pos",
        "pre", "sobre", "contra", "inter", "multi", "pluri", "semi", "cuasi", "extra", "intra",
        "retro", "ciber", "nano", "micro", "macro", "mono", "poli", "tele", "aero", "agro", "bio",
        "eco", "geo", "hidro", "foto", "radio", "electro", "termo", "gastro", "pro", "des", "re",
    ];
    for prefix in PREFIXES {
        if ends_with(word, prefix) {
            continue;
        }
        if word.len() > prefix.chars().count() + 3
            && word.starts_with(&prefix.chars().collect::<Vec<_>>()[..])
        {
            let remainder = strip_prefix(word, prefix);
            if known(&remainder, dictionary)
                || is_known_derivation(&remainder, dictionary, depth + 1)
            {
                return true;
            }
        }
    }

    // `co-` before a vowel (coocurrencia, cooficial).
    if word.len() > 5 && word[0] == 'c' && word[1] == 'o' {
        let remainder = &word[2..];
        if matches!(remainder.first(), Some('a' | 'e' | 'i' | 'o' | 'u')) {
            let remainder = remainder.to_vec();
            if known(&remainder, dictionary)
                || is_known_derivation(&remainder, dictionary, depth + 1)
            {
                return true;
            }
        }
    }

    // Compounds: centroccidental, centrosur, afroportugués...
    if word.len() >= 8 {
        for split in 3..word.len() - 3 {
            if known(&word[..split], dictionary)
                && (known(&word[split..], dictionary)
                    || is_known_derivation(&word[split..], dictionary, depth + 1))
            {
                return true;
            }
        }
    }

    false
}

/// Whether `word` is a plausible Spanish form: a known word, an inflection, a
/// derived form or a clitic form.
pub fn is_known_spanish_form(word: &[char], dictionary: &impl Dictionary) -> bool {
    let word = lower(word);
    known(&word, dictionary)
        || is_known_plural(&word, dictionary)
        || is_known_derivation(&word, dictionary, 0)
}

/// Whether an unknown token looks like a foreign word or a Latin/Greek title
/// rather than a Spanish typo. This is deliberately conservative: it is only
/// consulted for words that are absent from the dictionary.
pub fn is_likely_foreign(word: &[char]) -> bool {
    let word = lower(word);
    if word.len() < 2 {
        return false;
    }

    // Letters that Spanish does not use outside loanwords.
    if word
        .iter()
        .any(|c| matches!(c, 'w' | 'k' | 'ÿ' | 'æ' | 'œ'))
    {
        return true;
    }

    // Latin and Italian `qu` before a/o.
    for pair in word.windows(2) {
        if pair[0] == 'q'
            && pair[1] == 'u'
            && let Some(next) = word.get(2)
            && matches!(next, 'a' | 'o')
        {
            return true;
        }
    }

    // English `-ing` inside a Latin title such as `lingua`.
    if word.windows(3).any(|window| window == ['i', 'n', 'g']) {
        return true;
    }

    const FOREIGN_ENDINGS: &[&str] = &[
        "ing", "tion", "sion", "ment", "ness", "ity", "ics", "ware", "ship", "hood", "ful", "less",
        "ous", "ly", "ess", "ies", "age", "yer", "ise", "ize", "eau", "eaux", "eux", "oux", "ance",
        "ence", "ette", "ique", "oire", "eur", "euse", "gnon", "gnol", "ung", "heit", "keit",
        "schaft", "lich", "isch", "one", "ione", "zione", "ali", "ari", "nh", "lh", "ae", "oe",
        "anus", "tio", "ura", "ator", "um", "us", "ibus", "orum", "arum",
    ];
    FOREIGN_ENDINGS
        .iter()
        .any(|ending| ends_with(&word, ending))
}

#[cfg(test)]
mod tests {
    use super::{is_known_spanish_form, is_likely_foreign};
    use crate::spell::FstDictionary;

    fn chars(text: &str) -> Vec<char> {
        text.chars().collect()
    }

    #[test]
    fn accepts_productive_derivations() {
        let dictionary = FstDictionary::curated();
        for word in [
            "continuante",
            "fonémico",
            "televisoras",
            "cochinita",
            "enlistan",
        ] {
            assert!(
                is_known_spanish_form(&chars(word), &dictionary),
                "{word} should be accepted"
            );
        }
    }

    #[test]
    fn accepts_accented_verb_forms() {
        let dictionary = FstDictionary::curated();
        for word in [
            "archivó",
            "recaudó",
            "anticipaba",
            "especializó",
            "tituló",
            "enriquece",
            "agregador",
            "impulsora",
        ] {
            assert!(
                is_known_spanish_form(&chars(word), &dictionary),
                "{word} should be accepted"
            );
        }
    }

    #[test]
    fn accepts_clitic_forms() {
        let dictionary = FstDictionary::curated();
        for word in ["usándose", "rescatarle", "satirizándolos"] {
            assert!(
                is_known_spanish_form(&chars(word), &dictionary),
                "{word} should be accepted"
            );
        }
    }

    #[test]
    fn detects_latin_and_foreign_endings() {
        for word in [
            "lingua",
            "castellanus",
            "consecutio",
            "litteratura",
            "viator",
        ] {
            assert!(
                is_likely_foreign(&chars(word)),
                "{word} should look foreign"
            );
        }
    }

    #[test]
    fn does_not_treat_spanish_as_foreign() {
        for word in ["español", "prueba", "canción"] {
            assert!(!is_likely_foreign(&chars(word)), "{word} should be Spanish");
        }
    }
}
