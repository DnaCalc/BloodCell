//! Live Rust `calc-engine` differential DAG evaluator (`eval-dag` subcommand).
//!
//! Reads one synthetic DAG scenario per JSONL line (from `--input <PATH|->` or stdin),
//! builds a `calc_doc_model::ModelRoot` + `calc_engine::EngineState` (`Processor::Amd`,
//! `WorkBudget::UNLIMITED`), replays all steps (`recalc`, `set`, `clear`, `set_array`,
//! `insert_rows`, `delete_rows`, `insert_cols`, `delete_cols`, `set_iteration`), and
//! emits canonical `WireVal` JSONL for every probed cell on every `recalc` step:
//! `{"id":"<dag_id>:s<step_idx>:<sheet>!R<r>C<c>","actual":<WireVal>}`.

use crate::wire::{JsonlSink, WireVal, write_summary_json};
use calc_doc_model::{
    ArrayFormula, ArrayKind, AuthoredRevision, Axis, AxisChange, AxisEdit, CachedValue, CellInput,
    CellText, Definitions, FileCached, FiniteNumber, FormulaForm, FormulaText, IterationSettings,
    ModelRoot, OpBatch, SheetEntry, SheetKey, SheetName, SheetVisibility, SkinLayout, SourcePart,
    WorkbookOp,
};
use calc_engine::{
    EngineState, FormulaResult, RecalcProgress, ReferenceRewriter, Unobserved, WorkBudget,
    begin_recalc, commit_edit, finish, prepare_edit, step,
};
use calc_fml::{CalcEnvironment, DateSystem};
use calc_func::{ExcelVersion, Processor};
use calc_value::{
    CellKey, ExcelText, GridArea, IdAllocator, NumericMode, SheetId, WorksheetErrorCode,
    workbook_names_equal,
};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

// ---------------------------------------------------------------------------
// Input & Output JSONL Schema
// ---------------------------------------------------------------------------

fn default_sheets() -> Vec<String> {
    vec!["Sheet1".to_owned()]
}

fn default_max_iterations() -> u32 {
    100
}

fn default_compat() -> u32 {
    2
}

#[derive(Deserialize)]
struct DagScenario {
    id: String,
    #[serde(default = "default_sheets")]
    sheets: Vec<String>,
    #[serde(default)]
    settings: DagSettings,
    #[serde(default)]
    cells: Vec<DagCell>,
    #[serde(default)]
    arrays: Vec<DagArray>,
    #[serde(default)]
    file_cached: Vec<DagFileCached>,
    #[serde(default)]
    steps: Vec<DagStep>,
}

#[derive(Deserialize)]
struct DagSettings {
    #[serde(default)]
    iteration: bool,
    #[serde(default = "default_max_iterations")]
    max_iterations: u32,
    #[serde(default)]
    max_change_bits: Option<String>,
    #[serde(default)]
    max_change: Option<f64>,
    #[serde(default)]
    date1904: bool,
    #[serde(default = "default_compat")]
    compatibility_version: u32,
    #[serde(default)]
    clock_bits: Option<String>,
    #[serde(default)]
    random_seed: Option<u64>,
    #[serde(default)]
    threads: Option<usize>,
}

impl Default for DagSettings {
    fn default() -> Self {
        Self {
            iteration: false,
            max_iterations: 100,
            max_change_bits: None,
            max_change: None,
            date1904: false,
            compatibility_version: 2,
            clock_bits: None,
            random_seed: None,
            threads: None,
        }
    }
}

#[derive(Deserialize)]
struct DagCell {
    sheet: String,
    row: u32,
    col: u32,
    input: DagCellInput,
}

#[derive(Deserialize)]
struct DagArray {
    sheet: String,
    top: u32,
    left: u32,
    bottom: u32,
    right: u32,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    collapsed: bool,
}

#[derive(Deserialize)]
struct DagFileCached {
    sheet: String,
    row: u32,
    col: u32,
    value: DagWireInput,
}

#[derive(Deserialize)]
struct DagCellRef {
    sheet: String,
    row: u32,
    col: u32,
}

