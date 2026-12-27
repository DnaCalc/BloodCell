//! Datasets 3, 4, 5: `.capture.json` corpora (`calc-func`, `calc-fml`, `calc-engine`).
//!
//! Runs under `Processor::Amd` (`NumericMode::Model(ProcessorModel::Amd)`) with:
//! - Whole-workbook captures (54 files) opened directly from `fixtures/<case>/oracle.xlsx`
//! - Per-section captures (41 files across 5 workbooks) grouped by
//!   `(fixture_path, locale, clock, file, application)` so each workbook is opened and
//!   recalculated ONCE per environment group
//! - `fn4_questions` (5 files, 11,943 formulas, no `.xlsx` on disk): builds a synthetic
//!   `HostSession` from `capture.sheets` + `capture.formulas` (`J20` as `FormulaForm::Dynamic`,
//!   `D1:D12` as `FormulaForm::Legacy`), evaluates all self-contained sheets via `calc_verdict::judge`,
//!   and explicitly reports sheets referencing missing `A1`/`B1`/`A1:A4`/`B1:B4` constants as
//!   `missing_fixture` (never silently dropping rows or fabricating inputs).

use crate::batch::parse_a1;
use crate::wire::{JsonlSink, WireRecord, WireVal, write_summary_json};
use calc_engine::ObservedEvaluation;
use calc_fml::ExecutedCall;
use calc_func::Processor;
use calc_host::value::{ArrayShape, CalcArray, CalcValue, CellKey, GridArea, NumericMode, SheetId};
use calc_host::{
    CalcMode, CalculationDomain, CellRun, DomainProgress, FormulaForm, HostOptions, HostProgress,
    HostState, LoadRepair, MemorySource, NotModeled, OpenPolicy, PackageRead, ProjectedValue,
    ProjectionRequest, ReadObserver, RecalcContext, SavePolicy, SheetChange, SkinIntent,
    UnloadedCell, WorkBudget, WorkbookCommand, blank_package, project,
};
use calc_verdict::{
    CalculationContext, CaptureRecord, CellAddress, CellResult, Evaluation, FormulaKind,
    InstrumentRecord, InstrumentedEvaluation, Observation, Provenance, ResultSet, RunIdentity,
    Verdict, VerdictPolicy, judge,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureCrate {
    Func,
    Fml,
    Engine,
    All,
}

impl CaptureCrate {
    pub fn crate_dirs(self) -> &'static [&'static str] {
        match self {
            CaptureCrate::Func => &["calc-func"],
            CaptureCrate::Fml => &["calc-fml"],
            CaptureCrate::Engine => &["calc-engine"],
            CaptureCrate::All => &["calc-func", "calc-fml", "calc-engine"],
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            CaptureCrate::Func => "func",
            CaptureCrate::Fml => "fml",
            CaptureCrate::Engine => "engine",
            CaptureCrate::All => "all",
        }
    }
}

#[derive(Clone, Debug)]
pub enum CaptureTopology {
    WholeWorkbook { fixture: PathBuf },
    Section { fixture: PathBuf },
    SyntheticFn4,
}

#[derive(Clone, Debug)]
pub struct DiscoveredCapture {
    pub crate_name: String,
    pub rel_path: String,
    pub capture_path: PathBuf,
    pub topology: CaptureTopology,
}

pub fn discover_captures(
    dnacalc_root: &Path,
    crate_sel: CaptureCrate,
    filter: Option<&str>,
) -> Result<Vec<DiscoveredCapture>, String> {
    let mut out = Vec::new();
    for &crate_name in crate_sel.crate_dirs() {
        let captures_root = dnacalc_root.join("crates").join(crate_name).join("tests/captures");
        let fixtures_root = dnacalc_root.join("crates").join(crate_name).join("tests/fixtures");
        if !captures_root.is_dir() {
            continue;
        }
        let mut files = Vec::new();
        collect_capture_files(&captures_root, &mut files)?;
        files.sort();
        for capture_path in files {
            let rel = capture_path
                .strip_prefix(&captures_root)
                .map_err(|e| format!("strip_prefix: {e}"))?;
            let rel_str = rel.to_string_lossy().replace('\\', "/");
            if let Some(f) = filter {
                if !rel_str.contains(f) {
                    continue;
                }
            }
            let topology = classify_capture(&captures_root, &fixtures_root, &capture_path)?;
            out.push(DiscoveredCapture {
                crate_name: crate_name.to_owned(),
                rel_path: rel_str,
                capture_path,
                topology,
            });
        }
    }
    Ok(out)
}

pub fn classify_capture_path(
    dnacalc_root: &Path,
    capture_path: &Path,
) -> Result<(String, String, CaptureTopology), String> {
    let abs = std::fs::canonicalize(capture_path).unwrap_or_else(|_| capture_path.to_path_buf());
    for crate_name in ["calc-func", "calc-fml", "calc-engine", "calc-host"] {
        let captures_root = dnacalc_root.join("crates").join(crate_name).join("tests/captures");
        let fixtures_root = dnacalc_root.join("crates").join(crate_name).join("tests/fixtures");
        let abs_root =
            std::fs::canonicalize(&captures_root).unwrap_or_else(|_| captures_root.clone());
        if let Ok(rel) = abs.strip_prefix(&abs_root) {
            let rel_str = rel.to_string_lossy().replace('\\', "/");
            let topology = classify_capture(&abs_root, &fixtures_root, &abs)?;
            return Ok((crate_name.to_owned(), rel_str, topology));
        }
    }
    Err(format!(
        "capture {} is not inside {}/crates/{{calc-func,calc-fml,calc-engine}}/tests/captures/",
        capture_path.display(),
        dnacalc_root.display()
    ))
}

