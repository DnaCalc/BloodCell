# `calc_fml` (Formula Reference Binding, Compiler & Evaluator) — Pre-Code Complication Audit

- **Status:** Approved, Implemented (Chunk 3), & Synced to `487f6c21` (Deliverable 2b Wave 2b-2)
- **Synced Rust Baseline:** `DnaCalc/DnaCalc` @ `487f6c21b10b0bd94f058cc0533047cc2b9bef87` (`master`, `2026-12-29T23:42:59+02:00`; synced from `278a68fb` / `77ec2d12`)
- **Blood Toolchain:** `v0.0.25` (`store vintage #e480e909`; verified against `/home/antigravity/.blood/toolchains/v0.0.25/share/skill/{std.sig,pkg.sig}` and `blood guide`)
- **BloodCell Target Package:** `pkg/calc_fml` (`namespace calc_fml`, `caps: []`, `test_caps: [.Env, .Fs, .Stdio]`, `deps: [calc_value, calc_soft87, calc_syntax, calc_func]`, `test_deps: [verify]`, zero `unsafe`, zero FFI, WASM32-clean)
- **Scope:**
  - `$DNACALC_ROOT/crates/calc-fml/src/` (`31` non-syntax `.rs` files / `32,434` LOC / `157` inline `#[test]` items; the `5` `src/syntax/*` files / `2,762` LOC / `12` tests already live in Chunk 1 `pkg/calc_syntax` — see [`docs/design/calc_syntax-map.md`](calc_syntax-map.md))
  - `$DNACALC_ROOT/crates/calc-macro-security/src/lib.rs` (`1` file / `486` LOC / `6` unit tests — folded into `pkg/calc_fml/macro_security.blood`)
  - `$DNACALC_ROOT/crates/calc-fml/tests/` (`8` `.rs` files / `13,904` LOC / `154` integration tests)
  - Excel ground-truth captures & fixtures (read directly from `$DNACALC_ROOT`, zero vendoring):
    - `crates/calc-fml/tests/captures/`: `dc_51ka` (`183`), `dc_ibp2` (`83`), `dc_l10u` (`57`) = **`323` targets** (Rust baseline `323/323` in `0.02s`)
    - `crates/calc-fml/tests/fixtures/transposed.tsv`: **`120` rows**
    - `crates/calc-fml/tests/fixtures/sheet_probes/*.json` (`20` files): **`6,359` bit-exact Excel probes** (`0` active known diffs across all `5` `.known.tsv` files)
    - `crates/calc-fml/tests/fixtures/ww28_criteria/criteria.json`: **`156` bit-exact Excel legacy conditional-aggregate rows**
    - Excel formula-entry ground-truth fixtures (**`4,551` measured Excel rows**, tested in `rtd_assist_tests.blood`, zero vendoring, zero skipping):
      - `crates/calc-fml/tests/fixtures/entry/excel-entry.tsv`: **`3,822` rows** (`entry_matches_excel`)
      - `crates/calc-fml/tests/fixtures/entry/money-r14-names.tsv`: **`282` rows** (`declared_names_enter_as_in_excel`)
      - `crates/calc-fml/tests/fixtures/entry/money-r15-readings.tsv`: **`376` rows** (`formulas_enter_in_the_notation_they_read_in`)
      - `crates/calc-fml/tests/fixtures/host_functions/call-register-id-excel.json`: **`39` rows** (`worksheet_entry` in `macro_sheet_functions_are_refused_at_entry`)
      - `crates/calc-func/tests/captures/hjd/oracle.capture.json`: **`32` formulas / `5` Excel entry rejections** (`entry_matches_the_hjd_capture`)

---

## 1. Executive Summary & Architectural Contract

`pkg/calc_fml` implements DNA Calc's complete formula layer — A1/R1C1/structured/`INDIRECT` reference binding and structural transformations, formula entry validation, legacy vs. dynamic array-form analysis, anchor-free bytecode plan compilation (`CompiledPlan` + `PlanCache`), operand-transactional stack VM execution (`evaluate` / `evaluate_slice` / `EvalContinuation`), boxed-array and lazy unread-element evaluation, `LET`/`LAMBDA`/eta-reduction/HOF execution, RTD admission ledger, formula editor assistance, and macro security policy — as a single **pure (`caps: []`), zero-`unsafe`, zero-FFI, WASM32-clean** Blood `0.0.25` package.

Per `crates/calc-fml/src/lib.rs` and `CONTRACT.md`, `pkg/calc_fml` **never depends on `calc_engine`, `calc_host`, or `calc_doc`**. All workbook reads, dynamic dependency parking, metadata queries, tracing, RTD feeds, and user-function dispatch cross compile-time Blood `0.0.25` services.

Five architectural decisions govern Chunk 3:

1. **Zero Modifications to Chunk 2 `pkg/calc_func`:** Chunk 2's 9 worksheet services (`CellReader`, `HostFacts`, `ReferenceText`, `RandomSource`, `WeekState`, `CallableInvoker`, `ConditionalObserver`, `Collation`, `CubeProvider`) remain 100% untouched (`41,030` witnesses + `87,819` captures stay unperturbed). `pkg/calc_fml` bridges its `SheetRead` (`fails { EvalWait }`) service into `calc_func` using stack-inline `std.sync.Mutex` refusal channels and a **deadlock-free move-out / unlock-before-callback pattern** for nested HOFs (`MAP`/`REDUCE`/`BYROW`/`GROUPBY`/`D*`).
2. **Typed `fails { EvalWait }` & Forwarding `SheetRead.TraceReads`:** Cold dynamic dependencies (`read_cell`, `read_area`, and `spill_extent` for cold `A1#`) fail cleanly with `EvalWait { target: calc_value.CellKey }` across arbitrary evaluator depth without wrapping internal helpers in custom `Attempt<T>` enums. `read_area_lazily` intentionally omits `fails { EvalWait }` so lifted ranges over self/unused cells never trigger spurious waits. Runtime read-footprint interception uses a Blood `0.0.25` forwarding wrapping layer `layer SheetRead.TraceReads: SheetRead, ReadTraceControl needs { SheetRead }` backed by `Shared<Mutex<ReadTraceLog>>` + `..` forwarding.
3. **Zero-`Any` Dense Tables for Callables & Deferred Thunks:** Rust's `Arc<dyn OpaqueCallable>` + `Any::downcast_ref` and `Arc<dyn Any>` + `OnceLock` are replaced cleanly by dense per-eval `Vec` tables indexed by `calc_value.CallableHandle { id: u64 }` (high-bit tag `1 << 63` for zero-alloc eta `FunctionValue`) and `calc_value.UnreadWorkId { id: u64 }`, eliminating all dynamic downcasting and atomic refcount churn.
4. **Iterative Stacks & Bounded Memory:** Every syntax walk, binder (`bind_references`), entry validator (`check_entry`), array-form walk (`array_form.walk`), and bytecode compiler (`compile`) uses explicit heap `Vec` worklists rather than native call recursion, guaranteeing 8,192-char formulas (`dc_2mlz`, `dc_2vtgb`) and 64-deep nested `IF`s run safely on a 1 MB stack. Per-evaluation temporary buffers may use `provide { std.mem.Arena }` scoped scratch without escaping.
5. **Clear Boundary with Chunk 5 Layer 2 (`calc-formula-kernel`):**
   - `assist.rs` (`assist.blood`) handles display normalization (`display_formula*`, `worksheet_formula_display`), syntax highlighting (`highlight`), completion (`complete*`, `locals_at`, `local_bindings_at`), and signature help (`call_at`/`call_in`). It does **not** implement F9 subexpression evaluation.
   - Single-pass traced evaluation (`compile_traced*`, `TracedNode`, `EvaluatedNode`, `NodeRecorder`, `RecordedNodes`, `MAX_RECORDED_NODES = 4096`, `EvalObserver`) lives in `pkg/calc_fml` (`plan.blood`, `compile.blood`, `run.blood`).
   - F9 subexpression evaluation (`PartEvaluator`, `evaluate_part`) and `formula_literal` (65,536-cell array literal cap per review `03-15`) live in `$DNACALC_ROOT/crates/calc-formula-kernel/src/{parts,display}.rs` and belong to **Chunk 5** (`calc_ffi` Layer 2), consuming `pkg/calc_fml`'s `local_bindings_at` and `compile_traced`/`RecordedNodes` hooks cleanly.

---

## 2. Complete Crate, Source, Test & Oracle Inventory

All counts were measured live on disk against `/home/antigravity/DnaCalc/DnaCalc` @ `77ec2d12ff138f566a396ca492e795b833f336f1`.

### 2.1 Reference Design Docs & Contracts Audited

| `$DNACALC_ROOT` Path | LOC | Key Specification / Constraints |
|---|---:|---|
| `crates/calc-fml/CONTRACT.md` | 16 | Crate boundary: lossless syntax, catalog binding, `PlanCache`/`compile`/`instantiate`/`evaluate`/`EvalContinuation`, `CallableTable`, `RtdLedger`/`admit`. |
| `crates/calc-fml/Cargo.toml` | 35 | Portable crate (`calc-catalogue`, `calc-syntax`, `calc-func`, `calc-macro-security`, `serde`); zero dep on `calc-engine`/`calc-host`/`calc-doc`. |
| `crates/calc-macro-security/Cargo.toml` | 16 | Standalone portable crate (`serde` only); folded into `pkg/calc_fml/macro_security.blood`. |
| `docs/design/calcfunc-formula-evaluator.md` | 67 | Layer 2 formula evaluator contract (`ReferenceCatalog`, `ReferenceReader`, `HostFacts`, snapshot semantics, typed refusals). |
| `docs/architecture/EVALUATOR_SUSPENSION.md` | 230 | Operand-transactional suspension (`waits_for_inputs`, `ResumePoint`, replay safety for `RAND`/observer/HOFs, quantum slicing). |
| `docs/design/macro-security-modes.md` | 125 | `Off`/`Guarded`/`Unguarded`, MotW/network hold, precedence. Live code uses `Off` (not `Held`). |
| `docs/reviews/2026-12-25-baseline-review-response/p2-03-fml-engine.md` | 101 | 15 baseline review findings (`03-01`..`03-15`): 64-nesting `InvokeExpr` cap, iterative qualifier loop, RTD admission/lease rules, 65,536-cell F9 literal cap. |

### 2.2 Complete Source File Inventory (`crates/calc-fml/src/` + `crates/calc-macro-security/src/`)