#[derive(Deserialize)]
#[serde(tag = "t")]
enum DagCellInput {
    #[serde(rename = "n")]
    Number {
        #[serde(default)]
        bits: Option<String>,
        #[serde(default)]
        v: Option<f64>,
    },
    #[serde(rename = "s")]
    Text {
        #[serde(default)]
        v: String,
        #[serde(default)]
        u16: Option<Vec<u16>>,
    },
    #[serde(rename = "b")]
    Bool { v: bool },
    #[serde(rename = "err")]
    Error { code: String },
    #[serde(rename = "f")]
    Formula {
        text: String,
        #[serde(default)]
        text_u16: Option<Vec<u16>>,
        #[serde(default)]
        form: Option<String>,
        #[serde(default)]
        unbound_sheets: Vec<String>,
    },
}

#[derive(Deserialize)]
#[serde(tag = "t")]
enum DagWireInput {
    #[serde(rename = "n")]
    Number {
        #[serde(default)]
        bits: Option<String>,
        #[serde(default)]
        v: Option<f64>,
    },
    #[serde(rename = "s")]
    Text {
        #[serde(default)]
        v: String,
        #[serde(default)]
        u16: Option<Vec<u16>>,
    },
    #[serde(rename = "b")]
    Bool { v: bool },
    #[serde(rename = "err")]
    Error { code: String },
}

#[derive(Deserialize)]
#[serde(tag = "op")]
enum DagStep {
    #[serde(rename = "recalc")]
    Recalc {
        #[serde(default)]
        probe: Vec<DagCellRef>,
    },
    #[serde(rename = "set")]
    Set {
        sheet: String,
        row: u32,
        col: u32,
        input: DagCellInput,
    },
    #[serde(rename = "set_array")]
    SetArray {
        sheet: String,
        top: u32,
        left: u32,
        bottom: u32,
        right: u32,
        #[serde(default)]
        kind: Option<String>,
        #[serde(default)]
        collapsed: bool,
        input: DagCellInput,
    },
    #[serde(rename = "clear")]
    Clear {
        sheet: String,
        row: u32,
        col: u32,
        #[serde(default)]
        bottom: Option<u32>,
        #[serde(default)]
        right: Option<u32>,
    },
    #[serde(rename = "insert_rows")]
    InsertRows {
        sheet: String,
        first: u32,
        count: u32,
    },
    #[serde(rename = "delete_rows")]
    DeleteRows {
        sheet: String,
        first: u32,
        count: u32,
    },
    #[serde(rename = "insert_cols")]
    InsertCols {
        sheet: String,
        first: u32,
        count: u32,
    },
    #[serde(rename = "delete_cols")]
    DeleteCols {
        sheet: String,
        first: u32,
        count: u32,
    },
    #[serde(rename = "set_iteration")]
    SetIteration {
        enabled: bool,
        #[serde(default = "default_max_iterations")]
        max_iterations: u32,
        #[serde(default)]
        max_change_bits: Option<String>,
        #[serde(default)]
        max_change: Option<f64>,
    },
}

#[derive(Serialize)]
struct EvalDagOutput {
    id: String,
    actual: WireVal,
}

#[derive(Debug, Default, Serialize)]
struct EvalDagSummary {
    mode: &'static str,
    scenarios: usize,
    steps: usize,
    recalcs: usize,
    probes: usize,
    faults: usize,
    elapsed_ms: u128,
}

// ---------------------------------------------------------------------------
// Parsing & Conversion Helpers
// ---------------------------------------------------------------------------

fn parse_hex_u64(hex: &str) -> Result<u64, String> {
    let trimmed = hex.trim().strip_prefix("0x").unwrap_or(hex.trim());
    if trimmed.len() != 16 || !trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!(
            "invalid 16-hex IEEE-754 bits {hex:?}; expected 16 hex digits"
        ));
    }
    u64::from_str_radix(trimmed, 16).map_err(|e| format!("parse hex {hex:?}: {e}"))
}

fn parse_error_code(code: &str) -> Result<WorksheetErrorCode, String> {
    match code {
        "#NULL!" | "Null" => Ok(WorksheetErrorCode::Null),
        "#DIV/0!" | "Div0" => Ok(WorksheetErrorCode::Div0),
        "#VALUE!" | "Value" => Ok(WorksheetErrorCode::Value),
        "#REF!" | "Ref" => Ok(WorksheetErrorCode::Ref),
        "#NAME?" | "Name" => Ok(WorksheetErrorCode::Name),
        "#NUM!" | "Num" => Ok(WorksheetErrorCode::Num),
        "#N/A" | "NA" => Ok(WorksheetErrorCode::NA),
        "#BUSY!" | "Busy" => Ok(WorksheetErrorCode::Busy),
        "#GETTING_DATA" | "GettingData" => Ok(WorksheetErrorCode::GettingData),
        "#SPILL!" | "Spill" => Ok(WorksheetErrorCode::Spill),
        "#CALC!" | "Calc" => Ok(WorksheetErrorCode::Calc),
        "#FIELD!" | "Field" => Ok(WorksheetErrorCode::Field),
        "#BLOCKED!" | "Blocked" => Ok(WorksheetErrorCode::Blocked),
        "#CONNECT!" | "Connect" => Ok(WorksheetErrorCode::Connect),
        other => Err(format!("unknown Excel error code {other:?}")),
    }
}

