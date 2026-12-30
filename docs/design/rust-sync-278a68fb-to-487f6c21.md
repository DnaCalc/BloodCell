# Deliverable 2b: Scoped Rust Catch-Up Resynchronization Plan & Complication Audit (`278a68fb` → `487f6c21`)

**Status:** Ready for Critic Approval (Deliverable 2b Step 1 — strictly pre-code; ZERO BloodCell source code edits made)  
**Target Milestone:** Post-Chunk-5 Deliverable 2b — Campaign 1 Core Calculation Stack Catch-Up Resynchronization  
**Upstream Oracle (`$DNACALC_ROOT`, read-only):** `DnaCalc/DnaCalc` `master`  
**Audit Standard:** [`AGENTS.md`](../../AGENTS.md) §1–§3, [`ORIGINAL_REQUEST.md`](../../.agents/teamwork/ORIGINAL_REQUEST.md) (`2026-12-29T20:27:47Z` Deliverable 2b & `2026-12-29T11:42:20Z` permanent process rules)

---

## 1. Header & Baseline Delta Summary

### 1.1 Upstream Range & Oracle Integrity

| Field | Value |
|---|---|
| Previous synced SHA (`docs/RUST_SYNC.md`) | `278a68fb4147d0d954cb6c0c8b82d635f5a2d31e` (`2026-12-29T18:08:42+02:00`) |
| New target SHA (`<LATEST_SHA>`) | `487f6c21b10b0bd94f058cc0533047cc2b9bef87` (short: `487f6c21`) |
| Target commit timestamp (`%cI`) | `2026-12-29T23:42:59+02:00` (`2026-12-29T21:42:59Z`) |
| Total upstream commits (`278a68fb..487f6c21`) | **`36` commits** (read-only fast-forward via `merge --ff-only origin/master`) |
| `$DNACALC_ROOT` working tree status | **`DNACALC_DIRTY=0`** (`0` modified/untracked files) |
| `tools/parity-driver-rust/` edits required | **`0` edits** (`target/rust-oracle/release/parity-driver-rust` rebuilt cleanly against `487f6c21` via `./tools/parity-gate`) |
| Exported C ABI `dna_*` symbols & headers | **`51 / 51` unchanged** (`0` diffs across `calc-ffi-functions/include`, `calc-ffi-formulas/include`, `calc-hosting-ffi/include`) |
| Existing 5 Excel oracle corpora & inventories | **UNCHANGED (`0` diffs)** (`x87_excel_ground_truth.tsv` 252, `arm-batch` 224, `intel-batch` 558, `witnesses/` 288 files / 41,030 rows, `calc-func/tests/captures/` 90 files / 87,819 rows, `function-sweep.tsv` 532, `unheld.rs` 16, `calc-fml/tests/captures/` 3 files / 323 rows, `calc-engine/tests/captures/` 7 files / 1,719 rows) |
| `docs/deviations/EXCEL_VS_RUST.md` #1–#6 at `487f6c21` | **ALL `6 / 6` STILL UNFIXED upstream** (must be preserved intact in BloodCell; exact line numbers verified in §2.2) |

### 1.2 Campaign 1 In-Scope Crate Diff Footprint (`278a68fb..487f6c21`)

| Upstream Crate / Path | Commits (Non-Merge / Merge) | Changed Files | +Ins | -Del | BloodCell Package(s) |
|---|---:|---:|---:|---:|---|
| `crates/calc-value` | `0` (`0` / `0`) | `0` | `+0` | `-0` | `pkg/calc_value` *(unchanged)* |
| `crates/calc-catalogue` | `1` (`0` / `1` — merge `15a13c6bd`) | `1` | `+9` | `-0` | `pkg/calc_func` (`catalogue_types.blood`) |
| `crates/calc-syntax` / `calc-macro-security` | `0` (`0` / `0`) | `0` | `+0` | `-0` | `pkg/calc_syntax` *(unchanged)* |
| `crates/calc-func` | `4` (`2` / `2`) | `6` | `+68` | `-20` | `pkg/calc_func` (`fam_host_facts.blood`, `cell_info.blood`) |
| `crates/calc-fml` | `8` (`6` / `2`) | `13` | `+731` | `-49` | `pkg/calc_fml` (`plan`, `compile`, `run`, `legacy`, `ref_types`, `ref_transform`) |
| `crates/calc-doc-model` *(Campaign 1 in-memory subset)* | `5` (`3` / `2` — behavioral merge `c1ebf99a3`) | `3` | `+50` | `-2` | `pkg/calc_engine` (`model_types.blood`, `model_root.blood`) |
| `crates/calc-engine` | `7` (`5` / `2` — behavioral merge `c1ebf99a3`) | `14` | `+1,471` | `-337` | `pkg/calc_engine` (`edit`, `read`, `recalc`, `state`, `structural`, `contract`, `engine_review_tests`) |
| `crates/calc-ffi-{functions,formulas}`, `calc-formula-{kernel,host}`, `calc-hosting-ffi` | `0` (`0` / `0`) | `0` | `+0` | `-0` | `pkg/calc_ffi` *(unchanged)* |
| `tools/{arm,intel}-batch` | `0` (`0` / `0`) | `0` | `+0` | `-0` | Read live by `tools/parity-gate` *(unchanged)* |

### 1.3 Empirical Baseline Against `487f6c21` (`BLOOD_NO_VERDICT_CACHE=1`)

