# `calc_fml` (Formula Reference Binding, Compiler & Evaluator) — Rust ↔ BloodCell Sync Map

- **Status:** Approved, Implemented (Chunk 3), & Synced to `a9b172f4` (Work Area 1b Wave S1b **F1–F16 + F-UFE**)
- **Synced Rust Baseline:** `DnaCalc/DnaCalc` @ `a9b172f498785559a47d425cad347145cf8f7a57` (`master`, `2027-01-02`; synced from `df269046` / `487f6c21` / `278a68fb` / `77ec2d12`)
- **Blood Toolchain:** `v0.0.30`
- **Oracle Root Env Var:** `$DNACALC_ROOT` (default `../DnaCalc`; strictly read-only, never vendored)
- **BloodCell Target Package:** `pkg/calc_fml` (`namespace calc_fml`, `caps: []`, `test_caps: [.Env, .Fs, .Stdio]`, `deps: [calc_value, calc_soft87, calc_syntax, calc_func]`, `test_deps: [verify]`, zero `unsafe`, zero FFI, WASM32-clean)
- **Companion Pre-Code Audit:** [`docs/design/calc_fml-audit.md`](calc_fml-audit.md)
- **Syntax Cross-Reference (Chunk 1):** `$DNACALC_ROOT/crates/calc-fml/src/syntax/*` (`5` files, `2,762` LOC) already lives in `pkg/calc_syntax` — see [`docs/design/calc_syntax-map.md`](calc_syntax-map.md).
- **Diff Command for Future Syncs:**
  ```bash
  git -C "$DNACALC_ROOT" log a9b172f498785559a47d425cad347145cf8f7a57..HEAD -- \
    crates/calc-fml \
    crates/calc-macro-security
  ```

This map provides a complete, zero-ambiguity correspondence between every Rust source/test file in `crates/calc-fml` + `crates/calc-macro-security` and every planned BloodCell file in `pkg/calc_fml` (`26` production files + `8` test files = `34` files) plus Chunk 3 parity-harness extensions, so future upstream Rust commits translate cleanly.

---

## 1. Complete 1-to-1 Rust → BloodCell File Mapping

### 1.1 Manifest & Production Source Files (`26` Files in `pkg/calc_fml/`)

Note: Blood packages share a flat `namespace calc_fml` across sibling `.blood` files, so filenames carry subsystem prefixes (`ref_*`, `run_*`) and Rust's `src/lib.rs` re-export facade is unnecessary.

