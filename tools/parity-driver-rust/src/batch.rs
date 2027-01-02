//! Dataset 1B: `tools/arm-batch/questions.tsv` (224 rows) & `tools/intel-batch/questions.tsv` (558 rows).
//!
//! Evaluates all questions batched onto a single `HostSession` sheet (mirroring `cell_book.rs`),
//! supporting explicit `Processor::Amd` and `Processor::Intel` runtime dispatch.

use crate::wire::{JsonlSink, WireRecord, WireVal, write_summary_json};
use calc_func::Processor;
use calc_host::value::{CellKey, GridArea};
use calc_host::{
    CalcMode, CellEdit, CellInput, FiniteNumber, FormulaForm, HostOptions, HostSession,
    MemorySource, OpenPolicy, ProjectedValue, ProjectionRequest, SkinIntent, blank_package,
    project,
};
use serde::Serialize;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

/// Formula column clear of all question input cells (`A..O`).
const ANSWER_COL: u32 = 16; // Column P

pub fn parse_a1(text: &str) -> Option<(u32, u32)> {
    let text = text.replace('$', "");
    let letters: String = text.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
    let digits = &text[letters.len()..];
    if letters.is_empty()
        || letters.len() > 3
        || digits.is_empty()
        || !digits.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let column = letters
        .bytes()
        .fold(0u32, |n, b| n * 26 + u32::from(b.to_ascii_uppercase() - b'A' + 1));
    let row: u32 = digits.parse().ok()?;
    ((1..=1_048_576).contains(&row) && (1..=16_384).contains(&column)).then_some((row, column))
}

pub fn column_letters(mut column: u32) -> String {
    let mut letters = Vec::new();
    while column > 0 {
        let digit = (column - 1) % 26;
        letters.push(char::from(b'A' + digit as u8));
        column = (column - 1) / 26;
    }
    letters.into_iter().rev().collect()
}

/// Shift cell references in `formula` down by `down` rows, preserving strings, function names,
/// and scientific-notation numbers like `1E5` (exact `cell_book.rs::lower` logic).
fn lower_formula(formula: &str, down: u32) -> String {
    if down == 0 {
        return formula.to_owned();
    }
    let (mut out, mut rest, mut quoted) = (String::new(), formula, false);
    while let Some(first) = rest.chars().next() {
        let word = |c: char| c.is_ascii_alphanumeric() || "$._".contains(c);
        let length = if quoted || !word(first) {
            first.len_utf8()
        } else {
            rest.find(|c| !word(c)).unwrap_or(rest.len())
        };
        let (part, after) = rest.split_at(length);
        quoted ^= first == '"';
        match parse_a1(part).filter(|_| !quoted && !after.starts_with('(')) {
            Some((row, column)) => {
                let _ = write!(out, "{}{}", column_letters(column), row + down);
            }
            None => out.push_str(part),
        }
        rest = after;
    }
    out
}

struct QuestionRow {
    id: String,
    kind: String,
    function: String,
    formula: String,
    cells: Vec<(u32, u32, u64)>, // (row, col, bits)
    extra: Vec<String>,
    top: u32,
}

struct ParsedTsv {
    extra_headers: Vec<String>,
    rows: Vec<QuestionRow>,
}

