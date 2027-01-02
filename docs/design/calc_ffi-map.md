# `calc_ffi` (Layered C ABI — Layers 1, 2, 3 & CLI Branding) — Rust ↔ BloodCell Sync Map

- **Status:** Approved, Implemented (Chunk 5), & Verified Synced at `a9b172f4` (Work Area 1b Wave S2 **FFI1–FFI13**, **52** portable native `dna_*` symbols)
- **Synced Rust Baseline:** `DnaCalc/DnaCalc` @ `a9b172f498785559a47d425cad347145cf8f7a57` (`master`, `2027-01-02`; synced from `df269046` / `487f6c21` / `278a68fb` / `77ec2d12`; strictly read-only)
- **Blood Toolchain:** `v0.0.30`
- **Oracle Root Env Var:** `$DNACALC_ROOT` (default `../DnaCalc`; strictly read-only, never vendored)
- **BloodCell Target Package:** `pkg/calc_ffi` (`namespace calc_ffi`, `entry: "calc_ffi.main"`, `caps: [.Clock, .Env, .Stdio, .Tty, .Scheduler]`, `deps: [calc_value, calc_soft87, calc_x87_hw (allow_ffi: true), calc_syntax, calc_func, calc_fml, calc_doc_model, calc_engine]`)
- **Companion Pre-Code Audit:** [`docs/design/calc_ffi-audit.md`](calc_ffi-audit.md)
- **Diff Command for Future Syncs:**
  ```bash
  git -C "$DNACALC_ROOT" log a9b172f498785559a47d425cad347145cf8f7a57..HEAD -- \
    crates/calc-ffi-functions \
    crates/calc-ffi-formulas \
    crates/calc-formula-kernel \
    crates/calc-formula-host \
    crates/calc-hosting-ffi
  ```

This map establishes a 100% complete, zero-omission correspondence between every upstream Rust FFI crate (`calc-ffi-functions`, `calc-ffi-formulas`, `calc-formula-kernel`, `calc-formula-host`, `calc-hosting-ffi`), every single one of the **52** portable native `dna_*` C ABI symbols (`14` L1 + `18` L2 incl. `dna_convert` + `20` L3), and every upstream Rust test & C example, mapped to their exact BloodCell `pkg/calc_ffi` equivalents.

---

## 1. Complete Rust → BloodCell File Mapping

### 1.1 FFI Crates (`calc-ffi-functions`, `calc-ffi-formulas`, `calc-hosting-ffi`)

