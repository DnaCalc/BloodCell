//! Dataset 2: `crates/calc-func/tests/witnesses/*.json` (288 files, 41,030 rows).
//!
//! Faithfully ports `crates/calc-func/tests/witnesses/call.rs` (`InputCells`, `BulkSheet`,
//! `SHEET_S`/`SHEET_Q`, Value2 subnormal/`-0.0` flushing, DB-field error coercion, `week_start`,
//! `resolve_target`, `finalize_value`, `select_result`, `encode_result`), explicitly running
//! under `Processor::Amd.numeric_mode().unwrap()` so AMD Excel ground truth matches directly
//! without host CPU-vendor workarounds.

use crate::wire::{JsonlSink, WireRecord, WireVal, write_summary_json};
use calc_func::locale::{CalcEnvironment, DateSystem, LocaleId, format_profile};
use calc_func::value::{
    CalcArray, CalcValue, CellKey, CoreRef, GridArea, NumericMode, ReferenceLike, SheetId,
    WorksheetErrorCode,
};
use calc_func::{
    Availability, CellReader, EvalServices, FunctionCallScratch, FunctionCallTarget,
    FunctionFault, Notation, ParameterClass, PreparedArguments, Processor, SubtotalExclusions,
    Unreadable, WeekState, catalogue, invoke,
};
use calc_verdict::{
    WitnessInvocation, WitnessSet, decode_argument, encode_result, representable, select_result,
};
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::time::Instant;

struct Given<'a>(&'a [CalcValue]);

impl PreparedArguments for Given<'_> {
    fn count(&self) -> usize {
        self.0.len()
    }
    fn argument(&mut self, index: usize) -> CalcValue {
        self.0[index].clone()
    }
}

#[derive(Clone, Debug)]
enum WitnessInput {
    Value(CalcValue),
    Literal(CalcValue),
    Range(CalcArray),
}

#[derive(Clone, Debug)]
enum WitnessOutcome {
    Value(CalcValue),
    Fault(String),
}

impl WitnessOutcome {
    fn to_legacy_string(&self) -> String {
        match self {
            Self::Value(v) => encode_result(v).unwrap_or_else(|| "fault:ResultShape".to_owned()),
            Self::Fault(kind) => format!("fault:{kind}"),
        }
    }

    fn to_wire_val(&self) -> WireVal {
        match self {
            Self::Value(v) => WireVal::from_calc_value(v),
            Self::Fault(kind) => WireVal::fault(kind.clone()),
        }
    }
}

const SHEET_S: SheetId = SheetId::from_parts(1, 0);
const SHEET_Q: SheetId = SheetId::from_parts(3, 0);
const BULK_SHEETS: [&str; 3] = ["S", "A", "Q"];

struct InputCells {
    grid: BTreeMap<(u32, u32, u32), CalcValue>,
    visible_constants: bool,
    row_free: bool,
    bulk_layout: bool,
    has_range: bool,
    blank_past_arguments: bool,
}

impl CellReader for InputCells {
    fn reference_positions_known(&self) -> bool {
        self.row_free
    }

    fn reference_columns_known(&self) -> bool {
        self.bulk_layout
    }

    fn read_area(
        &mut self,
        area: GridArea,
        visit: &mut dyn FnMut(CellKey, &CalcValue) -> ControlFlow<()>,
    ) -> Result<(), Unreadable> {
        let sheet_num = if area.sheet() == SHEET_S {
            1u32
        } else if area.sheet() == SHEET_Q && self.has_range {
            3u32
        } else {
            return Err(Unreadable);
        };
        let empty = CalcValue::empty();
        let last_argument = self
            .grid
            .keys()
            .filter(|(sheet, row, _)| *sheet == 1 && *row == 1)
            .map(|(_, _, column)| *column)
            .max();
        for row in area.first().row()..=area.last().row() {
            for column in area.first().column()..=area.last().column() {
                let value = match self.grid.get(&(sheet_num, row, column)) {
                    Some(v) => v,
                    None if sheet_num == 3 => &empty,
                    None if self.blank_past_arguments
                        && sheet_num == 1
                        && row == 1
                        && last_argument.is_some_and(|last| column > last) =>
                    {
                        &empty
                    }
                    None => return Err(Unreadable),
                };
                if visit(
                    CellKey::new(area.sheet(), row, column).expect("bounded input cell"),
                    value,
                )
                .is_break()
                {
                    return Ok(());
                }
            }
        }
        Ok(())
    }

