//! Live Rust `calc-fml` differential JSONL evaluator (`eval-fml` subcommand).
//!
//! Reads one JSON case per line (from `--input <PATH>` or stdin), builds an in-memory
//! `ReferenceCatalog`, `ReferenceReader`, and `HostFacts`, runs `$DNACALC_ROOT`'s real
//! `calc_fml::{parse_formula, compile_with, compile_loaded_with, instantiate, evaluate}`
//! under `Processor::Amd` (or `Processor::Intel`), and emits canonical `WireVal` JSONL:
//! `{"id":"<id>","value":<WireVal>}`.

use crate::wire::{JsonlSink, WireVal, write_summary_json};
use calc_fml::reference::{
    CellFormula, ExternalBookRef, FormulaAnchor, NameDefinition, NameScope, ReferenceCatalog,
    ReferenceNotation, ReferenceReader, SpillExtent, TableInfo, TableLookup,
};
use calc_fml::{
    CalcEnvironment, CompileError, DateSystem, EvalFault, EvalFrame, EvalScratch,
    FormulaEvaluationContext, FormulaForm, Gap, HostFacts, PivotLookup, PlanCache, RandomSource,
    ReadDenial, ReadRequest, Rejection, SubtotalExclusions, WeekState, WorkbookFacts,
    compile_loaded_with, compile_with, evaluate, instantiate, parse_formula,
};
use calc_func::{ExcelVersion, Processor};
use calc_value::{
    ArrayShape, CalcArray, CalcValue, CellKey, ExcelText, GridArea, IdAllocator, NumericMode,
    SheetId, WorksheetErrorCode, fold_defined_name, workbook_names_equal,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::ops::ControlFlow;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

// ---------------------------------------------------------------------------
// JSONL Input & Output Schema
// ---------------------------------------------------------------------------

fn default_true() -> bool {
    true
}

fn default_compat() -> u32 {
    2
}

#[derive(Deserialize)]
struct EvalFmlCase {
    #[serde(default)]
    id: Option<String>,
    formula: String,
    #[serde(default)]
    form: Option<String>,
    #[serde(default)]
    loaded: bool,
    #[serde(default = "default_true")]
    placed: bool,
    #[serde(default)]
    notation: Option<String>,
    #[serde(default)]
    reference_result: bool,
    #[serde(default)]
    lotus: bool,
    #[serde(default)]
    anchor: Option<AnchorInput>,
    #[serde(default)]
    sheets: Option<Vec<String>>,
    #[serde(default)]
    cells: Vec<CellInput>,
    #[serde(default)]
    names: Vec<NameInput>,
    #[serde(default)]
    tables: Vec<TableInput>,
    #[serde(default)]
    spills: Vec<SpillInput>,
    #[serde(default)]
    date1904: bool,
    #[serde(default = "default_compat")]
    compat: u32,
    #[serde(default)]
    processor: Option<String>,
    #[serde(default)]
    workbook_name: Option<String>,
    #[serde(default)]
    now: Option<f64>,
    #[serde(default)]
    clock_bits: Option<String>,
    #[serde(default)]
    rand_value: Option<f64>,
}

#[derive(Deserialize)]
struct AnchorInput {
    sheet: String,
    row: u32,
    col: u32,
}

#[derive(Deserialize)]
struct CellInput {
    #[serde(default)]
    sheet: Option<String>,
    row: u32,
    col: u32,
    #[serde(default)]
    value: Option<WireValInput>,
    #[serde(default)]
    formula: Option<String>,
}

#[derive(Deserialize)]
#[serde(tag = "t")]
enum WireValInput {
    #[serde(rename = "n")]
    Number {
        #[serde(default)]
        bits: Option<String>,
        #[serde(default)]
        v: Option<f64>,
    },
    #[serde(rename = "b")]
    Bool { v: bool },
    #[serde(rename = "s")]
    Text {
        #[serde(default)]
        v: String,
        #[serde(default)]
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
        cells: Vec<WireValInput>,
    },
}

#[derive(Deserialize)]
struct NameInput {
    name: String,
    #[serde(default)]
    scope: Option<String>,
    formula: String,
}

#[derive(Deserialize)]
struct TableInput {
    name: String,
    #[serde(default)]
    sheet: Option<String>,
    first_row: u32,
    first_col: u32,
    last_row: u32,
    last_col: u32,
    #[serde(default = "default_true")]
    headers: bool,
    #[serde(default)]
    totals: bool,
    #[serde(default)]
    columns: Vec<String>,
}

#[derive(Deserialize)]
struct SpillInput {
    #[serde(default)]
    sheet: Option<String>,
    row: u32,
    col: u32,
    last_row: u32,
    last_col: u32,
}

#[derive(Serialize)]
struct EvalFmlOutput {
    id: String,
    value: WireVal,
}

#[derive(Serialize)]
struct EvalFmlSummary {
    mode: &'static str,
    total: usize,
    values: usize,
    compile_faults: usize,
    eval_faults: usize,
    elapsed_ms: u128,
}

// ---------------------------------------------------------------------------
// Parsing helpers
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

fn decode_wire_val(input: &WireValInput) -> Result<CalcValue, String> {
    match input {
        WireValInput::Number { bits, v } => {
            if let Some(hex) = bits {
                let raw = parse_hex_u64(hex)?;
                Ok(CalcValue::number(f64::from_bits(raw)))
            } else if let Some(num) = v {
                Ok(CalcValue::number(*num))
            } else {
                Err("number wire value requires \"bits\" (or \"v\")".to_owned())
            }
        }
        WireValInput::Bool { v } => Ok(CalcValue::logical(*v)),
        WireValInput::Text { v, u16: units } => {
            let text = match units {
                Some(raw) => ExcelText::from_utf16_code_units(raw.clone()),
                None => ExcelText::from_interop_assignment(v),
            };
            Ok(CalcValue::text(text))
        }
        WireValInput::Empty {} => Ok(CalcValue::empty()),
        WireValInput::Error { code } => Ok(CalcValue::error(parse_error_code(code)?)),
        WireValInput::Array { r, c, cells } => {
            let expected = r.checked_mul(*c).ok_or_else(|| "array size overflow".to_owned())?;
            if cells.len() != expected {
                return Err(format!(
                    "array shape {r}x{c} expects {expected} cells, got {}",
                    cells.len()
                ));
            }
            let mut decoded = Vec::with_capacity(cells.len());
            for cell in cells {
                decoded.push(decode_wire_val(cell)?);
            }
            let arr = CalcArray::new(ArrayShape { rows: *r, cols: *c }, decoded)
                .ok_or_else(|| format!("invalid array shape {r}x{c}"))?;
            Ok(CalcValue::array(arr))
        }
    }
}

fn parse_formula_form(val: Option<&str>) -> Result<FormulaForm, String> {
    match val {
        None | Some("Dynamic") | Some("dynamic") => Ok(FormulaForm::Dynamic),
        Some("Legacy") | Some("legacy") => Ok(FormulaForm::Legacy),
        Some(other) => Err(format!(
            "invalid form {other:?}; expected \"Dynamic\" or \"Legacy\""
        )),
    }
}

fn parse_notation(val: Option<&str>) -> Result<ReferenceNotation, String> {
    match val {
        None | Some("A1") | Some("a1") => Ok(ReferenceNotation::A1),
        Some("R1C1") | Some("r1c1") => Ok(ReferenceNotation::R1C1),
        Some(other) => Err(format!(
            "invalid notation {other:?}; expected \"A1\" or \"R1C1\""
        )),
    }
}

fn parse_processor(val: Option<&str>) -> Result<Processor, String> {
    match val {
        None | Some("amd") | Some("Amd") | Some("AMD") => Ok(Processor::Amd),
        Some("intel") | Some("Intel") | Some("INTEL") => Ok(Processor::Intel),
        Some(other) => Err(format!(
            "invalid processor {other:?}; expected \"amd\" or \"intel\""
        )),
    }
}

fn sheet_name_eq(a: &str, b: &str) -> bool {
    a.chars()
        .flat_map(char::to_uppercase)
        .eq(b.chars().flat_map(char::to_uppercase))
}

fn format_compile_error(err: &CompileError) -> String {
    match err {
        CompileError::Rejected { rule, .. } => match rule {
            Rejection::Grammar(g) => format!("compile:rejected:{g:?}"),
            Rejection::Function { function, rule } => {
                format!("compile:rejected:Function:{function:?}:{rule:?}")
            }
        },
        CompileError::NotModelled { gap, .. } => match gap {
            Gap::Construct { construct, .. } => format!("compile:not_modelled:{construct}"),
            Gap::UnknownFunction { spelling } => format!("compile:unknown_function:{spelling}"),
            Gap::NumberLiteral => "compile:not_modelled:NumberLiteral".to_owned(),
        },
        CompileError::Reference { error, .. } => format!("compile:reference:{error:?}"),
    }
}

fn format_eval_fault(fault: &EvalFault) -> String {
    match fault {
        EvalFault::Function(f) => format!("eval:function:{f:?}"),
        EvalFault::MissingInput { cell } => {
            format!("eval:missing_input:r{}c{}", cell.row(), cell.column())
        }
        EvalFault::ReadContract(err) => format!("eval:read_contract:{err:?}"),
        EvalFault::AreaAsValue { area } => {
            format!(
                "eval:area_as_value:{}x{}",
                area.row_count(),
                area.column_count()
            )
        }
        EvalFault::NearZeroFinalSum { result } => {
            format!("eval:near_zero_final_sum:{:016x}", result.to_bits())
        }
        EvalFault::NotModelled { construct, .. } => format!("eval:not_modelled:{construct}"),
        EvalFault::RecursionBudget => "eval:recursion_budget".to_owned(),
    }
}

// ---------------------------------------------------------------------------
// In-Memory ReferenceCatalog, ReferenceReader, HostFacts, WeekState, Random
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct EvalCatalog {
    sheets: Vec<(String, SheetId)>,
    names: BTreeMap<(Option<SheetId>, String), String>,
    tables: Vec<TableInfo>,
    workbook_name: Option<String>,
    cell_formulas: BTreeMap<CellKey, String>,
    form: FormulaForm,
}

impl EvalCatalog {
    fn find_sheet(&self, name: &str) -> Option<SheetId> {
        self.sheets
            .iter()
            .find(|(known, _)| sheet_name_eq(known, name))
            .map(|(_, id)| *id)
    }
}

impl ReferenceCatalog for EvalCatalog {
    fn sheet_named(&self, name: &str) -> Option<SheetId> {
        self.find_sheet(name)
    }

    fn defined_name(&self, name: &str, scope: NameScope) -> NameDefinition {
        let key = fold_defined_name(name);
        let sheet = match scope {
            NameScope::Formula(s) | NameScope::Sheet(s) => s,
        };
        let found = self
            .names
            .get(&(Some(sheet), key.clone()))
            .or_else(|| self.names.get(&(None, key)));
        match found {
            Some(formula) => NameDefinition::Formula(formula.clone()),
            None => NameDefinition::Unknown,
        }
    }

    fn table(&self, name: &str) -> TableLookup {
        self.tables
            .iter()
            .find(|t| t.name == name || workbook_names_equal(&t.name, name))
            .map_or(TableLookup::Unknown, |t| TableLookup::Found(t.clone()))
    }

    fn table_containing(&self, cell: CellKey) -> TableLookup {
        self.tables
            .iter()
            .find(|t| t.area.contains(cell))
            .map_or(TableLookup::Unknown, |t| TableLookup::Found(t.clone()))
    }

    fn sheet_span(&self, first: SheetId, last: SheetId) -> Option<Vec<SheetId>> {
        let pos = |id: SheetId| self.sheets.iter().position(|(_, s)| *s == id);
        let (a, b) = (pos(first)?, pos(last)?);
        Some(
            self.sheets[a.min(b)..=a.max(b)]
                .iter()
                .map(|(_, id)| *id)
                .collect(),
        )
    }

    fn unknown_calls_are_names(&self) -> bool {
        true
    }

    fn workbook_name(&self) -> Option<&str> {
        self.workbook_name.as_deref()
    }

    fn external_sheet(&self, _book: &ExternalBookRef, _sheet: &str) -> Option<SheetId> {
        None
    }

    fn external_function_target(&self, _book: &ExternalBookRef) -> Option<String> {
        None
    }

    fn cell_formula(&self, cell: CellKey) -> Option<CellFormula<'_>> {
        let text = self.cell_formulas.get(&cell)?;
        let stored = text.strip_prefix('=').unwrap_or(text).to_owned();
        Some(CellFormula {
            text: stored,
            anchor: FormulaAnchor::new(cell),
            form: self.form,
            catalog: Box::new(self.clone()),
        })
    }
}

