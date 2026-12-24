//! Compact, deterministic encoding for the curated dictionary word table.
//!
//! The on-disk table is compressed separately; this layer removes the fixed
//! bincode overhead of the many `Option` fields in [`DictWordMetadata`].

use hashbrown::HashMap;

use crate::DictWordMetadata;
use crate::dict_word_metadata::AffixData;
use crate::pos::brill::UPOS;
use crate::spell::WordId;
use crate::{
    AdjectiveData, AdverbData, CharString, ConjunctionData, Degree, DeterminerData, DialectFlags,
    Gender, GrammaticalNumber, Mood, NonFiniteVerbForm, NounData, OrthFlags, Person, PronounData,
    SpanishVerbData, Tense, VerbData, VerbFormFlags,
};

/// One morphological reading of a curated word, in priority order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct MorphAnalysis {
    pub pos: Option<UPOS>,
    pub gender: Option<Gender>,
    pub number: Option<GrammaticalNumber>,
    pub person: Option<Person>,
    pub mood: Option<Mood>,
    pub tense: Option<Tense>,
    pub non_finite: Option<NonFiniteVerbForm>,
}

fn encode_analysis(analysis: &MorphAnalysis) -> u64 {
    upos_code(analysis.pos)
        | gender_code(analysis.gender) << 5
        | number_code(analysis.number) << 7
        | person_code(analysis.person) << 9
        | mood_code(analysis.mood) << 11
        | tense_code(analysis.tense) << 14
        | non_finite_code(analysis.non_finite) << 17
}

fn decode_analysis(value: u64) -> MorphAnalysis {
    MorphAnalysis {
        pos: decode_upos(value & 0b11111),
        gender: decode_gender((value >> 5) & 0b11),
        number: decode_number((value >> 7) & 0b11),
        person: decode_person((value >> 9) & 0b11),
        mood: decode_mood((value >> 11) & 0b111),
        tense: decode_tense((value >> 14) & 0b111),
        non_finite: decode_non_finite((value >> 17) & 0b11),
    }
}