| Rust Source File | LOC | `#[test]` | Subsystem & Primary Role |
|---|---:|---:|---|
| `crates/calc-fml/src/lib.rs` | 106 | 0 *(+1 doc)* | Crate root & re-export surface (`array_form`, `assist`, `callable`, `eval`, `reference`, `rtd`, `syntax`). |
| `crates/calc-fml/src/syntax/{mod,token,lexer,tree,parser}.rs` *(5 files)* | *2,762* | *12* | **Already ported in Chunk 1 `pkg/calc_syntax`** — see [`docs/design/calc_syntax-map.md`](calc_syntax-map.md). Excluded from Chunk 3 LOC below. |
| `crates/calc-fml/src/reference/mod.rs` | 432 | 0 *(+1 doc)* | `FormulaAnchor`, `ReferenceNotation`, `AxisRef`, `CellRef`, `ReferenceShape`, `SheetTarget`, `ReferenceOperand`, `PlacementError`, `instantiate`, `instantiate_wrapped`, `instantiate_for_record`. |
| `crates/calc-fml/src/reference/notation.rs` | 308 | 2 | Token-level A1 & R1C1 parsers (`Form`, `Spelled`, `a1`, `a1_syntax`, `r1c1`, `r1c1_axis`, `a1_cell`, `a1_column`, `r1c1_reference`). |
| `crates/calc-fml/src/reference/bind.rs` | 1,451 | 3 | Iterative stack AST binder (`ReferenceCatalog`, `ExternalBookRef`, `ExternalOperand`, `NameScope`, `NameEvaluationContext`, `BoundName`, `NameProbe`, `NameBindingProof`, `ReferenceSite`, `BindError` 12 variants, `bind_references`, `is_cell_callee`, `qualified_*`, `pair`, `ordered`). |
| `crates/calc-fml/src/reference/read.rs` | 433 | 3 | Value-access contract (`ReferenceReader`, `AreaSum`, `LineSearch`, `SpillExtent`, `CellRun`, `CellRead`, `ReadContractError`, `read_cells`, `read_cells_with`, `read_cell_by_area`). |
| `crates/calc-fml/src/reference/structured.rs` | 1,016 | 4 | Structured table references (`TableInfo`, `TableLookup`, `TableColumnContext`, `Section`, `bind_structured`, `loses_a_column`, `structured_axes`, `quote_table_column`, `display_table_references`, `stored_table_references`, `rename_table*`, `lose_table`, `change_table_columns`, `table_as_range`). |
| `crates/calc-fml/src/reference/text.rs` | 1,279 | 6 | `INDIRECT` reference-text binder (`bind_text`, `bind_text_with_spill`, `bind_text_without_context`, `MAX_NAME_DEPTH = 16`). |
| `crates/calc-fml/src/reference/transform.rs` | 3,154 | 15 | Structural edits (`EditAxis`, `StructuralEdit` 8 variants), `transform_{formula,name}*`, A1↔R1C1 `convert_notation*`, `read_entry_in_r1c1`, `relocated`, `relocated_transposed`, qualifier formatters, `ordered_ends`. |
| `crates/calc-fml/src/reference/template.rs` | 329 | 6 | Shared-plan template key (`FormulaTemplate`, `formula_template`, `template_key`, `template_key_of_chars`). |
| `crates/calc-fml/src/reference/alike.rs` | 265 | 3 | Fast-path relocation (`written_alike_key`, `Relocator`). |
| `crates/calc-fml/src/reference/apply_names.rs` | 134 | 1 | `Formulas > Define Name > Apply Names` (`named_area`, `apply_names`). |
| `crates/calc-fml/src/reference/written.rs` | 161 | 1 | Entry canonicalization (`written_references`: uppercase A1, `ordered_ends`, sheet quoting, trim ops). |
| `crates/calc-fml/src/reference/tracked.rs` | 302 | 3 | Retained `Range` handle tracking across edits (`ReferenceTracker`, `ReferenceView`, generational slots, `pin`, permanent `NotModelledEdit`). |
| `crates/calc-fml/src/eval/builtins.rs` | 33 | 1 | `is_builtin(name)` via catalogue `resolve_surface(Notation::Call, name)`. |
| `crates/calc-fml/src/eval/cells.rs` | 970 | 4 | `SharedReader`, `value_of`, `values_of`, `values_filling`, `values_of_lazily`, `text_spill`, `MAX_LIFTED_CELLS = 1 << 24`, `ReaderCells`, `ReaderHost`. |
| `crates/calc-fml/src/eval/closure.rs` | 83 | 0 | `Closure` & `FunctionValue` callable payloads. |
| `crates/calc-fml/src/eval/compile.rs` | 3,554 | 13 | Iterative `Task`-stack AST-to-plan compiler (`compile*`, `compile_traced*`, `compile_criterion`, `analyze_loaded_names`, `Lowering`, `whole_blocks`, `NearZeroGuard`/`NearZeroCheck`). |
| `crates/calc-fml/src/eval/context.rs` | 376 | 0 | `SemanticEnvironment`, `PassServices`, `ReadPolicy`, `ReadPurpose`, `ObservableFacets`, `ReadRequest`, `FactInvalidation`, `FactSubject`, `FactRead`, `ReadDenial`, `FormulaEvaluationContext`. |
| `crates/calc-fml/src/eval/entry.rs` | 894 | 5 | Entry gate (`check_entry*`, `entry_notation`, `GrammarRule` 13 variants, `Rejection`, `EntryRejection`, `operand_form`, `literal_forced_calls`, `saved_forced_calls`, `canonicalize_entry_numbers`). |
| `crates/calc-fml/src/eval/legacy.rs` | 755 | 1 | 6-state legacy `Place` machine, `explicit_legacy_intersections`, `indirect_spill_anchor`, `display_saved_reference_operators`, `display_legacy_formula`. |
| `crates/calc-fml/src/eval/lift.rs` | 55 | 1 | `lift::shape` & `lift::element` broadcasting (`None` -> `#N/A` gap). |
| `crates/calc-fml/src/eval/mod.rs` | 1,704 | 0 *(+1 cf)* | `CompiledPlan`, `Instruction` (28 variants), `Literal` (6 variants), `Admission` (5 variants), `PlanCache`, `FormulaInstance`, `instantiate`, `EvalScratch`, `EvaluationObserver`, `NodeRecorder`, `UserFunctionEffects`, static plan queries for `calc_engine`. |
| `crates/calc-fml/src/eval/reading.rs` | 246 | 0 | Dual A1/R1C1 notation reading pass (`reading::names`, `Names::fails`, `a1_only_cell`). |
| `crates/calc-fml/src/eval/refops.rs` | 338 | 3 | Runtime ref operators (`range` `:`, `intersect` ` `, `union` `,`, `implicit` `@`, `this_row`, `intersect_cell`, `own_row_references`). |
| `crates/calc-fml/src/eval/run.rs` | 8,448 | 34 | Block VM (`evaluate`, `evaluate_slice`, `EvalContinuation`, `BlockCursor`, `ResumePoint`), `EvalFault` (7 variants), admission/lifting, 4-state boxed arrays, lazy unread engine (`UnreadPlan`/`Deferred`), `RangeTurn`, `ElementWeek`, `Callables`/`TextBinding`/`UserCallContext`. |
| `crates/calc-fml/src/eval/run/tests/retry.rs` | 756 | 8 | Replay-safety & late-producer suspension tests. |
| `crates/calc-fml/src/eval/run/tests/trace.rs` | 200 | 8 | Single-pass evaluation trace tests (`compile_traced` + observer). |
| `crates/calc-fml/src/array_form.rs` | 1,286 | 0 | Unified `array_form::walk` (`Stored`/`Held`/`ReadsWhole`), UTF-16 file-form edits (`_xlfn.`, `_xlpm.`, `_xlop.`, `_xleta.`, `_TRO_*`), `named_books`, `with_book_names`, `intersection_edits`. |
| `crates/calc-fml/src/callable.rs` | 1,571 | 13 | `CallableTable`, `CallableBindings`, `CallableBindingProof`, `CallableDescriptor`, `CallableProvider`, `MacroSecurity` admission, generational handle revocation, `_xll.` & file-URI normalization. |
| `crates/calc-fml/src/rtd.rs` | 488 | 6 | Pure functional `RtdLedger`, `admit`, `RtdDisposition` (7 variants), `RtdEvent`, `RtdFunction`, `RtdReadError`, `read_topic`. |
| `crates/calc-fml/src/assist.rs` | 1,307 | 13 | Editor assistance (`display_formula*`, `worksheet_formula_display`, `shown/stored_add_in_calls`, `highlight`, `complete*`, `locals_at`, `local_bindings_at`, `call_at`/`call_in`). |
| `crates/calc-macro-security/src/lib.rs` | 486 | 6 | `MacroSecurity::{Off, Guarded, Unguarded}`, `VbaPolicy`, `Pin`, `env_pins`, `MacroPolicy`, `FileOrigin`, `MacroBlock`, exact CLI/env flags & UI strings. |
| **Subtotal Chunk 3 Source (excl. `syntax/`)** | **32,920** | **163** | **32 Rust files** (`31` in `calc-fml/src` + `1` in `calc-macro-security/src`; +2 doctests, +1 `compile_fail`). |

### 2.3 Integration Tests, Captures & Ground-Truth Fixtures (`crates/calc-fml/tests/`)

| Path (`$DNACALC_ROOT/crates/calc-fml/tests/`) | LOC / Rows | `#[test]` | Scope & Ground-Truth Role |
|---|---:|---:|---|
| `acceptance.rs` | 6,690 LOC | 36 | `cfml_m1_{1,2,3}`, `dc_2mlz`/`dc_2vtgb` (8,192-char & 64-deep `IF`), `dc_besk` (`_xlfn.` plan sharing), `dc_ibp2`, `dc_l10u`, wrappers for `dc_51ka`, 20 `sheet_probes__*`, `ww28_criteria`. |
| `acceptance/dc_51ka.rs` | 1,392 LOC | *(2 in `acceptance.rs`)* | `INDIRECT` 183-row oracle over 42 sheets (`dc_51ka/oracle.capture.json`). |
| `acceptance/f3.rs` | 882 LOC | 24 | Dynamic arrays (`SEQUENCE`..`EXPAND`), HOFs (`MAP`..`MAKEARRAY`), `FILTERXML`, `LINEST`/`LOGEST`, `SWITCH`, `CUBE*`, financial `FloatStatus`. |
| `acceptance/l1.rs` | 2,587 LOC | 71 | `mod arrays` (46), `mod references` (7), `mod names` (8), `mod lambda` (5), top-level call resolution/UDF/eta/`D*` (5). |
| `acceptance/l3.rs` | 562 LOC | 7 | `FREQUENCY`, qualified/unqualified structured refs, 3-D refs, external book refusals, grid-wrapping relative names, measured legacy places. |
| `acceptance/sheet_probes.rs` | 406 LOC | *(20 in `acceptance.rs`)* | Loader for 20 Touchstone Excel JSON fixtures (`6,359` probes, `0` known diffs). |
| `acceptance/ww28_criteria.rs` | 82 LOC | *(1 in `acceptance.rs`)* | Loader for `ww28_criteria/criteria.json` (`156` legacy conditional-aggregate Excel rows). |
| `numbers_at_the_edges.rs` | 1,303 LOC | 16 | Exhaustive bit-exact subnormal (`< 2^-1022`, `-0.0`) evaluation through `calc_fml::evaluate`. |
| **Subtotal `tests/*.rs`** | **13,904 LOC** | **154** | **8 Rust test files** (Total Chunk 3 tests: `163` unit + `154` integration = **`317` tests**). |
| `captures/dc_51ka/oracle.capture.json` | 183 targets | — | 42 sheets, 267 cells, 2 workbook names (`Rate`, `\x`), 183 `Legacy` `INDIRECT` formulas (R1C1 wrap, Unicode/quoted sheets, `@`, `#`, `[Book1]`, invalid text). |
| `captures/dc_ibp2/oracle.capture.json` | 83 targets | — | 1 sheet, 98 cells, 3 `Dynamic` source formulas (`FILTER` -> `#CALC!`, `SEQUENCE(2)` spill, `FIELDVALUE` -> `#FIELD!`) + 80 `Legacy` `IFERROR`/`IFNA` rows. |
| `captures/dc_l10u/oracle.capture.json` | 57 targets | — | 1 sheet, 82 cells, 57 `Legacy` reference-result-as-value rows (`INDEX`/`XLOOKUP`/`CHOOSE` into operators & value params). |
| **Subtotal Captures (`calc-fml`)** | **323 targets** | — | Live Rust baseline: `323/323` matched, `0` mismatched, `0` not_modeled (`0.02s`). All 3 already export cleanly via `parity-driver-rust export-model --crate fml` (0 blocking gaps). |
| `fixtures/transposed.tsv` | 120 rows | — | Exact Excel transposed copy/paste relocation oracle (`relocated_transposed`). |
| `fixtures/sheet_probes/*.json` (20 files) | 6,359 probes | — | `lookup_arrays` (217), `variance_edges` (846), `subnormal_arguments` (773), `subnormal_distributions` (1,046), `regression_edges` (276), `xirr_guesses` (358), `date_time_texts` (263), `spaced_date_fractions{,_2,_3,_4}` (138+128+94+42), `matrix_edges` (42), `regex_syntax` (60), `mode_direct` (81), `function_values` (49), `paired_edges` (88), `aggregate_cancel` (72), `paired_errors` (231), `criteria_logical_text` (250), `numbervalue_reading` (1,305). `0` active known diffs. |
| `fixtures/ww28_criteria/criteria.json` | 156 rows | — | Legacy `COUNTIF`/`SUMIF`/`AVERAGEIF`/`*IFS` with range/array criteria at root, under `SUM`, and under `SUMPRODUCT`. |
| `fixtures/entry/excel-entry.tsv` | 3,822 rows | — | Excel formula-entry acceptance/rejection oracle (`entry_matches_excel` in `eval/entry.rs:777-796`, 3,822 non-`#` rows). |
| `fixtures/entry/money-r14-names.tsv` | 282 rows | — | Excel `LET`/`LAMBDA` declared-name entry oracle (`declared_names_enter_as_in_excel` in `eval/entry.rs:821-825`, 282 non-`#` rows). |
| `fixtures/entry/money-r15-readings.tsv` | 376 rows | — | Excel dual A1→R1C1 entry reading oracle (`formulas_enter_in_the_notation_they_read_in` in `eval/entry.rs:832-836`, 376 non-`#` rows). |
| `fixtures/host_functions/call-register-id-excel.json` | 39 rows | — | Excel `CALL`/`REGISTER.ID` worksheet entry refusal oracle (`worksheet_entry` array in `macro_sheet_functions_are_refused_at_entry`, `eval/entry.rs:875-893`). |
| `../calc-func/tests/captures/hjd/oracle.capture.json` | 32 rows (`5` rej.) | — | Excel `hjd` workbook capture entry oracle (`entry_matches_the_hjd_capture`, `eval/entry.rs:845-868`: 32 formulas, exactly 5 refused, 27 accepted). |
| **Subtotal Excel Formula-Entry Fixtures** | **4,551 rows** | — | Read directly from `$DNACALC_ROOT` in `pkg/calc_fml/rtd_assist_tests.blood` (Worker 2; zero vendoring, zero skipping). |

---

## 3. Mandatory Pre-Code Complication Audit (Buckets 1 / 2 / 3)