struct EvalReader {
    values: BTreeMap<CellKey, CalcValue>,
    spills: BTreeMap<CellKey, GridArea>,
}

impl ReferenceReader for EvalReader {
    fn read_denial(&self) -> Option<ReadDenial> {
        None
    }

    fn read_fact(&mut self, _fact: calc_fml::FactRead) {}

    fn read_cell(
        &mut self,
        _request: ReadRequest,
        at: CellKey,
    ) -> Result<calc_fml::reference::CellRead, calc_fml::reference::ReadContractError> {
        Ok(match self.values.get(&at) {
            Some(v) => calc_fml::reference::CellRead::Value(v.clone()),
            None => calc_fml::reference::CellRead::Blank,
        })
    }

    fn read_area(
        &mut self,
        _request: ReadRequest,
        area: GridArea,
        sink: &mut dyn FnMut(calc_fml::reference::CellRun<'_>) -> ControlFlow<()>,
    ) {
        use calc_fml::reference::CellRun;

        let first = area.first();
        let width = u64::from(area.column_count());
        let offset = |key: &CellKey| {
            u64::from(key.row() - first.row()) * width + u64::from(key.column() - first.column())
        };

        let mut marks: Vec<(u64, &CalcValue)> = self
            .values
            .range(area.first()..=area.last())
            .filter(|(key, _)| area.contains(**key))
            .map(|(key, value)| (offset(key), value))
            .collect();
        marks.sort_by_key(|(at, _)| *at);

        let mut next = 0u64;
        let mut idx = 0usize;
        let mut run_buf: Vec<CalcValue> = Vec::new();
        while let Some(&(at, _)) = marks.get(idx) {
            if at > next && sink(CellRun::Blank(at - next)).is_break() {
                return;
            }
            run_buf.clear();
            while let Some(&(cell_off, value)) = marks.get(idx) {
                if cell_off != at + run_buf.len() as u64 {
                    break;
                }
                run_buf.push(value.clone());
                idx += 1;
            }
            next = at + run_buf.len() as u64;
            if sink(CellRun::Values(&run_buf)).is_break() {
                return;
            }
        }
        let total = area.cell_count();
        if next < total {
            let _ = sink(CellRun::Blank(total - next));
        }
    }

    fn spill_extent(&mut self, anchor: CellKey) -> SpillExtent {
        self.spills
            .get(&anchor)
            .map_or(SpillExtent::None, |area| SpillExtent::Area(*area))
    }

    fn is_dynamic_array(&self, anchor: CellKey) -> Option<bool> {
        Some(self.spills.contains_key(&anchor))
    }

    fn subtotal_exclusions(&mut self, _area: GridArea) -> Option<SubtotalExclusions> {
        Some(SubtotalExclusions {
            nested_subtotals: Vec::new(),
            hidden_rows: Vec::new(),
            filtered_rows: Vec::new(),
        })
    }
}

struct EvalHostFacts {
    anchor: CellKey,
    sheets: Vec<(String, SheetId)>,
    formulas: BTreeMap<CellKey, String>,
    max_row_by_sheet: BTreeMap<SheetId, u32>,
    workbook_name: Option<String>,
}

impl HostFacts for EvalHostFacts {
    fn pivot_data_cell(
        &mut self,
        _data_field: &str,
        _pivot_table: &[GridArea],
        _fields: &[(String, CalcValue)],
    ) -> PivotLookup {
        PivotLookup::NotModelled
    }