fn decode_max_change(bits: Option<&str>, f: Option<f64>) -> Result<f64, String> {
    if let Some(hex) = bits {
        Ok(f64::from_bits(parse_hex_u64(hex)?))
    } else if let Some(val) = f {
        Ok(val)
    } else {
        Ok(IterationSettings::EXCEL_DEFAULT.max_change())
    }
}

fn decode_array_kind(kind: Option<&str>, collapsed: bool) -> Result<ArrayKind, String> {
    match kind {
        None | Some("Dynamic") | Some("dynamic") => Ok(ArrayKind::Dynamic { collapsed }),
        Some("Legacy") | Some("legacy") => Ok(ArrayKind::Legacy),
        Some(other) => Err(format!(
            "invalid array kind {other:?}; expected Dynamic|Legacy"
        )),
    }
}

fn decode_cell_input(input: &DagCellInput) -> Result<CellInput, String> {
    match input {
        DagCellInput::Number { bits, v } => {
            let finite = if let Some(hex) = bits {
                let raw = parse_hex_u64(hex)?;
                FiniteNumber::from_bits(raw)
                    .ok_or_else(|| format!("non-finite number bits {hex:?}"))?
            } else if let Some(num) = v {
                FiniteNumber::new(*num).ok_or_else(|| format!("non-finite number {num}"))?
            } else {
                return Err("number input requires \"bits\" or \"v\"".to_owned());
            };
            Ok(CellInput::Number(finite))
        }
        DagCellInput::Text { v, u16: units } => {
            let excel_text = match units {
                Some(raw) => ExcelText::from_utf16_code_units(raw.clone()),
                None => ExcelText::from_interop_assignment(v),
            };
            let cell_text = CellText::new(excel_text)
                .ok_or_else(|| "cell text exceeds Excel UTF-16 limit".to_owned())?;
            Ok(CellInput::Text(cell_text))
        }
        DagCellInput::Bool { v } => Ok(CellInput::Logical(*v)),
        DagCellInput::Error { code } => Ok(CellInput::Error(parse_error_code(code)?)),
        DagCellInput::Formula {
            text,
            text_u16,
            form,
            unbound_sheets,
        } => {
            // `calc-doc-model::FormulaText` stores the formula body without a leading `=`,
            // which `ReferenceRewriter` (`calc_fml::reference::transform_formula`) requires
            // because it prepends `=` before parsing during structural edits.
            let excel_text = match text_u16 {
                Some(raw) => {
                    let stripped = raw.strip_prefix(&[0x003Du16]).unwrap_or(raw.as_slice());
                    ExcelText::from_utf16_code_units(stripped.to_vec())
                }
                None => {
                    let stripped = text.strip_prefix('=').unwrap_or(text.as_str());
                    ExcelText::from_interop_assignment(stripped)
                }
            };
            let mut ftext = match form.as_deref() {
                Some("Dynamic") | Some("dynamic") => {
                    FormulaText::with_form(excel_text, FormulaForm::Dynamic)
                        .map_err(|e| format!("formula text: {e}"))?
                }
                Some("Legacy") | Some("legacy") => {
                    FormulaText::with_form(excel_text, FormulaForm::Legacy)
                        .map_err(|e| format!("formula text: {e}"))?
                }
                None => FormulaText::new(excel_text).map_err(|e| format!("formula text: {e}"))?,
                Some(other) => {
                    return Err(format!(
                        "invalid formula form {other:?}; expected Dynamic|Legacy"
                    ));
                }
            };
            if !unbound_sheets.is_empty() {
                ftext = ftext.with_unbound_sheets(unbound_sheets.iter().cloned());
            }
            Ok(CellInput::Formula(ftext))
        }
    }
}