fn classify_capture(
    captures_root: &Path,
    fixtures_root: &Path,
    capture_path: &Path,
) -> Result<CaptureTopology, String> {
    let rel = capture_path
        .strip_prefix(captures_root)
        .map_err(|e| format!("strip_prefix: {e}"))?;
    let parts: Vec<String> = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    let case_dir = parts
        .first()
        .ok_or_else(|| format!("empty relative capture path {}", capture_path.display()))?;
    let fixture = fixtures_root.join(case_dir).join("oracle.xlsx");

    if parts.len() == 2 && parts[1] == "oracle.capture.json" && fixture.is_file() {
        Ok(CaptureTopology::WholeWorkbook { fixture })
    } else if parts.len() == 3 && parts[1] == "sections" && fixture.is_file() {
        Ok(CaptureTopology::Section { fixture })
    } else if case_dir == "fn4_questions" {
        Ok(CaptureTopology::SyntheticFn4)
    } else if fixture.is_file() {
        Ok(CaptureTopology::WholeWorkbook { fixture })
    } else {
        Err(format!(
            "no fixture oracle.xlsx found for capture {} (checked {})",
            capture_path.display(),
            fixture.display()
        ))
    }
}

fn collect_capture_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    for entry in
        std::fs::read_dir(dir).map_err(|e| format!("read_dir {}: {e}", dir.display()))?
    {
        let entry = entry.map_err(|e| format!("read_dir entry: {e}"))?;
        let path = entry.path();
        if path.is_dir() {
            collect_capture_files(&path, out)?;
        } else if path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.ends_with(".capture.json"))
        {
            out.push(path);
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Capture environment extraction (exact compare.rs parity)
// ---------------------------------------------------------------------------

pub fn capture_setting<'c>(capture: &'c CaptureRecord, name: &str) -> Option<&'c str> {
    capture
        .environment
        .as_ref()?
        .settings
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.as_str())
}

pub fn capture_locale_settings(capture: &CaptureRecord) -> Option<[&str; 3]> {
    Some([
        capture_setting(capture, "user_culture")?,
        capture_setting(capture, "decimal_separator")?,
        capture_setting(capture, "thousands_separator")?,
    ])
}

pub fn capture_locale(capture: &CaptureRecord) -> Option<calc_host::FormatProfile> {
    if let Some([culture, decimal, thousands]) = capture_locale_settings(capture) {
        return calc_host::FormatProfile::for_culture(culture)?
            .with_separators(decimal, thousands);
    }
    let env = capture.environment.as_ref()?;
    env.settings
        .iter()
        .any(|(key, _)| key == "comparison_policy")
        .then(|| calc_host::FormatProfile::for_culture("en-US"))
        .flatten()
}

pub fn capture_clock(capture: &CaptureRecord) -> Option<f64> {
    let now_cell = capture.formulas.iter().find_map(|formula| {
        let text = formula.formula.as_deref()?;
        if !text.trim().eq_ignore_ascii_case("=NOW()") {
            return None;
        }
        capture
            .observations
            .iter()
            .find(|observed| observed.cell == formula.cell)
            .and_then(|observed| match &observed.observation {
                Observation::ExcelRaw(value) => value.as_number(),
                _ => None,
            })
    });
    if let Some(now) = now_cell.filter(|now| now.is_finite()) {
        return Some(now);
    }
    let clock_hex = capture_setting(capture, "calculation_clock")?;
    let now = f64::from_bits(u64::from_str_radix(clock_hex, 16).ok()?);
    let now = if capture_setting(capture, "date1904") == Some("true") {
        now - 1462.0
    } else {
        now
    };
    now.is_finite().then_some(now)
}

pub fn capture_file(capture: &CaptureRecord) -> Option<calc_fml::WorkbookFile> {
    let path = capture_setting(capture, "workbook_path")?;
    let cut = path.rfind('\\')?;
    Some(calc_fml::WorkbookFile {
        folder: Some(path[..=cut].to_owned()),
        name: path[cut + 1..].to_owned(),
    })
}

pub fn capture_application(capture: &CaptureRecord) -> Option<calc_fml::ApplicationFacts> {
    let release = capture_setting(capture, "excel_version")?.to_owned();
    let os = capture_setting(capture, "operating_system")?.to_owned();
    let system = if os.starts_with("Windows") {
        "pcdos"
    } else {
        "mac"
    };
    Some(calc_fml::ApplicationFacts {
        release: Some(release),
        os_version: Some(os),
        system: Some(system.to_owned()),
        directory: None,
    })
}

pub fn run_context(applied: &RecalcContext) -> String {
    if applied.iteration {
        CalculationContext {
            date1904: applied.date1904,
            iteration: true,
            max_iterations: applied.max_iterations,
            max_change: f64::from_bits(applied.max_change_bits),
            precision_as_displayed: applied.precision_as_displayed,
        }
        .fingerprint()
    } else {
        CalculationContext::without_iteration(applied.date1904, applied.precision_as_displayed)
            .fingerprint()
    }
}