| # | Rust `$DNACALC_ROOT` File | LOC | BloodCell File (`pkg/calc_ffi/`) | Primary Symbols & Structural Notes |
|---:|---|---:|---|---|
| — | `crates/calc-ffi-{functions,formulas}/Cargo.toml`, `crates/calc-hosting-ffi/Cargo.toml` | 84 | `package.blood` *(+ `workspace.blood`)* | Single unified `pkg/calc_ffi` member (**B2-8**, **B3-4**); `entry: "calc_ffi.main"`; `ffi.common.c_sources: ["c/fpu_guard.c"]` (0 external `libs`/`ld_flags`); `calc_x87_hw` with `allow_ffi: true`. |
| 1 | `crates/calc-ffi-functions/include/dnacalc_functions.h` | 155 | *(read directly from `$DNACALC_ROOT` in C11 harness; cross-checked vs `--emit-header`)* | Official Layer 1 C header (14 functions + 7 `static inline` constructors). Verified layout-identical via `tests_c/test_layout_assert.c`. |
| 2 | `crates/calc-ffi-functions/src/fpu.rs` | 82 | `c/fpu_guard.c` + `abi_types.blood` | x86/x86_64 `fnstenv`/`fnclex`/`stmxcsr`/`ldmxcsr(0x1F80)` & `fldenv`/`ldmxcsr` save/restore (`bc_fpu_*`, no-op on `aarch64`), C11 `_Atomic` `EngineHeader`/`FormulaHeader`/`WorkbookHeader` helpers (`bc_hdr_*`, never `dna_*`), plus static `const uint16_t` UTF-16 error sentinels (`bc_hdr_err_no_engine()` / `bc_hdr_err_other_thread()`) (**B1-9**, **B2-6**). |
| 3 | `crates/calc-ffi-functions/src/value.rs` | 308 | `abi_types.blood` + `utf16.blood` + `table.blood` | `@repr(C)` `DnaValue` (16 B), `@repr(C, union)` `DnaAs` (8 B), `DnaTable` (16 B), 14 Excel error codes (`2000..2051`), raw UTF-16 `ExcelText` preservation (embedded NUL + lone surrogates), `CAlloc`-backed `dna_table` builder (non-NULL `cells` even for 0-row tables) & recursive `dna_free`, overflow/depth-16/nested-array checks (**B1-1**, **B1-2**, **B1-5**, **B2-5**). |
| 4 | `crates/calc-ffi-functions/src/direct.rs` | 484 | `direct.blood` | Layer 1 direct function evaluator: `Cells`, `NoWorkbook`, `DirectCall`, array lifting, lazy `IF`/`CHOOSE`/`IFERROR`/`IFNA`, `reads_cells`, `rejects_cells`, `bounds_computed_text` (255 UTF-16 cap), `takes_only_cells`, `SORT`/`SORTBY`/`UNIQUE`, `OFFSET` ref refusal, `WeekState`, `shown()` (**B1-11**). |
| 5 | `crates/calc-ffi-functions/src/lib.rs` | 645 | `engine.blood` + `utf16.blood` + `exports_l1.blood` | `EngineSlot`/`EngineHeader`/`EngineInner` (`std.hot.try_box_ticket`/`box_open`, **B2-1**; `EngineInner` holds only child `formula_slots: Vec<u64>` / `workbook_slots: Vec<u64>` handles, retiring `EngineSlot` first on `dna_engine_free`), `std.perf.thread_id()` affinity (**B2-3**), `std.sys.Clock.Live` local Excel serial time (**B2-4**), `splitmix64` RNG, versioned `dna_settings` (`32..=4096` zero-tail check, **B1-3**), `Fpu` dispatch (`Amd`/`Intel`/`HardFpu`), UTF-8 ↔ UTF-16 codec (`dna_from_utf8`/`dna_to_utf8`/`dna_length`), `dna_copy` (`memmove`), and all **14** L1 `@export("dna_*")` functions. |
| 6 | `crates/calc-ffi-functions/src/page.rs` | 35 | *Deferred (Campaign 2 `wasm32`)* | Browser `wasm32`-only helpers (`dna_memory`, `dna_memory_free`, `dna_clock`, `dna_fault`, **B3-6**). |
| 7 | `crates/calc-ffi-formulas/include/dnacalc_formulas.h` | 57 | *(read directly from `$DNACALC_ROOT` in C11 harness; cross-checked vs `--emit-header`)* | Official Layer 2 C header (17 native functions + `dna_function` callback typedef). |
| 8 | `crates/calc-ffi-formulas/src/session.rs` | 128 | `formula_session.blood` | Clock/locale winding, diagnostic → status classification (`compile_owner`/`eval_owner` → `DNA_NOT_MODELLED` vs `DNA_REFUSED`), active-calculation re-entrancy guard. |
| 9 | `crates/calc-ffi-formulas/src/lib.rs` | 661 | `formula_session.blood` + `exports_l2.blood` | All **17** native Layer 2 `@export("dna_*")` functions (`dna_formula_*`, `dna_complete`, `dna_call_at`, `dna_highlight`, `dna_define`, `dna_answer`). Excludes `wasm32`-only `dna_define_number` (`:640`, **B3-6**). |
| 10 | `crates/calc-hosting-ffi/include/dnacalc.h` | 66 | *(read directly from `$DNACALC_ROOT` in C11 harness; cross-checked vs `--emit-header`)* | Official Layer 3 C header (20 native functions, `DNA_ENTERED..DNA_UNSUPPORTED`, `DNA_MACROS_*`, `DNA_GET..DNA_CALL`, `dna_reader`). |
| 11 | `crates/calc-hosting-ffi/src/lib.rs` | 974 | `workbook.blood` + `exports_l3.blood` | Lean in-memory `WorkbookSession` directly over BloodCell `calc_engine` (`ModelRoot`, `EngineState`, `step_with_functions`, `FormulaInspection`, **B2-10**), plus all **20** native Layer 3 `@export("dna_*")` functions (10 full parity + 2 policy-gated + 8 C2 deferred). |
| 12 | `crates/calc-hosting-ffi/src/value.rs` | 125 | *Deferred (Campaign 2 `calc-object-model`)* | `AutoValue` ↔ `dna_value` marshalling for `DNA_INTEGER`/`DNA_CURRENCY`/`DNA_OBJECT` (**B3-6**). |
| 13 | `crates/calc-hosting-ffi/src/com.rs` | 180 | *Deferred (Campaign 2 Windows COM)* | `#[cfg(windows)]` `DnaCalc.Application` COM server (`DllGetClassObject`, `DllCanUnloadNow`, `DllRegisterServer`, `DllUnregisterServer`, **B3-6**). |
| 14 | `crates/calc-hosting-ffi/{dotnet,js,python,powershell,vba,generate.py}` | — | *Deferred (Campaign 2+ bindings)* | High-level language wrapper generators (**B3-6**). |
| — | *(BloodCell Edition CLI — `docs/specs/EDITION_BRANDING.md` §3.4)* | — | `branding.blood` + `main.blood` | Exact `--version` (`-V`), `--about`, `--help` (`-h`), ANSI Amber `#FFB301` (`\x1b[38;2;255;179;1m` / 256-color `214`) on interactive color TTY when `NO_COLOR` unset & `TERM != "dumb"`, plain fallback otherwise, British `Licence: MIT`, builds `target/blood/dnacalc` (**B1-12**, **B2-8**). |

### 1.2 Shared Layer 2/3 Support Crates (`calc-formula-kernel` & `calc-formula-host`)

