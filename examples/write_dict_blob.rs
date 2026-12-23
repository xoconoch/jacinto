use jacinto::spell::MutableDictionary;
use std::path::Path;

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let word_list = std::fs::read_to_string(root.join("data/dictionary.es.dict")).unwrap();
    let annotations = std::fs::read_to_string(root.join("data/annotations.es.json")).unwrap();
    let dict = MutableDictionary::from_rune_files(&word_list, &annotations).unwrap();
    let bytes = bincode::serde::encode_to_vec(&dict, bincode::config::standard()).unwrap();
    let path = root.join("data/spanish_dictionary.bin");
    std::fs::write(&path, &bytes).unwrap();
    println!("wrote {} bytes to {}", bytes.len(), path.display());
}
