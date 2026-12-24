use std::fs;
use std::path::{Path, PathBuf};

use std::io::Cursor;

use zopfli::Format;

fn compress_bytes(bytes: &[u8], destination: &Path) {
    let file = fs::File::create(destination)
        .unwrap_or_else(|e| panic!("create {}: {e}", destination.display()));
    let options = zopfli::Options {
        iteration_count: std::num::NonZeroU64::new(5).unwrap(),
        ..Default::default()
    };
    zopfli::compress(options, Format::Deflate, Cursor::new(bytes), file).unwrap();
}

fn compress(source: &Path, destination: &Path) {
    let bytes = fs::read(source).unwrap_or_else(|e| panic!("read {}: {e}", source.display()));
    compress_bytes(&bytes, destination);
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let data = root.join("data");

    let assets = [
        "spanish_words.bin",
        "spanish_fst.bin",
        "spanish_accent_lexicon.tsv",
        "spanish_subjunctive_map.tsv",
        "spanish_conditional_subjunctive.tsv",
        "spanish_gerund_map.tsv",
        "spanish_periphrasis.tsv",
        "spanish_ser_estar.tsv",
        "default_config.json",
    ];

    for name in assets {
        let source = data.join(name);
        println!("cargo:rerun-if-changed={}", source.display());
        compress(&source, &out.join(format!("{name}.deflate")));
    }

    let dictionary = fs::read_to_string(data.join("dictionary.es.dict")).unwrap();
    let mut annotations = String::new();
    for line in dictionary.lines().skip(1) {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let annotation = line.split_once('/').map(|(_, annot)| annot).unwrap_or("");
        annotations.push_str(annotation);
        annotations.push('\n');
    }
    compress_bytes(
        annotations.as_bytes(),
        &out.join("annotations.es.txt.deflate"),
    );

    // Emit compact non-PIE executables so the final binaries do not carry a
    // large dynamic relocation table.
    for bin in ["jacinto-ls", "jacinto-cli"] {
        println!("cargo:rustc-link-arg-bin={bin}=-no-pie");
    }
}