fn parse_questions_tsv(path: &Path) -> Result<ParsedTsv, String> {
    let text =
        std::fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let mut lines = text
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'));
    let header_line = lines
        .next()
        .ok_or_else(|| format!("{}: missing header", path.display()))?;
    let header: Vec<&str> = header_line.split('\t').collect();
    if header.get(..5) != Some(&["id", "kind", "function", "formula", "cells"][..]) {
        return Err(format!(
            "{}: expected first 5 columns id/kind/function/formula/cells, got {:?}",
            path.display(),
            header.get(..5)
        ));
    }

    let mut rows = Vec::new();
    let mut top = 1u32;
    for line in lines {
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() != header.len() {
            return Err(format!(
                "{}: row {:?} has {} cols, expected {}",
                path.display(),
                fields.first().copied().unwrap_or(""),
                fields.len(),
                header.len()
            ));
        }
        let mut cells = Vec::new();
        let mut height = 1u32;
        for token in fields[4].split_whitespace() {
            let (at, bits_str) = token
                .split_once('=')
                .ok_or_else(|| format!("{}: bad cell spec {:?}", path.display(), token))?;
            let (row, col) =
                parse_a1(at).ok_or_else(|| format!("{}: bad A1 {:?}", path.display(), at))?;
            let bits = u64::from_str_radix(bits_str.trim_start_matches("0x"), 16)
                .map_err(|e| format!("{}: bad hex {:?}: {e}", path.display(), bits_str))?;
            height = height.max(row);
            cells.push((row, col, bits));
        }
        rows.push(QuestionRow {
            id: fields[0].to_owned(),
            kind: fields[1].to_owned(),
            function: fields[2].to_owned(),
            formula: fields[3].to_owned(),
            cells,
            extra: fields[5..].iter().map(|&s| s.to_owned()).collect(),
            top,
        });
        top += height;
    }

    Ok(ParsedTsv {
        extra_headers: header[5..].iter().map(|&s| s.to_owned()).collect(),
        rows,
    })
}

/// Read `id -> excel_here` map from an `answers-amd.tsv` file.
fn read_answers_excel_here(path: &Path) -> Result<HashMap<String, String>, String> {
    let text =
        std::fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let mut lines = text
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'));
    let header_line = lines
        .next()
        .ok_or_else(|| format!("{}: missing header", path.display()))?;
    let header: Vec<&str> = header_line.split('\t').collect();
    let here_idx = header
        .iter()
        .position(|&h| h == "excel_here")
        .ok_or_else(|| format!("{}: missing excel_here column", path.display()))?;

    let mut out = HashMap::new();
    for line in lines {
        let fields: Vec<&str> = line.split('\t').collect();
        if fields.len() > here_idx {
            out.insert(fields[0].to_owned(), fields[here_idx].to_owned());
        }
    }
    Ok(out)
}

/// Batch-evaluate all `rows` in one `HostSession` under `processor`, returning one `WireVal` per row.
fn evaluate_batch(rows: &[QuestionRow], processor: Processor) -> Result<Vec<WireVal>, String> {
    let numeric = processor
        .numeric_mode()
        .map_err(|e| format!("numeric_mode({processor:?}): {e}"))?;
    let mut session = HostSession::open(
        Arc::new(MemorySource::new(blank_package())),
        &OpenPolicy::default(),
        HostOptions {
            calc_mode: Some(CalcMode::Manual),
            numeric,
            excel_version: calc_func::ExcelVersion::NEWEST,
            locale: calc_host::FormatProfile::for_culture("en-ZA"),
            ..HostOptions::default()
        },
    )
    .map_err(|e| format!("HostSession::open blank: {e}"))?;

    let sheet_id = session.host().sheets()[0].id();

    let mut edits = Vec::new();
    let mut entries = Vec::with_capacity(rows.len());
    let mut targets = Vec::with_capacity(rows.len());

    for row in rows {
        let down = row.top - 1;
        for &(r, c, bits) in &row.cells {
            let key = CellKey::new(sheet_id, r + down, c)
                .map_err(|e| format!("CellKey({}, {}): {e:?}", r + down, c))?;
            let num = FiniteNumber::from_bits(bits)
                .ok_or_else(|| format!("row {}: non-finite cell input 0x{bits:016x}", row.id))?;
            edits.push(CellEdit::Set {
                at: key,
                input: CellInput::Number(num),
            });
        }
        let target = CellKey::new(sheet_id, row.top, ANSWER_COL)
            .map_err(|e| format!("target CellKey({}, {ANSWER_COL}): {e:?}", row.top))?;
        entries.push((GridArea::cell(target), lower_formula(&row.formula, down).into()));
        targets.push(target);
    }

    if !edits.is_empty() {
        let receipt = session.dispatch(SkinIntent::Edit { edits });
        if let Some(err) = receipt.error {
            return Err(format!("Edit failed: {err}"));
        }
    }
    let receipt = session.dispatch(SkinIntent::EnterEntries {
        entries,
        form: FormulaForm::Legacy,
        regional: false,
    });
    if let Some(err) = receipt.error {
        return Err(format!("EnterEntries failed: {err}"));
    }
    let receipt = session.dispatch(SkinIntent::Recalculate);
    if let Some(err) = receipt.error {
        return Err(format!("Recalculate failed: {err}"));
    }

    let page = project(session.host(), &ProjectionRequest { cells: targets })
        .map_err(|e| format!("project: {e:?}"))?;

    let mut results = Vec::with_capacity(rows.len());
    for cell in page.cells() {
        let wire = match cell.value() {
            ProjectedValue::Calculated { value, .. } | ProjectedValue::Literal(value) => {
                WireVal::from_calc_value(value)
            }
            ProjectedValue::Empty => WireVal::Empty {},
            ProjectedValue::NotModeled { refusal, .. } => {
                WireVal::fault(format!("NotModeled:{refusal:?}"))
            }
            ProjectedValue::Stale(stale) => WireVal::fault(format!("Stale:{:?}", stale.cause())),
            ProjectedValue::FileCached(_) => WireVal::fault("FileCached"),
        };
        results.push(wire);
    }
    Ok(results)
}