pub fn capture_excel_version(capture: &CaptureRecord) -> calc_func::ExcelVersion {
    let build_str = capture
        .environment
        .as_ref()
        .map(|e| e.target.excel_build())
        .or_else(|| capture_setting(capture, "excel_build_number"));
    let number = build_str.and_then(|build| {
        build
            .split('.')
            .find_map(|part| part.parse::<u32>().ok().filter(|&n| n > 1000))
    });
    calc_func::ExcelVersion::known()
        .find(|version| Some(version.build()) == number)
        .unwrap_or(calc_func::ExcelVersion::NEWEST)
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct EnvGroupKey {
    fixture: PathBuf,
    excel_version: u32,
    locale: Option<(String, String, String)>,
    clock_bits: Option<u64>,
    file: Option<(Option<String>, String)>,
    app: Option<(Option<String>, Option<String>, Option<String>)>,
}

fn env_group_key(fixture: &Path, capture: &CaptureRecord) -> EnvGroupKey {
    let excel_version = capture_excel_version(capture).name();
    let locale = capture_locale_settings(capture)
        .map(|[c, d, t]| (c.to_owned(), d.to_owned(), t.to_owned()));
    let clock_bits = capture_clock(capture).map(f64::to_bits);
    let file = capture_file(capture).map(|f| (f.folder, f.name));
    let app = capture_application(capture).map(|a| (a.release, a.os_version, a.system));
    EnvGroupKey {
        fixture: fixture.to_path_buf(),
        excel_version,
        locale,
        clock_bits,
        file,
        app,
    }
}

// ---------------------------------------------------------------------------
// Host open / recalculate / project / judge
// ---------------------------------------------------------------------------

pub fn open_fixture_host(
    fixture: &Path,
    capture: &CaptureRecord,
    numeric: &NumericMode,
) -> Result<HostState, String> {
    let bytes =
        std::fs::read(fixture).map_err(|e| format!("read {}: {e}", fixture.display()))?;
    let file_name = capture_file(capture)
        .map(|f| f.name)
        .or_else(|| {
            fixture
                .file_name()
                .and_then(|n| n.to_str())
                .map(str::to_owned)
        });
    let mut memory = MemorySource::new(bytes);
    if let Some(name) = file_name {
        memory = memory.named(name);
    }
    let source: Arc<dyn PackageRead> = Arc::new(memory);
    let mut host = HostState::open(
        source,
        &OpenPolicy::default(),
        HostOptions {
            excel_version: capture_excel_version(capture),
            numeric: numeric.clone(),
            formula_cell_budget: None,
            calc_mode: Some(CalcMode::Automatic),
            calculate_before_save: None,
            precision_as_displayed: None,
            locale: capture_locale(capture),
            time_leading_zero: false,
        },
    )
    .map_err(|e| format!("HostState::open {}: {e}", fixture.display()))?;
    host.set_clock(capture_clock(capture));
    host.set_file(capture_file(capture));
    host.set_application(capture_application(capture));
    Ok(host)
}

#[derive(Default)]
struct EvalRecorder {
    evaluations: Vec<(CellKey, u64, u64, Result<CalcValue, String>)>,
    latest: HashMap<(CellKey, u64, u64), usize>,
}

impl ReadObserver for EvalRecorder {
    fn can_reuse_reads(&self) -> bool {
        true
    }

    fn observe(
        &mut self,
        _formula: CellKey,
        _area: GridArea,
        _offset: u64,
        _run: CellRun<'_>,
    ) -> ControlFlow<()> {
        ControlFlow::Continue(())
    }

    fn called(&mut self, _formula: CellKey, _call: ExecutedCall) {}

    fn evaluated(&mut self, ev: ObservedEvaluation<'_>) {
        let at = ev.formula();
        let c = ev.calculation();
        let rev = c.revision().get();
        let tick = c.tick().get();
        let ret = match ev.outcome() {
            Ok(v) => Ok(v.clone()),
            Err(fault) => Err(format!("CalcFml refused: {fault:?}")),
        };
        match self.latest.get(&(at, rev, tick)) {
            Some(&idx) => self.evaluations[idx] = (at, rev, tick, ret),
            None => {
                self.latest.insert((at, rev, tick), self.evaluations.len());
                self.evaluations.push((at, rev, tick, ret));
            }
        }
    }
}

struct EvaluatedWorkbook {
    domain: CalculationDomain,
    root: calc_host::DomainWorkbookId,
    recorder: EvalRecorder,
    workbook_error: Option<String>,
}

fn evaluate_host(host: HostState) -> EvaluatedWorkbook {
    let mut domain = CalculationDomain::new();
    let session = calc_host::HostSession::new(host);
    let root = domain
        .insert_session(session)
        .expect("new calculation domain");
    let mut recorder = EvalRecorder::default();

    let workbook_error = match domain.request_calculation(&[root], true) {
        Err(e) => Some(format!("request_calculation: {e}")),
        Ok(()) => loop {
            match domain.advance_observed(WorkBudget::UNLIMITED, Some(root), &mut recorder) {
                DomainProgress::Complete => break None,
                DomainProgress::Advanced {
                    progress: HostProgress::Cancelled,
                    ..
                } => break Some("calculation cancelled".to_owned()),
                DomainProgress::Advanced { .. } => {}
                DomainProgress::Waiting { .. } => {
                    break Some("waiting for external provider".to_owned());
                }
                DomainProgress::Failed { error, .. } => {
                    break Some(format!("recalc failed: {error}"));
                }
            }
        },
    };

    if workbook_error.is_some() {
        recorder.evaluations.clear();
        recorder.latest.clear();
    }

    EvaluatedWorkbook {
        domain,
        root,
        recorder,
        workbook_error,
    }
}

fn spilled_array(host: &HostState, at: CellKey) -> Option<CalcValue> {
    let area = host.spill_area(at)?;
    if area.cell_count() < 2 {
        return None;
    }
    let (first, last) = (area.first(), area.last());
    let mut cells = Vec::with_capacity(area.cell_count() as usize);
    for row in first.row()..=last.row() {
        for column in first.column()..=last.column() {
            cells.push(CellKey::new(at.sheet(), row, column).ok()?);
        }
    }
    let page = project(host, &ProjectionRequest { cells }).ok()?;
    let values = page
        .cells()
        .iter()
        .map(|cell| match cell.value() {
            ProjectedValue::Calculated { value, .. } => Some(value.clone()),
            _ => None,
        })
        .collect::<Option<Vec<CalcValue>>>()?;
    let shape = ArrayShape {
        rows: (last.row() - first.row() + 1) as usize,
        cols: (last.column() - first.column() + 1) as usize,
    };
    CalcArray::new(shape, values).map(CalcValue::array)
}

fn address_of(names: &HashMap<SheetId, String>, at: CellKey) -> Option<CellAddress> {
    let name = names.get(&at.sheet())?;
    CellAddress::new(name, at.row(), at.column())
}

// ---------------------------------------------------------------------------
// Synthetic fn4_questions handling (honest missing_fixture separation)
// ---------------------------------------------------------------------------

/// Scan `formula` outside double-quoted string literals for A1 cell references (excluding function
/// names followed by `(` and scientific notation like `1E5`).
fn formula_cell_refs(formula: &str) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    let mut rest = formula;
    let mut quoted = false;
    while let Some(first) = rest.chars().next() {
        let is_word = |c: char| c.is_ascii_alphanumeric() || "$._".contains(c);
        let len = if quoted || !is_word(first) {
            first.len_utf8()
        } else {
            rest.find(|c| !is_word(c)).unwrap_or(rest.len())
        };
        let (part, after) = rest.split_at(len);
        quoted ^= first == '"';
        if !quoted && !after.starts_with('(') {
            // Skip tokens that start with a digit (e.g. `1E5`, `2E10`) or contain `.` or `_`
            let starts_digit = part.as_bytes().first().is_some_and(u8::is_ascii_digit);
            if !starts_digit && !part.contains('.') && !part.contains('_') {
                if let Some((r, c)) = parse_a1(part) {
                    out.push((r, c));
                }
            }
        }
        rest = after;
    }
    out
}