| Rust `$DNACALC_ROOT` File | LOC | BloodCell File (`pkg/calc_fml/`) | Primary Symbols & Structural Notes |
|---|---:|---|---|
| `crates/calc-fml/Cargo.toml` + `crates/calc-macro-security/Cargo.toml` | 51 | `package.blood` | `caps: []`, `test_caps: [.Env, .Fs, .Stdio]`, `deps: [calc_value, calc_soft87, calc_syntax, calc_func]`, `test_deps: [verify]`. Register `"pkg/calc_fml"` in `workspace.blood`. |
| `crates/calc-fml/src/lib.rs` | 106 | *(flat `namespace calc_fml`)* | No `mod.rs`/`lib.rs` re-export shim in Blood (Bucket 3 **B3-5**); cross-package callers use `calc_func.*` / `calc_syntax.*` / `calc_fml.*` directly. |
| `crates/calc-fml/src/syntax/{mod,token,lexer,tree,parser}.rs` *(5 files)* | *2,762* | **`pkg/calc_syntax/*`** *(Chunk 1 DONE)* | Already ported and verified; see [`docs/design/calc_syntax-map.md`](calc_syntax-map.md). `TokenKind` ordinal order `0..=32` already matches Rust for `ref_template.blood`. |
| `crates/calc-macro-security/src/lib.rs` | 486 | `macro_security.blood` | `TRUST_FLAG`, `MACROS_FLAG`, `SERVE_MACRO_LEVEL_FLAG`, `TRUST_ENV`, `VbaPolicy`, `MacroSecurity::{Off, Guarded, Unguarded}`, `Pin`, `env_pins`, `MacroPolicy`, `FileOrigin`, `MacroBlock`. Folded into `pkg/calc_fml` (Bucket 3 **B3-5**). |
| `crates/calc-fml/src/reference/mod.rs` | 432 | `ref_types.blood` | `FormulaAnchor`, `ReferenceNotation::{A1, R1C1}`, `AxisRef`, `CellRef`, `ReferenceShape`, `SheetTarget`, `ReferenceOperand`, `PlacementError`, `instantiate`, `instantiate_wrapped`, `instantiate_for_record`, `wrap_axis`, shared `splice_utf16` helper (Bucket 3 **B3-3**). |
| `crates/calc-fml/src/reference/notation.rs` | 308 | `ref_notation.blood` | `RefForm`, `Spelled::{Cell, Row, Column, OutsideGrid}`, `spell_a1`, `spell_a1_syntax`, `spell_r1c1`, `r1c1_axis`, `is_a1_cell`, `is_a1_column`, `is_r1c1_reference`. |
| `crates/calc-fml/src/reference/bind.rs` | 1,451 | `ref_bind.blood` | `service ReferenceCatalog` (default `.Empty`, Bucket 2 **B2-2**), `CellFormula` (plain value struct, **B3-2**), `ExternalBookRef`, `ExternalOperand`, `NameScope`, `NameEvaluationContext`, `NameUse`, `NameDefinition`, `BoundName`, `NameProbe`, `NameBindingProof`, `ReferenceSite`, `BindError` (12 variants), iterative `bind_references` over `SyntaxNodeId` (**B2-9**), `is_cell_callee`, `qualified_*`, `external_*`, `pair`, `ordered`. |
| `crates/calc-fml/src/reference/structured.rs` | 1,016 | `ref_structured.blood` | `TableInfo`, `TableLookup`, `TableColumnContext`, `TableSection`, `quote_table_column`, `display_table_references`, `stored_table_references`, `rename_table`, `lose_table`, `change_table_columns`, `table_as_range`, `rename_table_column`, `bind_structured`, `loses_a_column`, `structured_axes`. Reuses `calc_value.workbook_names_equal`. |
| `crates/calc-fml/src/reference/text.rs` | 1,279 | `ref_text.blood` | `MAX_NAME_DEPTH = 16`, `bind_text`, `bind_text_with_spill`, `bind_text_without_context` returning `calc_func.TextReference`. Calls `SheetRead.spill_extent` (`fails { EvalWait }`) when resolving `A1#`. |
| `crates/calc-fml/src/reference/transform.rs` | 3,154 | `ref_transform.blood` | `EditAxis`, `StructuralEdit` (8 variants), `WrittenQualifier`, `Qualify`, `ReferenceType`, `transform_formula`, `transform_name`, `transform_for_workbook`, `transform_name_for_workbook`, `convert_notation`, `convert_notation_with_type`, `convert_defined_name_r1c1`, `read_entry_in_r1c1`, `relocated`, `relocated_transposed`, `shift_formula_supported`, `format_sheet_qualifier` (delegating to `calc_func.sheet_name_needs_quotes`), `format_sheet_span_qualifier`, `format_workbook_sheet_qualifier`, `sheet_qualifier`, `column_letters`, `ordered_ends`. |
| `crates/calc-fml/src/reference/template.rs` | 329 | `ref_template.blood` | `FormulaTemplate { key, position_independent, reads_own_table }`, `formula_template`, `template_key`, `template_key_of_chars`. |
| `crates/calc-fml/src/reference/alike.rs` | 265 | `ref_alike.blood` | `written_alike_key`, `Relocator` (validates first move against `relocated`, then fast-path byte relocation). |
| `crates/calc-fml/src/reference/apply_names.rs` | 134 | `ref_apply_names.blood` | `named_area`, `apply_names` (provides local sheet-only `ReferenceCatalog` layer; no `Sheets<'a>` closure ceremony, **B3-2**). |
| `crates/calc-fml/src/reference/written.rs` | 161 | `ref_written.blood` | `written_references` (A1 uppercase, `ordered_ends`, sheet canonicalization, `'Data:Data'!A1` collapse, trim-op preservation). |
| `crates/calc-fml/src/reference/tracked.rs` | 302 | `ref_tracked.blood` | `ReferenceTracker`, `ReferenceView` (generational slots, lease refcounts, `(ReferenceLike, is_cell)` dedup, `pin`, `ExpiredView`, permanent `NotModelledEdit`, **B2-8**). Reuses `calc_func.{StoredReference, ReferenceHandleError}`. |
| `crates/calc-fml/src/reference/read.rs` + `eval/context.rs` + `eval/cells.rs` | 1,779 | `sheet_read.blood` | `EvalWait`, `CellReadOutcome`, `AreaReadOutcome`, `LazyAreaReadOutcome`, `service SheetRead` (`read_cell`/`read_area`/`spill_extent` `fails { EvalWait }`; `read_area_lazily` no `fails`), `@derive(Default)` `ReadTraceLog`, `service ReadTraceControl`, `layer SheetRead.TraceReads` (`Shared<Mutex<...>>` + `..`), `AreaSum`, `LineSearch`, `SpillExtent`, `CellRun`, `CellRead`, `ReadContractError`, `read_cells*`, `read_cell_by_area`, `SemanticEnvironment`, `PassServices`, `ReadPolicy` (`DiagnosticSnapshot` catches `EvalWait` -> `MissingInput` & forces `pending_producer = false`), `ReadPurpose`, `ObservableFacets`, `ReadRequest`, `FactInvalidation`, `FactSubject`, `FactRead`, `ReadDenial`, `FormulaEvaluationContext`, `MAX_LIFTED_CELLS = 1 << 24`, `value_of`, `values_of`, `values_filling`, `values_of_lazily` (pre-checks `cell_count == 1` -> `value_of` & `> MAX_LIFTED_CELLS`), `text_spill`, `formula_blocks_spill` (**B2-1**, **B3-1**). |
| `crates/calc-fml/src/eval/mod.rs` + `eval/closure.rs` | 1,787 | `plan.blood` | `CompiledPlan`, `Instruction` (28 variants), `Literal` (6 variants), `Admission` (5 variants), `PlanId`, `std.SlotMap`-backed `PlanCache` (**B2-5**), `FormulaInstance`, `instantiate`, `ClosureEntry`, `DeferredEntry`, `FUNCTION_VALUE_TAG = 1 << 63` (**B2-4**), `EvalScratch`, `EvalConfig` (explicit `call_depth_limit`, **B3-4**), `service EvalObserver default EvalObserver.Null` (**B2-3**), `NodeRecorder` (`MAX_RECORDED_NODES = 4096`), `RecordedNode`, `RecordedNodes`, `TracedNode`, `EvaluatedNode`, `UserFunctionEffects`, all static `CompiledPlan` queries for Chunk 4 `calc_engine`. |
| `crates/calc-fml/src/eval/builtins.rs` + `eval/reading.rs` + `eval/entry.rs` | 1,173 | `entry.blood` | `is_builtin`, dual A1/R1C1 `reading_names`/`Names.fails`/`a1_only_cell`, `GrammarRule` (13 variants), `Rejection`, `EntryRejection`, `check_entry`, `check_entry_in`, `entry_notation`, `operand_form`, `literal_forced_calls`, `saved_forced_calls`, `canonicalize_entry_numbers` (`MAX_ENTRY_NUMBER_DISPLAY_LEN = 21`). |
| `crates/calc-fml/src/eval/legacy.rs` | 755 | `legacy.blood` | 6-state `Place::{Value, Aggregate, Array, ArrayAggregate, Unknown, Lambda}`, `explicit_legacy_intersections`, `indirect_spill_anchor`, `display_saved_reference_operators`, `display_legacy_formula`, `apply_readback_edits`. |
| `crates/calc-fml/src/array_form.rs` | 1,286 | `array_form.blood` | Unified `array_form_walk` (`MAX_DEPTH = 512`, `Question::{Stored, Held, ReadsWhole}`), UTF-16 file-form edits (`_xlfn.`, `_xlws.`, `_xlpm.`, `_xlop.`, `_xleta.`, `_xlfn.SINGLE`, `_xlfn.ANCHORARRAY`, `_xlfn._TRO_*`, `[n]Sheet`), `named_books`, `with_book_names`, `intersection_edits`. |
| `crates/calc-fml/src/eval/refops.rs` + `eval/lift.rs` | 393 | `refops.blood` | `ref_range` (`:`), `ref_intersect` (` `, preserving `is_cell`), `ref_union` (`,`), `ref_implicit` (`@`), `ref_this_row`, `intersect_cell`, `CompiledPlan.own_row_references`, `lift_shape`, `lift_element`. |
| `crates/calc-fml/src/eval/compile.rs` | 3,554 | `compile.blood` | Iterative `Task`-stack compiler (`compile`, `compile_loaded`, `compile_with`, `compile_loaded_with`, `compile_traced`, `compile_traced_with_bindings`, `compile_loaded_traced_with_bindings`, `compile_criterion`, `analyze_loaded_names`), `Lowering`, `whole_blocks`, `NearZeroGuard`/`NearZeroCheck`, 3-D/trim/name lowering (`MAX_NAME_NESTING = 32`), `CompileError`. Threads `needs { calc_soft87.Fpu }`. |
| `crates/calc-fml/src/callable.rs` | 1,571 | `callable.blood` | `service UserFunctionHost default UserFunctionHost.Null` (**B2-6**), `CallableTable`, `CallableBindings`, `CallableBindingProof`, `CallableDescriptor`, `CallableParameter`, `CallableDocs`, `CallableProvider`, `MacroSecurity` admission, generational handle revocation, `_xll.` & file-URI normalization, `RTD`/`Fetch`/`Import`/macro-fn registration. |
| `crates/calc-fml/src/rtd.rs` | 488 | `rtd.blood` | `service RtdCut`, `service RtdConnector` (**B2-7**), `RtdDisposition` (7 variants), `RtdEvent::{Update, Retire}`, `RtdLedger` (immutable snapshot / `Shared<RtdSnapshot>`), `rtd_admit`, `RtdReadError`, `read_topic`, `RtdFunction`. Reuses `calc_func.{TopicKey, RtdLease, RtdEntry, RtdRead, RtdConnection, RtdTopicRead}`. |
| `crates/calc-fml/src/assist.rs` | 1,307 | `assist.blood` | `display_formula`, `display_formula_in`, `display_formula_functions`, `worksheet_formula_display` (8,192 UTF-16 cap), `shown_add_in_calls`, `stored_add_in_calls`, `TokenRole`, `HighlightRun`, `highlight`, `function_named`, `binding_form`, `unprefixed`, `ProposalKind`, `Scope`, `Proposal`, `Completion`, `complete`, `complete_in`, `LocalBinding`, `locals_at`, `local_bindings_at` (consumed by Chunk 5 F9 `PartEvaluator`), `CallSite`, `call_at`, `call_in`. |
| `crates/calc-fml/src/eval/run.rs` *(VM core, admission, lifting, lazy, boxed, recursion, eta)* | ~5,100 | `run.blood` | `evaluate`, `evaluate_slice`, `EvalContinuation`, `EvalStep`, `EvalFault` (7 variants), `BlockCursor`, `ResumePoint`, `PendingLazy`/`LazyNext` (driving branch `0` & branch `wanted` natively outside `calc_func.invoke`), `EvalRun` (`std.Portable` owned fields only), operand-transactional `EvalWait` suspension, `admit`/`admit_arguments`, `lifted_elements`/`lifted_lazy`, `ElementWeek`, `NearZeroCheck`, `RangeTurn`, 4-state boxed-array transitions, `RECURSION_BUDGET = 16_383`, eta wrong-arity self-return, `call_of_no_function`, `spill_blocked_over_itself`, `ISFORMULA`/`FORMULATEXT` extent fast-path, `MATCH` consecutive-probe reuse. |
| `crates/calc-fml/src/eval/run.rs` *(unread engine: L2358–2462, L3031–3200, L4240–4804)* | ~1,900 | `run_unread.blood` | `UnreadPlan`, `DeferredRun`, `lazy_reference`, `wait_for_order`, `STOP_AT_FIRST_ERROR` (41 fns + 8 `SELECTOR_FIRST`), `search_plan`, `ELEMENT_BY_ELEMENT`, `compared_plan`, `passes_unread`, single-copy `supplied_in_order`, `supplied`, `worked` (dense `EvalScratch.deferred` table, **B2-4**). |
| `crates/calc-fml/src/eval/run.rs` *(service bridges & UDF ctx: L4998–5278, L7854–8448)* | ~1,448 | `run_bridges.blood` | Zero-breakage `pkg/calc_func` bridge layers: `BridgeRefusal`, `FmlCellReader` (`is_present`/`reference_positions_known`/`reference_columns_known` = `true`, `search_line_exact(..., from_end)` -> `SheetRead.search_line`), `FmlHostFacts` (active `caller` w/ `run_for`, all 12 flattened `WorkbookFacts` methods w/ `OnNextAuthorizedCalculation`, `formula_blocks_spill`, `cube_connection_kind`), `FmlReferenceText`, deadlock-free move-out `FmlCallables` (`criterion(..., labels: [Vec<u16>], mut status: FloatStatus)` matching `pkg/calc_func/services.blood:356-362`), non-reentrant `PendingArguments` (`values: Vec<Option<CalcValue>>`, `wanted: Option<u64>`, `PreparedArguments.{count, argument, selected_before}` for `IF`/`IFERROR`/`IFNA`/`CHOOSE`), `post_call_reraise`, `UserCallContext` (`XllUncalcedUnwind`, `ProvisionalArguments`, `RtdCut`/`RtdConnector`, `evaluate_constant_expression`, `retain_reference`/`resolve_reference`). |
| **Total Production (`pkg/calc_fml/`)** | **32,920** | **`26` files** | **100% of `crates/calc-fml/src/` (excl. `syntax/`) + `crates/calc-macro-security/src/` accounted for.** |