Per `AGENTS.md` §3, every non-trivial mechanism in `crates/calc-fml` and `crates/calc-macro-security` is classified into:
- **Bucket 1 — Essential Excel Invariant:** Must be preserved 100% bit-for-bit intact.
- **Bucket 2 — Real Invariant, Upgradeable in Blood `0.0.25`:** Preserve the exact observable invariant via cleaner, faster Blood-native services/types/layouts.
- **Bucket 3 — Accidental Rust / Borrow-Checker Ceremony:** Rust-specific lifetime/trait-object/TLS/macro plumbing; simplify only with proof that zero Excel corner cases depend on it, and document in `docs/design/calc_fml-map.md`.

### 3.1 Bucket 1 — Essential Excel Invariants (Preserve 100% Intact)

#### A. Reference Binding, Structured Tables, `INDIRECT` Text & Structural Transforms

| ID | Mechanism & Exact Rust Location | Exact Observable Invariant |
|---|---|---|
| **B1-R1** | A1 & R1C1 token spelling & grid bounds (`reference/notation.rs:55-186`) | `MAX_ROWS = 1_048_576`, `MAX_COLUMNS = 16_384`. Unanchored out-of-grid cell/col (`XFE1`, `A0`, `A1048577`, `XFE`, `Sales2023`) returns `None` (falls through to defined-name binding!), whereas any `$`-anchored out-of-grid token (`$XFE$1`, `A$1048577`, `$XFE`) or digits-only row (`0`, `1048577`) returns `Spelled::OutsideGrid` (`BindError::OutsideGrid`). R1C1 relative offsets `R[±n]`/`C[±n]` require strictly `magnitude < max`; bare `R`/`C` = `Relative(0)`; saturating `u64` accumulation prevents overflow on huge digit runs. |
| **B1-R2** | Anchor-independent range endpoint ordering (`reference/mod.rs:141-167`, `reference/bind.rs:894-935`, `reference/transform.rs:1518-1523`) | `ordered(a, b)` sorts two `Absolute` or two `Relative` axes ascending and places `Absolute` before `Relative` when mixed (`B3:$D$7` binds as `$D$7:B3`) so copied formulas share one `CompiledPlan`. `instantiate` normalizes rectangle bounds via `GridArea::new`. Notation conversion (`A1↔R1C1`) re-reads `spelled_range` so written endpoint order is preserved. |
| **B1-R3** | Defined-name grid-edge wrapping & D-function record placement (`reference/mod.rs:306-404`) | Defined names bind relative refs against `A1` (`RC[-1]` -> `Nm!XFD1`); `instantiate_wrapped` wraps via Euclidean modulo `(anchor - 1 + offset).rem_euclid(max) + 1`. `instantiate_for_record` shifts only `Relative` row axes by `+record`, clamps to `records` (returning `#REF!` if empty), leaves non-moving refs unclipped, and returns `None` for moving refs on another sheet. |
| **B1-R4** | Range vs. operator `:` binding & sheet-qualified column rule (`reference/bind.rs:749-798`) | `left:right` binds as one `ReferenceSite` only when both sides are spelled endpoints of the same `Form` on the same sheet (`right` unqualified, or same `SheetId`, or `Deleted`/`Deleted`). If `right` has `Qualifier::Sheet(_)` and form is `Column`, it MUST NOT bind as one range (`Data!A:Data!B` = two names in A1; `Data!C:Data!C` = two whole columns in R1C1). `B3:Sheet2!D7` parses as 3D span (`UnknownSheet { "B3" }`), while `B3:'Sheet2'!D7` binds as two sites. |
| **B1-R5** | Unknown single sheet (`SheetTarget::Deleted` -> `#REF!`) vs. 3D span (`BindError::UnknownSheet`) (`reference/bind.rs:841-860`) | Measured Excel invariant (`dc-s2nf4`): `=Nope!A1` binds to `Ok(SheetTarget::Deleted)` -> `#REF!` at eval (catchable by `IFERROR`), whereas an unknown sheet in a 3D span (`'S 1:S 2'!B3`) returns `Err(BindError::UnknownSheet)`. `[1]Sheet2!#REF!` binds to `(SheetTarget::Deleted, ReferenceShape::Deleted)`. |
| **B1-R6** | Bare cell callee classification (`is_cell_callee`) & built-in precedence (`reference/bind.rs:30-39, 530-553`, `reference/template.rs:106-116`) | `LOG10(4)` is a built-in; `LOG11(4)`, `A1(2)`, `XFD1(2)`, `$A$1(2)` bind the callee token as a cell reference (yielding `#REF!` at runtime while shifting on structural edits); `Module1.A1(2)` and `'Book.xlsm'!A1(2)` call procedures. |
| **B1-R7** | Qualified calls, qualified structured refs, array-constant refusal & `#REF!(A1)` (`reference/bind.rs:488-565, 601-666, 834-836`) | `Sheet!Name(args)` / `[Book]!Func(args)` walk `args` in caller's context without qualifying them. `Tab!Sales[Qty]` / `Other!Sales[Qty]` drop the sheet qualifier iff the sheet exists, else `BindError::StructuredReference`. Inside `{...}`, any ref or structured ref yields `BindError::InArrayConstant` without querying the catalog. `#REF!(A1)` is refused whole as `BindError::QualifiedNonReference`. |
| **B1-R8** | Structured table grammar, escaping, sections & rewrites (`reference/structured.rs:94-110, 140-549, 563-909`) | Escape `'` escapes `#[]@'`. Section keywords (`#ALL`, `#DATA`, `#HEADERS`, `#TOTALS`/`#TOTALROW`, `#THISROW`) match ASCII case-insensitively ignoring spaces ONLY when unescaped (`!contains_escape`). Columns match via `calc_value.workbook_names_equal` (exact then `.trim()`). Allowed combos: single, `[#Headers,#Data]`, `[#Data,#Totals]`, `[#All, ..]`; `#This Row` + another section or `#Headers+#Totals` -> `BindError::StructuredReference`. Missing section -> `ReferenceShape::Deleted` (`#REF!`). Bare `[y]` outside tables returns `None` (passes `LAMBDA([y], ...)`). Display `@` drops inner brackets iff all chars are `!is_ascii() \|\| is_ascii_alphanumeric() \|\| ch == '\|'` (`A_b` -> `[@[A_b]]`). `table_as_range` makes `$col$row` EXCEPT `#This Row` keeps row relative (`Data!$B3`). `loses_a_column` fires only on named endpoint columns. |
| **B1-R9** | `INDIRECT` reference-text grammar (`reference/text.rs:1-703`) | Trailing `' '` and `'\n'` trimmed; leading `' '` invalid; `\t`/`\r`/`\u{a0}` invalid everywhere (except in unquoted sheet names -> `NotModelled`); embedded `\n`/other control chars/unpaired UTF-16 surrogates -> `NotModelled`. Spaces allowed after `!` and around `:` (not before `!` on quoted `'data' !A1`). Unquoted sheet chars: ASCII alnum, `_`, `.`, non-ASCII alphabetic; cannot start with `.` or be `TRUE`/`FALSE`; 29 printable ASCII chars + `€` -> `Invalid`. Only first endpoint may carry qualifier (`data!A1:data!B2` -> `Invalid`). Single-cell-only spill `#` checked BEFORE placement (`B2:B2#` -> `Invalid`). R1C1 relative offsets wrap per corner. Defined names resolve up to `MAX_NAME_DEPTH = 16`, rejecting constants and wrapping relative coords from `A1`. Table selectors (`Sales[@Qty]`) return `Invalid` (`#REF!`) outside data rows (diverging from formula `#VALUE!`). Own workbook `[p5.xlsx]data!A1` matched case-insensitively (`to_uppercase`); other book -> `Invalid`; unknown `workbook_name` or folder prefix -> `NotModelled`. |
| **B1-R10** | Structural edits, notation conversion, relocation & transpose (`reference/transform.rs:136-1791, 1920-2319, 3054-3155`) | Insert/Delete/ShiftCells adjust both relative and `$` absolute coords in formulas (growing/shrinking ranges, clamping at grid limits, `#REF!` on full deletion/push-off); `ShiftCells` shifts only ranges wholly within cross-axis stripe; 3D refs (`Ja:Ma!A1:A3`) are unchanged by row/col Insert/Delete; defined names (`transform_name`) move ONLY `$`-absolute coords (`mixed_name_site` turns `#REF!` if absolute end deleted). `MoveCells` handles whole-in-source follow, whole-in-target `#REF!`, partial edge-band `Rect::without` shrink, and cross-sheet qualifier transitions. `RenameSheet`/`RemoveSheet`/`MoveSheet`/`CopySheet` preserve exact 3D span contraction/invalidation. Trim ops (`.:`, `:.`, `.:.`) survive every rewrite. `relocated` never round-trips through R1C1. `relocated_transposed` exchanges rows/cols for all-relative refs AND refs intersecting copied `source` (verified on `120`-row `transposed.tsv`). `read_entry_in_r1c1` wraps offsets, adds `_xlpm.`, quotes A1-like names, parenthesizes second column-like names, handles `C:Data!C`. |
| **B1-R11** | Shared-plan templates, `Relocator`, `written_references` & `apply_names` (`reference/{template,alike,written,apply_names}.rs`) | `template.rs` produces canonical `~<off>`/`$<abs>` keys matching Rust `TokenKind` ordinal encoding `b'A' + kind as u8`, tracking `position_independent` and `reads_own_table`, refusing row ranges `1:3`, tokenizing bare cell callees `A1(2)`. `alike.rs` preserves range endpoint ordering when `$` and `:` appear and self-validates first move. `written.rs` uppercases A1 cells, applies `ordered_ends`, canonicalizes sheet quoting, collapses `'Data:Data'!A1` -> `Data!A1`, preserves trim ops. `apply_names.rs` matches strictly single sheet-qualified all-absolute refs (`named_area`) with `absolute_only` option. |

#### B. RTD, Formula Assist & Macro Security

| ID | Mechanism & Exact Rust Location | Exact Observable Invariant |
|---|---|---|
| **B1-M1** | Pure functional `RtdLedger`, `admit` & `read_topic` (`rtd.rs:20-250`) | `admit` verdicts in exact order: `value.is_missing() \|\| sequence == 0` -> `InvalidValue`; `is_retired(topic, lease)` -> `Retired`; `lease < held.lease` or `(lease == held.lease && sequence < held.sequence)` -> `StaleSequence`; equal `(lease, sequence)` -> `Duplicate` iff `held.value.representation_eq(&value)` else `ConflictingSequence` (`+0.0` vs `-0.0` is a CONFLICT!); newer lease or sequence -> `Accepted` (bumps `version`). `Retire` bumps `version`, records tombstone `(topic, lease)`, and deletes `entries[topic]` ONLY if `held.lease == lease`. `read_topic` checks `NoCut` before `NoConnector` before `Connect`, filters admitted entry to `entry.lease == connection.lease`, picks `provisional` iff `admitted.is_none() \|\| provisional.sequence > admitted.sequence`, records `RtdRead` (`sequence = 0` if `None`). `TopicKey` folds ProgID ASCII-case-insensitively and topic strings case- & space-sensitively. |
| **B1-M2** | Display normalization, `FORMULATEXT` 8,192 limit & editor assist (`assist.rs:20-965`) | `display_formula_in` runs `display_formula_functions` -> `display_saved_reference_operators` -> `display_table_references`. Strips ONE `_xludf.` prefix from calls (`_xludf._xludf.SUM(2)` -> `_xludf.SUM(2)`), strips `_xlfn.`/`_xlws.` only for known catalogue/`LET`/`LAMBDA`, strips `_xlpm.x` -> `x`, `_xlop.x` -> `[x]`, `_xleta.fn` -> `fn` (known fn only), unquotes unnecessary sheet quotes for `FORMULATEXT`, adds explicit `@` on legacy whole-formula range, enforces 8,192 UTF-16 limit. `highlight` joins back to exact source; `complete_in` requires leading `=`, UTF-16 caret in `(start, end]`, valid identifier prefix, excludes local being declared, sorts by `(to_ascii_uppercase(), kind as u8)`; `Completion::apply` reuses existing `(` after optional whitespace; `local_bindings_at` collects outermost-first `LET`/`LAMBDA` locals; `call_in` finds smallest `CallExpr` containing caret. |
| **B1-M3** | Macro security policy (`calc-macro-security/src/lib.rs:21-460`) | Exact 3-level `MacroSecurity::{Off, Guarded, Unguarded}` (`Off` default; `"safe"` case-insensitive alias for `Guarded`), `env_pins` matches trimmed `"1"` only. Precedence: `--macros` (`Pin::Option`) > `--trust-macros` (`Pin::Flag`) > `DNACALC_TRUST_ALL_MACROS=1` (`Pin::Environment`) > stored. Level precedence: `pinned` > `own` > `held -> Off` > `default`. `choose`/`choose_own` return `Err` while pinned. `FileOrigin::block`: `Zone(3..)` -> `Some(Zone(z))`, `Network` -> `Some(Network)`, `Unknown` -> `Some(Unknown)`, `Zone(0..=2) \| Local` -> `None`. Exact flag names (`TRUST_FLAG`, `MACROS_FLAG`, `SERVE_MACRO_LEVEL_FLAG`, `TRUST_ENV`) and UI strings (`meaning()`, `UNGUARDED_DEFAULT`, `summary()`, `trust_source()`, `Display for MacroBlock`). |