    fn is_external_sheet(&mut self, _sheet: SheetId) -> bool {
        false
    }

    fn caller(&mut self) -> Option<CellKey> {
        Some(self.anchor)
    }

    fn is_formula(&mut self, cell: CellKey) -> Option<bool> {
        Some(self.formulas.contains_key(&cell))
    }

    fn formula_text(&mut self, cell: CellKey) -> Option<Option<String>> {
        Some(self.formulas.get(&cell).map(|f| {
            if f.starts_with('=') {
                f.clone()
            } else {
                format!("={f}")
            }
        }))
    }

    fn sheet_index(&mut self, sheet: SheetId) -> Option<u32> {
        self.sheets
            .iter()
            .position(|(_, id)| *id == sheet)
            .map(|idx| (idx + 1) as u32)
    }

    fn sheet_named(&mut self, name: &str) -> Option<SheetId> {
        self.sheets
            .iter()
            .find(|(known, _)| sheet_name_eq(known, name))
            .map(|(_, id)| *id)
    }

    fn sheet_name(&mut self, sheet: SheetId) -> Option<String> {
        self.sheets
            .iter()
            .find(|(_, id)| *id == sheet)
            .map(|(name, _)| name.clone())
    }

    fn workbook_name(&mut self) -> Option<String> {
        self.workbook_name.clone()
    }

