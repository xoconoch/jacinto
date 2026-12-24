use std::str::FromStr;

use esmorph::Dictionary as MorphDictionary;
use jacinto::pos::UPOS;
use jacinto::spell::{Dictionary, MorphAnalysis, MutableDictionary, encode_word_entries};
use jacinto::{
    CharString, CharStringExt, DictWordMetadata, Gender, GrammaticalNumber, Mood,
    NonFiniteVerbForm, Person, Tense,
};
use std::path::Path;

fn analyses_for(dict: &MorphDictionary, word: &str) -> Vec<MorphAnalysis> {
    let mut out = Vec::new();
    for analysis in dict.analyze(word) {
        let Some(tag) = dict.ud_tag(analysis.ud) else {
            continue;
        };
        let Ok(pos) = UPOS::from_str(tag.pos()) else {
            continue;
        };
        let gender = match tag.feat("Gender") {
            Some("Masc") => Some(Gender::Masculine),
            Some("Fem") => Some(Gender::Feminine),
            _ => None,
        };
        let number = match tag.feat("Number") {
            Some("Sing") => Some(GrammaticalNumber::Singular),
            Some("Plur") => Some(GrammaticalNumber::Plural),
            _ => None,
        };
        let person = match tag.feat("Person") {
            Some("1") => Some(Person::First),
            Some("2") => Some(Person::Second),
            Some("3") => Some(Person::Third),
            _ => None,
        };
        let mood = match tag.feat("Mood") {
            Some("Ind") => Some(Mood::Indicative),
            Some("Sub") => Some(Mood::Subjunctive),
            Some("Imp") => Some(Mood::Imperative),
            Some("Cnd") => Some(Mood::Conditional),
            _ => None,
        };
        let tense = match tag.feat("Tense") {
            Some("Pres") => Some(Tense::Present),
            Some("Past") => Some(Tense::Preterite),
            Some("Imp") => Some(Tense::Imperfect),
            Some("Fut") => Some(Tense::Future),
            _ => None,
        };
        let non_finite = match tag.feat("VerbForm") {
            Some("Inf") => Some(NonFiniteVerbForm::Infinitive),
            Some("Ger") => Some(NonFiniteVerbForm::Gerund),
            Some("Part") => Some(NonFiniteVerbForm::PastParticiple),
            _ => None,
        };
        let candidate = MorphAnalysis {
            pos: Some(pos),
            gender,
            number,
            person,
            mood,
            tense,
            non_finite,
        };
        if !out.contains(&candidate) {
            out.push(candidate);
            if out.len() == 8 {
                break;
            }
        }
    }
    out
}

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let word_list = std::fs::read_to_string(root.join("data/dictionary.es.dict")).unwrap();
    let annotations = std::fs::read_to_string(root.join("data/annotations.es.json")).unwrap();
    let dict = MutableDictionary::from_rune_files(&word_list, &annotations).unwrap();
    let morph = MorphDictionary::bundled().unwrap();
    let mut entries: Vec<(CharString, DictWordMetadata, Vec<MorphAnalysis>)> = dict
        .words_iter()
        .filter_map(|word| {
            let metadata = dict.get_word_metadata(word)?.into_owned();
            let spelling: String = word.iter().collect();
            let analyses = analyses_for(&morph, &spelling);
            Some((word.iter().copied().collect(), metadata, analyses))
        })
        .collect();
    entries.sort_unstable_by_key(|(word, _, _)| word.to_lower().to_vec());
    let mut builder = fst::MapBuilder::memory();
    for (index, (word, _, _)) in entries.iter().enumerate() {
        let key: String = word.to_lower().iter().collect();
        builder.insert(key, index as u64).unwrap();
    }
    let fst_bytes = builder.into_inner().unwrap();
    let words: Vec<_> = entries
        .iter()
        .map(|(word, metadata, _)| (word.clone(), metadata.clone()))
        .collect();
    let analyses: Vec<_> = entries
        .into_iter()
        .map(|(_, _, analyses)| analyses)
        .collect();
    let word_bytes = encode_word_entries(&words, &analyses);
    let data = root.join("data");
    std::fs::write(data.join("spanish_fst.bin"), &fst_bytes).unwrap();
    std::fs::write(data.join("spanish_words.bin"), &word_bytes).unwrap();
    println!(
        "words={} fst={} words_bin={}",
        words.len(),
        fst_bytes.len(),
        word_bytes.len()
    );
}