    fn subtotal_exclusions(&mut self, area: GridArea) -> Option<SubtotalExclusions> {
        if !self.visible_constants {
            return None;
        }
        if area.sheet() == SHEET_S {
            (area.first().row()..=area.last().row())
                .all(|r| {
                    (area.first().column()..=area.last().column())
                        .all(|c| self.grid.contains_key(&(1, r, c)))
                })
                .then(SubtotalExclusions::default)
        } else if area.sheet() == SHEET_Q && self.has_range {
            Some(SubtotalExclusions::default())
        } else {
            None
        }
    }
}

struct BulkSheet {
    errors: BTreeMap<u32, WorksheetErrorCode>,
}

impl BulkSheet {
    fn sheet(index: u32) -> SheetId {
        SheetId::from_parts(index, 0)
    }
    fn argument_cell(&self, cell: CellKey) -> bool {
        cell.sheet() == Self::sheet(1) && cell.row() == 1 && cell.column() >= 2
    }
}

impl calc_func::HostFacts for BulkSheet {
    fn pivot_data_cell(
        &mut self,
        _data_field: &str,
        _pivot_table: &[GridArea],
        _fields: &[(String, CalcValue)],
    ) -> calc_func::PivotLookup {
        calc_func::PivotLookup::NotModelled
    }
    fn is_external_sheet(&mut self, _sheet: SheetId) -> bool {
        false
    }
    fn caller(&mut self) -> Option<CellKey> {
        None
    }
    fn is_formula(&mut self, cell: CellKey) -> Option<bool> {
        self.argument_cell(cell)
            .then(|| self.errors.contains_key(&cell.column()))
    }
    fn formula_text(&mut self, cell: CellKey) -> Option<Option<String>> {
        self.argument_cell(cell).then(|| {
            self.errors
                .get(&cell.column())
                .map(|code| format!("={}", code.excel_spelling()))
        })
    }
    fn sheet_index(&mut self, sheet: SheetId) -> Option<u32> {
        (1..=3).find(|&i| Self::sheet(i) == sheet)
    }
    fn sheet_named(&mut self, name: &str) -> Option<SheetId> {
        BULK_SHEETS
            .iter()
            .position(|s| s.eq_ignore_ascii_case(name))
            .map(|i| Self::sheet(i as u32 + 1))
    }
    fn sheet_name(&mut self, sheet: SheetId) -> Option<String> {
        self.sheet_index(sheet)
            .map(|i| BULK_SHEETS[i as usize - 1].to_owned())
    }
    fn sheet_count(&mut self) -> Option<u32> {
        Some(3)
    }
    fn workbook_facts(&mut self) -> Option<std::sync::Arc<dyn calc_func::WorkbookFacts>> {
        None
    }
}

struct AttestedWeek(Option<Option<u8>>);

impl WeekState for AttestedWeek {
    fn week_start(&self) -> Option<Option<u8>> {
        self.0
    }
    fn set_week_start(&mut self, start: Option<Option<u8>>) {
        self.0 = start;
    }
}

fn attested_week(context: Option<&WitnessInvocation>) -> Option<AttestedWeek> {
    match context?.week_start.as_deref()? {
        "none" => Some(AttestedWeek(Some(None))),
        _ => None,
    }
}