| # | Rust `$DNACALC_ROOT` File | LOC | BloodCell Disposition (`pkg/calc_ffi/`) | Primary Symbols & Notes |
|---:|---|---:|---|---|
| 1 | `crates/calc-formula-kernel/src/lib.rs` | 9 | *(flat `namespace calc_ffi`)* | Re-export facade unnecessary in Blood. |
| 2 | `crates/calc-formula-kernel/src/parts.rs` | 555 | `parts_entry.blood` | `parts::trace` (`MAX_TRACE_STEPS = 120`, `RecordedNodes`, `REDUCE`/repeat filtering, depth calculation, `DNA_MISSING` for untaken branches) and `parts::evaluate_part` (F9 subexpression eval w/ `LET` wrapping & `LAMBDA` param rejection). |
| 3 | `crates/calc-formula-kernel/src/result.rs` | 770 | `parts_entry.blood` | `formatted_text` (`calc_func.format_cell_text_localized` + `shown()` fallback) for `dna_formula_shown`, plus `CalculationOutcome` helpers. |
| 4 | `crates/calc-formula-kernel/src/entry.rs` | 424 | `parts_entry.blood` | `read_entry_in` Excel cell entry parser for `dna_enter` (empty clears, `=...` via `calc_fml.entry.{check_entry, canonicalize_entry_numbers, literal_forced_calls}`, `'...` forced text, `TRUE`/`FALSE`, classic errors, 15-sig-fig numbers, locale `read_entry_text`). |
| 5 | `crates/calc-formula-kernel/src/display.rs` | 363 | `formula_session.blood` | `display::diagnostic`, `display::area`, `display::input_error`, `display::sheet_error` formatting UTF-16 spans and human diagnostics for `dna_formula_problems`/`dna_formula_reads`/`dna_last_error`. |
| 6 | `crates/calc-formula-kernel/src/references.rs` | 210 | `formula_session.blood` | Address & range parsing (`Sheet1!A1:B2`, quoted sheet names `'My ''Sheet'''`, single-cell & `first:last` validation). |
| 7 | `crates/calc-formula-host/src/session.rs` | 1,670 | `formula_session.blood` *(lean FFI subset)* | `Session` core (`Sheet1`, `XFD1048576`, `others_empty = true`, `InputValue` w/ `-0.0`/subnormal flush + `32,767` cap, `local_names`, sheet auto-creation & 31-unit name validation, `UserFunctionHost` bridge). |
| 8 | `crates/calc-formula-host/src/fixture.rs` | 425 | `formula_session.blood` *(lean FFI subset)* | `SessionFacts` & `TracingReader` (`SheetRead` implementation for standalone `FormulaSession` recording read areas for `dna_formula_reads`). |
| 9 | `crates/calc-formula-host/src/display.rs` | 95 | `formula_session.blood` | Session-level display helpers. |
| 10 | `crates/calc-formula-host/src/{cf,detach,file,format_oracle,grid,lib,result,rtd,shown,specimen,trace,trial,workbench_file,workbench_provider,workbench_suite}.rs` (15 files) | 6,964 | *Explicitly Omitted (Campaign 2 / OneCalc UI)* | Desktop Formula Explorer UI, conditional formatting preview, RTD UI, workbench file/suite runner — not invoked by `calc-ffi-formulas` or `calc-hosting-ffi` (**B2-10**). |

---

## 2. Complete 51-Symbol Native C ABI Mapping Table

Every portable native `dna_*` symbol verified via `rg -n 'pub (unsafe )?extern "(system|C)" fn dna_'` across `$DNACALC_ROOT` at `77ec2d12ff138f566a396ca492e795b833f336f1` (`14 + 17 + 20 = 51`; excluding `wasm32`-only `dna_memory`, `dna_memory_free`, `dna_define_number` and Windows-only COM `Dll*`):

