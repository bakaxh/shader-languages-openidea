//! Language features shared by all three shader languages.
//!
//! Everything here runs on the editing path, so the implementation is a
//! single linear lexer pass plus small linear scans over the lexemes.

use std::ops::Range as ByteRange;

use openidea_plugin::providers::{CompletionItem, CompletionKind};
use openidea_plugin::syntax::{bracket_folds, Fold, FoldKind, Highlight, Symbol, SymbolKind, Token};
use openidea_plugin::{Diagnostic, Location, Position, Range, Severity};

use crate::lang::{self, Lang, Snippet};
use crate::lexer::{self, Kind, Lexeme};

fn prev_code(lexemes: &[Lexeme], i: usize) -> Option<&Lexeme> {
    lexemes[..i].iter().rev().find(|l| !l.is_trivia())
}

fn next_code(lexemes: &[Lexeme], i: usize) -> Option<&Lexeme> {
    lexemes[i + 1..].iter().find(|l| !l.is_trivia())
}

fn is_declared_type(lexemes: &[Lexeme], i: usize, text: &str) -> bool {
    let Some(prev) = prev_code(lexemes, i).map(|l| l.text(text)) else {
        return false;
    };
    if !matches!(
        prev,
        "const"
            | "uniform"
            | "in"
            | "out"
            | "inout"
            | "let"
            | "var"
            | "override"
            | "static"
            | "varying"
            | "attribute"
            | "groupshared"
            | "constant"
            | "device"
            | "thread"
            | "threadgroup"
    ) {
        return false;
    }
    next_code(lexemes, i).is_some_and(|next| next.kind == Kind::Ident)
}

fn position_utf16(text: &str, offset: usize) -> Position {
    let mut line = 0u32;
    let mut character = 0u32;
    for (i, ch) in text.char_indices() {
        if i >= offset {
            return Position::new(line, character);
        }
        if ch == '\n' {
            line += 1;
            character = 0;
        } else {
            character += ch.len_utf16() as u32;
        }
    }
    Position::new(line, character)
}

pub fn utf16_offset(text: &str, target: Position) -> usize {
    let mut line = 0u32;
    let mut character = 0u32;
    for (i, ch) in text.char_indices() {
        if line == target.line && character == target.character {
            return i;
        }
        if ch == '\n' {
            line += 1;
            character = 0;
        } else {
            character += ch.len_utf16() as u32;
        }
        if line > target.line {
            return text.len();
        }
    }
    text.len()
}

fn byte_range(text: &str, start: usize, end: usize) -> Range {
    Range::new(
        position_utf16(text, start.min(text.len())),
        position_utf16(text, end.min(text.len())),
    )
}

/// Word characters around a byte offset (identifiers only).
pub fn word_at(text: &str, offset: usize) -> String {
    let bytes = text.as_bytes();
    let mut start = offset.min(bytes.len());
    let mut end = start;
    while start > 0 && (bytes[start - 1].is_ascii_alphanumeric() || bytes[start - 1] == b'_') {
        start -= 1;
    }
    while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
        end += 1;
    }
    text[start..end].to_owned()
}