/// Detect which sheets of a `fn4_questions` capture reference cells outside that sheet's own
/// `capture.formulas` set (i.e. unrecorded constant inputs like `A1`, `B1`, `A1:A4`, `B1:B4`
/// that lived in the uncommitted `.xlsx` files).
pub fn detect_fn4_missing_fixture_sheets(capture: &CaptureRecord) -> BTreeSet<String> {
    let mut formula_cells_by_sheet: HashMap<&str, BTreeSet<(u32, u32)>> = HashMap::new();
    for f in &capture.formulas {
        formula_cells_by_sheet
            .entry(f.cell.sheet())
            .or_default()
            .insert((f.cell.row(), f.cell.column()));
    }

    let mut missing = BTreeSet::new();
    for f in &capture.formulas {
        let sheet = f.cell.sheet();
        if missing.contains(sheet) {
            continue;
        }
        let Some(text) = f.formula.as_deref() else {
            continue;
        };
        let known = &formula_cells_by_sheet[sheet];
        for rc in formula_cell_refs(text) {
            if !known.contains(&rc) {
                missing.insert(sheet.to_owned());
                break;
            }
        }
    }
    missing
}

/// Build a synthetic `HostState` at authored revision 0 for all self-contained sheets of a
/// `fn4_questions` capture (saving & reopening in memory so `revision == 0` matches `capture.session`).
pub fn build_fn4_host(
    capture: &CaptureRecord,
    numeric: &NumericMode,
    skip_sheets: &BTreeSet<String>,
) -> Result<(HostState, HashMap<CellAddress, String>), String> {
    let mut session = calc_host::HostSession::open(
        Arc::new(MemorySource::new(blank_package())),
        &OpenPolicy::default(),
        HostOptions {
            calc_mode: Some(CalcMode::Manual),
            numeric: numeric.clone(),
            excel_version: capture_excel_version(capture),
            locale: capture_locale(capture),
            ..HostOptions::default()
        },
    )
    .map_err(|e| format!("fn4 open blank: {e}"))?;

    let mut sheet_ids: HashMap<String, SheetId> = HashMap::new();
    let active_sheets: Vec<&str> = capture
        .sheets
        .iter()
        .map(|s| s.name.as_str())
        .filter(|name| !skip_sheets.contains(*name))
        .collect();

    if active_sheets.is_empty() {
        let mut host = HostState::open(
            Arc::new(MemorySource::new(blank_package())),
            &OpenPolicy::default(),
            HostOptions {
                calc_mode: Some(CalcMode::Automatic),
                numeric: numeric.clone(),
                excel_version: capture_excel_version(capture),
                locale: capture_locale(capture),
                ..HostOptions::default()
            },
        )
        .map_err(|e| format!("fn4 empty host: {e}"))?;
        host.set_clock(capture_clock(capture));
        host.set_file(capture_file(capture));
        host.set_application(capture_application(capture));
        return Ok((host, HashMap::new()));
    }

    for (i, &name) in active_sheets.iter().enumerate() {
        let receipt = if i == 0 {
            let first = session.host().sheets()[0].id();
            session.dispatch(SkinIntent::Command(WorkbookCommand::Sheet {
                sheet: Some(first),
                change: SheetChange::Rename {
                    name: name.to_owned(),
                },
            }))
        } else {
            session.dispatch(SkinIntent::Command(WorkbookCommand::Sheet {
                sheet: None,
                change: SheetChange::Add {
                    name: name.to_owned(),
                },
            }))
        };
        if let Some(err) = receipt.error {
            return Err(format!("fn4 sheet {name}: {err}"));
        }
        let id = session
            .host()
            .sheets()
            .iter()
            .find(|s| s.name().text().to_string_lossy().eq_ignore_ascii_case(name))
            .map(|s| s.id())
            .ok_or_else(|| format!("fn4 sheet {name} not found"))?;
        sheet_ids.insert(name.to_owned(), id);
    }

    let mut dynamic_entries = Vec::new();
    let mut legacy_entries = Vec::new();
    let mut entry_rejected: HashMap<CellAddress, String> = HashMap::new();

    for f in &capture.formulas {
        if skip_sheets.contains(f.cell.sheet()) {
            continue;
        }
        let Some(&sid) = sheet_ids.get(f.cell.sheet()) else {
            continue;
        };
        let Some(text) = f.formula.as_deref() else {
            continue;
        };
        let key = CellKey::new(sid, f.cell.row(), f.cell.column())
            .map_err(|e| format!("fn4 key {:?}: {e:?}", f.cell))?;
        let is_dynamic = f.dynamic_array || (f.cell.row() == 20 && f.cell.column() == 10);
        if is_dynamic {
            dynamic_entries.push((f.cell.clone(), key, text.to_owned()));
        } else {
            legacy_entries.push((f.cell.clone(), key, text.to_owned()));
        }
    }

    // Batch-enter dynamic formulas first; if batch fails due to an entry-rejected formula, fall back per cell.
    if !dynamic_entries.is_empty() {
        let batch: Vec<(GridArea, String)> = dynamic_entries
            .iter()
            .map(|(_, k, t)| (GridArea::cell(*k), t.clone()))
            .collect();
        if session
            .dispatch(SkinIntent::EnterEntries {
                entries: batch,
                form: FormulaForm::Dynamic,
                regional: false,
            })
            .error
            .is_some()
        {
            for (addr, key, text) in dynamic_entries {
                let receipt = session.dispatch(SkinIntent::EnterEntries {
                    entries: vec![(GridArea::cell(key), text)],
                    form: FormulaForm::Dynamic,
                    regional: false,
                });
                if let Some(err) = receipt.error {
                    entry_rejected.insert(addr, err.to_string());
                }
            }
        }
    }

    if !legacy_entries.is_empty() {
        let batch: Vec<(GridArea, String)> = legacy_entries
            .iter()
            .map(|(_, k, t)| (GridArea::cell(*k), t.clone()))
            .collect();
        if session
            .dispatch(SkinIntent::EnterEntries {
                entries: batch,
                form: FormulaForm::Legacy,
                regional: false,
            })
            .error
            .is_some()
        {
            for (addr, key, text) in legacy_entries {
                let receipt = session.dispatch(SkinIntent::EnterEntries {
                    entries: vec![(GridArea::cell(key), text)],
                    form: FormulaForm::Legacy,
                    regional: false,
                });
                if let Some(err) = receipt.error {
                    entry_rejected.insert(addr, err.to_string());
                }
            }
        }
    }

    // Save to in-memory xlsx and reopen via HostState::open so authored revision == 0 cleanly.
    let mut bytes = Vec::new();
    session
        .save(&SavePolicy::default(), &mut bytes)
        .map_err(|e| format!("fn4 save: {e}"))?;

    let mut memory = MemorySource::new(bytes);
    if let Some(f) = capture_file(capture) {
        memory = memory.named(f.name);
    }
    let mut host = HostState::open(
        Arc::new(memory),
        &OpenPolicy::default(),
        HostOptions {
            excel_version: capture_excel_version(capture),
            numeric: numeric.clone(),
            formula_cell_budget: None,
            calc_mode: Some(CalcMode::Automatic),
            calculate_before_save: None,
            precision_as_displayed: None,
            locale: capture_locale(capture),
            time_leading_zero: false,
        },
    )
    .map_err(|e| format!("fn4 reopen: {e}"))?;
    host.set_clock(capture_clock(capture));
    host.set_file(capture_file(capture));
    host.set_application(capture_application(capture));
    Ok((host, entry_rejected))
}

