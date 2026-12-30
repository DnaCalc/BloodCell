//! Campaign 2 `doc-open` and `doc-roundtrip` oracle subcommands over `calc_doc`.
//!
//! - `doc-open`: discovers ALL 120 workbook fixtures (`*.xlsx`, `*.xlsm`, `*.xlsb`, `*.xls`, `*.xlam`)
//!   under `$DNACALC_ROOT/crates/calc-doc/tests/fixtures/`, runs encrypted password + negative
//!   `None`/`"wrong"` probes, and hashes a rich canonical model digest (metadata, exact `f64::to_bits()`,
//!   formulas, cached values, styles, definitions, merges, validations, rules, charts/shapes/pivots, VBA).
//! - `doc-roundtrip`: opens → `prepare_save` → `write` → re-opens & re-loads round-trippable
//!   `.xlsx`/`.xlsm`/`.xlsb` fixtures, emitting deterministic post-roundtrip model digests.

use crate::c2_common::{
    DocCheckRow, DocOpenRow, Sha256, collect_files_sorted, sha256_hex, write_jsonl_rows,
};
use crate::wire::write_summary_json;
use calc_doc::model::value::{IdAllocator, SheetId};
use calc_doc::model::{CachedValue, CellInput};
use calc_doc::{
    LoadError, LoadedWorkbook, MemorySource, OpenError, OpenPolicy, SavePolicy, VbaReadPolicy,
    load, open, prepare_save, write,
};
use serde_json::json;
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

const ENCRYPTED_PASSWORD: &str = "p\u{e4}ssw\u{f6}rd";

fn open_error_tag(err: &OpenError) -> &'static str {
    match err {
        OpenError::Source(_) => "err:Source",
        OpenError::PackageTooLarge { .. } => "err:PackageTooLarge",
        OpenError::NotAZipArchive => "err:NotAZipArchive",
        OpenError::Zip64Archive => "err:Zip64Archive",
        OpenError::SpannedArchive => "err:SpannedArchive",
        OpenError::EncryptedEntry { .. } => "err:EncryptedEntry",
        OpenError::UnsupportedCompression { .. } => "err:UnsupportedCompression",
        OpenError::MalformedArchive { .. } => "err:MalformedArchive",
        OpenError::TooManyEntries { .. } => "err:TooManyEntries",
        OpenError::UnsafeEntryName { .. } => "err:UnsafeEntryName",
        OpenError::EntryNameEncoding { .. } => "err:EntryNameEncoding",
        OpenError::DuplicateEntryName { .. } => "err:DuplicateEntryName",
        OpenError::PartTooLarge { .. } => "err:PartTooLarge",
        OpenError::PartExpansionRatio { .. } => "err:PartExpansionRatio",
        OpenError::PackageExpansionTooLarge { .. } => "err:PackageExpansionTooLarge",
        OpenError::OverlappingEntries { .. } => "err:OverlappingEntries",
        OpenError::MissingContentTypes => "err:MissingContentTypes",
        OpenError::Part { .. } => "err:Part",
        OpenError::Xml { .. } => "err:Xml",
        OpenError::InvalidContentTypes { .. } => "err:InvalidContentTypes",
        OpenError::InvalidRelationships { .. } => "err:InvalidRelationships",
        OpenError::BinaryWorkbook { .. } => "err:BinaryWorkbook",
        OpenError::LegacyWorkbook { .. } => "err:LegacyWorkbook",
        OpenError::PasswordRequired => "err:PasswordRequired",
        OpenError::WrongPassword => "err:WrongPassword",
    }
}

fn load_error_tag(err: &LoadError) -> String {
    let dbg = format!("{err:?}");
    let head = dbg
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .next()
        .unwrap_or("LoadError");
    format!("err:{head}")
}

fn is_password_encrypted_fixture(rel: &str) -> bool {
    matches!(
        rel,
        "encrypted/agile.xlsx" | "encrypted/standard-128.xlsx" | "encrypted/standard-256.xlsx"
    )
}

fn hash_cell_input(input: &CellInput, h: &mut Sha256) {
    match input {
        CellInput::Number(n) => {
            h.update(b"N");
            h.update_u64_le(n.to_bits());
        }
        CellInput::Text(t) => {
            h.update(b"S");
            let units = t.text().utf16_code_units();
            h.update_u64_le(units.len() as u64);
            for &u in units {
                h.update(&u.to_le_bytes());
            }
        }
        CellInput::Logical(b) => {
            h.update(b"B");
            h.update(&[u8::from(*b)]);
        }
        CellInput::Error(e) => {
            h.update(b"E");
            h.update_str(&format!("{e:?}"));
        }
        CellInput::Formula(f) => {
            h.update(b"F");
            h.update_str(&format!("{:?}", f.form()));
            let units = f.text().utf16_code_units();
            h.update_u64_le(units.len() as u64);
            for &u in units {
                h.update(&u.to_le_bytes());
            }
        }
    }
}

