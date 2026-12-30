//! Campaign 2 `doc-model-batch` oracle subcommand over `calc_doc_model`.
//!
//! Exercises:
//! 1. All 4 golden batch JSON fixtures (`{cells,axes,sheets,skin_layout}_v1.json`) via
//!    `decode_batch` + `encode_batch` round-trip.
//! 2. All rows of `crates/calc-doc-model/tests/fixtures/number-formats-by-number.tsv` via
//!    `builtin_number_format`.
//! 3. Duplicate-key and version refusal probes via `decode_batch`.

use crate::c2_common::{DocCheckRow, Sha256, sha256_hex, write_jsonl_rows};
use crate::wire::write_summary_json;
use calc_doc_model::value::{ExcelText, IdAllocator, SheetId};
use calc_doc_model::{
    AuthoredRevision, DecodeError, ModelRoot, SheetEntry, SheetKey, SheetName, SheetVisibility,
    builtin_number_format, decode_batch, encode_batch,
};
use serde_json::json;
use std::path::Path;
use std::sync::Arc;

fn build_fixture_model_root() -> Result<Arc<ModelRoot>, String> {
    let mut alloc = IdAllocator::<SheetId>::new();
    let specs: &[(u32, &str)] = &[
        (1, "Sheet1"),
        (2, "Sheet2"),
        (5, "Sheet5"),
        (7, "Sheet7"),
    ];
    let mut entries = Vec::with_capacity(specs.len());
    for &(key_raw, name_str) in specs {
        let id = alloc.issue().map_err(|e| format!("SheetId issue: {e}"))?;
        let key = SheetKey::new(key_raw);
        let name = SheetName::new(ExcelText::from_utf16_code_units(
            name_str.encode_utf16().collect(),
        ))
        .map_err(|e| format!("invalid SheetName {name_str}: {e}"))?;
        entries.push(SheetEntry::new(id, key, name, SheetVisibility::Visible));
    }
    ModelRoot::new(AuthoredRevision::new(41), entries)
        .map_err(|e| format!("ModelRoot::new failed: {e}"))
}

fn decode_error_tag(err: &DecodeError) -> &'static str {
    match err {
        DecodeError::Syntax { .. } => "err:Syntax",
        DecodeError::UnknownFormat { .. } => "err:UnknownFormat",
        DecodeError::UnsupportedVersion { .. } => "err:UnsupportedVersion",
        DecodeError::UnknownCapability { .. } => "err:UnknownCapability",
        DecodeError::UnknownOperation { .. } => "err:UnknownOperation",
        DecodeError::UnknownField { .. } => "err:UnknownField",
        DecodeError::DuplicateField { .. } => "err:DuplicateField",
        DecodeError::MissingField { .. } => "err:MissingField",
        DecodeError::Malformed { .. } => "err:Malformed",
        DecodeError::NonFiniteNumber { .. } => "err:NonFiniteNumber",
        DecodeError::TextTooLong { .. } => "err:TextTooLong",
        _ => "err:Other",
    }
}