Running all **14 / 14** fast driver suites of `./tools/parity-gate` individually against the freshly built `487f6c21` Rust reference oracle produced **`14 / 14 PASS`** (`0` empirical diffs):

| # | Suite | Status | Verbatim Baseline Output vs. Rust `487f6c21` |
|---:|---|---|---|
| 1 | `x87` | **PASS** | `252/252 (EXP=139/139, LN=113/113, vs Rust 0 diffs)` |
| 2 | `x87-hw` | **PASS** | `252/252 HybridAmd + CW/SW 111 + ops 2201 (GenuineIntel)` |
| 3 | `arm` | **PASS** | `224/224 (answers-amd=224/224, vs Rust 0 diffs)` |
| 4 | `intel` | **PASS** | `intel-batch (AMD) 558/558 (lb=222/222, ord=336/336, vs Rust 0 diffs)`; `intel-batch (Intel) 558/558 vs Rust (558/558 vs silicon, 0 diffs)` |
| 5 | `syntax` | **PASS** | `2042 captures + 16 edge (2058/2058, rt=2054, 0 diffs)` |
| 6 | `sweep` | **PASS** | `532/532 sweep + 16/16 unheld + 3/3 trim + 549/549 decls` |
| 7 | `witnesses` | **PASS** | `41017+13pin/41030 (unexp=0, strict=fail/13, vs Rust 0 diffs)` |
| 8 | `func-captures` | **PASS** | `82865+31rej+260nm+4663mf/87819 (mm=0, vs Rust 0 diffs)` |
| 9 | `fml-captures` | **PASS** | `323/323 (mm=0, vs Rust 0 diffs)` |
| 10 | `fml-diff` | **PASS** | `276/276 vs Rust (259v+16cf+1ef, 0 diffs)` |
| 11 | `engine-captures` | **PASS** | `1719/1719 (mm=0, vs Rust 0 diffs)` |
| 12 | `engine-s1-s8` | **PASS** | `8/8 scenarios PASS (RecalcTrace + PoolTasks)` |
| 13 | `engine-dag-fuzz` | **PASS** | `1000/1000 DAGs, 24154/24154 probes (ser==par==Rust, 0 diffs)` |
| 14 | `ffi` | **PASS** | `5/5` (`ffi-build` ok; `ffi-symbols` `51/51 dna_* + 5/5 dnacalc_rt_*`, `0` leaks; `ffi-c11-abi` `10/10 C11` incl. `unload.c`; `cli-branding` PASS; `ffi-planted-faults` `6/6` caught) |

> **Why commit-by-commit + `--cc` merge audit was mandatory:** Even though all `14 / 14` existing suites pass at baseline (`0` diffs), the line-by-line audit of `278a68fb..487f6c21` uncovered **`16` real Bucket 1 behavioral / Excel 16.0.20729 / model / trace deltas** landed via side-branch merges (`c1ebf99a3`, `15a13c6bd` bringing `7b845bb04`) and master commits (`a5c960faf`, `f72e36b3f`, `87fab80e4`, `74d800aed`): filtered-sheet `SUBTOTAL` hidden-row handling & filter invalidation (`filter_goes`/`filter_reaches`/`rows_hidden_again`/`filter_applied_again`), `@` implicit intersection over `XLOOKUP`/`TRIMRANGE`/`SWITCH`/`IFS`/`IFERROR`/`IFNA`, `IFERROR`/`IFNA` fallback reference & blank-cell preservation, chained/parenthesized 3-D `named_span`, `CELL("address")` multi-area cross-sheet refs, `CELL("format")` escaped/scaling/2-section color rules, database criteria cross-sheet relative refs, copy/fill second-end sheet qualifier preservation, Unicode `HostFacts.sheet_named`, CSE `cell_by_cell` adaptive retry loop, `rebuilt_holding_results` preserving `entered`, and `reach_new_rows` reversed-row ranges (`A3:A2`).

---

## 2. Complete Bucket 1 / Bucket 2 / Bucket 3 Complication Audit (`AGENTS.md` §3)

Following `AGENTS.md` §3:
- **Bucket 1 (B1 — Essential Excel / Engine Invariant):** Must be ported 100% intact in Deliverable 2b.
- **Bucket 2 (B2 — Real Invariant, Upgradeable in Blood / Pure Performance):** Preserve exact observable invariant cleanly in Blood, or defer zero-behavioral-delta performance fast-paths to **Deliverable 3**.
- **Bucket 3 (B3 — Out-of-Scope Campaign 2+ / Rust-Only Ceremony):** Not ported in Deliverable 2b; documented with clear boundary rationale.

### 2.1 Must-Port Behavioral, Excel & Engine Invariants (**16 Items Total**)

#### Group A — `calc_func` (incl. `calc-catalogue` subset) (**3 Items: `C2b-1`–`C2b-3`**)