fn write_varint(out: &mut Vec<u8>, mut value: u64) {
    while value >= 0x80 {
        out.push((value as u8) | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

fn read_varint(input: &[u8], cursor: &mut usize) -> u64 {
    let mut value = 0u64;
    let mut shift = 0u32;
    loop {
        let byte = *input.get(*cursor).expect("truncated dictionary blob");
        *cursor += 1;
        value |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return value;
        }
        shift += 7;
        assert!(shift < 64, "invalid varint in dictionary blob");
    }
}

fn opt_bool_code(value: Option<bool>) -> u64 {
    match value {
        None => 0,
        Some(false) => 1,
        Some(true) => 2,
    }
}

fn decode_opt_bool(code: u64) -> Option<bool> {
    match code {
        0 => None,
        1 => Some(false),
        2 => Some(true),
        _ => panic!("invalid optional bool in dictionary blob"),
    }
}

fn gender_code(value: Option<Gender>) -> u64 {
    match value {
        None => 0,
        Some(Gender::Masculine) => 1,
        Some(Gender::Feminine) => 2,
    }
}

fn decode_gender(code: u64) -> Option<Gender> {
    match code {
        0 => None,
        1 => Some(Gender::Masculine),
        2 => Some(Gender::Feminine),
        _ => panic!("invalid gender in dictionary blob"),
    }
}

fn number_code(value: Option<GrammaticalNumber>) -> u64 {
    match value {
        None => 0,
        Some(GrammaticalNumber::Singular) => 1,
        Some(GrammaticalNumber::Plural) => 2,
    }
}

fn decode_number(code: u64) -> Option<GrammaticalNumber> {
    match code {
        0 => None,
        1 => Some(GrammaticalNumber::Singular),
        2 => Some(GrammaticalNumber::Plural),
        _ => panic!("invalid number in dictionary blob"),
    }
}

fn person_code(value: Option<Person>) -> u64 {
    match value {
        None => 0,
        Some(Person::First) => 1,
        Some(Person::Second) => 2,
        Some(Person::Third) => 3,
    }
}

fn decode_person(code: u64) -> Option<Person> {
    match code {
        0 => None,
        1 => Some(Person::First),
        2 => Some(Person::Second),
        3 => Some(Person::Third),
        _ => panic!("invalid person in dictionary blob"),
    }
}

fn degree_code(value: Option<Degree>) -> u64 {
    match value {
        None => 0,
        Some(Degree::Positive) => 1,
        Some(Degree::Comparative) => 2,
        Some(Degree::Superlative) => 3,
    }
}

fn decode_degree(code: u64) -> Option<Degree> {
    match code {
        0 => None,
        1 => Some(Degree::Positive),
        2 => Some(Degree::Comparative),
        3 => Some(Degree::Superlative),
        _ => panic!("invalid degree in dictionary blob"),
    }
}

fn non_finite_code(value: Option<NonFiniteVerbForm>) -> u64 {
    match value {
        None => 0,
        Some(NonFiniteVerbForm::Infinitive) => 1,
        Some(NonFiniteVerbForm::Gerund) => 2,
        Some(NonFiniteVerbForm::PastParticiple) => 3,
    }
}

fn decode_non_finite(code: u64) -> Option<NonFiniteVerbForm> {
    match code {
        0 => None,
        1 => Some(NonFiniteVerbForm::Infinitive),
        2 => Some(NonFiniteVerbForm::Gerund),
        3 => Some(NonFiniteVerbForm::PastParticiple),
        _ => panic!("invalid non-finite form in dictionary blob"),
    }
}

fn mood_code(value: Option<Mood>) -> u64 {
    match value {
        None => 0,
        Some(Mood::Indicative) => 1,
        Some(Mood::Subjunctive) => 2,
        Some(Mood::Imperative) => 3,
        Some(Mood::Conditional) => 4,
    }
}

fn decode_mood(code: u64) -> Option<Mood> {
    match code {
        0 => None,
        1 => Some(Mood::Indicative),
        2 => Some(Mood::Subjunctive),
        3 => Some(Mood::Imperative),
        4 => Some(Mood::Conditional),
        _ => panic!("invalid mood in dictionary blob"),
    }
}

fn tense_code(value: Option<Tense>) -> u64 {
    match value {
        None => 0,
        Some(Tense::Present) => 1,
        Some(Tense::Preterite) => 2,
        Some(Tense::Imperfect) => 3,
        Some(Tense::Future) => 4,
    }
}

fn decode_tense(code: u64) -> Option<Tense> {
    match code {
        0 => None,
        1 => Some(Tense::Present),
        2 => Some(Tense::Preterite),
        3 => Some(Tense::Imperfect),
        4 => Some(Tense::Future),
        _ => panic!("invalid tense in dictionary blob"),
    }
}

fn upos_code(value: Option<UPOS>) -> u64 {
    match value {
        None => 0,
        Some(UPOS::ADJ) => 1,
        Some(UPOS::ADP) => 2,
        Some(UPOS::ADV) => 3,
        Some(UPOS::AUX) => 4,
        Some(UPOS::CCONJ) => 5,
        Some(UPOS::DET) => 6,
        Some(UPOS::INTJ) => 7,
        Some(UPOS::NOUN) => 8,
        Some(UPOS::NUM) => 9,
        Some(UPOS::PART) => 10,
        Some(UPOS::PRON) => 11,
        Some(UPOS::PROPN) => 12,
        Some(UPOS::PUNCT) => 13,
        Some(UPOS::SCONJ) => 14,
        Some(UPOS::SYM) => 15,
        Some(UPOS::VERB) => 16,
    }
}

fn decode_upos(code: u64) -> Option<UPOS> {
    match code {
        0 => None,
        1 => Some(UPOS::ADJ),
        2 => Some(UPOS::ADP),
        3 => Some(UPOS::ADV),
        4 => Some(UPOS::AUX),
        5 => Some(UPOS::CCONJ),
        6 => Some(UPOS::DET),
        7 => Some(UPOS::INTJ),
        8 => Some(UPOS::NOUN),
        9 => Some(UPOS::NUM),
        10 => Some(UPOS::PART),
        11 => Some(UPOS::PRON),
        12 => Some(UPOS::PROPN),
        13 => Some(UPOS::PUNCT),
        14 => Some(UPOS::SCONJ),
        15 => Some(UPOS::SYM),
        16 => Some(UPOS::VERB),
        _ => panic!("invalid UPOS in dictionary blob"),
    }
}

fn encode_spanish_verb(data: &SpanishVerbData) -> u64 {
    non_finite_code(data.non_finite)
        | mood_code(data.mood) << 2
        | tense_code(data.tense) << 5
        | person_code(data.person) << 8
        | number_code(data.number) << 10
}

fn decode_spanish_verb(value: u64) -> SpanishVerbData {
    SpanishVerbData {
        non_finite: decode_non_finite(value & 0b11),
        mood: decode_mood((value >> 2) & 0b111),
        tense: decode_tense((value >> 5) & 0b111),
        person: decode_person((value >> 8) & 0b11),
        number: decode_number((value >> 10) & 0b11),
    }
}

fn encode_metadata(meta: &DictWordMetadata, out: &mut Vec<u8>) {
    let mut header = 0u64;
    if meta.noun.is_some() {
        header |= 1 << 0;
    }
    if meta.pronoun.is_some() {
        header |= 1 << 1;
    }
    if meta.verb.is_some() {
        header |= 1 << 2;
    }
    if meta.adjective.is_some() {
        header |= 1 << 3;
    }
    if meta.adverb.is_some() {
        header |= 1 << 4;
    }
    if meta.conjunction.is_some() {
        header |= 1 << 5;
    }
    if meta.determiner.is_some() {
        header |= 1 << 6;
    }
    if meta.affix.is_some() {
        header |= 1 << 7;
    }
    header |= gender_code(meta.gender) << 8;
    header |= number_code(meta.grammatical_number) << 10;
    if meta.preposition {
        header |= 1 << 12;
    }
    header |= opt_bool_code(meta.swear) << 13;
    header |= opt_bool_code(meta.np_member) << 15;
    header |= upos_code(meta.pos_tag) << 17;
    if meta.common {
        header |= 1 << 22;
    }
    if meta.derived_from.is_some() {
        header |= 1 << 23;
    }
    write_varint(out, header);
    write_varint(out, u64::from(meta.dialects.bits()));
    write_varint(out, u64::from(meta.orth_info.bits()));
    if let Some(id) = meta.derived_from {
        out.extend_from_slice(&id.raw_hash().to_le_bytes());
    }

    if let Some(n) = meta.noun {
        let packed = opt_bool_code(n.is_proper)
            | opt_bool_code(n.is_singular) << 2
            | opt_bool_code(n.is_plural) << 4
            | opt_bool_code(n.is_countable) << 6
            | opt_bool_code(n.is_mass) << 8
            | opt_bool_code(n.is_possessive) << 10;
        write_varint(out, packed);
    }
    if let Some(p) = meta.pronoun {
        let packed = opt_bool_code(p.is_personal)
            | opt_bool_code(p.is_singular) << 2
            | opt_bool_code(p.is_plural) << 4
            | opt_bool_code(p.is_possessive) << 6
            | opt_bool_code(p.is_reflexive) << 8
            | person_code(p.person) << 10
            | opt_bool_code(p.is_subject) << 12
            | opt_bool_code(p.is_object) << 14;
        write_varint(out, packed);
    }
    if let Some(v) = meta.verb {
        let forms = match v.verb_forms {
            None => 0,
            Some(flags) => u64::from(flags.bits()) + 1,
        };
        let packed = opt_bool_code(v.is_linking)
            | opt_bool_code(v.is_auxiliary) << 2
            | u64::from(v.spanish.is_some()) << 4
            | v.spanish.map_or(0, |s| encode_spanish_verb(&s)) << 5;
        write_varint(out, packed);
        write_varint(out, forms);
    }
    if let Some(a) = meta.adjective {
        write_varint(out, degree_code(a.degree));
    }
    if let Some(a) = meta.adverb {
        let packed = opt_bool_code(a.is_manner)
            | opt_bool_code(a.is_frequency) << 2
            | opt_bool_code(a.is_degree) << 4;
        write_varint(out, packed);
    }
    if meta.conjunction.is_some() {
        // Zero-sized marker; the presence bit in the header carries the value.
    }
    if let Some(d) = meta.determiner {
        let packed = opt_bool_code(d.is_demonstrative)
            | opt_bool_code(d.is_possessive) << 2
            | opt_bool_code(d.is_quantifier) << 4;
        write_varint(out, packed);
    }
    if let Some(a) = meta.affix {
        let packed = opt_bool_code(a.is_prefix) | opt_bool_code(a.is_suffix) << 2;
        write_varint(out, packed);
    }
}

fn decode_metadata(input: &[u8], cursor: &mut usize) -> DictWordMetadata {
    let header = read_varint(input, cursor);
    let dialects = DialectFlags::from_bits_retain(read_varint(input, cursor) as u16);
    let orth_info = OrthFlags::from_bits_retain(read_varint(input, cursor) as u16);
    let derived_from = if header & (1 << 23) != 0 {
        let mut bytes = [0u8; 8];
        bytes.copy_from_slice(&input[*cursor..*cursor + 8]);
        *cursor += 8;
        Some(WordId::from_raw_hash(u64::from_le_bytes(bytes)))
    } else {
        None
    };

    let mut meta = DictWordMetadata {
        gender: decode_gender((header >> 8) & 0b11),
        grammatical_number: decode_number((header >> 10) & 0b11),
        preposition: header & (1 << 12) != 0,
        swear: decode_opt_bool((header >> 13) & 0b11),
        np_member: decode_opt_bool((header >> 15) & 0b11),
        pos_tag: decode_upos((header >> 17) & 0b11111),
        dialects,
        orth_info,
        common: header & (1 << 22) != 0,
        derived_from,
        ..Default::default()
    };

    if header & (1 << 0) != 0 {
        let packed = read_varint(input, cursor);
        meta.noun = Some(NounData {
            is_proper: decode_opt_bool(packed & 0b11),
            is_singular: decode_opt_bool((packed >> 2) & 0b11),
            is_plural: decode_opt_bool((packed >> 4) & 0b11),
            is_countable: decode_opt_bool((packed >> 6) & 0b11),
            is_mass: decode_opt_bool((packed >> 8) & 0b11),
            is_possessive: decode_opt_bool((packed >> 10) & 0b11),
        });
    }
    if header & (1 << 1) != 0 {
        let packed = read_varint(input, cursor);
        meta.pronoun = Some(PronounData {
            is_personal: decode_opt_bool(packed & 0b11),
            is_singular: decode_opt_bool((packed >> 2) & 0b11),
            is_plural: decode_opt_bool((packed >> 4) & 0b11),
            is_possessive: decode_opt_bool((packed >> 6) & 0b11),
            is_reflexive: decode_opt_bool((packed >> 8) & 0b11),
            person: decode_person((packed >> 10) & 0b11),
            is_subject: decode_opt_bool((packed >> 12) & 0b11),
            is_object: decode_opt_bool((packed >> 14) & 0b11),
        });
    }
    if header & (1 << 2) != 0 {
        let packed = read_varint(input, cursor);
        let forms = read_varint(input, cursor);
        meta.verb = Some(VerbData {
            is_linking: decode_opt_bool(packed & 0b11),
            is_auxiliary: decode_opt_bool((packed >> 2) & 0b11),
            verb_forms: if forms == 0 {
                None
            } else {
                Some(VerbFormFlags::from_bits_retain((forms - 1) as u32))
            },
            spanish: if packed & (1 << 4) != 0 {
                Some(decode_spanish_verb(packed >> 5))
            } else {
                None
            },
        });
    }
    if header & (1 << 3) != 0 {
        meta.adjective = Some(AdjectiveData {
            degree: decode_degree(read_varint(input, cursor)),
        });
    }
    if header & (1 << 4) != 0 {
        let packed = read_varint(input, cursor);
        meta.adverb = Some(AdverbData {
            is_manner: decode_opt_bool(packed & 0b11),
            is_frequency: decode_opt_bool((packed >> 2) & 0b11),
            is_degree: decode_opt_bool((packed >> 4) & 0b11),
        });
    }
    if header & (1 << 5) != 0 {
        meta.conjunction = Some(ConjunctionData {});
    }
    if header & (1 << 6) != 0 {
        let packed = read_varint(input, cursor);
        meta.determiner = Some(DeterminerData {
            is_demonstrative: decode_opt_bool(packed & 0b11),
            is_possessive: decode_opt_bool((packed >> 2) & 0b11),
            is_quantifier: decode_opt_bool((packed >> 4) & 0b11),
        });
    }
    if header & (1 << 7) != 0 {
        let packed = read_varint(input, cursor);
        meta.affix = Some(AffixData {
            is_prefix: decode_opt_bool(packed & 0b11),
            is_suffix: decode_opt_bool((packed >> 2) & 0b11),
        });
    }

    meta
}

/// Encode word entries in sorted order using the compact curated table format.
pub fn encode_word_entries(
    words: &[(CharString, DictWordMetadata)],
    analyses: &[Vec<MorphAnalysis>],
) -> Vec<u8> {
    assert_eq!(words.len(), analyses.len());

    let mut frequencies = HashMap::<MorphAnalysis, u64>::new();
    for candidates in analyses {
        for candidate in candidates {
            *frequencies.entry(*candidate).or_default() += 1;
        }
    }
    let mut palette: Vec<(u64, MorphAnalysis)> = frequencies
        .into_iter()
        .map(|(analysis, count)| (count, analysis))
        .collect();
    palette.sort_unstable_by(|a, b| {
        b.0.cmp(&a.0)
            .then_with(|| encode_analysis(&a.1).cmp(&encode_analysis(&b.1)))
    });
    let palette_analyses: Vec<MorphAnalysis> = palette.iter().map(|(_, a)| *a).collect();
    let palette_index: HashMap<MorphAnalysis, u32> = palette_analyses
        .iter()
        .enumerate()
        .map(|(index, analysis)| (*analysis, index as u32))
        .collect();

    let mut out = Vec::new();
    write_varint(&mut out, words.len() as u64);

    // Front-code the sorted spellings to share common prefixes.
    let mut previous = Vec::<u8>::new();
    for (word, _) in words {
        let spelling: String = word.iter().collect();
        let spelling = spelling.as_bytes();
        let common = previous
            .iter()
            .zip(spelling)
            .take_while(|(a, b)| a == b)
            .count();
        let suffix = &spelling[common..];
        write_varint(&mut out, common as u64);
        write_varint(&mut out, suffix.len() as u64);
        out.extend_from_slice(suffix);
        previous.clear();
        previous.extend_from_slice(spelling);
    }

    // Keep metadata together so DEFLATE sees homogeneous streams.
    for (_, metadata) in words {
        encode_metadata(metadata, &mut out);
    }

    write_varint(&mut out, palette_analyses.len() as u64);
    for analysis in &palette_analyses {
        write_varint(&mut out, encode_analysis(analysis));
    }
    for candidates in analyses {
        write_varint(&mut out, candidates.len() as u64);
        for candidate in candidates {
            write_varint(&mut out, u64::from(palette_index[candidate]));
        }
    }
    out
}

/// Decode the compact curated table format.
pub fn decode_word_entries(
    input: &[u8],
) -> (Vec<(CharString, DictWordMetadata)>, Vec<Vec<MorphAnalysis>>) {
    let mut cursor = 0;
    let count = read_varint(input, &mut cursor) as usize;

    let mut spellings = Vec::with_capacity(count);
    let mut previous = Vec::<u8>::new();
    for _ in 0..count {
        let common = read_varint(input, &mut cursor) as usize;
        let suffix_len = read_varint(input, &mut cursor) as usize;
        let suffix = &input[cursor..cursor + suffix_len];
        cursor += suffix_len;
        previous.truncate(common);
        previous.extend_from_slice(suffix);
        let text = std::str::from_utf8(&previous).expect("invalid UTF-8 in dictionary blob");
        spellings.push(text.chars().collect::<CharString>());
    }

    let mut words = Vec::with_capacity(count);
    for spelling in spellings {
        let metadata = decode_metadata(input, &mut cursor);
        words.push((spelling, metadata));
    }

    let palette_len = read_varint(input, &mut cursor) as usize;
    let mut palette = Vec::with_capacity(palette_len);
    for _ in 0..palette_len {
        palette.push(decode_analysis(read_varint(input, &mut cursor)));
    }
    let mut analyses = Vec::with_capacity(count);
    for _ in 0..count {
        let candidates = read_varint(input, &mut cursor) as usize;
        let mut list = Vec::with_capacity(candidates);
        for _ in 0..candidates {
            let index = read_varint(input, &mut cursor) as usize;
            list.push(palette[index]);
        }
        analyses.push(list);
    }
    assert_eq!(cursor, input.len(), "trailing data in dictionary blob");
    (words, analyses)
}

#[cfg(test)]
mod tests {
    use super::{MorphAnalysis, decode_word_entries, encode_word_entries};
    use crate::DictWordMetadata;
    use crate::dict_word_metadata::AffixData;
    use crate::pos::brill::UPOS;
    use crate::spell::WordId;
    use crate::{
        AdjectiveData, AdverbData, Degree, DeterminerData, DialectFlags, Gender, GrammaticalNumber,
        Mood, NonFiniteVerbForm, NounData, OrthFlags, Person, PronounData, SpanishVerbData, Tense,
        VerbData, VerbFormFlags,
    };

    #[test]
    fn round_trips_metadata() {
        let entries: Vec<_> = vec![
            (
                "casa".chars().collect(),
                DictWordMetadata {
                    noun: Some(NounData {
                        is_proper: Some(false),
                        is_singular: Some(true),
                        is_plural: Some(false),
                        is_countable: Some(true),
                        is_mass: Some(false),
                        is_possessive: Some(false),
                    }),
                    gender: Some(Gender::Feminine),
                    grammatical_number: Some(GrammaticalNumber::Singular),
                    dialects: DialectFlags::SPAIN,
                    orth_info: OrthFlags::LOWERCASE,
                    common: true,
                    pos_tag: Some(UPOS::NOUN),
                    np_member: Some(true),
                    ..Default::default()
                },
            ),
            (
                "hablaba".chars().collect(),
                DictWordMetadata {
                    verb: Some(VerbData {
                        is_linking: Some(false),
                        is_auxiliary: Some(false),
                        verb_forms: Some(VerbFormFlags::LEMMA),
                        spanish: Some(SpanishVerbData {
                            non_finite: Some(NonFiniteVerbForm::Infinitive),
                            mood: Some(Mood::Indicative),
                            tense: Some(Tense::Imperfect),
                            person: Some(Person::First),
                            number: Some(GrammaticalNumber::Singular),
                        }),
                    }),
                    pronoun: Some(PronounData {
                        is_personal: Some(true),
                        is_singular: Some(true),
                        is_plural: Some(false),
                        is_possessive: Some(false),
                        is_reflexive: Some(false),
                        person: Some(Person::Third),
                        is_subject: Some(true),
                        is_object: Some(false),
                    }),
                    adjective: Some(AdjectiveData {
                        degree: Some(Degree::Comparative),
                    }),
                    adverb: Some(AdverbData {
                        is_manner: Some(true),
                        is_frequency: Some(false),
                        is_degree: None,
                    }),
                    determiner: Some(DeterminerData {
                        is_demonstrative: Some(true),
                        is_possessive: Some(false),
                        is_quantifier: Some(false),
                    }),
                    affix: Some(AffixData {
                        is_prefix: Some(true),
                        is_suffix: Some(false),
                    }),
                    derived_from: Some(WordId::from_word_str("hablar")),
                    ..Default::default()
                },
            ),
        ];

        let analyses = vec![
            vec![MorphAnalysis {
                pos: Some(UPOS::NOUN),
                gender: Some(Gender::Feminine),
                number: Some(GrammaticalNumber::Singular),
                ..Default::default()
            }],
            vec![],
        ];
        let encoded = encode_word_entries(&entries, &analyses);
        let (decoded, decoded_analyses) = decode_word_entries(&encoded);
        assert_eq!(decoded, entries);
        assert_eq!(decoded_analyses, analyses);
    }
}
