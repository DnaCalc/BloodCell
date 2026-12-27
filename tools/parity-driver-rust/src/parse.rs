//! Differential syntax oracle subcommands (`parse` and `parse-captures`).
//!
//! Invokes `$DNACALC_ROOT`'s `calc_fml::syntax::lex` and `calc_fml::syntax::parse_formula`
//! directly and streams one canonical JSONL line per formula containing:
//! - `id`, `formula`, `source_text`
//! - `shape` (iterative canonical S-expression over `tree.root()`) and `expr_shape`
//! - `tokens` (tree tokens in source order, with `TokenKind` ordinal `0..=32`, Debug name,
//!   UTF-16 `start`/`end`, `text`, `missing`, and `trivia` from `leading_trivia()`)
//! - `diagnostics` (`SyntaxDiagnosticKind` Debug name `"Message"|"UnsupportedSyntax"`,
//!   UTF-16 `start`/`end`, and verbatim `message`)
//! - optional `lex_tokens` when `--include-lex` is passed.

use crate::captures::{CaptureCrate, discover_captures};
use crate::wire::{JsonlSink, write_summary_json};
use calc_fml::syntax::{
    SyntaxChild, SyntaxDiagnostic, SyntaxDiagnosticKind, SyntaxKind, SyntaxNode, Token, TokenKind,
    Trivia, lex, parse_formula,
};
use calc_verdict::CaptureRecord;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::time::Instant;

#[derive(Deserialize)]
struct ParseInputLine {
    #[serde(default)]
    id: Option<String>,
    formula: String,
}

#[derive(Serialize)]
struct WireTrivia<'a> {
    kind: u32,
    name: &'static str,
    start: u32,
    end: u32,
    text: &'a str,
}

#[derive(Serialize)]
struct WireLexToken<'a> {
    kind: u32,
    name: &'static str,
    start: u32,
    end: u32,
    text: &'a str,
}

#[derive(Serialize)]
struct WireToken<'a> {
    kind: u32,
    name: &'static str,
    start: u32,
    end: u32,
    text: &'a str,
    missing: bool,
    trivia: Vec<WireTrivia<'a>>,
}

#[derive(Serialize)]
struct WireDiagnostic<'a> {
    kind: &'static str,
    start: u32,
    end: u32,
    message: &'a str,
}

#[derive(Serialize)]
struct WireParseRecord<'a> {
    id: &'a str,
    formula: &'a str,
    source_text: String,
    shape: String,
    expr_shape: Option<String>,
    tokens: Vec<WireToken<'a>>,
    diagnostics: Vec<WireDiagnostic<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    lex_tokens: Option<Vec<WireLexToken<'a>>>,
}

#[derive(Serialize)]
struct ParseSummary {
    mode: &'static str,
    total: usize,
    with_diagnostics: usize,
    lossless_ok: usize,
    lossless_failed: usize,
    lex_consistent: usize,
    lex_inconsistent: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    capture_files: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    duplicates_skipped: Option<usize>,
    elapsed_ms: u128,
}

/// Exact `TokenKind` ordinal (`0..=32`) matching `crates/calc-fml/src/syntax/token.rs`
/// and `docs/design/calc_syntax-map.md` §2.
pub fn token_kind_ordinal(kind: TokenKind) -> u32 {
    match kind {
        TokenKind::Equals => 0,
        TokenKind::NotEqual => 1,
        TokenKind::Less => 2,
        TokenKind::LessEqual => 3,
        TokenKind::Greater => 4,
        TokenKind::GreaterEqual => 5,
        TokenKind::Number => 6,
        TokenKind::Identifier => 7,
        TokenKind::ErrorLiteral => 8,
        TokenKind::QuotedIdentifier => 9,
        TokenKind::BracketedQualifier => 10,
        TokenKind::StringLiteral => 11,
        TokenKind::LParen => 12,
        TokenKind::RParen => 13,
        TokenKind::Comma => 14,
        TokenKind::Colon => 15,
        TokenKind::Ampersand => 16,
        TokenKind::Plus => 17,
        TokenKind::Minus => 18,
        TokenKind::Percent => 19,
        TokenKind::Caret => 20,
        TokenKind::Star => 21,
        TokenKind::Slash => 22,
        TokenKind::Dot => 23,
        TokenKind::At => 24,
        TokenKind::Hash => 25,
        TokenKind::Bang => 26,
        TokenKind::LBrace => 27,
        TokenKind::RBrace => 28,
        TokenKind::Semicolon => 29,
        TokenKind::Whitespace => 30,
        TokenKind::Unknown => 31,
        TokenKind::Eof => 32,
    }
}

