//! Canonical JSONL wire encoding shared between Rust and BloodCell parity drivers.
//!
//! Contract (`PROJECT.md` L148–155):
//! - Number: `{"t":"n","bits":"<16-lower-hex>"}` (exact IEEE-754 `f64::to_bits()`, preserving `-0.0` `8000000000000000`)
//! - Bool:   `{"t":"b","v":true|false}`
//! - Text:   `{"t":"s","v":"..."}` (plus `"u16":[...]` ONLY when lone surrogates exist so UTF-16 is lossless)
//! - Empty:  `{"t":"e"}`
//! - Error:  `{"t":"err","code":"#DIV/0!"|...}` (exact canonical Excel spelling)
//! - Array:  `{"t":"arr","r":<rows>,"c":<cols>,"cells":[...]}` (row-major)
//! - Fault:  `{"t":"fault","kind":"..."}`

use calc_value::{CalcValue, CoreRef, ExcelText, WorksheetErrorCode};
use serde::Serialize;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "t")]
pub enum WireVal {
    #[serde(rename = "n")]
    Number { bits: String },
    #[serde(rename = "b")]
    Bool { v: bool },
    #[serde(rename = "s")]
    Text {
        v: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        u16: Option<Vec<u16>>,
    },
    #[serde(rename = "e")]
    Empty {},
    #[serde(rename = "err")]
    Error { code: String },
    #[serde(rename = "arr")]
    Array {
        r: usize,
        c: usize,
        cells: Vec<WireVal>,
    },
    #[serde(rename = "fault")]
    Fault { kind: String },
}

impl WireVal {
    pub fn from_bits(bits: u64) -> Self {
        WireVal::Number {
            bits: format!("{bits:016x}"),
        }
    }

    pub fn from_f64(n: f64) -> Self {
        Self::from_bits(n.to_bits())
    }

    pub fn from_excel_text(text: &ExcelText) -> Self {
        let units = text.utf16_code_units();
        match String::from_utf16(units) {
            Ok(v) => WireVal::Text { v, u16: None },
            Err(_) => WireVal::Text {
                v: text.to_string_lossy(),
                u16: Some(units.to_vec()),
            },
        }
    }

    pub fn from_str_text(s: &str) -> Self {
        WireVal::Text {
            v: s.to_owned(),
            u16: None,
        }
    }

    pub fn from_error(code: WorksheetErrorCode) -> Self {
        WireVal::Error {
            code: code.excel_spelling().to_owned(),
        }
    }

    pub fn fault(kind: impl Into<String>) -> Self {
        WireVal::Fault { kind: kind.into() }
    }

    pub fn from_calc_value(value: &CalcValue) -> Self {
        match value.core_ref() {
            CoreRef::Number(n) => Self::from_f64(n),
            CoreRef::Text(t) => Self::from_excel_text(t),
            CoreRef::Logical(b) => WireVal::Bool { v: b },
            CoreRef::Error(code) => Self::from_error(code),
            CoreRef::Empty => WireVal::Empty {},
            CoreRef::Missing => WireVal::fault("Missing"),
            CoreRef::Array(arr) => {
                let shape = arr.shape();
                let mut cells = Vec::with_capacity(shape.rows * shape.cols);
                for r in 0..shape.rows {
                    for c in 0..shape.cols {
                        if let Some(cell) = arr.get(r, c) {
                            cells.push(Self::from_calc_value(cell));
                        } else {
                            cells.push(WireVal::Empty {});
                        }
                    }
                }
                WireVal::Array {
                    r: shape.rows,
                    c: shape.cols,
                    cells,
                }
            }
            CoreRef::Reference(_) => WireVal::fault("Reference"),
        }
    }

