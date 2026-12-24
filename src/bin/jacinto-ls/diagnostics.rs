#![allow(clippy::disallowed_types, reason = "LSP diagnostics use a JSON map")]

use jacinto::linting::{Lint, Suggestion};
use jacinto::{CharStringExt, Document};
use serde_json::{Map, Value, json};

use crate::config::{CodeActionConfig, DiagnosticSeverity};
use crate::lsp::Uri;
use crate::pos_conv::span_to_range;

pub fn lints_to_diagnostics<'a>(
    source: &[char],
    lints: impl IntoIterator<Item = (&'a str, &'a [Lint])>,
    severity: DiagnosticSeverity,
) -> Vec<Value> {
    lints
        .into_iter()
        .flat_map(|(origin_tag, lints)| {
            lints
                .iter()
                .map(|lint| lint_to_diagnostic(lint, source, origin_tag, severity))
        })
        .collect()
}

pub fn lint_to_code_actions<'a>(
    lint: &'a Lint,
    uri: &'a Uri,
    document: &Document,
    config: &CodeActionConfig,
) -> Vec<Value> {
    let mut results = Vec::new();
    let source = document.get_source();

    results.extend(lint.suggestions.iter().flat_map(|suggestion| {
        let range = span_to_range(source, lint.span);

        let replace_string = match suggestion {
            Suggestion::ReplaceWith(with) => with.iter().collect(),
            Suggestion::Remove => String::new(),
            Suggestion::InsertAfter(with) => {
                format!("{}{}", lint.get_str(source), with.to_string())
            }
        };

        let mut changes = Map::new();
        changes.insert(
            uri.to_string(),
            Value::Array(vec![json!({
                "range": range,
                "newText": replace_string,
            })]),
        );

        Some(json!({
            "title": suggestion.to_string(),
            "kind": "quickfix",
            "edit": { "changes": changes },
        }))
    }));

    results.push(json!({
        "title": "Ignorar el aviso de Jacinto.",
        "command": "JacintoIgnoreLint",
        "arguments": [uri.to_string(), serde_json::to_value(lint).unwrap()],
    }));

    if lint.lint_kind.is_spelling() {
        let orig = lint.get_str(source);

        results.push(json!({
            "title": format!("Añadir «{orig}» al diccionario de usuario."),
            "command": "JacintoAddToUserDict",
            "arguments": [orig.clone(), uri.to_string()],
        }));

        results.push(json!({
            "title": format!("Añadir «{orig}» al diccionario del espacio de trabajo."),
            "command": "JacintoAddToWSDict",
            "arguments": [orig.clone(), uri.to_string()],
        }));

        results.push(json!({
            "title": format!("Añadir «{orig}» al diccionario del archivo."),
            "command": "JacintoAddToFileDict",
            "arguments": [orig, uri.to_string()],
        }));
    }

    if config.force_stable {
        results.reverse();
    }

    results
}

fn lint_to_diagnostic(
    lint: &Lint,
    source: &[char],
    origin_tag: &str,
    severity: DiagnosticSeverity,
) -> Value {
    let range = span_to_range(source, lint.span);

    json!({
        "range": range,
        "severity": severity.to_lsp(),
        "source": "Jacinto",
        "code": origin_tag,
        "message": lint.message,
        "data": lint,
    })
}