    fn sheet_count(&mut self) -> Option<u32> {
        Some(self.sheets.len() as u32)
    }

    fn last_used_row(&mut self, sheet: SheetId) -> Option<u32> {
        Some(self.max_row_by_sheet.get(&sheet).copied().unwrap_or(0))
    }

    fn workbook_facts(&mut self) -> Option<Arc<dyn WorkbookFacts>> {
        None
    }
}

struct SimpleWeekState(Option<Option<u8>>);

impl Default for SimpleWeekState {
    fn default() -> Self {
        Self(Some(None))
    }
}

impl WeekState for SimpleWeekState {
    fn week_start(&self) -> Option<Option<u8>> {
        self.0
    }

    fn set_week_start(&mut self, start: Option<Option<u8>>) {
        self.0 = start;
    }
}

struct ConstRandom(f64);

impl RandomSource for ConstRandom {
    fn next_unit(&mut self) -> f64 {
        self.0
    }
}

// ---------------------------------------------------------------------------
// Case evaluation
// ---------------------------------------------------------------------------

enum CaseOutcome {
    Value(WireVal),
    CompileFault(WireVal),
    EvalFault(WireVal),
}

impl CaseOutcome {
    fn into_wire(self) -> WireVal {
        match self {
            CaseOutcome::Value(v) | CaseOutcome::CompileFault(v) | CaseOutcome::EvalFault(v) => v,
        }
    }
}

fn ensure_sheet(
    sheets: &mut Vec<(String, SheetId)>,
    ids: &mut IdAllocator<SheetId>,
    name: &str,
) -> Result<SheetId, String> {
    if let Some((_, id)) = sheets.iter().find(|(known, _)| sheet_name_eq(known, name)) {
        return Ok(*id);
    }
    let id = ids
        .issue()
        .map_err(|e| format!("allocate SheetId for {name:?}: {e:?}"))?;
    sheets.push((name.to_owned(), id));
    Ok(id)
}

fn evaluate_case(
    case: &EvalFmlCase,
    amd_mode: &NumericMode,
    intel_mode: &NumericMode,
    scratch: &mut EvalScratch,
) -> Result<CaseOutcome, String> {
    let form = parse_formula_form(case.form.as_deref())?;
    let notation = parse_notation(case.notation.as_deref())?;
    let processor = parse_processor(case.processor.as_deref())?;
    let numeric = match processor {
        Processor::Amd => amd_mode,
        Processor::Intel => intel_mode,
        _ => amd_mode,
    };

    let anchor_sheet_name = case
        .anchor
        .as_ref()
        .map(|a| a.sheet.as_str())
        .unwrap_or("Sheet1");
    let anchor_row = case.anchor.as_ref().map(|a| a.row).unwrap_or(1);
    let anchor_col = case.anchor.as_ref().map(|a| a.col).unwrap_or(1);

    let mut ids: IdAllocator<SheetId> = IdAllocator::new();
    let mut sheets: Vec<(String, SheetId)> = Vec::new();
    match &case.sheets {
        Some(list) if !list.is_empty() => {
            for s in list {
                ensure_sheet(&mut sheets, &mut ids, s)?;
            }
        }
        _ => {
            ensure_sheet(&mut sheets, &mut ids, anchor_sheet_name)?;
        }
    }
    let anchor_sheet = ensure_sheet(&mut sheets, &mut ids, anchor_sheet_name)?;
    let anchor_cell = CellKey::new(anchor_sheet, anchor_row, anchor_col)
        .map_err(|e| format!("invalid anchor ({anchor_sheet_name}, {anchor_row}, {anchor_col}): {e:?}"))?;
    let anchor = FormulaAnchor::new(anchor_cell);

    let mut values: BTreeMap<CellKey, CalcValue> = BTreeMap::new();
    let mut cell_formulas: BTreeMap<CellKey, String> = BTreeMap::new();
    let mut max_row_by_sheet: BTreeMap<SheetId, u32> = BTreeMap::new();
    let mut note_row = |sheet: SheetId, row: u32| {
        max_row_by_sheet
            .entry(sheet)
            .and_modify(|m| *m = (*m).max(row))
            .or_insert(row);
    };

    for cell in &case.cells {
        let sname = cell.sheet.as_deref().unwrap_or(anchor_sheet_name);
        let sid = ensure_sheet(&mut sheets, &mut ids, sname)?;
        let key = CellKey::new(sid, cell.row, cell.col)
            .map_err(|e| format!("invalid cell ({sname}, {}, {}): {e:?}", cell.row, cell.col))?;
        if let Some(ref val_in) = cell.value {
            if matches!(val_in, WireValInput::Empty {}) {
                values.remove(&key);
            } else {
                let cv = decode_wire_val(val_in)?;
                values.insert(key, cv);
                note_row(sid, cell.row);
            }
        }
        if let Some(ref fml) = cell.formula {
            cell_formulas.insert(key, fml.clone());
            note_row(sid, cell.row);
        }
    }

    let mut names: BTreeMap<(Option<SheetId>, String), String> = BTreeMap::new();
    for entry in &case.names {
        let scope_id = match entry.scope.as_deref() {
            Some(sname) => Some(ensure_sheet(&mut sheets, &mut ids, sname)?),
            None => None,
        };
        names.insert(
            (scope_id, fold_defined_name(&entry.name)),
            entry.formula.clone(),
        );
    }

    let mut tables: Vec<TableInfo> = Vec::with_capacity(case.tables.len());
    for tbl in &case.tables {
        let sname = tbl.sheet.as_deref().unwrap_or(anchor_sheet_name);
        let sid = ensure_sheet(&mut sheets, &mut ids, sname)?;
        let first = CellKey::new(sid, tbl.first_row, tbl.first_col).map_err(|e| {
            format!(
                "invalid table {} first cell ({sname}, {}, {}): {e:?}",
                tbl.name, tbl.first_row, tbl.first_col
            )
        })?;
        let last = CellKey::new(sid, tbl.last_row, tbl.last_col).map_err(|e| {
            format!(
                "invalid table {} last cell ({sname}, {}, {}): {e:?}",
                tbl.name, tbl.last_row, tbl.last_col
            )
        })?;
        let area = GridArea::new(first, last)
            .map_err(|e| format!("invalid table {} area: {e:?}", tbl.name))?;
        note_row(sid, tbl.last_row);
        tables.push(TableInfo {
            name: tbl.name.clone(),
            sheet: sid,
            area,
            header_rows: u32::from(tbl.headers),
            totals_rows: u32::from(tbl.totals),
            columns: tbl.columns.clone(),
        });
    }

    let mut spills: BTreeMap<CellKey, GridArea> = BTreeMap::new();
    for sp in &case.spills {
        let sname = sp.sheet.as_deref().unwrap_or(anchor_sheet_name);
        let sid = ensure_sheet(&mut sheets, &mut ids, sname)?;
        let first = CellKey::new(sid, sp.row, sp.col)
            .map_err(|e| format!("invalid spill origin ({sname}, {}, {}): {e:?}", sp.row, sp.col))?;
        let last = CellKey::new(sid, sp.last_row, sp.last_col).map_err(|e| {
            format!(
                "invalid spill end ({sname}, {}, {}): {e:?}",
                sp.last_row, sp.last_col
            )
        })?;
        let area = GridArea::new(first, last)
            .map_err(|e| format!("invalid spill area: {e:?}"))?;
        note_row(sid, sp.last_row);
        spills.insert(first, area);
    }

    let catalog = EvalCatalog {
        sheets: sheets.clone(),
        names,
        tables,
        workbook_name: case.workbook_name.clone(),
        cell_formulas: cell_formulas.clone(),
        form,
    };

    let tree = parse_formula(&case.formula);
    let mut cache = PlanCache::new();
    let plan = if case.loaded {
        compile_loaded_with(&tree, notation, anchor, &catalog, &mut cache, form)
    } else {
        compile_with(&tree, notation, anchor, &catalog, &mut cache, form)
    };
    let plan = match plan {
        Ok(p) => p,
        Err(err) => return Ok(CaseOutcome::CompileFault(WireVal::fault(format_compile_error(&err)))),
    };

    let instance = instantiate(&plan, anchor);

    let now = match &case.clock_bits {
        Some(hex) => Some(f64::from_bits(parse_hex_u64(hex)?)),
        None => case.now,
    };
    let env = CalcEnvironment {
        date_system: if case.date1904 {
            DateSystem::System1904
        } else {
            DateSystem::System1900
        },
        compatibility_version: case.compat,
        excel_version: ExcelVersion::NEWEST,
        profile: None,
        now,
    };

    let mut reader = EvalReader { values, spills };
    let mut host = EvalHostFacts {
        anchor: anchor_cell,
        sheets,
        formulas: cell_formulas,
        max_row_by_sheet,
        workbook_name: case.workbook_name.clone(),
    };
    let mut week = SimpleWeekState::default();
    let mut rand_src = case.rand_value.map(ConstRandom);

    let mut ctx = FormulaEvaluationContext::new(
        numeric,
        &mut reader,
        Some(env),
        Some(&mut host),
        ReadRequest::DEPENDENCY,
    )
    .with_catalog(&catalog)
    .with_week_state(&mut week);
    if case.placed {
        ctx = ctx.placed_in_cell();
    }
    if case.reference_result {
        ctx = ctx.with_reference_result();
    }
    if case.lotus {
        ctx = ctx.with_lotus_evaluation();
    }
    if let Some(ref mut rng) = rand_src {
        ctx = ctx.with_random(rng);
    }

    match evaluate(EvalFrame::new(&instance, scratch), &mut ctx) {
        Ok(val) => Ok(CaseOutcome::Value(WireVal::from_calc_value(&val))),
        Err(fault) => Ok(CaseOutcome::EvalFault(WireVal::fault(format_eval_fault(
            &fault,
        )))),
    }
}

// ---------------------------------------------------------------------------
// Stream runner
// ---------------------------------------------------------------------------

fn open_output_sink(out_path: Option<&Path>) -> Result<JsonlSink, String> {
    match out_path {
        Some(p) => JsonlSink::open(Some(p)),
        None => JsonlSink::open(Some(Path::new("-"))),
    }
}

pub fn run(
    input_path: Option<&Path>,
    out_path: Option<&Path>,
    limit: Option<usize>,
    summary_json: Option<&Path>,
) -> Result<bool, String> {
    let start = Instant::now();
    // Ensure this deep-stack worker thread uses Excel's full call-depth budget.
    calc_fml::set_call_depth_limit(calc_fml::EXCEL_CALL_DEPTH);

    let amd_mode = Processor::Amd
        .numeric_mode()
        .map_err(|e| format!("Processor::Amd numeric_mode: {e}"))?;
    let intel_mode = Processor::Intel
        .numeric_mode()
        .map_err(|e| format!("Processor::Intel numeric_mode: {e}"))?;

    let reader: Box<dyn BufRead> = match input_path {
        Some(p) if p.as_os_str() != "-" => {
            let f = File::open(p).map_err(|e| format!("open {}: {e}", p.display()))?;
            Box::new(BufReader::new(f))
        }
        _ => Box::new(BufReader::new(io::stdin())),
    };

    let mut sink = open_output_sink(out_path)?;
    let mut scratch = EvalScratch::new();

    let mut total = 0usize;
    let mut values = 0usize;
    let mut compile_faults = 0usize;
    let mut eval_faults = 0usize;

    for (idx, line_res) in reader.lines().enumerate() {
        let line_no = idx + 1;
        let line = line_res.map_err(|e| format!("read line {line_no}: {e}"))?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let case: EvalFmlCase = serde_json::from_str(trimmed)
            .map_err(|e| format!("parse JSONL line {line_no}: {e}"))?;
        let id = case
            .id
            .clone()
            .unwrap_or_else(|| format!("case_{line_no:06}"));

        let outcome = evaluate_case(&case, &amd_mode, &intel_mode, &mut scratch)
            .map_err(|e| format!("case {id:?} (line {line_no}): {e}"))?;
        match &outcome {
            CaseOutcome::Value(_) => values += 1,
            CaseOutcome::CompileFault(_) => compile_faults += 1,
            CaseOutcome::EvalFault(_) => eval_faults += 1,
        }
        total += 1;

        let record = EvalFmlOutput {
            id,
            value: outcome.into_wire(),
        };
        sink.write_record(&record)?;

        if let Some(cap) = limit {
            if total >= cap {
                break;
            }
        }
    }

    sink.flush()?;

    let summary = EvalFmlSummary {
        mode: "eval-fml",
        total,
        values,
        compile_faults,
        eval_faults,
        elapsed_ms: start.elapsed().as_millis(),
    };
    write_summary_json(summary_json, &summary)?;

    Ok(true)
}
