//! Dataset 1A: `x87_excel_ground_truth.tsv` (252 rows: 139 EXP + 113 LN).
//!
//! Invokes `calc_func::invoke` under `Processor::Amd` (`NumericMode::Model(ProcessorModel::Amd)`)
//! and checks exact 0-ULP `f64::to_bits()` equality against Excel on AMD.

use crate::wire::{JsonlSink, WireRecord, WireVal, write_summary_json};
use calc_func::value::{CalcValue, NumericMode};
use calc_func::{
    EvalServices, FunctionCallScratch, Notation, PreparedArguments, Processor, catalogue, invoke,
};
use serde::Serialize;
use std::path::Path;
use std::time::Instant;

struct SliceArgs<'a>(&'a [CalcValue]);

impl PreparedArguments for SliceArgs<'_> {
    fn count(&self) -> usize {
        self.0.len()
    }
    fn argument(&mut self, index: usize) -> CalcValue {
        self.0[index].clone()
    }
}

#[derive(Debug, Serialize)]
pub struct X87Summary {
    pub suite: &'static str,
    pub processor: &'static str,
    pub total: usize,
    pub passed: usize,
    pub failed: usize,
    pub exp_passed: usize,
    pub exp_total: usize,
    pub ln_passed: usize,
    pub ln_total: usize,
    pub elapsed_ms: u128,
}

pub fn run(
    dnacalc_root: &Path,
    emit_jsonl: Option<&Path>,
    summary_json: Option<&Path>,
) -> Result<bool, String> {
    let started = Instant::now();
    let tsv_path =
        dnacalc_root.join("crates/calc-func/src/ported/excel_numeric/x87_excel_ground_truth.tsv");
    let text = std::fs::read_to_string(&tsv_path)
        .map_err(|e| format!("read {}: {e}", tsv_path.display()))?;

    let mode: NumericMode = Processor::Amd
        .numeric_mode()
        .map_err(|e| format!("Processor::Amd numeric_mode: {e}"))?;
    let exp_target = catalogue()
        .resolve_surface(Notation::Call, "EXP")
        .map_err(|e| format!("resolve EXP: {e:?}"))?;
    let ln_target = catalogue()
        .resolve_surface(Notation::Call, "LN")
        .map_err(|e| format!("resolve LN: {e:?}"))?;

    let mut scratch = FunctionCallScratch::new();
    let mut sink = JsonlSink::open(emit_jsonl)?;

    let mut total = 0usize;
    let mut passed = 0usize;
    let mut failed = 0usize;
    let mut exp_total = 0usize;
    let mut exp_passed = 0usize;
    let mut ln_total = 0usize;
    let mut ln_passed = 0usize;

    for (line_idx, raw_line) in text.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() != 3 {
            return Err(format!(
                "{}:{}: expected 3 TSV columns, got {}",
                tsv_path.display(),
                line_idx + 1,
                cols.len()
            ));
        }
        let func = cols[0];
        let x_hex = cols[1].trim_start_matches("0x");
        let exp_hex = cols[2].trim_start_matches("0x");
        let x_bits = u64::from_str_radix(x_hex, 16)
            .map_err(|e| format!("{}:{}: bad x hex {:?}: {e}", tsv_path.display(), line_idx + 1, cols[1]))?;
        let expected_bits = u64::from_str_radix(exp_hex, 16)
            .map_err(|e| format!("{}:{}: bad expected hex {:?}: {e}", tsv_path.display(), line_idx + 1, cols[2]))?;

        let target = match func {
            "EXP" => {
                exp_total += 1;
                exp_target
            }
            "LN" => {
                ln_total += 1;
                ln_target
            }
            other => {
                return Err(format!(
                    "{}:{}: unexpected function {:?}",
                    tsv_path.display(),
                    line_idx + 1,
                    other
                ));
            }
        };

        total += 1;
        let args = [CalcValue::number(f64::from_bits(x_bits))];
        let mut services = EvalServices::new(&mode);
        let expected_wire = WireVal::from_bits(expected_bits);

        let (actual_wire, ok, detail) =
            match invoke(target, &mut SliceArgs(&args), &mut services, &mut scratch) {
                Ok(val) => {
                    let wire = WireVal::from_calc_value(&val);
                    match val.as_number() {
                        Some(n) if n.to_bits() == expected_bits => (wire, true, String::new()),
                        Some(n) => (
                            wire,
                            false,
                            format!(
                                "bit mismatch: expected {:016x}, got {:016x}",
                                expected_bits,
                                n.to_bits()
                            ),
                        ),
                        None => (wire, false, "non-number result".to_owned()),
                    }
                }
                Err(fault) => (
                    WireVal::fault(format!("{fault:?}")),
                    false,
                    format!("fault: {fault:?}"),
                ),
            };

        if ok {
            passed += 1;
            if func == "EXP" {
                exp_passed += 1;
            } else {
                ln_passed += 1;
            }
        } else {
            failed += 1;
        }

        sink.write_record(&WireRecord {
            id: format!("x87:{total}:{func}:{x_bits:016x}"),
            suite: "x87".to_owned(),
            expected: expected_wire,
            actual: actual_wire,
            status: if ok { "pass" } else { "fail" },
            detail,
            trace: None,
        })?;
    }

    sink.flush()?;

    let summary = X87Summary {
        suite: "x87",
        processor: "Amd",
        total,
        passed,
        failed,
        exp_passed,
        exp_total,
        ln_passed,
        ln_total,
        elapsed_ms: started.elapsed().as_millis(),
    };
    write_summary_json(summary_json, &summary)?;

    let to_stderr = emit_jsonl.is_some_and(|p| p.as_os_str() == "-");
    let msg = format!(
        "x87 (Processor::Amd): passed={passed}/{total} failed={failed} (EXP={exp_passed}/{exp_total}, LN={ln_passed}/{ln_total}) [{:.1} ms]",
        started.elapsed().as_secs_f64() * 1000.0
    );
    if to_stderr {
        eprintln!("{msg}");
    } else {
        println!("{msg}");
    }

    Ok(failed == 0)
}