// ---------------------------------------------------------------------------
// Projection + calc_verdict::judge + JSONL emission
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, Serialize)]
pub struct CaptureCounts {
    pub files: usize,
    pub denominator: u64,
    pub calculated: u64,
    pub matched: u64,
    pub mismatched: u64,
    pub agreed_rejection: u64,
    pub entry_accepted: u64,
    pub entry_rejected_wrongly: u64,
    pub not_run: u64,
    pub not_modeled: u64,
    pub failed: u64,
    pub missing: u64,
    pub stale: u64,
    pub file_cached: u64,
    pub unproven: u64,
    pub unobserved: u64,
    pub missing_fixture: u64,
}

impl CaptureCounts {
    fn add(&mut self, other: &CaptureCounts) {
        self.files += other.files;
        self.denominator += other.denominator;
        self.calculated += other.calculated;
        self.matched += other.matched;
        self.mismatched += other.mismatched;
        self.agreed_rejection += other.agreed_rejection;
        self.entry_accepted += other.entry_accepted;
        self.entry_rejected_wrongly += other.entry_rejected_wrongly;
        self.not_run += other.not_run;
        self.not_modeled += other.not_modeled;
        self.failed += other.failed;
        self.missing += other.missing;
        self.stale += other.stale;
        self.file_cached += other.file_cached;
        self.unproven += other.unproven;
        self.unobserved += other.unobserved;
        self.missing_fixture += other.missing_fixture;
    }
}

fn wire_from_observation(obs: Option<&Observation>) -> WireVal {
    match obs {
        None => WireVal::fault("Unobserved"),
        Some(Observation::ExcelRaw(v)) => WireVal::from_calc_value(v),
        Some(Observation::ExcelSavedCache(c)) | Some(Observation::UnknownFreshnessCache(c)) => {
            WireVal::from_calc_value(c.value())
        }
        Some(Observation::EntryRejected { form }) => {
            WireVal::fault(format!("EntryRejected:{}", form.name()))
        }
    }
}