fn hash_cached_value(cv: &CachedValue, h: &mut Sha256) {
    match cv {
        CachedValue::Number(n) => {
            h.update(b"CN");
            h.update_u64_le(n.to_bits());
        }
        CachedValue::Text(t) => {
            h.update(b"CS");
            let units = t.text().utf16_code_units();
            h.update_u64_le(units.len() as u64);
            for &u in units {
                h.update(&u.to_le_bytes());
            }
        }
        CachedValue::Logical(b) => {
            h.update(b"CB");
            h.update(&[u8::from(*b)]);
        }
        CachedValue::Error(e) => {
            h.update(b"CE");
            h.update_str(&format!("{e:?}"));
        }
        CachedValue::Image(img) => {
            h.update(b"CI");
            h.update_str(&format!("{img:?}"));
        }
    }
}

fn canonical_workbook_digest(wb: &LoadedWorkbook) -> (u64, u64, String) {
    let mut h = Sha256::new();
    let model = wb.model();

    h.update_str(&format!("{:?}", wb.date_system()));
    h.update_str(&format!("{:?}", wb.calc_mode()));
    h.update_str(&format!("{:?}", wb.spreadsheet_format()));
    h.update(&[u8::from(wb.has_password()), u8::from(wb.structure_protected())]);
    h.update_u32_le(wb.cell_formats());
    h.update_u64_le(wb.layout_warnings().len() as u64);

    // Definitions summary
    let defs = model.definitions();
    h.update_u64_le(defs.name_table().len() as u64);
    h.update_u64_le(defs.tables().len() as u64);
    h.update_u64_le(defs.arrays().count() as u64);
    h.update_u64_le(defs.data_tables().len() as u64);
    h.update_u64_le(defs.unloaded_cells().count() as u64);
    h.update_u64_le(defs.hidden_rows_all().count() as u64);

    // VBA project digest if present
    let has_vba = wb.has_vba_project();
    h.update(&[u8::from(has_vba)]);
    if has_vba {
        match wb.vba_project(&VbaReadPolicy::default()) {
            Ok(Some(vba)) => {
                h.update(b"VBA_OK");
                h.update_str(&sha256_hex(&vba.bytes));
            }
            Ok(None) => h.update(b"VBA_NONE"),
            Err(_) => h.update(b"VBA_ERR"),
        }
    }

    let sheets = model.sheets();
    let sheet_count = sheets.len() as u64;
    let mut total_cells = 0u64;
    h.update_u64_le(sheet_count);

    for sheet_entry in sheets {
        let sid = sheet_entry.id();
        let name_u16 = sheet_entry.name().text().utf16_code_units();
        h.update_u64_le(name_u16.len() as u64);
        for &u in name_u16 {
            h.update(&u.to_le_bytes());
        }
        h.update_str(&format!("{:?}", sheet_entry.visibility()));
        h.update_str(&format!("{:?}", sheet_entry.kind()));

        let loaded_sheet = wb.sheet(sid);
        if let Some(ls) = loaded_sheet {
            h.update(&[u8::from(ls.is_macro_sheet())]);
            h.update_str(ls.preserved_kind().unwrap_or(""));
            h.update_u64_le(ls.merged_areas().len() as u64);
            h.update_u64_le(ls.validations().len() as u64);
            h.update_u64_le(ls.conditional_formats().len() as u64);
            h.update_u64_le(ls.sparklines().len() as u64);
            h.update_u64_le(ls.charts().charts.len() as u64);
            h.update_u64_le(ls.shapes().shapes.len() as u64);
            h.update_u64_le(ls.pivots().tables.len() as u64);
        }

        if let Some(occ) = model.sheet_cells(sid) {
            for (key, input) in occ {
                total_cells += 1;
                h.update_u32_le(key.row());
                h.update_u32_le(key.column());
                hash_cell_input(input, &mut h);
                if let Some(ls) = loaded_sheet {
                    h.update_u32_le(ls.style(key.row(), key.column()));
                    if let Some(fc) = ls.value_cache(key.row(), key.column()) {
                        hash_cached_value(fc.value(), &mut h);
                    }
                }
            }
        }
    }

    (sheet_count, total_cells, h.finish_hex())
}

