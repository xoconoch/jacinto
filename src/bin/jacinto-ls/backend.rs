use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result, anyhow, bail};
use hashbrown::HashMap;
use jacinto::linting::LintGroup;
use jacinto::parsers::TeX;
use jacinto::parsers::Typst;
use jacinto::parsers::{Markdown, Mdx, OrgMode, Parser, PlainEnglish};
use jacinto::spell::{Dictionary, FstDictionary, MergedDictionary, MutableDictionary};
use jacinto::{Dialect, DialectFlags, DictWordMetadata, Document, IgnoredLints};
use serde_json::{Value, json};

use crate::config::Config;
use crate::document_state::DocumentState;
use crate::ignored_lints_io::{load_ignored_lints, save_ignored_lints};
use crate::io_utils::fileify_path;
use crate::lsp::{Range, Uri};
use crate::rpc::Transport;

/// Return jacinto version
pub fn ls_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

fn parser_for(
    language_id: &str,
    markdown_options: jacinto::parsers::MarkdownOptions,
) -> Option<Box<dyn Parser>> {
    match language_id {
        "mail" => Some(Box::new(PlainEnglish)),
        "markdown" | "quarto" => Some(Box::new(Markdown::new(markdown_options))),
        "mdx" | "markdown.mdx" => Some(Box::new(Mdx::new(markdown_options))),
        "org" => Some(Box::new(OrgMode)),
        "plaintext" | "text" => Some(Box::new(PlainEnglish)),
        "typst" => Some(Box::new(Typst)),
        "tex" | "plaintex" | "latex" => Some(Box::new(TeX::default())),
        _ => None,
    }
}

fn load_dictionary_sync(path: &std::path::Path, dialect: Dialect) -> Result<MutableDictionary> {
    let text = fs::read_to_string(path)?;
    let mut dict = MutableDictionary::new();
    dict.extend_words(text.lines().map(|line| {
        (
            line.chars().collect::<Vec<char>>(),
            DictWordMetadata {
                dialects: DialectFlags::from_dialect(dialect),
                ..Default::default()
            },
        )
    }));
    Ok(dict)
}

fn save_dictionary_sync(path: &std::path::Path, dict: &impl Dictionary) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut words: Vec<_> = dict
        .words_iter()
        .map(|w| w.iter().collect::<String>())
        .collect();
    words.sort();
    let mut content = words.join("\n");
    if !content.is_empty() {
        content.push('\n');
    }
    fs::write(path, content)?;
    Ok(())
}

pub struct Backend {
    root: PathBuf,
    config: Config,
    doc_state: HashMap<Uri, DocumentState>,
    next_request_id: i64,
    pending_config_id: Option<i64>,
    registered_watchers: bool,
}

impl Backend {
    pub fn new(config: Config) -> Self {
        Self {
            root: PathBuf::from("."),
            config,
            doc_state: HashMap::new(),
            next_request_id: 1,
            pending_config_id: None,
            registered_watchers: false,
        }
    }