fn judge_capture_against_eval(
    suite_name: &str,
    rel_path: &str,
    capture: &CaptureRecord,
    eval: &EvaluatedWorkbook,
    numeric: &NumericMode,
    missing_fixture_sheets: Option<&BTreeSet<String>>,
    synthetic_entry_rejected: Option<&HashMap<CellAddress, String>>,
    sink: &mut JsonlSink,
) -> Result<CaptureCounts, String> {
    let host = eval.domain.host(eval.root).expect("root workbook open");
    let applied = host.recalc_context();
    let context = run_context(&applied);

    let names: HashMap<SheetId, String> = host
        .sheets()
        .iter()
        .map(|sheet| (sheet.id(), sheet.name().text().to_string_lossy()))
        .collect();
    let ids: HashMap<&str, SheetId> = names
        .iter()
        .map(|(id, name)| (name.as_str(), *id))
        .collect();
    let key_of = |cell: &CellAddress| -> Option<CellKey> {
        let sheet = ids.get(cell.sheet())?;
        CellKey::new(*sheet, cell.row(), cell.column()).ok()
    };

    // For fn4_questions with missing-fixture sheets, filter capture to self-contained sheets for judge
    // and explicitly count & emit every formula on missing-fixture sheets as `missing_fixture`.
    let mut missing_fixture_count = 0u64;
    let obs_map: HashMap<&CellAddress, &Observation> = capture
        .observations
        .iter()
        .map(|o| (&o.cell, &o.observation))
        .collect();

    let (judge_capture, owned_filtered): (&CaptureRecord, Option<CaptureRecord>) =
        if let Some(skip) = missing_fixture_sheets.filter(|s| !s.is_empty()) {
            let mut filtered = capture.clone();
            filtered.sheets.retain(|s| !skip.contains(&s.name));
            filtered.formulas.retain(|f| {
                if skip.contains(f.cell.sheet()) {
                    missing_fixture_count += 1;
                    false
                } else {
                    true
                }
            });
            filtered
                .observations
                .retain(|o| !skip.contains(o.cell.sheet()));
            if let Some(ref mut sess) = filtered.session {
                sess.saved.retain(|o| !skip.contains(o.cell.sheet()));
                sess.reopened.retain(|o| !skip.contains(o.cell.sheet()));
                sess.shared_ranges.retain(|sr| !skip.contains(sr.sheet()));
                sess.failures.retain(|fl| {
                    fl.cell
                        .as_ref()
                        .is_none_or(|c| !skip.contains(c.sheet()))
                });
            }

            // Emit explicit missing_fixture records for every skipped formula
            for f in &capture.formulas {
                if skip.contains(f.cell.sheet()) {
                    sink.write_record(&WireRecord {
                        id: format!("{rel_path}:{}!{}", f.cell.sheet(), f.cell.a1()),
                        suite: suite_name.to_owned(),
                        expected: wire_from_observation(obs_map.get(&f.cell).copied()),
                        actual: WireVal::fault("MissingFixture"),
                        status: "missing_fixture",
                        detail: format!(
                            "fn4_questions sheet {:?} references unrecorded constant cells absent from $DNACALC_ROOT",
                            f.cell.sheet()
                        ),
                        trace: None,
                    })?;
                }
            }
            (capture, Some(filtered))
        } else {
            (capture, None)
        };
    let effective_capture = owned_filtered.as_ref().unwrap_or(judge_capture);

    if effective_capture.formulas.is_empty() {
        return Ok(CaptureCounts {
            files: 1,
            denominator: capture.formulas.len() as u64,
            missing_fixture: missing_fixture_count,
            ..CaptureCounts::default()
        });
    }

    let keys: Vec<Option<CellKey>> = effective_capture
        .formulas
        .iter()
        .map(|f| key_of(&f.cell))
        .collect();
    let request = ProjectionRequest {
        cells: keys.iter().flatten().copied().collect(),
    };
    let page = project(&host, &request).map_err(|e| format!("project {rel_path}: {e}"))?;
    let mut projected_iter = page.cells().iter();

    let repaired: HashMap<CellKey, &String> = host
        .loaded()
        .repairs()
        .iter()
        .filter_map(|repair| match repair {
            LoadRepair::RejectedFormulaValue { at, rule } => Some((*at, rule)),
            _ => None,
        })
        .collect();

    let mut results = Vec::with_capacity(effective_capture.formulas.len());
    for (formula, key) in effective_capture.formulas.iter().zip(&keys) {
        let cell = formula.cell.clone();
        if let Some(err) = eval.workbook_error.as_ref() {
            results.push(CellResult {
                cell,
                provenance: Provenance::Failed { fault: err.clone() },
                value: None,
            });
            continue;
        }
        if let Some(rule) = synthetic_entry_rejected.and_then(|m| m.get(&cell)) {
            results.push(CellResult {
                cell,
                provenance: Provenance::Rejected { rule: rule.clone() },
                value: None,
            });
            continue;
        }
        if key.is_none() {
            results.push(CellResult {
                cell,
                provenance: Provenance::Missing {
                    reason: format!("sheet {:?} not loaded", formula.cell.sheet()),
                },
                value: None,
            });
            continue;
        }
        let projected = projected_iter
            .next()
            .expect("projection returns one cell per requested key");

        let rejected = key.and_then(|at| {
            repaired
                .get(&at)
                .copied()
                .or_else(|| match host.model().definitions().unloaded(at) {
                    Some(UnloadedCell::RejectedFormula { rule, .. }) => Some(rule),
                    _ => None,
                })
        });
        if let Some(rule) = rejected {
            results.push(CellResult {
                cell,
                provenance: Provenance::Rejected { rule: rule.clone() },
                value: None,
            });
            continue;
        }

        // Literal-stored entry-refused formulas (jnt workbook)
        if let (ProjectedValue::Literal(literal), Some(asked)) =
            (projected.value(), formula.formula.as_deref())
            && let Some(text) = literal.as_text().map(|t| t.to_string_lossy())
            && let Some(body) = text.strip_prefix('=')
            && text.replace(calc_catalogue::FUTURE_FUNCTION_PREFIX, "")
                == asked.replace(calc_catalogue::FUTURE_FUNCTION_PREFIX, "")
            && let Err(rejection) = calc_fml::check_entry(&calc_fml::parse_formula(body), true)
            && rejection.rule.is_measured()
        {
            results.push(CellResult {
                cell,
                provenance: Provenance::Rejected {
                    rule: rejection.rule.to_string(),
                },
                value: None,
            });
            continue;
        }

        let (provenance, value) = match projected.value() {
            ProjectedValue::Empty => (
                Provenance::Missing {
                    reason: "cell holds no input".to_owned(),
                },
                None,
            ),
            ProjectedValue::Literal(_) => (
                Provenance::Missing {
                    reason: "cell holds literal, not formula".to_owned(),
                },
                None,
            ),
            ProjectedValue::FileCached(cache) => (
                Provenance::FileCached {
                    source: format!("{} {}", effective_capture.source, cache.source().name()),
                },
                Some(cache.value().to_value()),
            ),
            ProjectedValue::Calculated { value, calculation } => (
                if calculation.held_by_circular_rule() {
                    Provenance::CircularRule {
                        tick: calculation.tick().get(),
                        revision: calculation.revision().get(),
                        context: context.clone(),
                        external_links: calculation.reads_external_links(),
                    }
                } else {
                    Provenance::Calculated {
                        tick: calculation.tick().get(),
                        revision: calculation.revision().get(),
                        context: context.clone(),
                        external_links: calculation.reads_external_links(),
                    }
                },
                Some(match formula.kind {
                    FormulaKind::Ordinary
                    | FormulaKind::SharedMaster { .. }
                    | FormulaKind::SharedChild { .. } => key
                        .and_then(|at| spilled_array(&host, at))
                        .unwrap_or_else(|| value.clone()),
                    _ => value.clone(),
                }),
            ),
            ProjectedValue::NotModeled {
                refusal: NotModeled::Compile(calc_fml::CompileError::Rejected { rule, .. }),
                ..
            } => (
                Provenance::Rejected {
                    rule: rule.to_string(),
                },
                None,
            ),
            ProjectedValue::NotModeled { refusal, .. } => (
                Provenance::NotModeled {
                    feature: format!("{refusal:?}"),
                    diagnostic: refusal.to_string(),
                },
                None,
            ),
            ProjectedValue::Stale(stale) => (
                Provenance::Stale {
                    last_calculated: stale.last_calculation().map(|c| c.tick().get()),
                    cause: format!("{:?}", stale.cause()),
                },
                stale
                    .last_value()
                    .cloned()
                    .or_else(|| stale.file_cache().map(|c| c.value().to_value())),
            ),
        };
        results.push(CellResult {
            cell,
            provenance,
            value,
        });
    }

    let result_set = ResultSet {
        case: effective_capture.case.clone(),
        source: effective_capture.source.clone(),
        run: RunIdentity {
            revision: host.revision().get(),
            context: context.clone(),
        },
        results,
    };

    let instrument_record = InstrumentRecord {
        case: effective_capture.case.clone(),
        source: effective_capture.source.clone(),
        evaluations: eval
            .recorder
            .evaluations
            .iter()
            .filter_map(|(at, rev, tick, ret)| {
                Some(InstrumentedEvaluation::new(
                    Evaluation {
                        cell: address_of(&names, *at)?,
                        tick: *tick,
                        revision: *rev,
                        context: context.clone(),
                    },
                    ret.clone(),
                ))
            })
            .collect(),
    };

    let policy = VerdictPolicy {
        numeric_mode: numeric.clone(),
        evidence: None,
    };
    let report = judge(effective_capture, &result_set, &instrument_record, &policy)
        .map_err(|e| format!("calc_verdict::judge {rel_path}: {e}"))?;

    // Emit JSONL records if sink is active
    let result_by_cell: HashMap<&CellAddress, &CellResult> = result_set
        .results
        .iter()
        .map(|r| (&r.cell, r))
        .collect();

    for cv in &report.cells {
        let actual_wire = match &cv.verdict {
            Verdict::Matched { .. } | Verdict::NotRun => result_by_cell
                .get(&cv.formula.cell)
                .and_then(|r| r.value.as_ref())
                .map(WireVal::from_calc_value)
                .unwrap_or_else(|| WireVal::fault("NoValue")),
            Verdict::Mismatched { actual, .. } | Verdict::EntryAccepted { actual } => {
                WireVal::from_calc_value(actual)
            }
            Verdict::AgreedRejection { rule }
            | Verdict::EntryRejectedWrongly { rule }
            | Verdict::RejectionNotRun { rule } => WireVal::fault(format!("Rejected:{rule}")),
            Verdict::NotModeled { feature, .. } => WireVal::fault(format!("NotModeled:{feature}")),
            Verdict::Failed { fault } => WireVal::fault(format!("Failed:{fault}")),
            Verdict::Missing { .. } => WireVal::fault("Missing"),
            Verdict::Stale { .. } => WireVal::fault("Stale"),
            Verdict::FileCached { .. } => WireVal::fault("FileCached"),
            Verdict::Unproven { .. } => WireVal::fault("Unproven"),
        };

        let (status, detail) = match &cv.verdict {
            Verdict::Matched { .. } => ("pass", String::new()),
            Verdict::AgreedRejection { rule } => ("pass", format!("agreed_rejection:{rule}")),
            Verdict::NotRun => ("pass", "unobserved_calculated".to_owned()),
            Verdict::Mismatched { class, .. } => ("fail", format!("mismatched:{class:?}")),
            Verdict::EntryAccepted { .. } => ("fail", "entry_accepted".to_owned()),
            Verdict::EntryRejectedWrongly { rule } => {
                ("fail", format!("entry_rejected_wrongly:{rule}"))
            }
            Verdict::RejectionNotRun { rule } => ("pass", format!("rejection_not_run:{rule}")),
            Verdict::NotModeled { diagnostic, .. } => ("fail", format!("not_modeled:{diagnostic}")),
            Verdict::Failed { fault } => ("fail", format!("failed:{fault}")),
            Verdict::Missing { reason } => (
                "fail",
                format!("missing:{}", reason.as_deref().unwrap_or("")),
            ),
            Verdict::Stale { source } => ("fail", format!("stale:{source:?}")),
            Verdict::FileCached { source } => ("fail", format!("file_cached:{source}")),
            Verdict::Unproven { tick, .. } => ("fail", format!("unproven:tick={tick}")),
        };

        sink.write_record(&WireRecord {
            id: format!(
                "{rel_path}:{}!{}",
                cv.formula.cell.sheet(),
                cv.formula.cell.a1()
            ),
            suite: suite_name.to_owned(),
            expected: wire_from_observation(cv.observation.as_ref()),
            actual: actual_wire,
            status,
            detail,
            trace: None,
        })?;
    }

    let c = &report.counts;
    let unobserved = (effective_capture.formulas.len() as u64)
        .saturating_sub(effective_capture.observations.len() as u64);
    Ok(CaptureCounts {
        files: 1,
        denominator: c.denominator + missing_fixture_count,
        calculated: c.calculated,
        matched: c.matched,
        mismatched: c.mismatched,
        agreed_rejection: c.agreed_rejection,
        entry_accepted: c.entry_accepted,
        entry_rejected_wrongly: c.entry_rejected_wrongly,
        not_run: c.not_run,
        not_modeled: c.not_modeled,
        failed: c.failed,
        missing: c.missing,
        stale: c.stale,
        file_cached: c.file_cached,
        unproven: c.unproven,
        unobserved,
        missing_fixture: missing_fixture_count,
    })
}