fn open_bytes(bytes: Vec<u8>, name: &str, password: Option<&str>) -> Result<calc_doc::OpenedDocument, OpenError> {
    let mut source = MemorySource::new(bytes).named(name);
    if let Some(pw) = password {
        source = source.with_password(pw);
    }
    open(Arc::new(source), &OpenPolicy::default())
}

fn eval_single_open(id: &str, bytes: Vec<u8>, file_name: &str, password: Option<&str>) -> DocOpenRow {
    match open_bytes(bytes, file_name, password) {
        Err(err) => {
            let tag = open_error_tag(&err);
            DocOpenRow {
                id: id.to_owned(),
                open_status: tag.to_owned(),
                load_status: "skipped".to_owned(),
                sheet_count: 0,
                cell_count: 0,
                sha256: sha256_hex(tag.as_bytes()),
                detail: tag.to_owned(),
            }
        }
        Ok(doc) => {
            let mut ids = IdAllocator::<SheetId>::new();
            match load(&doc, &mut ids) {
                Err(err) => {
                    let tag = load_error_tag(&err);
                    DocOpenRow {
                        id: id.to_owned(),
                        open_status: "ok".to_owned(),
                        load_status: tag.clone(),
                        sheet_count: 0,
                        cell_count: 0,
                        sha256: sha256_hex(tag.as_bytes()),
                        detail: tag,
                    }
                }
                Ok(wb) => {
                    let (sheet_count, cell_count, digest) = canonical_workbook_digest(&wb);
                    DocOpenRow {
                        id: id.to_owned(),
                        open_status: "ok".to_owned(),
                        load_status: "ok".to_owned(),
                        sheet_count,
                        cell_count,
                        sha256: digest,
                        detail: String::new(),
                    }
                }
            }
        }
    }
}

