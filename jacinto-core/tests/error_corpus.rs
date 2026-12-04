use std::fs;
use std::path::Path;

use jacinto_core::linting::{LintGroup, Suggestion};
use jacinto_core::parsers::Markdown;
use jacinto_core::spell::FstDictionary;
use jacinto_core::{Dialect, Document, Span};

#[derive(Debug)]
struct Case {
    rule: String,
    wrong: String,
    right: String,
}

fn cases() -> Vec<Case> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/corpus/error/cases.tsv");
    let source = fs::read_to_string(path).expect("error corpus cases");
    source
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|line| {
            let mut parts = line.splitn(3, '\t');
            Case {
                rule: parts.next().unwrap_or_default().to_owned(),
                wrong: parts.next().unwrap_or_default().to_owned(),
                right: parts.next().unwrap_or_default().to_owned(),
            }
        })
        .collect()
}

fn apply_rule_suggestions(
    wrong: &str,
    rule_lints: &[jacinto_core::linting::Lint],
) -> Option<String> {
    let mut chars: Vec<char> = wrong.chars().collect();
    let mut edits: Vec<(Span<char>, &Suggestion)> = rule_lints
        .iter()
        .filter_map(|lint| {
            lint.suggestions
                .first()
                .map(|suggestion| (lint.span, suggestion))
        })
        .collect();
    edits.sort_by_key(|(span, _)| std::cmp::Reverse(span.start));
    for (span, suggestion) in edits {
        suggestion.apply(span, &mut chars);
    }
    Some(chars.into_iter().collect())
}

#[test]
fn error_corpus_is_detected_and_corrected() {
    let dictionary = FstDictionary::curated();
    let mut linter = LintGroup::new_curated(dictionary.clone(), Dialect::Spain);
    let cases = cases();
    assert!(cases.len() >= 50, "error corpus is too small");
    let mut failures = Vec::new();

    for case in cases {
        let document = Document::new(&case.wrong, &Markdown::default(), &dictionary);
        let lints = linter.organized_lints(&document);
        let Some(rule_lints) = lints.get(&case.rule) else {
            failures.push(format!("{}: no lint for {:?}", case.rule, case.wrong));
            continue;
        };
        if rule_lints.is_empty() {
            failures.push(format!(
                "{}: empty lint set for {:?}",
                case.rule, case.wrong
            ));
            continue;
        }

        if case.right.is_empty() {
            continue;
        }

        let corrected = apply_rule_suggestions(&case.wrong, rule_lints).unwrap_or_default();
        if corrected != case.right {
            failures.push(format!(
                "{}: {:?} produced {:?}, expected {:?}",
                case.rule, case.wrong, corrected, case.right
            ));
            continue;
        }

        let corrected_doc = Document::new(&case.right, &Markdown::default(), &dictionary);
        let corrected_lints: usize = linter
            .organized_lints(&corrected_doc)
            .values()
            .map(Vec::len)
            .sum();
        if corrected_lints != 0 {
            failures.push(format!(
                "{}: corrected sentence still produces {corrected_lints} lint(s): {:?}",
                case.rule, case.right
            ));
        }
    }

    assert!(
        failures.is_empty(),
        "{} error-corpus failure(s):\n{}",
        failures.len(),
        failures.join("\n")
    );
}