fn decode_cached_value(v: &DagWireInput) -> Result<CachedValue, String> {
    match v {
        DagWireInput::Number { bits, v } => {
            let finite = if let Some(hex) = bits {
                let raw = parse_hex_u64(hex)?;
                FiniteNumber::from_bits(raw)
                    .ok_or_else(|| format!("non-finite cached number bits {hex:?}"))?
            } else if let Some(num) = v {
                FiniteNumber::new(*num)
                    .ok_or_else(|| format!("non-finite cached number {num}"))?
            } else {
                return Err("cached number requires \"bits\" or \"v\"".to_owned());
            };
            Ok(CachedValue::Number(finite))
        }
        DagWireInput::Text { v, u16: units } => {
            let excel_text = match units {
                Some(raw) => ExcelText::from_utf16_code_units(raw.clone()),
                None => ExcelText::from_interop_assignment(v),
            };
            let cell_text = CellText::new(excel_text)
                .ok_or_else(|| "cached text exceeds Excel UTF-16 limit".to_owned())?;
            Ok(CachedValue::Text(cell_text))
        }
        DagWireInput::Bool { v } => Ok(CachedValue::Logical(*v)),
        DagWireInput::Error { code } => Ok(CachedValue::Error(parse_error_code(code)?)),
    }
}

fn resolve_sheet(root: &ModelRoot, name: &str) -> Result<SheetId, String> {
    for entry in root.sheets() {
        let entry_name = entry.name().text().to_string_lossy();
        if entry_name == name {
            return Ok(entry.id());
        }
    }
    for entry in root.sheets() {
        let entry_name = entry.name().text().to_string_lossy();
        if workbook_names_equal(&entry_name, name) {
            return Ok(entry.id());
        }
    }
    Err(format!("unknown sheet {name:?}"))
}

fn make_cell_key(root: &ModelRoot, sheet: &str, row: u32, col: u32) -> Result<CellKey, String> {
    let sid = resolve_sheet(root, sheet)?;
    CellKey::new(sid, row, col).map_err(|e| format!("invalid cell {sheet}!R{row}C{col}: {e:?}"))
}

fn make_area(
    root: &ModelRoot,
    sheet: &str,
    top: u32,
    left: u32,
    bottom: u32,
    right: u32,
) -> Result<GridArea, String> {
    let first = make_cell_key(root, sheet, top, left)?;
    let last = make_cell_key(root, sheet, bottom, right)?;
    GridArea::new(first, last).map_err(|e| {
        format!("invalid area {sheet}!R{top}C{left}:R{bottom}C{right}: {e:?}")
    })
}

// ---------------------------------------------------------------------------
// Projected Cell Read & Scenario Execution
// ---------------------------------------------------------------------------

fn project_cell(engine: &EngineState, root: &ModelRoot, at: CellKey) -> WireVal {
    match root.cell(at) {
        Some(CellInput::Number(n)) => WireVal::from_bits(n.to_bits()),
        Some(CellInput::Text(t)) => WireVal::from_excel_text(t.text()),
        Some(CellInput::Logical(b)) => WireVal::Bool { v: *b },
        Some(CellInput::Error(code)) => WireVal::from_error(*code),
        Some(CellInput::Formula(_)) => match engine.result(at) {
            Some(FormulaResult::Calculated { value, .. }) => WireVal::from_calc_value(value),
            Some(FormulaResult::FileCached(cache)) => {
                WireVal::from_calc_value(&cache.value().to_value())
            }
            Some(FormulaResult::NotModeled { refusal, .. }) => {
                WireVal::fault(format!("NotModeled:{refusal:?}"))
            }
            None => WireVal::fault("NoResult"),
        },
        None => {
            if root.definitions().data_table_containing(at).is_some()
                && let Some(result) = engine.result(at)
            {
                return match result {
                    FormulaResult::Calculated { value, .. } => WireVal::from_calc_value(value),
                    FormulaResult::FileCached(cache) => {
                        WireVal::from_calc_value(&cache.value().to_value())
                    }
                    FormulaResult::NotModeled { refusal, .. } => {
                        WireVal::fault(format!("NotModeled:{refusal:?}"))
                    }
                };
            }
            if let Some(spill) = engine.spill_covering(at) {
                return WireVal::from_calc_value(spill.value_at(at));
            }
            if let Some(cached) = engine.cached_array_covering(at) {
                return WireVal::from_calc_value(cached.value_at(at));
            }
            WireVal::Empty {}
        }
    }
}