| ID | Bucket | Commit SHA(s) | Upstream Rust File & Symbol | BloodCell Target File & Line(s) | Exact Behavioral / Excel 16.0.20729 Invariant |
|---:|---|---|---|---|---|
| **C2b-1** | B1 | `15a13c6bd` *(merge)* | `crates/calc-catalogue/src/lib.rs:161-168` (`FunctionFileForm::base`) | `pkg/calc_func/catalogue_types.blood:660-668` | Add `pub fn FunctionFileForm.base(form: FunctionFileForm, count: u64) -> Option<bool>`: returns `.None` if `count < form.first_count`, else `form.bases[at]` or `form.bases.last()` for argument counts past the longest measured table entry (consumed by **F2b-3**). |
| **C2b-2** | B1 | `7b845bb04` *(merged `15a13c6bd`)* | `crates/calc-func/src/catalogue/host_facts.rs:324-331` (`cell` Address branch) | `pkg/calc_func/fam_host_facts.blood:248-262` | Remove `else if area_count > 1u64 { .Err(site.not_modelled(place)) }` in `CELL("address", ref)`: a multi-area union on another sheet qualifies ONLY the first area with `{sheet}!{local}` (later areas carry no sheet prefix; Excel 16.0.20729 `ms-lookuprefs-*`). |
| **C2b-3** | B1 | `7b845bb04` *(merged `15a13c6bd`)* | `crates/calc-func/src/format/cell_info.rs:28-36,144-150,381-450,477-500` (`Token::Escaped`, `tokens`, `number_class`, `classify`) | `pkg/calc_func/cell_info.blood:19,174,451,543`, `pkg/calc_func/wave_b0_tests.blood:220` | **(a)** Separate `CellInfoToken.Escaped { ch: char }` from `CellInfoToken.Literal { ch: char }` in `ci_tokens` (`\` escape pushes `.Escaped`). Escaped currency letters (`\R 0`) do NOT match currency (`F0`), while `(` matches either `.Literal { ch: '(' }` or `.Escaped { ch: '(' }`. **(b)** Comma grouping in `ci_number_class`: a `,` after a `Placeholder` only marks `,N` if another `Placeholder` appears after any consecutive `Group` tokens — trailing scaling commas (`0,` → `F0`, `0.00,,` → `F2`, `#,##0,` → `,0`) do not group. **(c)** Color `-` suffix in `cell_info_classify`: when `parts.len() > 1`, a `.Color` token in EITHER `parts[0]` OR `parts[1]` sets `color = true` (`[Red]0;0` → `F0-`, `[<1][Red]0;0` → `F0-`), whereas a single section `[Red]0` → `F0` (`cellfile-codes`, `ms-cellformat-symbol`, `ms-cellformat-condition`). Port all 7 new test cases. |

#### Group B — `calc_fml` (**5 Items: `F2b-1`–`F2b-5`**)

| ID | Bucket | Commit SHA(s) | Upstream Rust File & Symbol | BloodCell Target File & Line(s) | Exact Behavioral / Excel 16.0.20729 Invariant |
|---:|---|---|---|---|---|
| **F2b-1** | B1 | `7b845bb04` *(merged `15a13c6bd`)* | `crates/calc-fml/src/eval/{compile.rs:1669-1675, mod.rs:1076-1084, run.rs:391-396,1455-1505,3316-3465}` (`Instruction::LazyCall::fallback_reference`, `PendingLazy::range_fallback`, `lazy_call_slice`) | `pkg/calc_fml/plan.blood:263,326`, `pkg/calc_fml/compile.blood:1990`, `pkg/calc_fml/run.blood:2726,5468-5630` | **`IFERROR`/`IFNA` fallback reference & blank-cell preservation (`ms-emptybranch-*`):** (a) Add `fallback_reference: bool` to `Instruction.LazyCall` (`tail && place == .Lambda && demand == .FallbackOnError`). (b) Track `range_fallback: bool` on pending lazy call state. When evaluating arg `1` of a `FallbackOnError` call: set `range_fallback = (value is .Reference)`; if `is_reference && fallback_reference`, return `value` un-materialized so `=ISREF(LAMBDA(x,IFNA(x,B1))(A1))` over `#N/A` is `TRUE` (while `=ISREF(IFNA(A1,B1))`, `=LAMBDA(x,ISREF(IFNA(x,B1)))(A1)`, and `=ISREF(LET(x,A1,IFNA(x,B1)))` stay `FALSE`); otherwise admit arg `1` with `lifted_admission` so `=ROWS(IFNA(A1,B1:B3))` is `3` even in an ordinary formula. (c) On completion, if `range_fallback && !is_lifted(target, form, 0, first)`, return `arg1.worked_out()` directly (keeping blank cells intact: `=COUNT(IFNA(A1,B1:B2))` = `1`, `COUNTA` = `2` when `B1` blank and `B2=4`; beside an array of values each blank still coerces to `0`). |
| **F2b-2** | B1 | `7b845bb04` *(merged `15a13c6bd`)* | `crates/calc-fml/src/eval/compile.rs:2538-2595` (`Lowering::named_span`, `span_of_name`) | `pkg/calc_fml/compile.blood:2842-2929` | Generalize `lowering_named_span` with recursive `span_of_name(node, lookup, depth)`: unwrap `GroupingExpr` (parentheses around name), guard local parameter shadowing ONLY at `depth == 0`, follow chained defined names (`depth < MAX_NAME_NESTING`, `!definition.contains(['!','$','(','"','{','+','-','*','/'])`, temporarily taking `name_uses` so intermediate names aren't recorded as direct formula text uses and recording outer `lookup_name` only when a 3-D span is found), and accept BOTH `SheetSpan3DReferenceExpr` AND `RangeExpr` (`North:South!$B$2:$B$3`; Excel 16.0.20729 `spanwrap-functions`). |
| **F2b-3** | B1 | `7b845bb04`, `15a13c6bd`, `87fab80e4`, `74d800aed` | `crates/calc-fml/src/eval/legacy.rs:139-148,322-346,407-432,518-534,580-642` (`Place::argument`, `Shape::Untold`, `Readback::visit`, `Readback::call`) | `pkg/calc_fml/legacy.blood:42-60,186-210,269-640` | **Legacy `@` readback overhaul:** (a) In `Place.argument`: `Place.Array` with `lazy && index == 1 && (spelling == "IFERROR" \|\| spelling == "IFNA")` stays `Place.Array` (`=ROWS(IFNA(A1,B1:B3))` shows no `@`). (b) Add `ReadbackShape.Untold` (`shape_intersects(.Untold, _) => .None`). (c) In `readback_visit`: when `!indirect`, `UnionExpr \| IntersectionExpr` visits children with `Admission.Lift` and returns `.Untold`; `GroupingExpr` visits inner with `.Lift` if `inner == UnionExpr && admission == .IntersectReferences` else `admission`, returning `shape` directly without inserting `@` (`=@CELL("address",(B1:B3 B2:B3))`, `=TYPE((A101,A102))`). (d) In `readback_call`: `paired_result` arms of `SWITCH`/`IFS` (`Odd`, `EvenAfterSelector`) in `Place.Aggregate \| Place.Array` use `Admission.Lift` (`ms-emptybranch-different`). (e) `INDEX`: 2-arg `INDEX(computed_array, k)` where `shapes[0] == .Array`, `args[0]` is not `ArrayLiteralExpr`, and `args[0]` text (ASCII upper) does not contain `"TRIMRANGE("` returns `.Array` (`=@INDEX(D1:D3+0,2)` while `=ROW(INDEX(TRIMRANGE(A1:A6),1))` stays reference); non-literal selectors return `.Untold` when `!indirect`. (f) Use `file_form.base(args.len())` (**C2b-1**). (g) Non-indirect lifted scan uses `file_form_lifts_range(entry, file_form, index)`: if `index > 0 && file_shape_rule(name) == .LookupRange` (`XLOOKUP`), return `.Untold` (preserving `@` before `XLOOKUP` over row & col on re-entry!); if `first == .Untold \|\| lazy` return `.Untold`, else `.Array`; default returns `.Untold` if `lazy && shapes.contains(.Untold)` else `.Scalar`. |
| **F2b-4** | B1 | `7b845bb04` *(merged `15a13c6bd`)* | `crates/calc-fml/src/reference/mod.rs:347-395` (`ReferenceOperand::instantiate_for_record`), `crates/calc-fml/src/eval/run.rs:3953-3960` | `pkg/calc_fml/ref_types.blood:332-395`, `pkg/calc_fml/run.blood:6561` | Change `ReferenceOperand.instantiate_for_record` to return `Result<GridArea, PlacementError>` directly (removing `Option` and `dc-bto1m` `NotModelled` refusal in `run.blood`): an unqualified relative reference (`self.sheet == .Anchor`) moves over `records.sheet()` wherever the criterion lives, whereas an explicitly cross-sheet reference (`placed.sheet() != records.sheet() && self.sheet != .Anchor`) stays fixed at the first record (`Ok(placed)`; Excel 16.0.20729 `ms-dbcriteria-*`). |
| **F2b-5** | B1 | `7b845bb04` *(merged `15a13c6bd`)* | `crates/calc-fml/src/reference/transform.rs:1632-1645` (`convert_notation_impl` `keeps_second`) | `pkg/calc_fml/ref_transform.blood:3204` | Change `placing == .Entry` to `let keeps_second: bool = placing == .Entry \|\| (from == to && placing != .Name && reference_type is .None)` so copying/filling `=SUM(Data!B1:Data!B2)` preserves the second-end sheet qualifier (`=SUM(Data!B2:Data!B3)`; Excel 16.0.20729 `ms-reftext-copy`, `-fill`; paired with **E2b-7**). **GUARDRAIL:** Strictly preserve `EXCEL_VS_RUST.md` **#1** (`split_range_ends` at `ref_transform.blood:3114-3137`)! |

#### Group C — `calc_doc_model` In-Memory Filter Subset & `calc_engine` (**8 Items: `D2b-1`, `E2b-1`–`E2b-7`**)

| ID | Bucket | Commit SHA(s) | Upstream Rust File & Symbol | BloodCell Target File & Line(s) | Exact Behavioral / Excel 16.0.20729 Invariant |
|---:|---|---|---|---|---|
| **D2b-1** | B1 (B2 model) | `c74435419`, `fb8999af6`, `c1ebf99a3` *(behavioral merge)* | `crates/calc-doc-model/src/definitions.rs:1455-1462` (`Definitions::hidden_rows_count_as_filtered`), `AutoFilter` (`area`, `columns`, `filtered_rows`, `arrows_alone`), `Table::filter`, `WorkbookOp::SetAutoFilter` | `pkg/calc_engine/model_types.blood:1042,1341`, `pkg/calc_engine/model_root.blood:1002` | Add Campaign 1 in-memory filter model (`AutoFilter { area: GridArea, columns: Vec<u32>, filtered_rows: Vec<u32> }` with `arrows_alone() -> bool { columns.is_empty() && filtered_rows.is_empty() }`, `Table.filter: Option<AutoFilter>`, `Definitions.filters: Map<SheetId, AutoFilter>`, `WorkbookOp.SetAutoFilter { sheet: SheetId, filter: Option<AutoFilter> }`) and `Definitions.hidden_rows_count_as_filtered(sheet: SheetId) -> bool`: true whenever the sheet's `AutoFilter` or any `Table` on `sheet` has `!filter.columns.is_empty()` (`ms-filterscope-*`, `ms-filterresize-hide`). *(Bucket 2 minimal Campaign 1 filter representation — avoids porting Campaign 2+ OOXML filter condition ASTs while preserving 100% of engine semantics.)* |
| **E2b-1** | B1 | `c1ebf99a3` *(merge)*, `a5c960faf`, `f72e36b3f` | `crates/calc-engine/src/{state.rs:516-520,2380-2392, recalc.rs:1651-1655,9666-9683, read.rs:3130-3135, edit.rs:706-713,986-1135}` (`filter_left`/`filter_goes`, `filter_reach`/`filter_reaches`, `unchanged`, `subtotal_exclusions`, `last_used_column`, `readers_of_rows`, `rows_hidden_again`, `filter_applied_again`, `rows_shown_otherwise`) | `pkg/calc_engine/state.blood`, `pkg/calc_engine/recalc.blood:1884-1968`, `pkg/calc_engine/read.blood:3809-3855`, `pkg/calc_engine/edit.blood:510-600,1196` | **Filtered-sheet `SUBTOTAL`/`AGGREGATE` & Filter Invalidation Semantics:** (a) `EngineState` gains `filter_left: Option<(SheetId, bool)>` (`filter_goes(sheet)`) & `filter_reach: Option<(SheetId, u32)>` (`filter_reaches(used)`). (b) `begin_with_scope` advances `filter_left`: `.Some((s, false)) => .Some((s, true))`, `_ => .None`. (c) `try_reuse_unchanged`: for anchors in `state.subtotal_cells`, if `before_cells != after_cells \|\| before_deps != after_deps`, return `.None` so `SUBTOTAL` recalculates when any formula it read was recalculated even if its value was unchanged (`cw-filterband-chain`, `cw-filtervolatile-selected`). (d) `live_subtotal_exclusions`: if `!hidden.is_empty() && (definitions.hidden_rows_count_as_filtered(sheet) \|\| state.filter_left == .Some((sheet, true)))`, append `hidden` into `filtered` and sort (`ms-filterscope-*`, `cw-filterband-*`). (e) `edit.blood`: add `last_used_column(state, inputs, sheet)` (honoring `state.filter_reach`, else max col across input pages + `spills` + `cached_arrays`, default `1`), `readers_of_rows`, `EngineState.rows_hidden_again(inputs, area)` (`ms-filterscope-repeat`), and `EngineState.filter_applied_again(inputs, list)` (`cw-filterband-live`). In `rows_shown_otherwise`: exclude header row via `below_header` for `SetAutoFilter` & `SetTables`, compare BOTH `filtered_rows` AND `columns` in `SetTables` (`filterhide-table-before`), and cap filter-only invalidation right column to `last_used_column` (while manual `SetHiddenRows` keeps `MAX_COLUMNS`; `ms-filterextent-*`, `cw-filterband-*`). |
| **E2b-2** | B1 | `7b845bb04` *(merged `15a13c6bd`)* | `crates/calc-engine/src/read.rs:3375-3377` (`HostFacts::sheet_named`) | `pkg/calc_engine/read.blood:5846-5857` | Replace ASCII-only `fold_u16_ascii_upper` in `HostFacts.sheet_named` with `catalog_sheet_named(inputs, empty.view_of(), name)` (Unicode case folding matching `SnapshotCatalog.sheet_named`, so `=SHEET("MÄRZ")` finds sheet `März`; `reviewed-sheet-case`). |
| **E2b-3** | B1 | `7b845bb04` *(merged `15a13c6bd`)* | `crates/calc-engine/src/recalc.rs:9724-9860` (`cell_by_cell`) | `pkg/calc_engine/recalc.blood:4245` | Wrap `cell_by_cell` in an outer retry loop when the final `done.spill` differs from `known` (e.g., `ROUND(A3/B2,0)` returning `0` for all large divisors; `reviewed-array-ratios`): on first retry add small constant probes `1.0` and `-0.375`, and on every retry append the previous `known` array as a per-index probe, bounding retries to `MOST_TRIED = 64` and `work <= WORK_LIMIT / 8` with `work += count * tried.len() / 3`. **GUARDRAIL:** Keep `EXCEL_VS_RUST.md` **#4** lazy `own_cells` overlay intact! |
| **E2b-4** | B1 | `7b845bb04` *(merged `15a13c6bd`)* | `crates/calc-engine/src/state.rs:1982-1985` (`EngineState::rebuilt_holding_results`) | `pkg/calc_engine/state.blood:4549-4553` | In `EngineState.rebuilt_holding_results`, when relocating `old_id` to `new_id` at `to`, preserve `entered` status: `if state.entered.contains(old_id) { let _ins: bool = out.entered.insert(new_id) }` (`reviewed-whole-reentry`). |
| **E2b-5** | B1 | `7b845bb04` *(merged `15a13c6bd`)* | `crates/calc-engine/src/structural.rs:551-565` (`reach_new_rows`) | `pkg/calc_engine/structural.blood:1282-1295` | Handle reversed-row ranges (`A3:A2`, `reviewed-growth`) in `reach_new_rows`: find the `:` inside `start..end`, parse the trailing row digits of BOTH ends (`above` before `:`, `below` after `:`), and splice `last` onto whichever end has the larger row (`if above > below { first..colon } else { second..end }`). |
| **E2b-6** | B1 | `7b845bb04` *(merged `15a13c6bd`)* | `crates/calc-engine/src/{schedule_trace.rs:12-13, recalc.rs:2303}` (`ScheduleStep::Begin(u32)`) | `pkg/calc_engine/contract.blood:2375` | Update `ScheduleStep.Begin` to `Begin { wave_limit: u32 }` carrying `wave_limit(state)` (`reviewed-wave-33`). |
| **E2b-7** | B1 (Test) | `7b845bb04` *(merged `15a13c6bd`)* | `crates/calc-engine/tests/engine_review.rs:481,545` | `pkg/calc_engine/engine_review_tests.blood:651,703` | Update `r1__a_copy_keeps_the_span_and_the_trim_markers` and `r1__the_r1c1_spelling_keeps_the_reference` expected output `"SUM(Ja!A1:Ja!B2)"` → `"SUM(Ja!A2:Ja!B3)"` (paired with **F2b-5**). |

**Item Accounting Check:** `3` (`C2b-1..3`) + `5` (`F2b-1..5`) + `1` (`D2b-1`) + `7` (`E2b-1..7`) = **`16 / 16` Must-Port items**.

---

### 2.2 Mandatory Preservation Guardrails for `docs/deviations/EXCEL_VS_RUST.md` (#1–#6)

All **6 / 6** upstream Rust bugs recorded in [`docs/deviations/EXCEL_VS_RUST.md`](../deviations/EXCEL_VS_RUST.md) were directly verified **STILL UNFIXED** at `487f6c21b10b0bd94f058cc0533047cc2b9bef87`. Per `AGENTS.md` §1.4 (*Conflict rule*), BloodCell MUST preserve every single fix intact:

| Dev # | Upstream Status at `487f6c21` | Overlapping Deliverable 2b Items | Mandatory Preservation Guardrail |
|---:|---|---|---|
| **#1** | **UNFIXED** (`calc-fml/src/reference/transform.rs:1589-1595`: still uses `selector.split(':')`) | **F2b-5** (`ref_transform.blood:3204`) | Keep BloodCell's `split_range_ends(selector)` R1C1→A1 trim-range fix intact at `pkg/calc_fml/ref_transform.blood:3114-3137` when updating `keeps_second` at line `3204`. |
| **#2** | **UNFIXED** (`calc-engine/src/recalc.rs:7649` `keep()` & `7546` `next_wave()`: still leaks `work.suspended`/`work.local.activation`) | None directly overlapping | Do NOT disturb BloodCell's `work.suspended.remove(node)` / `rewave_unkeep` / `work.kept` cleanup in `keep_circular()` and `next_wave()`. |
| **#3** | **UNFIXED** (`calc-engine/src/read.rs:2103`: `read_spill_anchor` still called before `flush(batch, sink)`) | **E2b-1** / **E2b-2** (same file `read.blood`) | Keep BloodCell's deferred `live_read_area_prefix` / `live_commit_area_stop` / `live_trim_area_prefix` untouched. |
| **#4** | **UNFIXED** (`calc-engine/src/read.rs:2987`: `let overlays = self.overlays(area);` still eager) | **E2b-3** (`cell_by_cell` retry loop) | Keep BloodCell's read-only `live_overlay_candidates_in` + lazy row-major `emit_gap_runs` for `own_cells` untouched across retries. |
| **#5** | **UNFIXED** (`calc-engine/src/recalc.rs:8606`: still skips `CellRead::Missing` from `value_reads`) | None conflicting | Keep recording terminal non-pending `MissingInput(at)` in `eff.stamp_areas` (`ReadSpan`). |
| **#6** | **UNFIXED** (`calc-engine/src/recalc.rs:8237`: `stage()` still does not drop suspended pure readers on spill change) | None conflicting | Keep `stage_result()` dropping pure non-async `work.suspended.remove(r)` on `before != after` spill change. |

---

### 2.3 Deferred to Deliverable 3 — Pure Performance Fast-Paths (Bucket 2 Perf — ZERO Behavioral Delta)

| ID | Commit SHA | Upstream File & Symbol | Optimization / Guardrail | Deliverable 3 Harvest Note |
|---:|---|---|---|---|
| **P8 addendum** | `7b845bb04` | `crates/calc-fml/src/eval/numbers.rs:52-56` (`CompiledPlan::is_over_numbers`) | Require `self.name_bindings.is_empty()` so `=MAX(Region)` (`Region = =North:South!$B$2`) never bypasses name-lookup reporting. | BloodCell does not yet implement `numbers.rs` (deferred in Deliverable 2 as **P8**); enforce `name_bindings.is_empty()` when harvesting **P8** in Deliverable 3. |
| **P12** | `eb6da23c7` | `crates/calc-engine/src/data_table.rs:1221-1250` (`WhatIfReader::read_area`) | Coalesce contiguous unmodified whole rows into one `base.read_area` segment instead of scanning 1 row at a time (`A:A` data tables no longer make 1M single-row calls). | Pure performance optimization with zero behavioral delta; harvest into `pkg/calc_engine/data_table.blood` during Deliverable 3. |

---

### 2.4 Excluded Out-of-Scope Campaign 2+ & Bucket 3 Commits (Do NOT Port in Deliverable 2b)

| Group | Commit SHA(s) | Upstream Crates / Paths | Bucket & Exclusion Rationale |
|---|---|---|---|
| **Fast-Calc, Gradients & Goal Seek UI (`dc-h25d7`)** | `307513870`, `eb87ffa90`, `eb6da23c7` *(non-perf parts)* | `calc-func/src/{udf,fetch,import,lib}.rs` (`BeyondArguments`, `uses_only_arguments`/`always_beyond_arguments`, `asks_workbook`), `calc-fml/src/{callable,rtd,lib}.rs`, `calc-fml/src/eval/{allows,slopes}.rs` + `mod.rs`/`run.rs` (`watching`/`asked`/`withholding`/`beyond`), `calc-engine/src/{contract,detached,detached_inspection,lib}.rs`, `calc-engine/src/data_table/{fast_calc,gradients}.rs` + `data_table.rs` (`Trial`/`Found`) | Campaign 2+ interactive What-If / Fast-Calc / Gradients / Goal-Seek host/UI capability (`calc-host`, `calc-skin-host`, `apps/dna-view-whatif`, `calc-xll-host`). Verified zero references to `allows_trials`/`BeyondArguments` exist in BloodCell's Campaign 1 core packages. |
| **VBA / Drawing Macro Assignment Helper** | `7b845bb04` | `crates/calc-doc-model/src/{drawing,lib}.rs` (`split_macro`, `file_macro`) | Campaign 2+ drawing/shape macro-link plumbing (`calc-doc-model/drawing.rs`). |
| **Campaign 2+ Host Engine Fixture Additions (Test-Only)** | `2c1d3a83c` (`GROUPBY`/`PIVOTBY`), `588c3093f` (ranked aggregate/`IF` self-read), `b15114349` (linked what-if tables & self-reading models), `0354694cb` (`XIRR` circular cash flows), `0f184a1ae` (forecast intervals), `f3f8a7390` | `crates/calc-host/tests/fixtures/engine/*` ONLY (`0` files touched in Campaign 1 crates!) | Pure `calc-host` workbook fixture additions; Rust `calc-func`/`calc-fml`/`calc-engine` needed zero code changes for them. *(Where helpful, Wave 2b-3 can add lightweight BloodCell unit regression tests covering linked data tables & ranked-aggregate self-read release.)* |
| **Website / Release / Skin / XLL / UI Commits** | `c4e3ca2f1`, `c10a5086e`, `fb8999af6`/`c74435419`/`a5c960faf`/`f72e36b3f` (`calc-host`/`calc-xll-host` parts), merge commits `d91a35b41`, `1608a7b1e`, `0b257c271`, `7886da088`, `521ea3ee8`, `7d55d71dc`, `2b4068bb7`, `3056eaabe`, `d8b85bb8e`, `aa6201f9a`, `cd26648a8`, `7e30d1785`, `3f9134a1e`, `a0bf3bc4d`, `8404e2875`, `487f6c21b` | `apps/*`, `crates/calc-host*`, `crates/calc-skin*`, `crates/calc-xll-*`, `crates/calc-vba*`, `crates/calc-chart-render`, `docs/*`, `.github/*`, `.beads/*`, `tools/workbook-cases` | Campaign 2+ host/UI/infra/release commits outside Campaign 1. |

---

## 3. Recommended 3-Wave Implementation Plan & Exclusive File Ownership

Because `calc_value`, `calc_soft87`, `calc_x87_hw`, `calc_syntax`, `calc_ffi`, and `tools/parity-gate` all have **`0` upstream Campaign 1 deltas**, Deliverable 2b collapses cleanly into **3 strictly sequential waves** along BloodCell's linear dependency chain (zero API collisions, zero `.blood-cache` lock contention):

```text
pkg/calc_func (Wave 2b-1)  ──▶  pkg/calc_fml (Wave 2b-2)  ──▶  pkg/calc_engine + docs (Wave 2b-3)
```

| Wave | Exclusive File Write Ownership | Items Covered | Mandatory Regression Tests & Fast Inner Loop (`BLOOD_NO_VERDICT_CACHE=1`) |
|---|---|---|---|
| **Wave 2b-1** | `pkg/calc_func/` | **C2b-1**, **C2b-2**, **C2b-3** *(3 items)* | 1. Unit tests for `FunctionFileForm.base` (below `first_count`, in-range, past-end), cross-sheet multi-area `CELL("address", Sheet2!A1:A2,Sheet2!C1)` (`Sheet2!$A$1:$A$2,$C$1`), and all 7 new `cell_info_classify` cases (`\R 0`, `0,`, `0.00,,`, `#,##0,`, `[Red]0`, `[Red]0;0`, `[<1][Red]0;0`).<br>2. `blood check --all-errors && blood lint`<br>3. `blood test pkg/calc_func --release`<br>4. `./tools/parity-gate --suite sweep --suite witnesses --suite func-captures` (`0` diffs vs `487f6c21`). |
| **Wave 2b-2** | `pkg/calc_fml/` | **F2b-1**, **F2b-2**, **F2b-3**, **F2b-4**, **F2b-5** *(5 items)* | 1. **Preserve `EXCEL_VS_RUST.md` #1** (`ref_transform.blood:3114-3137`).<br>2. Unit tests for: `IFERROR`/`IFNA` `ISREF(LAMBDA(x,IFNA(x,B1))(A1))` vs `ISREF(IFNA(A1,B1))` vs `ROWS(IFNA(A1,B1:B3))` vs `COUNT`/`COUNTA(IFNA(A1,B1:B2))` (**F2b-1**); parenthesized/chained/range 3-D `named_span` (**F2b-2**); legacy `@` on `IFNA` fallback, `Union`/`Intersection`/`Grouping`, `SWITCH`/`IFS` `paired_result`, `INDEX(D1:D3+0,2)` vs `INDEX(TRIMRANGE(A1:A6),1)`, and `@XLOOKUP` over row & col (**F2b-3**); `instantiate_for_record` unqualified vs explicit cross-sheet ref (**F2b-4**); `SUM(Data!B1:Data!B2)` copy preserving second-end sheet qualifier (**F2b-5**).<br>3. `blood check --all-errors && blood lint`<br>4. `blood test pkg/calc_fml --release`<br>5. `./tools/parity-gate --suite fml-captures --suite fml-diff` (`0` diffs vs `487f6c21`). |
| **Wave 2b-3** | `pkg/calc_engine/`, `docs/RUST_SYNC.md`, `docs/design/{calc_func,calc_fml,calc_engine}-{audit,map}.md` | **D2b-1**, **E2b-1**–**E2b-7** *(8 items)* + Sync Ledger & Maps | 1. **Strictly preserve ALL 5 engine `EXCEL_VS_RUST.md` fixes (#2–#6)** (`keep_circular`/`next_wave`, `read_area_prefix`, lazy `own_cells`, `MissingInput` stamp, `stage_result`).<br>2. Update `engine_review_tests.blood:651,703` (**E2b-7**) and add targeted unit tests for: `hidden_rows_count_as_filtered` + `filter_goes` + `filter_reaches` + `rows_hidden_again` + `filter_applied_again` + `SUBTOTAL` unchanged-value recalc + header-excluded/used-col-bounded filter invalidation (**D2b-1**, **E2b-1**); Unicode `=SHEET("MÄRZ")` → `März` (**E2b-2**); CSE `cell_by_cell` adaptive retry on ratio/rounding array (`ROUND(A3/B2,0)` pattern) (**E2b-3**); `rebuilt_holding_results` preserving `entered` (**E2b-4**); `reach_new_rows` on reversed `A3:A2` (**E2b-5**); `ScheduleStep.Begin { wave_limit }` (**E2b-6**).<br>3. `blood check --all-errors && blood lint`<br>4. `blood test pkg/calc_engine --release` AND `blood test pkg/calc_engine --engine vm`<br>5. Rebuild `parity_driver` & `.so`/`.a`/`dnacalc` (`./tools/parity-gate --suite ffi --rebuild`) and run `./tools/parity-gate --suite engine-captures --suite engine-s1-s8 --suite engine-dag-fuzz` (`0` diffs vs `487f6c21`).<br>6. Advance `docs/RUST_SYNC.md` to `487f6c21b10b0bd94f058cc0533047cc2b9bef87` and update `docs/design/{calc_func,calc_fml,calc_engine}-{audit,map}.md`. |

---

## 4. Exit Gate Checklist & Process Rules

1. **Permanent Process Rules (`ORIGINAL_REQUEST.md` `2026-12-29T11:42Z`):**
   - **Max 2 Adversarial Discovery Iterations** (Iter 1 = fresh adversarial probes over the 16 synced invariants; Iter 2 if needed = frozen exit gate + Iter 1 reproducers ONLY; zero moving-goalpost chaos generators).
   - **Serialized `blood test` ownership** (never run concurrent `blood test` invocations) and **Idle-VM Forensic Auditor**.
   - **Strict blocking vs. non-blocking triage** (upstream Rust bugs go to `docs/deviations/EXCEL_VS_RUST.md`, never block gate).
2. **Hard Deliverable 2b Exit Gate Checklist (`BLOOD_NO_VERDICT_CACHE=1`):**
   - [ ] `BLOOD_NO_VERDICT_CACHE=1 ./tools/parity-gate --milestone chunk5` → **`23 / 23 PASS`** against `$DNACALC_ROOT` @ `487f6c21b10b0bd94f058cc0533047cc2b9bef87` (`0` diffs across all corpora, `0` lint warnings/errors, all native `--all-reaching --release` tests + `5/5` `--engine vm` tests PASS).
   - [ ] All **16 / 16** Must-Port items (`C2b-1..3`, `F2b-1..5`, `D2b-1`, `E2b-1..7`) implemented and covered by dedicated regression tests.
   - [ ] All **6 / 6** `docs/deviations/EXCEL_VS_RUST.md` fixes preserved intact (`0` regressions).
   - [ ] Safety & purity invariants preserved: `0` `unsafe` in `.blood`, `0` `std.Unsafe` outside `pkg/calc_ffi`, `6/6` pure crates `caps: []`, `0` external `libs`/`ld_flags`, `0` production system `libm` calls, `51/51 dna_* + 5/5 dnacalc_rt_*` (`0` leaks), `10/10 C11` incl. `unload.c`.
   - [ ] Clean-env `bash ./tools/parity-stop-hook.sh` passes in `< 15s`, `<= 1,500` chars, `EXIT=0`.
   - [ ] **`DNACALC_DIRTY=0`**; Idle-VM Forensic Auditor returns **`VERDICT: CLEAN`**.
   - [ ] Explicit git staging (NEVER stage `.agents/teamwork/` or `target/`), clean commit & push to `origin/main` — immediately unlocking **Deliverable 3 (Post-Parity Performance & Hygiene Optimization Pass)** against `487f6c21`!
