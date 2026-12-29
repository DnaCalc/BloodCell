//! Head-to-head scale benchmarks B1, B2, B3 (`ENGINE_INVARIANTS.md`) in live Rust `calc-engine`.
//!
//! Designed for `blood profile --against`: prints ONLY strictly deterministic, byte-exact
//! FNV-1a 64-bit checksum lines to stdout (ZERO wall-clock timings on stdout; optional
//! per-phase timings go to stderr only when `--timing` is passed).
//!
//! Checksum algorithm (shared identically with BloodCell's `engine_bench.blood`):
//! - FNV-1a 64-bit: offset basis `0xcbf29ce484222325`, prime `0x00000100000001b3`.
//! - For each probed cell's `f64` value in canonical order, hash the 8 bytes of
//!   `value.to_bits().to_le_bytes()` (`hash ^= byte as u64; hash = hash.wrapping_mul(PRIME)`).

use calc_doc_model::{
    AuthoredRevision, CellInput, FiniteNumber, FormulaForm, FormulaText, ModelRoot, OpBatch,
    SheetEntry, SheetKey, SheetName, SheetVisibility, WorkbookOp,
};
use calc_engine::{
    EngineState, FormulaResult, RecalcProgress, Unobserved, WorkBudget, begin_recalc, commit_edit,
    finish, prepare_edit, step,
};
use calc_fml::{CalcEnvironment, DateSystem};
use calc_func::{ExcelVersion, Processor};
use calc_value::{CellKey, ExcelText, IdAllocator, NumericMode, SheetId};
use std::sync::Arc;
use std::time::Instant;

const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenchWorkload {
    B1,
    B2,
    B3,
    All,
}

pub fn parse_workload(val: &str) -> Result<BenchWorkload, String> {
    match val {
        "b1" | "B1" => Ok(BenchWorkload::B1),
        "b2" | "B2" => Ok(BenchWorkload::B2),
        "b3" | "B3" => Ok(BenchWorkload::B3),
        "all" | "ALL" => Ok(BenchWorkload::All),
        other => Err(format!(
            "invalid --workload {other:?}; expected b1|b2|b3|all"
        )),
    }
}