| # | Layer | C ABI Symbol | Rust `$DNACALC_ROOT` Location | BloodCell Module & `@export` Function | Campaign 1 Disposition |
|---:|---|---|---|---|---|
| 1 | L1 | `dna_version` | `calc-ffi-functions/src/lib.rs:338` | `exports_l1.blood::dna_version` | **Full Parity** (returns `1u32`) |
| 2 | L1 | `dna_engine_new` | `calc-ffi-functions/src/lib.rs:364` | `exports_l1.blood::dna_engine_new` | **Full Parity** (versioned `dna_settings` `32..=4096`, locale, processor, `excel_version`) |
| 3 | L1 | `dna_engine_free` | `calc-ffi-functions/src/lib.rs:433` | `exports_l1.blood::dna_engine_free` | **Full Parity** (null/wrong-thread no-op, `running > 0` guard, cascade-frees children) |
| 4 | L1 | `dna_processor` | `calc-ffi-functions/src/lib.rs:453` | `exports_l1.blood::dna_processor` | **Full Parity** (`0` if NULL, else `1`/`2`/`3` — never `0` on live engine) |
| 5 | L1 | `dna_excel_version` | `calc-ffi-functions/src/lib.rs:464` | `exports_l1.blood::dna_excel_version` | **Full Parity** (`0` if NULL, else `2606..=2612`, newest `2612`) |
| 6 | L1 | `dna_last_error` | `calc-ffi-functions/src/lib.rs:469` | `exports_l1.blood::dna_last_error` | **Full Parity** (`-> Option<Ptr<u16>>`; static `"no engine"` / `"the engine belongs to other thread"`) |
| 7 | L1 | `dna_free` | `calc-ffi-functions/src/lib.rs:488` | `exports_l1.blood::dna_free` | **Full Parity** (recursive `CAlloc.free` over `dna_table` tree; NULL no-op) |
| 8 | L1 | `dna_call` | `calc-ffi-functions/src/lib.rs:495` | `exports_l1.blood::dna_call` | **Full Parity** (direct function call via `direct.blood`, preserves `-0.0`/subnormals) |
| 9 | L1 | `dna_functions` | `calc-ffi-functions/src/lib.rs:513` | `exports_l1.blood::dna_functions` | **Full Parity** (`N × 7` catalogue table) |
| 10 | L1 | `dna_parameters` | `calc-ffi-functions/src/lib.rs:540` | `exports_l1.blood::dna_parameters` | **Full Parity** (`P × 4` parameter metadata table) |
| 11 | L1 | `dna_copy` | `calc-ffi-functions/src/lib.rs:565` | `exports_l1.blood::dna_copy` | **Full Parity** (overlap-safe `memmove`; null/zero-size no-op) |
| 12 | L1 | `dna_length` | `calc-ffi-functions/src/lib.rs:573` | `exports_l1.blood::dna_length` | **Full Parity** (UTF-16 `u16` count before NUL; `NULL -> 0`) |
| 13 | L1 | `dna_from_utf8` | `calc-ffi-functions/src/lib.rs:607` | `exports_l1.blood::dna_from_utf8` | **Full Parity** (strict UTF-8 validation, two-call `room=0`, never truncates) |
| 14 | L1 | `dna_to_utf8` | `calc-ffi-functions/src/lib.rs:626` | `exports_l1.blood::dna_to_utf8` | **Full Parity** (strict UTF-16 surrogate validation, two-call `room=0`, never truncates) |
| 15 | L2 | `dna_formula_new` | `calc-ffi-formulas/src/lib.rs:270` | `exports_l2.blood::dna_formula_new` | **Full Parity** (`Sheet1`, anchor `XFD1048576`, `others_empty=true`, engine-owned) |
| 16 | L2 | `dna_formula_free` | `calc-ffi-formulas/src/lib.rs:303` | `exports_l2.blood::dna_formula_free` | **Full Parity** (null/wrong-thread no-op, active-calc `"the formula is calculating"` guard) |
| 17 | L2 | `dna_formula_text` | `calc-ffi-formulas/src/lib.rs:328` | `exports_l2.blood::dna_formula_text` | **Full Parity** (replaces formula text over same cells/sheets/names) |
| 18 | L2 | `dna_formula_place` | `calc-ffi-formulas/src/lib.rs:338` | `exports_l2.blood::dna_formula_place` | **Full Parity** (moves anchor cell; rejects multi-cell or occupied input cell) |
| 19 | L2 | `dna_formula_set` | `calc-ffi-formulas/src/lib.rs:350` | `exports_l2.blood::dna_formula_set` | **Full Parity** (auto-creates sheet, `InputValue` `-0.0`/subnormal flush + `32,767` text cap) |
| 20 | L2 | `dna_formula_name` | `calc-ffi-formulas/src/lib.rs:364` | `exports_l2.blood::dna_formula_name` | **Full Parity** (defines local workbook name, invalidates compiled plan) |
| 21 | L2 | `dna_formula_value` | `calc-ffi-formulas/src/lib.rs:381` | `exports_l2.blood::dna_formula_value` | **Full Parity** (scalar `1×1` or array `r×c` table; `NOT_MODELLED` vs `REFUSED` diagnostic split) |
| 22 | L2 | `dna_formula_shown` | `calc-ffi-formulas/src/lib.rs:396` | `exports_l2.blood::dna_formula_shown` | **Full Parity** (`format_cell_text_localized` + `shown()`, all `DNA_TEXT` cells) |
| 23 | L2 | `dna_formula_problems` | `calc-ffi-formulas/src/lib.rs:409` | `exports_l2.blood::dna_formula_problems` | **Full Parity** (`D × 3` table: `start, length, message` in UTF-16 units) |
| 24 | L2 | `dna_formula_steps` | `calc-ffi-formulas/src/lib.rs:417` | `exports_l2.blood::dna_formula_steps` | **Full Parity** (`S × 4` table: `start, length, depth, value`; `MAX_TRACE_STEPS=120`, `DNA_MISSING` untaken) |
| 25 | L2 | `dna_formula_part` | `calc-ffi-formulas/src/lib.rs:434` | `exports_l2.blood::dna_formula_part` | **Full Parity** (F9 UTF-16 slice eval w/ `LET` wrapping, rejects `LAMBDA` params) |
| 26 | L2 | `dna_formula_reads` | `calc-ffi-formulas/src/lib.rs:455` | `exports_l2.blood::dna_formula_reads` | **Full Parity** (`R × 1` first-seen deduplicated formatted area strings) |
| 27 | L2 | `dna_complete` | `calc-ffi-formulas/src/lib.rs:486` | `exports_l2.blood::dna_complete` | **Full Parity** (`K × 5` table: `label, kind, description, replace_start, replace_len`) |
| 28 | L2 | `dna_call_at` | `calc-ffi-formulas/src/lib.rs:518` | `exports_l2.blood::dna_call_at` | **Full Parity** (`0|1 × 4` table: `callee, signature, description, active_arg`) |
| 29 | L2 | `dna_highlight` | `calc-ffi-formulas/src/lib.rs:552` | `exports_l2.blood::dna_highlight` | **Full Parity** (`H × 3` table: `start, length, lowercase_role`) |
| 30 | L2 | `dna_define` | `calc-ffi-formulas/src/lib.rs:605` | `exports_l2.blood::dna_define` | **Full Parity** (C `dna_function` callback via `@indirect`, atomic propagation/rollback, calculating guard) |
| 31 | L2 | `dna_answer` | `calc-ffi-formulas/src/lib.rs:657` | `exports_l2.blood::dna_answer` | **Full Parity** (opens ONLY ephemeral `CallContextBox` `std.hot` box; omitted call → `#VALUE!` `2015`) |
| 32 | L3 | `dna_allow_macros` | `calc-hosting-ffi/src/lib.rs:396` | `exports_l3.blood::dna_allow_macros` | **C1 Policy-Gated** (null → thread → `before_books` BEFORE `level > 2`; `0` → `DNA_OK`, `1\|2` → `DNA_NOT_MODELLED`, `> 2` → `DNA_BAD_ARGUMENT`) |
| 33 | L3 | `dna_read_files_with` | `calc-hosting-ffi/src/lib.rs:411` | `exports_l3.blood::dna_read_files_with` | **C1 Policy-Gated** (null/thread/`before_books`; `reader == NULL` → `DNA_OK`, non-NULL → `DNA_NOT_MODELLED`) |
| 34 | L3 | `dna_give_file` | `calc-hosting-ffi/src/lib.rs:427` | `exports_l3.blood::dna_give_file` | **C2 Deferred** (exported; safe `void` no-op in Campaign 1) |
| 35 | L3 | `dna_workbook_new` | `calc-hosting-ffi/src/lib.rs:442` | `exports_l3.blood::dna_workbook_new` | **Full Parity** (blank in-memory workbook `Book1..` / `Sheet1` over `calc_engine`, engine-owned) |
| 36 | L3 | `dna_workbook_open` | `calc-hosting-ffi/src/lib.rs:455` | `exports_l3.blood::dna_workbook_open` | **C2 `DNA_NOT_MODELLED`** (validates engine/thread/null `book`/UTF-16 `path` first) |
| 37 | L3 | `dna_workbook_open_bytes` | `calc-hosting-ffi/src/lib.rs:473` | `exports_l3.blood::dna_workbook_open_bytes` | **C2 `DNA_NOT_MODELLED`** (validates engine/thread/null `book`/`bytes`/`length`/UTF-16 `name` first) |
| 38 | L3 | `dna_workbook_save` | `calc-hosting-ffi/src/lib.rs:513` | `exports_l3.blood::dna_workbook_save` | **C2 `DNA_NOT_MODELLED`** (validates book/thread/calculating/UTF-16 `path` first) |
| 39 | L3 | `dna_workbook_save_bytes` | `calc-hosting-ffi/src/lib.rs:523` | `exports_l3.blood::dna_workbook_save_bytes` | **C2 `DNA_NOT_MODELLED`** (validates book/thread/calculating/null `bytes`/`length` first) |
| 40 | L3 | `dna_workbook_close` | `calc-hosting-ffi/src/lib.rs:541` | `exports_l3.blood::dna_workbook_close` | **Full Parity** (null/wrong-thread no-op, calculating `"the workbook is calculating"` guard) |
| 41 | L3 | `dna_enter` | `calc-hosting-ffi/src/lib.rs:573` | `exports_l3.blood::dna_enter` | **Full Parity** (Excel cell entry via `parts_entry.read_entry_in` + `calc_engine` edit) |
| 42 | L3 | `dna_set` | `calc-hosting-ffi/src/lib.rs:592` | `exports_l3.blood::dna_set` | **Full Parity** (bulk raw `xlSet`, preserves `-0.0`/subnormals bit-exact, spill/merge protection) |
| 43 | L3 | `dna_get` | `calc-hosting-ffi/src/lib.rs:659` | `exports_l3.blood::dna_get` | **Full Parity** (settles recalc, `<= 16_000_000` cap, exact `state 0..4`, `NotModeled` → `(DNA_EMPTY, DNA_UNSUPPORTED)`) |
| 44 | L3 | `dna_why` | `calc-hosting-ffi/src/lib.rs:686` | `exports_l3.blood::dna_why` | **Full Parity** (settles recalc, `<= 16_000_000` cap, refusal strings for `NotModeled`, `(DNA_EMPTY, DNA_ENTERED)` elsewhere) |
| 45 | L3 | `dna_calculate` | `calc-hosting-ffi/src/lib.rs:709` | `exports_l3.blood::dna_calculate` | **Full Parity** (refreshes live clock if `now == 0`, runs `DirtyAndVolatile` [`0`] or `ForceAll` [`!= 0`]) |
| 46 | L3 | `dna_workbook_formula` | `calc-hosting-ffi/src/lib.rs:756` | `exports_l3.blood::dna_workbook_formula` | **Full Parity** (1×1 `DNA_TEXT` shown `"=..."` formula; `BAD_ARGUMENT` `"<cell> has no formula"` if none) |
| 47 | L3 | `dna_workbook_steps` | `calc-hosting-ffi/src/lib.rs:774` | `exports_l3.blood::dna_workbook_steps` | **Full Parity** (`FormulaInspection` + `parts::trace`, `S × 4` table; UDF/VBA formulas → `DNA_NOT_MODELLED`) |
| 48 | L3 | `dna_workbook_part` | `calc-hosting-ffi/src/lib.rs:791` | `exports_l3.blood::dna_workbook_part` | **Full Parity** (`FormulaInspection.evaluate` + `parts::evaluate_part` F9 slice) |
| 49 | L3 | `dna_member` | `calc-hosting-ffi/src/lib.rs:811` | `exports_l3.blood::dna_member` | **C2 `DNA_NOT_MODELLED`** (validates book/thread/calculating/`how in 0..=2`/UTF-16 `member`/`arguments` first) |
| 50 | L3 | `dna_class` | `calc-hosting-ffi/src/lib.rs:842` | `exports_l3.blood::dna_class` | **C2 `DNA_NOT_MODELLED`** (validates book/thread/calculating/null `answer` first) |
| 51 | L3 | `dna_release` | `calc-hosting-ffi/src/lib.rs:867` | `exports_l3.blood::dna_release` | **C2 Deferred** (exported; validates book/thread, safe `void` no-op in Campaign 1) |

