use jacinto_core::CharStringExt;
use jacinto_core::spell::{Dictionary, MutableDictionary};
use std::path::Path;

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let word_list = std::fs::read_to_string(root.join("dictionary.es.dict")).unwrap();
    let annotations = std::fs::read_to_string(root.join("annotations.es.json")).unwrap();
    let dict = MutableDictionary::from_rune_files(&word_list, &annotations).unwrap();
    let mut words: Vec<(Vec<char>, jacinto_core::DictWordMetadata)> = dict
        .words_iter()
        .filter_map(|word| {
            let meta = dict.get_word_metadata(word)?.into_owned();
            Some((word.to_vec(), meta))
        })
        .collect();
    words.sort_unstable_by_key(|(word, _)| word.to_lower().to_vec());
    let mut builder = fst::MapBuilder::memory();
    for (index, (word, _)) in words.iter().enumerate() {
        let key: String = word.to_lower().iter().collect();
        builder.insert(key, index as u64).unwrap();
    }
    let fst_bytes = builder.into_inner().unwrap();
    let word_bytes = bincode::serde::encode_to_vec(&words, bincode::config::standard()).unwrap();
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