fn build_environment(context: Option<&WitnessInvocation>) -> Result<CalcEnvironment, &'static str> {
    let mut env = CalcEnvironment::dates(DateSystem::System1900);
    let Some(context) = context else {
        return Ok(env);
    };
    env.compatibility_version = match context.compatibility_version.as_deref() {
        None => 1,
        Some(v) => v.parse().map_err(|_| "WitnessCompatibilityVersion")?,
    };
    env.date_system = match context.date_system.as_deref() {
        None | Some("1900") => DateSystem::System1900,
        Some("1904") => DateSystem::System1904,
        Some(_) => return Err("WitnessDateSystem"),
    };
    if let Some(tag) = &context.locale {
        if let Some(locale) = LocaleId::from_bcp47_language_tag(tag).filter(|id| {
            id.stable_name()
                .eq_ignore_ascii_case(&tag.replace('_', "-"))
        }) {
            let mut profile = format_profile(locale);
            if context.decimal_separator.is_some() || context.thousands_separator.is_some() {
                profile = profile
                    .with_separators(
                        context
                            .decimal_separator
                            .as_deref()
                            .unwrap_or(profile.decimal_separator),
                        context
                            .thousands_separator
                            .as_deref()
                            .unwrap_or(profile.thousands_separator),
                    )
                    .ok_or("WitnessLocale")?;
            }
            env.profile = Some(profile);
        } else {
            return Err("WitnessLocale");
        }
    }
    env.now = context
        .clock_serial()
        .map_err(|f| f.strip_prefix("fault:").unwrap_or(f))?;
    Ok(env)
}

fn dereference(value: CalcValue, inputs: &InputCells) -> Option<CalcValue> {
    let CoreRef::Reference(reference) = value.core_ref() else {
        return Some(value);
    };
    let [area] = reference.areas() else {
        return None;
    };
    let sheet_num = if area.sheet() == SHEET_S {
        1u32
    } else if area.sheet() == SHEET_Q && inputs.has_range {
        3u32
    } else {
        return None;
    };
    let mut rows = Vec::new();
    for r in area.first().row()..=area.last().row() {
        let mut row = Vec::new();
        for c in area.first().column()..=area.last().column() {
            let cell = match inputs.grid.get(&(sheet_num, r, c)) {
                Some(v) => v.clone(),
                None if sheet_num == 3 => CalcValue::empty(),
                None => return None,
            };
            row.push(cell);
        }
        rows.push(row);
    }
    if rows.len() == 1 && rows[0].len() == 1 {
        return rows.pop()?.pop();
    }
    CalcArray::from_rows(rows).map(CalcValue::array)
}

fn flush_value2_array(array: &CalcArray) -> Option<CalcArray> {
    let shape = array.shape();
    let mut changed = false;
    let mut rows = Vec::with_capacity(shape.rows);
    for r in 0..shape.rows {
        let mut row = Vec::with_capacity(shape.cols);
        for c in 0..shape.cols {
            let mut cell = array.get(r, c).unwrap().clone();
            if let Some(number) = cell.as_number()
                && (number.is_subnormal() || (number == 0.0 && number.is_sign_negative()))
            {
                cell = CalcValue::number(0.0);
                changed = true;
            }
            row.push(cell);
        }
        rows.push(row);
    }
    changed.then(|| CalcArray::from_rows(rows).expect("same shape"))
}

fn value2_written(context: Option<&WitnessInvocation>) -> bool {
    context.is_none_or(|c| {
        matches!(
            c.input_transport.as_deref(),
            None | Some("cell_value2_bulk" | "cell_value2")
        )
    })
}

fn flush_value2(value: &mut CalcValue) {
    match value.core_ref() {
        CoreRef::Number(number)
            if number.is_subnormal() || (number == 0.0 && number.is_sign_negative()) =>
        {
            *value = CalcValue::number(0.0);
        }
        CoreRef::Array(array) => {
            if let Some(flushed) = flush_value2_array(array) {
                *value = CalcValue::array(flushed);
            }
        }
        _ => {}
    }
}