/// Exact `TokenKind` Rust Debug name matching `format!("{kind:?}")`.
pub fn token_kind_name(kind: TokenKind) -> &'static str {
    match kind {
        TokenKind::Equals => "Equals",
        TokenKind::NotEqual => "NotEqual",
        TokenKind::Less => "Less",
        TokenKind::LessEqual => "LessEqual",
        TokenKind::Greater => "Greater",
        TokenKind::GreaterEqual => "GreaterEqual",
        TokenKind::Number => "Number",
        TokenKind::Identifier => "Identifier",
        TokenKind::ErrorLiteral => "ErrorLiteral",
        TokenKind::QuotedIdentifier => "QuotedIdentifier",
        TokenKind::BracketedQualifier => "BracketedQualifier",
        TokenKind::StringLiteral => "StringLiteral",
        TokenKind::LParen => "LParen",
        TokenKind::RParen => "RParen",
        TokenKind::Comma => "Comma",
        TokenKind::Colon => "Colon",
        TokenKind::Ampersand => "Ampersand",
        TokenKind::Plus => "Plus",
        TokenKind::Minus => "Minus",
        TokenKind::Percent => "Percent",
        TokenKind::Caret => "Caret",
        TokenKind::Star => "Star",
        TokenKind::Slash => "Slash",
        TokenKind::Dot => "Dot",
        TokenKind::At => "At",
        TokenKind::Hash => "Hash",
        TokenKind::Bang => "Bang",
        TokenKind::LBrace => "LBrace",
        TokenKind::RBrace => "RBrace",
        TokenKind::Semicolon => "Semicolon",
        TokenKind::Whitespace => "Whitespace",
        TokenKind::Unknown => "Unknown",
        TokenKind::Eof => "Eof",
    }
}

/// Canonical short `SyntaxKind` name matching `crates/calc-fml/tests/acceptance.rs::kind_name`
/// and `docs/design/calc_syntax-map.md` §3.
pub fn syntax_kind_name(kind: SyntaxKind) -> &'static str {
    match kind {
        SyntaxKind::FormulaRoot => "Root",
        SyntaxKind::NumberLiteralExpr => "Num",
        SyntaxKind::StringLiteralExpr => "Str",
        SyntaxKind::ErrorLiteralExpr => "Err",
        SyntaxKind::ArrayLiteralExpr => "Array",
        SyntaxKind::IdentifierExpr => "Id",
        SyntaxKind::QuotedIdentifierExpr => "QuotedId",
        SyntaxKind::QualifiedReferenceExpr => "Qualified",
        SyntaxKind::SheetSpan3DReferenceExpr => "SheetSpan",
        SyntaxKind::CallExpr => "Call",
        SyntaxKind::InvokeExpr => "Invoke",
        SyntaxKind::ArgumentList => "Args",
        SyntaxKind::BinaryExpr => "Binary",
        SyntaxKind::PrefixExpr => "Prefix",
        SyntaxKind::PostfixExpr => "Postfix",
        SyntaxKind::GroupingExpr => "Group",
        SyntaxKind::RangeExpr => "Range",
        SyntaxKind::TrimRangeExpr => "TrimRange",
        SyntaxKind::IntersectionExpr => "Intersect",
        SyntaxKind::UnionExpr => "Union",
        SyntaxKind::OmittedArgExpr => "Omitted",
        SyntaxKind::MissingExpr => "Missing",
        SyntaxKind::UnsupportedExpr => "Unsupported",
    }
}

