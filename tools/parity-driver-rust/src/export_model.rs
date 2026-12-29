//! Canonical `ModelRoot` JSONL snapshot exporter for BloodCell.
//!
//! Opens a `.capture.json`'s paired `.xlsx` (or builds the self-contained `fn4_questions`
//! synthetic `HostState`) and emits a self-contained JSONL stream containing:
//! - Workbook settings (`RecalcContext`, locale, clock, file, application, workbook_name, macro_enabled)
//! - Sheets (id, name, optional UTF-16 code units, visibility, kind, lotus_evaluation)
//! - Occupied cells (exact 16-hex `f64` bits for numbers, lossless text, bool, error, formulas)
//! - Array formulas (`Legacy` / `Dynamic { collapsed }`)
//! - Data tables (`Row` / `Column` / `Both`)
//! - Defined names (`Workbook` / `Sheet` scope)
//! - Tables (ListObjects)
//! - Hidden rows (`Manual` / `Filtered`)
//! - Unloaded cells (`RichValue` / `UnresolvedValueMetadata` / `DataTable` / `MacroSheet` / `RejectedFormula`)
//! - External books (cached values + blanks + defined names)
//! - Target inventory cells + expected Excel observations

use crate::captures::{
    CaptureCrate, CaptureTopology, build_fn4_host, capture_application, capture_clock,
    capture_excel_version, capture_file, capture_locale_settings, classify_capture_path,
    detect_fn4_missing_fixture_sheets, discover_captures, open_fixture_host,
};
use crate::wire::{JsonlSink, WireVal, write_summary_json};
use calc_doc_model::{
    ArrayKind, Axis, CellInput, DataTableInputs, FormulaForm, NameScope, RowHidden, UnloadedCell,
};
use calc_fml::HorizontalAlignment;
use calc_func::Processor;
use calc_host::HostState;
use calc_host::value::{CellKey, ExcelText, SheetId};
use calc_verdict::{CaptureRecord, CellAddress, FormulaKind, Observation};
use serde::Serialize;
use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::time::Instant;

fn encode_excel_text(text: &ExcelText) -> (String, Option<Vec<u16>>) {
    let units = text.utf16_code_units();
    match String::from_utf16(units) {
        Ok(s) => (s, None),
        Err(_) => (text.to_string_lossy(), Some(units.to_vec())),
    }
}

fn is_false(b: &bool) -> bool {
    !*b
}

#[derive(Serialize)]
struct AreaJson {
    sheet: String,
    top: u32,
    left: u32,
    bottom: u32,
    right: u32,
}

#[derive(Serialize)]
struct CellRefJson {
    sheet: String,
    row: u32,
    col: u32,
}

#[derive(Serialize)]
struct TopLeftCellJson {
    row: u32,
    col: u32,
}

#[derive(Serialize)]
#[serde(tag = "t")]
enum CellInputJson {
    #[serde(rename = "n")]
    Number { bits: String },
    #[serde(rename = "s")]
    Text {
        v: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        u16: Option<Vec<u16>>,
    },
    #[serde(rename = "b")]
    Bool { v: bool },
    #[serde(rename = "err")]
    Error { code: String },
    #[serde(rename = "f")]
    Formula {
        text: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        text_u16: Option<Vec<u16>>,
        form: &'static str,
        explicit_form: bool,
        #[serde(skip_serializing_if = "Vec::is_empty")]
        unbound_sheets: Vec<String>,
    },
}

#[derive(Serialize)]
struct WorkbookLocaleJson {
    culture: String,
    decimal_separator: String,
    thousands_separator: String,
}

#[derive(Serialize)]
struct WorkbookFileJson {
    folder: Option<String>,
    name: String,
}

#[derive(Serialize)]
struct ApplicationJson {
    release: Option<String>,
    os_version: Option<String>,
    system: Option<String>,
}

#[derive(Serialize)]
struct RecalcContextJson {
    date1904: bool,
    iteration: bool,
    max_iterations: u32,
    max_change_bits: String,
    precision_as_displayed: bool,
}