fn apply_edit_batch(
    engine: &mut EngineState,
    root: &Arc<ModelRoot>,
    operations: Vec<WorkbookOp>,
    sheet_ids: &mut IdAllocator<SheetId>,
) -> Result<Arc<ModelRoot>, String> {
    let batch = OpBatch {
        base: root.revision(),
        operations,
    };
    let prepared =
        prepare_edit(engine, root, &batch).map_err(|e| format!("prepare_edit failed: {e:?}"))?;
    let next = root
        .apply_structural(&batch, &ReferenceRewriter, &mut || {
            sheet_ids
                .issue()
                .expect("sheet id allocator exhausted")
        })
        .map_err(|e| format!("apply_structural failed: {e:?}"))?;
    commit_edit(prepared);
    Ok(next)
}

fn run_recalc(engine: &mut EngineState, root: &ModelRoot, numeric: &NumericMode) -> Result<(), String> {
    let mut work = begin_recalc(engine, root, numeric.clone())
        .map_err(|e| format!("begin_recalc failed: {e:?}"))?;
    let progress = step(engine, root, &mut work, WorkBudget::UNLIMITED, &mut Unobserved);
    match progress {
        RecalcProgress::Complete => {
            finish(engine, root, work).map_err(|e| format!("finish failed: {e:?}"))?;
            Ok(())
        }
        RecalcProgress::Failed => {
            let err = finish(engine, root, work);
            Err(format!("recalc failed: {err:?}"))
        }
        other => Err(format!("unexpected recalc progress under UNLIMITED budget: {other:?}")),
    }
}