fn diagnostic_kind_name(kind: &SyntaxDiagnosticKind) -> &'static str {
    match kind {
        SyntaxDiagnosticKind::Message => "Message",
        SyntaxDiagnosticKind::UnsupportedSyntax => "UnsupportedSyntax",
    }
}

/// Iterative (O(1) native stack) canonical S-expression rendering matching
/// `crates/calc-fml/tests/acceptance.rs::shape`:
/// `Kind(child child ...)` with tokens as their text (`?` for missing tokens) and trivia omitted.
pub fn format_shape(root: &SyntaxNode) -> String {
    enum Frame<'a> {
        Child(&'a SyntaxChild),
        Space,
        CloseParen,
    }

    let mut out = String::new();
    let mut stack: Vec<Frame<'_>> = Vec::new();

    fn push_node<'a>(node: &'a SyntaxNode, out: &mut String, stack: &mut Vec<Frame<'a>>) {
        out.push_str(syntax_kind_name(node.kind()));
        out.push('(');
        stack.push(Frame::CloseParen);
        let children = node.children();
        for idx in (0..children.len()).rev() {
            stack.push(Frame::Child(&children[idx]));
            if idx > 0 {
                stack.push(Frame::Space);
            }
        }
    }

    push_node(root, &mut out, &mut stack);
    while let Some(frame) = stack.pop() {
        match frame {
            Frame::Child(SyntaxChild::Node(inner)) => {
                push_node(inner, &mut out, &mut stack);
            }
            Frame::Child(SyntaxChild::Token(token)) => {
                if token.is_missing() {
                    out.push('?');
                } else {
                    out.push_str(token.text());
                }
            }
            Frame::Space => out.push(' '),
            Frame::CloseParen => out.push(')'),
        }
    }
    out
}

fn encode_trivia(trivia: &Trivia) -> WireTrivia<'_> {
    let span = trivia.span();
    WireTrivia {
        kind: token_kind_ordinal(TokenKind::Whitespace),
        name: token_kind_name(TokenKind::Whitespace),
        start: span.start as u32,
        end: span.end() as u32,
        text: trivia.text(),
    }
}

fn encode_token(token: &Token) -> WireToken<'_> {
    let span = token.span();
    let kind = token.kind();
    WireToken {
        kind: token_kind_ordinal(kind),
        name: token_kind_name(kind),
        start: span.start as u32,
        end: span.end() as u32,
        text: token.text(),
        missing: token.is_missing(),
        trivia: token.leading_trivia().iter().map(encode_trivia).collect(),
    }
}

fn encode_lex_token(token: &Token) -> WireLexToken<'_> {
    let span = token.span();
    let kind = token.kind();
    WireLexToken {
        kind: token_kind_ordinal(kind),
        name: token_kind_name(kind),
        start: span.start as u32,
        end: span.end() as u32,
        text: token.text(),
    }
}

fn encode_diagnostic(diag: &SyntaxDiagnostic) -> WireDiagnostic<'_> {
    WireDiagnostic {
        kind: diagnostic_kind_name(&diag.kind),
        start: diag.span.start as u32,
        end: diag.span.end() as u32,
        message: &diag.message,
    }
}

