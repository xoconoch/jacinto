use jacinto_core::linting::{LintGroup, Linter};
use jacinto_core::parsers::Markdown;
use jacinto_core::spell::FstDictionary;
use jacinto_core::{Dialect, Document};

/// Clean Spanish prose should not produce any lints.
///
/// This is the false-positive gate for the rule set. Add new clean samples
/// here when adding rules, and keep the budget at zero unless there is a
/// documented, deliberate exception.
const MAX_LINTS: usize = 0;

#[test]
fn clean_spanish_corpus_has_no_lints() {
    let dictionary = FstDictionary::curated();
    let mut linter = LintGroup::new_curated(dictionary.clone(), Dialect::Spain);
    let mut total = 0;

    for (name, source) in [
        ("manana", include_str!("corpus/manana.md")),
        ("viaje", include_str!("corpus/viaje.md")),
        ("tecnologia", include_str!("corpus/tecnologia.md")),
        ("receta", include_str!("corpus/receta.md")),
    ] {
        let document = Document::new(source, &Markdown::default(), &dictionary);
        let lints = linter.lint(&document);

        if !lints.is_empty() {
            eprintln!("{name}: {} lint(s)", lints.len());
            for lint in &lints {
                eprintln!("  {lint:?}");
            }
        }

        total += lints.len();
    }

    assert!(
        total <= MAX_LINTS,
        "clean corpus produced {total} lint(s), budget is {MAX_LINTS}"
    );
}