fn parse_format_set(formats: Option<&str>, defaults: &[&str]) -> BTreeSet<String> {
    match formats {
        Some(raw) if !raw.trim().is_empty() => raw
            .split(',')
            .map(|s| s.trim().trim_start_matches('.').to_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .collect(),
        _ => defaults.iter().map(|s| (*s).to_owned()).collect(),
    }
}

pub fn run_open(
    dnacalc_root: &Path,
    formats: Option<&str>,
    out: Option<&Path>,
    summary_json: Option<&Path>,
) -> Result<bool, String> {
    let fixtures_dir = dnacalc_root.join("crates/calc-doc/tests/fixtures");
    if !fixtures_dir.is_dir() {
        return Err(format!(
            "missing calc-doc fixtures dir: {}",
            fixtures_dir.display()
        ));
    }

    let allowed = parse_format_set(formats, &["xlsx", "xlsm", "xlsb", "xls", "xlam"]);
    let all_files = collect_files_sorted(&fixtures_dir)?;

    let mut rows: Vec<DocOpenRow> = Vec::new();
    let mut fixture_count = 0u64;
    let mut probe_count = 0u64;
    let mut open_ok = 0u64;
    let mut load_ok = 0u64;

    for (rel, path) in all_files {
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        if !allowed.contains(&ext) {
            continue;
        }
        fixture_count += 1;
        let file_name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(&rel);
        let bytes = std::fs::read(&path)
            .map_err(|e| format!("read {}: {e}", path.display()))?;

        if is_password_encrypted_fixture(&rel) {
            let primary = eval_single_open(
                &format!("doc:{rel}"),
                bytes.clone(),
                file_name,
                Some(ENCRYPTED_PASSWORD),
            );
            if primary.open_status == "ok" {
                open_ok += 1;
            }
            if primary.load_status == "ok" {
                load_ok += 1;
            }
            rows.push(primary);

            let no_pw = eval_single_open(
                &format!("doc:{rel}#no_password"),
                bytes.clone(),
                file_name,
                None,
            );
            rows.push(no_pw);
            probe_count += 1;

            let wrong_pw = eval_single_open(
                &format!("doc:{rel}#wrong_password"),
                bytes,
                file_name,
                Some("wrong"),
            );
            rows.push(wrong_pw);
            probe_count += 1;
        } else {
            let primary = eval_single_open(&format!("doc:{rel}"), bytes, file_name, None);
            if primary.open_status == "ok" {
                open_ok += 1;
            }
            if primary.load_status == "ok" {
                load_ok += 1;
            }
            rows.push(primary);
        }
    }

    write_jsonl_rows(out, &rows)?;
    write_summary_json(
        summary_json,
        &json!({
            "suite": "doc-open",
            "fixtures": fixture_count,
            "password_probes": probe_count,
            "total_rows": rows.len(),
            "open_ok": open_ok,
            "load_ok": load_ok,
            "ok": true,
        }),
    )?;
    Ok(true)
}

pub fn run_roundtrip(
    dnacalc_root: &Path,
    formats: Option<&str>,
    out: Option<&Path>,
    summary_json: Option<&Path>,
) -> Result<bool, String> {
    let fixtures_dir = dnacalc_root.join("crates/calc-doc/tests/fixtures");
    if !fixtures_dir.is_dir() {
        return Err(format!(
            "missing calc-doc fixtures dir: {}",
            fixtures_dir.display()
        ));
    }

    let allowed = parse_format_set(formats, &["xlsx", "xlsm", "xlsb"]);
    let all_files = collect_files_sorted(&fixtures_dir)?;

    let mut rows: Vec<DocCheckRow> = Vec::new();
    let mut rt_ok = 0u64;

    for (rel, path) in all_files {
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        if !allowed.contains(&ext) {
            continue;
        }
        let file_name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(&rel);
        let bytes = std::fs::read(&path)
            .map_err(|e| format!("read {}: {e}", path.display()))?;
        let password = if is_password_encrypted_fixture(&rel) {
            Some(ENCRYPTED_PASSWORD)
        } else {
            None
        };
        let id = format!("rt:{rel}");

        let doc = match open_bytes(bytes, file_name, password) {
            Ok(d) => d,
            Err(e) => {
                let tag = format!("err:open:{}", open_error_tag(&e));
                rows.push(DocCheckRow {
                    id,
                    status: tag.clone(),
                    sha256: sha256_hex(tag.as_bytes()),
                    count: 0,
                    detail: tag,
                });
                continue;
            }
        };

        let plan = match prepare_save(&doc.snapshot(), &SavePolicy::default()) {
            Ok(p) => p,
            Err(e) => {
                let tag = format!("err:prepare_save:{e:?}")
                    .split(|c: char| c == ' ' || c == '{' || c == '(')
                    .next()
                    .unwrap_or("err:prepare_save")
                    .to_owned();
                rows.push(DocCheckRow {
                    id,
                    status: tag.clone(),
                    sha256: sha256_hex(tag.as_bytes()),
                    count: 0,
                    detail: tag,
                });
                continue;
            }
        };

        let mut saved = Vec::new();
        if let Err(e) = write(plan, &mut saved) {
            let tag = format!("err:write:{e:?}")
                .split(|c: char| c == ' ' || c == '{' || c == '(')
                .next()
                .unwrap_or("err:write")
                .to_owned();
            rows.push(DocCheckRow {
                id,
                status: tag.clone(),
                sha256: sha256_hex(tag.as_bytes()),
                count: 0,
                detail: tag,
            });
            continue;
        }

        let reopened = match open_bytes(saved.clone(), file_name, password) {
            Ok(d) => d,
            Err(e) => {
                let tag = format!("err:reopen:{}", open_error_tag(&e));
                rows.push(DocCheckRow {
                    id,
                    status: tag.clone(),
                    sha256: sha256_hex(tag.as_bytes()),
                    count: 0,
                    detail: tag,
                });
                continue;
            }
        };

        let mut ids = IdAllocator::<SheetId>::new();
        match load(&reopened, &mut ids) {
            Ok(wb) => {
                let (sheet_count, cell_count, digest) = canonical_workbook_digest(&wb);
                rt_ok += 1;
                rows.push(DocCheckRow {
                    id,
                    status: "ok".to_owned(),
                    sha256: digest,
                    count: cell_count,
                    detail: format!("sheets={sheet_count}"),
                });
            }
            Err(e) => {
                let tag = format!("err:reload:{}", load_error_tag(&e));
                rows.push(DocCheckRow {
                    id,
                    status: tag.clone(),
                    sha256: sha256_hex(tag.as_bytes()),
                    count: 0,
                    detail: tag,
                });
            }
        }
    }

    write_jsonl_rows(out, &rows)?;
    write_summary_json(
        summary_json,
        &json!({
            "suite": "doc-roundtrip",
            "total": rows.len(),
            "ok_count": rt_ok,
            "ok": true,
        }),
    )?;
    Ok(true)
}