    pub fn handle_message(&mut self, transport: &mut Transport, message: Value) -> Result<bool> {
        let Some(method) = message.get("method").and_then(Value::as_str) else {
            if let Some(id) = message.get("id").and_then(Value::as_i64)
                && self.pending_config_id == Some(id)
            {
                self.pending_config_id = None;
                let result = message.get("result").cloned().unwrap_or(Value::Null);
                self.apply_config_result(result)?;
            }
            return Ok(false);
        };
        let params = message.get("params").cloned().unwrap_or(Value::Null);

        if let Some(id) = message.get("id").cloned() {
            let result = self.handle_request(transport, method, params);
            match result {
                Ok(result) => transport.write_message(&json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": result,
                }))?,
                Err(err) if err.to_string() == "unknown method" => {
                    transport.write_message(&json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "error": { "code": -32601, "message": "Method not found" },
                    }))?
                }
                Err(err) => {
                    eprintln!("jacinto-ls: request {method} failed: {err:#}");
                    transport.write_message(&json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "error": { "code": -32603, "message": err.to_string() },
                    }))?
                }
            }
        } else {
            match method {
                "exit" => return Ok(true),
                "initialized" => self.initialized(transport)?,
                "textDocument/didOpen" => self.did_open(transport, params)?,
                "textDocument/didChange" => self.did_change(transport, params)?,
                "textDocument/didClose" => self.did_close(transport, params)?,
                "workspace/didChangeWatchedFiles" => {
                    self.did_change_watched_files(transport, params)?
                }
                "workspace/didChangeConfiguration" => {
                    self.did_change_configuration(transport, params)?
                }
                _ => {}
            }
        }

        Ok(false)
    }

    fn handle_request(
        &mut self,
        transport: &mut Transport,
        method: &str,
        params: Value,
    ) -> Result<Value> {
        match method {
            "initialize" => self.initialize(params),
            "shutdown" => self.shutdown(transport),
            "textDocument/codeAction" => self.code_action(params),
            "workspace/executeCommand" => self.execute_command(transport, params),
            _ => bail!("unknown method"),
        }
    }

    fn send_notification(
        &self,
        transport: &mut Transport,
        method: &str,
        params: Value,
    ) -> Result<()> {
        transport.write_message(&json!({
            "jsonrpc": "2.0",
            "method": method,
            "params": params,
        }))?;
        Ok(())
    }

    fn send_request(
        &mut self,
        transport: &mut Transport,
        method: &str,
        params: Value,
    ) -> Result<Value> {
        let id = self.next_request_id;
        self.next_request_id += 1;
        transport.write_message(&json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params,
        }))?;
        Ok(json!(id))
    }

    fn initialize(&mut self, params: Value) -> Result<Value> {
        let root = params
            .get("workspaceFolders")
            .and_then(Value::as_array)
            .and_then(|folders| folders.first())
            .and_then(|folder| folder.get("uri"))
            .and_then(Value::as_str)
            .or_else(|| params.get("rootUri").and_then(Value::as_str))
            .map(Uri::parse)
            .and_then(|uri| uri.to_file_path())
            .or_else(|| {
                params
                    .get("rootPath")
                    .and_then(Value::as_str)
                    .map(PathBuf::from)
            });
        if let Some(root) = root {
            self.root = root;
        }

        Ok(json!({
            "serverInfo": {
                "name": "jacinto",
                "version": ls_version(),
            },
            "capabilities": {
                "codeActionProvider": true,
                "executeCommandProvider": {
                    "commands": [
                        "JacintoAddToUserDict",
                        "JacintoAddToWSDict",
                        "JacintoAddToFileDict",
                        "JacintoOpen",
                        "JacintoIgnoreLint",
                    ],
                },
                "textDocumentSync": {
                    "openClose": true,
                    "change": 1,
                    "save": true,
                },
            },
        }))
    }

    fn initialized(&mut self, transport: &mut Transport) -> Result<()> {
        self.send_notification(
            transport,
            "window/logMessage",
            json!({ "type": 3, "message": "¡Servidor iniciado!" }),
        )?;

        let id = self.send_request(
            transport,
            "workspace/configuration",
            json!({ "items": [{}] }),
        )?;
        self.pending_config_id = id.as_i64();

        if !self.registered_watchers {
            self.registered_watchers = true;
            self.send_request(
                transport,
                "client/registerCapability",
                json!({
                    "registrations": [{
                        "id": "workspace/didChangeWatchedFiles",
                        "method": "workspace/didChangeWatchedFiles",
                        "registerOptions": {
                            "watchers": [{ "globPattern": "**/*", "kind": 4 }],
                        },
                    }],
                }),
            )?;
        }

        Ok(())
    }

    fn apply_config_result(&mut self, result: Value) -> Result<()> {
        let config = match result {
            Value::Array(mut values) => values.pop().unwrap_or_else(|| json!({ "jacinto": {} })),
            Value::Object(_) => result,
            _ => json!({ "jacinto": {} }),
        };
        self.update_config_from_obj(config)
    }

    fn update_config_from_obj(&mut self, value: Value) -> Result<()> {
        match Config::from_lsp_config(&self.root, value) {
            Ok(config) => {
                self.config = config;
                Ok(())
            }
            Err(err) => {
                eprintln!("jacinto-ls: {err:#}");
                Ok(())
            }
        }
    }

    fn load_file_dictionary(&self, uri: &Uri) -> Result<MutableDictionary> {
        if uri
            .scheme()
            .is_some_and(|scheme| scheme.eq_ignore_ascii_case("untitled"))
        {
            return Ok(MutableDictionary::new());
        }
        let path = self.get_file_dict_path(uri)?;
        load_dictionary_sync(&path, self.config.dialect).or_else(|err| {
            eprintln!("jacinto-ls: {err:#}");
            Ok(MutableDictionary::new())
        })
    }

    fn get_ignored_lints_path(&self, uri: &Uri) -> Result<PathBuf> {
        Ok(self.config.ignored_lints_path.join(fileify_path(uri)?))
    }

    fn save_ignored_lints(&self, uri: &Uri, ignored_lints: &IgnoredLints) -> Result<()> {
        save_ignored_lints(self.get_ignored_lints_path(uri)?, ignored_lints)
            .context("Unable to save ignored lints to path.")
    }

    fn load_ignored_lints(&self, uri: &Uri) -> Result<IgnoredLints> {
        if uri
            .scheme()
            .is_some_and(|scheme| scheme.eq_ignore_ascii_case("untitled"))
        {
            return Ok(IgnoredLints::new());
        }
        load_ignored_lints(self.get_ignored_lints_path(uri)?)
            .context("Unable to load ignored lints from path.")
    }

    fn get_file_dict_path(&self, uri: &Uri) -> Result<PathBuf> {
        Ok(self.config.file_dict_path.join(fileify_path(uri)?))
    }

    fn save_file_dictionary(&self, uri: &Uri, dict: &impl Dictionary) -> Result<()> {
        save_dictionary_sync(&self.get_file_dict_path(uri)?, dict)
            .context("Unable to save the dictionary to path.")
    }

    fn load_user_dictionary(&self) -> MutableDictionary {
        load_dictionary_sync(&self.config.user_dict_path, self.config.dialect).unwrap_or_else(
            |err| {
                eprintln!("jacinto-ls: {err:#}");
                MutableDictionary::new()
            },
        )
    }

    fn save_user_dictionary(&self, dict: &impl Dictionary) -> Result<()> {
        save_dictionary_sync(&self.config.user_dict_path, dict)
            .map_err(|err| anyhow!("Unable to save the dictionary to file: {err}"))
    }

    fn load_workspace_dictionary(&self) -> MutableDictionary {
        load_dictionary_sync(&self.config.workspace_dict_path, self.config.dialect).unwrap_or_else(
            |err| {
                eprintln!("jacinto-ls: {err:#}");
                MutableDictionary::new()
            },
        )
    }

    fn save_workspace_dictionary(&self, dict: &impl Dictionary) -> Result<()> {
        save_dictionary_sync(&self.config.workspace_dict_path, dict)
            .context("Unable to save the dictionary to path.")
    }

    fn generate_global_dictionary(&self) -> Result<MergedDictionary> {
        let mut dict = MergedDictionary::new();
        dict.add_dictionary(FstDictionary::curated());
        dict.add_dictionary(std::sync::Arc::new(self.load_user_dictionary()));
        dict.add_dictionary(std::sync::Arc::new(self.load_workspace_dictionary()));
        Ok(dict)
    }

    fn generate_file_dictionary(&self, uri: &Uri) -> Result<MergedDictionary> {
        let mut global_dictionary = self
            .generate_global_dictionary()
            .context("Unable to load the user dictionary.")?;
        global_dictionary.add_dictionary(std::sync::Arc::new(
            self.load_file_dictionary(uri)
                .context("Unable to load the file dictionary.")?,
        ));
        Ok(global_dictionary)
    }

    fn update_document_from_file(&mut self, uri: &Uri, language_id: Option<&str>) -> Result<()> {
        let content = fs::read_to_string(
            uri.to_file_path()
                .ok_or_else(|| anyhow!("Unable to convert URL to file path."))?,
        )
        .with_context(|| format!("Unable to read from file {uri:?}"))?;
        self.update_document(uri, &content, language_id, true)
    }

    fn update_document(
        &mut self,
        uri: &Uri,
        text: &str,
        language_id: Option<&str>,
        refresh_dictionaries: bool,
    ) -> Result<()> {
        let lint_config = self.config.lint_config.clone();
        let markdown_options = self.config.markdown_options;
        let dialect = self.config.dialect;
        let max_sentence_words = self.config.max_sentence_words;
        let max_file_length = self.config.max_file_length;

        if !self.config.exclude_patterns.is_empty()
            && self.config.exclude_patterns.is_match(
                uri.to_file_path()
                    .ok_or_else(|| anyhow!("Unable to convert URI to file path."))?,
            )
        {
            self.doc_state.remove(uri);
            return Ok(());
        }

        let existing = self.doc_state.contains_key(uri);
        if existing && !refresh_dictionaries {
            if let Some(doc_state) = self.doc_state.get_mut(uri) {
                if let Some(language_id) = language_id {
                    doc_state.language_id = Some(language_id.to_string());
                }
                if let Some(language_id) = &doc_state.language_id {
                    if let Some(parser) = parser_for(language_id, markdown_options) {
                        if text.len() <= max_file_length {
                            doc_state.document = Document::new(text, &parser, &doc_state.dict);
                        } else {
                            doc_state.document = Document::default();
                        }
                    } else {
                        self.doc_state.remove(uri);
                    }
                } else {
                    self.doc_state.remove(uri);
                }
            }
            return Ok(());
        }

        let ignored_lints = self.load_ignored_lints(uri).unwrap_or_default();
        let dict = std::sync::Arc::new(self.generate_file_dictionary(uri)?);

        let new_linter = || {
            LintGroup::new_curated(dict.clone(), dialect)
                .with_lint_config(lint_config.clone())
                .with_max_sentence_words(max_sentence_words)
        };
        match self.doc_state.get_mut(uri) {
            Some(doc_state) => {
                if doc_state.dict != dict {
                    doc_state.dict = dict.clone();
                    doc_state.linter = new_linter();
                }
                doc_state.ignored_lints = ignored_lints;
                if let Some(language_id) = language_id {
                    doc_state.language_id = Some(language_id.to_string());
                }
            }
            None => {
                let state = DocumentState {
                    ignored_lints,
                    linter: new_linter(),
                    language_id: language_id.map(|v| v.to_string()),
                    dict: dict.clone(),
                    uri: uri.clone(),
                    ..Default::default()
                };
                self.doc_state.insert(uri.clone(), state);
            }
        }

        let Some(doc_state) = self.doc_state.get_mut(uri) else {
            return Ok(());
        };
        if let Some(language_id) = &doc_state.language_id {
            if let Some(parser) = parser_for(language_id, markdown_options) {
                if text.len() <= max_file_length {
                    doc_state.document = Document::new(text, &parser, &doc_state.dict);
                } else {
                    doc_state.document = Document::default();
                }
            } else {
                self.doc_state.remove(uri);
            }
        } else {
            self.doc_state.remove(uri);
        }

        Ok(())
    }

    fn generate_code_actions(&mut self, uri: &Uri, range: Range) -> Vec<Value> {
        let Some(doc_state) = self.doc_state.get_mut(uri) else {
            return Vec::new();
        };
        doc_state.generate_code_actions(range, &self.config.code_action_config)
    }

    fn publish_diagnostics(&mut self, transport: &mut Transport, uri: &Uri) -> Result<()> {
        let severity = self.config.diagnostic_severity;
        let diagnostics = self
            .doc_state
            .get_mut(uri)
            .map(|state| state.generate_diagnostics(severity))
            .unwrap_or_default();
        self.send_notification(
            transport,
            "textDocument/publishDiagnostics",
            json!({
                "uri": uri.to_string(),
                "diagnostics": diagnostics,
            }),
        )
    }

    fn did_open(&mut self, transport: &mut Transport, params: Value) -> Result<()> {
        let document = params
            .get("textDocument")
            .ok_or_else(|| anyhow!("missing textDocument"))?;
        let uri = Uri::parse(
            document
                .get("uri")
                .and_then(Value::as_str)
                .ok_or_else(|| anyhow!("missing textDocument.uri"))?,
        );
        let text = document
            .get("text")
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow!("missing textDocument.text"))?;
        let language_id = document.get("languageId").and_then(Value::as_str);
        if let Err(err) = self.update_document(&uri, text, language_id, true) {
            eprintln!("jacinto-ls: {err:#}");
        }
        self.publish_diagnostics(transport, &uri)
    }

    fn did_change(&mut self, transport: &mut Transport, params: Value) -> Result<()> {
        let uri_text = params
            .pointer("/textDocument/uri")
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow!("missing textDocument.uri"))?;
        let uri = Uri::parse(uri_text);
        let Some(text) = params
            .get("contentChanges")
            .and_then(Value::as_array)
            .and_then(|changes| changes.last())
            .and_then(|change| change.get("text"))
            .and_then(Value::as_str)
        else {
            return Ok(());
        };
        if let Err(err) = self.update_document(&uri, text, None, false) {
            eprintln!("jacinto-ls: {err:#}");
        }
        self.publish_diagnostics(transport, &uri)
    }

    fn did_close(&mut self, transport: &mut Transport, params: Value) -> Result<()> {
        let Some(uri) = params
            .pointer("/textDocument/uri")
            .and_then(Value::as_str)
            .map(Uri::parse)
        else {
            return Ok(());
        };
        self.doc_state.remove(&uri);
        self.send_notification(
            transport,
            "textDocument/publishDiagnostics",
            json!({ "uri": uri.to_string(), "diagnostics": [] }),
        )
    }

    fn did_change_watched_files(&mut self, transport: &mut Transport, params: Value) -> Result<()> {
        let Some(changes) = params.get("changes").and_then(Value::as_array) else {
            return Ok(());
        };
        let mut cleared = Vec::new();
        for change in changes {
            let typ = change.get("type").and_then(Value::as_u64);
            if typ != Some(3) {
                continue;
            }
            let Some(changed) = change.get("uri").and_then(Value::as_str) else {
                continue;
            };
            let removed: Vec<Uri> = self
                .doc_state
                .keys()
                .filter(|uri| uri.as_str().starts_with(changed))
                .cloned()
                .collect();
            for uri in removed {
                self.doc_state.remove(&uri);
                cleared.push(uri);
            }
        }
        for uri in cleared {
            self.send_notification(
                transport,
                "textDocument/publishDiagnostics",
                json!({ "uri": uri.to_string(), "diagnostics": [] }),
            )?;
        }
        Ok(())
    }

    fn did_change_configuration(&mut self, transport: &mut Transport, params: Value) -> Result<()> {
        if let Some(settings) = params.get("settings") {
            self.update_config_from_obj(settings.clone())?;
        }

        let uris: Vec<Uri> = self.doc_state.keys().cloned().collect();
        let config = self.config.clone();
        for uri in &uris {
            if let Some(doc) = self.doc_state.get_mut(uri) {
                doc.linter = LintGroup::new_curated(doc.dict.clone(), config.dialect)
                    .with_lint_config(config.lint_config.clone())
                    .with_max_sentence_words(config.max_sentence_words);
            }
        }
        for uri in uris {
            if let Err(err) = self.update_document_from_file(&uri, None) {
                eprintln!("jacinto-ls: {err:#}");
            }
            self.publish_diagnostics(transport, &uri)?;
        }
        Ok(())
    }

    fn execute_command(&mut self, transport: &mut Transport, params: Value) -> Result<Value> {
        let command = params
            .get("command")
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow!("missing command"))?;
        let arguments = params
            .get("arguments")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut string_args = arguments.iter().filter_map(Value::as_str);
        let Some(first) = string_args.next() else {
            return Ok(Value::Null);
        };

        match command {
            "JacintoAddToUserDict" | "JacintoAddToWSDict" | "JacintoAddToFileDict" => {
                let Some(second) = string_args.next() else {
                    return Ok(Value::Null);
                };
                let Ok(file_uri) = second.parse::<Uri>() else {
                    return Ok(Value::Null);
                };
                let word: Vec<char> = first.chars().collect();
                match command {
                    "JacintoAddToUserDict" => {
                        let mut dict = self.load_user_dictionary();
                        dict.append_word(&word, DictWordMetadata::default());
                        if let Err(err) = self.save_user_dictionary(&dict) {
                            eprintln!("jacinto-ls: {err:#}");
                        }
                    }
                    "JacintoAddToWSDict" => {
                        let mut dict = self.load_workspace_dictionary();
                        dict.append_word(&word, DictWordMetadata::default());
                        if let Err(err) = self.save_workspace_dictionary(&dict) {
                            eprintln!("jacinto-ls: {err:#}");
                        }
                    }
                    "JacintoAddToFileDict" => {
                        let Ok(mut dict) = self.load_file_dictionary(&file_uri) else {
                            return Ok(Value::Null);
                        };
                        dict.append_word(&word, DictWordMetadata::default());
                        if let Err(err) = self.save_file_dictionary(&file_uri, &dict) {
                            eprintln!("jacinto-ls: {err:#}");
                        }
                    }
                    _ => {}
                }
                if let Err(err) = self.update_document_from_file(&file_uri, None) {
                    eprintln!("jacinto-ls: {err:#}");
                }
                self.publish_diagnostics(transport, &file_uri)?;
            }
            "JacintoOpen" => match open::that(first) {
                Ok(()) => {
                    let message = format!(r#"Se abrió "{first}""#);
                    self.send_notification(
                        transport,
                        "window/logMessage",
                        json!({ "type": 3, "message": message }),
                    )?;
                }
                Err(err) => {
                    self.send_notification(
                        transport,
                        "window/logMessage",
                        json!({ "type": 1, "message": "No se pudo abrir la URL" }),
                    )?;
                    eprintln!("jacinto-ls: Unable to open URL: {err}");
                }
            },
            "JacintoIgnoreLint" => {
                let Ok(uri) = first.parse::<Uri>() else {
                    eprintln!("jacinto-ls: Unable to parse URL from command: {first}");
                    return Ok(Value::Null);
                };
                let Some(lint_value) = arguments.get(1).cloned() else {
                    eprintln!("jacinto-ls: Not enough arguments to JacintoIgnoreLint");
                    return Ok(Value::Null);
                };
                let Ok(lint) = serde_json::from_value(lint_value) else {
                    eprintln!("jacinto-ls: Unable to parse lint.");
                    return Ok(Value::Null);
                };
                let ignored = {
                    let Some(doc_state) = self.doc_state.get_mut(&uri) else {
                        eprintln!("jacinto-ls: Requested document has not been loaded.");
                        return Ok(Value::Null);
                    };
                    doc_state.ignore_lint(&lint);
                    doc_state.ignored_lints.clone()
                };
                if let Err(err) = self.save_ignored_lints(&uri, &ignored) {
                    eprintln!("jacinto-ls: Unable to save ignored lints: {err:#}");
                    return Ok(Value::Null);
                }
                self.publish_diagnostics(transport, &uri)?;
            }
            _ => {}
        }

        Ok(Value::Null)
    }

    fn code_action(&mut self, params: Value) -> Result<Value> {
        let uri_text = params
            .pointer("/textDocument/uri")
            .and_then(Value::as_str)
            .ok_or_else(|| anyhow!("missing textDocument.uri"))?;
        let uri = Uri::parse(uri_text);
        let range: Range = serde_json::from_value(
            params
                .get("range")
                .cloned()
                .ok_or_else(|| anyhow!("missing range"))?,
        )?;
        Ok(Value::Array(self.generate_code_actions(&uri, range)))
    }

    fn shutdown(&mut self, transport: &mut Transport) -> Result<Value> {
        let uris: Vec<Uri> = self.doc_state.keys().cloned().collect();
        for uri in uris {
            self.send_notification(
                transport,
                "textDocument/publishDiagnostics",
                json!({ "uri": uri.to_string(), "diagnostics": [] }),
            )?;
        }
        Ok(Value::Null)
    }
}

#[cfg(test)]
mod tests {
    use super::parser_for;
    use jacinto::TokenStringExt;
    use jacinto::parsers::{MarkdownOptions, Parser};

    fn words(language_id: &str, source: &str) -> Vec<String> {
        let chars: Vec<char> = source.chars().collect();
        let tokens = parser_for(language_id, MarkdownOptions::default())
            .expect("expected a parser")
            .parse(&chars);

        tokens
            .iter_words()
            .map(|token| token.span.get_content(&chars).iter().collect())
            .collect()
    }

    #[test]
    fn mdx_language_ids_use_the_mdx_parser() {
        let source = "import { Callout } from \"./callout\"\n\nHola, mundo.";

        assert_eq!(words("mdx", source), ["Hola", "mundo"]);
        assert_eq!(words("markdown.mdx", source), ["Hola", "mundo"]);
    }

    #[test]
    fn markdown_language_ids_are_unchanged() {
        assert_eq!(words("markdown", "Hola, mundo."), ["Hola", "mundo"]);
    }
}
