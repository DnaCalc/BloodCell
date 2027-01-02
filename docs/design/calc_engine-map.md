# `calc_engine` (Incremental + Runtime-Discovered DAG Engine) — Rust ↔ BloodCell Sync Map

- **Status:** Approved, Implemented (Chunk 4), & Synced to `a9b172f4` (Work Area 1b Wave S2 **E1–E22**)
- **Synced Rust Baseline:** `DnaCalc/DnaCalc` @ `a9b172f498785559a47d425cad347145cf8f7a57` (`master`, `2027-01-02`; synced from `df269046` / `487f6c21` / `278a68fb` / `77ec2d12`)
- **Blood Toolchain:** `v0.0.30`
- **Oracle Root Env Var:** `$DNACALC_ROOT` (default `../DnaCalc`; strictly read-only, never vendored)
- **BloodCell Target Package:** `pkg/calc_engine` (`namespace calc_engine`, `caps: []`, `test_caps: [.Env, .Fs, .Stdio, .Scheduler]`, `deps: [calc_value, calc_soft87, calc_syntax, calc_func, calc_fml, calc_doc_model]`, `test_deps: [verify]`, zero `unsafe`, zero FFI, WASM32-clean)
- **Companion Pre-Code Audit:** [`docs/design/calc_engine-audit.md`](calc_engine-audit.md)
- **Diff Command for Future Syncs:**
  ```bash
  git -C "$DNACALC_ROOT" log a9b172f498785559a47d425cad347145cf8f7a57..HEAD -- \
    crates/calc-engine \
    crates/calc-doc-model
  ```