### 1.2 Test Files (`8` Files in `pkg/calc_fml/`) & Parity Harness Extensions

| Rust Tests / Fixtures (`$DNACALC_ROOT`) | Count | BloodCell File | Notes |
|---|---:|---|---|
| `reference/{notation,bind,read,structured,text,transform,template,alike,apply_names,written,tracked}.rs` unit tests + `fixtures/transposed.tsv` | 47 tests + 120 rows | `pkg/calc_fml/ref_tests.blood` | Direct port of all 47 reference unit tests + live loader reading `$DNACALC_ROOT/crates/calc-fml/tests/fixtures/transposed.tsv` (zero vendoring). |
| `macro_security` (6) + `rtd.rs` (6) + `assist.rs` (13) + `callable.rs` (13) + `eval/{builtins,entry,legacy}.rs` (7) unit tests + 5 Excel formula-entry fixtures (`fixtures/entry/{excel-entry,money-r14-names,money-r15-readings}.tsv`, `fixtures/host_functions/call-register-id-excel.json`, `calc-func/tests/captures/hjd/oracle.capture.json`) | 45 tests + 4,551 Excel rows (`3,822` + `282` + `376` + `39` + `32`) | `pkg/calc_fml/rtd_assist_tests.blood` | Direct port of all 45 metadata, macro-security, RTD, assist, callable, entry, and legacy unit tests + live loaders reading all 5 Excel entry fixtures directly from `$DNACALC_ROOT` (zero vendoring, zero skipping). |
| `eval/{cells,compile,lift,refops,run}.rs` unit tests | 55 tests | `pkg/calc_fml/eval_tests.blood` | Direct port of all 55 VM, compiler, lifting, refop, and `SheetRead`/`TraceReads` unit tests. |
| `eval/run/tests/retry.rs` | 8 tests | `pkg/calc_fml/retry_tests.blood` | Direct port of all 8 replay-safety, `EvalWait` suspension, `RAND()` non-replay, and in-place HOF wait tests. |
| `eval/run/tests/trace.rs` | 8 tests | `pkg/calc_fml/trace_tests.blood` | Direct port of all 8 `compile_traced` + `EvalObserver` single-pass node trace tests. |
| `tests/acceptance.rs` + `acceptance/{dc_51ka,f3,l1,l3,sheet_probes,ww28_criteria}.rs` + `fixtures/{sheet_probes/*.json,ww28_criteria/criteria.json}` | 138 tests + 6,359 probes + 156 rows | `pkg/calc_fml/acceptance_tests.blood` | Complete port of `acceptance.rs` suite + live JSON loaders reading `$DNACALC_ROOT/crates/calc-fml/tests/fixtures/sheet_probes/*.json` (20 files) and `ww28_criteria/criteria.json`. |
| `tests/numbers_at_the_edges.rs` | 16 tests | `pkg/calc_fml/edges_tests.blood` | Exact `std.f64.to_bits()` subnormal & `-0.0` verification across all 16 edge families through `calc_fml.evaluate`. |
| *(BloodCell-native verification)* | Fuzz + diff | `pkg/calc_fml/verify_diff_tests.blood` | `pkg/verify` (`verify.compare` + `(seed: u64, mut t: std.Tape)`) fuzzers for refs, A1↔R1C1, lifting, `LET`/`LAMBDA`, `EvalWait` delay-invariance (arbitrary producer wait order == ready eval). |
| `crates/calc-fml/tests/captures/{dc_51ka,dc_ibp2,dc_l10u}` | 323 targets | `tools/parity_driver/fml_captures.blood` + `tools/parity-driver-rust/src/eval_fml.rs` + `tools/parity-gate` | Real `pkg/calc_fml` capture runner (`eval-fml-captures`), live Rust-vs-BloodCell differential evaluator (`eval-fml`), planted 1-ULP & error-swap negative checks, `--milestone chunk3` & `--quick-status --milestone chunk3`. |