fn resolve_target(
    function: &str,
    context: Option<&WitnessInvocation>,
) -> Result<FunctionCallTarget<'static>, WitnessOutcome> {
    let addins_open = context.and_then(|c| c.addins_open.as_deref()).map(|list| {
        list.split(',')
            .filter(|f| !f.is_empty())
            .collect::<Vec<_>>()
    });
    let library_open = |library: &str| {
        addins_open
            .as_ref()
            .map(|open| open.iter().any(|f| f.eq_ignore_ascii_case(library)))
    };
    let resolved = catalogue()
        .resolve_surface(Notation::Call, function)
        .ok()
        .or_else(|| {
            let (library, export) = catalogue().addin_surface(function).or_else(|| {
                catalogue()
                    .addin_library_of_export(function)
                    .map(|library| (library, function))
            })?;
            (library_open(library) == Some(true))
                .then(|| catalogue().resolve_addin(library, export))
                .flatten()
        });
    if let Some(target) = resolved {
        return Ok(target);
    }
    if catalogue().is_unloaded_addin_export(function) {
        return Err(WitnessOutcome::Value(CalcValue::error(
            WorksheetErrorCode::Name,
        )));
    }
    if catalogue()
        .addin_surface(function)
        .is_some_and(|(library, _)| library_open(library) == Some(false))
    {
        return Err(WitnessOutcome::Value(CalcValue::error(
            WorksheetErrorCode::Name,
        )));
    }
    if catalogue().entries().any(|entry| {
        entry.notation() == Notation::Call
            && entry.availability() == Availability::AbsentOnWindows
            && entry.spelling().eq_ignore_ascii_case(function)
    }) {
        return Err(WitnessOutcome::Value(CalcValue::error(
            WorksheetErrorCode::Name,
        )));
    }
    Err(WitnessOutcome::Fault("NotCatalogued".to_owned()))
}

fn fault_to_outcome(fault: FunctionFault, has_reference: bool, spelling: &str) -> WitnessOutcome {
    match fault {
        FunctionFault::NotImplemented {
            argument: Some(0), ..
        } if has_reference && spelling == "OFFSET" => {
            WitnessOutcome::Fault("WitnessReferencePosition".to_owned())
        }
        FunctionFault::NotImplemented {
            argument: Some(1), ..
        } if has_reference && spelling == "CELL" => {
            WitnessOutcome::Fault("WitnessReferencePosition".to_owned())
        }
        fault => {
            let text = format!("{fault:?}");
            let end = text.find([' ', '{', '(']).unwrap_or(text.len());
            WitnessOutcome::Fault(text[..end].to_owned())
        }
    }
}

fn finalize_value(
    value: CalcValue,
    cells: Option<&InputCells>,
    index: Option<(usize, usize)>,
) -> WitnessOutcome {
    let deref = match cells {
        Some(c) => dereference(value, c),
        None => (!matches!(value.core_ref(), CoreRef::Reference(_))).then_some(value),
    };
    deref
        .and_then(|v| select_result(&v, index))
        .map(|v| {
            if v.is_empty() {
                CalcValue::number(0.0)
            } else {
                v
            }
        })
        .filter(representable)
        .map_or_else(
            || WitnessOutcome::Fault("ResultShape".to_owned()),
            WitnessOutcome::Value,
        )
}