This map establishes a 100% complete, zero-omission correspondence between every `.rs` file in `crates/calc-engine/src/` (`43` files including Wave R4's `table_waits.rs`), `crates/calc-doc-model/src/` (`34` files), and `crates/calc-engine/tests/` (`7` `.rs` files + `7` capture workbooks / `1,719` targets) and every BloodCell file in `pkg/calc_engine/` (`21` production/manifest files including `table_waits.blood` + `13` test/verify/bench files including `sync_r4_tests.blood` and `sync_d2b_tests.blood`) plus Chunk 4 parity-harness files.

---

## 1. Complete 100% Rust → BloodCell File Mapping

### 1.1 `crates/calc-engine/src/` (`42` Files, `39,221` LOC) → `pkg/calc_engine/`

Blood packages share a flat `namespace calc_engine` across sibling `.blood` files, so Rust's `src/lib.rs` re-export facade is unnecessary and `recalc.rs`'s 11,613-LOC monolith is split into 3 cohesive files (`recalc_plan.blood`, `recalc.blood`, `recalc_parallel.blood`).

| # | Rust `$DNACALC_ROOT` File | LOC | BloodCell File (`pkg/calc_engine/`) | Primary Symbols & Structural Notes |
|---:|---|---:|---|---|
| — | `crates/calc-engine/Cargo.toml` | — | `package.blood` *(+ `workspace.blood`)* | `caps: []`, `test_caps: [.Env, .Fs, .Stdio, .Scheduler]`, `deps: [calc_value, calc_soft87, calc_syntax, calc_func, calc_fml]`, `test_deps: [verify]`. Register `"pkg/calc_engine"` in `workspace.blood`. |
| 1 | `crates/calc-engine/src/lib.rs` | 174 | *(flat `namespace calc_engine`)* | No `lib.rs` re-export shim in Blood (**B3-6**); downstream callers use `calc_engine.*` directly. |
| 2 | `crates/calc-engine/src/graph.rs` | 1,360 | `graph.blood` | `Prerequisite` (`Name`, `Cell`, `Area`, `AxisValue`, `SheetSpan`), `AxisInterval`, `SheetSpan`, `Rect` (`wide`, `line`, `grown_to`), 8×8 leveled spatial block index (`LEVELS = 8`, `std.BitSet64`, packed `u64` `BlockKey`, compact sorted `Vec<(Rect, NodeSet)>` + `std.BTreeMap<Rect, NodeSet>` overflow `> 64` mutated via owned `remove` → mutate → `insert` and range-scanned via `for_each_range` + `std.Bound<Rect>`, block-indexed `readers_of_area`, `larger_group`), `ReadGroup`, `ReverseIndex`, `NodeSet` (**B2-4**). |
| 3 | `crates/calc-engine/src/spill.rs` | 601 | `spill.blood` | `Spill`, `SpillOutcome`, `extent_of`, `spill_of`, `fill_of` (`FILL_LIMIT = 1 << 24`), `shown`, `beside_anchor`, `merge_blocks`, `AreaIndex<K>` (`ROW_BLOCK = 64`, `COLUMN_BLOCK = 4`, `MAX_BLOCKS = 64`), `SpillIndex`, `Footprints`. |
| 4 | `crates/calc-engine/src/written.rs` | 120 | `written.blood` | `Written` 3-level per-column write-version tree (`SHIFT = 6` → 1, 64, 4,096 rows) + multi-cell `areas` map. |
| 5 | `crates/calc-engine/src/random.rs` | 146 | `random.blood` | Bit-exact `evaluation_seed`, `RandomStream` (`splitmix64` + `fnv1a64` over 20-byte key with 4 trailing `0u8`, `@overflow(wrap)`), `RecordedRandom`, `RandomDrawEvidence`, `MAX_RECORDED_RANDOM_DRAWS = 1024`. |
| 6 | `crates/calc-engine/src/lines.rs` | 169 | `lines.blood` | Per-recalc shared exact lookup `LineIndex` (`dc-69lqt`) & exact-area `RunningSum` (`dc-flmmy`) caches (`MOST_CELLS = 1 << 22`, `MOST_LINES = 1 << 16`, `SHORT = 16`, `MOST_BLANKS = 32`); delegates directly to `calc_func.{LineIndex, RunningSum}`. |
| 7 | `crates/calc-engine/src/span_memo.rs` | 467 | `span_memo.blood` | `SpanMemo`, `SpanSummary`, `SpanView`, `SHARED_CELLS = 32`, `SHARED_VISITS = 16`, `PIECE_ROWS = 32`, `MOST_PIECES = 1 << 14`, `MOST = 1024`, `drop_meeting` (**B3-5**). |
| 8 | `crates/calc-engine/src/result.rs` | 645 | `result.blood` | `CalcTick`, `Calculation`, `NotModeled` (`publishable` admitting `is_excel_overflow()`), `FormulaResult` (`Calculated`/`FileCached`/`NotModeled`), `ValueChange`, `SpillChange`, `ResultDifference`, `ResultDifferences`, `SpillDifferences` (`LIMIT = 65_536`), `ValueDelta`. |
| 9 | `crates/calc-engine/src/results.rs` | 229 | `result.blood` | Dense slot-indexed published `FormulaResult` storage + `orphans` map + `ResultStorageStats` (eliminates `Weak<CompiledPlan>` column indirection, **B3-3**). |
| 10 | `crates/calc-engine/src/contract.rs` | 2,179 | `contract.blood` | `CalcCommandId`, `CalcPassId`, `InvocationId`, `CalcScope`, `EvalSelection`, `RequirementState`, `SpanVersions`, `ReadSpan`, `AbsenceProof`, `ReadCertificate`, `ResultStamp`, `AdmissionReceipt`, `CompletionReceipt`, `CalcEvent`, `ContractState`, `NodeCut`, `certificate_valid_at`, `reads_unchanged_at`, `walk_span`, `pieced_span` (**B3-2**). |
| 11 | `crates/calc-engine/src/schedule_trace.rs` | 79 | `contract.blood` | Replaced by compile-time `pub service RecalcTrace default RecalcTrace.Null`, `RecalcTrace.Capture` (`Shared<Mutex<Vec<TraceEvent>>>` + `RecalcTraceControl`), `ScheduleStep` (**B2-2**). |
| 12 | `crates/calc-engine/src/work_count.rs` | 93 | `contract.blood` | `SpillWork` & `GrowthWork` counters routed through `RecalcTrace` / explicit counters (no TLS globals, **B2-2**). |
| 13 | `crates/calc-engine/src/state.rs` | 2,861 | `state.blood` | `EngineState`, `calc_value.IdAllocator<NodeId>` (exact LIFO `(slot, generation)` authority, `acceptance.rs:1025-1044`) + `std.SlotMap<FormulaNode>` (`slot_to_key: Vec<Option<SlotMap.Key<FormulaNode>>>`) paired with lockstep-`swap_remove`d `NodeMeta.SoA` (`@derive(std.SoA)`, capturing `nodes.index_of(key)` before `nodes.remove(key)`, **B2-3**), `AnchorIndex`, `Bindings`, `ArrayRole`, `set_dynamic` (epoch fast-path + `no_longer_read`), `with_file_caches`, `set_calc_chain`, `stale`, `volatile_cone`, `circular_cells`, `circular_reported`, `Validation`, minimal `PivotResults` stub. |
| 14 | `crates/calc-engine/src/slots.rs` | 248 | `state.blood` | `Slots<T>` sparse/dense helper; `SlotCut<T>` simplified to compact requirement snapshot (**B3-2**, **B3-4**). |
| 15 | `crates/calc-engine/src/linked.rs` | 258 | `state.blood` | `LinkedWorkbookSnapshot`, `LinkedInputStamp`, `LinkedWorkbooks`, `set_linked_workbook`. |
| 16 | `crates/calc-engine/src/external.rs` | 168 | `state.blood` | `AsyncReturns` owner-side async return authority, `representation_eq` duplicate detection, conflict tombstones. |
| 17 | `crates/calc-engine/src/pinned.rs` | 169 | `state.blood` | `PinnedCalculation` isolated save-time recalculation (`tables_deferred = false`, preserves `user_view`). |
| 18 | `crates/calc-engine/src/edit.rs` | 1,335 | `edit.blood` | `prepare_edit`, `commit_edit`, `abort_edit`, **`linear struct PreparedEngineChange`** (compile-time linearity replacing Rust `Drop` — releases reserved `NodeId`s on abort, **B2-3**, **B3-4**), `NodeChange`, `InputSeed` (`Name`/`Cell`/`Rewrite`/`Area`/`Spill`), `PrepareError`, `CommitReceipt`, `structural_moves`, `rounded_again`, `iteration_changed` dirtying of `cycle_members`. |
| 19 | `crates/calc-engine/src/read.rs` | 3,559 | `read.blood` | `SnapshotCatalog`, `BoundarySnapshot`, `Progress`, `NodeStanding`, `SheetRead.Live` (`fails { EvalWait }`, explicit footprint logging on `search_line`/`shared_sum` fast paths — **Risk R2**), `CachedReadLease`, `resolve_reference_text`, `unbound_sheet_names`, `HostFacts` bridge, spill/array overlays (**B2-1**, **B3-1**). |
| 20 | `crates/calc-engine/src/data_table.rs` | 1,070 | `data_table.blood` | 1D/2D what-if `{=TABLE(...)}`, `AffectedSets` (`MEMBERS = 1 << 21`), `WhatIf` mutable struct + iterative `DEPTH = 16` trampoline (**B2-8**), `SheetRead.WhatIf`, `tables_deferred`. |
| 21 | `crates/calc-engine/src/structural.rs` | 517 | `structural.blood` | `ReferenceRewriter` delegating to `calc_fml.ref_transform`, `unbound_sheets` (`dc-s2nf4`), `lose_table`, `MoveSheet` pre-move order, relocate/move/copy/shift/R1C1/A1 notation helpers. |
| 22 | `crates/calc-engine/src/name_change.rs` | 554 | `structural.blood` | `valid_defined_name`, `mentions_name`, `cell_name_uses`, atomic `prepare_name_change` (100k source cap; rewrites cells, defined names, conditional rules via `ConditionalRuleSource` stub, and data validations via `Validation` stub). |
| 23 | `crates/calc-engine/src/detached.rs` | 679 | `detached.blood` | `DetachedReadPolicy`, `DetachedEvaluationContext`, `DetachedFormula`, `TablesUsed`, `SheetRead.Detached`, `observe_conditional`. |
| 24 | `crates/calc-engine/src/detached_name.rs` | 421 | `detached.blood` | `SelectedName` (`__DnaCalcNameInspection`), `stable_name_source`, `analyze_name`, `compile_name*`, `dependency_spellings`. |
| 25 | `crates/calc-engine/src/detached_work.rs` | 406 | `detached.blood` | `NameCalculationWork` stepped continuation for effectful selected-name evaluation. |
| 26 | `crates/calc-engine/src/detached_inspection.rs` | 168 | `detached.blood` | `FormulaInspection` (F9 / Evaluate Formula trace with matched `RandomStream`, refuses user UDFs). |
| 27 | `crates/calc-engine/src/text_match.rs` | 121 | `detached.blood` | Excel `*`, `?`, `~` wildcard pattern matcher (`matches`, `same`, `tokens`, `literal_pattern`). |
| 28 | `crates/calc-engine/src/random_workbook.rs` | 311 | `recalc_tests.blood` | `#[cfg(test)]` deterministic `RandomWorkbook` generator ported directly into test suite. |
| 29 | `crates/calc-engine/src/recalc.rs` *(binding, closure, topo, Tarjan SCC, sweep, volatile cone)* | ~3,900 | `recalc_plan.blood` | `bind()` (caches `FormulaInstance` per node + `PlanCache` dedup — **Risk R3**), `prerequisites`, `Closure`, `cone_closure`, `CLOSURE_EDGE_LIMIT = 1 << 27`, `std.Worklist` BFS/DFS (**B2-5**), `ReadersCache`, `Levels`, iterative Tarjan SCC `order_with_cycles`, `Sweep` & `sheet_ranks`. |
| — | `crates/calc-engine/src/recalc.rs` *(lifecycle, eval, waits, cycles, iteration, spill/rewave, reuse)* | ~6,500 | `recalc.blood` | `begin_recalc*`, `supersede_recalc*`, `step`, `publish_ready`, `finish`, `defer`/`resume_cycle`, `keep`, `next_pass`/`change_between`, `next_wave`/`skip_repeats`, `MAX_WAVES = 32`, `MAX_SIZING_EVALUATIONS = 8`, `place_value`/`collision`, `unchanged`/`same_value_since`, `round_cell_result`, `provide { std.mem.Arena }` wave scratch (**B2-6**). |
| — | `crates/calc-engine/src/recalc.rs` *(mod `parallel`, L2980–3400)* | ~1,213 | `recalc_parallel.blood` | Level partitioning with array-formula serial barriers, `needs { std.tasks.Tasks }`, `par_map_dynamic` (`CHUNK = 32`) / `par_for_chunks_mut` over `Shareable` immutable snapshot (`from {}` closures locally `provide` their own `calc_soft87.Fpu` for active `Processor`, `RecalcTrace.Null`, `std.mem.Arena`, and `calc_fml` layers with thread-local `EvalScratch`/`ReadTraceLog`/`SpanMemo` — **Risk R4**, **B2-7**), deterministic serial-order merge & replay. |
| 30 | `crates/calc-engine/src/pivot/aggregate.rs` | 251 | *Deferred to Campaign 2 (stub in `state.blood`)* | Pivot aggregations; `0` pivots in all `89,861` captures (**B3-6**). |
| 31 | `crates/calc-engine/src/pivot/axis.rs` | 2,814 | *Deferred to Campaign 2 (stub in `state.blood`)* | Pivot axis/subtotal/running-total layout (**B3-6**). |
| 32 | `crates/calc-engine/src/pivot/filter.rs` | 609 | *Deferred to Campaign 2 (stub in `state.blood`)* | Pivot label/value/date/top-N filters (**B3-6**). |
| 33 | `crates/calc-engine/src/pivot/formula.rs` | 746 | *Deferred to Campaign 2 (stub in `state.blood`)* | Pivot calculated fields & items (**B3-6**). |
| 34 | `crates/calc-engine/src/pivot/index.rs` | 811 | *Deferred to Campaign 2 (`HostFacts` hook in `read.blood`)* | `GETPIVOTDATA` index resolution (`NotModelled` when absent, **B3-6**). |
| 35 | `crates/calc-engine/src/pivot/items.rs` | 348 | *Deferred to Campaign 2 (stub in `state.blood`)* | Pivot item ordering & subtotals (**B3-6**). |
| 36 | `crates/calc-engine/src/pivot/mod.rs` | 155 | *Collapsed-pivot stub in `state.blood` + `read.blood`* | Minimal `PivotResults` supporting collapsed-pivot `#SPILL!` for `kept_results.rs:320` (**B3-6**). |
| 37 | `crates/calc-engine/src/pivot/model.rs` | 568 | *Deferred to Campaign 2 (stub in `state.blood`)* | Data-model / OLAP pivot layout (**B3-6**). |
| 38 | `crates/calc-engine/src/pivot/plain.rs` | 969 | *Deferred to Campaign 2 (stub in `state.blood`)* | Plain worksheet pivot layout (**B3-6**). |
| 39 | `crates/calc-engine/src/pivot/records.rs` | 748 | *Deferred to Campaign 2 (stub in `state.blood`)* | Pivot source records & grouping (**B3-6**). |
| 40 | `crates/calc-engine/src/pivot/render.rs` | 237 | *Deferred to Campaign 2 (stub in `state.blood`)* | Pivot grid rendering (**B3-6**). |
| 41 | `crates/calc-engine/src/pivot/retained.rs` | 76 | *Deferred to Campaign 2 (stub in `state.blood`)* | Retained pivot cache helpers (**B3-6**). |
| 42 | `crates/calc-engine/src/pivot/slicers.rs` | 169 | *Deferred to Campaign 2 (stub in `state.blood`)* | Pivot slicer filtering & ordering (**B3-6**). |
| — | **Total `crates/calc-engine/src/` (`42` files)** | **39,221** | **`18` production/manifest files (`package.blood` + `17` engine `.blood`) + `recalc_tests.blood`** | **42/42 Rust files accounted for (`0` missing).** |

### 1.2 `crates/calc-doc-model/src/` (`34` Files, `16,223` LOC) → Calc Subset vs. Explicitly Omitted

| # | Rust `$DNACALC_ROOT` File | LOC | BloodCell Disposition | Notes |
|---:|---|---:|---|---|
| 1 | `crates/calc-doc-model/src/revision.rs` | 28 | `model_types.blood` | `AuthoredRevision` (`u64` + `checked_next`). |
| 2 | `crates/calc-doc-model/src/sheet.rs` | 125 | `model_types.blood` | `SheetKey`, `SheetKind`, `SheetName` (31 UTF-16 limit, forbidden chars, boundary `'`), `SheetVisibility`. |
| 3 | `crates/calc-doc-model/src/input.rs` | 281 | `model_types.blood` | `CellInput`, `FiniteNumber` (bit-exact `-0.0`), `CellText`, `FormulaText` (`form`, `explicit_form`, `unbound_sheets`, `block`). |
| 4 | `crates/calc-doc-model/src/cache.rs` | 87 | `model_types.blood` | `SourcePart`, `CachedValue`, `FileCached` (provenance-separated `<v>` cache). |
| 5 | `crates/calc-doc-model/src/formula_block.rs` | 210 | `model_types.blood` | `FormulaBlock`, `FormulaMembership` (shared formula template sharing). |
| 6 | `crates/calc-doc-model/src/definitions.rs` | 1,661 | `model_types.blood` | Calc subset: `ArrayKind`, `ArrayFormula`, `DataTableInputs`, `DataTable` (`CELL_LIMIT = 1 << 20`), `DefinedName`, `Table`, `RowHidden`, `UnloadedCell`, `ExternalBook`/`Sheet`/`Name`, `IterationSettings`, `merges`, `conditional_rules`, `validations`, `Definitions`. |
| 7 | `crates/calc-doc-model/src/axis_layout.rs` | 511 | `model_types.blood` | Minimal calc subset only: `rows_hidden_by_default(sheet)` and `lists_row(sheet, row)` for `SUBTOTAL`/`AGGREGATE` (`read.rs:2817-2824`). |
| 8 | `crates/calc-doc-model/src/pivot.rs` | 521 | `model_types.blood` | Minimal collapsed-pivot descriptor (`CollapsedPivot { area, collapsed }`) for `kept_results.rs:320` only. |
| 9 | `crates/calc-doc-model/src/cells.rs` | 669 | `model_root.blood` | Sparse per-sheet cell map with exact row-major iteration (`OccupiedCells` equivalent). |
| 10 | `crates/calc-doc-model/src/name_table.rs` | 753 | `model_root.blood` | `NameTable`, `NameNode`, `NameOrigin` (`SlotMap` + `Map<NameKey, NameId>` with monotonic `NameId`, `binding_version`, Unicode-folded scoped lookup, **B3-2**). |
| 11 | `crates/calc-doc-model/src/op.rs` | 476 | `model_root.blood` | Calc subset of `OpBatch`, `WorkbookOp` (incl. `SetConditionalRules`, `SetValidations`), `Axis`, `AxisChange`, `AxisEdit`, `SheetEdit`, `RetainedName`, `NameRestoration`. |
| 12 | `crates/calc-doc-model/src/root.rs` | 1,907 | `model_root.blood` | `ModelRoot`, `SheetEntry` (incl. `lotus_evaluation`), `apply`, `apply_structural`, `cell`/`cells`/`sheet_cells`, `revision`, `same_lineage`. |
| 13 | `crates/calc-doc-model/src/structural.rs` | 1,516 | `model_root.blood` | Calc subset: `StructuralChange`, `moved_position`, `moved_run`, `moved_cell`, `moved_area`, structural edit application on cells/arrays/data-tables/tables/merges/hidden-rows. |
| 14 | `crates/calc-doc-model/src/lib.rs` | 159 | *(flat `namespace calc_engine`)* | No re-export facade needed in Blood (**B3-6**). |
| 15 | `crates/calc-doc-model/src/layout.rs` | 812 | *Explicitly Omitted (Campaign 2)* | Skin layout (UI-only; never read by calculation). |
| 16 | `crates/calc-doc-model/src/drawing.rs` | 808 | *Explicitly Omitted (Campaign 2)* | Shapes, form controls, slicers (document/UI-only). |
| 17 | `crates/calc-doc-model/src/chart.rs` | 768 | *Explicitly Omitted (Campaign 2)* | Chart definitions (document/UI-only). |
| 18 | `crates/calc-doc-model/src/style.rs` | 749 | *Explicitly Omitted (Campaign 2)* | Cell styles/fonts/borders (calc formats arrive via `WorkbookFacts`). |
| 19 | `crates/calc-doc-model/src/wire/capability.rs` | 666 | *Explicitly Omitted (Campaign 2)* | Wire batch capability codec (host/sync-only). |
| 20 | `crates/calc-doc-model/src/wire/mod.rs` | 551 | *Explicitly Omitted (Campaign 2)* | Wire `encode_batch`/`decode_batch` (host/sync-only). |
| 21 | `crates/calc-doc-model/src/wire/value.rs` | 450 | *Explicitly Omitted (Campaign 2)* | Wire value codec (host/sync-only). |
| 22 | `crates/calc-doc-model/src/view_part.rs` | 424 | *Explicitly Omitted (Campaign 2)* | UI view part / trails. |
| 23 | `crates/calc-doc-model/src/review.rs` | 361 | *Explicitly Omitted (Campaign 2)* | Comments / review notes (UI-only). |
| 24 | `crates/calc-doc-model/src/pivot_groups.rs` | 320 | *Explicitly Omitted (Campaign 2)* | Pivot date/numeric grouping (host/doc-only). |
| 25 | `crates/calc-doc-model/src/table_names.rs` | 291 | *Explicitly Omitted (Campaign 2)* | Table column naming UI helpers. |
| 26 | `crates/calc-doc-model/src/wire/json.rs` | 278 | *Explicitly Omitted (Campaign 2)* | Wire JSON codec. |
| 27 | `crates/calc-doc-model/src/preset_geometry.rs` | 214 | *Explicitly Omitted (Campaign 2)* | Drawing shape geometry. |
| 28 | `crates/calc-doc-model/src/filter.rs` | 197 | *Explicitly Omitted (Campaign 2)* | AutoFilter UI criteria (calc hidden rows live in `Definitions.hidden_rows`). |
| 29 | `crates/calc-doc-model/src/page_setup.rs` | 189 | *Explicitly Omitted (Campaign 2)* | Print page setup. |
| 30 | `crates/calc-doc-model/src/header_picture.rs` | 97 | *Explicitly Omitted (Campaign 2)* | Print header/footer pictures. |
| 31 | `crates/calc-doc-model/src/sparkline.rs` | 55 | *Explicitly Omitted (Campaign 2)* | Sparklines. |
| 32 | `crates/calc-doc-model/src/scenario.rs` | 33 | *Explicitly Omitted (Campaign 2)* | What-if scenario document metadata. |
| 33 | `crates/calc-doc-model/src/validation.rs` | 32 | `model_types.blood` | Minimal formula-only stub (`Validation { areas, formula1, formula2 }`) for `name_change.rs` (`Source::Validation` + `WorkbookOp.SetValidations`). |
| 34 | `crates/calc-doc-model/src/conditional.rs` | 24 | `model_types.blood` | Minimal formula-only stub (`ConditionalRuleSource { areas, formulas, threshold_formulas, authored }`, `origin()`) for `name_change.rs` (`Source::Rule` + `WorkbookOp.SetConditionalRules`). |
| — | **Total `crates/calc-doc-model/src/` (`34` files)** | **16,223** | **`2` files (`model_types.blood`, `model_root.blood` covering `16` files / `8,960` LOC) + `18` omitted (`7,263` LOC)** | **34/34 Rust files accounted for (`0` missing).** |

### 1.3 `crates/calc-engine/tests/` (`7` `.rs` Files + `7` Captures) & Parity Harness Mapping

| Rust `$DNACALC_ROOT` Path | Size / Count | BloodCell File | Notes |
|---|---:|---|---|
| Inline unit tests in `graph.rs` (10), `spill.rs` (3), `written.rs` (1) | 14 tests | `pkg/calc_engine/graph_model_tests.blood` | Direct port of spatial index, running-total chain, spill, merge-block, `Written`, and `ModelRoot` tests. |
| Inline unit tests in `contract.rs` (5), `state.rs` (3), `slots.rs` (2), `span_memo.rs` (2), `result.rs` (1), `random.rs` (1), `external.rs` (1) | 15 tests | `pkg/calc_engine/state_contract_tests.blood` | Direct port of union-index invariant, `no_longer_read`, certificates, `SpanMemo`, `RandomStream`, `AsyncReturns`, `publishable` overflow tests. |
| Inline unit tests in `read.rs` (3), `data_table.rs` (4) + `structural`/`name_change`/`detached`/`text_match` tests | 7+ tests | `pkg/calc_engine/read_dt_tests.blood`, `pkg/calc_engine/structural_tests.blood`, `pkg/calc_engine/detached_tests.blood` | Direct port of `WorkbookReader`, `WhatIf` trampoline, `AffectedSets`, `ReferenceRewriter`, `valid_defined_name`, `DetachedFormula`, `text_match`. |
| Inline unit tests in `recalc.rs` (15) + `random_workbook.rs` (311 LOC) | 15 tests | `pkg/calc_engine/recalc_tests.blood` | Direct port of scheduler, cycle, Gauss-Seidel, rewave, and `RandomWorkbook` differential tests + `calc_engine_det` VM fiber tests. |
| `tests/acceptance.rs` (8,718 LOC, 85 tests) + `tests/fixtures/seven_cell.rs` (51 LOC) + `tests/fixtures/seven_cell_async.rs` (73 LOC) | 85 tests (`84` active + `1` ignored) | `pkg/calc_engine/acceptance_tests.blood` | Complete port of all 84 active acceptance tests + 7-cell SliceV1 & `Echo` async UDF fixtures. |
| `tests/engine_review.rs` (1,400 LOC) | 33 tests | `pkg/calc_engine/engine_review_tests.blood` | Complete port of all 33 review regression tests (`f1`/`f3`/`b1`/`b2`/`r1`–`r3`/`g1`–`g5`/`n1`/`n2`/`a3`/certificates). |
| `tests/kept_results.rs` (992 LOC, 16) + `tests/lookup_index.rs` (620 LOC, 10) + `tests/near_reads.rs` (198 LOC, 1) + `ENGINE_INVARIANTS.md` S1–S8 | 27 tests + S1–S8 | `pkg/calc_engine/engine_s1_s8_tests.blood` | Complete port of `kept_results` (16, incl. collapsed pivot `L320`), `lookup_index` (10), `near_reads` (12-seed × 6-round), and all 8 S1–S8 scenarios with `RecalcTrace.Capture`. |
| *(BloodCell-native formal verification)* | Exhaustive BFS + 5 mutants + Tape fuzz | `pkg/calc_engine/verify_model_tests.blood` | `pkg/verify` `Model<S,A>` + `Sut<S,A>` + `Spec.try_explore` (`explored.verdict is .Proved { .. }` & `explored.space.is_exhausted()`) + `Spec.conform` + `Spec.try_conform` + `verify.breaks` (`skip_no_longer_read`, `skip_spill_rewave`, `skip_volatile_closure`, `stale_dynamic_not_pruned`, `missing_cold_wait`, `.{ kind: .Some(.ConformDrift) }`) + `verify.assert_all_break` + `Tasks.Deterministic` VM tests + `(seed: u64, mut t: std.Tape)`. |
| *(BloodCell-native scale benchmarks & alloc budgets)* | B1–B3 + `@budget` | `pkg/calc_engine/bench_b1_b3.blood` | `pub fn bench_*` microbenchmarks (`blood bench --save chunk4`, zero `needs`/`fails` in signature) + `@budget(max_heap_allocs: 0)` private steady-state hot-path test wrappers. |
| `tests/captures/{dc_10y,dc_10y_iteration,dc_86f,dc_y2o,eng14-raw-nonfinite,eng15-overflow,l3}/oracle.capture.json` (+ 2 `delivery-lineage.json`) | 7 workbooks (`1,719` targets) | `tools/parity-driver-rust/src/{export_model,eval_dag,bench_engine,main}.rs` + `tools/parity_driver/{package.blood,wire.blood,main.blood,engine_captures.blood,engine_dag.blood,engine_bench.blood}` + `tools/parity-gate` | Updates `tools/parity_driver/package.blood` to add `.Scheduler` to `caps` & `test_caps` + `Dep { name: "calc_engine", source: .Path { path: "../../pkg/calc_engine" }, caps: [] }` (for `provide { std.tasks.PoolTasks }`); extends `export_model.rs` with `file_cached`/`calc_chain`/`merge`; runs `1,719/1,719` native BloodCell captures vs. Excel & Rust; runs S1–S8; runs 1,000-DAG `serial == parallel == Rust` differential fuzz; runs B1–B3 `blood profile --against`; adds 2 planted engine faults; keeps `--quick-status --milestone chunk4` `< 25s` and tail `<= 1,500 B`. |

---

## 2. Intentional Blood-Native Structural Differences (For Future Rust Diffs)

When translating future upstream commits from `git log 487f6c21b10b0bd94f058cc0533047cc2b9bef87..HEAD -- crates/calc-engine crates/calc-doc-model`, apply these exact rules:

| Rust Pattern in `DnaCalc` | BloodCell `pkg/calc_engine` Equivalent | Translation Rule for Future Commits |
|---|---|---|
| `WorkbookReader` `&mut dyn ReferenceReader` + `Cell<Option<(CellKey, NodeId)>>` `uncomputed` out-param | `layer SheetRead.Live` (`fails { EvalWait }`) + `SheetRead.TraceWith` (`read.blood`) | Any new pending-producer wait raises `fail calc_fml.EvalWait { target }` directly; lazy reads use `read_area_lazily` (no `fails`). Always log dynamic footprint on `search_line`/`shared_sum` fast paths. |
| `#[cfg(feature = "schedule-trace")]` TLS + `&mut dyn ReadObserver` + `SharedObserver` | `pub service RecalcTrace default RecalcTrace.Null` / `RecalcTrace.Capture` (`contract.blood`) | Add new scheduler/read telemetry events as methods on `RecalcTrace` (empty no-op in `.Null`). |
| `IdAllocator<NodeId>` + `Vec<Option<FormulaNode>>` + `BySlot<T>` + `Drop` `PreparedEngineChange` | `calc_value.IdAllocator<NodeId>` + `std.SlotMap<FormulaNode>` (`slot_to_key`) + lockstep `NodeMeta.SoA` (`@derive(std.SoA)`) + `linear struct PreparedEngineChange` (`state.blood`, `edit.blood`) | Keep `IdAllocator<NodeId>` as the LIFO `(slot, generation)` authority (`acceptance.rs:1025-1044`); capture `nodes.index_of(key)` before `nodes.remove(key)` to call `meta.swap_remove(idx)` in lockstep; consume `PreparedEngineChange` via `commit_edit` or `abort_edit` (releasing reserved `NodeId`s on abort). |
| `HashMap<BlockKey, BTreeMap<Rect, NodeSet>, BlockHasher>` | Packed `u64` `BlockKey` + `std.BitSet64` + sorted `Vec<(Rect, NodeSet)>` (`std.BTreeMap<Rect, NodeSet>` overflow `> 64`) (`graph.blood`) | Keep `LEVELS = 8` `(16 << 2*h) × (4 << 2*w)` and `Rect::line()`/`larger_group()` ordering identical; mutate `BTreeMap` entries via owned `remove` → mutate → `insert` and scan via `for_each_range` + `std.Bound<Rect>`; area queries iterate intersecting blocks. |
| `stack: Vec<NodeId>` + `Slots<()>` visited loops | `std.Worklist` + `std.BitSet` (`recalc_plan.blood`) | Route new graph closure traversals through `std.Worklist`. |
| Per-wave heap `Vec` temporaries | `provide { std.mem.Arena }` + `std.slice.new<T>` (`recalc_plan.blood`, `recalc_parallel.blood`) | Allocate wave-local scratch arrays inside `provide { std.mem.Arena }` (never return arena slices past wave exit). |
| `std::thread::scope` + `OnceLock` + `AtomicUsize` | `needs { std.tasks.Tasks }` + `par_map_dynamic` / `par_for_chunks_mut` (`recalc_parallel.blood`) | `from {}` closures cannot inherit outer `needs`, so locally `provide` `calc_soft87.Fpu` (for active `Processor`), `RecalcTrace.Null`, `std.mem.Arena`, and `calc_fml` layers per worker; keep `pkg/calc_engine` `caps: []` (`test_caps` includes `.Scheduler`), add `.Scheduler` to `tools/parity_driver/package.blood`, and verify under `Tasks.Deterministic` on `--engine vm` first. |
| `Results` `Weak<CompiledPlan>` column grouping & `SlotCut<T>` 4-level `Arc` trie | Dense slot-indexed `FormulaResult` table (`result.blood`) & compact requirement snapshot (`contract.blood`) | Apply observable `FormulaResult`/`ValueDelta`/`RequirementState` changes directly without pointer-grouped column plumbing. |
| `crates/calc-engine/src/recalc.rs` (11,613-LOC monolith) | `recalc_plan.blood` + `recalc.blood` + `recalc_parallel.blood` | Route binding/closure/Tarjan/sweep diffs to `recalc_plan.blood`, scheduler/wait/cycle/iter/rewave diffs to `recalc.blood`, parallel level/barrier diffs to `recalc_parallel.blood`. |

---

## 3. Existing BloodCell Primitives Workers MUST Reuse (Do NOT Re-Implement)

| Upstream Package | File(s) | Verified Symbols to Call Directly |
|---|---|---|
| **`pkg/calc_value`** | `grid.blood`, `id.blood`, `value.blood`, `name_case.blood`, `numeric.blood` | `CellKey`, `GridArea`, `SheetId`, `NameId`, `TableId`, `NodeId`, `IdAllocator`, `NameScope`, `NameKey`, `CalcValue`, `CoreValue`, `CalcArray`, `ExcelText`, `ReferenceLike`, `WorksheetErrorCode`, `CalcValue.excel_overflow_number`, `CalcValue.is_excel_overflow`, `representation_eq`, `workbook_names_equal`, `fold_workbook_name`, `Processor`, `NumericMode`. |
| **`pkg/calc_soft87`** | `fpu.blood`, `float_status.blood` | `service Fpu` (`SoftAmdFpu`, `SoftIntelFpu`), `FloatStatus`. |
| **`pkg/calc_syntax`** | `dialect.blood`, `parser.blood`, `unparser.blood` | `FormulaForm`, `TemplatePlacement`, `SemanticTemplateKey`, `parse_formula`, `unparse`. |
| **`pkg/calc_func`** | `lookup_index.blood`, `services.blood`, `cube.blood` | `LineIndex`, `Indexed`, `lookup_plain_text`, `lookup_exact_key_number`, `ExactLookupKey`, `RunningSum`, `HostFacts`, `RandomSource`, `WeekState`, `ConditionalObserver`, `Collation`, `CubeProvider`, `PivotLookup`, `SubtotalExclusions`. |
| **`pkg/calc_fml`** | `sheet_read.blood`, `plan.blood`, `refops.blood`, `compile.blood`, `run.blood`, `run_bridges.blood`, `ref_bind.blood`, `ref_transform.blood`, `ref_template.blood`, `ref_alike.blood`, `ref_tracked.blood`, `callable.blood`, `rtd.blood` | `EvalWait`, `service SheetRead`, `SheetRead.TraceReads`, `SheetRead.TraceWith`, `ReadTraceLog`, `ReadTraceControl` (`ReadTraceControl.Null`), `SpillCheck` (`SpillCheck.None`), `ReadRequest`, `FactRead`, `AreaSum`, `LineSearch`, `SpillExtent`, `CellRun`, `FormulaEvaluationContext`, `CompiledPlan` (all static engine queries: `references`, `own_row_references`, `place_only_references`, `provisional_references`, `unread_reference_arguments`, `volatile`, `reads_volatile_inputs`, `name_bindings`, `callable_bindings`, `follows_from_reads`, etc.), `PlanCache`, `FormulaInstance`, `EvalScratch`, `EvalObserver` (`EvalObserver.Null`), `NodeRecorder`, `compile*`, `evaluate`, `evaluate_or_suspend`, `evaluate_slice` (`run.blood:568, 609, 640`), `EvalContinuation`, default layers & bundles in `run_bridges.blood` (`ReferenceCatalog.Empty`, `RtdCut.Null`, `RtdConnector.Null`, `UserFunctionHost.Null`, `UserFunctions.Null`/`.FromTable`/`.FromTableWithDiagnostics`, `UserEffectsSink.Null`/`.WithEffects`, `ReferenceHandlesService.Null`/`.WithView`, `CachedSheetRead.None`, `FmlBridgeControl.Null`/`.Live`, `FmlCellReader`, `FmlHostFacts`, `FmlReferenceText`, `FmlWeekState`, `FmlCallables`, `EvalBridgeState`, `UserCallContext`, plus `pub bundle DefaultEvalAuxServices` / `pub bundle DefaultEvalServices` at `run_bridges.blood:374, 388` for standalone defaults), `service ReferenceCatalog`, `ref_transform.*`, `template_key`, `Relocator`, `ReferenceTracker`, `CallableTable`, `RtdLedger`. |

---

## 4. Strictly Disjoint 4-Worker Phase B Ownership Partition

All `20` production/manifest files and `11` test/verify/bench files in `pkg/calc_engine/` plus `tools/` harness updates are partitioned across **4 concurrent Workers (`<= 4`) with ZERO file overlap**:

### 4.1 Phase B1 — Core Package Construction (`20` Production/Manifest Files + `6` Unit Test Files)

| Worker | Owned Production Files (`pkg/calc_engine/`) | Owned Unit Test File | Rust Volume | Scope Summary |
|---|---|---|---:|---|
| **Worker 1** *(Model Subset, Graph & Spatial Indices)* | `package.blood` *(+ `workspace.blood` member)*, `model_types.blood`, `model_root.blood`, `graph.blood`, `spill.blood`, `written.blood` *(6 files)* | `graph_model_tests.blood` *(14+ unit tests)* | ~11,041 LOC *(distilled ~4k Blood)* | Calc-relevant `calc-doc-model` subset (`16` files incl. formula-only `ConditionalRuleSource` & `Validation` stubs: `ModelRoot`, `Definitions`, `NameTable`, `OpBatch`, `moved_*`, `apply_structural`), 8×8 leveled spatial block index (`BTreeMap` `remove`→mutate→`insert` + `std.Bound`) + `Rect::line`/`larger_group`/`ReadGroup`, `spill` (`FILL_LIMIT`, `merge_blocks`, `AreaIndex`), 3-level `Written`. |
| **Worker 2** *(State, Results, Contracts, Caches, PRNG & Edits)* | `random.blood`, `lines.blood`, `span_memo.blood`, `result.blood`, `contract.blood`, `state.blood`, `edit.blood` *(7 files)* | `state_contract_tests.blood` *(15 unit tests)* | ~8,850 LOC | Bit-exact `RandomStream`, `Lines` exact lookup + exact-area `RunningSum` cache, `SpanMemo`, `FormulaResult`/`ValueDelta` (`is_excel_overflow`), `ContractState`/`ReadCertificate`/`RecalcTrace` service, `EngineState` (`calc_value.IdAllocator<NodeId>` + `std.SlotMap<FormulaNode>` + lockstep `NodeMeta.SoA` + `with_file_caches` + `no_longer_read` + `Linked`/`AsyncReturns`/`Pinned`/collapsed-pivot stub), `prepare_edit`/`commit_edit`/`abort_edit` + `linear struct PreparedEngineChange`. |
| **Worker 3** *(Reader, Data Tables, Structural Rewriting & Detached)* | `read.blood`, `data_table.blood`, `structural.blood`, `detached.blood` *(4 files)* | `read_dt_tests.blood`, `structural_tests.blood`, `detached_tests.blood` *(7+ unit tests)* | ~7,495 LOC | `SnapshotCatalog`, `Progress`, `SheetRead.Live` (`fails { EvalWait }`, footprint logging on `search_line`/`shared_sum`), `WhatIf` (`DEPTH = 16` trampoline, `AffectedSets`, `tables_deferred`), `ReferenceRewriter` + `name_change` (cells, names, conditional rules, validations), `DetachedFormula`/`FormulaInspection`/`NameCalculationWork`/`text_match`. |
| **Worker 4** *(Recalc Scheduler, Iteration, Rewave & Parallel Waves)* | `recalc_plan.blood`, `recalc.blood`, `recalc_parallel.blood` *(3 files)* | `recalc_tests.blood` *(15 unit tests + `RandomWorkbook` + `calc_engine_det`)* | ~11,924 LOC | `bind` (cached `FormulaInstance`), `Closure`/`cone_closure`/`CLOSURE_EDGE_LIMIT`/`std.Worklist`, Tarjan SCC, `Sweep` Gauss-Seidel iteration, `begin_recalc*`/`step`/`publish_ready`/`finish`, `EvalWait` parking/wakeup, circular hold `keep()`, spill sizing (`8`) & `before ∪ after` rewave (`32`), kept-result reuse, `Tasks` parallel waves w/ array-formula serial barriers & worker-local `provide` (`from {}`). |
| **Phase B1 Total** | **`20` files (`0` overlap)** | **`6` unit test files (`51+` tests)** | **39,310 LOC** | Full `pkg/calc_engine` passes `blood check && blood lint && BLOOD_NO_VERDICT_CACHE=1 blood test`. |

### 4.2 Phase B2 — Upstream Test Suites, Formal Verification, Benchmarks & Parity Harness (`5` Test/Bench Files + `tools/`)

Once Phase B1 compiles and passes all inline unit tests, Phase B2 executes with **4 strictly disjoint Workers**:

| Worker | Owned Files (Strictly Disjoint) | Deliverable & Hard Exit Gate |
|---|---|---|
| **Worker 1 (B2)** *(Acceptance & Review Suites)* | `pkg/calc_engine/acceptance_tests.blood`, `pkg/calc_engine/engine_review_tests.blood` | Ports `acceptance.rs` (`84` active tests + `fixtures/seven_cell.rs` + `fixtures/seven_cell_async.rs`) and `engine_review.rs` (`33` tests). |
| **Worker 2 (B2)** *(S1–S8, Kept Results, Lookup Index & Near Reads)* | `pkg/calc_engine/engine_s1_s8_tests.blood` | Ports `ENGINE_INVARIANTS.md` **S1–S8** (with `RecalcTrace.Capture`), `kept_results.rs` (`16` tests incl. collapsed pivot `L320`), `lookup_index.rs` (`10` tests), and `near_reads.rs` (12-seed × 6-round randomized differential test). |
| **Worker 3 (B2)** *(Model Checking, Mutation Gate, Fuzz & Benchmarks)* | `pkg/calc_engine/verify_model_tests.blood`, `pkg/calc_engine/bench_b1_b3.blood` | Exhaustive `pkg/verify` `Model<S,A>`/`Spec.try_explore` (`explored.verdict is .Proved { .. }` & `explored.space.is_exhausted()`)/`Spec.conform` + `Spec.try_conform` + `verify.breaks` (`5` planted graph mutants all `Caught`, `.{ kind: .Some(.ConformDrift) }`) + `verify.assert_all_break` + `Tasks.Deterministic` VM tests + `(seed: u64, mut t: std.Tape)` fuzzer + B1–B3 `bench_*` (`blood bench --save chunk4`) + `@budget(max_heap_allocs: 0)` private steady-state hot-path test wrappers. |
| **Worker 4 (B2)** *(Parity Drivers & Gate Integration)* | `tools/parity-driver-rust/src/{export_model.rs, eval_dag.rs, bench_engine.rs, main.rs}`, `tools/parity_driver/{package.blood, wire.blood, main.blood, engine_captures.blood, engine_dag.blood, engine_bench.blood}`, `tools/parity-gate` | Updates `tools/parity_driver/package.blood` to add `.Scheduler` to `caps` & `test_caps` + `Dep { name: "calc_engine", source: .Path { path: "../../pkg/calc_engine" }, caps: [] }` (enabling `provide { std.tasks.PoolTasks }` while `pkg/calc_engine` stays `caps: []`), extends `export_model.rs` (`file_cached`, `calc_chain`, `merge`), implements `eval-engine-captures` (**`1,719/1,719`**, `0` diffs vs. Excel & Rust), `eval-s1-s8` (`8/8`), 1,000-DAG `eval-dag` (`serial == parallel == Rust`, `0` diffs), B1–B3 `bench-engine` (`blood profile --against`), 2 planted engine faults, and `--milestone chunk4` / `--quick-status --milestone chunk4` (`< 25s`, tail `<= 1,500 B`). |

---

## 5. Wave R4 Sync Additions (`77ec2d12` → `278a68fb4147d0d954cb6c0c8b82d635f5a2d31e`)

| Rust `$DNACALC_ROOT` File / Feature | BloodCell File (`pkg/calc_engine/`) | Wave R4 Symbols & Notes |
|---|---|---|
| `crates/calc-engine/src/table_waits.rs` *(new in `c8ef5624b`)* | `table_waits.blood` *(new)* | `TableWaits`, `table_waits_watch`, `table_waits_touch`, `table_waits_touched`, `table_waits_settle` — volatile data-table input cell deferral. |
| `crates/calc-doc-model/src/{definitions,input,number_format}.rs` | `model_types.blood`, `model_root.blood` | `DataTable.deleted_flags`/`with_deleted`/`has_deleted_input`/`is_input_deleted` (**D1**), `FormulaText.settled_names`/`settled_name`/`with_settled_name` (**D2**), `number_format_like` & `builtin_number_format` matching all 55 rows of `number-formats-by-number.tsv` (**D3**). |
| `crates/calc-engine/src/read.rs` | `read.blood` | `SheetReadyRead.Live` (sparse `area_outcome_from_runs`), `HostFactsTried` wrapping layer, `own_cells` & `tried` on `LiveReadContext`, `live_subtotal_exclusions` spilled-subtotal & tried-input handling, `EngineHostFacts.formula_text` settled `@` preservation, `check_spill_placement` fixed legacy array & retired file dynamic array rules (**E4, E5, E8, E10, E11, E12**). |
| `crates/calc-engine/src/data_table.rs` | `data_table.blood` | Sequential `before_cells` trial walk, per-cell `RAND()` seed, `#REF!` on deleted/array inputs, `#SPILL!` on blocked table formula, `HostFactsTried`, `WhatIf` `subtotal_exclusions` (**E8**). |
| `crates/calc-engine/src/{recalc.rs, state.rs, edit.rs, spill.rs, structural.rs, contract.rs}` | `recalc.blood`, `state.blood`, `edit.blood`, `spill.blood`, `structural.blood`, `contract.blood` | `starting_value` (`""` for `.None`, `0.0` for `.NotModeled`) (**E1**), `set_environment_from_now_on` (**E2**), `EvalSelection.SinglePass` + `divides_cycles` (**E3**), `dynamic_prerequisites` `cell_count() > 1` dedup (**E6**), `calc_value.f64_larger` (**E7**), `SpillIndex.insert_apart` + `cached_arrays` + `show_held`/`spills_changed`/`mark_valueless_pending` (**E9**), `finish` `left_alone` (**E10**), `EngineState.name_lookups` (**E11**), `cell_by_cell` + `CellAttempt.Kept` + `keep_circular` `cached_arrays`/`#SPILL!` + `only_other_formulas_block` + `work.kept_spread` (**E12**), `SetHiddenRows` selective invalidation + `reads_only_spills_from_above` (**E13**), dynamic `wave_limit(state)` (`32..=1024`) (**E14**), `iteration_changed` skipping `cycle_unmet` (**E15**), `prepare_edit_showing` + `shown_rounded` (**E16**), `SetTables` spill blocking over blanks (**E17**), `reach_new_rows` `:` check + `relocate_formula_sorted` (**E18**). |
| Wave R4 regression tests (`acceptance.rs`, `kept_results.rs`, `engine_review.rs`, `number-formats-by-number.tsv`) | `sync_r4_tests.blood` *(new, 17 tests)*, `acceptance_tests.blood`, `engine_review_tests.blood`, `recalc_tests.blood` | Covers all 21 Wave R4 items (`D1–D3`, `E1–E18`) + Guardrails `G1`, `G2`, `G4` + `CellAttempt.Kept` regression. |

---

## 6. Deliverable 2b Wave 2b-3 Sync Additions (`278a68fb` → `487f6c21b10b0bd94f058cc0533047cc2b9bef87`)

| Rust `$DNACALC_ROOT` File / Feature | BloodCell File (`pkg/calc_engine/` + `tools/`) | Wave 2b-3 Symbols & Notes |
|---|---|---|
| `crates/calc-doc-model/src/definitions.rs:1455-1462` (`c1ebf99a3`) | `model_types.blood`, `model_root.blood`, `tools/parity_driver/engine_captures.blood` | Minimal Campaign 1 `AutoFilter { area, columns, filtered_rows }` (`arrows_alone`), `Table.filter: Option<AutoFilter>` (`G2b-1`), `WorkbookOp.SetAutoFilter`, `Definitions.{filters, auto_filter, set_auto_filter, hidden_rows_count_as_filtered}`, structural `move_auto_filter` (**D2b-1**, **G2b-4**). |
| `crates/calc-engine/src/state.rs:516-520,1982-1985,2380-2392` (`a5c960faf`, `f72e36b3f`, `7b845bb04`) | `state.blood` | `EngineState.{filter_left, filter_reach, filter_goes, filter_reaches}` (initialized in `new` and preserved in `snapshot_for_save`), `rebuilt_holding_results` preserving `entered` (**E2b-1**, **E2b-4**). |
| `crates/calc-engine/src/read.rs:3130-3135,3375-3377` (`c1ebf99a3`, `a5c960faf`, `7b845bb04`) | `read.blood` | Lossless `AutoFilter.filtered_rows` union + `hidden_rows_count_as_filtered \|\| filter_left == .Some((sheet, true))` in `live_subtotal_exclusions` (**E2b-1**, **G2b-4**); Unicode `HostFacts.sheet_named` via `catalog_sheet_named` (**E2b-2**). Deviations **#3, #4, #5** untouched (**G2b-7**). |
| `crates/calc-engine/src/edit.rs:706-713,986-1135` (`c1ebf99a3`, `a5c960faf`, `f72e36b3f`) | `edit.blood` | `last_used_column` (via `sheet_cells_all` + `spills` + `cached_arrays` + `filter_reach`), `readers_of_rows`, `EngineState.rows_hidden_again` (with `dirty_closure`), `EngineState.filter_applied_again`, `rows_shown_otherwise` (`SetAutoFilter`/`SetTables` with `below_header` and `last_used_column`) (**E2b-1**, **G2b-4**). |
| `crates/calc-engine/src/recalc.rs:1651-1655,9666-9683,9724-9860` (`a5c960faf`, `7b845bb04`) | `recalc.blood` | `begin_with_scope` `filter_left` advance, `try_reuse_unchanged` SUBTOTAL `dependencies` check (**E2b-1**), `priv enum CseProbe { Const \| Array }` + `cell_by_cell` adaptive retry loop (**E2b-3**, **G2b-5**). Deviations **#2, #4, #6** untouched (**G2b-7**). |
| `crates/calc-engine/src/structural.rs:551-565`, `schedule_trace.rs:12-13` (`7b845bb04`) | `structural.blood`, `contract.blood` | `reach_new_rows` reversed-row ranges `A3:A2` (**E2b-5**); `ScheduleStep.Begin { wave_limit: u32 }` without altering `TraceEvent.Begin` (**E2b-6**, **G2b-5**). |
| `crates/calc-engine/tests/engine_review.rs:481,545` + Wave 2b-3 regression tests | `engine_review_tests.blood`, `sync_d2b_tests.blood` *(new, 7 tests)* | Updated `SUM(Ja!A2:Ja!B3)` (**E2b-7**, paired with **F2b-5**) and added 7 dedicated tests covering **D2b-1** & **E2b-1..6**. |

---

## 7. Work Area 1b Wave S2 Sync Additions (`df269046` → `a9b172f498785559a47d425cad347145cf8f7a57`)

| Items | BloodCell File(s) (`pkg/calc_engine/`) | Summary |
|---|---|---|
| **E1–E7** | `recalc.blood`, `recalc_plan.blood`, `table_waits.blood`, `spill.blood`, `read.blood` | Placement cycle settling (`WaitInfo.placement`, `work.settled`, `settle_placement`), iterative seek-before-sweep (`Sought`, `surely_wait`, `seek`, `sweep_what_waits`, `PassStart.fill`, `change_of_fill`, O(1) `LiveReadContext.caller_is_sought` & `RecalcWork.waits_source`), dynamic cycle `wait_cycle` hold & `work.held_through`, `came_before_spill` / `whole_workbook`, `range_trials` / `admit_range_trial`, `table_waits` direct-change invalidation, `SpillIndex.crowded` + `read_spill_extent` standing-spill fix. |
| **E8–E12** | `contract.blood`, `read.blood`, `data_table.blood` | `ReadDetails.read_past` + `SheetRead.Live.read_unfiled` (strictly preserving Deviation **#5** on `read_cell`), `holds_a_cell(area)` & `HostFacts.{calculated_each_time, rows_were_hidden}` & `ExternalSheet.left_out`, `file_array` / `legacy_extent`, `SheetRead.WhatIf` `holds_a_cell` + `tried_input_cells`, exact UTF-16 sheet match before case-fold. Deviations **#2–#6** preserved intact. |
| **E13–E21** | `edit.blood`, `state.blood`, `structural.blood`, `detached.blood`, `data_table.blood`, `recalc.blood`, `result.blood` | `SetFormat`/empty-`Clear` non-write, `binds_table_users_alone`, `EngineState.names_version` / `Table` rename & `binds_table_users`, `result.is_error()`, `name_change` form-control/sparkline/shape link rewrites, `CallPurpose` propagation into `DetachedFormula.{compile_with_bindings, has_user_calls, evaluate_asked, written_link_areas, link_areas_of}`, `supersede_recalc_scoped` staged reuse with `only_inputs` & `rounded_before` (`format_edits`) + `carry_waiting_calls` `halfway`, `cell_by_cell` unbounded budget & `.AsyncWait` refusal, `reads.udf_volatility`, `same_value_since` `is_error_with_reason()` check; verified dense slot-indexed `result.blood` has no `Weak<CompiledPlan>` leak (**E21**). Fast-calc/gradients `data_table/{fast_calc,gradients}.rs` (**D-ENG1**) deferred to Campaign 3. |
| **E22** | `engine_review_tests.blood`, `engine_s1_s8_tests.blood`, `sync_s2_tests.blood` *(NEW)* | Ported 20,000-row `a_circle_only_by_names_is_calculated_in_its_order` & `formulas_sure_to_be_circular_are_swept_at_once`, plus targeted `E1–E20` regression suite (`sync_s2_tests.blood`). |