---

## 3. Complete Rust Test & C Example → BloodCell Verification Mapping

| Upstream `$DNACALC_ROOT` Test / Example | LOC / Cases | Exact Coverage | BloodCell Verification Target |
|---|---:|---|---|
| `crates/calc-ffi-functions/tests/settings.rs` | 136 L / 3 tests | Versioned `dna_settings` (`size = 32`, `40`, `48` zero-tail, `48` non-zero-tail, invalid `< 32` / `> 4096`); Intel vs AMD `LN(0x420be30a078fed72)` 1-ULP bits (`0x40376deebfb7f46d` vs `0x40376deebfb7f46e`), default processor (`THIS`, else `INTEL` on Apple Silicon, else `AMD`), unknown processor; `DATE(10000,0,31)` across `excel_version = 2609`, `2610`, `0` (`2612`), unknown `2600`, `NULL`. | `pkg/calc_ffi/ffi_l1_tests.blood` + `pkg/calc_ffi/tests_c/test_abi_full.c` (`.so` & `.a`) |
| `crates/calc-ffi-functions/tests/text.rs` | 173 L / 4 tests | Raw UTF-16 embedded NUL (`0x0000`) + emoji surrogate pair + lone surrogate (`0xD83D`) round-trip through `CONCATENATE`; `an_element_of_an_array_takes_text_of_255_units` (5 lifted-text & `HYPERLINK` array+array assertions); lone surrogate in API fn name → `DNA_BAD_ARGUMENT` (`"a text has half of a surrogate pair"`); foreign-thread `dna_last_error` (len 34 `"the engine belongs to other thread"`) + `dna_engine_free` no-op; `dna_from_utf8` & `dna_to_utf8` two-call length queries, buffer-too-small zeroing (`to[0]=0`), and invalid UTF-8/UTF-16 `DNA_REFUSED`. | `pkg/calc_ffi/ffi_l1_tests.blood` + `pkg/calc_ffi/tests_c/test_abi_full.c` (real OS `pthread_create` test on `.so` & `.a`) |
| `crates/calc-ffi-functions/src/fpu.rs` (`mod tests`) | 30 L / 1 test | x86_64 unmasked x87 exceptions (`0x0340`) + SSE FTZ/DAZ (`0x9FC0`) preserved across FFI call while subnormal division & `fpatan` run cleanly inside engine. | `pkg/calc_ffi/ffi_l1_tests.blood` + `pkg/calc_ffi/tests_c/test_abi_full.c` (gated `#if defined(__x86_64__)`) |
| `crates/calc-hosting-ffi/src/lib.rs` (`mod tests`, L878–974) | 97 L / 2 tests | (1) `a_formula_and_a_workbook_calculate_as_the_engines_processor` (L2 + L3 Intel vs AMD `LN` bits); (2) `a_workbook_closes_only_when_it_is_not_calculating` (`CLOSEIT()` UDF callback attempting `dna_engine_free`, `dna_enter`, `dna_workbook_close` mid-calculation). | `pkg/calc_ffi/ffi_l3_branding_tests.blood` + `pkg/calc_ffi/tests_c/test_abi_full.c` (`.so` & `.a`) |
| `crates/calc-hosting-ffi/examples/mortgage.c` + `examples/expected/mortgage.c.txt` | 63 L | Full Layer 1 C consumer (`PMT` scalar & array lift, `XLOOKUP` `DNA_RANGE` & `#N/A` `2042`, `COUNTIF`, `TEXT` date). | Compiled **verbatim** from `$DNACALC_ROOT` against BloodCell `libdnacalc.so` & `libdnacalc.a`; stdout diffed byte-for-byte against `$DNACALC_ROOT/.../expected/mortgage.c.txt` (`tools/parity-gate --suite ffi`). |
| `crates/calc-hosting-ffi/examples/explain.c` + `examples/expected/explain.c.txt` | 71 L | Full Layer 2 C consumer (`dna_formula_new/set/name/shown/steps/part/text/problems`, `dna_complete`). | Compiled **verbatim** from `$DNACALC_ROOT` against BloodCell `libdnacalc.so` & `libdnacalc.a`; stdout diffed byte-for-byte against `$DNACALC_ROOT/.../expected/explain.c.txt` (`tools/parity-gate --suite ffi`). |
| `crates/calc-hosting-ffi/examples/loan.c` + `examples/expected/loan.c.txt` | 76 L | Layer 3 C consumer (`dna_define` `RATE_FOR`, `dna_workbook_new/set/enter/get/workbook_steps` on lines 1–61; Campaign 2 `dna_member` + `dna_workbook_save` on lines 62–72). | `pkg/calc_ffi/tests_c/loan_in_memory.c` mirrors lines 1–61 byte-for-byte against `expected/loan.c.txt` lines 1–7, AND explicitly asserts lines 62–72 (`dna_member`, `dna_workbook_save`) return `DNA_NOT_MODELLED` (3). |
| `crates/calc-hosting-ffi/tests/unload.c` *(new in `ac7de6b97`)* | 35 L | Loads `libdnacalc.so` via `dlopen(RTLD_NOW)` on a worker `pthread`, creates/frees engine, calls `dlclose`, joins thread, and asserts clean exit (`ended\n`, `EXIT=0`) without `pthread_key_create` teardown `SIGSEGV`. | Compiled **verbatim** from `$DNACALC_ROOT` and executed against `target/blood/libdnacalc.so` in `tools/parity-gate` (`run_chunk5_ffi_c11_abi`); enabled by `static` constructor `bc_pin_dso_nodelete` in `pkg/calc_ffi/c/fpu_guard.c`. |
| `crates/calc-hosting-ffi/tests/com_client.c` | 428 L | Windows COM `DnaCalc.Application` automation client. | *Deferred (Campaign 2 Windows COM).* |
| *(BloodCell-native C11 layout & ABI gate)* | — | `_Static_assert` layout equality (`dna_value` 16 B, `dna_table` 16 B, `dna_settings` 40 B, offsets), all 51 `dna_*` symbols in `nm -D` (`.so`) & `nm -g` (`.a`), zero `blood_*`/`calc_x87_*` collisions, `dnacalc_rt_last_trap_code() == 0`, `-0.0` L1/L3 vs L2 flush, all 14 error codes, spills/`#SPILL!`, iterative recalc, live Rust-vs-BloodCell C ABI differential comparison. | `pkg/calc_ffi/tests_c/{test_layout_assert.c, test_abi_full.c}` + `tools/parity-gate --suite ffi` / `--milestone chunk5` |
| *(BloodCell Edition Branding gate — `EDITION_BRANDING.md` §3.4)* | — | `--version` (`-V`), `--about` (6 lines, British `Licence: MIT`, column-9 alignment, em-dash `—`), color PTY Amber `\x1b[38;2;255;179;1m` / 256-color `214`, zero red, plain fallback on pipe / `NO_COLOR=1` / `NO_COLOR=""` / `TERM=dumb`. | `pkg/calc_ffi/ffi_l3_branding_tests.blood` (`Stdio.Capture` + `set_tty` + `SimEnvStore`) + `tools/parity-gate` subprocess pipe & Python `pty` checks |