fn execute_scenario(
    scenario: &DagScenario,
    numeric: &NumericMode,
    threads_override: Option<usize>,
    sink: &mut JsonlSink,
    summary: &mut EvalDagSummary,
) -> Result<(), String> {
    if scenario.sheets.is_empty() {
        return Err(format!("scenario {:?} has no sheets", scenario.id));
    }

    let mut sheet_ids: IdAllocator<SheetId> = IdAllocator::new();
    let mut sheet_entries = Vec::with_capacity(scenario.sheets.len());
    for (idx, name) in scenario.sheets.iter().enumerate() {
        let sid = sheet_ids
            .issue()
            .map_err(|e| format!("sheet id allocator exhausted: {e:?}"))?;
        let sname = SheetName::new(ExcelText::from_interop_assignment(name))
            .map_err(|e| format!("invalid sheet name {name:?}: {e}"))?;
        sheet_entries.push(SheetEntry::new(
            sid,
            SheetKey::new((idx + 1) as u32),
            sname,
            SheetVisibility::Visible,
        ));
    }

    // Build an empty sheet-only root first to resolve sheet names cleanly.
    let skeleton = ModelRoot::new(AuthoredRevision::INITIAL, sheet_entries.clone())
        .map_err(|e| format!("create skeleton ModelRoot: {e:?}"))?;

    let mut initial_cells = Vec::with_capacity(scenario.cells.len());
    for c in &scenario.cells {
        let key = make_cell_key(&skeleton, &c.sheet, c.row, c.col)?;
        let inp = decode_cell_input(&c.input)?;
        initial_cells.push((key, inp));
    }

    let mut initial_arrays = Vec::with_capacity(scenario.arrays.len());
    for a in &scenario.arrays {
        let area = make_area(&skeleton, &a.sheet, a.top, a.left, a.bottom, a.right)?;
        let kind = decode_array_kind(a.kind.as_deref(), a.collapsed)?;
        initial_arrays.push(ArrayFormula::new(area, kind));
    }

    let max_change = decode_max_change(
        scenario.settings.max_change_bits.as_deref(),
        scenario.settings.max_change,
    )?;
    let iteration = IterationSettings::new(
        scenario.settings.iteration,
        scenario.settings.max_iterations,
        max_change,
    );
    let definitions = Definitions::new(initial_arrays, vec![], vec![], []).with_iteration(iteration);

    let mut root = ModelRoot::with_definitions(
        AuthoredRevision::INITIAL,
        sheet_entries,
        initial_cells,
        SkinLayout::default(),
        definitions,
    )
    .map_err(|e| format!("build ModelRoot for {:?}: {e:?}", scenario.id))?;

    let mut engine = if scenario.file_cached.is_empty() {
        EngineState::new(&root)
    } else {
        let source = Arc::new(SourcePart::new("eval_dag".to_owned(), 0, 0));
        let mut caches = Vec::with_capacity(scenario.file_cached.len());
        for fc in &scenario.file_cached {
            let key = make_cell_key(&root, &fc.sheet, fc.row, fc.col)?;
            let val = decode_cached_value(&fc.value)?;
            caches.push((key, FileCached::new(val, source.clone())));
        }
        EngineState::with_file_caches(&root, caches)
            .map_err(|e| format!("with_file_caches for {:?}: {e:?}", scenario.id))?
    };

    let clock = match &scenario.settings.clock_bits {
        Some(hex) => Some(f64::from_bits(parse_hex_u64(hex)?)),
        None => None,
    };
    let date_system = if scenario.settings.date1904 {
        DateSystem::System1904
    } else {
        DateSystem::System1900
    };
    engine.set_environment(Some(CalcEnvironment {
        date_system,
        compatibility_version: scenario.settings.compatibility_version,
        excel_version: ExcelVersion::NEWEST,
        profile: None,
        now: clock,
    }));
    if let Some(c) = clock {
        engine.set_clock(Some(c));
    }
    if let Some(seed) = scenario.settings.random_seed {
        engine.set_random_seed(seed);
    }
    if let Some(t) = threads_override.or(scenario.settings.threads) {
        engine.set_threads(t);
    }

    for (step_idx, op) in scenario.steps.iter().enumerate() {
        summary.steps += 1;
        match op {
            DagStep::Recalc { probe } => {
                summary.recalcs += 1;
                let recalc_err = run_recalc(&mut engine, &root, numeric).err();
                for cell_ref in probe {
                    summary.probes += 1;
                    let row_id = format!(
                        "{}:s{}:{}!R{}C{}",
                        scenario.id, step_idx, cell_ref.sheet, cell_ref.row, cell_ref.col
                    );
                    let actual = if let Some(ref err_msg) = recalc_err {
                        summary.faults += 1;
                        WireVal::fault(err_msg.clone())
                    } else {
                        match make_cell_key(&root, &cell_ref.sheet, cell_ref.row, cell_ref.col) {
                            Ok(at) => {
                                let v = project_cell(&engine, &root, at);
                                if matches!(v, WireVal::Fault { .. }) {
                                    summary.faults += 1;
                                }
                                v
                            }
                            Err(msg) => {
                                summary.faults += 1;
                                WireVal::fault(msg)
                            }
                        }
                    };
                    sink.write_record(&EvalDagOutput { id: row_id, actual })?;
                }
            }
            DagStep::Set {
                sheet,
                row,
                col,
                input,
            } => {
                let at = make_cell_key(&root, sheet, *row, *col)?;
                let inp = decode_cell_input(input)?;
                root = apply_edit_batch(
                    &mut engine,
                    &root,
                    vec![WorkbookOp::SetCell { at, input: inp }],
                    &mut sheet_ids,
                )?;
            }
            DagStep::SetArray {
                sheet,
                top,
                left,
                bottom,
                right,
                kind,
                collapsed,
                input,
            } => {
                let area = make_area(&root, sheet, *top, *left, *bottom, *right)?;
                let akind = decode_array_kind(kind.as_deref(), *collapsed)?;
                let inp = decode_cell_input(input)?;
                root = apply_edit_batch(
                    &mut engine,
                    &root,
                    vec![WorkbookOp::SetArray {
                        array: ArrayFormula::new(area, akind),
                        input: inp,
                    }],
                    &mut sheet_ids,
                )?;
            }
            DagStep::Clear {
                sheet,
                row,
                col,
                bottom,
                right,
            } => {
                let area = make_area(
                    &root,
                    sheet,
                    *row,
                    *col,
                    bottom.unwrap_or(*row),
                    right.unwrap_or(*col),
                )?;
                root = apply_edit_batch(
                    &mut engine,
                    &root,
                    vec![WorkbookOp::Clear { area }],
                    &mut sheet_ids,
                )?;
            }
            DagStep::InsertRows {
                sheet,
                first,
                count,
            } => {
                let sid = resolve_sheet(&root, sheet)?;
                let edit = AxisEdit::new(sid, Axis::Rows, AxisChange::Insert, *first, *count)
                    .map_err(|e| format!("insert_rows: {e}"))?;
                root = apply_edit_batch(
                    &mut engine,
                    &root,
                    vec![WorkbookOp::EditAxis(edit)],
                    &mut sheet_ids,
                )?;
            }
            DagStep::DeleteRows {
                sheet,
                first,
                count,
            } => {
                let sid = resolve_sheet(&root, sheet)?;
                let edit = AxisEdit::new(sid, Axis::Rows, AxisChange::Delete, *first, *count)
                    .map_err(|e| format!("delete_rows: {e}"))?;
                root = apply_edit_batch(
                    &mut engine,
                    &root,
                    vec![WorkbookOp::EditAxis(edit)],
                    &mut sheet_ids,
                )?;
            }
            DagStep::InsertCols {
                sheet,
                first,
                count,
            } => {
                let sid = resolve_sheet(&root, sheet)?;
                let edit = AxisEdit::new(sid, Axis::Columns, AxisChange::Insert, *first, *count)
                    .map_err(|e| format!("insert_cols: {e}"))?;
                root = apply_edit_batch(
                    &mut engine,
                    &root,
                    vec![WorkbookOp::EditAxis(edit)],
                    &mut sheet_ids,
                )?;
            }
            DagStep::DeleteCols {
                sheet,
                first,
                count,
            } => {
                let sid = resolve_sheet(&root, sheet)?;
                let edit = AxisEdit::new(sid, Axis::Columns, AxisChange::Delete, *first, *count)
                    .map_err(|e| format!("delete_cols: {e}"))?;
                root = apply_edit_batch(
                    &mut engine,
                    &root,
                    vec![WorkbookOp::EditAxis(edit)],
                    &mut sheet_ids,
                )?;
            }
            DagStep::SetIteration {
                enabled,
                max_iterations,
                max_change_bits,
                max_change,
            } => {
                let mc = decode_max_change(max_change_bits.as_deref(), *max_change)?;
                let settings = IterationSettings::new(*enabled, *max_iterations, mc);
                root = apply_edit_batch(
                    &mut engine,
                    &root,
                    vec![WorkbookOp::SetIteration(settings)],
                    &mut sheet_ids,
                )?;
            }
        }
    }

    Ok(())
}