#### C. Entry Gate, Compiler, Legacy/Array Form, VM, Lifting, Boxed Arrays, Unread Engine & Closures

| ID | Mechanism & Exact Rust Location | Exact Observable Invariant |
|---|---|---|
| **B1-E1** | Entry gate & dual A1→R1C1 reading (`eval/entry.rs:40-663`, `eval/reading.rs:61-246`, `eval/compile.rs:2117-2133, 2610-2619, 3251-3289`) | All 13 `GrammarRule` checks: only 8 writable error literals (`#NULL!`..`#GETTING_DATA`, rejecting `#CALC!`, `#SPILL!`, `#FIELD!`, `#BUSY!`, `#BLOCKED!`, `#CONNECT!`), `LET` arity (`>=3`, odd) & `LAMBDA` arity (`>=1`), `declarable` (`name_character`, no `.`, `<= 249` UTF-16, not `TRUE`/`FALSE`), duplicate local check via `fold_parameter_name` (simple fold!), trailing-only `[opt]` params, `FileOnly` operator aliases (`ANCHORARRAY`, `_TRO_*`), `InvokeExpr` refusal on constants/arrays/expressions/missing + `target.check_called()`, `SpacedRowRange` (`=1 : 3` refused, `=A1 : A3` accepted), `IntersectionOperand` refusal, `NumberLiteral` scale `-308..=308` (`1E308`/`1E-310`/`0E-309`/`0.0E-308` refused; `1E-308` -> `0.0`), catalogue `check_entry` (`#REF!` is `OperandForm::Reference`). `entry_notation` tries A1 then falls back to R1C1 on `A1Reading` failure. `literal_forced_calls` doubles `_xludf.`; `canonicalize_entry_numbers` formats 15 sig digits up to `MAX_ENTRY_NUMBER_DISPLAY_LEN = 21`. |
| **B1-E2** | Name resolution precedence (Call vs. Value) & 3-D/Trim lowering (`eval/compile.rs:754-798, 976-1046, 1106-1154, 1377-1519, 1830-1854, 2272-2575`) | **Call pos:** `_xludf.` -> `LET`/`LAMBDA`/op aliases -> built-in catalogue (**shadows LET/LAMBDA locals!**; `ListsInCells` & loaded missing `_xlfn.` -> `#NAME?` without compiling args; `RTD`/`FETCH*`/`IMPORT*` route to `UserCall` if provider registered) -> ref site (`=A1(3)` -> `#REF!`) -> local -> defined name (`NameScope::Formula`) -> macro-language fn (only `in_name == true`) -> registered UDF -> `#NAME?` or `CompileError::NotModelled(UnknownFunction)`. **Value pos:** ref site -> bare `[Qty]` (`#REF!`) -> `TRUE`/`FALSE` -> local -> `_xleta.<fn>` -> XLL `register_id` -> typed bare UDF (`#VALUE!`) or built-in eta `Function(target)` -> defined name -> bare table (`data_body`) -> D-fn criterion `labels` -> `#NAME?`. Trim ops lower to `TRIMRANGE(r, mode, mode)`. 3-D refs: bare/value -> `#REF!`; under `:`, ` `, `,`, `LET`, `LAMBDA` -> `#VALUE!`; function arg obeys `target.three_d_place`. Defined names compile in `FormulaForm::Dynamic`, `wrapped = true`, isolated local scope, `MAX_NAME_NESTING = 32`. |
| **B1-E3** | Root-only final infix `+`/`-` near-zero check (`eval/compile.rs:667-673, 1221-1235, 2843-2867`, `eval/run.rs:1557-1570, 4049-4072`) | `tail = true` ONLY at formula root — cleared by parens `(a-b)`, unary signs `-(a-b)`, ALL function args (incl. `IF`/`IFS`/`CHOOSE`/`IFERROR`), and `LET` body. Emits `Call { retain: true }`, `NearZeroGuard { skip: 5 }`, `Copy(2)`, synthetic `-`, `Copy(2)`, synthetic `-`, `NearZeroCheck` -> `calc_soft87.adjust_final_sum(left_neg, result)` (Lotus mode uses `0.0` for text left operand). |
| **B1-E4** | Legacy 6-state `Place` machine, 5-mode `Admission`, `array_form::walk` & `whole_blocks` (`eval/legacy.rs:65-240`, `array_form.rs:61-1286`, `eval/compile.rs:712-751, 815-822, 1548-1639`, `eval/run.rs:1605-1680`) | Exact `Place::{Value, Aggregate, Array, ArrayAggregate, Unknown, Lambda}` transitions (lazy calls downgrade `Array` -> `Aggregate`; `Lambda` never reverts); `Admission` modes; `ImplicitReference`, `ImplicitName`, `ImplicitResult`, `FormulaTextSource` (`is_cell` shaping for `FORMULATEXT`/`ISFORMULA`/`ROW`/`COLUMN`). Unified `array_form::walk` (`MAX_DEPTH = 512`) answering `Stored`/`Held`/`ReadsWhole` (emitting exact UTF-16 `_xlfn.`/`_xlpm.`/`_xlop.`/`_xleta.`/`_TRO_*`/`[n]Sheet` edits and `whole_blocks` whenever `GROUPBY`/`PIVOTBY`/`INDEX` appears). |
| **B1-E5** | Reference operators (`:`, ` `, `,`, `@`, `ThisRow`, `#`) & final materialization (`eval/refops.rs:28-208`, `eval/run.rs:617-670, 798-886, 1405-1437, 3973-3994`) | Left-to-right error propagation; non-ref/cross-sheet/3D -> `#VALUE!`; `intersect` empty -> `#NULL!` and **preserves `ReferenceLike::cell` if either operand `is_cell()`**; `@` intersects across sheets using formula's `(row, col)` (multi-area -> `#VALUE!`, array -> `[0,0]`, `.worked_out()`); `ThisRow` slices `[at.row(), left..=right]` (`#VALUE!` outside); `#` requires 1-cell ref (`#REF!` on multi-cell/no-spill, `#VALUE!` on non-ref). Final Dynamic materialization checks `OverBox` -> `#VALUE!`, `reference_spill_blocked` -> `#SPILL!`, `spill_blocked_over_itself` via `host.formula_blocks_spill` BEFORE reading cell values -> `#SPILL!`, `values_filling` clips CSE arrays while reading full range, `Empty`/`Missing` -> `0.0`, forces remaining `Unread` via `supplied_in_order`. `ISFORMULA`/`FORMULATEXT` extent fast-path under `ROWS`/`COLUMNS`. |
| **B1-E6** | 4-state boxed arrays (`Ordinary`/`Boxed`/`ValueBoxed`/`OverBox`) (`eval/run.rs:4081-4135, 4855-4970`) | All transitions over `calc_value.ArrayExposure`: `lifts_box` (all non-lazy calls lift over boxed arrays even in Legacy), `over_box_marked`, `handed_on` (`LET`/`IF`/`CHOOSE`), `switched_on` (`SWITCH`/`IFS`), `bound_whole` (`LAMBDA` param), `read_whole` (`reads_whole` block/`LAMBDA` body), `value_box_admitted`, `fallback_handed_on` (`IFERROR`/`IFNA`), `held_array_element` (nested array in operator: Dynamic -> `#VALUE!`, function or Legacy operator -> `first_element`). |
| **B1-E7** | Broadcasting, `#N/A` padding, held-ref lifting, `RangeTurn`, `ElementWeek`, `FloatStatus`, `bounded_text` & `MATCH` reuse (`eval/lift.rs:13-27`, `eval/run.rs:69-129, 1837-2163, 2635-2979, 3446-3516, 4138-4231, 4984-4993, 5239-5252`) | Shape `(max_r, max_c)` bounded by `MAX_LIFTED_ELEMENTS = 1 << 25` (`MAX_LIFTED_CELLS = 1 << 24`). 1-row/1-col broadcast; mismatched non-1 dim -> `#N/A` respecting `padding_precedes_call()`. `lifted_element` (`first_element`, `Missing` -> `0.0`, preserves refs for `OFFSET`/`INDIRECT`). Array-of-references lifting (`8` `HeldReferences` modes). `rejects_multi_cell_reference` & `RangeTurn` (`eager_by_turns`/`reaches`). Separate `ElementWeek` for lifted `WEEKNUM`/`ISOWEEKNUM`. Per-eval `FloatStatus` retained across suspensions. `bounded_text` (>255 UTF-16 computed text -> `#VALUE!`). `PtgInt` `written`/`worked_out` marking. `MATCH(..., 0)` whole-column consecutive-probe reuse when `can_reuse_reads()`. |
| **B1-E8** | Lazy short-circuit (`IF`/`IFERROR`/`IFNA`/`CHOOSE`) via non-reentrant `PendingArguments` & eager `PairedResult` (`IFS`/`SWITCH`) (`eval/compile.rs:1642-1676`, `eval/run.rs:2055-2110, 2181-2219, 3247-3416, 5254-5278`) | Untaken `LazyCall` blocks NEVER evaluate, read cells, draw `RAND()`, or emit observer events. `PendingLazy` + `BlockCursor` evaluate branch `0` and requested branch `wanted` natively outside `calc_func.invoke` using pure non-reentrant `PendingArguments { values, wanted }` (`selected_before(index) = index > 0 && values[index] is .Some(_)`) so quantum slicing, `EvalContinuation` parking, `IFERROR`/`IFNA` error catching, and `wd_float_status_tested` stay exact. `IFS`/`SWITCH` evaluate all argument expressions eagerly (so dead branches still hit recursion budget!), use `read_selectors` to avoid reading unselected range values, and return the chosen ref as `as_area()` (unlike `IF`/`CHOOSE` which preserve `is_cell`). |
| **B1-E9** | Lazy unread-element engine (`eval/cells.rs:281-343`, `eval/run.rs:2358-2462, 2816-2835, 3031-3200, 4240-4804`) | Lifted multi-cell ranges and self-containing `lazy_reference` arg0 (`SORTBY`/`FILTER`/`TRANSPOSE`/`CHOOSECOLS`/`WRAPROWS`/`WRAPCOLS`/`EXPAND`/`SORT`/`UNIQUE`) read via `read_area_lazily` (`CalcValue.unread(cell)`). Lifted calls touching `Unread` build `Deferred` thunks (except `wait_for_order` forces volatile/`WEEKNUM`/`RangeTurn` upfront). `UnreadPlan` classifies: `STOP_AT_FIRST_ERROR` (41 fns + 8 `SELECTOR_FIRST`), `search_plan` (`MATCH`/`XMATCH`/`XLOOKUP`/`VLOOKUP`/`HLOOKUP`/`LOOKUP`), `ELEMENT_BY_ELEMENT` (`N`/`T`), `compared_plan` (`SORT`/`SORTBY`/`UNIQUE`), `passes_unread` (`INDEX`, `TAKE`, `DROP`, `CHOOSE*`, `EXPAND`, `WRAP*`, `TRANSPOSE`, `FILTER`, `VSTACK`, `HSTACK`, `TOCOL`/`TOROW` ignore=0, `ROWS`/`COLUMNS`/`TYPE`/`AREAS`/`ISREF`). Single-copy `supplied_in_order` batching avoids O(N²) copies on 350k-element `SUM`. |
| **B1-E10** | `LET`/`LAMBDA`, recursion budget, eta-reduced function values, HOFs & `CallableTable` (`eval/run.rs:228-274, 789, 1682-1730, 2474-2622, 3578-3600, 3901-3969, 5046-5222`, `callable.rs:1-1069`) | `LET` evaluates every `v_i` sequentially (`Store` applies `handed_on`, `HandOn` after body; omitted `v_i` -> `Missing`). `LAMBDA` captures lexically by value, applies `read_whole`/`bound_whole`, pads trailing `[opt]` with `Missing`, wrong arity -> `#VALUE!`. `RECURSION_BUDGET = 16_383`, `CALL_COST = 1`, `cost = CALL_COST + argc + waiting`, rejects `budget + cost + argc > 16_383` with **uncatchable `#NUM!`** (caught only at top of `evaluate_slice`!). Eta `FunctionValue` called with wrong arity evaluates args then returns itself uncalled! `call_of_no_function`: Num/Text -> `#VALUE!`, Ref/Logical/Empty/Missing/Callable-in-array -> `#REF!` (Logical inside array -> `#VALUE!`), Error -> itself. Self-referencing defined name -> `#NAME?`. D-function criteria run with `self.criterion = true` (nested D-fn -> `#VALUE!`). `CallableTable` generational lineage, `MacroSecurity::admitted`, `_xll.` & file-URI path normalization, `XllUncalcedUnwind` (status 64). |