#[derive(Debug, Serialize)]
pub struct CaptureFileReport {
    pub crate_name: String,
    pub rel_path: String,
    pub topology: &'static str,
    pub counts: CaptureCounts,
}

#[derive(Debug, Serialize)]
pub struct CapturesSummary {
    pub suite: String,
    pub processor: &'static str,
    pub by_crate: BTreeMap<String, CaptureCounts>,
    pub total: CaptureCounts,
    pub files: Vec<CaptureFileReport>,
    pub elapsed_ms: u128,
}

pub fn run(
    dnacalc_root: &Path,
    crate_sel: CaptureCrate,
    filter: Option<&str>,
    emit_jsonl: Option<&Path>,
    summary_json: Option<&Path>,
) -> Result<bool, String> {
    let started = Instant::now();
    let discovered = discover_captures(dnacalc_root, crate_sel, filter)?;
    let numeric = Processor::Amd
        .numeric_mode()
        .map_err(|e| format!("Processor::Amd numeric_mode: {e}"))?;
    let mut sink = JsonlSink::open(emit_jsonl)?;

    // Separate whole-workbook, sectioned (grouped by fixture + env), and synthetic fn4 captures.
    let mut whole_list = Vec::new();
    let mut section_groups: BTreeMap<EnvGroupKey, Vec<(DiscoveredCapture, CaptureRecord)>> =
        BTreeMap::new();
    let mut fn4_list = Vec::new();

    for item in discovered {
        let bytes = std::fs::read(&item.capture_path)
            .map_err(|e| format!("read {}: {e}", item.capture_path.display()))?;
        let capture = CaptureRecord::decode(&bytes)
            .map_err(|e| format!("decode {}: {e}", item.capture_path.display()))?;
        match &item.topology {
            CaptureTopology::WholeWorkbook { .. } => whole_list.push((item, capture)),
            CaptureTopology::Section { fixture } => {
                let key = env_group_key(fixture, &capture);
                section_groups.entry(key).or_default().push((item, capture));
            }
            CaptureTopology::SyntheticFn4 => fn4_list.push((item, capture)),
        }
    }

    let mut by_crate: BTreeMap<String, CaptureCounts> = BTreeMap::new();
    let mut total = CaptureCounts::default();
    let mut file_reports = Vec::new();

    // 1. Whole-workbook captures
    for (item, capture) in whole_list {
        let CaptureTopology::WholeWorkbook { ref fixture } = item.topology else {
            unreachable!()
        };
        let host = open_fixture_host(fixture, &capture, &numeric)?;
        let eval = evaluate_host(host);
        let suite_name = format!("{}-captures", item.crate_name);
        let counts = judge_capture_against_eval(
            &suite_name,
            &item.rel_path,
            &capture,
            &eval,
            &numeric,
            None,
            None,
            &mut sink,
        )?;
        by_crate
            .entry(item.crate_name.clone())
            .or_default()
            .add(&counts);
        total.add(&counts);
        file_reports.push(CaptureFileReport {
            crate_name: item.crate_name,
            rel_path: item.rel_path,
            topology: "whole_workbook",
            counts,
        });
    }

    // 2. Per-section captures: open & recalculate ONCE per (fixture, env_group)
    for (group_key, members) in section_groups {
        let (_, first_capture) = &members[0];
        let host = open_fixture_host(&group_key.fixture, first_capture, &numeric)?;
        let eval = evaluate_host(host);
        for (item, capture) in members {
            let suite_name = format!("{}-captures", item.crate_name);
            let counts = judge_capture_against_eval(
                &suite_name,
                &item.rel_path,
                &capture,
                &eval,
                &numeric,
                None,
                None,
                &mut sink,
            )?;
            by_crate
                .entry(item.crate_name.clone())
                .or_default()
                .add(&counts);
            total.add(&counts);
            file_reports.push(CaptureFileReport {
                crate_name: item.crate_name,
                rel_path: item.rel_path,
                topology: "section",
                counts,
            });
        }
    }

    // 3. Synthetic fn4_questions captures
    for (item, capture) in fn4_list {
        let missing_sheets = detect_fn4_missing_fixture_sheets(&capture);
        let (host, entry_rejected) = build_fn4_host(&capture, &numeric, &missing_sheets)?;
        let eval = evaluate_host(host);
        let suite_name = format!("{}-captures", item.crate_name);
        let counts = judge_capture_against_eval(
            &suite_name,
            &item.rel_path,
            &capture,
            &eval,
            &numeric,
            Some(&missing_sheets),
            Some(&entry_rejected),
            &mut sink,
        )?;
        by_crate
            .entry(item.crate_name.clone())
            .or_default()
            .add(&counts);
        total.add(&counts);
        file_reports.push(CaptureFileReport {
            crate_name: item.crate_name,
            rel_path: item.rel_path,
            topology: "synthetic_fn4",
            counts,
        });
    }

    sink.flush()?;

    file_reports.sort_by(|a, b| a.crate_name.cmp(&b.crate_name).then(a.rel_path.cmp(&b.rel_path)));

    let to_stderr = emit_jsonl.is_some_and(|p| p.as_os_str() == "-");
    for (crate_name, c) in &by_crate {
        let line = format!(
            "captures[{crate_name}] ({} files): denom={} calc={} matched={} mismatched={} agreed_rej={} not_run={} not_modeled={} failed={} missing={} stale={} file_cached={} unproven={} unobserved={} missing_fixture={}",
            c.files,
            c.denominator,
            c.calculated,
            c.matched,
            c.mismatched,
            c.agreed_rejection,
            c.not_run,
            c.not_modeled,
            c.failed,
            c.missing,
            c.stale,
            c.file_cached,
            c.unproven,
            c.unobserved,
            c.missing_fixture,
        );
        if to_stderr {
            eprintln!("{line}");
        } else {
            println!("{line}");
        }
    }
    let elapsed_line = format!(
        "captures[{}] TOTAL ({} files): denom={} calc={} matched={} mismatched={} agreed_rej={} not_modeled={} missing_fixture={} [{:.2} s]",
        crate_sel.name(),
        total.files,
        total.denominator,
        total.calculated,
        total.matched,
        total.mismatched,
        total.agreed_rejection,
        total.not_modeled,
        total.missing_fixture,
        started.elapsed().as_secs_f64()
    );
    if to_stderr {
        eprintln!("{elapsed_line}");
    } else {
        println!("{elapsed_line}");
    }

    let ok = total.mismatched == 0
        && total.failed == 0
        && total.missing == 0
        && total.stale == 0
        && total.file_cached == 0
        && total.unproven == 0
        && total.entry_accepted == 0
        && total.entry_rejected_wrongly == 0;

    let summary = CapturesSummary {
        suite: format!("captures:{}", crate_sel.name()),
        processor: "Amd",
        by_crate,
        total,
        files: file_reports,
        elapsed_ms: started.elapsed().as_millis(),
    };
    write_summary_json(summary_json, &summary)?;

    Ok(ok)
}
