use jacinto_core::spell::MutableDictionary;
use std::path::Path;

fn main() {
    let dict = MutableDictionary::curated();
    let bytes = bincode::serde::encode_to_vec(&*dict, bincode::config::standard()).unwrap();
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/spanish_dictionary.bin");
    std::fs::write(&path, &bytes).unwrap();
    println!("wrote {} bytes to {}", bytes.len(), path.display());
}