### 3.2 Bucket 2 — Real Invariants, Upgradeable in Blood `0.0.25`

| ID | Rust Mechanism & Location | Blood `0.0.25` Upgrade (Exact Observable Invariant Preserved) |
|---|---|---|
| **B2-1** | `&mut dyn ReferenceReader` + `MissingInput`/`pending_producer` polling + `display_reads(bool)` (`reference/read.rs:19-147`, `eval/cells.rs:49-466`, `eval/run.rs:310-342, 1768-1797`) | **`service SheetRead`** with typed **`fails { EvalWait }`** (`EvalWait { target: calc_value.CellKey }`) on `read_cell`, `read_area`, and `spill_extent` (and NO `fails` on `read_area_lazily`), plus forwarding wrapping layer **`layer SheetRead.TraceReads: SheetRead, ReadTraceControl needs { SheetRead }`** (`Shared<Mutex<ReadTraceLog>>` + `set_paused` + `take_log` + `..` forwarding). Preserves operand-transactional `EvalContinuation` suspension & zero-replay guarantees 100%. |
| **B2-2** | `&dyn ReferenceCatalog` (`reference/bind.rs:43-122`) | Compile-time **`service ReferenceCatalog`** (with `ReferenceCatalog.Empty` default and thin workbook/sheet layers) — zero vtable dispatch or trait-object lifetimes. |
| **B2-3** | `Option<&mut dyn EvaluationObserver>` (`eval/mod.rs:1375-1659`, `eval/run.rs:1325-1370`) | **`service EvalObserver default EvalObserver.Null`** (zero-cost no-op in hot path; `EvalObserver.NodeCapture` wrapping `Shared<Mutex<NodeRecorder>>` when tracing `compile_traced` up to `MAX_RECORDED_NODES = 4096`). |
| **B2-4** | `Arc<dyn OpaqueCallable>` + `Any::downcast_ref` & `Arc<dyn Any>` + `OnceLock` (`eval/closure.rs:21-83`, `eval/run.rs:4281-4316`) | Dense per-eval `Vec<ClosureEntry>` and `Vec<DeferredEntry>` inside `EvalScratch`/`EvalContinuation`, indexed by existing `calc_value.CallableHandle { id: u64 }` (high-bit `1 << 63` tag for zero-alloc eta `FunctionValue`) and `calc_value.UnreadWorkId { id: u64 }`. Zero `Any`, zero `Arc`, zero `OnceLock`. |
| **B2-5** | `HashMap<u64, Vec<Weak<CompiledPlan>>>` + `Arc<CompiledPlan>` (`eval/mod.rs:1198-1277`) | **`std.SlotMap<CompiledPlan>`**-backed `PlanCache` with `PlanId` (key raw `u64`) and hash bucket index `Map<u64, Vec<PlanId>>` + explicit refcount/eviction — deterministic O(1) interning & `entry.plan_id == instance.plan_id` checks without weak-pointer pointer-equality tricks. |
| **B2-6** | `Rc<dyn UserFunction>` + `Box<dyn UserFunctionInvocation>` (`callable.rs:271-281, 477`, `eval/run.rs:487`) | **`service UserFunctionHost default UserFunctionHost.Null`** paired with dense slot-indexed `CallableTable` (keeping generational `UserCallableIdentity`, `CallableBindings`, `CallableBindingProof`, `CallableDescriptor`, `MacroSecurity`, and `RTD`/`Fetch`/`Import` routing 100% intact). |
| **B2-7** | `Arc<BTreeMap>` copy-on-write snapshots in `RtdLedger` & `RtdCut`/`RtdConnector` traits (`rtd.rs:64-173`) | **`service RtdCut`** and **`service RtdConnector`** with typed `fails { RtdReadError }`, and `RtdLedger` backed by immutable snapshot maps / `std.sync.Shared<RtdSnapshot>` for lock-free concurrent reader cuts. |
| **B2-8** | `Rc<ReferenceTracker>` + 6× `Cell`/`RefCell` interior mutability (`reference/tracked.rs:1-208`) | Clean Blood `ReferenceTracker` / `ReferenceView` (owning or `Shared<Mutex<TrackerState>>` when pinned across views) using generational slot table (`std.SlotMap` or monotonic `u64` slot map), preserving `ExpiredView`, `NotModelledEdit`, `(ReferenceLike, is_cell)` dedup, and never-reviving deleted handles. |
| **B2-9** | Iterative stack walk in `Binder::walk` over borrowed AST references (`reference/bind.rs:473-575`) | Iterative `Vec<Visit>` over integer `calc_syntax.SyntaxNodeId` arena indices (zero borrowed AST lifetimes). Scoped temporary scratch buffers may use `provide { std.mem.Arena }`. |

### 3.3 Bucket 3 — Accidental Rust / Borrow-Checker Ceremony (Simplify with Proof)

| ID | Rust Ceremony & Location | Proof No Excel Corner Case Depends On It & BloodCell Simplification |
|---|---|---|
| **B3-1** | 10 short-lived `RefCell<&'r mut dyn ...>` / `Cell` wrapper structs (`SharedReader`, `SharedRandom`, `SharedWeek`, `ReaderCells`, `ReaderHost`, `RandomDraws`, `WeekView`, `Callables`, `TextBinding`, `Evaluated`) (`eval/cells.rs:53-62`, `eval/run.rs:56-162, 4998-5235`) | **Proof:** These 10 wrappers exist solely because Rust's borrow checker forbids passing `&mut ReferenceReader` simultaneously to `Run` and `calc_func::EvalServices<'s>`. In Blood `0.0.25`, `calc_func` already accepts compile-time services; thin bridge layers (`run_bridges.blood`) using stack `view std.sync.Mutex<...>` and move-out/unlock-before-callback preserve the exact call order, refusal priority, and `FactRead` emissions with zero `RefCell` panics or lifetime parameters. *(Note: `PendingArguments` is intentionally NOT in Bucket 3 — it holds zero `RefCell`s and is preserved intact as a Bucket 1 continuation-preserving protocol in §4.3.)* |
| **B3-2** | `CellFormula<'c>` lifetime + `Box<dyn ReferenceCatalog + 'c>` & `Sheets<'a>(&'a dyn Fn(...))` closures (`reference/bind.rs:125-134`, `reference/apply_names.rs:10-52`) | **Proof:** Pure Rust trait-object lifetime plumbing; carries zero semantic state. Blood's `service ReferenceCatalog` lets `apply_names`/`named_area` `provide` a local sheet-only layer and makes `CellFormula` a plain value struct. |
| **B3-3** | 6 duplicated `Vec<u16>` + `.splice()` + `String::from_utf16` loops (`apply_names.rs`, `written.rs`, `structured.rs`, `transform.rs`, `assist.rs`, `array_form.rs`) | **Proof:** All 6 loops perform identical UTF-16 `TextSpan` range substitution. Consolidate into one shared `splice_utf16(text: str, edits: [(TextSpan, str)]) -> Option<str>` helper (using `std.utf16` + `std.bytes.Bytes`) while preserving exact UTF-16 `TextSpan` offsets (Bucket 1). |
| **B3-4** | `thread_local! CALL_DEPTH_LIMIT` + `#[inline(never)]` frame-size workarounds (`eval/run.rs:241-255, 970, 3313, 3576, 3741`) | **Proof:** `CALL_DEPTH_LIMIT` is a test/host configuration knob (`MAX_CALL_DEPTH = 64`, max `EXCEL_CALL_DEPTH = 32_768`); placing `call_depth_limit: u64` explicitly on `EvalConfig` / `FormulaEvaluationContext` removes hidden thread-local state with identical cutoff semantics. Explicit frame vectors keep VM frames compact without compiler-specific `#[inline(never)]` hacks. |
| **B3-5** | Separate `crates/calc-macro-security` crate & `crates/calc-fml/src/lib.rs` `calc_func` re-export facade (`calc-macro-security/Cargo.toml`, `calc-fml/src/lib.rs:50-106`) | **Proof:** Per `PROJECT.md`, folding `calc-macro-security` into `pkg/calc_fml/macro_security.blood` preserves 100% of its public types, constants, and strings with zero crate overhead. Because Blood uses full dot-paths (`calc_func.X`, `calc_fml.Y`), duplicating `calc_func` re-exports in `calc_fml` adds no semantic behavior. |
| **B3-6** | Private-field `compile_fail` doctest on `EvaluationReport<'e>` (`eval/mod.rs:1443-1469`) | **Proof:** Rust-only visibility doctest; Blood's sealed struct fields (`priv` fields + `pub` accessors) enforce the identical encapsulation invariant at compile time. |

---

## 4. Reconciled Blood `0.0.25` Service & Effect Architecture

All signatures below are strictly reconciled across `pkg/calc_value`, `pkg/calc_syntax`, `pkg/calc_func`, and `v0.0.25/share/skill/std.sig` (zero `mut`-borrow layer capture, zero `unsafe`, zero modifications to `pkg/calc_func`).

### 4.1 `EvalWait` & `service SheetRead` (`pkg/calc_fml/sheet_read.blood`)

```blood
namespace calc_fml

/// Cold dynamic dependency wait: propagated cleanly via `fails { EvalWait }` across
/// arbitrary evaluator depth, caught in `block_slice` for operand-transactional
/// `EvalContinuation` suspension OR propagated directly out of `evaluate` to `calc_engine`.
@derive(Copy, Eq, Hash, Show)
pub struct EvalWait {
    pub target: calc_value.CellKey
}

pub enum CellReadOutcome {
    Value { value: calc_value.CalcValue }
    Blank
    /// Terminal missing input (not a pending producer, or under `DiagnosticSnapshot`).
    Missing
    Denied { denial: ReadDenial }
    Contract { error: ReadContractError }
}

pub enum AreaReadOutcome {
    Entries { entries: Vec<calc_func.CellEntry> }
    Missing { cell: calc_value.CellKey }
    Denied { denial: ReadDenial }
    Contract { error: ReadContractError }
}

/// Lazy area read outcome: NEVER raises `EvalWait`; missing/pending cells become
/// `CalcValue.unread(cell)` so lifted ranges never park on self or unused cells.
pub enum LazyAreaReadOutcome {
    Values { array: calc_value.CalcArray }
    Denied { denial: ReadDenial }
    Contract { error: ReadContractError }
}

pub service SheetRead {
    /// Strict single-cell read. Cold/pending producer raises `fail EvalWait { target }`.
    fn read_cell(request: ReadRequest, at: calc_value.CellKey) -> CellReadOutcome fails { EvalWait }
    /// Strict row-major area read. Cold/pending producer raises `fail EvalWait { target }`.
    fn read_area(request: ReadRequest, area: calc_value.GridArea) -> AreaReadOutcome fails { EvalWait }
    /// Lazy area read (`values_of_lazily`): NO `fails { EvalWait }` — never parks on self/unused cells!
    fn read_area_lazily(request: ReadRequest, area: calc_value.GridArea) -> LazyAreaReadOutcome
    /// Dynamic-array spill extent (`A1#`). Cold spill anchor raises `fail EvalWait { target: anchor }`!
    fn spill_extent(anchor: calc_value.CellKey) -> SpillExtent fails { EvalWait }
    fn is_dynamic_array(anchor: calc_value.CellKey) -> Option<bool>
    fn pending_producer(at: calc_value.CellKey) -> bool
    fn read_fact(fact: FactRead)
    fn can_reuse_reads() -> bool
    fn search_line(
        request: ReadRequest,
        area: calc_value.GridArea,
        key: calc_func.ExactLookupKey,
        from_end: bool,
    ) -> Option<LineSearch>
    fn shared_sum(request: ReadRequest, area: calc_value.GridArea) -> Option<AreaSum>
    fn keep_sum(area: calc_value.GridArea, sum: AreaSum)
    fn rows_hold_a_cell(sheet: calc_value.SheetId, first_row: u32, last_row: u32) -> Option<bool>
    fn subtotal_exclusions(area: calc_value.GridArea) -> Option<calc_func.SubtotalExclusions>
    fn provisional_argument_pending(reference: calc_value.ReferenceLike) -> bool
    fn provisional_observation_pending(reference: calc_value.ReferenceLike) -> bool
}
```

Row-major sparse-run provider validation (`CellRun`, `CellRead`, `ReadContractError`, `read_cells`, `read_cells_with`, `read_cell_by_area`) and high-level reference-reading helpers (`value_of`, `values_of`, `values_filling`, `values_of_lazily`, `text_spill`, `formula_blocks_spill`) also live in `sheet_read.blood`, so any `SheetRead` provider backed by run iterators validates contiguous exact area coverage and surfaces `Contract { error }` identically to `crates/calc-fml/src/reference/read.rs`.

Two strict invariants govern `sheet_read.blood` helpers (matching `crates/calc-fml/src/eval/cells.rs`):
1. **`ReadPolicy.DiagnosticSnapshot` never parks on `EvalWait` (`cells.rs:123-128`):** Under `ReadPolicy.DiagnosticSnapshot`, an unavailable cell or spill anchor is ALWAYS a terminal `EvalFault.MissingInput { cell }` even if the workbook has pending producers. Every strict read helper (`value_of`, `values_of`, `values_filling`, `spill_extent`) and `run_bridges.blood` MUST catch `EvalWait { target }` when `request.policy == .DiagnosticSnapshot` and convert it to `EvalFault.MissingInput { cell: target }`, and MUST evaluate `pending_producer` as `false` (`request.policy != .DiagnosticSnapshot && SheetRead.pending_producer(at)`).
2. **`values_of_lazily` pre-guards (`cells.rs:281-292`):** Before calling `SheetRead.read_area_lazily`, `values_of_lazily(reference)` MUST verify that `reference.areas()` contains a single area (returning `#VALUE!` otherwise), delegate `area.cell_count() == 1` to strict `value_of(reference)` (`cells.rs:286`, which may raise `EvalWait` or `MissingInput`), and reject `area.cell_count() > MAX_LIFTED_CELLS` (`1 << 24`) with `too_large_to_lift()` (`cells.rs:290`).