pub fn run(
    dnacalc_root: &Path,
    out: Option<&Path>,
    summary_json: Option<&Path>,
) -> Result<bool, String> {
    let root = build_fixture_model_root()?;
    let doc_fixtures = dnacalc_root.join("crates/calc-doc/tests/fixtures");
    let tsv_path =
        dnacalc_root.join("crates/calc-doc-model/tests/fixtures/number-formats-by-number.tsv");

    let mut rows: Vec<DocCheckRow> = Vec::new();
    let mut all_ok = true;

    // 1. 4 golden batch JSON fixtures
    for name in [
        "cells_v1.json",
        "axes_v1.json",
        "sheets_v1.json",
        "skin_layout_v1.json",
    ] {
        let path = doc_fixtures.join(name);
        let raw = std::fs::read(&path)
            .map_err(|e| format!("read {}: {e}", path.display()))?;
        let trimmed = raw
            .strip_suffix(b"\r\n")
            .or_else(|| raw.strip_suffix(b"\n"))
            .unwrap_or(&raw);
        let id = format!("batch:{name}");
        match decode_batch(trimmed, &root) {
            Ok(batch) => {
                let op_count = batch.operations.len() as u64;
                match encode_batch(&batch, &root) {
                    Ok(reencoded) => {
                        if reencoded == trimmed {
                            rows.push(DocCheckRow {
                                id,
                                status: "ok".to_owned(),
                                sha256: sha256_hex(&reencoded),
                                count: op_count,
                                detail: format!("bytes={}", reencoded.len()),
                            });
                        } else {
                            all_ok = false;
                            rows.push(DocCheckRow {
                                id,
                                status: "err:RoundTripDiff".to_owned(),
                                sha256: sha256_hex(&reencoded),
                                count: op_count,
                                detail: format!(
                                    "reencoded {} != golden {}",
                                    reencoded.len(),
                                    trimmed.len()
                                ),
                            });
                        }
                    }
                    Err(e) => {
                        all_ok = false;
                        let msg = e.to_string();
                        rows.push(DocCheckRow {
                            id,
                            status: "err:Encode".to_owned(),
                            sha256: sha256_hex(msg.as_bytes()),
                            count: op_count,
                            detail: msg,
                        });
                    }
                }
            }
            Err(e) => {
                all_ok = false;
                let tag = decode_error_tag(&e);
                let msg = e.to_string();
                rows.push(DocCheckRow {
                    id,
                    status: tag.to_owned(),
                    sha256: sha256_hex(msg.as_bytes()),
                    count: 0,
                    detail: msg,
                });
            }
        }
    }

    // 2. number-formats-by-number.tsv
    let tsv_text = std::fs::read_to_string(&tsv_path)
        .map_err(|e| format!("read {}: {e}", tsv_path.display()))?;
    let mut nf_hasher = Sha256::new();
    let mut nf_count = 0u64;
    let mut nf_mismatches = 0u64;
    for line in tsv_text.lines() {
        let line = line.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }
        let (id_str, expected_code) = line
            .split_once('\t')
            .ok_or_else(|| format!("malformed TSV row in {}: {line:?}", tsv_path.display()))?;
        let fmt_id: u32 = id_str
            .parse()
            .map_err(|e| format!("invalid number format id {id_str:?}: {e}"))?;
        nf_count += 1;
        let actual = builtin_number_format(fmt_id);
        if actual != Some(expected_code) {
            nf_mismatches += 1;
        }
        nf_hasher.update_u32_le(fmt_id);
        nf_hasher.update_str(actual.unwrap_or("<NONE>"));
    }
    if builtin_number_format(82).is_some() {
        nf_mismatches += 1;
    }
    let nf_status = if nf_mismatches == 0 {
        "ok".to_owned()
    } else {
        all_ok = false;
        "err:Mismatch".to_owned()
    };
    rows.push(DocCheckRow {
        id: "model:number_formats_tsv".to_owned(),
        status: nf_status,
        sha256: nf_hasher.finish_hex(),
        count: nf_count,
        detail: format!("mismatches={nf_mismatches}"),
    });

    // 3. Duplicate-key and version refusal probes
    let probes: &[(&str, &[u8], &str)] = &[
        (
            "batch:probe:dup_frame_key",
            br#"{"format":"dnacalc/workbook-op-batch","format":"dnacalc/workbook-op-batch","version":1,"base":41,"operations":[]}"#,
            "err:DuplicateField",
        ),
        (
            "batch:probe:dup_op_key",
            br#"{"format":"dnacalc/workbook-op-batch","version":1,"base":41,"operations":[{"capability":"cells","version":1,"op":"set_cell","args":{"sheet":1,"row":1,"row":2,"column":1,"input":{"logical":true}}}]}"#,
            "err:DuplicateField",
        ),
        (
            "batch:probe:unsupported_version",
            br#"{"format":"dnacalc/workbook-op-batch","version":99,"base":41,"operations":[]}"#,
            "err:UnsupportedVersion",
        ),
    ];
    for &(id, payload, expected_tag) in probes {
        let status = match decode_batch(payload, &root) {
            Err(e) => decode_error_tag(&e),
            Ok(_) => "ok_unexpected",
        };
        if status != expected_tag {
            all_ok = false;
        }
        rows.push(DocCheckRow {
            id: id.to_owned(),
            status: status.to_owned(),
            sha256: sha256_hex(status.as_bytes()),
            count: 0,
            detail: format!("expected={expected_tag}"),
        });
    }

    write_jsonl_rows(out, &rows)?;
    write_summary_json(
        summary_json,
        &json!({
            "suite": "doc-model-batch",
            "total": rows.len(),
            "golden_batches": 4,
            "number_formats": nf_count,
            "probes": probes.len(),
            "ok": all_ok,
        }),
    )?;
    Ok(all_ok)
}