/// Checks that flattening `(leading_trivia..., non-missing token)` across `tree_tokens`
/// reproduces `raw_lex_tokens` identically (kind, span, text).
fn lex_matches_tree_tokens(raw_lex_tokens: &[Token], tree_tokens: &[&Token]) -> bool {
    let mut lex_idx = 0usize;
    for tok in tree_tokens {
        for tr in tok.leading_trivia() {
            let Some(raw) = raw_lex_tokens.get(lex_idx) else {
                return false;
            };
            if raw.kind() != TokenKind::Whitespace
                || raw.span() != tr.span()
                || raw.text() != tr.text()
            {
                return false;
            }
            lex_idx += 1;
        }
        if tok.is_missing() {
            continue;
        }
        let Some(raw) = raw_lex_tokens.get(lex_idx) else {
            return false;
        };
        if raw.kind() != tok.kind() || raw.span() != tok.span() || raw.text() != tok.text() {
            return false;
        }
        lex_idx += 1;
    }
    lex_idx == raw_lex_tokens.len()
}

struct Counters {
    total: usize,
    with_diagnostics: usize,
    lossless_ok: usize,
    lossless_failed: usize,
    lex_consistent: usize,
    lex_inconsistent: usize,
}

impl Counters {
    fn new() -> Self {
        Self {
            total: 0,
            with_diagnostics: 0,
            lossless_ok: 0,
            lossless_failed: 0,
            lex_consistent: 0,
            lex_inconsistent: 0,
        }
    }
}

fn process_one(
    id: &str,
    formula: &str,
    include_lex: bool,
    sink: &mut JsonlSink,
    counters: &mut Counters,
) -> Result<(), String> {
    let raw_lex = lex(formula);
    let tree = parse_formula(formula);
    let source_text = tree.source_text();
    let tree_tokens = tree.tokens();

    counters.total += 1;
    if !tree.diagnostics().is_empty() {
        counters.with_diagnostics += 1;
    }
    if source_text == formula {
        counters.lossless_ok += 1;
    } else {
        counters.lossless_failed += 1;
    }
    if lex_matches_tree_tokens(&raw_lex, &tree_tokens) {
        counters.lex_consistent += 1;
    } else {
        counters.lex_inconsistent += 1;
    }

    let shape = format_shape(tree.root());
    let expr_shape = tree.expression().map(format_shape);
    let tokens: Vec<WireToken<'_>> = tree_tokens.iter().map(|t| encode_token(t)).collect();
    let diagnostics: Vec<WireDiagnostic<'_>> =
        tree.diagnostics().iter().map(encode_diagnostic).collect();
    let lex_tokens = if include_lex {
        Some(raw_lex.iter().map(encode_lex_token).collect())
    } else {
        None
    };

    let record = WireParseRecord {
        id,
        formula,
        source_text,
        shape,
        expr_shape,
        tokens,
        diagnostics,
        lex_tokens,
    };
    sink.write_record(&record)
}

fn open_output_sink(out_path: Option<&Path>) -> Result<JsonlSink, String> {
    match out_path {
        Some(p) => JsonlSink::open(Some(p)),
        None => JsonlSink::open(Some(Path::new("-"))),
    }
}