### 4.2 Forwarding Wrapping Layer `SheetRead.TraceReads` (`pkg/calc_fml/sheet_read.blood`)

Blood `0.0.25` prohibits layers from capturing `mut` borrows (`layer_captures_borrow`). `TraceReads` therefore uses `std.sync.Shared<std.sync.Mutex<ReadTraceLog>>`, paired with `ReadTraceControl` (`set_paused` replacing Rust's `display_reads(bool)` so `show_nodes` trace reads never pollute dynamic edges, and `take_log` extracting the recorded footprint), and `..` forwarding for all non-intercepted operations:

```blood
/// Must satisfy `std.Default` (per `v0.0.25/share/skill/std.sig:2546`) for `std.mem.take<ReadTraceLog>`.
@derive(Default)
pub struct ReadTraceLog {
    pub paused: bool
    pub cells: Vec<calc_value.CellKey>
    pub areas: Vec<calc_value.GridArea>
    pub lazy_areas: Vec<calc_value.GridArea>
    pub spills: Vec<calc_value.CellKey>
    pub facts: Vec<FactRead>
}

pub service ReadTraceControl default ReadTraceControl.Null {
    fn set_paused(paused: bool)
    fn take_log() -> ReadTraceLog
}

pub layer ReadTraceControl.Null: ReadTraceControl {
    fn set_paused(_paused: bool) {}
    fn take_log() -> ReadTraceLog { ReadTraceLog.empty() }
}

pub layer SheetRead.TraceReads: SheetRead, ReadTraceControl needs { SheetRead } {
    let log: std.sync.Shared<std.sync.Mutex<ReadTraceLog>> =
        std.sync.Shared.new_mutex<ReadTraceLog>(ReadTraceLog.empty())

    fn read_cell(request: ReadRequest, at: calc_value.CellKey) -> CellReadOutcome fails { EvalWait } {
        std.sync.Shared.with_mutex(log) { mut l => if !l.paused { l.cells.push(at) } }
        SheetRead.read_cell(request, at)?
    }
    fn read_area(request: ReadRequest, area: calc_value.GridArea) -> AreaReadOutcome fails { EvalWait } {
        std.sync.Shared.with_mutex(log) { mut l => if !l.paused { l.areas.push(area) } }
        SheetRead.read_area(request, area)?
    }
    fn read_area_lazily(request: ReadRequest, area: calc_value.GridArea) -> LazyAreaReadOutcome {
        std.sync.Shared.with_mutex(log) { mut l => if !l.paused { l.lazy_areas.push(area) } }
        SheetRead.read_area_lazily(request, area)
    }
    fn spill_extent(anchor: calc_value.CellKey) -> SpillExtent fails { EvalWait } {
        std.sync.Shared.with_mutex(log) { mut l => if !l.paused { l.spills.push(anchor) } }
        SheetRead.spill_extent(anchor)?
    }
    fn read_fact(fact: FactRead) {
        std.sync.Shared.with_mutex(log) { mut l => if !l.paused { l.facts.push(fact) } }
        SheetRead.read_fact(fact)
    }
    fn set_paused(paused: bool) {
        std.sync.Shared.with_mutex(log) { mut l => l.paused = paused }
    }
    fn take_log() -> ReadTraceLog {
        std.sync.Shared.with_mutex(log) { mut l => std.mem.take<ReadTraceLog>(mut l) }
    }
    .. // forwards pending_producer, is_dynamic_array, can_reuse_reads, search_line,
       // shared_sum, keep_sum, rows_hold_a_cell, subtotal_exclusions, provisional_*_pending
}
```

### 4.3 Zero-Breakage Bridge into Chunk 2 `pkg/calc_func` (`pkg/calc_fml/run_bridges.blood`)

Chunk 2's 9 `pkg/calc_func` services (`CellReader`, `HostFacts`, `ReferenceText`, `RandomSource`, `WeekState`, `CallableInvoker`, `ConditionalObserver`, `Collation`, `CubeProvider`) have **no `fails` clauses** and **must not be modified**. `pkg/calc_fml` bridges across `calc_func.invoke` / `calc_func.invoke_slice` cleanly via stack-allocated `view std.sync.Mutex<...>` layers (zero heap allocation, zero `RefCell`, zero `pkg/calc_func` edits):

1. **Refusal Channel (`BridgeRefusal`):**
   ```blood
   priv enum BridgeRefusal {
       Wait { target: calc_value.CellKey }
       Missing { cell: calc_value.CellKey }
       Denied { denial: ReadDenial }
       RequiresWorkbook
       Contract { error: ReadContractError }
       Eval { fault: EvalFault }
   }
   ```
   A stack-local `refusal_mtx: std.sync.Mutex<Option<BridgeRefusal>>` (plus `resolved_mtx: std.sync.Mutex<Vec<calc_value.GridArea>>`) is passed by `view` into the adapter layers for each `calc_func` call:
   - **`FmlCellReader` (`: calc_func.CellReader needs { SheetRead }`):**
     - Returns `true` from `is_present()`, `reference_positions_known()`, and `reference_columns_known()` (matching `pkg/calc_func/services.blood:183-185`).
     - Wraps `SheetRead.read_area` / `read_cell` in `try { ... } catch { EvalWait { target } => { record (if policy == .DiagnosticSnapshot { .Missing { cell: target } } else { .Wait { target } }); return .Err(calc_func.Unreadable {}) } }`. Maps `AreaReadOutcome.{Missing, Denied, Contract}` into `refusal_mtx` and returns `.Err(calc_func.Unreadable {})` so every `calc_func` kernel aborts immediately via `FunctionFault.ReferenceUnreadable`.
     - Implements `search_line_exact(area, key, from_end) -> Option<Option<u64>>` by calling `SheetRead.search_line(request, area, key, from_end)` and mapping `.Some(found) => .Some(found.at)` / `.None => .None` (forward-only providers return `.None` when `from_end == true`).
     - Forwards `shared_sum`, `keep_sum`, `rows_hold_a_cell`, and `subtotal_exclusions` directly to `SheetRead`.
   - **`FmlHostFacts` (`: calc_func.HostFacts needs { SheetRead, calc_func.HostFacts }`):**
     - `is_present()` returns `true` when an outer host is present (forwarding outer `calc_func.HostFacts.is_present()`).
     - `caller()` returns `EvalRun`'s active `caller: Option<calc_value.CellKey>` (supporting D-function criterion switching via `run_for` and recording `BridgeRefusal.RequiresWorkbook` in `refusal_mtx` when `.None`, matching `cells.rs:591-596`) — it MUST NOT blindly forward to outer `calc_func.HostFacts.caller()`.
     - **All 12 flattened `WorkbookFacts` methods** on live `pkg/calc_func/services.blood:247-259` (`has_workbook_facts`, `cell_format`, `column_width`, `workbook_file`, `active_cell`, `top_left_cell`, `last_formatted_row`, `merged_areas`, `array_area`, `calculation_mode`, `application_facts`, `open_worksheets`): each checks `FmlHostFacts.caller()` first (recording `RequiresWorkbook` and returning `.None` / `false` / `[]` when `.None`), records `FactRead { request: ReadRequest { policy, purpose: .SheetMetadata, facets: .SheetMetadata }, subject: .Workbook, invalidation: .OnNextAuthorizedCalculation }` via `SheetRead.read_fact(...)` (matching `cells.rs:751-764`), and then forwards to outer `calc_func.HostFacts`.
     - **`formula_blocks_spill(cell)`** (`cells.rs:486-498`): calls outer `calc_func.HostFacts.is_formula(cell)` and records `FactRead { subject: .Cell(cell), purpose: .FormulaKind, facets: .FormulaKind, invalidation: .OnChange }` ONLY when `.Some(true)`.
     - **`last_used_row(sheet)`** records `FactInvalidation.ObservationOnly` (`cells.rs:723-735`); **`cube_connection_kind(connection)`** (`services.blood:259`) forwards to outer `calc_func.HostFacts.cube_connection_kind(connection)`; all remaining metadata queries (`pivot_data_cell`, `pivot_table_at`, `pivot_legacy_cell`, `is_external_sheet`, `is_formula`, `formula_text`, `formula_kinds`, `formula_texts`, `sheet_index`, `sheet_named`, `sheet_name`, `sheet_count`, `workbook_name`) record `FactInvalidation.OnChange` via `SheetRead.read_fact(...)` (with `caller()` guard on `sheet_index`, `sheet_named`, `sheet_count` and `ReadDenial` on `PivotLookup.NotModelled`, matching `cells.rs:520-749`) before forwarding to outer `calc_func.HostFacts`.
   - **`FmlReferenceText` (`: calc_func.ReferenceText needs { ReferenceCatalog, SheetRead }`):** Calls `bind_text_with_spill`, wrapping `SheetRead.spill_extent(anchor)` in `try { ... } catch { EvalWait { target } => { record (if policy == .DiagnosticSnapshot { .Missing { cell: target } } else { .Wait { target } }); return .Invalid } }` so even cold `INDIRECT("A1#")` parks cleanly (or refuses as `MissingInput` under `DiagnosticSnapshot`)! Appends resolved `GridArea`s to `resolved_mtx` (only emitted to `EvalObserver` if the call completes without waiting) and maps `names_another_workbook` to `.Invalid` (`#REF!`).
   - **`FmlCallables` (`: calc_func.CallableInvoker` — Deadlock-Free Move-Out / Unlock-Before-Callback Pattern):**
     Holding a `Mutex<EvalRun>` across a `LAMBDA` invocation would deadlock on nested HOFs (`=MAP(A1:A3, LAMBDA(x, REDUCE(0, B1:B3, LAMBDA(a, b, a+b+x))))`). Keep `EvalRun` strictly `std.Portable` (owned value fields only, zero borrowed `view` fields, satisfying `v0.0.25/share/skill/std.sig:5103` `Mutex.new<T: ?Discard + std.Portable>`). Then:
     1. Before `calc_func.invoke_slice`, move `run` into a stack-local `run_mtx: std.sync.Mutex<Option<EvalRun>>` and unlock.
     2. Inside `call` / `call_slice` / `call_slice_keeping_reference` / `criterion`: check `refusal_mtx` first; lock `run_mtx`, **move `run` out** via `std.mem.take<Option<EvalRun>>(mut slot)`, and **immediately unlock `run_mtx`**.
     3. Execute the child closure/criterion on the owned local `mut run` inside `try { ... } catch { EvalWait { target } => ... }`. Any nested HOF inside the `LAMBDA` allocates its own fresh stack `inner_run_mtx` + `provide { FmlCallables(...) }` — **zero shared lock, zero deadlock at arbitrary nesting depth!**
        - For resumable `call_slice` / `call_slice_keeping_reference` (`MAP`/`REDUCE`/`SCAN`/`BYROW`/`BYCOL`/`MAKEARRAY`/`GROUPBY`/`PIVOTBY`): if the child hits `EvalWait { target }`, `child_slice` leaves the child `BlockCursor` parked (`waiting_input = .Some(target)`) and returns `.Ok(.None)` so `calc_func`'s `ActiveTask` suspends in place without replaying earlier iterations or `RAND()` draws!
        - For synchronous `call`: `EvalWait` or `EvalFault` is stored in `refusal_mtx` and `.Err(calc_func.CallAbandoned {})` unwinds `calc_func`.
        - For **`criterion`** — exact live signature matching `pkg/calc_func/services.blood:356-362`:
          ```blood
          fn criterion(
              cell: calc_value.CellKey,
              records: calc_value.GridArea,
              record: u32,
              labels: [Vec<u16>],
              mut status: calc_soft87.FloatStatus,
          ) -> Result<Option<calc_value.CalcValue>, calc_func.CallAbandoned>
          ```
          Unlike Rust's `&LabelColumn<'_>` closure + `&FloatStatus`, `FmlCallables.criterion` builds the column-label matcher for `compile_criterion` directly from `labels: [Vec<u16>]` (case-insensitive Excel column-header match mapping matched column index `c` to `ReferenceOperand { sheet: .Sheet(records.sheet()), shape: .Cell(CellRef { row: .Relative(down), column: .Absolute(records.first().column() + c) }) }` with `down = records.first().row().to_i32() - cell.row().to_i32()`, matching `run.rs:5148-5158`), temporarily switches active `caller` via `run_for`, and passes `mut status` through `run.eval_criterion` so overflow flags propagate back to `pkg/calc_func/fam_database.blood:305`. On `EvalWait` or `EvalFault`, stores it in `refusal_mtx` and returns `.Err(calc_func.CallAbandoned {})`.
     4. Lock `run_mtx`, **move `run` back in**, and unlock.
   - **Non-Reentrant `PendingArguments` for Lazy Calls (`IF`/`IFERROR`/`IFNA`/`CHOOSE`, matching `run.rs:3247-3416, 5254-5278`):**
     Lazy calls **NEVER** re-enter `EvalRun` or evaluate branch blocks inside `PreparedArguments.argument`. Instead, `run_bridges.blood` implements Rust's exact pure non-reentrant `PendingArguments`:
     ```blood
     pub struct PendingArguments {
         pub values: Vec<Option<calc_value.CalcValue>>
         pub wanted: Option<u64>
     }
     impl calc_func.PreparedArguments for PendingArguments {
         fn count(p: PendingArguments) -> u64 { p.values.len() }
         fn argument(mut p: PendingArguments, index: u64) -> calc_value.CalcValue {
             match p.values[index] {
                 .Some(v) => v.clone()
                 .None => {
                     if p.wanted is .None { p.wanted = .Some(index) }
                     calc_value.CalcValue.error(ABANDONED)
                 }
             }
         }
         fn selected_before(p: PendingArguments, index: u64) -> bool {
             index > 0u64 && p.values[index] is .Some(_)
         }
     }
     ```
     `run.blood`'s `lazy_call_slice` + `PendingLazy { depth, values, wanted, cursor: BlockCursor }` drives branch `0` and any requested branch `wanted` natively outside `calc_func.invoke` via `block_slice` under `fails { EvalWait }`. Because branch `0` is always evaluated before `invoke` is first entered and `selected_before` is wired to live `pkg/calc_func/call.blood:9-18` & `pkg/calc_func/fam_logical.blood:70`, quantum slicing (`evaluate_slice`), operand-transactional `EvalContinuation` parking (e.g., `IF(TRUE, MAP(A1:A100, ...), 0)`), `IFERROR`/`IFNA` (`log_fallback_lazy`) error discrimination, and `wd_float_status_tested` on `IF` resume all work with zero re-entrancy and zero mutex locks!
   - **Post-Call Re-Raise Order (after `calc_func.invoke` / `invoke_slice` returns):** Take `run` back from `run_mtx`, then inspect `refusal_mtx` **FIRST** (matching `eval/run.rs:4025-4045`):
     1. `.Some(.Wait { target })` -> if `request.policy == .DiagnosticSnapshot` return `.Err(EvalFault.MissingInput { cell: target })`, else **`fail EvalWait { target }`**
     2. `.Some(.Eval { fault })` -> return `.Err(fault)`
     3. `.Some(.Missing { cell })` -> if `request.policy != .DiagnosticSnapshot && SheetRead.pending_producer(cell)` **`fail EvalWait { target: cell }`**, else return `.Err(EvalFault.MissingInput { cell })`
     4. `.Some(.Denied / .RequiresWorkbook / .Contract)` -> corresponding `EvalFault`
     5. `.None` + `FunctionFault.UnreadElement { cell }` -> `supplied(&arguments, cell)?` (or `fail EvalWait { target: cell }` if pending and not `DiagnosticSnapshot`)
     6. `.None` + other `FunctionFault` -> `EvalFault.Function` / `NotModelled`.
   - **Pass-Through Services:** `RandomSource`, `Collation`, `CubeProvider`, `ConditionalObserver` pass directly from caller; `WeekState` uses `ElementWeek` override during lifted `WEEKNUM`/`ISOWEEKNUM` elements and pass `WeekState` otherwise.

### 4.4 Auxiliary Services, Memory Layout & Zero-`Any` Tables

- **`service ReferenceCatalog` (`ref_bind.blood`):** All 12 lookup methods (`sheet_id`, `sheet_name`, `sheet_span`, `workbook_name`, `external_book`, `defined_name`, `table_by_name`, `table_containing`, `sheet_order`, etc.) with `ReferenceCatalog.Empty` default.
- **`service EvalObserver default EvalObserver.Null` (`plan.blood`):** Zero-cost `Null` layer in normal recalc; `EvalObserver.Capture` layer wrapping `Shared<Mutex<NodeRecorder>>` (`MAX_RECORDED_NODES = 4096`, `evaluated`, `wants_nodes`, `resolved`, `lambda_entered`, `lambda_left`) for `compile_traced` and tests.
- **`service UserFunctionHost default UserFunctionHost.Null` (`callable.blood`):** Dispatches registered UDFs (`Xll`, `Vba`, `JavaScript`, `Automation`, `RTD`, `Fetch`, `Import`) cleanly via `CallableHandle`/slot ID without `Rc<dyn UserFunction>`.
- **`service RtdCut` & `service RtdConnector` (`rtd.blood`):** Pure snapshot lookup (`get(topic) -> Option<RtdEntry>`) and topic connection (`connect(topic) -> RtdConnection fails { RtdReadError }`) shared by `RTD()` and `xlfRtd`.
- **Memory & Dense Tables:**
  - `PlanCache` (`plan.blood`): `std.SlotMap<CompiledPlan>` + `Map<u64, Vec<PlanId>>` hash-bucket interner + refcounts/eviction.
  - `EvalScratch` (`plan.blood`): reusable `stack: Vec<CalcValue>`, `locals: Vec<CalcValue>`, `closures: Vec<ClosureEntry>`, `deferred: Vec<DeferredEntry>`, `float_status: calc_soft87.FloatStatus`, `func_scratch: calc_func.FunctionCallScratch`.
  - `CallableHandle` high-bit encoding: bit 63 = `1` -> zero-alloc eta `FunctionValue` (`entry_idx` in low 63 bits); bit 63 = `0` -> index into `EvalScratch.closures`.
  - Scoped `provide { std.mem.Arena }` permitted for short-lived byte/UTF-16/buffer scratch inside compile/transform/eval passes (values never escape the `provide` block).

---

## 5. Subtle Excel Corner Cases & Anti-Regression Checklist

Workers and Critics MUST verify every item below before approving Chunk 3:

### Reference, Structured, `INDIRECT`, RTD & Assist Traps (1–17)
1. **RTD `+0.0` vs `-0.0` conflict (`rtd.rs:134, 293-301`):** Same `(topic, lease, sequence)` with `+0.0` then `-0.0` MUST return `RtdDisposition.ConflictingSequence` (bit-exact `representation_eq`, never IEEE `==`).
2. **RTD old-lease `Retire` (`rtd.rs:162-168, 462-487`):** Retiring `(topic, lease=1)` when `entries[topic].lease == 2` records tombstone `(topic, 1)` and bumps `version` while KEEPING lease `2`'s entry.
3. **`ReferenceLike.is_cell()` preservation (`eval/refops.rs:92-97`, `reference/tracked.rs:20-27`):** `E2 E2:E3` yields `ReferenceLike.cell(E2)`, whereas `E2:E2 E2:E3` yields `ReferenceLike.area(E2:E2)`. `ReferenceTracker` deduplicates by `(ReferenceLike, is_cell)`.
4. **Cross-sheet `@` implicit intersection (`eval/refops.rs:21-22, 169-189`):** `=@S1!C1:E10` on sheet `S2` at `D5` STILL picks `S1!D5`; multi-area refs always yield `#VALUE!`.
5. **Structured `#This Row` formula vs `INDIRECT` divergence (`structured.rs:28-33`, `text.rs:235-268`):** Outside data rows, `=Sales[@Qty]` -> **`#VALUE!`**, whereas `=INDIRECT("Sales[@Qty]")` -> **`#REF!`** (`TextReference.Invalid`).
6. **Structured `@` display bracket rule (`structured.rs:193-215`):** Drops inner brackets after `@` iff every char is `!is_ascii() || is_ascii_alphanumeric() || ch == '|'` (`A_b` -> `[@[A_b]]`, `A|b` -> `[@A|b]`, `€–\u{a0}é` -> `[@€–\u{a0}é]`).
7. **Unqualified `[y]` outside tables (`structured.rs:577-580`, `bind.rs:588-606`):** Returns `None` (NOT error) when `table_containing` is `Unknown`, preserving `LAMBDA([y], ...)`.
8. **Sheet-qualified structured ref (`bind.rs:623-666`):** `=SUM(Tab!Sales[Qty])` / `=SUM(Other!Sales[Qty])` drops qualifier iff sheet exists; unknown/span/external -> `BindError.StructuredReference`.
9. **Unknown single sheet vs 3D span (`bind.rs:841-860`):** `=Nope!A1` -> `Ok(SheetTarget.Deleted)` -> `#REF!` (catchable by `IFERROR`); unknown sheet in 3D span -> `Err(BindError.UnknownSheet)`.
10. **Sheet-qualified column-range trap (`bind.rs:765-769`):** `Data!A:Data!B` (A1) and `Data!C:Data!C` (R1C1) do NOT bind as single range sites when `right` carries `Qualifier.Sheet(_)`.
11. **`INDIRECT` spill `#` rejects ranges (`text.rs:114-125`):** `INDIRECT("B2:B2#")` returns `Invalid` BEFORE resolving the 1×1 rectangle.
12. **`INDIRECT` whitespace/control chars (`text.rs:111-113, 173-181`):** Trailing `' '` and `'\n'` trimmed; embedded `'\n'` / other controls / unpaired surrogates -> `NotModelled`; `\t`/`\r`/`\u{a0}` -> `Invalid` (except in unquoted sheet names -> `NotModelled`).
13. **3D refs vs defined names under structural edits (`transform.rs:19-30, 616-627, 828-888`):** 3D refs are unchanged by row/col Insert/Delete; `transform_name` moves ONLY `$`-absolute coords (`mixed_name_site` -> `Nm!#REF!` if absolute end deleted).
14. **Trim-range operators (`.:`, `:.`, `.:.`) survive every rewrite (`transform.rs:1008, 1545-1552`, `written.rs:146-153`, `template.rs:85-88`):** Single-cell/row/col R1C1 conversions expand `body + trimmed + body` so `:` never vanishes.
15. **`display_formula` strips ONE `_xludf.` prefix (`assist.rs:170-181, 243-252`):** Intentionally non-idempotent (`_xludf._xludf.SUM(2)` -> `_xludf.SUM(2)`); call on stored text only.
16. **Transposed paste absolute-inside-source rule (`transform.rs:1345-1413`):** `$G$9:$I$10` transposes if it intersects copied `source` block (120/120 rows in `transposed.tsv`).
17. **Blood `0.0.25` UTF-8/UTF-16 safety:** Never call `str.push_byte` for bytes `>= 0x80` (traps!); assemble UTF-8 via `std.bytes.Bytes` + `into_str`, and keep all `TextSpan` indices in UTF-16 code units matching `calc_syntax.TextSpan`.

### Evaluator, VM, Lifting, Boxed, Unread, Recursion & Eta Traps (18–30)
18. **Built-in shadows `LET`/`LAMBDA` in call position (`compile.rs:24-25, 758-761`):** `=LET(gcd,LAMBDA(a,b,a+b),gcd(48,36))` calls built-in `GCD` (= `12`).
19. **Root-only `NearZeroCheck` (`compile.rs:1221-1235`):** Never fires inside `(a-b)`, `-(a-b)`, `IF(...)`, `LET(..., a-b)`, or `IFERROR(...)`.
20. **Uncatchable recursion budget `#NUM!` (`run.rs:257-274, 789`):** `budget + cost + argc > 16_383` bypasses `IFERROR`/`ISERROR`/`ERROR.TYPE` and turns the entire formula into `#NUM!`.
21. **Eta `FunctionValue` wrong-arity self-return (`run.rs:3580-3587, 3910-3912`):** Calling eta `SUM` with 0 args evaluates args then returns the `FunctionValue` itself uncalled!
22. **Spill-over-self check precedes reading cell values (`run.rs:626-670`):** Must check `host.formula_blocks_spill(cell)` before calling `values_filling` to avoid false circularity when a blocking formula references the anchor.
23. **`IFS`/`SWITCH` eager expression eval + `as_area()` result (`run.rs:208, 2055-2110, 2196-2211`):** Dead branches still execute expressions (hitting recursion budget), range selectors are not dereferenced as values, and chosen ref returns `as_area()` (`E2` -> `E2:E2`).
24. **Lazy `IF`/`IFERROR`/`IFNA`/`CHOOSE` zero side-effects (`acceptance.rs:2703, 4205`):** Untaken branch executes 0 reads, 0 `EvalWait`s, 0 `RAND` draws, 0 observer callbacks.
25. **4-state boxed arrays (`Ordinary`/`Boxed`/`ValueBoxed`/`OverBox`) (`run.rs:4081-4135, 4855-4970`):** Non-lazy calls lift over boxed arrays even in `Legacy`; final `OverBox` (non-callable) materializes as `#VALUE!`.
26. **Lazy unread-element order & batching (`run.rs:3077-3200, 4240-4804`):** `=INDEX(B2:E2*1,1,1)` in `E2` succeeds without reading `E2`; `=SUM(B2:E2*1)` with `B2=#N/A` returns `#N/A` without reading `E2`; `supplied_in_order` batches unread fetches in a single copy so 350k-element `SUM` stays linear.
27. **Replay-safe suspension (`eval/run/tests/retry.rs`):** When `EvalWait` suspends a call or HOF `ActiveTask`, prior calls, `RAND()` draws, `MAP`/`REDUCE`/`GROUPBY` iterations, and buffered observer events (`Run.held`) are NEVER replayed on resume.
28. **Deadlock-free nested HOFs (`run_bridges.blood`):** `FmlCallables` MUST move `EvalRun` out of `run_mtx` and unlock before invoking child closures or D-function criteria.
29. **Subnormal & `-0.0` preservation (`numbers_at_the_edges.rs`):** Exact `std.f64.to_bits()` match across all 16 subnormal test families (`0x8000_0000_0000_0000` `-0.0`, signed subnormals, `FloatStatus` retention across suspensions).
30. **`compile` `Fpu` requirement (`calc_func.number_literal`):** `calc_func.number_literal` requires `calc_soft87.Fpu`; ensure `compile*` threads `needs { calc_soft87.Fpu }` (defaulting to `SoftAmdFpu`) so AMD/Intel vendor modes propagate consistently.

---

## 6. Verification & Chunk 3 Exit Gate Plan

All verification runs MUST export `PATH="/home/antigravity/.blood/bin:$PATH"` and `BLOOD_NO_VERDICT_CACHE=1`.

1. **Unit & Integration Suites (`BLOOD_NO_VERDICT_CACHE=1 blood test`):**
   - Port all **`163`** inline unit tests across `ref_tests.blood`, `rtd_assist_tests.blood` (including all **`4,551`** measured Excel formula-entry fixture rows read directly from `$DNACALC_ROOT`: `excel-entry.tsv` `3,822` + `money-r14-names.tsv` `282` + `money-r15-readings.tsv` `376` + `call-register-id-excel.json` `39` + `calc-func/tests/captures/hjd/oracle.capture.json` `32` / `5` rejections), `eval_tests.blood`, `retry_tests.blood` (`8` replay-safety/suspension tests), and `trace_tests.blood` (`8` single-pass trace tests).
   - Port all **`154`** integration tests in `acceptance_tests.blood` (`acceptance.rs`, `dc_51ka`, `f3`, `l1`, `l3`, `sheet_probes` = **`6,359`** probes, `ww28_criteria` = **`156`** rows, plus `transposed.tsv` = **`120`** rows — all read directly from `$DNACALC_ROOT`) and `edges_tests.blood` (`numbers_at_the_edges.rs` = **`16`** subnormal tests).
   - Zero vendored copies, zero skipped tests/rows, zero ULP tolerances, zero weakened assertions.
2. **Blood-Native `pkg/verify` Differential Fuzzing (`verify_diff_tests.blood`):**
   - `verify.compare` + `(seed: u64, mut t: std.Tape)` fuzzers (`blood test --engine vm` and native) covering reference binding/transforms, A1↔R1C1 round-trips, array lifting, `@`, `LET`/`LAMBDA`/HOFs, `INDIRECT`, structured refs, and `EvalWait` suspension equivalence (serial with arbitrary producer delays == fully-ready single-shot evaluation, `0` diffs). *(Note: per `v0.0.25/share/skill/pkg.sig:18333`, `verify.compare`'s `fast: I -> O from {}` and `full: I -> O from {}` closures have empty effect rows — `provide` pure layers such as `calc_soft87.SoftAmdFpu`, `calc_func.NullServices`, and test `SheetRead` layers inside those closures.)*
   - Live Rust-vs-BloodCell differential batch (`fml-diff`) via new `parity-driver-rust eval-fml` vs. `parity_driver eval-fml` comparing canonical JSONL (`u64` hex bits, `-0.0`, errors, arrays, faults) with `0` diffs.
3. **`./tools/parity-gate` Chunk 3 Exit Gate:**
   - `./tools/parity-gate --milestone chunk3` (`BLOOD_NO_VERDICT_CACHE=1`):
     - `blood check && blood lint` clean (zero errors, zero `unsafe` in `.blood`, `caps: []` verified).
     - All Chunk 1 & Chunk 2 gates remain 100.0% green (`252` x87, `224` arm-batch, `558×2` intel-batch, `41,030` witnesses, `87,819` func-captures, `532` sweep).
     - **`323 / 323` (`100.0%`, `0` ULP, `0` diffs)** on `crates/calc-fml/tests/captures/` (`dc_51ka` 183 + `dc_ibp2` 83 + `dc_l10u` 57) executed strictly through real `pkg/calc_fml` (`SheetRead` + `TraceReads` + `fails { EvalWait }`) and compared 1:1 against both Excel captures AND live `parity-driver-rust captures --crate fml`.
     - Live `fml-diff` batch (`0` diffs vs. Rust `calc-fml`).
     - Planted-fault negative checks extended with 2 real `fml-captures` faults (1-ULP LSB flip + error-code swap -> MUST exit non-zero).
   - `./tools/parity-gate --quick-status --milestone chunk3`: projected `~8.5–9.0s` (`<< 25s` Stop hook budget) with concise summary in the last `<= 1,500` characters.

---

## 7. Wave R3 Sync Audit Addendum (`77ec2d12` → `278a68fb4147d0d954cb6c0c8b82d635f5a2d31e`)

Synced `45` upstream commits across `crates/calc-fml` (**F1–F15**) + Critic Guardrail **G1**, preserving `docs/deviations/EXCEL_VS_RUST.md` **#1** (`ref_transform.blood` `split_range` R1C1→A1 trim-range fix):
- **Bucket 1 — Essential Excel Invariants (`F1–F5`, `F7–F15`):**
  - **F1 (`028c92313`, `287f5a54d`):** C API add-in `register_id` bare identifier callable through numeric values (`compile.blood`, `plan.blood`, `run.blood`).
  - **F2 (`86dabc17d`):** `HYPERLINK(array, array)` uses `first_element(names)` for every link; `bounds_lifted_text` (`CHOOSE`/`IFERROR`/`IFNA`) caps text `> 255` UTF-16 code units to `#VALUE!` in `lifted_lazy`/`lazy_element` (`run.blood`).
  - **F3 (`5c50db974`):** Non-waiting `read_ready_area` bridge without recording fatal wait/refusal (`sheet_read.blood`, `run_bridges.blood`); `LAMBDA` body `tail: true` near-zero adjustment (`compile.blood`); Analysis ToolPak value-class range `@` suppression (`legacy.blood`).
  - **F4 / F9 / F11 (`098fb00b7`, `91ce2b6d7`, `c8ef5624b`):** `CompiledPlan.{own_calls, joins_references, draws}` (`plan.blood`).
  - **F5 (`31a3d7e4d`):** `Lowering.named_span()` binds 3-D sheet span defined names as 3-D references (`compile.blood`).
  - **F7 / F12 / F14 / F15 (`0115a0eca`, `ab3b2b0f5`, `903885a72`, `b0009545f`, `f3db96fe4`):** `StructuralEdit.overwrites`, `ref_written.whole_lines`, `(1, max)` full-axis transform preservation, `relocated_sorted` (`Placing.Sorted`) + `shortened()`, and `ReferenceTracker.after_cut()` (`ref_transform.blood`, `ref_written.blood`, `ref_tracked.blood`, `assist.blood`).
  - **F8 / F10 / F13 (`35f8927c6`, `f54b7d107`, `3c1d320cd`, `63b72687e`):** `worksheet_formula_display` legacy `@` callback + `name_shows_intersection`; 1-row `[@Column]` `across = true`; `bind_name` `BinaryExpr` value check; `bind_text` vs `bind_text_with_spill` (`INDIRECT` rejects chained names & worked-out expressions as `#REF!`); defined-name `tail = true`, `1×1` array near-zero adjustment, `without_signed_zeros`, and `gives_reference(OFFSET|INDIRECT)` `@` suppression.
- **Bucket 2 — Blood-Native Upgrades (`F6`, `G1`):**
  - **G1 (`sheet_read.blood`):** Added defaulted companion service `pub service SheetReadyRead default SheetReadyRead.None` returning sparse `AreaReadOutcome` (preventing dense whole-column OOM and avoiding churn across all 19 `SheetRead` layers).
  - **F6 (`cfdd7eda1`):** BloodCell's capability-typed `needs { ... }` keeps nested `evaluate_slice` calls isolated without Rust's debug TLS guard.

---

## 8. Deliverable 2b Wave 2b-2 Sync Audit Addendum (`278a68fb` → `487f6c21b10b0bd94f058cc0533047cc2b9bef87`)

Synced `8` upstream commits across `crates/calc-fml` (**F2b-1..5**) + Critic Guardrails **G2b-2**, **G2b-3**, **G2b-6**, **G2b-7**, preserving `docs/deviations/EXCEL_VS_RUST.md` **#1** (`ref_transform.blood:3114-3140` `split_range_ends` R1C1→A1 trim-range fix):
- **Bucket 1 — Essential Excel Invariants (`F2b-1..5`):**
  - **F2b-1 (`7b845bb04`) + Guardrails G2b-2, G2b-3:** Added `Instruction.LazyCall.fallback_reference: bool` (`plan.blood`, hashed in `std.Hash`), per-argument `place_for_argument(place, target, li)` lowering in `lowering_call` (`compile.blood`, fixing `G2b-2`), `PendingLazy.range_fallback: bool` and `FrameResume.Lazy.fallback_reference: bool` (`run.blood`), returning un-materialized fallback references for tail `LAMBDA` `IFERROR`/`IFNA` and preserving blank cells in `lazy_finish` (`ms-emptybranch-*`).
  - **F2b-2 (`7b845bb04`):** Generalized `lowering_named_span` via recursive `lowering_span_of_name(depth)` (`compile.blood`) unwrapping `GroupingExpr`, shadowing-checking only at `depth == 0`, following chained defined names (`depth < MAX_NAME_NESTING`) without recording intermediate name uses, and accepting both `SheetSpan3DReferenceExpr` and `RangeExpr` (`spanwrap-functions`).
  - **F2b-3 (`7b845bb04`, `15a13c6bd`, `87fab80e4`, `74d800aed`) + Guardrail G2b-6:** Legacy `@` readback overhaul (`legacy.blood`): `IFERROR`/`IFNA` arg 1 staying `Place.Array`, `ReadbackShape.Untold`, `UnionExpr`/`IntersectionExpr`/`GroupingExpr` readback, `SWITCH`/`IFS` `paired_result` lifting, 2-arg `INDEX` computed-array check excluding `TRIMRANGE(`, `ff.base(args.len())` (**C2b-1**), and `LookupRange` (`XLOOKUP`) returning `.Untold` to preserve `@XLOOKUP` on re-entry.
  - **F2b-4 (`7b845bb04`):** `ReferenceOperand.instantiate_for_record` (`ref_types.blood`, `run.blood`) returns `Result<GridArea, PlacementError>` directly (removing `dc-bto1m` `NotModelled`): unqualified relative refs move over `records.sheet()` while explicit cross-sheet refs stay fixed (`ms-dbcriteria-*`).
  - **F2b-5 (`7b845bb04`) + Guardrail G2b-7:** Updated `keeps_second` (`ref_transform.blood`) so copy/fill preserves second-end sheet qualifiers (`=SUM(Data!B1:Data!B2)` → `=SUM(Data!B2:Data!B3)`), keeping Deviation **#1** (`split_range_ends`) intact.
- **Bucket 2 Perf (Deferred to Deliverable 3) & Bucket 3 Excluded:** `numbers.rs:52-56` (`name_bindings.is_empty()` **P8 addendum**) deferred to Deliverable 3; `dc-h25d7` Fast-Calc/Gradients/Goal-Seek (`allows.rs`, `slopes.rs`, `UserFunctionEffects` watching/asked/withholding/beyond) excluded from Campaign 1.

