//! REVOLANG Language Server Protocol (`revo-lsp`) over stdio JSON-RPC 2.0.

use revo_ast::{Expr, ExprKind, Program, Stmt};
use revo_diagnostics::{RevoDiagnostic, Severity};
use revo_source::{SourceFile, SourceId, Span};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{self, BufRead, Write};

const KEYWORDS: &[&str] = &[
    "remember",
    "define",
    "as",
    "update",
    "to",
    "by",
    "adding",
    "subtracting",
    "multiplying",
    "dividing",
    "show",
    "ask",
    "with",
    "if",
    "otherwise",
    "match",
    "case",
    "repeat",
    "times",
    "for",
    "each",
    "in",
    "from",
    "step",
    "while",
    "break",
    "continue",
    "return",
    "create",
    "function",
    "called",
    "using",
    "returns",
    "try",
    "catch",
    "finally",
    "throw",
    "import",
    "export",
    "class",
    "extends",
    "implements",
    "interface",
    "new",
    "this",
    "super",
    "constructor",
    "async",
    "await",
    "plus",
    "minus",
    "multiplied",
    "divided",
    "remainder",
    "of",
    "is",
    "equal",
    "greater",
    "less",
    "than",
    "at",
    "least",
    "most",
    "and",
    "or",
    "not",
    "true",
    "false",
    "null",
];

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut reader = io::BufReader::new(stdin.lock());
    let mut writer = io::BufWriter::new(stdout.lock());
    let mut docs: HashMap<String, String> = HashMap::new();

    while let Some(msg) = read_message(&mut reader) {
        let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
        let id = msg.get("id").cloned();

        match method {
            "initialize" => {
                if let Some(req_id) = id {
                    let result = json!({
                        "capabilities": {
                            "textDocumentSync": 1,
                            "documentFormattingProvider": true,
                            "documentSymbolProvider": true,
                            "definitionProvider": true,
                            "referencesProvider": true,
                            "renameProvider": true,
                            "codeActionProvider": true,
                            "workspaceSymbolProvider": true,
                            "hoverProvider": true,
                            "completionProvider": {
                                "triggerCharacters": [".", " "]
                            }
                        },
                        "serverInfo": {
                            "name": "revo-lsp",
                            "version": env!("CARGO_PKG_VERSION")
                        }
                    });
                    send_response(&mut writer, req_id, result);
                }
            }
            "shutdown" => {
                if let Some(req_id) = id {
                    send_response(&mut writer, req_id, Value::Null);
                }
            }
            "exit" => break,
            "textDocument/didOpen" => {
                if let Some(td) = msg.pointer("/params/textDocument") {
                    if let (Some(uri), Some(text)) = (
                        td.get("uri").and_then(Value::as_str),
                        td.get("text").and_then(Value::as_str),
                    ) {
                        docs.insert(uri.to_string(), text.to_string());
                        publish_diagnostics(&mut writer, uri, text);
                    }
                }
            }
            "textDocument/didChange" => {
                if let (Some(uri), Some(text)) = (
                    msg.pointer("/params/textDocument/uri")
                        .and_then(Value::as_str),
                    msg.pointer("/params/contentChanges/0/text")
                        .and_then(Value::as_str),
                ) {
                    docs.insert(uri.to_string(), text.to_string());
                    publish_diagnostics(&mut writer, uri, text);
                }
            }
            "textDocument/formatting" => {
                if let Some(req_id) = id {
                    let uri = msg
                        .pointer("/params/textDocument/uri")
                        .and_then(Value::as_str)
                        .unwrap_or("");
                    let edits = if let Some(text) = docs.get(uri) {
                        let formatted = revo_format::format_source(text);
                        let lines = text.lines().count();
                        json!([{
                            "range": {
                                "start": { "line": 0, "character": 0 },
                                "end": { "line": lines + 1, "character": 0 }
                            },
                            "newText": formatted
                        }])
                    } else {
                        json!([])
                    };
                    send_response(&mut writer, req_id, edits);
                }
            }
            "textDocument/completion" => {
                if let Some(req_id) = id {
                    let mut items = Vec::new();
                    for &kw in KEYWORDS {
                        items.push(json!({
                            "label": kw,
                            "kind": 14,
                            "detail": "REVOLANG keyword"
                        }));
                    }
                    for &fn_name in revo_stdlib::STDLIB_FUNCTIONS {
                        items.push(json!({
                            "label": fn_name,
                            "kind": 3,
                            "detail": "REVOLANG stdlib function"
                        }));
                    }
                    send_response(&mut writer, req_id, Value::Array(items));
                }
            }
            "textDocument/documentSymbol" => {
                if let Some(req_id) = id {
                    let uri = msg
                        .pointer("/params/textDocument/uri")
                        .and_then(Value::as_str)
                        .unwrap_or("");
                    let result = if let Some(text) = docs.get(uri) {
                        Value::Array(build_document_symbols(uri, text))
                    } else {
                        json!([])
                    };
                    send_response(&mut writer, req_id, result);
                }
            }
            "textDocument/definition" => {
                if let Some(req_id) = id {
                    let uri = msg
                        .pointer("/params/textDocument/uri")
                        .and_then(Value::as_str)
                        .unwrap_or("");
                    let line = msg
                        .pointer("/params/position/line")
                        .and_then(Value::as_u64)
                        .unwrap_or(0) as usize;
                    let character = msg
                        .pointer("/params/position/character")
                        .and_then(Value::as_u64)
                        .unwrap_or(0) as usize;
                    let result = docs
                        .get(uri)
                        .and_then(|text| find_definition(uri, text, line, character))
                        .unwrap_or(Value::Null);
                    send_response(&mut writer, req_id, result);
                }
            }
            "textDocument/references" => {
                if let Some(req_id) = id {
                    let uri = msg
                        .pointer("/params/textDocument/uri")
                        .and_then(Value::as_str)
                        .unwrap_or("");
                    let line = msg
                        .pointer("/params/position/line")
                        .and_then(Value::as_u64)
                        .unwrap_or(0) as usize;
                    let character = msg
                        .pointer("/params/position/character")
                        .and_then(Value::as_u64)
                        .unwrap_or(0) as usize;
                    let result = if let Some(text) = docs.get(uri) {
                        Value::Array(find_references(uri, text, line, character))
                    } else {
                        json!([])
                    };
                    send_response(&mut writer, req_id, result);
                }
            }
            "textDocument/rename" => {
                if let Some(req_id) = id {
                    let uri = msg
                        .pointer("/params/textDocument/uri")
                        .and_then(Value::as_str)
                        .unwrap_or("");
                    let line = msg
                        .pointer("/params/position/line")
                        .and_then(Value::as_u64)
                        .unwrap_or(0) as usize;
                    let character = msg
                        .pointer("/params/position/character")
                        .and_then(Value::as_u64)
                        .unwrap_or(0) as usize;
                    let new_name = msg
                        .pointer("/params/newName")
                        .and_then(Value::as_str)
                        .unwrap_or("");
                    let result = if let Some(text) = docs.get(uri) {
                        rename_symbol(uri, text, line, character, new_name)
                    } else {
                        Value::Null
                    };
                    send_response(&mut writer, req_id, result);
                }
            }
            "textDocument/codeAction" => {
                if let Some(req_id) = id {
                    let uri = msg
                        .pointer("/params/textDocument/uri")
                        .and_then(Value::as_str)
                        .unwrap_or("");
                    let actions = if let Some(text) = docs.get(uri) {
                        build_code_actions(uri, text)
                    } else {
                        Vec::new()
                    };
                    send_response(&mut writer, req_id, Value::Array(actions));
                }
            }
            "workspace/symbol" => {
                if let Some(req_id) = id {
                    let query = msg
                        .pointer("/params/query")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    let mut syms = Vec::new();
                    for (uri, text) in &docs {
                        for sym in build_document_symbols(uri, text) {
                            let name = sym["name"].as_str().unwrap_or("");
                            if query.is_empty() || name.to_ascii_lowercase().contains(&query) {
                                syms.push(json!({
                                    "name": name,
                                    "kind": sym["kind"],
                                    "location": {
                                        "uri": uri,
                                        "range": sym["range"]
                                    }
                                }));
                            }
                        }
                    }
                    send_response(&mut writer, req_id, Value::Array(syms));
                }
            }
            "textDocument/hover" => {
                if let Some(req_id) = id {
                    let uri = msg
                        .pointer("/params/textDocument/uri")
                        .and_then(Value::as_str)
                        .unwrap_or("");
                    let line = msg
                        .pointer("/params/position/line")
                        .and_then(Value::as_u64)
                        .unwrap_or(0) as usize;
                    let character = msg
                        .pointer("/params/position/character")
                        .and_then(Value::as_u64)
                        .unwrap_or(0) as usize;
                    let hover_md = docs
                        .get(uri)
                        .and_then(|text| word_at(text, line, character))
                        .map(|word| describe_word(&word))
                        .unwrap_or_else(|| {
                            "**REVOLANG** — Code in English. Think in Logic.".to_string()
                        });
                    let result = json!({
                        "contents": {
                            "kind": "markdown",
                            "value": hover_md
                        }
                    });
                    send_response(&mut writer, req_id, result);
                }
            }
            _ => {
                if let Some(req_id) = id {
                    send_response(&mut writer, req_id, Value::Null);
                }
            }
        }
    }
}