---

## 2. Intentional Blood-Native Structural Differences (For Future Rust Diffs)

When porting future upstream commits from `git log 487f6c21b10b0bd94f058cc0533047cc2b9bef87..HEAD -- crates/calc-fml crates/calc-macro-security`, apply these exact translation rules:

| Rust Pattern in `DnaCalc` | BloodCell `pkg/calc_fml` Equivalent | Translation Rule for Future Commits |
|---|---|---|
| `&mut dyn ReferenceReader` + `MissingInput` + `pending_producer` polling | `service SheetRead` (`read_cell`/`read_area`/`spill_extent` `fails { EvalWait }`; `read_area_lazily` no `fails`) | Any new strict read path uses `SheetRead.*(...)?`; any new lazy range path uses `SheetRead.read_area_lazily(...)` (never raises `EvalWait`). |
| `ReferenceReader::display_reads(bool)` | `ReadTraceControl.set_paused(bool)` on `layer SheetRead.TraceReads` | Wrap trace-only value formatting in `set_paused(true)` / `set_paused(false)`. |
| `SharedReader` / `ReaderCells` / `ReaderHost` / `Callables` / `TextBinding` `RefCell` wrappers | Stack `view std.sync.Mutex<...>` adapters in `run_bridges.blood` + move-out `FmlCallables` (`EvalRun` kept `std.Portable`) | Any new `calc_func` service call goes through `run_bridges.blood`; always check `refusal_mtx` FIRST after `calc_func.invoke*` returns and re-raise `EvalWait` (or `MissingInput` under `DiagnosticSnapshot`). Keep `PendingArguments` pure and non-reentrant (`BlockCursor` runs branches outside `invoke`). |
| `&dyn ReferenceCatalog` / `CellFormula<'c>` / `Sheets<'a>` | `service ReferenceCatalog` (`ref_bind.blood`) | Add new catalog queries as methods on `service ReferenceCatalog` (with `.Empty` default). |
| `Option<&mut dyn EvaluationObserver>` | `service EvalObserver default EvalObserver.Null` (`plan.blood`) | Add new observer hooks as methods on `EvalObserver` with empty default in `.Null`. |
| `Arc<dyn OpaqueCallable>` + `Any::downcast_ref` & `Arc<dyn Any>` + `OnceLock` | `calc_value.CallableHandle` (`1 << 63` eta tag / `EvalScratch.closures`) & `calc_value.UnreadWorkId` (`EvalScratch.deferred`) | Add fields directly to `ClosureEntry` or `DeferredEntry` in `plan.blood`; never reintroduce `Any`. |
| `HashMap<u64, Vec<Weak<CompiledPlan>>>` + `Arc<CompiledPlan>` | `std.SlotMap<CompiledPlan>` + `PlanId` in `PlanCache` (`plan.blood`) | Compare `PlanId` values instead of `Arc::ptr_eq`. |
| `Rc<dyn UserFunction>` / `Box<dyn UserFunctionInvocation>` | `service UserFunctionHost default UserFunctionHost.Null` (`callable.blood`) | Route new UDF host callbacks through `UserFunctionHost`. |
| `thread_local! CALL_DEPTH_LIMIT` | `EvalConfig.call_depth_limit` (`plan.blood`) | Pass custom stack-depth limits explicitly via `EvalConfig` / `FormulaEvaluationContext`. |
| `crates/calc-fml/src/eval/run.rs` (8,448 LOC monolith) | Split into `run.blood` (VM core) + `run_unread.blood` (unread engine) + `run_bridges.blood` (service bridges) | Route unread-planner diffs to `run_unread.blood`, `calc_func`/UDF bridge diffs to `run_bridges.blood`, and VM/lifting/boxed diffs to `run.blood`. |
| `crates/calc-macro-security/src/lib.rs` | `pkg/calc_fml/macro_security.blood` | Apply upstream `calc-macro-security` diffs directly to `macro_security.blood`. |
| Duplicated `Vec<u16>` `.splice()` loops | Shared `splice_utf16` helper in `ref_types.blood` | Use `splice_utf16` for all UTF-16 `TextSpan` rewrites; never call `str.push_byte` for non-ASCII bytes. |