pub fn run_stream(
    input_path: Option<&Path>,
    plain: bool,
    include_lex: bool,
    limit: Option<usize>,
    out_path: Option<&Path>,
    summary_json: Option<&Path>,
) -> Result<bool, String> {
    let start = Instant::now();
    let reader: Box<dyn BufRead> = match input_path {
        None => Box::new(BufReader::new(io::stdin().lock())),
        Some(p) if p.as_os_str() == "-" => Box::new(BufReader::new(io::stdin().lock())),
        Some(p) => {
            let file = File::open(p).map_err(|e| format!("open {}: {e}", p.display()))?;
            Box::new(BufReader::new(file))
        }
    };

    let mut sink = open_output_sink(out_path)?;
    let mut counters = Counters::new();
    let mut line_buf = String::new();
    let mut line_no = 0usize;
    let mut reader = reader;

    loop {
        line_buf.clear();
        let n = reader
            .read_line(&mut line_buf)
            .map_err(|e| format!("read input line {}: {e}", line_no + 1))?;
        if n == 0 {
            break;
        }
        line_no += 1;

        if plain {
            let trimmed = line_buf
                .strip_suffix('\n')
                .unwrap_or(&line_buf);
            let formula = trimmed.strip_suffix('\r').unwrap_or(trimmed);
            let id = format!("line:{line_no}");
            process_one(&id, formula, include_lex, &mut sink, &mut counters)?;
        } else {
            let trimmed = line_buf.trim();
            if trimmed.is_empty() {
                continue;
            }
            let parsed: ParseInputLine = serde_json::from_str(trimmed).map_err(|e| {
                format!(
                    "parse JSONL input line {line_no}: {e} (pass --plain for raw formula lines)"
                )
            })?;
            let id = parsed
                .id
                .unwrap_or_else(|| format!("line:{line_no}"));
            process_one(&id, &parsed.formula, include_lex, &mut sink, &mut counters)?;
        }

        if let Some(cap) = limit {
            if counters.total >= cap {
                break;
            }
        }
    }

    sink.flush()?;

    let summary = ParseSummary {
        mode: if plain { "parse-plain" } else { "parse-jsonl" },
        total: counters.total,
        with_diagnostics: counters.with_diagnostics,
        lossless_ok: counters.lossless_ok,
        lossless_failed: counters.lossless_failed,
        lex_consistent: counters.lex_consistent,
        lex_inconsistent: counters.lex_inconsistent,
        capture_files: None,
        duplicates_skipped: None,
        elapsed_ms: start.elapsed().as_millis(),
    };
    write_summary_json(summary_json, &summary)?;

    Ok(counters.lossless_failed == 0 && counters.lex_inconsistent == 0)
}

pub fn run_captures(
    dnacalc_root: &Path,
    crate_sel: CaptureCrate,
    filter: Option<&str>,
    limit: Option<usize>,
    dedup: bool,
    include_lex: bool,
    out_path: Option<&Path>,
    summary_json: Option<&Path>,
) -> Result<bool, String> {
    let start = Instant::now();
    let discovered = discover_captures(dnacalc_root, crate_sel, filter)?;
    let mut sink = open_output_sink(out_path)?;
    let mut counters = Counters::new();
    let mut seen_formulas: HashSet<String> = HashSet::new();
    let mut duplicates_skipped = 0usize;

    'outer: for cap in &discovered {
        let bytes = std::fs::read(&cap.capture_path)
            .map_err(|e| format!("read {}: {e}", cap.capture_path.display()))?;
        let record = CaptureRecord::decode(&bytes)
            .map_err(|e| format!("decode {}: {e}", cap.capture_path.display()))?;
        for fc in &record.formulas {
            let Some(formula) = fc.formula.as_deref() else {
                continue;
            };
            if dedup && !seen_formulas.insert(formula.to_owned()) {
                duplicates_skipped += 1;
                continue;
            }
            let id = format!(
                "{}:{}:{}!{}",
                cap.crate_name,
                cap.rel_path,
                fc.cell.sheet(),
                fc.cell.a1()
            );
            process_one(&id, formula, include_lex, &mut sink, &mut counters)?;
            if let Some(max_rows) = limit {
                if counters.total >= max_rows {
                    break 'outer;
                }
            }
        }
    }

    sink.flush()?;

    let summary = ParseSummary {
        mode: "parse-captures",
        total: counters.total,
        with_diagnostics: counters.with_diagnostics,
        lossless_ok: counters.lossless_ok,
        lossless_failed: counters.lossless_failed,
        lex_consistent: counters.lex_consistent,
        lex_inconsistent: counters.lex_inconsistent,
        capture_files: Some(discovered.len()),
        duplicates_skipped: Some(duplicates_skipped),
        elapsed_ms: start.elapsed().as_millis(),
    };
    write_summary_json(summary_json, &summary)?;

    Ok(counters.lossless_failed == 0 && counters.lex_inconsistent == 0)
}