---

## 4. Intentional Blood-Native Structural Differences (For Future Rust Diffs)

When syncing future commits via `git log 487f6c21..HEAD -- crates/calc-ffi-* crates/calc-formula-* crates/calc-hosting-ffi`:

| Upstream Rust Pattern | BloodCell `pkg/calc_ffi` Equivalent | Translation Rule for Future Commits |
|---|---|---|
| 3 separate Cargo crates (`calc-ffi-functions`, `calc-ffi-formulas`, `calc-hosting-ffi`) + `Engine.parts: RefCell<Vec<Rc<dyn Part>>>` + `Any` downcast | Single `pkg/calc_ffi` (`exports_l1.blood`, `exports_l2.blood`, `exports_l3.blood`) where `EngineInner` holds `defined_functions`, `macro_security`, `had_workbook`, and **ONLY child `std.hot` slot handles (`formula_slots: Vec<u64>`, `workbook_slots: Vec<u64>`)** — never `FormulaSession`/`WorkbookSession` values | Route L1 diffs to `engine.blood`/`direct.blood`/`exports_l1.blood`, L2 diffs to `parts_entry.blood`/`formula_session.blood`/`exports_l2.blood`, L3 diffs to `workbook.blood`/`exports_l3.blood`; keep L2/L3 engine hooks behind the 4 pinned functions (`retire_{formula,workbook}_slot`, `sync_{formula,workbook}_functions`). |
| `Box::into_raw` `*mut Engine`/`Formula`/`Book` + `RefCell`/`Cell` + `catch_unwind` | Independent two-tier `std.hot` boxes (`try_box_ticket` + `box_open` + `box_restore`/`box_retire`, avoiding `0.0.25` `try_box_lease` BIR bug) for `EngineSlot`/`EngineInner`, `FormulaSlot`/`FormulaInner`, and `WorkbookSlot`/`WorkbookInner`, paired with C-allocated atomic `EngineHeader`/`FormulaHeader`/`WorkbookHeader` (`bc_hdr_*`) + ephemeral `CallContextBox` for `dna_answer` | Keep `EngineSlot` checkout instantaneous and retire `EngineSlot` FIRST on `dna_engine_free`; never hold `EngineInner` open across `calc_fml`/`calc_engine` evaluation; store cross-thread/re-entrancy metadata (`creator_tid`, `processor`, `excel_version`, `running_depth`, `last_error_ptr`) on `EngineHeader`; allocate/retire `CallContextBox` strictly around each C `dna_function` callback. |
| Raw `*const T` / `*mut T` nullable pointer checks + `unsafe` blocks | `Option<std.ffi.{Ptr, MutPtr, CStr, CFn}>` on ALL nullable params AND `-> Option<std.ffi.Ptr<T>>` on ALL nullable returns; `provide { std.Unsafe }` localized to boundary modules | Any new `@export` function MUST use `Option<...>` for every nullable C pointer parameter and return value so `NULL` never triggers a Blood `code=9` trap. |
| Inline `std::arch::asm!` in `fpu.rs` + `build.rs` `-Wl,-z,nodelete` | Isolated `c/fpu_guard.c` (`c_sources`, 0 external libs) exporting `bc_fpu_*` / `bc_hdr_*` helpers (never `dna_*`) + static UTF-16 sentinels (`bc_hdr_err_no_engine()` / `bc_hdr_err_other_thread()`) + `static` constructor `bc_pin_dso_nodelete` (`dladdr` + `dlopen(RTLD_LAZY \| RTLD_NOLOAD \| RTLD_NODELETE)`) | Keep any low-level x87/MXCSR register save/restore or DSO pinning changes inside `c/fpu_guard.c` (with `#define _GNU_SOURCE` at line 1 and `static` linkage for internal constructors) to preserve `0` external `libs`/`ld_flags` and `51/51` symbol hygiene. |
| `#[cfg(unix)] libc::localtime_r` / Win32 clock | `std.sys.Clock.Live` (`wall()` + `zone_offset(t)`) | Keep clock logic purely in Blood via `std.sys.Clock` (injectable via `SimClock` in tests). |
| `Box<dyn UserFunction>` + `Rc<Callback>` | `calc_fml.{UserFunctions, UserFunctionHost}` + `@indirect` `std.ffi.CFn` inside nested `provide { std.Unsafe } { provide { UserCb } { ... } }` | Always keep `provide { std.Unsafe }` in an outer block wrapping `provide { UserCb }`. |
| `calc-host` `HostRuntime` + `calc-formula-host` `Session` | Lean `WorkbookSession` directly over `calc_engine` + lean `FormulaSession` over `calc_fml` | When upstream adds new in-memory workbook or formula-session behavior, port directly into `workbook.blood` / `formula_session.blood` / `parts_entry.blood`; keep `.xlsx`/VBA/COM extensions deferred until Campaign 2. |