#[derive(Serialize)]
#[serde(tag = "kind")]
enum ModelRecord {
    #[serde(rename = "workbook")]
    Workbook {
        case: String,
        source: String,
        crate_name: String,
        capture_rel: String,
        topology: &'static str,
        excel_version: u32,
        excel_build: u32,
        compatibility_version: u32,
        #[serde(skip_serializing_if = "Option::is_none")]
        active_cell: Option<CellRefJson>,
        recalc_context: RecalcContextJson,
        locale: Option<WorkbookLocaleJson>,
        clock_bits: Option<String>,
        workbook_file: Option<WorkbookFileJson>,
        application: Option<ApplicationJson>,
        workbook_name: Option<String>,
        macro_enabled: bool,
        calc_mode: String,
    },
    #[serde(rename = "sheet")]
    Sheet {
        index: usize,
        name: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        name_u16: Option<Vec<u16>>,
        visibility: String,
        sheet_kind: String,
        lotus_evaluation: bool,
        rows_hidden_by_default: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        top_left_cell: Option<TopLeftCellJson>,
    },
    #[serde(rename = "cell")]
    Cell {
        sheet: String,
        sheet_index: usize,
        row: u32,
        col: u32,
        input: CellInputJson,
    },
    #[serde(rename = "array")]
    Array {
        area: AreaJson,
        array_kind: &'static str,
        collapsed: bool,
    },
    #[serde(rename = "data_table")]
    DataTable {
        area: AreaJson,
        inputs_kind: &'static str,
        row_input: Option<CellRefJson>,
        column_input: Option<CellRefJson>,
    },
    #[serde(rename = "defined_name")]
    DefinedName {
        name: String,
        scope: String,
        formula: String,
        hidden: bool,
        function: bool,
        vb_procedure: bool,
        xlm: bool,
    },
    #[serde(rename = "table")]
    Table {
        name: String,
        display_name: String,
        area: AreaJson,
        header_rows: u32,
        totals_rows: u32,
        columns: Vec<String>,
        insert_row: bool,
        totals_functions: Vec<Option<String>>,
        totals_labels: Vec<Option<String>>,
        totals_formulas: Vec<Option<String>>,
        column_formulas: Vec<Option<String>>,
    },
    #[serde(rename = "hidden_row")]
    HiddenRow {
        sheet: String,
        row: u32,
        reason: &'static str,
    },
    #[serde(rename = "unloaded_cell")]
    UnloadedCell {
        sheet: String,
        row: u32,
        col: u32,
        reason: String,
    },
    #[serde(rename = "external_book")]
    ExternalBook {
        book_num: u32,
        file_name: Option<String>,
        sheets: Vec<ExternalSheetJson>,
        defined_names: Vec<ExternalNameJson>,
    },
    #[serde(rename = "cell_format")]
    CellFormat {
        sheet: String,
        row: u32,
        col: u32,
        number_format: String,
        builtin: Option<u32>,
        horizontal: &'static str,
        locked: bool,
    },
    #[serde(rename = "column_width")]
    ColumnWidth {
        sheet: String,
        col: u32,
        characters_bits: String,
        is_default: bool,
    },
    #[serde(rename = "file_cached")]
    FileCached {
        sheet: String,
        row: u32,
        col: u32,
        value: WireVal,
        #[serde(skip_serializing_if = "is_false")]
        array: bool,
    },
    #[serde(rename = "calc_chain")]
    CalcChain {
        cells: Vec<CellRefJson>,
    },
    #[serde(rename = "merge")]
    Merge {
        area: AreaJson,
    },
    #[serde(rename = "target")]
    Target {
        sheet: String,
        row: u32,
        col: u32,
        formula_kind: String,
        dynamic_array: bool,
        #[serde(skip_serializing_if = "Option::is_none")]
        formula_text: Option<String>,
        missing_fixture: bool,
        expected: Option<ExpectedJson>,
    },
}

#[derive(Serialize)]
struct ExternalSheetJson {
    name: String,
    cached: bool,
    refresh_error: bool,
    cells: Vec<ExternalCellJson>,
    blanks: Vec<(u32, u32)>,
}

#[derive(Serialize)]
struct ExternalCellJson {
    row: u32,
    col: u32,
    value: WireVal,
}

#[derive(Serialize)]
struct ExternalNameJson {
    name: String,
    sheet: Option<usize>,
    refers_to: Option<String>,
}