fn fnv1a_update_f64_bits(mut hash: u64, bits: u64) -> u64 {
    for b in bits.to_le_bytes() {
        hash ^= b as u64;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

fn make_sheet1() -> (SheetId, SheetEntry) {
    let mut ids: IdAllocator<SheetId> = IdAllocator::new();
    let sid = ids.issue().expect("issue Sheet1");
    let entry = SheetEntry::new(
        sid,
        SheetKey::new(1),
        SheetName::new(ExcelText::from_interop_assignment("Sheet1")).expect("Sheet1 name"),
        SheetVisibility::Visible,
    );
    (sid, entry)
}

fn cell(sid: SheetId, row: u32, col: u32) -> CellKey {
    CellKey::new(sid, row, col).expect("valid cell key")
}

fn num(v: f64) -> CellInput {
    CellInput::Number(FiniteNumber::new(v).expect("finite number"))
}

fn fml(text: &str) -> CellInput {
    CellInput::Formula(
        FormulaText::with_form(
            ExcelText::from_interop_assignment(text),
            FormulaForm::Dynamic,
        )
        .expect("non-empty formula"),
    )
}

fn configure_engine(engine: &mut EngineState, threads: Option<usize>) {
    engine.set_environment(Some(CalcEnvironment {
        date_system: DateSystem::System1900,
        compatibility_version: 2,
        excel_version: ExcelVersion::NEWEST,
        profile: None,
        now: None,
    }));
    if let Some(n) = threads {
        engine.set_threads(n.max(1));
    }
}

fn run_recalc(engine: &mut EngineState, root: &ModelRoot, numeric: &NumericMode) -> Result<(), String> {
    let mut work = begin_recalc(engine, root, numeric.clone())
        .map_err(|e| format!("begin_recalc failed: {e:?}"))?;
    let progress = step(engine, root, &mut work, WorkBudget::UNLIMITED, &mut Unobserved);
    if progress != RecalcProgress::Complete {
        return Err(format!("recalc did not complete: {progress:?}"));
    }
    finish(engine, root, work).map_err(|e| format!("finish failed: {e:?}"))?;
    Ok(())
}

fn apply_ops(
    engine: &mut EngineState,
    root: &Arc<ModelRoot>,
    operations: Vec<WorkbookOp>,
) -> Result<Arc<ModelRoot>, String> {
    let batch = OpBatch {
        base: root.revision(),
        operations,
    };
    let prepared =
        prepare_edit(engine, root, &batch).map_err(|e| format!("prepare_edit failed: {e:?}"))?;
    let next = root
        .apply(&batch)
        .map_err(|e| format!("apply failed: {e:?}"))?;
    commit_edit(prepared);
    Ok(next)
}

fn read_number_bits(engine: &EngineState, root: &ModelRoot, at: CellKey) -> Result<u64, String> {
    match root.cell(at) {
        Some(CellInput::Number(n)) => Ok(n.to_bits()),
        Some(CellInput::Formula(_)) => match engine.result(at) {
            Some(FormulaResult::Calculated { value, .. }) => value
                .as_number()
                .map(f64::to_bits)
                .ok_or_else(|| format!("expected number at {at:?}, got {value:?}")),
            other => Err(format!("expected Calculated result at {at:?}, got {other:?}")),
        },
        other => Err(format!("expected number or formula at {at:?}, got {other:?}")),
    }
}

// ---------------------------------------------------------------------------
// B1: 10,000-cell static DAG (2,000 rows x 5 cols A..E)
// ---------------------------------------------------------------------------

fn checksum_b1(engine: &EngineState, root: &ModelRoot, sid: SheetId) -> Result<u64, String> {
    let mut h = FNV_OFFSET_BASIS;
    for r in 1..=2000u32 {
        for c in 1..=5u32 {
            let bits = read_number_bits(engine, root, cell(sid, r, c))?;
            h = fnv1a_update_f64_bits(h, bits);
        }
    }
    Ok(h)
}

fn run_b1(numeric: &NumericMode, threads: Option<usize>, timing: bool) -> Result<(), String> {
    let t_total = Instant::now();
    let (sid, entry) = make_sheet1();

    let mut cells = Vec::with_capacity(10_000);
    cells.push((cell(sid, 1, 1), num(1.0)));
    for r in 2..=2000u32 {
        cells.push((cell(sid, r, 1), fml(&format!("A{}+1", r - 1))));
    }
    for r in 1..=2000u32 {
        cells.push((cell(sid, r, 2), fml(&format!("A{r}*2"))));
        cells.push((cell(sid, r, 3), fml(&format!("B{r}+1"))));
        cells.push((cell(sid, r, 4), fml(&format!("C{r}*0.5"))));
        cells.push((cell(sid, r, 5), fml(&format!("D{r}+A{r}"))));
    }

    let t_cold = Instant::now();
    let mut root = ModelRoot::with_cells(AuthoredRevision::INITIAL, vec![entry], cells)
        .map_err(|e| format!("B1 ModelRoot: {e:?}"))?;
    let mut engine = EngineState::new(&root);
    configure_engine(&mut engine, threads);
    run_recalc(&mut engine, &root, numeric)?;
    let cold_ms = t_cold.elapsed().as_secs_f64() * 1000.0;
    let cold_hash = checksum_b1(&engine, &root, sid)?;

    // Root edit: A1 = 2.0
    let t_root = Instant::now();
    root = apply_ops(
        &mut engine,
        &root,
        vec![WorkbookOp::SetCell {
            at: cell(sid, 1, 1),
            input: num(2.0),
        }],
    )?;
    run_recalc(&mut engine, &root, numeric)?;
    let root_ms = t_root.elapsed().as_secs_f64() * 1000.0;
    let root_hash = checksum_b1(&engine, &root, sid)?;

    // Leaf edit: E2000 = D2000+A2000+1
    let t_leaf = Instant::now();
    root = apply_ops(
        &mut engine,
        &root,
        vec![WorkbookOp::SetCell {
            at: cell(sid, 2000, 5),
            input: fml("D2000+A2000+1"),
        }],
    )?;
    run_recalc(&mut engine, &root, numeric)?;
    let leaf_ms = t_leaf.elapsed().as_secs_f64() * 1000.0;
    let leaf_hash = checksum_b1(&engine, &root, sid)?;

    // Unrelated edit: Z1 = 42.0
    let t_unrel = Instant::now();
    root = apply_ops(
        &mut engine,
        &root,
        vec![WorkbookOp::SetCell {
            at: cell(sid, 1, 26),
            input: num(42.0),
        }],
    )?;
    run_recalc(&mut engine, &root, numeric)?;
    let unrel_ms = t_unrel.elapsed().as_secs_f64() * 1000.0;
    let unrel_hash = checksum_b1(&engine, &root, sid)?;

    if unrel_hash != leaf_hash {
        return Err(format!(
            "B1 unrelated edit mutated checksum: leaf={leaf_hash:016x} unrelated={unrel_hash:016x}"
        ));
    }

    println!(
        "B1 cold={cold_hash:016x} root={root_hash:016x} leaf={leaf_hash:016x} unrelated={unrel_hash:016x} cells=10000"
    );
    if timing {
        eprintln!(
            "timing B1: cold={cold_ms:.2}ms root={root_ms:.2}ms leaf={leaf_ms:.2}ms unrelated={unrel_ms:.2}ms total={:.2}ms",
            t_total.elapsed().as_secs_f64() * 1000.0
        );
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// B2: 500 INDIRECTs pointing at E->D->A chains
// ---------------------------------------------------------------------------

fn checksum_b2(engine: &EngineState, root: &ModelRoot, sid: SheetId) -> Result<u64, String> {
    let mut h = FNV_OFFSET_BASIS;
    for r in 1..=500u32 {
        let bits = read_number_bits(engine, root, cell(sid, r, 2))?;
        h = fnv1a_update_f64_bits(h, bits);
    }
    Ok(h)
}

fn run_b2(numeric: &NumericMode, threads: Option<usize>, timing: bool) -> Result<(), String> {
    let t_total = Instant::now();
    let (sid, entry) = make_sheet1();

    let mut cells = Vec::with_capacity(2000);
    for r in 1..=500u32 {
        cells.push((cell(sid, r, 5), num(r as f64)));
        cells.push((cell(sid, r, 4), fml(&format!("E{r}+1"))));
        cells.push((cell(sid, r, 1), fml(&format!("D{r}*2"))));
        cells.push((cell(sid, r, 2), fml(&format!("INDIRECT(\"A\"&\"{r}\")"))));
    }

    let t_cold = Instant::now();
    let mut root = ModelRoot::with_cells(AuthoredRevision::INITIAL, vec![entry], cells)
        .map_err(|e| format!("B2 ModelRoot: {e:?}"))?;
    let mut engine = EngineState::new(&root);
    configure_engine(&mut engine, threads);
    run_recalc(&mut engine, &root, numeric)?;
    let cold_ms = t_cold.elapsed().as_secs_f64() * 1000.0;
    let cold_hash = checksum_b2(&engine, &root, sid)?;

    // Warm edit: E1..E500 = (r + 10) as f64
    let t_warm = Instant::now();
    let warm_ops: Vec<WorkbookOp> = (1..=500u32)
        .map(|r| WorkbookOp::SetCell {
            at: cell(sid, r, 5),
            input: num((r + 10) as f64),
        })
        .collect();
    root = apply_ops(&mut engine, &root, warm_ops)?;
    run_recalc(&mut engine, &root, numeric)?;
    let warm_ms = t_warm.elapsed().as_secs_f64() * 1000.0;
    let warm_hash = checksum_b2(&engine, &root, sid)?;

    // Unrelated edit: Z1 = 99.0
    let t_unrel = Instant::now();
    root = apply_ops(
        &mut engine,
        &root,
        vec![WorkbookOp::SetCell {
            at: cell(sid, 1, 26),
            input: num(99.0),
        }],
    )?;
    run_recalc(&mut engine, &root, numeric)?;
    let unrel_ms = t_unrel.elapsed().as_secs_f64() * 1000.0;
    let unrel_hash = checksum_b2(&engine, &root, sid)?;

    if unrel_hash != warm_hash {
        return Err(format!(
            "B2 unrelated edit mutated checksum: warm={warm_hash:016x} unrelated={unrel_hash:016x}"
        ));
    }

    println!(
        "B2 cold={cold_hash:016x} warm={warm_hash:016x} unrelated={unrel_hash:016x} cells=500"
    );
    if timing {
        eprintln!(
            "timing B2: cold={cold_ms:.2}ms warm={warm_ms:.2}ms unrelated={unrel_ms:.2}ms total={:.2}ms",
            t_total.elapsed().as_secs_f64() * 1000.0
        );
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// B3: 1,000 running totals =SUM($A$1:A_i)
// ---------------------------------------------------------------------------

fn checksum_b3(engine: &EngineState, root: &ModelRoot, sid: SheetId) -> Result<u64, String> {
    let mut h = FNV_OFFSET_BASIS;
    for r in 1..=1000u32 {
        let bits = read_number_bits(engine, root, cell(sid, r, 2))?;
        h = fnv1a_update_f64_bits(h, bits);
    }
    Ok(h)
}

fn run_b3(numeric: &NumericMode, threads: Option<usize>, timing: bool) -> Result<(), String> {
    let t_total = Instant::now();
    let (sid, entry) = make_sheet1();

    let mut cells = Vec::with_capacity(2000);
    for r in 1..=1000u32 {
        cells.push((cell(sid, r, 1), num(r as f64)));
        cells.push((cell(sid, r, 2), fml(&format!("SUM($A$1:A{r})"))));
    }

    let t_cold = Instant::now();
    let mut root = ModelRoot::with_cells(AuthoredRevision::INITIAL, vec![entry], cells)
        .map_err(|e| format!("B3 ModelRoot: {e:?}"))?;
    let mut engine = EngineState::new(&root);
    configure_engine(&mut engine, threads);
    run_recalc(&mut engine, &root, numeric)?;
    let cold_ms = t_cold.elapsed().as_secs_f64() * 1000.0;
    let cold_hash = checksum_b3(&engine, &root, sid)?;

    // Edit A1 = 10.0 (recalcs all 1,000 running totals)
    let t_a1 = Instant::now();
    root = apply_ops(
        &mut engine,
        &root,
        vec![WorkbookOp::SetCell {
            at: cell(sid, 1, 1),
            input: num(10.0),
        }],
    )?;
    run_recalc(&mut engine, &root, numeric)?;
    let a1_ms = t_a1.elapsed().as_secs_f64() * 1000.0;
    let a1_hash = checksum_b3(&engine, &root, sid)?;

    // Edit A1000 = 2000.0 (recalcs only B1000)
    let t_a1000 = Instant::now();
    root = apply_ops(
        &mut engine,
        &root,
        vec![WorkbookOp::SetCell {
            at: cell(sid, 1000, 1),
            input: num(2000.0),
        }],
    )?;
    run_recalc(&mut engine, &root, numeric)?;
    let a1000_ms = t_a1000.elapsed().as_secs_f64() * 1000.0;
    let a1000_hash = checksum_b3(&engine, &root, sid)?;

    println!(
        "B3 cold={cold_hash:016x} edit_a1={a1_hash:016x} edit_a1000={a1000_hash:016x} cells=1000"
    );
    if timing {
        eprintln!(
            "timing B3: cold={cold_ms:.2}ms edit_a1={a1_ms:.2}ms edit_a1000={a1000_ms:.2}ms total={:.2}ms",
            t_total.elapsed().as_secs_f64() * 1000.0
        );
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Entrypoint
// ---------------------------------------------------------------------------

pub fn run(
    workload: BenchWorkload,
    threads: Option<usize>,
    timing: bool,
) -> Result<bool, String> {
    let numeric = Processor::Amd
        .numeric_mode()
        .map_err(|e| format!("Processor::Amd numeric_mode: {e}"))?;

    match workload {
        BenchWorkload::B1 => run_b1(&numeric, threads, timing)?,
        BenchWorkload::B2 => run_b2(&numeric, threads, timing)?,
        BenchWorkload::B3 => run_b3(&numeric, threads, timing)?,
        BenchWorkload::All => {
            run_b1(&numeric, threads, timing)?;
            run_b2(&numeric, threads, timing)?;
            run_b3(&numeric, threads, timing)?;
        }
    }

    Ok(true)
}