// ---------------------------------------------------------------------------
// Entrypoint
// ---------------------------------------------------------------------------

pub fn run(
    input_path: Option<&Path>,
    out_path: Option<&Path>,
    threads: Option<usize>,
    limit: Option<usize>,
    summary_json: Option<&Path>,
) -> Result<bool, String> {
    let started = Instant::now();
    let numeric = Processor::Amd
        .numeric_mode()
        .map_err(|e| format!("Processor::Amd numeric_mode: {e}"))?;

    let reader: Box<dyn BufRead> = match input_path {
        None => Box::new(BufReader::new(io::stdin())),
        Some(p) if p.as_os_str() == "-" => Box::new(BufReader::new(io::stdin())),
        Some(p) => {
            let file = File::open(p).map_err(|e| format!("open {}: {e}", p.display()))?;
            Box::new(BufReader::new(file))
        }
    };

    let effective_out = out_path.unwrap_or_else(|| Path::new("-"));
    let mut sink = JsonlSink::open(Some(effective_out))?;
    let mut summary = EvalDagSummary {
        mode: "eval-dag",
        ..Default::default()
    };

    for (line_no, line_res) in reader.lines().enumerate() {
        if let Some(cap) = limit {
            if summary.scenarios >= cap {
                break;
            }
        }
        let line = line_res.map_err(|e| format!("read line {}: {e}", line_no + 1))?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let scenario: DagScenario = serde_json::from_str(trimmed)
            .map_err(|e| format!("parse DAG scenario at line {}: {e}", line_no + 1))?;
        summary.scenarios += 1;
        execute_scenario(&scenario, &numeric, threads, &mut sink, &mut summary)?;
    }

    sink.flush()?;
    summary.elapsed_ms = started.elapsed().as_millis();
    write_summary_json(summary_json, &summary)?;

    let to_stderr = effective_out.as_os_str() == "-";
    let msg = format!(
        "eval-dag: scenarios={} steps={} recalcs={} probes={} faults={} [{:.1} ms]",
        summary.scenarios,
        summary.steps,
        summary.recalcs,
        summary.probes,
        summary.faults,
        started.elapsed().as_secs_f64() * 1000.0
    );
    if to_stderr {
        eprintln!("{msg}");
    } else {
        println!("{msg}");
    }

    Ok(summary.faults == 0)
}