---

## 5. Wave R5 Sync Additions (`77ec2d12` → `278a68fb4147d0d954cb6c0c8b82d635f5a2d31e`)

- **`pkg/calc_ffi/direct.blood` (C1, `86dabc17d`):** `HYPERLINK` `[0, 1]` first-name collapse in `direct_run` + `bounds_lifted_text` 255-unit bounding in `direct_repeated` (covered by 5 ported assertions in `ffi_l1_tests.blood` and `tests_c/test_abi_full.c`).
- **`pkg/calc_ffi/parts_entry.blood` (C2, `f6dfb2852`):** `program_entry_in("=")` returns `.Ok(.Some((.Text("="), .General)))` while interactive `read_entry_in("=")` (`dna_enter`) remains `.Err(.EmptyFormula)` (tested in `ffi_l2_tests.blood`).
- **`pkg/calc_ffi/engine.blood` (C3, `7a73098d0`/`af7c2c3c0`):** `DNA_PROCESSOR_DEFAULT` resolves to `DNA_PROCESSOR_INTEL` on Apple Silicon (`macOS` `aarch64`) when hardware x87 is unavailable (tested in `ffi_l1_tests.blood` and `tests_c/test_abi_full.c`).
- **`pkg/calc_ffi/c/fpu_guard.c` (C4 + Guardrail G4, `ac7de6b97`):** Added `static void __attribute__((constructor)) bc_pin_dso_nodelete(void)` pinning `libdnacalc.so` with `RTLD_NODELETE` so verbatim `calc-hosting-ffi/tests/unload.c` passes (`EXIT=0`, `ended\n`).
- **`tools/parity-gate` (C5):** Flipped Intel silicon baseline/gate checks from `557/558` to **`558/558`** (`0` diffs) and wired verbatim `$DNACALC_ROOT/crates/calc-hosting-ffi/tests/unload.c` into `run_chunk5_ffi_c11_abi`.