pub fn highlights(language: &str, text: &str) -> Vec<Token> {
    let lang = Lang::from_id(language);
    let lexemes = lexer::lex(text);
    let mut out = Vec::with_capacity(lexemes.len());

    for (i, l) in lexemes.iter().enumerate() {
        let kind = match l.kind {
            Kind::Comment => Highlight::Comment,
            Kind::DocComment => Highlight::DocComment,
            Kind::Str => Highlight::String,
            Kind::Number => Highlight::Number,
            Kind::Macro => Highlight::Macro,
            Kind::Op => Highlight::Operator,
            Kind::Punct => Highlight::Punctuation,
            Kind::Ident => {
                let word = l.text(text);
                let prev = prev_code(&lexemes, i).map(|p| p.text(text));
                let next = next_code(&lexemes, i).map(|n| n.text(text));
                if prev == Some(".") {
                    if next == Some("(") {
                        Highlight::FunctionCall
                    } else {
                        Highlight::Property
                    }
                } else if lang.atoms().contains(&word) {
                    Highlight::Atom
                } else if lang.keywords().contains(&word) {
                    Highlight::Keyword
                } else if lang.types().contains(&word)
                    || matches!(
                        prev,
                        Some("struct" | "class" | "interface" | "cbuffer" | "tbuffer" | "alias")
                    )
                    || is_declared_type(&lexemes, i, text)
                {
                    Highlight::Type
                } else if lang.builtins().contains(&word) {
                    Highlight::Builtin
                } else if next == Some("(") {
                    Highlight::FunctionCall
                } else if prev.is_some_and(|p| {
                    lang.types().contains(&p)
                        || matches!(p, "uniform" | "in" | "out" | "inout" | "const" | "let" | "var" | "override")
                }) {
                    Highlight::Variable
                } else if word.len() > 1
                    && word
                        .bytes()
                        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
                {
                    Highlight::Constant
                } else {
                    Highlight::Variable
                }
            }
        };
        out.push(Token {
            range: l.start..l.end,
            kind,
        });
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Body {
    File,
    Aggregate,
    Code,
    Other,
}

struct Frame {
    symbol: Option<usize>,
    parent: Option<usize>,
    body: Body,
}

/// Structure view: functions, types, constants and variables, with parents.
pub fn outline(language: &str, text: &str) -> Vec<Symbol> {
    let lang = Lang::from_id(language);
    let code: Vec<Lexeme> = lexer::lex(text)
        .into_iter()
        .filter(|l| !l.is_trivia() && l.kind != Kind::Macro)
        .collect();
    let word = |i: usize| code.get(i).map_or("", |l| l.text(text));

    let mut symbols: Vec<Symbol> = Vec::new();
    let mut frames = vec![Frame {
        symbol: None,
        parent: None,
        body: Body::File,
    }];
    let mut pending: Option<(usize, Body)> = None;
    let mut stmt_start = 0usize;
    let mut i = 0usize;

    while i < code.len() {
        let l = code[i];
        let w = l.text(text);
        let body = frames.last().map_or(Body::File, |f| f.body);
        let parent = frames.last().and_then(|f| f.parent);
        let top_level = matches!(body, Body::File | Body::Aggregate);

        let add = |symbols: &mut Vec<Symbol>, at: usize, kind: SymbolKind, detail: Option<&str>| {
            let name = code[at];
            symbols.push(Symbol {
                name: name.text(text).to_owned(),
                detail: detail.map(str::to_owned),
                kind,
                range: l.start..name.end,
                name_range: name.start..name.end,
                parent,
            });
            symbols.len() - 1
        };

        match (l.kind, w) {
            (Kind::Punct, "{") => {
                let (symbol, inner) = match pending.take() {
                    Some((s, b)) => (Some(s), b),
                    None => (
                        None,
                        if matches!(body, Body::Code | Body::Aggregate) {
                            Body::Code
                        } else {
                            Body::Other
                        },
                    ),
                };
                frames.push(Frame {
                    symbol,
                    parent: symbol.or(parent),
                    body: inner,
                });
                stmt_start = i + 1;
            }
            (Kind::Punct, "}") => {
                if frames.len() > 1 {
                    let frame = frames.pop().expect("frames.len() > 1");
                    if let Some(s) = frame.symbol {
                        symbols[s].range.end = l.end;
                    }
                }
                stmt_start = i + 1;
            }
            (Kind::Punct, ";") => {
                if let Some((s, _)) = pending.take() {
                    symbols[s].range.end = l.end;
                } else if top_level && stmt_start < i {
                    // Skip a `layout(...)` qualifier so the declared name is found.
                    let mut begin = stmt_start;
                    if code[stmt_start].text(text) == "layout" {
                        let mut depth = 0usize;
                        for (k, t) in code[stmt_start..i].iter().enumerate() {
                            match t.text(text) {
                                "(" => depth += 1,
                                ")" => {
                                    depth = depth.saturating_sub(1);
                                    if depth == 0 {
                                        begin = stmt_start + k + 1;
                                        break;
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    if begin < i {
                        let stmt = &code[begin..i];
                        let head = stmt[0].text(text);
                        let skip = matches!(
                            head,
                            "return" | "break" | "continue" | "discard" | "precision"
                        );
                        let until = stmt
                            .iter()
                            .position(|t| t.text(text) == "=")
                            .unwrap_or(stmt.len());
                        let name = stmt[..until].iter().rposition(|t| {
                            t.kind == Kind::Ident
                                && !lang.keywords().contains(&t.text(text))
                                && !lang.types().contains(&t.text(text))
                                && !lang.builtins().contains(&t.text(text))
                        });
                        if !skip && let Some(n) = name && n > 0 {
                            let constant = stmt[..until].iter().any(|t| {
                                matches!(t.text(text), "const" | "uniform" | "override")
                            });
                            let kind = if constant {
                                SymbolKind::Constant
                            } else if body == Body::Aggregate {
                                SymbolKind::Field
                            } else {
                                SymbolKind::Variable
                            };
                            let at = begin + n;
                            let name_lex = code[at];
                            symbols.push(Symbol {
                                name: name_lex.text(text).to_owned(),
                                detail: None,
                                kind,
                                range: code[begin].start..l.end,
                                name_range: name_lex.start..name_lex.end,
                                parent,
                            });
                        }
                    }
                }
                stmt_start = i + 1;
            }
            (Kind::Ident, "fn") if top_level && code.get(i + 1).is_some_and(|n| n.kind == Kind::Ident) => {
                let s = add(&mut symbols, i + 1, SymbolKind::Function, None);
                pending = Some((s, Body::Code));
                i += 1;
            }
            (
                Kind::Ident,
                "struct" | "class" | "interface" | "cbuffer" | "tbuffer" | "technique"
                | "technique10" | "technique11" | "pass" | "enum" | "alias",
            ) if top_level => {
                let kind = match w {
                    "struct" | "interface" | "enum" => SymbolKind::Struct,
                    "cbuffer" | "tbuffer" | "alias" => SymbolKind::TypeAlias,
                    "class" => SymbolKind::Class,
                    _ => SymbolKind::Function,
                };
                if code.get(i + 1).is_some_and(|n| n.kind == Kind::Ident) {
                    let s = add(&mut symbols, i + 1, kind, None);
                    pending = Some((s, Body::Aggregate));
                    i += 1;
                }
            }
            (Kind::Ident, "var" | "let" | "override") if lang == Lang::Wgsl && top_level => {
                // `var<uniform> name: Type;` — skip the address-space generic.
                let mut name_at = i + 1;
                if code.get(name_at).is_some_and(|n| n.text(text) == "<") {
                    let mut depth = 0usize;
                    while let Some(t) = code.get(name_at) {
                        match t.text(text) {
                            "<" => depth += 1,
                            ">" => {
                                depth = depth.saturating_sub(1);
                                if depth == 0 {
                                    name_at += 1;
                                    break;
                                }
                            }
                            _ => {}
                        }
                        name_at += 1;
                    }
                }
                if code.get(name_at).is_some_and(|n| n.kind == Kind::Ident) {
                    let kind = if w == "override" {
                        SymbolKind::Constant
                    } else {
                        SymbolKind::Variable
                    };
                    let s = add(&mut symbols, name_at, kind, Some(w));
                    let semi = (name_at..code.len())
                        .find(|&k| code[k].text(text) == ";")
                        .unwrap_or(name_at);
                    symbols[s].range.end = code[semi].end;
                    i = name_at;
                    stmt_start = semi;
                }
            }
            (Kind::Ident, _) if top_level && !is_declaration_keyword(lang, w) => {
                // C-style function declaration: `type name(...) {` (GLSL/HLSL).
                if word(i + 1) == "("
                    && prev_code(&code, i).is_some_and(|p| p.text(text) != ".")
                    && matching_paren(&code, i + 1, text).is_some_and(|close| {
                        code.get(close + 1).is_some_and(|t| t.text(text) == "{")
                            || code.get(close + 1).is_some_and(|t| t.text(text) == ";")
                    })
                {
                    let kind = if body == Body::Aggregate {
                        SymbolKind::Method
                    } else {
                        SymbolKind::Function
                    };
                    let s = add(&mut symbols, i, kind, None);
                    pending = Some((s, Body::Code));
                }
            }
            _ => {}
        }
        i += 1;
    }
    symbols
}

fn is_declaration_keyword(lang: Lang, word: &str) -> bool {
    lang.keywords().contains(&word)
        || lang.types().contains(&word)
        || lang.builtins().contains(&word)
        || lang.atoms().contains(&word)
        || matches!(word, "layout" | "register" | "packoffset" | "workgroup_size")
}

fn matching_paren(code: &[Lexeme], open: usize, text: &str) -> Option<usize> {
    let mut depth = 0usize;
    for (i, l) in code.iter().enumerate().skip(open) {
        if l.kind != Kind::Punct {
            continue;
        }
        match l.text(text) {
            "(" => depth += 1,
            ")" => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

/// Folding of brace blocks, multi-line comments and directive runs.
pub fn folding(language: &str, text: &str) -> Vec<Fold> {
    let lang = Lang::from_id(language);
    let lexemes = lexer::lex(text);
    let newlines: Vec<usize> = text
        .bytes()
        .enumerate()
        .filter(|&(_, b)| b == b'\n')
        .map(|(i, _)| i)
        .collect();
    let line_of = |off: usize| newlines.partition_point(|&n| n < off) as u32;

    let skip: Vec<ByteRange<usize>> = lexemes
        .iter()
        .filter(|l| matches!(l.kind, Kind::Str | Kind::Comment | Kind::DocComment | Kind::Macro))
        .map(|l| l.start..l.end)
        .collect();
    let mut folds = bracket_folds(text, b'{', b'}', &skip);

    for l in lexemes.iter().filter(|l| l.is_trivia()) {
        let (start, end) = (line_of(l.start), line_of(l.end));
        if end > start {
            folds.push(Fold {
                start_line: start,
                end_line: end,
                kind: FoldKind::Comment,
            });
        }
    }

    let mut run: Option<(u32, u32)> = None;
    let flush = |run: &mut Option<(u32, u32)>, folds: &mut Vec<Fold>| {
        if let Some((s, e)) = run.take() && e > s {
            folds.push(Fold {
                start_line: s,
                end_line: e,
                kind: FoldKind::Imports,
            });
        }
    };
    for (n, line) in text.lines().enumerate() {
        let t = line.trim_start();
        let directive = match lang {
            Lang::Glsl | Lang::Hlsl | Lang::Metal => t.starts_with('#'),
            Lang::Wgsl => {
                t.starts_with("enable ")
                    || t.starts_with("requires ")
                    || t.starts_with("diagnostic(")
                    || t.starts_with("import ")
            }
        };
        if directive {
            run = Some(run.map_or((n as u32, n as u32), |(s, _)| (s, n as u32)));
        } else if !t.is_empty() {
            flush(&mut run, &mut folds);
        }
    }
    flush(&mut run, &mut folds);
    folds
}

fn snippet_item(s: &Snippet) -> CompletionItem {
    let mut item = CompletionItem::new(s.label, CompletionKind::Snippet);
    item.detail = Some(s.detail.to_owned());
    item.insert_text = s.insert.to_owned();
    item.snippet = true;
    item.documentation = Some(format!("**{}**\n\n```\n{}\n```", s.detail, s.insert));
    item
}

fn simple_item(label: &str, kind: CompletionKind) -> CompletionItem {
    CompletionItem::new(label, kind)
}

/// Completion: live templates, keywords, types, intrinsics and local symbols.
pub fn completion(language: &str, text: &str, prefix: &str) -> Vec<CompletionItem> {
    let lang = Lang::from_id(language);
    let mut items: Vec<CompletionItem> = Vec::new();

    for s in lang::snippets(lang) {
        items.push(snippet_item(s));
    }
    for kw in lang.keywords() {
        items.push(simple_item(kw, CompletionKind::Keyword));
    }
    for ty in lang.types() {
        items.push(simple_item(ty, CompletionKind::TypeParameter));
    }
    for b in lang.builtins() {
        items.push(simple_item(b, CompletionKind::Function));
    }
    for sym in outline(language, text) {
        let kind = match sym.kind {
            SymbolKind::Function | SymbolKind::Method => CompletionKind::Function,
            SymbolKind::Struct | SymbolKind::Class | SymbolKind::Interface => CompletionKind::Struct,
            SymbolKind::Constant => CompletionKind::Constant,
            SymbolKind::Field | SymbolKind::Property => CompletionKind::Field,
            SymbolKind::TypeAlias | SymbolKind::Enum => CompletionKind::TypeParameter,
            _ => CompletionKind::Variable,
        };
        let mut item = CompletionItem::new(&sym.name, kind);
        item.detail = Some(format!("{} ({})", lang.name(), sym.kind.name()));
        items.push(item);
    }

    if !prefix.is_empty() {
        let needle = prefix.to_ascii_lowercase();
        items.retain(|item| item.label.to_ascii_lowercase().starts_with(&needle));
    }
    items.sort_by(|a, b| a.label.cmp(&b.label));
    items.dedup_by(|a, b| a.label == b.label);
    items
}

pub fn hover(language: &str, word: &str) -> Option<String> {
    lang::doc(Lang::from_id(language), word)
}

/// Definition within the current document (symbols from the structure view).
pub fn definition(language: &str, text: &str, path: &str, word: &str) -> Vec<Location> {
    if word.is_empty() {
        return Vec::new();
    }
    outline(language, text)
        .into_iter()
        .filter(|sym| sym.name == word)
        .map(|sym| Location {
            path: path.to_owned(),
            range: byte_range(text, sym.name_range.start, sym.name_range.end),
        })
        .collect()
}

/// Lightweight syntax diagnostics: bracket balance, unterminated literals.
pub fn diagnostics(language: &str, text: &str) -> Vec<Diagnostic> {
    let _lang = Lang::from_id(language);
    let lexemes = lexer::lex(text);
    let mut out = Vec::new();
    let mut stack: Vec<(u8, usize)> = Vec::new();

    for l in &lexemes {
        if matches!(l.kind, Kind::Str | Kind::Comment | Kind::DocComment | Kind::Macro) {
            continue;
        }
        let text_of = l.text(text);
        if text_of.len() != 1 {
            continue;
        }
        let b = text_of.as_bytes()[0];
        match b {
            b'{' | b'[' | b'(' => stack.push((b, l.start)),
            b'}' | b']' | b')' => {
                let expected = match b {
                    b'}' => b'{',
                    b']' => b'[',
                    _ => b'(',
                };
                match stack.last() {
                    Some(&(open, _)) if open == expected => {
                        stack.pop();
                    }
                    Some(_) => out.push(Diagnostic::new(
                        byte_range(text, l.start, l.end),
                        Severity::Error,
                        format!("Mismatched '{b}' — expected '{}'", expected),
                    )),
                    None => out.push(Diagnostic::new(
                        byte_range(text, l.start, l.end),
                        Severity::Error,
                        format!("Unexpected '{b}'"),
                    )),
                }
            }
            _ => {}
        }
    }
    for (open, at) in stack {
        out.push(Diagnostic::new(
            byte_range(text, at, at + 1),
            Severity::Warning,
            format!("Unclosed '{open}'"),
        ));
    }

    for l in lexemes.iter().filter(|l| l.end == text.len()) {
        let tail = l.text(text);
        if tail.starts_with("/*") && !tail.ends_with("*/") {
            out.push(Diagnostic::new(
                byte_range(text, l.start, l.end),
                Severity::Warning,
                "Unterminated block comment",
            ));
        } else if tail.starts_with('"') && !tail.ends_with('"') {
            out.push(Diagnostic::new(
                byte_range(text, l.start, l.end),
                Severity::Warning,
                "Unterminated string literal",
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const GLSL: &str = r#"#version 450
layout(location = 0) in vec3 aPos;
uniform mat4 uMVP;
out vec3 vNormal;

struct Light {
    vec3 position;
    float intensity;
};

vec4 shade(vec3 normal) {
    float d = dot(normal, vec3(0.0, 1.0, 0.0));
    return vec4(normal * d, 1.0);
}

void main() {
    gl_Position = uMVP * vec4(aPos, 1.0);
}
"#;

    const WGSL: &str = r#"enable f16;
diagnostic(off, derivative_uniformity);

struct VertexOutput {
    @builtin(position) position: vec4f,
    @location(0) uv: vec2f,
};

@group(0) @binding(0)
var<uniform> params: Params;

fn shade(x: f32) -> f32 {
    return clamp(x, 0.0, 1.0);
}

@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i), 0.0, 0.0, 1.0);
}
"#;

    #[test]
    fn highlights_expected_tokens() {
        let tokens = highlights("glsl", GLSL);
        let kind_at = |needle: &str| {
            let at = GLSL.find(needle).unwrap();
            tokens.iter().find(|t| t.range.start == at).map(|t| t.kind)
        };
        assert_eq!(kind_at("#version"), Some(Highlight::Macro));
        assert_eq!(kind_at("layout"), Some(Highlight::Keyword));
        assert_eq!(kind_at("vec3"), Some(Highlight::Type));
        assert_eq!(kind_at("uMVP"), Some(Highlight::Variable));
        assert_eq!(kind_at("dot("), Some(Highlight::Builtin));
        assert!(tokens.windows(2).all(|w| w[0].range.end <= w[1].range.start));
    }

    #[test]
    fn outline_lists_declarations() {
        let symbols = outline("glsl", GLSL);
        let names: Vec<&str> = symbols.iter().map(|s| s.name.as_str()).collect();
        assert!(names.contains(&"Light"), "{names:?}");
        assert!(names.contains(&"shade"), "{names:?}");
        assert!(names.contains(&"main"), "{names:?}");
        assert!(names.contains(&"uMVP"), "{names:?}");

        let wgsl = outline("wgsl", WGSL);
        let names: Vec<&str> = wgsl.iter().map(|s| s.name.as_str()).collect();
        assert!(names.contains(&"VertexOutput"), "{names:?}");
        assert!(names.contains(&"shade"), "{names:?}");
        assert!(names.contains(&"vs_main"), "{names:?}");
        assert!(names.contains(&"params"), "{names:?}");
    }

    #[test]
    fn folding_includes_braces_and_directives() {
        let folds = folding("glsl", GLSL);
        assert!(folds.iter().any(|f| f.kind == FoldKind::Region));
        let wgsl = folding("wgsl", WGSL);
        assert!(wgsl.iter().any(|f| f.kind == FoldKind::Imports));
    }

    #[test]
    fn completion_offers_templates_and_filtered_items() {
        let all = completion("wgsl", WGSL, "");
        assert!(all.iter().any(|i| i.label == "vs_main" && i.snippet));
        assert!(all.iter().any(|i| i.label == "clamp"));
        let filtered = completion("wgsl", WGSL, "tex");
        assert!(filtered.iter().all(|i| i.label.to_lowercase().starts_with("tex")));
        assert!(filtered.iter().any(|i| i.label == "textureSample"));
    }

    #[test]
    fn definition_finds_local_symbol() {
        let locs = definition("glsl", GLSL, "/p/a.vert", "shade");
        assert_eq!(locs.len(), 1);
        assert_eq!(locs[0].path, "/p/a.vert");
    }

    #[test]
    fn diagnostics_reports_unbalanced_braces() {
        let out = diagnostics("glsl", "void main() { if (true) { }");
        assert!(out.iter().any(|d| d.message.contains("Unclosed")));
        assert!(diagnostics("glsl", "void main() {}").is_empty());
    }

    #[test]
    fn word_at_extracts_identifiers() {
        let text = "vec4 shade(vec3 n)";
        let at = text.find("shade").unwrap() + 2;
        assert_eq!(word_at(text, at), "shade");
    }

    const METAL: &str = r#"#include <metal_stdlib>
using namespace metal;

struct Params {
    float4 color;
};

kernel void add_kernel(uint2 gid [[thread_position_in_grid]], constant Params& params [[buffer(0)]]) {
    float3 n = normalize(float3(gid.x, gid.y, 1.0f));
}
"#;

    #[test]
    fn metal_language_features() {
        let tokens = highlights("metal", METAL);
        let kind_at = |needle: &str| {
            let at = METAL.find(needle).unwrap();
            tokens.iter().find(|t| t.range.start == at).map(|t| t.kind)
        };
        assert_eq!(kind_at("kernel"), Some(Highlight::Keyword));
        assert_eq!(kind_at("float3"), Some(Highlight::Type));
        assert_eq!(kind_at("normalize"), Some(Highlight::Builtin));
        assert_eq!(
            kind_at("thread_position_in_grid"),
            Some(Highlight::Builtin)
        );

        let symbols = outline("metal", METAL);
        let names: Vec<&str> = symbols.iter().map(|s| s.name.as_str()).collect();
        assert!(names.contains(&"Params"), "{names:?}");
        assert!(names.contains(&"add_kernel"), "{names:?}");
        assert!(completion("metal", METAL, "").iter().any(|i| i.label == "kernel" && i.snippet));
    }

    #[test]
    fn repeated_hlsl_declarations_keep_token_kinds() {
        let src = "\
const float3 N = normalize(input.worldNormal);
const float3 L = normalize(g_SunDirection.xyz);
const float3 V = normalize(g_CameraPosition.xyz - input.worldPosition);
const float3 albedo = input.vertexColor * g_Color.rgb;
";
        let tokens = highlights("hlsl", src);
        for needle in ["float3", "normalize"] {
            let mut at = 0;
            let mut seen = 0;
            while let Some(found) = src[at..].find(needle) {
                let start = at + found;
                let kind = tokens
                    .iter()
                    .find(|t| t.range.start == start)
                    .map(|t| t.kind);
                let expected = if needle == "float3" {
                    Highlight::Type
                } else {
                    Highlight::Builtin
                };
                assert_eq!(kind, Some(expected), "{needle} at {start}");
                seen += 1;
                at = start + needle.len();
            }
            let expected_count = if needle == "float3" { 4 } else { 3 };
            assert_eq!(seen, expected_count, "{needle} count");
        }

        let kind_at = |needle: &str| {
            let at = src.find(needle).unwrap();
            tokens.iter().find(|t| t.range.start == at).map(|t| t.kind)
        };
        assert_eq!(kind_at("input"), Some(Highlight::Variable));
        assert_eq!(kind_at("g_SunDirection"), Some(Highlight::Variable));
        assert_eq!(kind_at("g_Color"), Some(Highlight::Variable));
        assert_eq!(kind_at("worldNormal"), Some(Highlight::Property));
    }

    #[test]
    fn user_hlsl_snippet_keeps_all_token_kinds() {
        let src = "\
const float3 N = normalize(input.worldNormal);
    const float3 L = normalize(g_SunDirection.xyz);
    const float3 V = normalize(g_CameraPosition.xyz - input.worldPosition);
    const float3 albedo = input.vertexColor * g_Color.rgb;

    const float mode = g_Params.x;
    const float gridDensity = g_Params.y;
    const float specularStrength = g_Params.z;
    const float emissiveStrength = g_Params.w;
";
        let tokens = highlights("hlsl", src);
        let kind_at = |needle: &str, nth: usize| {
            let mut at = 0;
            for _ in 0..nth {
                at += src[at..].find(needle).unwrap() + needle.len();
            }
            let start = at + src[at..].find(needle).unwrap();
            tokens
                .iter()
                .find(|t| t.range.start == start)
                .map(|t| t.kind)
        };
        for i in 0..4 {
            assert_eq!(kind_at("float3", i), Some(Highlight::Type), "float3 #{i}");
        }
        for i in 0..3 {
            assert_eq!(
                kind_at("normalize", i),
                Some(Highlight::Builtin),
                "normalize #{i}"
            );
        }
        assert_eq!(kind_at("specularStrength", 0), Some(Highlight::Variable));
        assert_eq!(kind_at("g_Params", 2), Some(Highlight::Variable));
    }
}