#[derive(Serialize)]
#[serde(tag = "origin")]
enum ExpectedJson {
    #[serde(rename = "excel_raw")]
    ExcelRaw { value: WireVal },
    #[serde(rename = "excel_saved_cache")]
    ExcelSavedCache { value: WireVal },
    #[serde(rename = "unknown_freshness_cache")]
    UnknownFreshnessCache { value: WireVal },
    #[serde(rename = "entry_rejected")]
    EntryRejected { form: &'static str },
}

#[derive(Debug, Default, Serialize)]
pub struct ExportStats {
    pub sheets: usize,
    pub cells: usize,
    pub arrays: usize,
    pub data_tables: usize,
    pub defined_names: usize,
    pub tables: usize,
    pub hidden_rows: usize,
    pub unloaded_cells: usize,
    pub external_books: usize,
    pub cell_formats: usize,
    pub column_widths: usize,
    pub file_cached: usize,
    pub calc_chain_len: usize,
    pub merges: usize,
    pub targets: usize,
    pub missing_fixture_targets: usize,
}

fn export_host_and_capture(
    host: &HostState,
    capture: &CaptureRecord,
    crate_name: &str,
    rel_path: &str,
    topology_label: &'static str,
    missing_sheets: &BTreeSet<String>,
    sink: &mut JsonlSink,
) -> Result<ExportStats, String> {
    let mut stats = ExportStats::default();
    let model = host.model();
    let defs = model.definitions();
    let applied = host.recalc_context();
    let facts = host.workbook_facts();

    // Pre-build sheet ID -> name map so workbook.active_cell can resolve sheet names.
    let mut sheet_name_by_id: HashMap<SheetId, String> = HashMap::new();
    let mut encoded_sheets: Vec<(SheetId, String, Option<Vec<u16>>, String, String, bool)> =
        Vec::with_capacity(model.sheets().len());
    for sheet in model.sheets() {
        let (name, name_u16) = encode_excel_text(sheet.name().text());
        sheet_name_by_id.insert(sheet.id(), name.clone());
        encoded_sheets.push((
            sheet.id(),
            name,
            name_u16,
            format!("{:?}", sheet.visibility()),
            format!("{:?}", sheet.kind()),
            sheet.lotus_evaluation(),
        ));
    }

    let resolve_sheet = |id: SheetId| -> String {
        sheet_name_by_id
            .get(&id)
            .cloned()
            .unwrap_or_else(|| format!("<sheet:{id:?}>"))
    };
    let cell_ref = |k: CellKey| CellRefJson {
        sheet: resolve_sheet(k.sheet()),
        row: k.row(),
        col: k.column(),
    };

    // 1. Workbook record
    let ev = capture_excel_version(capture);
    sink.write_record(&ModelRecord::Workbook {
        case: capture.case.clone(),
        source: capture.source.clone(),
        crate_name: crate_name.to_owned(),
        capture_rel: rel_path.to_owned(),
        topology: topology_label,
        excel_version: ev.name(),
        excel_build: ev.build(),
        compatibility_version: host.entry_environment().compatibility_version,
        active_cell: facts.active_cell().map(cell_ref),
        recalc_context: RecalcContextJson {
            date1904: applied.date1904,
            iteration: applied.iteration,
            max_iterations: applied.max_iterations,
            max_change_bits: format!("{:016x}", applied.max_change_bits),
            precision_as_displayed: applied.precision_as_displayed,
        },
        locale: capture_locale_settings(capture).map(|[c, d, t]| WorkbookLocaleJson {
            culture: c.to_owned(),
            decimal_separator: d.to_owned(),
            thousands_separator: t.to_owned(),
        }),
        clock_bits: capture_clock(capture).map(|c| format!("{:016x}", c.to_bits())),
        workbook_file: capture_file(capture).map(|f| WorkbookFileJson {
            folder: f.folder,
            name: f.name,
        }),
        application: capture_application(capture).map(|a| ApplicationJson {
            release: a.release,
            os_version: a.os_version,
            system: a.system,
        }),
        workbook_name: defs.workbook_name().map(str::to_owned),
        macro_enabled: defs.macro_enabled(),
        calc_mode: format!("{:?}", host.calc_mode()),
    })?;

    // 2. Sheets
    for (idx, (sid, name, name_u16, visibility, sheet_kind, lotus_evaluation)) in
        encoded_sheets.into_iter().enumerate()
    {
        let top_left_cell = facts.top_left_cell(sid).map(|k| TopLeftCellJson {
            row: k.row(),
            col: k.column(),
        });
        let rows_hidden_by_default = defs.axis_layouts().rows_hidden_by_default(sid);
        sink.write_record(&ModelRecord::Sheet {
            index: idx + 1,
            name,
            name_u16,
            visibility,
            sheet_kind,
            lotus_evaluation,
            rows_hidden_by_default,
            top_left_cell,
        })?;
        stats.sheets += 1;
    }

    // 3. Occupied cells
    for (idx, sheet) in model.sheets().iter().enumerate() {
        let sname = resolve_sheet(sheet.id());
        if let Some(cells) = model.sheet_cells(sheet.id()) {
            for (at, input) in cells {
                let encoded = match input {
                    CellInput::Number(n) => CellInputJson::Number {
                        bits: format!("{:016x}", n.to_bits()),
                    },
                    CellInput::Text(t) => {
                        let (v, u16) = encode_excel_text(t.text());
                        CellInputJson::Text { v, u16 }
                    }
                    CellInput::Logical(b) => CellInputJson::Bool { v: *b },
                    CellInput::Error(e) => CellInputJson::Error {
                        code: e.excel_spelling().to_owned(),
                    },
                    CellInput::Formula(f) => {
                        let rendered = f.rendered();
                        let (text, text_u16) = encode_excel_text(&rendered);
                        let form = match f.form() {
                            FormulaForm::Legacy => "Legacy",
                            FormulaForm::Dynamic => "Dynamic",
                        };
                        CellInputJson::Formula {
                            text,
                            text_u16,
                            form,
                            explicit_form: f.is_form_explicit(),
                            unbound_sheets: f.unbound_sheets().to_vec(),
                        }
                    }
                };
                sink.write_record(&ModelRecord::Cell {
                    sheet: sname.clone(),
                    sheet_index: idx + 1,
                    row: at.row(),
                    col: at.column(),
                    input: encoded,
                })?;
                stats.cells += 1;
            }
        }
    }

    // 4. Array formulas
    for arr in defs.arrays() {
        let area = arr.area();
        let (array_kind, collapsed) = match arr.kind() {
            ArrayKind::Legacy => ("Legacy", false),
            ArrayKind::Dynamic { collapsed } => ("Dynamic", collapsed),
        };
        sink.write_record(&ModelRecord::Array {
            area: AreaJson {
                sheet: resolve_sheet(area.sheet()),
                top: area.first().row(),
                left: area.first().column(),
                bottom: area.last().row(),
                right: area.last().column(),
            },
            array_kind,
            collapsed,
        })?;
        stats.arrays += 1;
    }

    // 5. Data tables
    for dt in defs.data_tables() {
        let area = dt.area();
        let (inputs_kind, row_input, column_input) = match dt.inputs() {
            DataTableInputs::Row(r) => ("Row", Some(cell_ref(r)), None),
            DataTableInputs::Column(c) => ("Column", None, Some(cell_ref(c))),
            DataTableInputs::Both { row, column } => {
                ("Both", Some(cell_ref(row)), Some(cell_ref(column)))
            }
        };
        sink.write_record(&ModelRecord::DataTable {
            area: AreaJson {
                sheet: resolve_sheet(area.sheet()),
                top: area.first().row(),
                left: area.first().column(),
                bottom: area.last().row(),
                right: area.last().column(),
            },
            inputs_kind,
            row_input,
            column_input,
        })?;
        stats.data_tables += 1;
    }

    // 6. Defined names
    for dn in defs.names() {
        let scope = match dn.scope {
            NameScope::Workbook => "Workbook".to_owned(),
            NameScope::Sheet(sid) => format!("Sheet:{}", resolve_sheet(sid)),
        };
        sink.write_record(&ModelRecord::DefinedName {
            name: dn.name.clone(),
            scope,
            formula: dn.formula.clone(),
            hidden: dn.hidden,
            function: dn.function,
            vb_procedure: dn.vb_procedure,
            xlm: dn.xlm,
        })?;
        stats.defined_names += 1;
    }

    // 7. Tables (ListObjects)
    for t in defs.tables() {
        sink.write_record(&ModelRecord::Table {
            name: t.name.clone(),
            display_name: t.display_name.clone(),
            area: AreaJson {
                sheet: resolve_sheet(t.sheet),
                top: t.area.first().row(),
                left: t.area.first().column(),
                bottom: t.area.last().row(),
                right: t.area.last().column(),
            },
            header_rows: t.header_rows,
            totals_rows: t.totals_rows,
            columns: t.columns.clone(),
            insert_row: t.insert_row,
            totals_functions: t.totals_functions.clone(),
            totals_labels: t.totals_labels.clone(),
            totals_formulas: t.totals_formulas.clone(),
            column_formulas: t.column_formulas.clone(),
        })?;
        stats.tables += 1;
    }

    // 8. Hidden rows
    for (sid, row, why) in defs.hidden_rows_all() {
        let reason = match why {
            RowHidden::Manual => "Manual",
            RowHidden::Filtered => "Filtered",
        };
        sink.write_record(&ModelRecord::HiddenRow {
            sheet: resolve_sheet(sid),
            row,
            reason,
        })?;
        stats.hidden_rows += 1;
    }

    // 9. Unloaded cells
    for (at, why) in defs.unloaded_cells() {
        let reason = match why {
            UnloadedCell::RichValue { structure } => format!("RichValue:{structure}"),
            UnloadedCell::UnresolvedValueMetadata { reason } => {
                format!("UnresolvedValueMetadata:{reason}")
            }
            UnloadedCell::DataTable => "DataTable".to_owned(),
            UnloadedCell::MacroSheet => "MacroSheet".to_owned(),
            UnloadedCell::RejectedFormula { rule, cached } => {
                format!("RejectedFormula:{rule}:cached={cached}")
            }
        };
        sink.write_record(&ModelRecord::UnloadedCell {
            sheet: resolve_sheet(at.sheet()),
            row: at.row(),
            col: at.column(),
            reason,
        })?;
        stats.unloaded_cells += 1;
    }

    // 10. External books
    for (book_num, book) in defs.external_books() {
        let sheets = book
            .sheets
            .iter()
            .map(|es| ExternalSheetJson {
                name: es.name.clone(),
                cached: es.cached,
                refresh_error: es.refresh_error,
                cells: es
                    .cells
                    .iter()
                    .map(|(&(row, col), cv)| ExternalCellJson {
                        row,
                        col,
                        value: WireVal::from_calc_value(&cv.to_value()),
                    })
                    .collect(),
                blanks: es.blanks.iter().copied().collect(),
            })
            .collect();
        let defined_names = book
            .defined_names
            .iter()
            .map(|en| ExternalNameJson {
                name: en.name.clone(),
                sheet: en.sheet,
                refers_to: en.refers_to.clone(),
            })
            .collect();
        sink.write_record(&ModelRecord::ExternalBook {
            book_num,
            file_name: book.file_name.clone(),
            sheets,
            defined_names,
        })?;
        stats.external_books += 1;
    }

    // 10b. Non-default cell formats (CELL("format"|"color"|"prefix"|"protect"))
    let mut authored_format_cells: HashMap<SheetId, Vec<(u32, u32)>> = HashMap::new();
    for (at, _) in defs.cell_formats() {
        authored_format_cells
            .entry(at.sheet())
            .or_default()
            .push((at.row(), at.column()));
    }
    for sheet in model.sheets() {
        let sid = sheet.id();
        let sname = resolve_sheet(sid);
        let mut coords: BTreeSet<(u32, u32)> = BTreeSet::new();
        if let Some(cells) = model.sheet_cells(sid) {
            for (at, _) in cells {
                coords.insert((at.row(), at.column()));
            }
        }
        if let Some(loaded) = host.loaded().sheet(sid) {
            for (row, col, _) in loaded.explicit_styles() {
                coords.insert((row, col));
            }
        }
        if let Some(authored) = authored_format_cells.get(&sid) {
            for &(row, col) in authored {
                coords.insert((row, col));
            }
        }
        for (row, col) in coords {
            let Ok(key) = CellKey::new(sid, row, col) else {
                continue;
            };
            let Some(ff) = facts.cell_format(key) else {
                continue;
            };
            if ff.number_format == "General"
                && ff.builtin == Some(0)
                && ff.horizontal == HorizontalAlignment::General
                && ff.locked
            {
                continue;
            }
            let horizontal = match ff.horizontal {
                HorizontalAlignment::General => "General",
                HorizontalAlignment::Left => "Left",
                HorizontalAlignment::Center => "Center",
                HorizontalAlignment::Right => "Right",
                HorizontalAlignment::Fill => "Fill",
                HorizontalAlignment::Justify => "Justify",
                HorizontalAlignment::CenterContinuous => "CenterContinuous",
                HorizontalAlignment::Distributed => "Distributed",
            };
            sink.write_record(&ModelRecord::CellFormat {
                sheet: sname.clone(),
                row,
                col,
                number_format: ff.number_format,
                builtin: ff.builtin,
                horizontal,
                locked: ff.locked,
            })?;
            stats.cell_formats += 1;
        }
    }

    // 10c. Non-default column widths (CELL("width"))
    let default_width_bits: u64 = 8.43_f64.to_bits();
    for sheet in model.sheets() {
        let sid = sheet.id();
        let sname = resolve_sheet(sid);
        let mut cols: BTreeSet<u32> = BTreeSet::new();
        for (col, _) in defs.axis_layouts().bands(sid, Axis::Columns) {
            cols.insert(col);
        }
        // Check if this sheet's default column width differs from the 8.43 baseline; if so,
        // cover all occupied/target columns (and columns 1..=32) as well.
        let sheet_def_nonstandard = facts
            .column_width(sid, 16_384)
            .is_some_and(|cw| cw.characters.to_bits() != default_width_bits || !cw.default);
        if sheet_def_nonstandard {
            let mut max_col = 32u32;
            if let Some(cells) = model.sheet_cells(sid) {
                for (at, _) in cells {
                    if at.column() > max_col {
                        max_col = at.column();
                    }
                }
            }
            for col in 1..=max_col {
                cols.insert(col);
            }
        }
        for col in cols {
            let Some(cw) = facts.column_width(sid, col) else {
                continue;
            };
            if cw.default && cw.characters.to_bits() == default_width_bits {
                continue;
            }
            sink.write_record(&ModelRecord::ColumnWidth {
                sheet: sname.clone(),
                col,
                characters_bits: format!("{:016x}", cw.characters.to_bits()),
                is_default: cw.default,
            })?;
            stats.column_widths += 1;
        }
    }

    // 10d. Saved formula & array-child/data-table file caches (matches HostState::open_loaded)
    for loaded_sheet in host.loaded().sheets() {
        let sid = loaded_sheet.id();
        let sname = resolve_sheet(sid);
        for (row, col, record) in loaded_sheet.formulas() {
            let Some(cache) = record.cache() else {
                continue;
            };
            sink.write_record(&ModelRecord::FileCached {
                sheet: sname.clone(),
                row,
                col,
                value: WireVal::from_calc_value(&cache.value().to_value()),
                array: false,
            })?;
            stats.file_cached += 1;
        }
        for (row, col, cache) in loaded_sheet.value_caches() {
            let Ok(at) = CellKey::new(sid, row, col) else {
                continue;
            };
            let is_dt_member =
                defs.data_table_containing(at).is_some() && model.cell(at).is_none();
            let is_array_child = !is_dt_member
                && defs.array_containing(at).is_some()
                && defs.unloaded(at).is_none();
            if is_dt_member || is_array_child {
                sink.write_record(&ModelRecord::FileCached {
                    sheet: sname.clone(),
                    row,
                    col,
                    value: WireVal::from_calc_value(&cache.value().to_value()),
                    array: is_array_child,
                })?;
                stats.file_cached += 1;
            }
        }
    }

    // 10e. Saved calculation chain order (xl/calcChain.xml)
    let calc_chain = host.loaded().calc_chain();
    if !calc_chain.is_empty() {
        let cells: Vec<CellRefJson> = calc_chain.into_iter().map(cell_ref).collect();
        stats.calc_chain_len = cells.len();
        sink.write_record(&ModelRecord::CalcChain { cells })?;
    }

    // 10f. Merged areas per sheet
    for sheet in model.sheets() {
        let sid = sheet.id();
        for area in host.merged_areas(sid) {
            sink.write_record(&ModelRecord::Merge {
                area: AreaJson {
                    sheet: resolve_sheet(area.sheet()),
                    top: area.first().row(),
                    left: area.first().column(),
                    bottom: area.last().row(),
                    right: area.last().column(),
                },
            })?;
            stats.merges += 1;
        }
    }

    // 11. Target inventory cells + expected observations
    let obs_by_cell: HashMap<&CellAddress, &Observation> = capture
        .observations
        .iter()
        .map(|o| (&o.cell, &o.observation))
        .collect();
    for f in &capture.formulas {
        let missing_fixture = missing_sheets.contains(f.cell.sheet());
        if missing_fixture {
            stats.missing_fixture_targets += 1;
        }
        let kind_str = match f.kind {
            FormulaKind::Ordinary => "ordinary".to_owned(),
            FormulaKind::SharedMaster { group } => format!("shared_master:{group}"),
            FormulaKind::SharedChild { group } => format!("shared_child:{group}"),
            FormulaKind::LegacyArrayAnchor { rows, columns } => {
                format!("legacy_array_anchor:{rows}x{columns}")
            }
            FormulaKind::LegacyArrayMember {
                anchor_row,
                anchor_column,
            } => format!("legacy_array_member:{anchor_row},{anchor_column}"),
            FormulaKind::DataTableAnchor { rows, columns } => {
                format!("data_table_anchor:{rows}x{columns}")
            }
            FormulaKind::DataTableMember {
                anchor_row,
                anchor_column,
            } => format!("data_table_member:{anchor_row},{anchor_column}"),
        };
        let expected = obs_by_cell.get(&f.cell).map(|obs| match obs {
            Observation::ExcelRaw(v) => ExpectedJson::ExcelRaw {
                value: WireVal::from_calc_value(v),
            },
            Observation::ExcelSavedCache(c) => ExpectedJson::ExcelSavedCache {
                value: WireVal::from_calc_value(c.value()),
            },
            Observation::UnknownFreshnessCache(c) => ExpectedJson::UnknownFreshnessCache {
                value: WireVal::from_calc_value(c.value()),
            },
            Observation::EntryRejected { form } => {
                ExpectedJson::EntryRejected { form: form.name() }
            }
        });
        sink.write_record(&ModelRecord::Target {
            sheet: f.cell.sheet().to_owned(),
            row: f.cell.row(),
            col: f.cell.column(),
            formula_kind: kind_str,
            dynamic_array: f.dynamic_array,
            formula_text: f.formula.clone(),
            missing_fixture,
            expected,
        })?;
        stats.targets += 1;
    }

    Ok(stats)
}

#[derive(Debug, Serialize)]
pub struct ExportSingleSummary {
    pub capture: String,
    pub crate_name: String,
    pub topology: &'static str,
    pub stats: ExportStats,
    pub elapsed_ms: u128,
}

pub fn run_single(
    dnacalc_root: &Path,
    capture_path: &Path,
    out_path: Option<&Path>,
    summary_json: Option<&Path>,
) -> Result<bool, String> {
    let started = Instant::now();
    let (crate_name, rel_path, topology) = classify_capture_path(dnacalc_root, capture_path)?;
    let bytes = std::fs::read(capture_path)
        .map_err(|e| format!("read {}: {e}", capture_path.display()))?;
    let capture = CaptureRecord::decode(&bytes)
        .map_err(|e| format!("decode {}: {e}", capture_path.display()))?;
    let numeric = Processor::Amd
        .numeric_mode()
        .map_err(|e| format!("numeric_mode: {e}"))?;

    let (host, topology_label, missing_sheets) = match &topology {
        CaptureTopology::WholeWorkbook { fixture } => (
            open_fixture_host(fixture, &capture, &numeric)?,
            "whole_workbook",
            BTreeSet::new(),
        ),
        CaptureTopology::Section { fixture } => (
            open_fixture_host(fixture, &capture, &numeric)?,
            "section",
            BTreeSet::new(),
        ),
        CaptureTopology::SyntheticFn4 => {
            let missing = detect_fn4_missing_fixture_sheets(&capture);
            let (host, _) = build_fn4_host(&capture, &numeric, &missing)?;
            (host, "synthetic_fn4", missing)
        }
    };

    let mut sink = match out_path {
        Some(p) => JsonlSink::open(Some(p))?,
        None => JsonlSink::open(Some(Path::new("-")))?,
    };
    let stats = export_host_and_capture(
        &host,
        &capture,
        &crate_name,
        &rel_path,
        topology_label,
        &missing_sheets,
        &mut sink,
    )?;
    sink.flush()?;

    let to_stderr = out_path.is_none() || out_path.is_some_and(|p| p.as_os_str() == "-");
    let msg = format!(
        "export-model [{crate_name}/{rel_path}] ({topology_label}): sheets={} cells={} arrays={} data_tables={} names={} tables={} hidden_rows={} unloaded={} ext_books={} file_cached={} calc_chain={} merges={} targets={} missing_fixture={} [{:.1} ms]",
        stats.sheets,
        stats.cells,
        stats.arrays,
        stats.data_tables,
        stats.defined_names,
        stats.tables,
        stats.hidden_rows,
        stats.unloaded_cells,
        stats.external_books,
        stats.file_cached,
        stats.calc_chain_len,
        stats.merges,
        stats.targets,
        stats.missing_fixture_targets,
        started.elapsed().as_secs_f64() * 1000.0
    );
    if to_stderr {
        eprintln!("{msg}");
    } else {
        println!("{msg}");
    }

    let summary = ExportSingleSummary {
        capture: rel_path,
        crate_name,
        topology: topology_label,
        stats,
        elapsed_ms: started.elapsed().as_millis(),
    };
    write_summary_json(summary_json, &summary)?;
    Ok(true)
}

#[derive(Debug, Serialize)]
pub struct ExportBatchSummary {
    pub crate_sel: &'static str,
    pub files_exported: usize,
    pub total_cells: usize,
    pub total_targets: usize,
    pub total_missing_fixture_targets: usize,
    pub elapsed_ms: u128,
}

pub fn run_crate(
    dnacalc_root: &Path,
    crate_sel: CaptureCrate,
    out_dir: Option<&Path>,
    summary_json: Option<&Path>,
) -> Result<bool, String> {
    let started = Instant::now();
    let discovered = discover_captures(dnacalc_root, crate_sel, None)?;
    let numeric = Processor::Amd
        .numeric_mode()
        .map_err(|e| format!("numeric_mode: {e}"))?;

    let mut files_exported = 0usize;
    let mut total_cells = 0usize;
    let mut total_targets = 0usize;
    let mut total_missing_fixture_targets = 0usize;

    for item in discovered {
        let bytes = std::fs::read(&item.capture_path)
            .map_err(|e| format!("read {}: {e}", item.capture_path.display()))?;
        let capture = CaptureRecord::decode(&bytes)
            .map_err(|e| format!("decode {}: {e}", item.capture_path.display()))?;

        let (host, topology_label, missing_sheets) = match &item.topology {
            CaptureTopology::WholeWorkbook { fixture } => (
                open_fixture_host(fixture, &capture, &numeric)?,
                "whole_workbook",
                BTreeSet::new(),
            ),
            CaptureTopology::Section { fixture } => (
                open_fixture_host(fixture, &capture, &numeric)?,
                "section",
                BTreeSet::new(),
            ),
            CaptureTopology::SyntheticFn4 => {
                let missing = detect_fn4_missing_fixture_sheets(&capture);
                let (host, _) = build_fn4_host(&capture, &numeric, &missing)?;
                (host, "synthetic_fn4", missing)
            }
        };

        let out_file = out_dir.map(|dir| {
            let safe_rel = item
                .rel_path
                .strip_suffix(".capture.json")
                .unwrap_or(&item.rel_path);
            dir.join(&item.crate_name)
                .join(format!("{safe_rel}.model.jsonl"))
        });
        let mut sink = JsonlSink::open(out_file.as_deref())?;
        let stats = export_host_and_capture(
            &host,
            &capture,
            &item.crate_name,
            &item.rel_path,
            topology_label,
            &missing_sheets,
            &mut sink,
        )?;
        sink.flush()?;

        files_exported += 1;
        total_cells += stats.cells;
        total_targets += stats.targets;
        total_missing_fixture_targets += stats.missing_fixture_targets;
    }

    println!(
        "export-model --crate {}: files={} cells={} targets={} missing_fixture_targets={} [{:.2} s]",
        crate_sel.name(),
        files_exported,
        total_cells,
        total_targets,
        total_missing_fixture_targets,
        started.elapsed().as_secs_f64()
    );

    let summary = ExportBatchSummary {
        crate_sel: crate_sel.name(),
        files_exported,
        total_cells,
        total_targets,
        total_missing_fixture_targets,
        elapsed_ms: started.elapsed().as_millis(),
    };
    write_summary_json(summary_json, &summary)?;
    Ok(true)
}