---

## 6. Work Area 1b Wave S2 Sync Additions (`df269046` → `a9b172f498785559a47d425cad347145cf8f7a57`)

- **FFI1 (`exports_l1.blood`, `engine.blood`, `exports_l3.blood`, `workbook.blood`):** Breaking C ABI return type change (`void` → `int32_t`): `dna_engine_free` and `dna_workbook_close` return `DNA_OK (0)`, `DNA_WRONG_THREAD (4)`, or `DNA_BAD_ARGUMENT (1)` when calculating.
- **FFI2 (`exports_l2.blood`, `formula_session.blood`, `workbook.blood`, `direct.blood`):** Added **52nd** portable native C ABI symbol `dna_convert(call, given, kind, converted) -> i32`, expanded `CallContextBox` (`engine_slot_handle`, `date_1904`, `texts` freed on UDF exit), and wired caller calendar `date_1904` through `invoke_c_udf`/`dna_answer`.
- **FFI3–FFI5 (`table.blood`, `direct.blood`, `formula_session.blood`, `workbook.blood`):** `DNA_DATE` 1900/1904 serial conversion, `DNA_EMPTY`+`DNA_UNSUPPORTED (4)` refusal, `DNA_MISSING` → `CalcValue.empty()` & `has_blanks`, `fitting()` single `DNA_ARRAY`/`DNA_RANGE`, `dna_define` built-in rejection, `dna_formula_name` cell-address rejection, `FormulaInner.last` cached `Ran { value, nodes, reads }`.
- **FFI6–FFI13 (`parts_entry.blood`, `engine.blood`, `workbook.blood`, `tests_c/*`, `tools/parity-gate`):** `#GETTING_DATA` & `newer_error`, `parts::evaluable` transitive `LAMBDA` shadowing (8 ported tests), monotonic `EngineInner.books_made`, `D1#` spill suffix, multi-cell Ctrl+Enter `dna_enter`, live clock winding on `on_workbook`, exact `dna_why` sentences, updated `test_layout_assert.c`/`test_abi_full.c`/`loan_in_memory.c` & `51 → 52` symbol gate.