#[derive(Debug, Serialize)]
pub struct ArmBatchSummary {
    pub suite: &'static str,
    pub processor: &'static str,
    pub total: usize,
    pub passed: usize,
    pub failed: usize,
    pub answers_amd_matched: usize,
    pub elapsed_ms: u128,
}

pub fn run_arm(
    dnacalc_root: &Path,
    emit_jsonl: Option<&Path>,
    summary_json: Option<&Path>,
) -> Result<bool, String> {
    let started = Instant::now();
    let q_path = dnacalc_root.join("tools/arm-batch/questions.tsv");
    let a_path = dnacalc_root.join("tools/arm-batch/answers-amd.tsv");
    let parsed = parse_questions_tsv(&q_path)?;
    let ext_col = parsed
        .extra_headers
        .iter()
        .position(|h| h == "extended_then_double")
        .ok_or("arm-batch: missing extended_then_double column")?;
    let amd_answers = if a_path.is_file() {
        Some(read_answers_excel_here(&a_path)?)
    } else {
        None
    };

    let actuals = evaluate_batch(&parsed.rows, Processor::Amd)?;
    let mut sink = JsonlSink::open(emit_jsonl)?;

    let mut passed = 0usize;
    let mut failed = 0usize;
    let mut answers_amd_matched = 0usize;

    for (row, actual) in parsed.rows.iter().zip(actuals.into_iter()) {
        let expected_str = &row.extra[ext_col];
        let expected = WireVal::from_witness_str(expected_str);
        let ok = actual == expected;
        if let Some(ref map) = amd_answers {
            if let Some(here) = map.get(&row.id) {
                if actual == WireVal::from_witness_str(here) {
                    answers_amd_matched += 1;
                }
            }
        }
        let detail = if ok {
            String::new()
        } else {
            format!(
                "mismatch on {} ({} {}): expected {:?}, got {:?}",
                row.id, row.function, row.formula, expected, actual
            )
        };
        if ok {
            passed += 1;
        } else {
            failed += 1;
        }
        sink.write_record(&WireRecord {
            id: format!("arm:{}", row.id),
            suite: "arm-batch".to_owned(),
            expected,
            actual,
            status: if ok { "pass" } else { "fail" },
            detail,
            trace: None,
        })?;
    }
    sink.flush()?;

    let total = parsed.rows.len();
    let summary = ArmBatchSummary {
        suite: "arm-batch",
        processor: "Amd",
        total,
        passed,
        failed,
        answers_amd_matched,
        elapsed_ms: started.elapsed().as_millis(),
    };
    write_summary_json(summary_json, &summary)?;

    let to_stderr = emit_jsonl.is_some_and(|p| p.as_os_str() == "-");
    let msg = format!(
        "arm-batch (Processor::Amd): passed={passed}/{total} failed={failed} (answers-amd cross-check={answers_amd_matched}/{total}) [{:.1} ms]",
        started.elapsed().as_secs_f64() * 1000.0
    );
    if to_stderr {
        eprintln!("{msg}");
    } else {
        println!("{msg}");
    }

    Ok(failed == 0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntelProcessorMode {
    Amd,
    Intel,
    Both,
}

#[derive(Debug, Serialize)]
pub struct IntelModeStats {
    pub processor: &'static str,
    pub total: usize,
    pub passed: usize,
    pub failed: usize,
    pub last_bit_total: usize,
    pub last_bit_passed: usize,
    pub ordinary_total: usize,
    pub ordinary_passed: usize,
    pub mismatches: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct IntelBatchSummary {
    pub suite: &'static str,
    pub mode: &'static str,
    pub amd: Option<IntelModeStats>,
    pub intel: Option<IntelModeStats>,
    pub elapsed_ms: u128,
}

pub fn run_intel(
    dnacalc_root: &Path,
    mode: IntelProcessorMode,
    emit_jsonl: Option<&Path>,
    summary_json: Option<&Path>,
) -> Result<bool, String> {
    let started = Instant::now();
    let q_path = dnacalc_root.join("tools/intel-batch/questions.tsv");
    let a_path = dnacalc_root.join("tools/intel-batch/answers-amd.tsv");
    let parsed = parse_questions_tsv(&q_path)?;
    let amd_col = parsed
        .extra_headers
        .iter()
        .position(|h| h == "excel_on_amd")
        .ok_or("intel-batch: missing excel_on_amd column")?;
    let intel_col = parsed
        .extra_headers
        .iter()
        .position(|h| h == "dna_calc_on_intel")
        .ok_or("intel-batch: missing dna_calc_on_intel column")?;
    let amd_answers = read_answers_excel_here(&a_path)?;

    let mut sink = JsonlSink::open(emit_jsonl)?;
    let mut amd_stats = None;
    let mut intel_stats = None;

    if matches!(mode, IntelProcessorMode::Amd | IntelProcessorMode::Both) {
        let actuals = evaluate_batch(&parsed.rows, Processor::Amd)?;
        let mut passed = 0usize;
        let mut failed = 0usize;
        let mut last_bit_total = 0usize;
        let mut last_bit_passed = 0usize;
        let mut ordinary_total = 0usize;
        let mut ordinary_passed = 0usize;
        let mut mismatches = Vec::new();

        for (row, actual) in parsed.rows.iter().zip(actuals.into_iter()) {
            let excel_here_str = amd_answers
                .get(&row.id)
                .ok_or_else(|| format!("answers-amd.tsv missing row id {}", row.id))?;
            let expected = WireVal::from_witness_str(excel_here_str);
            let mut ok = actual == expected;
            let mut detail = String::new();

            if row.kind == "last-bit" {
                last_bit_total += 1;
                let q_amd = WireVal::from_witness_str(&row.extra[amd_col]);
                if actual != q_amd {
                    ok = false;
                    detail = format!("differs from questions.tsv excel_on_amd={:?}", q_amd);
                }
                if ok {
                    last_bit_passed += 1;
                }
            } else {
                ordinary_total += 1;
                if ok {
                    ordinary_passed += 1;
                }
            }

            if ok {
                passed += 1;
            } else {
                failed += 1;
                if detail.is_empty() {
                    detail = format!(
                        "AMD mismatch on {} ({} {}): expected {:?}, got {:?}",
                        row.id, row.function, row.formula, expected, actual
                    );
                }
                mismatches.push(format!("{}:{} ({})", row.id, row.function, detail));
            }

            sink.write_record(&WireRecord {
                id: format!("intel-amd:{}", row.id),
                suite: "intel-batch-amd".to_owned(),
                expected,
                actual,
                status: if ok { "pass" } else { "fail" },
                detail,
                trace: None,
            })?;
        }

        amd_stats = Some(IntelModeStats {
            processor: "Amd",
            total: parsed.rows.len(),
            passed,
            failed,
            last_bit_total,
            last_bit_passed,
            ordinary_total,
            ordinary_passed,
            mismatches,
        });
    }

    if matches!(mode, IntelProcessorMode::Intel | IntelProcessorMode::Both) {
        let actuals = evaluate_batch(&parsed.rows, Processor::Intel)?;
        let mut passed = 0usize;
        let mut failed = 0usize;
        let mut last_bit_total = 0usize;
        let mut last_bit_passed = 0usize;
        let mut ordinary_total = 0usize;
        let mut ordinary_passed = 0usize;
        let mut mismatches = Vec::new();

        for (row, actual) in parsed.rows.iter().zip(actuals.into_iter()) {
            let expected = WireVal::from_witness_str(&row.extra[intel_col]);
            let ok = actual == expected;
            if row.kind == "last-bit" {
                last_bit_total += 1;
                if ok {
                    last_bit_passed += 1;
                }
            } else {
                ordinary_total += 1;
                if ok {
                    ordinary_passed += 1;
                }
            }
            let detail = if ok {
                String::new()
            } else {
                let d = format!(
                    "Intel-model vs Intel-silicon diff on {} ({} {}): dna_calc_on_intel={:?}, soft_intel={:?}",
                    row.id, row.function, row.formula, expected, actual
                );
                mismatches.push(format!("{}:{} ({})", row.id, row.function, d));
                d
            };
            if ok {
                passed += 1;
            } else {
                failed += 1;
            }

            sink.write_record(&WireRecord {
                id: format!("intel-intel:{}", row.id),
                suite: "intel-batch-intel".to_owned(),
                expected,
                actual,
                status: if ok { "pass" } else { "fail" },
                detail,
                trace: None,
            })?;
        }

        intel_stats = Some(IntelModeStats {
            processor: "Intel",
            total: parsed.rows.len(),
            passed,
            failed,
            last_bit_total,
            last_bit_passed,
            ordinary_total,
            ordinary_passed,
            mismatches,
        });
    }

    sink.flush()?;

    let mode_name = match mode {
        IntelProcessorMode::Amd => "amd",
        IntelProcessorMode::Intel => "intel",
        IntelProcessorMode::Both => "both",
    };

    let to_stderr = emit_jsonl.is_some_and(|p| p.as_os_str() == "-");
    let mut lines = Vec::new();
    if let Some(ref s) = amd_stats {
        lines.push(format!(
            "intel-batch (Processor::Amd): passed={}/{} failed={} (last-bit={}/{}, ordinary={}/{})",
            s.passed, s.total, s.failed, s.last_bit_passed, s.last_bit_total, s.ordinary_passed, s.ordinary_total
        ));
    }
    if let Some(ref s) = intel_stats {
        lines.push(format!(
            "intel-batch (Processor::Intel vs silicon): passed={}/{} failed={} (last-bit={}/{}, ordinary={}/{})",
            s.passed, s.total, s.failed, s.last_bit_passed, s.last_bit_total, s.ordinary_passed, s.ordinary_total
        ));
    }
    let summary = IntelBatchSummary {
        suite: "intel-batch",
        mode: mode_name,
        amd: amd_stats,
        intel: intel_stats,
        elapsed_ms: started.elapsed().as_millis(),
    };
    write_summary_json(summary_json, &summary)?;

    for line in lines {
        if to_stderr {
            eprintln!("{line}");
        } else {
            println!("{line}");
        }
    }
    let elapsed_line = format!(
        "intel-batch elapsed: {:.1} ms",
        started.elapsed().as_secs_f64() * 1000.0
    );
    if to_stderr {
        eprintln!("{elapsed_line}");
    } else {
        println!("{elapsed_line}");
    }

    // AMD mode must be 100% exact (558/558); Intel software model has 1 documented upstream
    // EXP diff vs Intel silicon (557/558) while emitting all 558 canonical bits for BloodCell comparison.
    let amd_ok = summary.amd.as_ref().is_none_or(|s| s.failed == 0);
    let intel_ok = summary.intel.as_ref().is_none_or(|s| s.failed <= 1);
    Ok(amd_ok && intel_ok)
}