---

## 3. Existing BloodCell Primitives Workers MUST Reuse (Do NOT Re-Implement)

All symbols below are already implemented and verified in Chunks 1 & 2:

| Upstream Package | Existing File(s) | Verified Symbols to Call Directly |
|---|---|---|
| **`pkg/calc_value`** | `grid.blood` | `CellKey`, `GridArea`, `Selection`, `GridError`, `MAX_ROWS = 1_048_576`, `MAX_COLUMNS = 16_384`, `SheetId` |
| **`pkg/calc_value`** | `id.blood` | `NameId`, `TableId`, `NodeId`, `IdAllocator<T>`, `NameScope`, `NameKey` |
| **`pkg/calc_value`** | `value.blood` | `CalcValue`, `CoreValue`, `CalcArray`, `ArrayShape`, `ArrayExposure` (`Ordinary`/`Boxed`/`ValueBoxed`/`OverBox`), `ExcelText`, `ReferenceLike` (`cell`, `area`, `from_areas`, `three_d`, `is_cell`, `spans_sheets`, `sheet`), `WorksheetErrorCode`, `CallableValue`, `CallableHandle`, `CallableArityShape`, `UnreadWorkId`, `ValueMetadata`, `worked_out`, `shown_as_spill_cell`, `same_callable`, `representation_eq` |
| **`pkg/calc_value`** | `name_case.blood`, `numeric.blood` | `workbook_names_equal`, `defined_names_equal`, `parameter_names_equal`, `fold_workbook_name`, `fold_defined_name`, `fold_parameter_name`, `Processor`, `NumericMode` |
| **`pkg/calc_soft87`** | `fpu.blood`, `float_status.blood`, `chains.blood` | `service Fpu` (`SoftAmdFpu`, `SoftIntelFpu`), `FloatStatus`, `adjust_final_sum` |
| **`pkg/calc_syntax`** | `dialect.blood`, `token.blood`, `lexer.blood`, `tree.blood`, `parser.blood`, `unparser.blood`, `name_classes.blood` | `FormulaForm`, `TemplatePlacement`, `SemanticTemplateKey`, `TextSpan`, `TokenKind` (33 variants in exact Rust ordinal order), `Token`, `SyntaxKind`, `SyntaxNodeId`, `TokenId`, `SyntaxTree`, `parse_formula`, `unparse`, `format_formula`, `name_character`, `address_name_character`, `parse_a1_column_number`, `a1_column`, `column_to_a1`, `area_cell_count`, `MAX_FUNCTION_NESTING = 64` |
| **`pkg/calc_func`** | `entry.blood`, `call.blood`, `services.blood`, `catalogue_types.blood`, `address.blood`, `udf.blood` | `catalogue_resolve*`, `FunctionCallTarget.{check_entry, check_called, is_resumable, parameter_class, entry_class, legacy_place, legacy_lifts_over_references, held_references, three_d_place, takes_criterion, lifts_arrays, padding_precedes_call, traits, argument_demand, result_form, arity, runs_criteria}`, `invoke`, `invoke_slice`, `PreparedArguments`, `FunctionCallScratch`, `EvalEnv`, `FunctionFault`, `TextReference`, `RunningSum`, `SubtotalExclusions`, `ExactLookupKey`, `selects_whole_result`, `selected_result`, `selector_says`, `LogicalSelection`, `literal_scale_is_readable`, `number_literal`, `file_form`, `file_shape_rule`, `file_prefix`, `file_unprefixed`, `invariant_call_spelling`, `missing_file_prefix`, `file_form_lifts_range`, `lifts_only_array_constants`, `rejects_multi_cell_reference`, `refuses_range_by_turns`, `trim_reference_*`, `operator_file_spelling`, `binding_form`, `binding_spelling`, `is_toolpak`, `bounds_computed_text`, `returns_array`, `shows_answer_over_whole`, `asks_only_which_cells`, `sheet_name_needs_quotes`, `column_letters_from_index`, `quote_sheet_text_if_needed`, `TopicKey`, `RtdLease`, `RtdEntry`, `RtdRead`, `RtdConnection`, `RtdTopicRead`, `StoredReference`, `ReferenceHandleError`, `rtd_arguments`, prefix constants (`FUTURE_FUNCTION_PREFIX`, `WORKSHEET_FUNCTION_PREFIX`, `USER_DEFINED_FUNCTION_PREFIX`, `PARAMETER_PREFIX`, `OPTIONAL_PARAMETER_PREFIX`, `FUNCTION_VALUE_PREFIX`, `FILE_NAME_PREFIXES`, `RTD_PROVIDER`). |