fn invoke_witness_row(
    function: &str,
    args: &[Value],
    index: Option<(usize, usize)>,
    context: Option<&WitnessInvocation>,
    mode: &NumericMode,
    scratch: &mut FunctionCallScratch,
) -> WitnessOutcome {
    let target = match resolve_target(function, context) {
        Ok(t) => t,
        Err(early) => return early,
    };
    let mut inputs = Vec::with_capacity(args.len());
    for (i, a) in args.iter().enumerate() {
        if let Some(node) = a
            .get("literal")
            .filter(|_| a.as_object().is_some_and(|o| o.len() == 1))
        {
            let Ok(decoded) = decode_argument(node, &format!("args[{i}]")) else {
                return WitnessOutcome::Fault("Unreadable".to_owned());
            };
            inputs.push(if decoded.as_array().is_some() {
                WitnessInput::Value(decoded)
            } else {
                WitnessInput::Literal(decoded)
            });
        } else if let Some(rng_node) = a.get("range") {
            let Ok(decoded) = decode_argument(rng_node, &format!("args[{i}]")) else {
                return WitnessOutcome::Fault("Unreadable".to_owned());
            };
            let Some(arr) = decoded.as_array() else {
                return WitnessOutcome::Fault("Unreadable".to_owned());
            };
            inputs.push(WitnessInput::Range(arr.clone()));
        } else {
            let Ok(decoded) = decode_argument(a, &format!("args[{i}]")) else {
                return WitnessOutcome::Fault("Unreadable".to_owned());
            };
            inputs.push(WitnessInput::Value(decoded));
        }
    }

    let env = match build_environment(context) {
        Ok(e) => e,
        Err(fault) => return WitnessOutcome::Fault(fault.to_owned()),
    };

    let value2_transport = value2_written(context);
    let mut values = Vec::with_capacity(inputs.len());
    let mut is_range = Vec::with_capacity(inputs.len());
    let mut is_literal = Vec::with_capacity(inputs.len());
    for item in &inputs {
        match item {
            WitnessInput::Value(v) => {
                let mut v = v.clone();
                if value2_transport {
                    flush_value2(&mut v);
                }
                values.push(v);
                is_range.push(false);
                is_literal.push(false);
            }
            WitnessInput::Literal(v) => {
                values.push(v.clone());
                is_range.push(false);
                is_literal.push(true);
            }
            WitnessInput::Range(arr) => {
                let mut v = CalcValue::array(arr.clone());
                if value2_transport {
                    flush_value2(&mut v);
                }
                values.push(v);
                is_range.push(true);
                is_literal.push(false);
            }
        }
    }

    let cell_transport = context
        .is_some_and(|c| c.input_transport.as_deref() == Some("cell_value2_bulk"))
        && is_range
            .iter()
            .zip(values.iter())
            .all(|(&rng, v)| !rng && !matches!(v.core_ref(), CoreRef::Array(_)));

    let mut prepared = values.clone();
    let mut grid = BTreeMap::new();
    let mut range_column = 1u32;
    let mut has_reference = false;
    let mut has_range = false;

    for (position, &rng) in is_range.iter().enumerate() {
        if !rng {
            continue;
        }
        let Some(array) = values[position].as_array() else {
            return WitnessOutcome::Fault("Unreadable".to_owned());
        };
        let shape = array.shape();
        for r in 0..shape.rows {
            for c in 0..shape.cols {
                grid.insert(
                    (3, r as u32 + 1, range_column + c as u32),
                    array.get(r, c).unwrap().clone(),
                );
            }
        }
        let first = CellKey::new(SHEET_Q, 1, range_column).unwrap();
        let last = CellKey::new(
            SHEET_Q,
            shape.rows as u32,
            range_column + shape.cols as u32 - 1,
        )
        .unwrap();
        prepared[position] =
            CalcValue::reference(ReferenceLike::area(GridArea::new(first, last).unwrap()));
        range_column += shape.cols as u32;
        has_reference = true;
        has_range = true;
    }

    let bulk_layout = cell_transport
        && !has_range
        && context.is_some_and(|c| c.cell_layout.as_deref() == Some("touchstone/1-bulk"));
    let first_column = if bulk_layout { 2 } else { 1 };
    let mut bulk_sheet = BulkSheet {
        errors: BTreeMap::new(),
    };
    if cell_transport {
        for (position, value) in values.iter().enumerate() {
            if is_literal[position] {
                continue;
            }
            grid.insert((1, 1, position as u32 + first_column), value.clone());
            if let CoreRef::Error(code) = value.core_ref() {
                bulk_sheet
                    .errors
                    .insert(position as u32 + first_column, code);
            }
        }
        for (position, argument) in prepared.iter_mut().enumerate() {
            if !argument.is_missing()
                && !is_literal[position]
                && matches!(
                    target.parameter_class(position),
                    Some(ParameterClass::Reference | ParameterClass::ValueOrReference)
                )
            {
                has_reference = true;
                *argument = CalcValue::reference(ReferenceLike::area(GridArea::cell(
                    CellKey::new(SHEET_S, 1, position as u32 + first_column)
                        .expect("argument fits the grid"),
                )));
            }
        }
    }

    let mixed_bulk_scalar_cells = !cell_transport
        && (has_range
            || values
                .iter()
                .any(|v| matches!(v.core_ref(), CoreRef::Array(_))))
        && context.is_some_and(|c| {
            c.input_transport.as_deref() == Some("cell_value2_bulk")
                && c.cell_layout.as_deref() == Some("touchstone/1-bulk")
        });

    if cell_transport || mixed_bulk_scalar_cells {
        for (position, argument) in prepared.iter_mut().enumerate() {
            if target.id().is_database_field(position)
                && !is_range[position]
                && !is_literal[position]
                && matches!(values[position].core_ref(), CoreRef::Error(_))
            {
                *argument = CalcValue::error(WorksheetErrorCode::Value);
            }
        }
    }
    if mixed_bulk_scalar_cells {
        for (position, argument) in prepared.iter_mut().enumerate() {
            if !is_range[position]
                && !is_literal[position]
                && !values[position].is_missing()
                && !matches!(values[position].core_ref(), CoreRef::Array(_))
                && matches!(
                    target.parameter_class(position),
                    Some(ParameterClass::Reference | ParameterClass::ValueOrReference)
                )
            {
                let column = position as u32 + 1;
                grid.insert((1, 1, column), values[position].clone());
                let cell = CellKey::new(SHEET_S, 1, column).expect("argument fits the grid");
                *argument = CalcValue::reference(ReferenceLike::area(GridArea::cell(cell)));
                has_reference = true;
            }
        }
    }

    if has_reference
        && !has_range
        && (target.spelling() == "ROW" || (target.spelling() == "COLUMN" && !bulk_layout))
    {
        return WitnessOutcome::Fault("WitnessReferencePosition".to_owned());
    }

    let visible_constants = context
        .is_some_and(|c| c.input_sheet_state.as_deref() == Some("visible-constant-inputs"))
        || has_range;
    let row_free = bulk_layout
        && matches!(
            target.spelling(),
            "SHEET" | "ISFORMULA" | "FORMULATEXT" | "COLUMN"
        );
    let blank_past_arguments = bulk_layout || mixed_bulk_scalar_cells;
    let mut cells = InputCells {
        grid,
        visible_constants,
        row_free,
        bulk_layout,
        has_range,
        blank_past_arguments,
    };

    let separators = context.and_then(|c| {
        c.decimal_separator
            .as_deref()
            .zip(c.thousands_separator.as_deref())
    });
    let mut services = if has_reference {
        EvalServices::with_cells(mode, &mut cells).with_environment(&env)
    } else {
        EvalServices::new(mode).with_environment(&env)
    };
    if let Some((decimal, group)) = separators {
        services = services.with_number_separators(decimal, group);
    }
    if row_free {
        services = services.with_host(&mut bulk_sheet);
    }
    let mut week = attested_week(context);
    if let Some(week) = week.as_mut() {
        services = services.with_week_state(week);
    }
    let result = invoke(target, &mut Given(&prepared), &mut services, scratch);
    drop(services);
    match result {
        Err(fault) => fault_to_outcome(fault, has_reference, target.spelling()),
        Ok(value) => finalize_value(value, Some(&cells), index),
    }
}