fn publish_diagnostics(writer: &mut impl Write, uri: &str, text: &str) {
    let source = SourceFile::new(SourceId(0), uri, text);
    let parsed = revo_parser::parse(text);
    let mut diags: Vec<RevoDiagnostic> = parsed.diagnostics.clone();
    if diags.is_empty() {
        let sem = revo_semantic::analyze(&parsed.program);
        diags.extend(sem.diagnostics);
        diags.extend(revo_lint::lint_program(&parsed.program));
    }

    let lsp_diags: Vec<Value> = diags
        .into_iter()
        .map(|d| {
            let start = source.line_col(d.span.start);
            let end = source.line_col(d.span.end.max(d.span.start));
            let sev = match d.severity {
                Severity::Error => 1,
                Severity::Warning => 2,
                Severity::Info => 3,
            };
            json!({
                "range": {
                    "start": { "line": start.line.saturating_sub(1), "character": start.column.saturating_sub(1) },
                    "end": { "line": end.line.saturating_sub(1), "character": end.column.saturating_sub(1) }
                },
                "severity": sev,
                "code": d.code,
                "source": "revo",
                "message": d.message
            })
        })
        .collect();

    let notif = json!({
        "jsonrpc": "2.0",
        "method": "textDocument/publishDiagnostics",
        "params": {
            "uri": uri,
            "diagnostics": lsp_diags
        }
    });
    let _ = write_message(writer, &notif);
}