---

## 4. Disjoint 4-Worker Phase B File Ownership Map

All `26` production files and `8` test files in `pkg/calc_fml/` are partitioned cleanly across **4 parallel Workers** with **ZERO file overlap** and balanced Rust source volume (~7.1k–8.8k LOC each). Because Blood compiles all files in `pkg/calc_fml/` as a single flat `namespace calc_fml`, Workers 1–4 can write in parallel once the Critic approves this audit and map, using the exact public contracts in §4 of [`calc_fml-audit.md`](calc_fml-audit.md).

### 4.1 Phase B1 — Core Package Construction (`26` Production + `5` Unit Test Files)

| Worker | Owned Production Files (`pkg/calc_fml/`) | Owned Unit Test File(s) | Rust Source Volume | Scope Summary |
|---|---|---|---:|---|
| **Worker 1** *(Ref Core & Transforms)* | `package.blood` *(+ `workspace.blood` member)*, `ref_types.blood`, `ref_notation.blood`, `ref_bind.blood`, `ref_structured.blood`, `ref_text.blood`, `ref_transform.blood`, `ref_template.blood`, `ref_alike.blood`, `ref_apply_names.blood`, `ref_written.blood`, `ref_tracked.blood` *(12 files)* | `ref_tests.blood` *(47 tests + 120 `transposed.tsv` rows)* | ~8,831 LOC | Complete A1/R1C1 coordinate & binding model, `service ReferenceCatalog`, structured tables, `INDIRECT` text binder, structural transforms, template keys, fast `Relocator`, `apply_names`, `written_references`, `ReferenceTracker`, shared `splice_utf16`. |
| **Worker 2** *(Metadata, Entry, Legacy, Assist, RTD & Callables)* | `macro_security.blood`, `rtd.blood`, `assist.blood`, `callable.blood`, `entry.blood`, `legacy.blood`, `array_form.blood` *(7 files)* | `rtd_assist_tests.blood` *(45 tests + 4,551 Excel entry fixture rows read directly from `$DNACALC_ROOT`)* | ~7,066 LOC | Macro security policy, functional `RtdLedger` + `RtdCut`/`RtdConnector`, editor `assist` (`display_formula*`, `highlight`, `complete*`, `local_bindings_at`, `call_in`), `CallableTable` + `UserFunctionHost`, entry gate (`check_entry*`, dual A1/R1C1 reading), 6-state `Place`, unified `array_form_walk`. |
| **Worker 3** *(SheetRead, Plan IR, RefOps & Compiler)* | `sheet_read.blood`, `plan.blood`, `refops.blood`, `compile.blood` *(4 files)* | `trace_tests.blood` *(8 trace tests)* | ~7,513 LOC | `EvalWait`, `service SheetRead`, `layer SheetRead.TraceReads`, `ReadTraceControl`, `CellRun` validation, `CompiledPlan` (28 instructions), `SlotMap`-backed `PlanCache`, `EvalScratch`, `service EvalObserver`, `NodeRecorder`, `refops` + `lift`, iterative `Task`-stack compiler (`compile*`, `compile_traced*`, `compile_criterion`, `whole_blocks`, `NearZeroGuard`). |
| **Worker 4** *(VM Evaluator, Unread Engine & Bridges)* | `run.blood`, `run_unread.blood`, `run_bridges.blood` *(3 files)* | `eval_tests.blood` *(55 tests)*, `retry_tests.blood` *(8 retry/suspension tests)* | ~8,448 LOC | Operand-transactional block VM (`evaluate`, `evaluate_slice`, `EvalContinuation`), admission/lifting, 4-state boxed arrays, `RECURSION_BUDGET`, eta values, lazy unread-element planner (`run_unread.blood`), deadlock-free zero-breakage `pkg/calc_func` & `UserFunctionHost` bridges (`run_bridges.blood`). |
| **Phase B1 Total** | **`26` production files (0 overlap)** | **`5` unit test files (`163` tests)** | **31,858 LOC** *(+ `1,062` test/root)* | Full `pkg/calc_fml` compiles cleanly under `blood check && blood lint && BLOOD_NO_VERDICT_CACHE=1 blood test`. |

