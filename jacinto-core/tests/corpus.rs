use std::fs;
use std::path::{Path, PathBuf};

use jacinto_core::linting::LintGroup;
use jacinto_core::parsers::Markdown;
use jacinto_core::spell::FstDictionary;
use jacinto_core::{Dialect, Document, TokenStringExt};

/// Zero-lint gate for hand-vetted clean Spanish prose.
const MAX_GOLD_LINTS: usize = 0;
/// Minimum size of the clean-prose regression corpus.
const MIN_GOLD_WORDS: usize = 10_000;

fn markdown_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();

    let Ok(entries) = fs::read_dir(dir) else {
        return files;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files.extend(markdown_files(&path));
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("md") {
            files.push(path);
        }
    }

    files.sort();
    files
}

#[test]
fn gold_corpus_has_no_lints() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus/gold");
    let files = markdown_files(&root);
    assert!(!files.is_empty(), "no corpus files found under {root:?}");

    let dictionary = FstDictionary::curated();
    let mut linter = LintGroup::new_curated(dictionary.clone(), Dialect::Spain);
    let mut total = 0;
    let mut words = 0;

    for path in &files {
        let source = fs::read_to_string(path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
        let document = Document::new(&source, &Markdown::default(), &dictionary);
        words += document.iter_words().count();

        let lints = linter.organized_lints(&document);
        let count: usize = lints.values().map(Vec::len).sum();
        if count > 0 {
            eprintln!(
                "{}: {count} lint(s)",
                path.file_name().unwrap().to_string_lossy()
            );
            for (rule, rule_lints) in &lints {
                for lint in rule_lints {
                    eprintln!("  {rule}: {lint:?}");
                }
            }
        }
        total += count;
    }

    assert!(
        words >= MIN_GOLD_WORDS,
        "gold corpus is too small: {words} words; minimum is {MIN_GOLD_WORDS}"
    );
    assert_eq!(
        total, MAX_GOLD_LINTS,
        "gold corpus produced {total} lint(s) across {words} words; budget is {MAX_GOLD_LINTS}"
    );
}