fn read_message(reader: &mut impl BufRead) -> Option<Value> {
    let mut content_length = None;
    loop {
        let mut line = String::new();
        let n = reader.read_line(&mut line).ok()?;
        if n == 0 {
            return None;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some(rest) = trimmed.strip_prefix("Content-Length:") {
            content_length = rest.trim().parse::<usize>().ok();
        }
    }
    let len = content_length?;
    let mut buf = vec![0u8; len];
    reader.read_exact(&mut buf).ok()?;
    serde_json::from_slice(&buf).ok()
}

fn send_response(writer: &mut impl Write, id: Value, result: Value) {
    let msg = json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result
    });
    let _ = write_message(writer, &msg);
}

fn write_message(writer: &mut impl Write, value: &Value) -> io::Result<()> {
    let body = serde_json::to_vec(value)?;
    write!(writer, "Content-Length: {}\r\n\r\n", body.len())?;
    writer.write_all(&body)?;
    writer.flush()
}

fn span_to_range(source: &SourceFile, span: Span) -> Value {
    let start = source.line_col(span.start);
    let end = source.line_col(span.end.max(span.start));
    json!({
        "start": { "line": start.line.saturating_sub(1), "character": start.column.saturating_sub(1) },
        "end": { "line": end.line.saturating_sub(1), "character": end.column.saturating_sub(1) }
    })
}

fn collect_decls(program: &Program) -> Vec<(String, u32, Span)> {
    let mut out = Vec::new();
    for stmt in &program.statements {
        let actual = match stmt {
            Stmt::Export { decl, .. } => decl.as_ref(),
            other => other,
        };
        match actual {
            Stmt::FuncDecl { name, .. } => out.push((name.name.clone(), 12, name.span)),
            Stmt::ClassDecl { name, methods, .. } => {
                out.push((name.name.clone(), 5, name.span));
                for m in methods {
                    out.push((m.name.name.clone(), 6, m.name.span));
                }
            }
            Stmt::ConstDecl { name, .. } => out.push((name.name.clone(), 14, name.span)),
            Stmt::VarDecl { name, .. } => out.push((name.name.clone(), 13, name.span)),
            _ => {}
        }
    }
    out
}

fn build_document_symbols(uri: &str, text: &str) -> Vec<Value> {
    let source = SourceFile::new(SourceId(0), uri, text);
    let parsed = revo_parser::parse(text);
    collect_decls(&parsed.program)
        .into_iter()
        .map(|(name, kind, span)| {
            let range = span_to_range(&source, span);
            json!({
                "name": name,
                "kind": kind,
                "range": range,
                "selectionRange": range
            })
        })
        .collect()
}