### 4.2 Phase B2 — Acceptance Suites, Differential Fuzzing & Parity Harness Wiring (`3` Test Files + `tools/`)

Once Phase B1 compiles and all 163 unit tests pass, Phase B2 lands with strictly disjoint ownership:

| Owner | Owned Files | Deliverable & Gate |
|---|---|---|
| **Worker 1 (B2)** | `pkg/calc_fml/acceptance_tests.blood` | Ports `acceptance.rs`, `dc_51ka`, `f3`, `l1`, `l3`, 20 `sheet_probes/*.json` (**6,359** probes), and `ww28_criteria/criteria.json` (**156** rows). |
| **Worker 2 (B2)** | `pkg/calc_fml/edges_tests.blood` | Ports all 16 `numbers_at_the_edges.rs` bit-exact subnormal/`-0.0` evaluation suites. |
| **Worker 3 (B2)** | `pkg/calc_fml/verify_diff_tests.blood` | `pkg/verify` `verify.compare` + `(seed: u64, mut t: std.Tape)` differential & `EvalWait`-delay-invariance fuzzers (provide pure layers inside `fast`/`full` closures to satisfy `verify.compare`'s `from {}` empty effect row per `pkg.sig:18333`). |
| **Worker 4 (B2 / Harness)** | `tools/parity-driver-rust/src/{main.rs, eval_fml.rs}`, `tools/parity_driver/{package.blood, main.blood, fml_captures.blood}`, `tools/parity-gate` | Real `pkg/calc_fml` `eval-fml-captures` (**323/323**), live Rust-vs-BloodCell `eval-fml` diff batch, 2 planted `fml` negative checks, `--milestone chunk3` & `--quick-status --milestone chunk3` (`< 25s`, `<= 1,500` chars). |

---

## 5. Wave R3 Sync Additions (`77ec2d12` → `278a68fb4147d0d954cb6c0c8b82d635f5a2d31e`)

| Upstream Rust File / Feature | BloodCell File (`pkg/calc_fml/`) | Wave R3 Symbols & Notes |
|---|---|---|
| `eval/{compile,mod,run}.rs` (`028c92313`, `287f5a54d`) | `compile.blood`, `plan.blood`, `run.blood` | `register_id` call-through-numeric-value (`registered` block, `UserCall { argc: FRAME_ARGUMENTS }`, **F1**). |
| `eval/run.rs` (`86dabc17d`, `cfdd7eda1`, `f54b7d107`) | `run.blood` | `HYPERLINK` array+array first-name collapse, `bounds_lifted_text` 255-unit cap in `lifted_lazy`/`lazy_element` (**F2**), `1×1` array near-zero (**F10**), isolated `evaluate_slice` (**F6**). |
| `eval/{cells,compile,legacy}.rs` (`5c50db974`, `f54b7d107`, `3c1d320cd`) | `sheet_read.blood`, `run_bridges.blood`, `compile.blood`, `legacy.blood` | `service SheetReadyRead default SheetReadyRead.None` (**G1**), non-waiting `FmlCellReader.read_ready_area`, `LAMBDA` & name `tail = true`, ToolPak / `OFFSET`/`INDIRECT` `@` suppression, `name_shows_intersection` (**F3, F10, F13**). |
| `eval/mod.rs` (`098fb00b7`, `91ce2b6d7`, `c8ef5624b`) | `plan.blood` | `CompiledPlan.{own_calls, joins_references, draws}` (**F4, F9, F11**). |
| `eval/compile.rs` (`31a3d7e4d`, `35f8927c6`) | `compile.blood` | `Lowering.named_span()` 3-D named spans (**F5**); 1-row `[@Column]` `across = true` (**F8**). |
| `eval/entry.rs` (`f54b7d107`) | `entry.blood` | `without_signed_zeros(text)` (**F10**). |
| `assist.rs`, `reference/{text,transform,written,tracked}.rs` | `assist.blood`, `ref_text.blood`, `ref_transform.blood`, `ref_written.blood`, `ref_tracked.blood` | `StructuralEdit.overwrites` (**F7**), `worksheet_formula_display` name callback & `bind_name` `BinaryExpr` (**F8**), `whole_lines` & `(1, max)` (**F12**), `bind_text` vs `bind_text_with_spill` (**F13**), `relocated_sorted`/`shortened` preserving `EXCEL_VS_RUST.md` #1 (**F14**), `after_cut()` (**F15**). |

---

## 6. Deliverable 2b Wave 2b-2 Sync Additions (`278a68fb` → `487f6c21b10b0bd94f058cc0533047cc2b9bef87`)

| Upstream Rust File / Feature | BloodCell File (`pkg/calc_fml/`) | Wave 2b-2 Symbols & Notes |
|---|---|---|
| `eval/{mod,compile,run}.rs` (`7b845bb04`) | `plan.blood`, `compile.blood`, `run.blood` | `Instruction.LazyCall.fallback_reference`, per-arg `place_for_argument` in `lowering_call` (**G2b-2**), `PendingLazy.range_fallback` + `FrameResume.Lazy.fallback_reference` + `lazy_finish` blank/ref preservation (**F2b-1**, **G2b-3**). |
| `eval/compile.rs:2538-2595` (`7b845bb04`) | `compile.blood` | Recursive `lowering_span_of_name` with `GroupingExpr`, `depth == 0` shadowing, chained names, and `RangeExpr` (**F2b-2**). |
| `eval/legacy.rs` (`7b845bb04`, `15a13c6bd`, `87fab80e4`, `74d800aed`) | `legacy.blood` | `ReadbackShape.Untold`, `Place.argument` `IFERROR`/`IFNA` arg 1, `UnionExpr`/`IntersectionExpr`/`GroupingExpr`, `SWITCH`/`IFS` `paired_result`, 2-arg `INDEX` excluding `TRIMRANGE(`, `ff.base`, `@XLOOKUP` `LookupRange` (**F2b-3**, **G2b-6**). |
| `reference/mod.rs:347-395`, `eval/run.rs:3953-3960` (`7b845bb04`) | `ref_types.blood`, `run.blood` | `ReferenceOperand.instantiate_for_record -> Result<GridArea, PlacementError>` cross-sheet fixed vs unqualified relative (**F2b-4**). |
| `reference/transform.rs:1632-1645` (`7b845bb04`) | `ref_transform.blood` | `keeps_second` preserving second-end sheet qualifier on copy/fill while preserving `EXCEL_VS_RUST.md` **#1** (`split_range_ends`) (**F2b-5**, **G2b-7**). |
| Wave 2b-2 unit tests | `sync_r3_tests.blood` | `D2bSheetRead` + 5 dedicated tests covering `F2b-1..5` and Deviation **#1**. |

---

## 7. Work Area 1b Wave S1b Sync Additions (`df269046` → `a9b172f498785559a47d425cad347145cf8f7a57`)

| Items | BloodCell File(s) (`pkg/calc_fml/`) | Summary |
|---|---|---|
| **F1–F4** | `array_form.blood`, `assist.blood`, `callable.blood`, `rtd.blood` | `address_axes`, `numbered_books`, folder-aware external link matching, `Shape.chosen` + `takes_one_choice`, `FORMULATEXT` uppercase normalization & `hidden` completion skip, `CallableDescriptor.hidden`, `CallableTable.xll_functions()`, in-place `RtdLedger.admit`. |
| **F5–F11** | `sheet_read.blood`, `run_bridges.blood`, `ref_{structured,text,written,transform}.blood`, `entry.blood`, `refops.blood` | `SheetRead.{read_unfiled, holds_a_cell}`, `FmlBridgeControl.take_each_time`, `qualified_table`/`respell`, 5 `INDIRECT` text-ref fixes, qualified written order, `kept_at_the_edge`/`qualified_pair`/`Rect.pulled`/`stays` (preserving Deviation **#1** at `ref_transform.blood:3424-3445` & `L3508`), `.IntersectionExpr` bare-fn rule, `refops` `#CALC!`/`#SPILL!` → `#VALUE!`. |
| **F12–F16, F-UFE** | `numbers.blood`, `plan.blood`, `compile.blood`, `legacy.blood`, `run.blood` | `FormulaInstance.surely_reads`, `Instruction.{ImplicitOffset, WholeReference, KeepReferences}`, `CompiledPlan.picked_from_references`, `runs_for_each_reference`, `UserFunctionEffects.{purpose, watching, asked, withholding}`, 12 compiler updates, `with_lambda_intersections`/`without_lambda_intersections` & full legacy `@` readback overhaul, 15 VM runtime updates (`fixed`, `keeps_references`, `note_each_time`, array near-zero, `refuses_a_blank_value`, `toolpak_error`, `ROUNDUP`/`ROUNDDOWN` probe, `IFERROR`/`IFNA` & scalar `IF` blank preservation). Fast-calc/gradients `allows.rs`/`slopes.rs` (**F17**) deferred to Campaign 3. |