    /// Parse legacy witness/batch string encoding (`0x...`, `text:...`, `logical:True`, `error:Value`,
    /// `blank`, `fault:...`, or `calc_verdict::encode_result` tokens) into canonical `WireVal`.
    pub fn from_witness_str(s: &str) -> Self {
        if let Some(hex) = s.strip_prefix("0x") {
            if hex.len() == 16 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                return WireVal::Number {
                    bits: hex.to_ascii_lowercase(),
                };
            }
        }
        if let Some(rest) = s.strip_prefix("number:0x") {
            if rest.len() == 16 && rest.bytes().all(|b| b.is_ascii_hexdigit()) {
                return WireVal::Number {
                    bits: rest.to_ascii_lowercase(),
                };
            }
        }
        if let Some(rest) = s.strip_prefix("text:") {
            return WireVal::from_str_text(rest);
        }
        if let Some(rest) = s.strip_prefix("utf16:") {
            let units: Option<Vec<u16>> = rest
                .split(',')
                .filter(|p| !p.is_empty())
                .map(|p| u16::from_str_radix(p.trim_start_matches("0x"), 16).ok())
                .collect();
            if let Some(units) = units {
                let text = ExcelText::from_utf16_code_units(units);
                return Self::from_excel_text(&text);
            }
        }
        match s {
            "logical:true" | "logical:True" | "TRUE" | "true" => {
                return WireVal::Bool { v: true };
            }
            "logical:false" | "logical:False" | "FALSE" | "false" => {
                return WireVal::Bool { v: false };
            }
            "blank" | "empty" => return WireVal::Empty {},
            _ => {}
        }
        if let Some(code) = s.strip_prefix("error:") {
            let spelling = match code {
                "Null" | "#NULL!" => "#NULL!",
                "Div0" | "#DIV/0!" => "#DIV/0!",
                "Value" | "#VALUE!" => "#VALUE!",
                "Ref" | "#REF!" => "#REF!",
                "Name" | "#NAME?" => "#NAME?",
                "Num" | "#NUM!" => "#NUM!",
                "NA" | "#N/A" => "#N/A",
                "Busy" | "#BUSY!" => "#BUSY!",
                "GettingData" | "#GETTING_DATA" => "#GETTING_DATA",
                "Spill" | "#SPILL!" => "#SPILL!",
                "Calc" | "#CALC!" => "#CALC!",
                "Field" | "#FIELD!" => "#FIELD!",
                "Blocked" | "#BLOCKED!" => "#BLOCKED!",
                "Connect" | "#CONNECT!" => "#CONNECT!",
                other => other,
            };
            return WireVal::Error {
                code: spelling.to_owned(),
            };
        }
        if s.starts_with('#') {
            return WireVal::Error { code: s.to_owned() };
        }
        if let Some(kind) = s.strip_prefix("fault:") {
            return WireVal::fault(kind);
        }
        // Fallback: try calc_verdict::decode_argument for JSON-formatted tokens (e.g. `{"u16":[...]}` or `[[...]]`)
        if let Ok(json_val) = serde_json::from_str::<serde_json::Value>(s) {
            if let Ok(cv) = calc_verdict::decode_argument(&json_val, "witness") {
                return Self::from_calc_value(&cv);
            }
        }
        WireVal::fault(format!("UnparsedToken:{s}"))
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct WireRecord {
    pub id: String,
    pub suite: String,
    pub expected: WireVal,
    pub actual: WireVal,
    pub status: &'static str,
    pub detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trace: Option<serde_json::Value>,
}

pub struct JsonlSink {
    writer: Option<BufWriter<Box<dyn Write>>>,
}

impl JsonlSink {
    pub fn none() -> Self {
        Self { writer: None }
    }

    pub fn open(path: Option<&Path>) -> Result<Self, String> {
        match path {
            None => Ok(Self::none()),
            Some(p) if p.as_os_str() == "-" => Ok(Self {
                writer: Some(BufWriter::new(Box::new(io::stdout()))),
            }),
            Some(p) => {
                if let Some(parent) = p.parent() {
                    if !parent.as_os_str().is_empty() {
                        std::fs::create_dir_all(parent)
                            .map_err(|e| format!("create dir {}: {e}", parent.display()))?;
                    }
                }
                let file =
                    File::create(p).map_err(|e| format!("create {}: {e}", p.display()))?;
                Ok(Self {
                    writer: Some(BufWriter::new(Box::new(file))),
                })
            }
        }
    }

    pub fn write_record<T: Serialize>(&mut self, record: &T) -> Result<(), String> {
        if let Some(w) = self.writer.as_mut() {
            serde_json::to_writer(&mut *w, record)
                .map_err(|e| format!("json serialize: {e}"))?;
            w.write_all(b"\n").map_err(|e| format!("json write: {e}"))?;
        }
        Ok(())
    }

    pub fn flush(&mut self) -> Result<(), String> {
        if let Some(w) = self.writer.as_mut() {
            w.flush().map_err(|e| format!("json flush: {e}"))?;
        }
        Ok(())
    }
}

pub fn write_summary_json<T: Serialize>(path: Option<&Path>, summary: &T) -> Result<(), String> {
    if let Some(p) = path {
        if let Some(parent) = p.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("create dir {}: {e}", parent.display()))?;
            }
        }
        let body = serde_json::to_string_pretty(summary)
            .map_err(|e| format!("serialize summary: {e}"))?;
        std::fs::write(p, format!("{body}\n"))
            .map_err(|e| format!("write {}: {e}", p.display()))?;
    }
    Ok(())
}