fn word_at(text: &str, line: usize, character: usize) -> Option<String> {
    let target_line = text.lines().nth(line)?;
    let chars: Vec<char> = target_line.chars().collect();
    if chars.is_empty() {
        return None;
    }
    let idx = character.min(chars.len().saturating_sub(1));
    let is_ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    if !is_ident(chars[idx]) {
        return None;
    }
    let mut start = idx;
    while start > 0 && is_ident(chars[start - 1]) {
        start -= 1;
    }
    let mut end = idx;
    while end + 1 < chars.len() && is_ident(chars[end + 1]) {
        end += 1;
    }
    Some(chars[start..=end].iter().collect())
}

fn describe_word(word: &str) -> String {
    if KEYWORDS.contains(&word) {
        return format!("**`{word}`** — REVOLANG keyword");
    }
    if revo_stdlib::STDLIB_FUNCTIONS.contains(&word) {
        return format!("**`{word}(...)`** — REVOLANG standard library function");
    }
    format!("**`{word}`** — REVOLANG identifier")
}

fn find_definition(uri: &str, text: &str, line: usize, character: usize) -> Option<Value> {
    let target = word_at(text, line, character)?;
    let source = SourceFile::new(SourceId(0), uri, text);
    let parsed = revo_parser::parse(text);
    for (name, _kind, span) in collect_decls(&parsed.program) {
        if name == target {
            return Some(json!({
                "uri": uri,
                "range": span_to_range(&source, span)
            }));
        }
    }
    None
}

fn find_references(uri: &str, text: &str, line: usize, character: usize) -> Vec<Value> {
    let Some(target) = word_at(text, line, character) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (line_idx, line_str) in text.lines().enumerate() {
        let bytes = line_str.as_bytes();
        let tbytes = target.as_bytes();
        let mut i = 0;
        while i + tbytes.len() <= bytes.len() {
            let before_ok =
                i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
            let after_ok = i + tbytes.len() == bytes.len()
                || !(bytes[i + tbytes.len()].is_ascii_alphanumeric()
                    || bytes[i + tbytes.len()] == b'_');
            if before_ok && after_ok && &bytes[i..i + tbytes.len()] == tbytes {
                out.push(json!({
                    "uri": uri,
                    "range": {
                        "start": { "line": line_idx, "character": i },
                        "end": { "line": line_idx, "character": i + tbytes.len() }
                    }
                }));
                i += tbytes.len();
            } else {
                i += 1;
            }
        }
    }
    out
}

fn build_code_actions(uri: &str, text: &str) -> Vec<Value> {
    let mut actions = Vec::new();
    let formatted = revo_format::format_source(text);
    if formatted != text {
        let lines = text.lines().count();
        actions.push(json!({
            "title": "Format REVOLANG file (canonical 4-space style)",
            "kind": "source.organizeImports",
            "edit": {
                "changes": {
                    uri: [{
                        "range": {
                            "start": { "line": 0, "character": 0 },
                            "end": { "line": lines + 1, "character": 0 }
                        },
                        "newText": formatted
                    }]
                }
            }
        }));
    }
    actions
}

fn rename_symbol(uri: &str, text: &str, line: usize, character: usize, new_name: &str) -> Value {
    if new_name.is_empty() {
        return Value::Null;
    }
    let refs = find_references(uri, text, line, character);
    if refs.is_empty() {
        return Value::Null;
    }
    let edits: Vec<Value> = refs
        .into_iter()
        .map(|loc| {
            json!({
                "range": loc["range"],
                "newText": new_name
            })
        })
        .collect();
    json!({
        "changes": {
            uri: edits
        }
    })
}

#[allow(dead_code)]
fn _expr_is_ident(expr: &Expr) -> bool {
    matches!(expr.kind, ExprKind::Ident(_))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_symbols_definition_and_references_work() {
        let src = "create a function called greet with name {\n    show name\n}\ngreet(\"REVO\")\n";
        let syms = build_document_symbols("file:///test.revo", src);
        assert!(syms.iter().any(|s| s["name"] == "greet"));

        let def = find_definition("file:///test.revo", src, 3, 1).expect("definition found");
        assert_eq!(def["range"]["start"]["line"], 0);

        let refs = find_references("file:///test.revo", src, 3, 1);
        assert_eq!(refs.len(), 2);

        let rename = rename_symbol("file:///test.revo", src, 3, 1, "say_hi");
        assert_eq!(
            rename["changes"]["file:///test.revo"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        assert_eq!(
            rename["changes"]["file:///test.revo"][0]["newText"],
            "say_hi"
        );
    }
}