#[derive(Debug, Serialize)]
pub struct WitnessSummary {
    pub suite: &'static str,
    pub processor: &'static str,
    pub files_evaluated: usize,
    pub total: usize,
    pub excel_matched: usize,
    pub pinned_diff: usize,
    pub rust_pinned_matched: usize,
    pub unexpected_fail: usize,
    pub pinned_diff_by_function: BTreeMap<String, usize>,
    pub sample_failures: Vec<String>,
    pub elapsed_ms: u128,
}

pub fn run(
    dnacalc_root: &Path,
    file_filter: Option<&str>,
    limit: Option<usize>,
    emit_jsonl: Option<&Path>,
    summary_json: Option<&Path>,
) -> Result<bool, String> {
    let started = Instant::now();
    let dir = dnacalc_root.join("crates/calc-func/tests/witnesses");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .map_err(|e| format!("read_dir {}: {e}", dir.display()))?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && p.extension().is_some_and(|ext| ext == "json"))
        .collect();
    files.sort();

    if let Some(filter) = file_filter {
        let want = filter.strip_suffix(".json").unwrap_or(filter);
        files.retain(|p| {
            p.file_stem()
                .and_then(|s| s.to_str())
                .is_some_and(|stem| stem.eq_ignore_ascii_case(want))
        });
        if files.is_empty() {
            return Err(format!("witnesses: no file matching {filter:?} in {}", dir.display()));
        }
    }

    let mode: NumericMode = Processor::Amd
        .numeric_mode()
        .map_err(|e| format!("Processor::Amd numeric_mode: {e}"))?;
    let mut scratch = FunctionCallScratch::new();
    let mut sink = JsonlSink::open(emit_jsonl)?;

    let mut files_evaluated = 0usize;
    let mut total = 0usize;
    let mut excel_matched = 0usize;
    let mut pinned_diff = 0usize;
    let mut unexpected_fail = 0usize;
    let mut pinned_diff_by_function: BTreeMap<String, usize> = BTreeMap::new();
    let mut sample_failures: Vec<String> = Vec::new();

    'outer: for path in &files {
        let bytes =
            std::fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
        let set = WitnessSet::decode(&bytes)
            .map_err(|e| format!("decode {}: {e}", path.display()))?;
        let expected_stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        if expected_stem != set.function {
            return Err(format!(
                "{}: filename stem {:?} != set.function {:?}",
                path.display(),
                expected_stem,
                set.function
            ));
        }

        let reading_map: HashMap<&str, Option<&WitnessInvocation>> = set
            .readings
            .iter()
            .map(|r| (r.id.as_str(), r.invocation.as_ref()))
            .collect();

        files_evaluated += 1;

        for row in &set.witnesses {
            if let Some(lim) = limit {
                if total >= lim {
                    break 'outer;
                }
            }
            total += 1;

            let context = reading_map.get(row.reading.as_str()).copied().flatten();
            let outcome = invoke_witness_row(
                &set.function,
                &row.args,
                row.result_index,
                context,
                &mode,
                &mut scratch,
            );
            let actual_str = outcome.to_legacy_string();
            let actual_wire = outcome.to_wire_val();
            let expected_wire = WireVal::from_witness_str(&row.expected);

            let (status, detail) = if actual_str == row.expected {
                excel_matched += 1;
                ("pass", String::new())
            } else if let Some(pinned) = row.calc_func.as_deref() {
                if actual_str == pinned {
                    pinned_diff += 1;
                    *pinned_diff_by_function
                        .entry(set.function.clone())
                        .or_insert(0) += 1;
                    (
                        "pinned_diff",
                        format!("pinned calc_func={pinned}, excel_expected={}", row.expected),
                    )
                } else {
                    unexpected_fail += 1;
                    let d = format!(
                        "{} {}: excel={}, pinned={}, got={}",
                        set.function, row.id, row.expected, pinned, actual_str
                    );
                    if sample_failures.len() < 40 {
                        sample_failures.push(d.clone());
                    }
                    ("fail", d)
                }
            } else {
                unexpected_fail += 1;
                let d = format!(
                    "{} {}: excel={}, got={}",
                    set.function, row.id, row.expected, actual_str
                );
                if sample_failures.len() < 40 {
                    sample_failures.push(d.clone());
                }
                ("fail", d)
            };

            sink.write_record(&WireRecord {
                id: format!("{}:{}", set.function, row.id),
                suite: "witnesses".to_owned(),
                expected: expected_wire,
                actual: actual_wire,
                status,
                detail,
                trace: None,
            })?;
        }
    }

    sink.flush()?;

    let rust_pinned_matched = excel_matched + pinned_diff;
    let summary = WitnessSummary {
        suite: "witnesses",
        processor: "Amd",
        files_evaluated,
        total,
        excel_matched,
        pinned_diff,
        rust_pinned_matched,
        unexpected_fail,
        pinned_diff_by_function: pinned_diff_by_function.clone(),
        sample_failures,
        elapsed_ms: started.elapsed().as_millis(),
    };
    write_summary_json(summary_json, &summary)?;

    let to_stderr = emit_jsonl.is_some_and(|p| p.as_os_str() == "-");
    let msg = format!(
        "witnesses (Processor::Amd, {files_evaluated} files): excel_matched={excel_matched}/{total} pinned_diff={pinned_diff} rust_pinned_matched={rust_pinned_matched}/{total} unexpected_fail={unexpected_fail} (pinned_by_fn={pinned_diff_by_function:?}) [{:.1} ms]",
        started.elapsed().as_secs_f64() * 1000.0
    );
    if to_stderr {
        eprintln!("{msg}");
    } else {
        println!("{msg}");
    }

    Ok(unexpected_fail == 0)
}
