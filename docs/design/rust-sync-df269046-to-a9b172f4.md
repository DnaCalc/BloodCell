# Work Area 1b: Full-Stack Rust Resynchronization Plan & Complication Audit (`df269046` → `a9b172f4`)

**Status:** Ready for Critic Approval (Work Area 1b — strictly pre-code; ZERO BloodCell source edits made)  
**Target Milestone:** Work Area 1 — Full-Stack Campaign 1 + Campaign 2 (`C2-0`..`C2-3`) Rust Resynchronization on Blood `v0.0.30`  
**Upstream Oracle (`$DNACALC_ROOT`, strictly read-only):** `DnaCalc/DnaCalc` `master` @ `a9b172f498785559a47d425cad347145cf8f7a57`  
**Audit Standard:** [`AGENTS.md`](../../AGENTS.md) §1–§3, [`docs/PROCESS.md`](../PROCESS.md) §1–§5, [`docs/RUST_SYNC.md`](../RUST_SYNC.md), [`docs/deviations/EXCEL_VS_RUST.md`](../deviations/EXCEL_VS_RUST.md)

---

## 1. Executive Summary & Exact Scope Counts

### 1.1 Upstream Range, Oracle Integrity & Bridge Pin

| Field | Verified Value |
|---|---|
| Previous synced SHA (`docs/RUST_SYNC.md`) | `df26904663ca356d8e2217c9f84227b7cc408e0c` *(Pinned Campaign 2 Start SHA)* |
| New target SHA (`$DNACALC_ROOT` `HEAD`) | `a9b172f498785559a47d425cad347145cf8f7a57` (short: `a9b172f4`) |
| Upstream commit count (`df269046..a9b172f4`) | **`+1,042` commits** (read-only fast-forward; **`DNACALC_DIRTY=0`**) |
| BloodCell toolchain | `blood 0.0.30 (#b47e811c, store vintage #0a10e4f8)` (`workspace.blood` pinned) |
| `DnaCalc/CalcVBA` pin (`calcvba-ovba 0.1.2`) | `7b168006edfd7f666313d02928dfe567da9fc30f` → `8f658e997e963073a7bb6821623e1382539bc5af` (`+81` upstream commits; `8f658e99` is **not yet cached** in `/opt/cargo/git/db/calcvba-348068a480d10b0f` — `worker_wa1_s1a_core` FIRST performs an online Cargo fetch/lockfile refresh under `flock /tmp/bloodcell-build.lock` and verifies `0` deltas in `crates/calcvba-ovba` BEFORE any `--offline` builds/tests or `parity-gate`) |
| Exported portable native C ABI (`dna_*`) | **`51` → `52` symbols** (`+1` NEW symbol `dna_convert` in Layer 2; **BREAKING** `void` → `int32_t` return type on `dna_engine_free` and `dna_workbook_close`; `0` struct layout or enum constant changes; `5/5` `dnacalc_rt_*` unchanged; `3` `wasm32`-only symbols excluded on native) |
| `docs/deviations/EXCEL_VS_RUST.md` (`#1–#6`) | **ALL `6 / 6` STILL UNFIXED upstream at `a9b172f4`** — MUST be preserved intact (updated upstream line citations in §5) |
| Pure-package & boundary invariants | **10 pure packages** (`calc_value`, `calc_soft87`, `calc_syntax`, `calc_func`, `calc_fml`, `calc_engine`, `calc_ovba_api`, `calc_xml`, `calc_doc_model`, `calc_doc`) remain strictly `caps: []`, `0` `ffi`, `0` `unsafe` in `.blood`, `0` system `libm`, `libdnacalc.a` `bridge_syms=0`, `$DNACALC_ROOT` read-only |

### 1.2 Exact Upstream Diff Footprint & Must-Port Accounting (`193` Changed Files → `116` Must-Port Items)

| Upstream Crate / Path | Changed Files | Production `.rs` | Test `.rs` | Other / Non-`.rs` | BloodCell Target Package(s) | Must-Port IDs | Item Count |
|---|---:|---:|---:|---:|---|---|---:|
| `crates/calc-value` | 1 | 1 | 0 | 0 | `pkg/calc_value` | **V1** | 1 |
| `crates/calc-syntax` | 0 | 0 | 0 | 0 | *(0 upstream changes)* | — | 0 |
| `crates/calc-catalogue` | 7 | 7 | 0 | 0 | `pkg/calc_func` (`catalogue_*.blood`) | **C1–C4** | 4 |
| `crates/calc-func` | 43 | 35 | 3 | 5 status TSV/JSON | `pkg/calc_soft87` (2f: `float_status.rs`, `ported/real_policy.rs`) + `pkg/calc_func` (33f) | **N1–N2** (2) + **C5–C29** (25) + **C-CP** (`CallPurpose`, 1) | 28 |
| `crates/calc-fml` | 21 | 21 | 0 | 0 | `pkg/calc_syntax` (1f: `syntax/parser.rs`) + `pkg/calc_fml` (20f) | **S1** (1) + **F1–F16** (16) + **F-UFE** (`UserFunctionEffects.purpose`, 1) | 18 |
| `crates/calc-macro-security` | 0 | 0 | 0 | 0 | *(0 upstream changes)* | — | 0 |
| `tools/{arm,intel}-batch` | 0 | 0 | 0 | 0 | *(0 upstream changes)* | — | 0 |
| `crates/calc-xml` | 0 | 0 | 0 | 0 | `pkg/calc_xml` *(0 upstream changes)* | — | 0 |
| `crates/calc-doc-model` | 13 | 13 | 0 | 0 | `pkg/calc_doc_model` | **M1–M11** | 11 |
| `crates/calc-engine` | 21 | 18 *(2 deferred)* | 3 | 0 | `pkg/calc_engine` | **E1–E22** | 22 |
| `crates/calc-ffi-functions` | 3 | 2 | 0 | 1 `.h` | `pkg/calc_ffi` | **FFI1, FFI3, FFI13** | *(in FFI1–13)* |
| `crates/calc-ffi-formulas` | 3 | 2 | 0 | 1 `.h` | `pkg/calc_ffi` | **FFI2–FFI5, FFI13** | *(in FFI1–13)* |
| `crates/calc-formula-kernel` | 2 | 2 | 0 | 0 | `pkg/calc_ffi` (`parts_entry.blood`) | **FFI6–FFI7** | *(in FFI1–13)* |
| `crates/calc-formula-host` | 5 | 5 *(deferred C3)* | 0 | 0 | *(Deferred `D-FFI4`)* | — | 0 |
| `crates/calc-hosting-ffi` | 32 | 2 *(core)* | 0 | 30 *(1 `.h`, 1 `Cargo.toml`, 1 `loan.c`, 27 C3 wrappers)* | `pkg/calc_ffi` + `tests_c/` + `tools/parity-gate` | **FFI1–FFI13** *(total FFI)* | 13 |
| `crates/calc-doc` *(C2-2/C2-3 + C2-4)* | 42 | 38 *(37 C2-2/C2-3 + 1 XLSB deferred)* | 3 | 1 `Cargo.toml` *(pin bump B1)* | `pkg/calc_doc` (`0` deltas in `xls/`) | **D1–D15** *(D16 deferred to C2-4)* | 15 |
| `tools/bridges/calcvba-bridge` | — | — | — | Pin bump only | `tools/bridges/calcvba-bridge` | **B1** | 1 |
| `tools/parity-driver-rust`, `tools/parity-gate`, `docs/` | — | — | — | Harness & sync docs | `tools/parity-driver-rust`, `tools/parity-gate`, `docs/` | **H1–H3** | 3 |
| **TOTAL** | **193** | **146** | **9** | **38** | **All Campaign 1 + Campaign 2 (`C2-0`..`C2-3`) packages** | **V1, N1–N2, S1, C1–C29 + C-CP, M1–M11, B1, H1, F1–F16 + F-UFE, E1–E22, FFI1–FFI13, D1–D15, H2–H3** | **116** |

> **Critical Architectural Mapping Notes (3 Cross-Package Rust→Blood Mappings):**
> 1. `crates/calc-func/src/float_status.rs` → `pkg/calc_soft87/float_status.blood` (**N1**)
> 2. `crates/calc-func/src/ported/real_policy.rs` → `pkg/calc_soft87/excel_policy.blood` (**N2**)
> 3. `crates/calc-fml/src/syntax/parser.rs` → `pkg/calc_syntax/parser.blood` (**S1**)

### 1.3 Zero-Delta Ground-Truth Datasets & Fixtures Proof (`0` Changed Files)

Verified via read-only `git -C /home/antigravity/DnaCalc/DnaCalc diff --name-status df269046..a9b172f4` across all dataset & fixture paths (empty output on all 14 paths):

| Dataset / Fixture Corpus | Upstream Path (`$DNACALC_ROOT`) | Denominator (Unchanged) | Delta |
|---|---|---:|---:|
| x87 Excel Ground Truth | `crates/calc-func/src/ported/excel_numeric/` | `252` rows | `0` |
| ARM Batch | `tools/arm-batch/` | `224` rows | `0` |
| Intel Batch (AMD + Intel) | `tools/intel-batch/` | `558` rows | `0` |
| Function Witnesses | `crates/calc-func/tests/witnesses/*.json` | `288` files / `41,030` rows | `0` |
| Function Captures | `crates/calc-func/tests/captures/` | `90` files / `87,819` formulas | `0` |
| Formula Captures | `crates/calc-fml/tests/captures/` | `3` files / `323` targets | `0` |
| Engine Captures | `crates/calc-engine/tests/captures/` | `7` files / `1,719` targets | `0` |
| Function Sweep & Unheld | `crates/calc-func/function-sweep.tsv`, `src/unheld.rs` | `532` sweep + `16` unheld + `3` trim | `0` |
| `calc-xml` & fixtures | `crates/calc-xml/` | `xml-diff` `118` | `0` |
| `calc-doc-model` fixtures & presets | `crates/calc-doc-model/{tests/fixtures,src/presets}` | `doc-model-diff` `8`, `186` preset shapes | `0` |
| `calc-doc` fixtures & embedded assets | `crates/calc-doc/{tests/fixtures,data,src/load/office_formats.xml}` | `ovba-diff` `41`, `doc-open-diff` `115`, `doc-roundtrip-diff` `108` (`ok=107`), `4` assets (`95,156` B) | `0` |
| `calc-doc/src/xls/` | `crates/calc-doc/src/xls/` | C2-4 scope | `0` |
| `calcvba-ovba` | `DnaCalc/CalcVBA` `crates/calcvba-ovba/` (`7b168006..8f658e99`) | `10` C-ABI symbols | `0` *(verified via `git diff --stat` after **B1** online fetch)* |

### 1.4 Reconciled Cross-Report Architectural Decisions

1. **`CallPurpose` (`C-CP`) & `UserFunctionEffects.purpose` (`F-UFE`) INCLUDED in Wave S1:** Include the lightweight `CallPurpose` enum (`Calculation`, `Search`, `Exploring`, `Entry`; default `Calculation`; `is_exploratory`, `word`) in `pkg/calc_func/udf.blood` and `purpose: calc_func.CallPurpose = .Calculation` + `watching`/`asked`/`withholding` constructors on `UserFunctionEffects` in `pkg/calc_fml/plan.blood` (wired in `run.blood`) so **E16** (`pkg/calc_engine/{detached,data_table}.blood`) matches `a9b172f4` 100%. Fast-Calc / Goal Seek / Gradients / Function Wizard (`allows.rs`, `slopes.rs`, `data_table/{fast_calc,gradients}.rs`, `BeyondArguments::HeldBack`, `exploring_function`, `RtdConnector::cells_moved`) remain cleanly DEFERRED to Campaign 3 (§6).
2. **`pkg/calc_doc_model` (`M1–M11`) + `B1` + `H1` PLACED IN WAVE S1a (NOT Wave S2):** `pkg/calc_doc_model` depends ONLY on `[calc_value, calc_syntax]`, while Wave S2's `pkg/calc_engine` and `pkg/calc_doc` both consume `M1–M11` (and Wave S1b's `calc_fml/array_form.blood` folder-aware link matching pairs directly with `M4`'s `Definitions.external_file_names()`). Placing `M1–M11` in Wave S1a guarantees **`0` forward cross-wave symbol edges** across Wave S1a → Wave S1b → Wave S2! Default field initializers on all newly added struct fields keep existing struct literals compiling without churn.
3. **`D16` (`xlsb/back/mod.rs` + `save/mod.rs` XLSB hunks) & `xls/` DEFERRED to WA2 Chunk C2-4.**
4. **All 6 Deviations (`#1–#6`) in `docs/deviations/EXCEL_VS_RUST.md` PRESERVED** with exact updated `a9b172f4` upstream line numbers (§5).

---

## 2. Complete Numbered Must-Port Inventory (`116` Items, Bucket 1 / 2 / 3)

Classification per `AGENTS.md` §3: **B1** = Essential Excel / Engine Invariant (100% bit-exact); **B2** = Real Invariant, Blood-Native Upgrade; **B3** = Tooling / Pin / Doc Hygiene.

### 2.1 Wave S1a — Core & Document Model (`V1`, `N1–N2`, `S1`, `M1–M11`, `B1`, `H1`)

| ID | Bucket | Upstream SHA(s) & Rust Citation (`a9b172f4`) | Behavioral / API Summary & Blood Notes | Target BloodCell File(s) |
|---|---|---|---|---|
| **V1** | B1 | `bf82343e9`, `758249538` — `calc-value/src/value.rs:822-826, 848-853, 885-895, 1090-1108, 1240-1244, 1320-1325` | Add payload-free `ValueMetadata.ErrorWithReason`, `CalcValue.error_with_reason(code)`, `CalcValue.is_error_with_reason(v) -> bool`. `std.Show` appends `", with_reason: true"`. **`std.Eq` ignores `ErrorWithReason`** (same transparency as `Written`), while **`CalcValue.representation_eq` requires exact `(.ErrorWithReason, .ErrorWithReason)` match**. `is_plain()` returns `false`; `callable_value()` returns `.None`. | `pkg/calc_value/value.blood` (`L1064`, `L1086`, `L1140+`, `L1458`, `L1507`), `pkg/calc_value/calc_value_tests.blood` |
| **N1** | B1 | `bf82343e9` — `calc-func/src/float_status.rs:586-635` | Insert `"MULTINOMIAL"` in sorted order in `FORMULA_PASSES` (`[str; 234]` → `[str; 235]`) and `"NA"` in sorted order in `FORMULA_CLEARS` (`[str; 156]` → `[str; 157]`). | `pkg/calc_soft87/float_status.blood` (`L457`, `L490`), `pkg/calc_soft87/soft87_tests.blood` |
| **N2** | B1 | `2f8b6e29b` — `calc-func/src/ported/real_policy.rs:42-50` | Add `pub fn excel_last_sum(sum: f64, last: f64) -> f64 needs { Fpu }`: computes `total = excel_x87_add(sum, last)`; returns `0.0` if `is_finite(sum) && is_finite(last) && !is_finite(total)`, else `total`. | `pkg/calc_soft87/excel_policy.blood` (`L101+`), `pkg/calc_soft87/soft87_tests.blood` |
| **S1** | B1 | `f02c1a17e` — `calc-fml/src/syntax/parser.rs:802-809, 994-1002, 1405-1410` | Add `begins_grouping(p: Parser) -> bool`: `before(2) == .Some(.LParen)` and `before(3)` not `.Identifier \| .QuotedIdentifier \| .RParen`. In `parse_primary` (`L741-748`), guard 3D sheet-span with `!(name_kind == .Identifier && begins_grouping(p))` so `=SUM((Sheet1:Sheet3!A1))` and `=(Sheet1:Sheet3!A1)` are NOT `SheetSpan3DReferenceExpr`, while `=SUM(Sheet1:Sheet3!A1)` still is. Port 3 tests. | `pkg/calc_syntax/parser.blood` (`L741-748`), `pkg/calc_syntax/calc_syntax_tests.blood` |
| **M1** | B2 | `966027291`, `cb7a83a56`, `78a49e811` — `calc-doc-model/src/{serial.rs:1-32, lib.rs:75-76, conditional.rs:17-18, review.rs:54-55, scenario.rs:26-27, definitions.rs:964-977}` | Add `Serial` (`@derive(Copy, Show)`, custom `std.Eq` returning `true`, custom `std.Hash` returning `0u64`, `std.Default` → `Serial.new()` via `std.sync.next_unique_id()` mapped to non-zero `u32`). Add `pub serial: Serial = Serial.new()` to `ConditionalRuleSource`, `ReviewNote`, `WorksheetScenario`. Deduplicate duplicate `rule.serial.get()` in `Definitions.with_conditional_rules` with `std.BTreeSet<u32>`. | **New:** `pkg/calc_doc_model/serial.blood`; **Edit:** `pkg/calc_doc_model/{conditional,review,scenario,definitions,core_tests}.blood` |
| **M2** | B1 | `997c7de66`, `c9b55297b` — `calc-doc-model/src/{filter.rs:107-161,170-172,204-211,226-232, definitions.rs:281-282, structural.rs:1344-1359}` | Add `SortedLook`, `SortedKey` (`values`, `in_files` rejecting `texts_as_numbers` and `3Stars`/`3Triangles`/`5Boxes`, `format`, `map_format`). Change `AutoFilter.sorted` and `Table.sorted` from `Vec<(u32, bool)>` to `Vec<SortedKey>`. Add `AutoFilter.map_formats(mut f, remap: u32 -> u32)`. Update `AutoFilter.move_columns` and `structural.blood` `edit_table_columns`. | `pkg/calc_doc_model/{filter,definitions,structural,core_tests}.blood` |
| **M3** | B1 | `f02c1a17e`, `4ac6a7e6b`, `11da31b5c`, `7a89b8288` — `calc-doc-model/src/{filter.rs:166-167,187,197-202, structural.rs:699-704}` | Add `pub taken_in: u32 = 0u32` on `AutoFilter` and `AutoFilter.given_area(f) -> GridArea` (clamping `last.row - taken_in >= first.row`). Update `apply_structural` to recompute `taken_in` via `moved_area(edit, filter.given_area())`. | `pkg/calc_doc_model/{filter,structural,core_tests}.blood` |
| **M4** | B1 | `1bb91e7f6`, `3d6f22e8f`, `f17743e85` — `calc-doc-model/src/{definitions.rs:149-166,1320-1337}` | Add `LeftOutOfSubtotals { subtotals: BTreeSet<(u32, u32)>, hidden: BTreeSet<u32>, filtered: BTreeSet<u32> }`. Add `pub unsupported: std.BTreeSet<(u32, u32)> = std.BTreeSet.new()` and `pub left_out: LeftOutOfSubtotals = LeftOutOfSubtotals.default()` to `ExternalSheet` (and `ExternalSheet.new`). Update `Definitions.external_file_names()` to prepend `book.folder` (falling back to folder extracted from `book.target` after stripping `file:///` or `file://`). | `pkg/calc_doc_model/{definitions,core_tests}.blood` |
| **M5** | B1 | `f17743e85`, `97b718acb`, `3d6f22e8f` — `calc-doc-model/src/definitions.rs:233-247, 468-475` | Add `pub const UNNUMBERED: u32 = 1u32 << 31u32`, `Table.column_key(t, index: u32) -> u32`, `Table.column_place(t, key: u32) -> Option<u32>`, and `DataTable.input_cells(dt) -> Vec<calc_value.CellKey>` (non-deleted inputs). | `pkg/calc_doc_model/{definitions,core_tests}.blood` |
| **M6** | B1/B2 | `97b718acb`, `966027291`, `37b60600f` — `calc-doc-model/src/{definitions.rs:1114-1133,1461-1465, structural.rs:580-581, name_table.rs:124-127}` | Add `Definitions.bands_hidden(d, sheet, axis, first, last) -> Vec<bool>` (computing collapsed outline groups once lazily; delegate `band_hidden` to it), `Definitions.with_names_of(move d, before, move names)` (preserving `NameId` identity in `structural.blood`), and `NameTable.version(t) -> u64`. | `pkg/calc_doc_model/{definitions,structural,name_table,core_tests}.blood` |
| **M7** | B1 | `abe0f904b`, `f61941248` — `calc-doc-model/src/chart.rs:111, 122-144, 478-480` | Add `label_field_mark(name: str) -> Option<u32>` (`0xFDD0u32 + index`), `label_field_of(mark: u32) -> Option<str>`, `label_with_fields(text: str, shown: str -> Option<str>) -> str`. Add `pub followed_edits: u64 = 0u64` to `Chart`. | `pkg/calc_doc_model/{chart,core_tests}.blood` |
| **M8** | B1 | `b37306f44` — `calc-doc-model/src/{drawing.rs:622-629,782-784,860, structural.rs:675-685}` | Add `pub text_link_now: bool = false` to `Shape` (and `Shape.new`) and `Shape.rewrite_current_text_links(mut s, rewrite: str -> Option<str>)` (rewrites all links if `s.made`, else only shapes/children with `text_link_now`). In `structural.blood`, rewrite links on ALL shapes via `rewrite_current_text_links` while keeping anchor movement gated by `shape.made && sheet == edit.sheet()`. | `pkg/calc_doc_model/{drawing,structural,core_tests}.blood` |
| **M9** | B1 | `f580643eb` — `calc-doc-model/src/root.rs:768-775` *(+ Blood helper for E9)* | Update `ModelRoot.array_containing(r, at)` to filter out `ArrayKind.Dynamic` when `array.anchor() != at && r.cell(at) is .Some(_)`. Also add `pub fn ModelRoot.area_holds_a_cell(r: ModelRoot, area: calc_value.GridArea) -> bool` using `r.cells[i].has_cell_in(bounds)` (delegating `rows_hold_a_cell` to it) so Wave S2 **E9** checks arbitrary `GridArea` in O(pages). | `pkg/calc_doc_model/{root,core_tests}.blood` |
| **M10** | B1 | `abe0f904b`, `29c99b447`, `73e64b71c` — `calc-doc-model/src/{view_part.rs:478-534,598-620, root.rs:1095-1097,1366-1368, structural.rs:864,1081-1085}` | In `ViewPart`: add `with_table_gone(v, name)`, `following_charts(v, sheets, before, after)`, `without_gone_tables(v, before, after)`, and `whole_band(first, last)` in `vp_cells_of` (`$B:C`, `5:6`). Wire `without_gone_tables` on `SetTables` (`apply`, `apply_in_place`, `apply_structural`), `following_charts` on `SetCharts` (`apply`, `apply_in_place`), and `with_table_gone` on `RemoveSheet` in `structural.blood`. | `pkg/calc_doc_model/{view_part,root,structural,core_tests}.blood` |
| **M11** | B1 | `f9b3ddd1f` — `calc-doc-model/src/structural.rs:950-971` | On sheet rename in `apply_structural`, rewrite `control.link`, `control.range`, `line.data`, and `group.dates` with `NameScope.Sheet(sheet)`. | `pkg/calc_doc_model/{structural,core_tests}.blood` |
| **B1** | B1/B3 | `4f6a5f77a`..`a93c3712f` — `crates/calc-doc/Cargo.toml:25`, `Cargo.lock:1648-1654` | Bump `calcvba-ovba` `rev` from `7b168006...` to `8f658e997e963073a7bb6821623e1382539bc5af` in `tools/bridges/calcvba-bridge/Cargo.toml`. **FIRST** (before any `--offline` build/test or `parity-gate`), run an online Cargo fetch/lockfile refresh under the global build lock: `flock /tmp/bloodcell-build.lock env CARGO_HOME=/opt/cargo RUSTC_WRAPPER=sccache cargo update -p calcvba-ovba --manifest-path tools/bridges/calcvba-bridge/Cargo.toml` and `flock /tmp/bloodcell-build.lock env CARGO_HOME=/opt/cargo RUSTC_WRAPPER=sccache cargo fetch --manifest-path tools/bridges/calcvba-bridge/Cargo.toml` to populate `/opt/cargo/git/db/calcvba-348068a480d10b0f` and regenerate `tools/bridges/calcvba-bridge/Cargo.lock`, AND verify `git -C /opt/cargo/git/db/calcvba-348068a480d10b0f diff --stat 7b168006..8f658e99 -- crates/calcvba-ovba` is empty (`0` deltas; `0` C-ABI / `pkg/calc_ovba_api` / `pkg/calc_vba_bridge` code changes). | `tools/bridges/calcvba-bridge/{Cargo.toml,Cargo.lock,src/lib.rs}` |
| **H1** | B1 | `tools/parity-driver-rust/Cargo.toml:21` | Bump `calcvba-ovba` `rev` to `8f658e997e963073a7bb6821623e1382539bc5af` so `parity-driver-rust` matches `$DNACALC_ROOT/Cargo.lock` cleanly in subsequent `--offline` builds (relying on **B1**'s online `cargo fetch`/`cargo update -p calcvba-ovba` having populated `/opt/cargo/git/db/calcvba-348068a480d10b0f` first). | `tools/parity-driver-rust/Cargo.toml` |

### 2.2 Wave S1a — `pkg/calc_func` (`C1–C29` + `C-CP` = `30` Items)

| ID | Bucket | Upstream SHA(s) & Rust Citation (`a9b172f4`) | Behavioral / API Summary & Blood Notes | Target BloodCell File(s) |
|---|---|---|---|---|
| **C1** | B1 | `687216c71`, `2f8b6e29b` — `calc-catalogue/src/arguments.rs:108-135` | Add `pub fn takes_one_choice(spelling: str, index: u64) -> bool` (`TEXTBEFORE`/`TEXTAFTER` arg `1`; `TEXTSPLIT` args `1,2,5`) and `pub fn refuses_a_blank_value(spelling: str, index: u64, count: u64) -> bool` (exact 30-function table: `VSTACK`/`HSTACK`, `MAP`, `TOROW`/`TOCOL`/`CHOOSECOLS`/`CHOOSEROWS`/`TAKE`/`DROP`/`FILTER`/`WRAPROWS`/`WRAPCOLS`/`BYROW`/`BYCOL`, `REDUCE`/`SCAN`, `FREQUENCY`/`PROB`/`CORREL`/`PEARSON`/`COVAR`/`COVARIANCE.{P,S}`/`SLOPE`/`INTERCEPT`/`RSQ`/`STEYX`/`SUMX2MY2`/`SUMX2PY2`/`SUMXMY2`/`TTEST`/`T.TEST`/`FTEST`/`F.TEST`/`CHITEST`/`CHISQ.TEST`, `FORECAST`/`FORECAST.LINEAR`). | `pkg/calc_func/catalogue_types.blood` (`L1067+`) |
| **C2** | B1 | `f02c1a17e`, `7c1b49258` — `calc-catalogue/src/{declarations.rs:155-286, logical.rs:96-101, logical_more.rs:16,48-50}` | Add `TD_LAST_REF` (`0xFFFFu16` = none) checked FIRST in `ThreeD.at(td, index, argc)`: if `last_ref == index && index + 1 == argc` → `.ReferenceError`. Update `IF` (`ref: [0]`, `varg: [1,2]`, `last_ref: 1`) and `IFS` (`val: None`, `ref: [0,2,...]`, `varg: [1,3,...]`). | `pkg/calc_func/catalogue_data.blood` (`ThreeD` tables + `L5204`) |
| **C3** | B1 | `571900ea5`, `11da31b5c` — `calc-catalogue/src/lifting.rs:151-196` | In `parameter_lifting`: lazy selectors map `.Some(.Array \| .ArrayAggregate \| .Value)` → `.Aggregate`; `BranchOnCondition` with `index > 0` returns `.Whole` ONLY for `.Some(.Unknown)`, else `.ElementwiseWhenLifted`. | `pkg/calc_func/catalogue_file_tables.blood` (`L1195+`) |
| **C4** | B1 | `687216c71` — `calc-catalogue/src/ported.rs:244, 603, 659-663, 723` | Update `LegacyPlace`: `MUNIT` (`0`), `SEQUENCE` (`0..3`), `REGEXEXTRACT` (`0..3`), `RANDARRAY` (`0..4`), `TEXTSPLIT` (`0,3,4`) → `.SingleValue`; `TEXTBEFORE` (`1`), `TEXTAFTER` (`1`), `TEXTSPLIT` (`1,2,5`) → `.AggregateIntersectReference`. | `pkg/calc_func/catalogue_data.blood` |
| **C5** | B1/B2 | `655e8020d`, `aa2c8ebe1`, `f17743e85` — `calc-func/src/call.rs:88-98, 133-140, 405-407, 448-453` | Update `service CellReader`: add `fn read_unfiled(at: calc_value.CellKey) -> Result<calc_value.CalcValue, Unreadable>` (`Null` → `.Err(Unreadable {})`) and replace `rows_hold_a_cell(sheet, first_row, last_row)` with `fn holds_a_cell(area: calc_value.GridArea) -> Option<bool>` (`Null` → `.None`). Update `service HostFacts`: add `fn calculated_each_time()` (`Null` → no-op) and `fn rows_were_hidden(sheet: calc_value.SheetId, first: u32, last: u32) -> bool` (`Null` → `false`). Update all 5 `pkg/calc_func` layer files. | `pkg/calc_func/services.blood` (`L192-330`), `wave_b2_tests.blood`, `sync_r2_tests.blood`, `worker_b_tests.blood`, `worker_c_tests.blood` |
| **C-CP** | B1 | `68b2288d5`, `8b7073e0f` — `calc-func/src/udf.rs:431-459` | Add `@derive(Copy, Eq, Hash, Show) pub enum CallPurpose { Calculation, Search, Exploring, Entry }` with `std.Default` (`.Calculation`), `CallPurpose.is_exploratory`, `CallPurpose.word` in `udf.blood` (reconciled for Wave S1b `UserFunctionEffects.purpose` & Wave S2 **E16**; keeps `BeyondArguments`/`exploring_function` deferred to C3). | `pkg/calc_func/udf.blood`, `pkg/calc_func/sync_r2_tests.blood` |
| **C6** | B1 | `1bb91e7f6`, `31d49ed46` — `calc-func/src/{lib.rs:85-86,133-137, catalogue/comparison.rs:446-450}` | Export `pub fn number_order(a: f64, b: f64, mode: calc_value.NumericMode) -> Option<Ordering> needs { calc_soft87.Fpu }` wrapping Excel 15-digit comparison under `mode`. | `pkg/calc_func/comparison_core.blood` |
| **C7** | B1 | `31d49ed46`, `3d6f22e8f` — `calc-func/src/{value_text.rs:204-211,256-260, ported/address.rs:45-96}` | Add `pub fn with_ascii_digits(text: str) -> str` in `value_text.blood`; update `value_text_read_entry` `plain` check (ASCII, `'€'`, Unicode alphabetic, or in `profile.currency_symbol`). In `address.blood`, normalize non-ASCII digits via `with_ascii_digits` in `address_name_is_reference` and extract `pub fn after_leading_axis(name: str) -> Option<str>`. | `pkg/calc_func/value_text.blood`, `pkg/calc_func/address.blood` |
| **C8** | B1 | `31d49ed46`, `687216c71` — `calc-func/src/format/code.rs:431-435, 462-466` | In `format_code.blood` `compile_anew`: reject any section whose `body` begins with ASCII CI `"a/p"` → `Failure.Value`; inherit `first.system` on subsequent sections ONLY when `section.kind != .Some(.Number)`. | `pkg/calc_func/format_code.blood` |
| **C9** | B1 | `f02c1a17e`, `aa2c8ebe1` — `calc-func/src/catalogue/aggregate.rs:109-114, 623-678` | (a) `SUM`: array arg containing `CoreValue.Missing` returns `#N/A`. (b) `COUNTBLANK` `countblank_block_overcount`: replace `rows_hold_a_cell` with 5-way `CellReader.holds_a_cell` bounding-box checks (block empty `Some(false)`, `start > 1 && end < MAX_ROWS`, plus `Some(true)` on below, above, left-through-last-col, and first-col-through-right). | `pkg/calc_func/fam_aggregate.blood` (`L1497+`), `pkg/calc_func/worker_b_tests.blood` |
| **C10** | B1 | `687216c71` — `calc-func/src/catalogue/arrays.rs:668-702, 859-915` | `SORTBY`: defer reading single-area multi-cell range args for later keys (`index > 1 && index % 2 == 1`); lazily read via `kit_cell_at` in `sorted_indices` ONLY when earlier keys tie. | `pkg/calc_func/fam_arrays.blood` |
| **C11** | B1 | `f17743e85` — `calc-func/src/catalogue/conditional.rs:499-505` | `SUMIF`/`AVERAGEIF` (`single`): when `given.area.row_count() < rows \|\| given.area.column_count() < columns`, call `HostFacts.calculated_each_time()`. | `pkg/calc_func/fam_conditional.blood` |
| **C12** | B1 | `bf82343e9` — `calc-func/src/catalogue/financial.rs:253-297, 777-820` | (a) `amor_arguments` checks `!salvage.is_finite()` only + `past_range_amor` maps finite-check `Ok(_)` on non-finite `[cost, period, rate]` to `0.0`. (b) `VDB` positive-NaN `life` handling (`#NUM!` / `0.0` / `#DIV/0!`). | `pkg/calc_func/fam_financial.blood` |
| **C13** | B1 | `655e8020d`, `cc11d6c39`, `a3bb54185`, `31d49ed46`, `f02c1a17e`, `78360eb7a` — `calc-func/src/catalogue/grouping.rs` | Six `GROUPBY`/`PIVOTBY` fixes: height-1 filter `one_for_all` gate; delete pre-group `canonical()` and spell fields post-sort via `spell_as_first_row` (tabular) / `spell_as_first` (non-tabular/PIVOTBY); `Key.Place` tie-breaker for multi-field tabular value sort; blank key sorts first when `tabular && descending`; sort collected `members`/`rows` ascending in `parent()` and `subtotalled()`. | `pkg/calc_func/fam_grouping.blood` |
| **C14** | B1 | `4f282f849` — `calc-func/src/catalogue/lambda_helpers.rs:605-611` | `SCAN`: update `accumulator` to displayed `shown` cell value (not raw `returned` ref/array; `REDUCE` keeps raw `returned`). | `pkg/calc_func/fam_lambda_helpers.blood` |
| **C15** | B1 | `655e8020d` — `calc-func/src/catalogue/{lookup.rs:1360-1363,1966-1985, subtotal.rs:394-398}` | `MATCH` (`match_type` ref) & `AGGREGATE` (`k` ref): read `area.first()` when `area.cell_count() == 1 \|\| env.whole_arrays`. `LOOKUP` past result line: filed `cell_value` when `Grid.Area`, `CellReader.read_unfiled(key)` when array keys. | `pkg/calc_func/fam_lookup.blood`, `pkg/calc_func/fam_subtotal.blood` |
| **C16** | B1 | `bf82343e9`, `31d49ed46` — `calc-func/src/{catalogue/math.rs:314-320,520-546, ported/multinomial.rs:10-50}` | `MULTINOMIAL` overflow-NaN `Option<i64>` `math_multinomial_of_groups` handling; `GCD`/`LCM` `integer_groups` counts blank/missing as `0.0` when `cells.len() > 1 \|\| !matches!(arg.core(), .Reference \| .Missing)`. | `pkg/calc_func/fam_math.blood`, `pkg/calc_func/math_combinatorics.blood` |
| **C17** | B1 | `bf82343e9` — `calc-func/src/catalogue/rounding.rs:775-813` | `MOD`: subnormal divisor returns `0.0` when `number == 0.0 \|\| number == divisor`; subnormal opposite-sign dividend computes `moved` directly (`subtract(divisor, number)` if `< SMALLEST_DISTANCE` else `add(number, divisor)`), `#NUM!` if subnormal, `0.0` if `== divisor`. | `pkg/calc_func/fam_rounding.blood` |
| **C18** | B1 | `6d0093030` — `calc-func/src/catalogue/statistics.rs:886-888, 950-952` | `PROB`: return `#DIV/0!` on `positions == 0` ONLY if NOT `(xs has any number && ps has any number)` (else fall through to `#NUM!`). | `pkg/calc_func/fam_statistics.blood` |
| **C19** | B1 | `2f8b6e29b` — `calc-func/src/catalogue/statistics/ets.rs:131-190, 307-311, 509, 669-672, 878-888` | Five `FORECAST.ETS*` fixes: histogram bin `width` before `years in 1..=100`; `ets_subannual_grid` `(min, max)` check; inclusive `0.9..=1.1` interval bounds; `ceil(calendar_horizon - 0.5)` half-period down rounding; annual calendar grid missing-period interpolation. | `pkg/calc_func/stats_ets.blood` |
| **C20** | B1 | `bf82343e9`, `31d49ed46`, `f02c1a17e`, `50c689af1`, `6d0093030` — `calc-func/src/catalogue/text_format.rs` | Seven `text_format` fixes: leading-blank empty delimiter before deferred error; `TEXTBEFORE`/`TEXTAFTER` callable `if_not_found`; `TEXTSPLIT` `empty_first` + `len_utf16 == 0` before `held_error`; `tf_pad_with` `Missing`/`Callable`/blank-ref preservation; `tf_value_text` strict quoting of `is_error_with_reason()` & non-classic errors (`#SPILL!`, `#CALC!`, etc.); `tf_arraytotext` rejects `is_empty()` as `#VALUE!`; `REGEX*` wraps own errors via `CalcValue.error_with_reason(code)` (using **V1**). | `pkg/calc_func/fam_text_format.blood`, `pkg/calc_func/worker_d_tests.blood` |
| **C21** | B2 | `31d49ed46` — `calc-func/src/catalogue/{xpath.rs, text_format.rs:1440-2030}` | **Blood-native XPath upgrade** (5/7 Excel behaviors already native in `xml_xpath.blood`!): fix (1) `substring()` (`L2065-2081`) to slice UTF-16 code units (`utf8_to_utf16` → `1`-based filter → `utf16_to_utf8_lossy`) keeping `string-length()` on scalars; (2) `fx_read_value` (`L2383`) adds `fx_xml_timestamp` (`YYYY-MM-DDTHH:MM[:SS[.fff]][Z]` → space-separated). Port all 18 `filterxml_compares_and_orders_as_excel` assertions. | `pkg/calc_func/xml_xpath.blood`, `pkg/calc_func/worker_d_tests.blood` |
| **C22** | B1 | `6d0093030` — `calc-func/src/catalogue/text_functions.rs:453-456` | `TEXTJOIN`: `ignore_empty = a[1].is_missing() \|\| kit_flag(site, a, 1)?`. | `pkg/calc_func/fam_text_functions.blood` |
| **C23** | B1 | `2f8b6e29b` — `calc-func/src/ported/{bond_core_family.rs:343-399,939-980, odd_bond_family.rs:495-516}` | Add `coupon_per_period(rate, frequency, n)` in `bond_core.blood`; use `calc_soft87.excel_last_sum` (**N2**) on last coupon in `pcomp_disc`, `bond_duration_kernel`, and `bond_oddfprice_inner`. | `pkg/calc_func/bond_core.blood`, `pkg/calc_func/bond_odd_disc.blood` |
| **C24** | B1 | `687216c71` — `calc-func/src/ported/cashflow_rate_family.rs:779-784, 1491-1501` | `fin_xirr_kernel`: change `w <= tol && settled` to `w < tol && settled`. Port `xirr_halves_a_bracket_as_wide_as_the_tolerance`. | `pkg/calc_func/fin_tvm_cashflow.blood`, `pkg/calc_func/worker_c_tests.blood` |
| **C25** | B1 | `bf82343e9`, `687216c71` — `calc-func/src/ported/depreciation_family.rs:174-178, 505-513, 630-635, 763-767` | `fin_db_kernel` omits `salvage` from `validate_finite`; `VDB` preserves raw `dep`/`amount` on full-year fractions; `fin_ddb_period_depreciation` flushes subnormal `book` to `0.0`. | `pkg/calc_func/fin_depreciation.blood` |
| **C26** | B1 | `f02c1a17e` — `calc-func/src/ported/dynamic_array_reshape_family.rs:392-394, 443-447` | `EXPAND` with missing pad arg uses `CalcValue.missing()`; `arr_should_ignore` modes `1` and `3` ignore `.Empty` only (not `.Missing`). | `pkg/calc_func/fam_arrays.blood` |
| **C27** | B1 | `687216c71` — `calc-func/src/ported/misc_conversion_family.rs:683-702, 974-985` | `eng_convert.blood`: compute `scaled` from `from_exp` before ignoring `from_exp` for `Rank`/`Reau`, preserve `overflows` check and `flush(kelvin)` before dividing by `to_exp`. Port 6 `convert_kernel` assertions. | `pkg/calc_func/eng_convert.blood`, `pkg/calc_func/worker_a_tests.blood` |
| **C28** | B1 | `6d0093030` — `calc-func/src/ported/rank_common.rs:52-56` | `stat_chosen_place`: set `low` to the FIRST element `> 10000.0` in `sorted` (not `sorted[place - 1]`). | `pkg/calc_func/stats_order_rank.blood` |
| **C29** | B1 | `31d49ed46` — `calc-func/src/ported/regex/{replace.rs, vm.rs:1062-1068}` | `regex_replace.blood`: add `Piece.Bad` (lazy error inside `${n:...}` branch) and `\g<1>`/`\g<name>` backreferences (rejecting `\g{1}`). `regex_vm.blood` `re_grapheme_end` (`L803`): count all consecutive preceding `RegionalIndicator` scalars for Unicode GB12/GB13 flag pairing. Port flag-pair tests. | `pkg/calc_func/regex_replace.blood`, `pkg/calc_func/regex_vm.blood`, `pkg/calc_func/worker_d_tests.blood` |

### 2.3 Wave S1b — `pkg/calc_fml` (`F1–F16` + `F-UFE` = `17` Items)

| ID | Bucket | Upstream SHA(s) & Rust Citation (`a9b172f4`) | Behavioral / API Summary & Blood Notes | Target BloodCell File(s) |
|---|---|---|---|---|
| **F1** | B1 | `b597740ba`, `dca285745`, `966027291`, `687216c71`, `78360eb7a` — `calc-fml/src/array_form.rs` | Export `pub fn address_axes(text: str) -> Option<(bool, bool)>` and `pub fn numbered_books(formula: str) -> Vec<(u32, str)>`; folder-aware external link matching in `Walk` (paired with **M4** `Definitions.external_file_names()`); `lifts_value` adds `\|\| shape.multi`; add `Shape.chosen` + `takes_one_choice` (**C1**) exemption. | `pkg/calc_fml/array_form.blood` |
| **F2** | B1 | `31d49ed46`, `9a71fba25` — `calc-fml/src/assist.rs:147-149, 193-201, 695-698` | `display_formula_tokens`: do not early-return when `normalize_sheet_qualifiers && contains('(') && has_ascii_lower`; uppercase `friendly` before `function_named`/`binding_call`. `complete_in`: skip `descriptor.hidden == true`. | `pkg/calc_fml/assist.blood`, `pkg/calc_fml/rtd_assist_tests.blood` |
| **F3** | B1 | `7320957a1`, `9a71fba25` — `calc-fml/src/callable.rs:191-193, 465-468` | Add `pub hidden: bool = false` on `CallableDescriptor` and `pub fn CallableTable.xll_functions(t: CallableTable) -> Vec<str>`. | `pkg/calc_fml/callable.blood`, `pkg/calc_fml/rtd_assist_tests.blood` |
| **F4** | B2 | `8f11a6eab` — `calc-fml/src/rtd.rs:108-157, 245-261` | Add in-place `pub fn RtdLedger.admit(mut ledger: RtdLedger, move event: RtdEvent) -> RtdDisposition`; delegate functional `rtd_admit` to clone + `.admit()`. | `pkg/calc_fml/rtd.blood`, `pkg/calc_fml/rtd_assist_tests.blood` |
| **F5** | B1/B2 | `655e8020d`, `aa2c8ebe1`, `31d49ed46`, `f17743e85` — `calc-fml/src/{reference/read.rs:120-165, eval/cells.rs}` | Update `service SheetRead`: add `fn read_unfiled(request: ReadRequest, at: calc_value.CellKey) -> CellReadOutcome` (no `EvalWait`, not logged by `TraceReads`/`TraceWith`) and replace `rows_hold_a_cell` with `fn holds_a_cell(area: calc_value.GridArea) -> Option<bool>`. Update `text_spill` to always check `is_dynamic_array(anchor)`. In `run_bridges.blood`: add `pub each_time: bool = false` on `EvalBridgeState` + `fn take_each_time() -> bool` on `service FmlBridgeControl` (`.Null` → `false`, `.Live` swaps `st.each_time` to `false` and returns prior value; `FmlHostFacts.calculated_each_time()` sets `st.each_time = true`; `run.blood` calls `FmlBridgeControl.take_each_time()`); update `FmlCellReader` and `FmlHostFacts` (`rows_were_hidden`). Update all 11 `pkg/calc_fml` layer files. | `pkg/calc_fml/{sheet_read,run_bridges,numbers,run}.blood` + 7 `pkg/calc_fml/*_tests.blood` files |
| **F6** | B1 | `5913867ee`, `926c04d5d`, `c0170dba0`, `aaa05ca73` — `calc-fml/src/reference/structured.rs:353-355, 418-421, 931-939` | `qualified_table`: inspect child target tokens only (allows worksheet sharing table's name). `respell`: skip replacements where `new.starts_with('[')` and `parameters` contains matching name. Port tests. | `pkg/calc_fml/ref_structured.blood`, `pkg/calc_fml/ref_tests.blood` |
| **F7** | B1 | `31d49ed46`, `f02c1a17e` — `calc-fml/src/reference/text.rs` | Five `INDIRECT`/text-ref fixes: reject `..` before `#` + `spilled` flag for defined-name `#`/`ANCHORARRAY`; reject unquoted `reads_as_axis` sheet qualifiers via `calc_func.{with_ascii_digits,after_leading_axis}` (**C7**); normalize non-ASCII digits in `target`; R1C1 `"[]"`/`"[+]"`/`"[-]"` → `"[0]"`; A1 `..` as range `:`. | `pkg/calc_fml/ref_text.blood` |
| **F8** | B1 | `31d49ed46` — `calc-fml/src/reference/written.rs:46-54, 213, 232` | Preserve written order when `ends[1].kind == .QualifiedReferenceExpr` (`=SUM(Data!C7:Data!C3)`). Update tests. | `pkg/calc_fml/ref_written.blood`, `pkg/calc_fml/ref_tests.blood` |
| **F9** | B1 | `31d49ed46`, `aaa6cf81b`, `50c689af1` — `calc-fml/src/reference/transform.rs` | `kept_at_the_edge` (`MAX_ROWS`/`MAX_COLUMNS`); independent `qualified_pair` + `write_pair` transforms; `Rect.pulled(source, target)` edge-band cut-move; `move_site` `stays(target)` predicate. **MANDATORY GUARDRAIL:** Preserve **Deviation #1** (`split_range_ends` at `ref_transform.blood:842`; R1C1 trim-range guard at `ref_transform.blood:3114-3132` & `L3198`) untouched! Port all 15 new test cases. | `pkg/calc_fml/ref_transform.blood`, `pkg/calc_fml/ref_tests.blood` |
| **F10** | B1 | `e8e55c434` — `calc-fml/src/eval/entry.rs:553-568` | `.IntersectionExpr` only refuses bare function identifier when `index == 0` AND right operand is `.GroupingExpr` (allows `=SUM(Band Rate)`). | `pkg/calc_fml/entry.blood` |
| **F11** | B1 | `eeecf27c4` — `calc-fml/src/eval/refops.rs:31-34` | `refops::reference`: convert `CoreValue.Error { code: .Calc \| .Spill }` to `#VALUE!`. | `pkg/calc_fml/refops.blood` |
| **F12** | B1 | `f92730a49` — `calc-fml/src/eval/numbers.rs:133-186` | Add `pub fn FormulaInstance.surely_reads(inst: FormulaInstance, visit: calc_value.CellKey -> ())` + `sure_block` helper (consumed by Wave S2 **E2**). | `pkg/calc_fml/numbers.blood` |
| **F13** | B1 | `655e8020d`, `b316598d1`, `50c689af1`, `f580643eb` — `calc-fml/src/eval/mod.rs` | Add `Instruction.{ImplicitOffset, WholeReference, KeepReferences}` (incl. `std.Hash`, `plan_writes`/walks); add `pub fn CompiledPlan.picked_from_references(p: CompiledPlan, several: u64 -> bool) -> Vec<u64>` (consumed by Wave S2 **E5**); add `runs_for_each_reference(target, index) -> bool`. | `pkg/calc_fml/plan.blood` |
| **F-UFE** | B1 | `8b7073e0f`, `68b2288d5` — `calc-fml/src/eval/mod.rs:981-1005` | Add `pub purpose: calc_func.CallPurpose = .Calculation`, `pub watching: bool = false`, `pub asked: bool = false`, `pub withheld: bool = false` on `UserFunctionEffects` plus `UserFunctionEffects.{watching, asked, withholding}(purpose: calc_func.CallPurpose) -> UserFunctionEffects` (keeping `UserFunctionEffects.new()` & `Default` unchanged; consumed by Wave S2 **E16**). | `pkg/calc_fml/plan.blood`, `pkg/calc_fml/run.blood` |
| **F14** | B1 | `089cc7b92`..`f580643eb` — `calc-fml/src/eval/compile.rs` (`+247` lines) | All 12 compiler updates: `whole_blocks` adds `"AGGREGATE"`/`"MATCH"`; `gives_references` + `is_reference`; `take_operand` (`Legacy` `Place.Lambda` `Implicit`, `Place.Aggregate` `WholeReference`); preserve `place` under `@`/`InvokeExpr`/unary `+`/`-`; `KeepReferences` before `INDEX`/`XLOOKUP` (unless `over_a_call(arg, "N")`); `Legacy` `B2#` `ImplicitReference` & `takes_one_choice` (**C1**); `ImplicitOffset` in name `OFFSET`; `runs_for_each_reference` tracking; `LazyCall` `lifted_admission` & `fallback_reference`; generalized 3D `span_operand`/`push_span`/`lower_given_value` (**C2**); `LET` `Legacy` `(place, place)`; `NamedOperand` on range/union/intersect & `#`/`ANCHORARRAY` in `gives_a_value`. | `pkg/calc_fml/compile.blood` |
| **F15** | B1 | `7edd2fc06`..`7a89b8288` — `calc-fml/src/eval/legacy.rs` (`+543` lines) | Full legacy `@` readback overhaul: `Place.argument` updates; export `with_lambda_intersections(text, name_shows)` & `without_lambda_intersections(text)`; `spelled_reference_is_range` uses `address_axes` (**F1**); isolate unknown subtrees as `Shape.Untold`; `RangeExpr` non-simple endpoints & `#` spill rules; `InvokeExpr`/`lambda_body`/`selects_one`; `XLOOKUP` 2-axis `LookupRange` rule; `B2#`/`takes_one_choice` `@`; `INDEX` recursive `gives_trimmed_range` + `selects_one`; `IF`/`CHOOSE`/`OFFSET`/`INDIRECT`/`TYPE` rules. Port all 6 new `legacy.rs` tests. | `pkg/calc_fml/legacy.blood`, `pkg/calc_fml/sync_r3_tests.blood` |
| **F16** | B1 | `f02c1a17e`..`78360eb7a` — `calc-fml/src/eval/run.rs` (`+333` lines) | All 15 VM runtime updates: `spill_blocked_over_itself` excludes `spill_extent(at)`; `fixed: Option<GridArea>` & `keeps_references: bool` on `EvalRun`; `note_each_time()` volatility propagation; 0-arg `ROW()`/`COLUMN()` under `fixed`; placed dynamic root `SORTBY` self-wait check; multi-cell array `NearZeroGuard`/`NearZeroCheck`; execute `KeepReferences`/`WholeReference`/`ImplicitOffset`; `refuses_a_blank_value` (**C1**); runtime 3D `three_d_place` (**C2**); `whole_for` (`AGGREGATE`/`MATCH`) & CSE `is_lifted`; `toolpak_error` `#SPILL!`/`#CALC!` → `#VALUE!`; `ROUNDUP`/`ROUNDDOWN` lifted text probe; `INDEX`/`XLOOKUP` `keeps_references`; `IFERROR`/`IFNA` 3D & array-fallback blank preservation; drop `zero_if_array_blanks` on scalar `IF` arrays. | `pkg/calc_fml/run.blood`, `pkg/calc_fml/sync_r3_tests.blood` |

### 2.4 Wave S2 — `pkg/calc_engine` (`E1–E22` = `22` Items), `pkg/calc_ffi` (`FFI1–FFI13` = `13` Items), `pkg/calc_doc` (`D1–D15` = `15` Items) & Harness/Docs (`H2–H3`)

#### Group A — `pkg/calc_engine` (`E1–E22`)

| ID | Bucket | Upstream SHA(s) & Rust Citation (`a9b172f4`) | Behavioral / API Summary & Preservation Notes | Target BloodCell File(s) |
|---|---|---|---|---|
| **E1** | B1 | `33121f336`, `63caa390f` — `recalc.rs`, `schedule_trace.rs:20-22` | Spill placement wait settling (`Wait.placement`, `RecalcWork.settled`, `ScheduleStep.Settle`, `Placing`, `in_place()` in `check_collision`, `FileCached` array collision → `Blocked`). | `pkg/calc_engine/{recalc,contract}.blood` |
| **E2** | B1 | `1a6ed61d5`, `f92730a49`, `f5f6a7c09` — `recalc.rs`, `read.rs:1262,1629-1653,1709-1727` | Iterative seek-before-sweep (`Sought`, `surely_wait` using **F12** `FormulaInstance.surely_reads`, `O(N log N)` sorted edges!), `PassStart { value, fill }` + `change_of_fill` across every cell of a spill, self-reading iterative spill in `spill_at`. | `pkg/calc_engine/{recalc,read}.blood` |
| **E3** | B1 | `50c689af1`, `f6aea2af4` — `table_waits.rs`, `edit.rs`, `recalc.rs`, `data_table.rs` | Linked what-if tables (`TableWaits.{behind, direct, fresh, left}`), self-reading what-if tables (`reads_itself` `<= 1024` cells, `own_edges` stripped via `Closure.without`), `SpillOutcome.Fills` returns first value in data table. | `pkg/calc_engine/{table_waits,edit,recalc_plan,recalc,data_table}.blood` |
| **E4** | B1 | `50c689af1`, `6027b45f0`, `b8e43959d` — `recalc.rs` | Automatic-mode spill cycle holds (`whole_workbook`), indirect spill-read-back hold (`read_back_through` BFS cap `64`, `hold_way_back`, `work.held_through`), `Range.Calculate` row-order protection (`came_before_spill` `<= 256` formulas). **Preserve Dev #2 & #6!** | `pkg/calc_engine/recalc.blood` |
| **E5** | B1 | `1a6ed61d5`, `6027b45f0` — `recalc.rs:4211-4213, 5308-5360` | `circles_excel_sees`: under `iteration.enabled()`, prune `<= 256` nodes cyclic only through `CompiledPlan.picked_from_references` (**F13**) without dynamic prereqs or non-picked refs. | `pkg/calc_engine/recalc.blood` |
| **E6** | B1 | `2f8b6e29b`, `19a9f2394` — `recalc.rs` | Iterative manual `CalcScope.Range` trial eval (`range_trials`, `pure_range_scalar`, `admit_range_trial`); reset `work.local` on duplicate `exclude_range_target`. | `pkg/calc_engine/recalc.blood` |
| **E7** | B1 | `57c3ed05f`, `f580643eb` — `state.rs`, `recalc.rs:4250-4256, 4308-4309` | Deferred circular reporting across `FormulaEntry` (`state.circular_before_entries`). | `pkg/calc_engine/{state,recalc}.blood` |
| **E8** | B1 | `655e8020d` — `contract.rs`, `detached_work.rs`, `recalc.rs` | Wire `SheetRead.read_unfiled` (**F5**) setting `read_past = true` without recording into `value_reads` (**do NOT conflate with Dev #5 `read_cell`!**); propagate `ReadDetails.read_past` into `unchanged()`; guard `Look.BesideCells` on `read.versions.pending == 0`. *Note for `worker_wa1_s2_engine`: verify `ReadEffects.read_past` propagation into `NameCalculationWork`'s `ReadDetails.read_past` in `pkg/calc_engine/detached.blood` (matching upstream `detached_work.rs:331,343,355`).* | `pkg/calc_engine/{contract,read,recalc,detached}.blood` |
| **E9** | B1 | `aa2c8ebe1`, `edebdc25a`, `f17743e85`, `687216c71`, `1bb91e7f6` — `read.rs`, `data_table.rs:1327-1333` | Implement `holds_a_cell(area)` (**F5**) using `ModelRoot.area_holds_a_cell` (**M9**), hidden rows (`rows_were_hidden` **C5**), `view.spills`, `state.spills`, `cached_arrays`, `legacy_arrays`, and `DataTable.input_cells()` (**M5**) in both `SheetRead.Live` & `SheetRead.WhatIf`; update `last_used_row`; unconditional `spill_anchor_read.take()` in `read_area_lazily`. **Preserve Dev #3 & #4!** | `pkg/calc_engine/{read,data_table}.blood` |
| **E10** | B1 | `6027b45f0`, `b8e43959d` — `read.rs:3205, 3278, 3298-3302` | `is_indirect_spill_anchor` → `Some(false)` for legacy arrays; `spill_extent` allows `=A1#` over CSE legacy arrays (removes `is_fixed()` refusal). | `pkg/calc_engine/read.blood` |
| **E11** | B1 | `2f7644729`, `f17743e85`, `aa2c8ebe1` — `read.rs:2690-2698, 3129-3143` | `read_external`: emit `CellRun.Missing(1)` for `held.unsupported` (**M4**); `subtotal_exclusions`: populate from `held.left_out.{subtotals, hidden, filtered}` (**M4**) for external sheets. | `pkg/calc_engine/{read,engine_s1_s8_tests}.blood` |
| **E12** | B1 | `31d49ed46` — `read.rs:749-760, 869, 894`, `linked.rs:65` | Use `calc_value.workbook_names_equal` in `SnapshotCatalog` & `LinkedWorkbookSnapshot`; prefer exact UTF-16 match before case-folded match in `sheet_named`. | `pkg/calc_engine/{read,state}.blood` |
| **E13** | B1 | `f17743e85`, `63af124d2`, `edebdc25a`, `57c3ed05f`, `687216c71` — `edit.rs` | Fine-grained `prepare_edit_showing`: `DataTable.input_cells()` (**M5**) dirtying; `SetTables` `binds_table_users_alone()` (`users_of_tables`); drop `SetFormat` from `changed`; non-empty-only `Clear`; `below_header` `None` on 1-row; `SetAutoFilter` `given_area()` (**M3**); `SetTables` `part` + shrink overlap. | `pkg/calc_engine/edit.blood` |
| **E14** | B1 | `57c3ed05f`, `7320957a1` — `spill.rs:465-475`, `state.rs` | `SpillIndex.insert_apart` returns displaced spills → `EngineState.{crowded_spills, standing_spills}`; add `EngineState.mark_areas_pending(inputs, areas)`. | `pkg/calc_engine/{spill,state}.blood` |
| **E15** | B1 | `be546719f`, `7b7a0a0d4` — `name_change.rs` | Extend `prepare_name_change` to scan/rewrite `FormControl.{link, range}`, `SparklineGroup.{sparklines[].data, dates}`, and `Shape.map_text_links` (`Source.Drawn`), emitting `SetControls`/`SetSparklines`/`SetShapes` with cached `DrawnTexts`. | `pkg/calc_engine/structural.blood` |
| **E16** | B1 | `8b7073e0f`, `68b2288d5`, `83f6b4024`, `50e112e68`, `3f3b7f887` — `detached.rs`, `detached_inspection.rs`, `detached_name.rs`, `data_table.rs` | Propagate `Option<calc_func.CallPurpose>` (**C-CP**) into `UserFunctionEffects.{asked, watching, withholding}` (**F-UFE**); add `DetachedFormula.{compile_with_bindings, has_user_calls, evaluate_asked, written_link_areas, link_areas_of}`; `data_table.value_with` refuses `has_user_calls()`. | `pkg/calc_engine/{detached,data_table}.blood` |
| **E17** | B1 | `59d01c187` — `recalc.rs:2559-2560, 2592, 3089-3120` | `supersede_recalc_scoped` `only_inputs` UDF reuse when `revision` & `callables_current` match; `carry_waiting_calls` preserves `halfway` activations. | `pkg/calc_engine/recalc.blood` |
| **E18** | B1 | `ed80d9a2a`, `f580643eb` — `recalc.rs:9492-9495, 10208-10209` | Temporarily take/restore `local.quantum` around CSE `cell_by_cell`; `AwaitExternal` returns `refused(local)`. | `pkg/calc_engine/recalc.blood` |
| **E19** | B1 | `1bb91e7f6` — `recalc.rs:9722-9725` | `read_certificate`: record `reads.udf_volatility` when `local.effects.volatile()` or `(state.volatile.contains(node) && !plan.volatile())` (paired with **C11** `SUMIF` volatility). | `pkg/calc_engine/recalc.blood` |
| **E20** | B1 | `bf82343e9` — `recalc.rs:9979-9980` | `same_value_since`: compare `before.is_error_with_reason() != value.is_error_with_reason()` (**V1**). | `pkg/calc_engine/recalc.blood` |
| **E21** | B2 | `9ac03c7ba` — `results.rs:113-193` | Audit `pkg/calc_engine/result.blood` (dense slot-indexed table has no Rust `Weak<CompiledPlan>` column leak; verify bounded retirement and document in `calc_engine-map.md`). | `pkg/calc_engine/result.blood` *(verify)* |
| **E22** | B1 | `1a6ed61d5`, `f92730a49` — `tests/{engine_review,kept_results,lookup_index}.rs` | Port 20,000-row `a_circle_only_by_names_is_calculated_in_its_order` & `formulas_sure_to_be_circular_are_swept_at_once`, update `ExternalSheet` test literals, and add targeted `E1–E20` regression suite (`sync_s2_tests.blood`). | `pkg/calc_engine/{engine_review_tests,engine_s1_s8_tests,sync_s2_tests}.blood` |

#### Group B — `pkg/calc_ffi` & `tools/parity-gate` (`FFI1–FFI13` + `H2`)

| ID | Bucket | Upstream SHA(s) & Rust Citation (`a9b172f4`) | Behavioral / API / C ABI Summary | Target BloodCell File(s) |
|---|---|---|---|---|
| **FFI1** | B1 | `3d6f22e8f`, `79ea7617f` — `dnacalc_functions.h:111`, `dnacalc.h:42` | **BREAKING C ABI return type (`void` → `int32_t`):** `dna_engine_free` and `dna_workbook_close` return `DNA_OK` (`0`), `DNA_WRONG_THREAD` (`4`), or `DNA_BAD_ARGUMENT` (`1`, `"the engine/workbook is calculating"`). | `pkg/calc_ffi/{exports_l1,engine,exports_l3,workbook}.blood` |
| **FFI2** | B1 | `3d6f22e8f`, `b747ebb8a` — `dnacalc_formulas.h:61`, `calc-ffi-formulas/src/lib.rs:625-789` | **NEW 52nd portable native symbol `dna_convert`:** `@export("dna_convert") pub fn dna_convert(call: Option<Ptr<DnaCallContext>>, given: Option<Ptr<DnaValue>>, kind: u32, converted: Option<MutPtr<DnaValue>>) -> i32`. Expand `CallContextBox` (`engine_slot_handle`, `date_1904`, `texts: Vec<Ptr<DnaTable>>` freed on UDF exit); pass workbook `date_1904` into `invoke_c_udf` so `dna_answer` converts dates under the caller's calendar. | `pkg/calc_ffi/{exports_l2,formula_session,workbook,direct}.blood` |
| **FFI3** | B1 | `b747ebb8a`, `549f738fb`, `3d6f22e8f` — `calc-ffi-functions/src/value.rs` | `DNA_DATE` `dna_date_to_serial` / `serial_to_dna_date` (`date_1904` & 1900 leap-year adjustment); reject `DNA_EMPTY` with `state == DNA_UNSUPPORTED (4)`; map `DNA_MISSING` → `CalcValue.empty()` in `cell_from` and count in `has_blanks`. | `pkg/calc_ffi/{table,direct,formula_session,workbook}.blood` |
| **FFI4** | B1 | `3d6f22e8f` — `calc-ffi-formulas/src/{lib,session}.rs`, `calc-hosting-ffi/src/lib.rs:710-718` | `fitting()` accepts single `DNA_ARRAY`/`DNA_RANGE` in `dna_formula_set`/`dna_set`; `dna_define` rejects Excel built-in function names (`DNA_BAD_ARGUMENT`); `dna_formula_name` rejects cell-address names (`DNA_BAD_ARGUMENT`). | `pkg/calc_ffi/{formula_session,workbook}.blood` |
| **FFI5** | B1 | `3d6f22e8f` — `calc-ffi-formulas/src/lib.rs` | Cache `Ran { value, nodes, reads }` in `FormulaInner.last`; `dna_formula_value` refreshes `last`, `dna_formula_steps`/`reads` reuse `last`; invalidate on mutators/`dna_define`. | `pkg/calc_ffi/formula_session.blood` |
| **FFI6** | B1 | `79ea7617f`, `3d6f22e8f` — `calc-formula-kernel/src/entry.rs:105-106, 293-305` | Map `"#GETTING_DATA"` → `.GettingData`; add `pub fn newer_error(text: str) -> Option<WorksheetErrorCode>` (`Calc`, `Spill`, `Field`, `Blocked`, `Connect`). | `pkg/calc_ffi/parts_entry.blood` |
| **FFI7** | B1 | `b8e43959d` — `calc-formula-kernel/src/parts.rs:57-120, 457-484` | `parts::evaluable` transitive `LAMBDA` parameter tracking & shadowing (`names_from_outside`). Port all 8 cases to `ffi_l2_tests.blood`. | `pkg/calc_ffi/{parts_entry,ffi_l2_tests}.blood` |
| **FFI8** | B1 | `3d6f22e8f`, `7973cd3a8` — `calc-hosting-ffi/src/lib.rs:55-56, 510-511` | Monotonic `books_made: u64` on `EngineInner` (`Book1`, `Book2`, ... never reused). | `pkg/calc_ffi/{engine,workbook}.blood` |
| **FFI9** | B1 | `3d6f22e8f`, `7973cd3a8` — `calc-hosting-ffi/src/lib.rs:347-360` | Spill suffix `D1#` in `resolve_workbook_area` (`inner.engine.spill(first) -> Option<view Spill>` + `sp.area()` via `Spill.area()`). | `pkg/calc_ffi/workbook.blood` |
| **FFI10** | B1 | `3d6f22e8f` — `dnacalc.h:46-47`, `calc-hosting-ffi/src/lib.rs:684-695` | Multi-cell Ctrl+Enter `dna_enter` relocating relative formula references from `area.first()` to every `(r, c)`. | `pkg/calc_ffi/workbook.blood` |
| **FFI11** | B1 | `3d6f22e8f` — `calc-hosting-ffi/src/lib.rs:188-198, 444` | Wind live clock on every `on_workbook` entry point (when `engine.now` is unset). | `pkg/calc_ffi/{exports_l3,workbook}.blood` |
| **FFI12** | B1 | `3d6f22e8f` — `calc-host/src/names.rs:108-149` | Update `display_not_modeled` (`dna_why`) to match `calc_host::calculation_reason` exact user-facing sentences. | `pkg/calc_ffi/workbook.blood` |
| **FFI13** | B1 | `3d6f22e8f`, `b747ebb8a`, `f3204e75e` — `tests_c/*`, `tools/parity-gate:4907, 4980`, `examples/loan.c` | Update `test_layout_assert.c` (`#define`/`#undef dna_convert`), `test_abi_full.c` (`int32_t` free/close, `dna_convert`, `DNA_DATE`, `UNSUPPORTED`, `dna_define` built-in, `dna_formula_name` address, `Formula.last`, multi-cell `dna_enter`, `dna_set` array, `D1#`), `loan_in_memory.c` (`amount()`), Blood FFI unit tests, and `tools/parity-gate` (`51 → 52` threshold & docstring). Also update 4 `pkg/calc_ffi` `CellReader`/`HostFacts` layers (**C5**). | `pkg/calc_ffi/tests_c/{test_layout_assert,test_abi_full,loan_in_memory}.c`, `pkg/calc_ffi/ffi_l{1,2,3}_*.blood`, `tools/parity-gate` |
| **H2** | B3 | `tools/parity-gate:463-466` | Add `CALCVBA_BRIDGE_SRC / "Cargo.lock"` to `ensure_calcvba_bridge`'s `watch_paths`. | `tools/parity-gate` |

#### Group C — `pkg/calc_doc` C2-2 / C2-3 Scope (`D1–D15`; `D16` XLSB Deferred to WA2 C2-4)

| ID | Bucket | Upstream SHA(s) & Rust Citation (`a9b172f4`) | Behavioral / API Summary | Target BloodCell File(s) |
|---|---|---|---|---|
| **D1** | B1 | `18b5333b7`, `165b4f431` — `calc-doc/src/book_settings.rs:61-104, 147-152` | Balanced nested `brackets()` scanner in `book_numbers` handling `'`/`&apos;` escapes; port 8 `names_book` assertions. | `pkg/calc_doc/book_settings.blood` |
| **D2** | B1 | `52c429d98`, `abad35416`, `e069601d8` — `load/drawing.rs`, `save/controls.rs`, `tests/drawing_layer.rs:2011-2055` | VML caption whitespace fidelity (`KEPT_SPACE = '\u{1f}'`, `mso-spacerun:yes`, ASCII-only whitespace trim/split preserving NBSP/narrow-NBSP/ideographic/em space, `save_controls_vml_caption` spacerun emission). Port both new `drawing_layer.rs` tests. | `pkg/calc_doc/{load_drawing,save_controls,drawing_save_tests}.blood` |
| **D3** | B1 | `abe0f904b`..`19a9f2394` — `load/chart*.rs`, `save/chart*.rs` | Chart bundle: `followed_edits` (**M7**) init/skip; `label_field_mark`/`label_field_of` (**M7**) replacing `\u{1}`; theme colors via `chart_colour_known`; `paint.dash`/`dropLines`/`hiLowLines`/data-table cleanup; `same_points` `data.numeric` & spilled `source.values` fallback. | `pkg/calc_doc/{load_chart,load_chartex,save_chart,save_chart_analysis,save_chart_cache,save_chart_create,save_chart_details,save_chart_font}.blood` |
| **D4** | B1 | `b37306f44` — `save/chart/{stored.rs:161,584-627, create.rs:1097-1099}` | `text_link_now` (**M8**) in `scs_rewritable`, `attribute_patch` when `was != is \|\| now.text_link_now`, `with_current_links` after `moved_part`. | `pkg/calc_doc/{save_chart_stored,save_chart_create}.blood` |
| **D5** | B1 | `997c7de66`, `c9b55297b`, `11da31b5c`, `7a89b8288`, `f580643eb` — `load/{filter,tables,mod}.rs`, `save/{filter,tables,template_merge}.rs` | Rich `SortedKey` (**M2**) & `taken_in` (**M3**) load/validate/save (`caseSensitive`, `sortBy`, `dxfId` bounds check, `iconSet`/`iconId`, `customList` `_xHHHH_`, `dc:visibility taken`, `_xlnm._FilterDatabase` derivation, `SortedKey.in_files()` gating). | `pkg/calc_doc/{load_filter,load_tables,load,save_filter,save_tables,save_template_merge}.blood` |
| **D6** | B1 | `f17743e85` — `load/sheet.rs:1139-1174` | Advance `last_row` only when `cells == 0 \|\| spilled < cells`. | `pkg/calc_doc/load_sheet.blood` |
| **D7** | B1 | `5ad741013`, `aba7dd537`, `3d6f22e8f`, `1bb91e7f6` — `load/external.rs`, `save/{external_links,book_settings}.rs` | Init `ExternalSheet.{unsupported, left_out}` (**M4**); `save_external_links.blood` `with_names` (`<sheetNames>`) & `sheet.unsupported` → `#N/A`; `sbs_leave_links_out` relationship target cleanup. | `pkg/calc_doc/{load_external,save_external_links,save_book_settings}.blood` |
| **D8** | B1/B2 | `966027291`, `cb7a83a56` — `load/{review,scenario}.rs`, `save/conditional.rs`, `session_look.rs:519` | Fresh `Serial.new()` (**M1**) on loaded/created `ReviewNote`, `WorksheetScenario`, `ConditionalRuleSource`, and `copied_conditional_source` (never cloning serial). | `pkg/calc_doc/{load_review,load_scenario,load_conditional,save_conditional,save_conditional_bars,session_look}.blood` |
| **D9** | B1 | `37b60600f` — `load/{mod,sheet_names}.rs`, `save/author.rs:434` | `all_controls_read(sheet)` + `controls_follow: bool` on `load_sheet_names_on_sheet`; `without_control_cells` stripping control cell-link attrs when `controls_follow`. | `pkg/calc_doc/{load,load_sheet_names,save_author,session_preserved_tests}.blood` |
| **D10** | B1 | `ead62447c`, `37b60600f` — `save/{controls_edit,mod}.rs`, `lib.rs:172` | Add `ControlCells` struct; update `ActiveXPlace` (`Option<ControlCells>`), `put_on`, `place_active_x`, and `Edited.active_x_new` anchor propagation. | `pkg/calc_doc/{save_types,save_controls_edit,save}.blood` |
| **D11** | B1 | `70edfe5a4`, `0358c704d` — `save/{file_form,author,tables}.rs`, `session.rs:630` | Add `name_meant(model, sheet, qualifier, text, changed)` & `file_form_on_sheet(formula, model, sheet)`; wire `(model, sheet)` through `held_file_form`, `save_author`, `save_tables`, `session`. | `pkg/calc_doc/{save_file_form,save_author,save_tables,session}.blood` |
| **D12** | B1 | `73e64b71c`, `436de9812` — `save/{strings,author}.rs`, `tests/{acceptance,d1_oxdoc}.rs` | Blank unreferenced `<si>` entries when `strings.removed > 0` (`strings_used_in`, `SharedStrings.changed()`, `SharedStrings.rewrite(..., used)`). Port `the_items_that_cells_show`; **update the 2 affected assertions at `acceptance_save_tests.blood:1377` and `d1_save_tests.blood:2301`**. | `pkg/calc_doc/{save_strings,save_author,acceptance_save_tests,d1_save_tests}.blood` |
| **D13** | B1 | `78a49e811` — `save/sheet.rs:1647-1657`, `tests/d1_oxdoc.rs:89-116` | Preserve `vm` attribute on formula cells when computed `CachedValue.Error` matches loaded cached error. Port `an_edit_elsewhere_leaves_the_reasons_of_errors` into `d1_save_tests.blood`. | `pkg/calc_doc/{save_sheet,d1_save_tests}.blood` |
| **D14** | B1 | `f9b3ddd1f`, `29c99b447`, `b8e43959d` — `save/{author,tables,structural}.rs` | `shifted(sheet)` check for moved parts returning to original coords; pass `model` (not `base`) as `names` to `structural_moved_{sparklines,controls}`; ignore dynamic file `ArrayFormula` whose anchor is in `spills` in chart cache `filled` closure. | `pkg/calc_doc/{save_author,save_tables,save_structural}.blood` |
| **D15** | B3 | `3d6f22e8f`, `79ea7617f` — `save/mod.rs:434-438`, `edit.rs:83-84` | Add `SaveFormat.from_spreadsheet(fmt: SpreadsheetFormat) -> SaveFormat`; update `EditError.ErrorConstant` doc comment. Also update `VwtWorkbookLiteralSheet` (`SheetRead` layer, **F5**) in `vba_write_tests.blood`. | `pkg/calc_doc/{save_types,edit,vba_write_tests}.blood` |
| **H3** | B3 | `docs/` | Advance `docs/RUST_SYNC.md` to `a9b172f4` & `CalcVBA` `8f658e99`; update `docs/deviations/EXCEL_VS_RUST.md` `#1–#6` upstream lines; refresh `docs/design/*-map.md`. | `docs/RUST_SYNC.md`, `docs/deviations/EXCEL_VS_RUST.md`, `docs/design/*-map.md` |

---

## 3. Pinned Cross-Wave Blood `v0.0.30` Signatures (Zero-Ambiguity Contract)

Every cross-package and cross-worker symbol below is pinned to exact Blood `v0.0.30` syntax verified against existing files and `/home/antigravity/.blood/toolchains/v0.0.30/share/skill/std.sig`. Workers MUST match these signatures character-for-character.

### 3.1 `pkg/calc_value` (`value.blood`)

```blood
pub enum ValueMetadata {
    None
    ExcelOverflow
    SheetNamedReference
    GroupCellReference
    Written
    ErrorWithReason
    Callable { value: std.Box<CallableValue> }
    Image { value: std.Box<ImageValue> }
    Cube { value: std.Box<CubeValue> }
    Unread { value: std.Box<UnreadMetadata> }
}

pub fn CalcValue.error_with_reason(code: WorksheetErrorCode) -> CalcValue {
    CalcValue { core: .Error { code }, metadata: .ErrorWithReason }
}

pub fn CalcValue.is_error_with_reason(v: CalcValue) -> bool {
    v.metadata is .ErrorWithReason
}
// std.Show: .ErrorWithReason => s.push(", with_reason: true")
// std.Eq: transparent (ignores .ErrorWithReason, like .Written)
// CalcValue.representation_eq: (.ErrorWithReason, .ErrorWithReason) => true (distinct from .None/.Written)
// CalcValue.is_plain: returns false (v.metadata is not .None)
```

### 3.2 `pkg/calc_soft87` (`excel_policy.blood`)

```blood
pub fn excel_last_sum(sum: f64, last: f64) -> f64 needs { Fpu } {
    let total: f64 = excel_x87_add(sum, last)
    if std.f64.is_finite(sum) && std.f64.is_finite(last) && !std.f64.is_finite(total) {
        0.0
    } else {
        total
    }
}
```

### 3.3 `pkg/calc_func` (`catalogue_types.blood`, `services.blood`, `udf.blood`, `comparison_core.blood`, `value_text.blood`, `address.blood`)

```blood
// catalogue_types.blood
pub fn takes_one_choice(spelling: str, index: u64) -> bool
pub fn refuses_a_blank_value(spelling: str, index: u64, count: u64) -> bool

// services.blood — service CellReader (replaces rows_hold_a_cell, adds read_unfiled)
pub service CellReader default CellReader.Null {
    // ... existing methods unchanged ...
    fn read_cell(key: calc_value.CellKey) -> Result<calc_value.CalcValue, Unreadable>
    fn read_unfiled(key: calc_value.CellKey) -> Result<calc_value.CalcValue, Unreadable>
    // ... search_line_exact, shared_sum, keep_sum ...
    fn holds_a_cell(area: calc_value.GridArea) -> Option<bool>
    fn subtotal_exclusions(area: calc_value.GridArea) -> Option<SubtotalExclusions>
}
// CellReader.Null:
//   fn read_unfiled(_key: calc_value.CellKey) -> Result<calc_value.CalcValue, Unreadable> { .Err(Unreadable {}) }
//   fn holds_a_cell(_area: calc_value.GridArea) -> Option<bool> { .None }

// services.blood — service HostFacts (adds calculated_each_time, rows_were_hidden)
pub service HostFacts default HostFacts.Null {
    // ... existing 29 methods unchanged ...
    fn calculated_each_time()
    fn rows_were_hidden(sheet: calc_value.SheetId, first: u32, last: u32) -> bool
}
// HostFacts.Null:
//   fn calculated_each_time() {}
//   fn rows_were_hidden(_sheet: calc_value.SheetId, _first: u32, _last: u32) -> bool { false }

// udf.blood — CallPurpose
@derive(Copy, Eq, Hash, Show)
pub enum CallPurpose {
    Calculation
    Search
    Exploring
    Entry
}

impl std.Default for CallPurpose {
    fn default() -> CallPurpose { .Calculation }
}

pub fn CallPurpose.is_exploratory(p: CallPurpose) -> bool {
    match p {
        .Exploring | .Entry => true
        _ => false
    }
}

pub fn CallPurpose.word(p: CallPurpose) -> str {
    match p {
        .Calculation => "calculation"
        .Search => "search"
        .Exploring => "exploring"
        .Entry => "entry"
    }
}

// comparison_core.blood (Ordering is std.Ordering in Blood prelude)
pub fn number_order(a: f64, b: f64, mode: calc_value.NumericMode) -> Option<Ordering> needs { calc_soft87.Fpu }

// value_text.blood
pub fn with_ascii_digits(text: str) -> str

// address.blood
pub fn after_leading_axis(name: str) -> Option<str>
```

### 3.4 `pkg/calc_doc_model` (`serial.blood`, `filter.blood`, `definitions.blood`, `name_table.blood`, `chart.blood`, `drawing.blood`, `root.blood`, `view_part.blood`)

All newly added fields on existing structs carry **default field initializers** so zero existing struct literals in `pkg/calc_engine`, `pkg/calc_doc`, or `tools/parity_driver` break:

```blood
// serial.blood (NEW)
@derive(Copy, Show)
pub struct Serial {
    priv raw: u32
}
pub fn Serial.new() -> Serial        // uses std.sync.next_unique_id(), mapped to non-zero u32
pub fn Serial.get(s: Serial) -> u32  // s.raw
impl std.Default for Serial { fn default() -> Serial { Serial.new() } }
impl std.Eq for Serial { fn eq(_a: Serial, _b: Serial) -> bool { true } }
impl std.Hash for Serial { fn hash(_v: Serial) -> u64 { 0u64 } }
// Fields added with defaults:
//   ConditionalRuleSource.serial: Serial = Serial.new()
//   ReviewNote.serial: Serial = Serial.new()
//   WorksheetScenario.serial: Serial = Serial.new()

// filter.blood
@derive(Eq, Hash, Show)
pub enum SortedLook {
    Color { dxf_id: u32, cell_color: bool }
    Icon { set: str, index: Option<u32> }
}

@derive(Default, Eq, Hash, Show)
pub struct SortedKey {
    pub column: u32 = 0u32
    pub descending: bool = false
    pub list: Vec<str> = []
    pub look: Option<SortedLook> = .None
    pub case_sensitive: bool = false
    pub texts_as_numbers: bool = false
}

pub fn SortedKey.values(column: u32, descending: bool) -> SortedKey
pub fn SortedKey.in_files(k: SortedKey) -> bool
pub fn SortedKey.format(k: SortedKey) -> Option<u32>
pub fn SortedKey.map_format(mut k: SortedKey, remap: u32 -> u32)
// AutoFilter fields updated/added:
//   pub taken_in: u32 = 0u32
//   pub sorted: Vec<SortedKey>
pub fn AutoFilter.given_area(f: AutoFilter) -> calc_value.GridArea
pub fn AutoFilter.map_formats(mut f: AutoFilter, remap: u32 -> u32)

// definitions.blood
@derive(Default, Eq, Show)
pub struct LeftOutOfSubtotals {
    pub subtotals: std.BTreeSet<(u32, u32)> = std.BTreeSet.new()
    pub hidden: std.BTreeSet<u32> = std.BTreeSet.new()
    pub filtered: std.BTreeSet<u32> = std.BTreeSet.new()
}
// ExternalSheet fields added with defaults:
//   pub unsupported: std.BTreeSet<(u32, u32)> = std.BTreeSet.new()
//   pub left_out: LeftOutOfSubtotals = LeftOutOfSubtotals.default()
// Table field updated:
//   pub sorted: Vec<SortedKey>
pub const UNNUMBERED: u32 = 1u32 << 31u32
pub fn Table.column_key(t: Table, index: u32) -> u32
pub fn Table.column_place(t: Table, key: u32) -> Option<u32>
pub fn DataTable.input_cells(t: DataTable) -> Vec<calc_value.CellKey>
pub fn Definitions.bands_hidden(d: Definitions, sheet: calc_value.SheetId, axis: Axis, first: u32, last: u32) -> Vec<bool>
pub fn Definitions.with_names_of(move d: Definitions, before: Definitions, move names: Vec<DefinedName>) -> Definitions

// name_table.blood
pub fn NameTable.version(t: NameTable) -> u64 { t.version }

// chart.blood
pub fn label_field_mark(name: str) -> Option<u32>
pub fn label_field_of(mark: u32) -> Option<str>
pub fn label_with_fields(text: str, shown: str -> Option<str>) -> str
// Chart field added with default:
//   pub followed_edits: u64 = 0u64

// drawing.blood
// Shape field added with default:
//   pub text_link_now: bool = false
pub fn Shape.rewrite_current_text_links(mut s: Shape, rewrite: str -> Option<str>)

// root.blood
pub fn ModelRoot.area_holds_a_cell(r: ModelRoot, area: calc_value.GridArea) -> bool

// view_part.blood
pub fn ViewPart.with_table_gone(v: ViewPart, name: str) -> Option<ViewPart>
pub fn ViewPart.following_charts(
    v: ViewPart,
    sheets: [SheetEntry],
    before: Definitions,
    after: [(calc_value.SheetId, Vec<Chart>)],
) -> Option<ViewPart>
pub fn ViewPart.without_gone_tables(v: ViewPart, before: [Table], after: [Table]) -> Option<ViewPart>
```

### 3.5 `pkg/calc_fml` (`sheet_read.blood`, `run_bridges.blood`, `numbers.blood`, `plan.blood`, `rtd.blood`, `callable.blood`, `legacy.blood`, `array_form.blood`)

```blood
// sheet_read.blood — service SheetRead (replaces rows_hold_a_cell, adds read_unfiled)
pub service SheetRead {
    fn read_cell(request: ReadRequest, at: calc_value.CellKey) -> CellReadOutcome fails { EvalWait }
    fn read_unfiled(request: ReadRequest, at: calc_value.CellKey) -> CellReadOutcome
    // ... existing read_area, read_area_lazily, spill_extent, is_dynamic_array, pending_producer,
    //     read_fact, can_reuse_reads, search_line, shared_sum, keep_sum ...
    fn holds_a_cell(area: calc_value.GridArea) -> Option<bool>
    fn subtotal_exclusions(area: calc_value.GridArea) -> Option<calc_func.SubtotalExclusions>
    fn provisional_argument_pending(reference: calc_value.ReferenceLike) -> bool
    fn provisional_observation_pending(reference: calc_value.ReferenceLike) -> bool
}

// run_bridges.blood — pinned intra-wave Wave S1b contract (s1b_fml_a -> s1b_fml_b)
// EvalBridgeState adds:
//   pub each_time: bool = false
// service FmlBridgeControl (+ FmlBridgeControl.Null & FmlBridgeControl.Live) adds:
//   fn take_each_time() -> bool
//   // FmlBridgeControl.Null: fn take_each_time() -> bool { false }
//   // FmlBridgeControl.Live: swaps st.each_time to false inside std.sync.Mutex.with(bridge) and returns prior value
// FmlHostFacts.calculated_each_time() sets st.each_time = true inside std.sync.Mutex.with(bridge);
// run.blood calls FmlBridgeControl.take_each_time() (never mutates EvalBridgeState directly).

// numbers.blood
pub fn FormulaInstance.surely_reads(inst: FormulaInstance, visit: calc_value.CellKey -> ())

// plan.blood — pinned intra-wave Wave S1b contract (s1b_fml_a -> s1b_fml_b) + Wave S2 exports
// enum Instruction adds 3 payload-free unit variants:
//   ImplicitOffset
//   WholeReference
//   KeepReferences
pub fn runs_for_each_reference(target: calc_func.FunctionCallTarget, index: u64) -> bool
pub fn CompiledPlan.picked_from_references(p: CompiledPlan, several: u64 -> bool) -> Vec<u64>

pub struct UserFunctionEffects {
    // ... existing 11 fields unchanged ...
    pub purpose: calc_func.CallPurpose = .Calculation
    pub watching: bool = false
    pub asked: bool = false
    pub withheld: bool = false
}
pub fn UserFunctionEffects.watching(purpose: calc_func.CallPurpose) -> UserFunctionEffects
pub fn UserFunctionEffects.asked(purpose: calc_func.CallPurpose) -> UserFunctionEffects
pub fn UserFunctionEffects.withholding(purpose: calc_func.CallPurpose) -> UserFunctionEffects
// UserFunctionEffects.new() & std.Default remain valid with purpose: .Calculation, watching/asked/withheld: false

// rtd.blood
pub fn RtdLedger.admit(mut ledger: RtdLedger, move event: RtdEvent) -> RtdDisposition

// callable.blood
// CallableDescriptor adds: pub hidden: bool = false
pub fn CallableTable.xll_functions(t: CallableTable) -> Vec<str>

// legacy.blood
pub fn with_lambda_intersections(text: str, name_shows: str -> Option<bool>) -> Option<str>
pub fn without_lambda_intersections(text: str) -> Option<str>

// array_form.blood
pub fn numbered_books(formula: str) -> Vec<(u32, str)>
pub fn address_axes(text: str) -> Option<(bool, bool)>
```

### 3.6 Complete Workspace Service-Layer Ripple Inventory (`46` Layers Across `26` Files)

Exhaustively verified via live `rg` across `pkg/` and `tools/` (`41` explicit edits + `5` Blood `..` forwarding layers, covering all `CellReader`, `HostFacts`, and `SheetRead` implementors):

| Wave | Worker | File (`line`) | Layer Name | Service | Exact Action |
|---|---|---|---|---|---|
| **S1a** | `s1a_func_a` | `pkg/calc_func/services.blood:213` | `CellReader.Null` | `CellReader` | Add `read_unfiled` → `.Err(Unreadable {})`; rename `rows_hold_a_cell` → `holds_a_cell(area)` → `.None` |
| **S1a** | `s1a_func_a` | `pkg/calc_func/services.blood:292` | `HostFacts.Null` | `HostFacts` | Add `calculated_each_time()` no-op & `rows_were_hidden(...)` → `false` |
| **S1a** | `s1a_func_a` | `pkg/calc_func/wave_b2_tests.blood:193` | `Wb2DbSheet` | `CellReader` | Add `read_unfiled` (delegate `read_cell`); rename `rows_hold_a_cell` → `holds_a_cell` → `.None` |
| **S1a** | `s1a_func_a` | `pkg/calc_func/sync_r2_tests.blood:119` | `R2WorkingReader` | `CellReader` | Add `read_unfiled`; rename `rows_hold_a_cell` → `holds_a_cell` |
| **S1a** | `s1a_func_a` | `pkg/calc_func/sync_r2_tests.blood:476` | `R2bHostFacts` | `HostFacts` | Add `calculated_each_time()` & `rows_were_hidden(...)` |
| **S1a** | `s1a_func_b` | `pkg/calc_func/worker_b_tests.blood:120` | `WbSheetCells` | `CellReader` | Add `read_unfiled`; upgrade `rows_hold_a_cell` → `holds_a_cell(area)` checking row+col bounds (**C9** tests) |
| **S1a** | `s1a_func_b` | `pkg/calc_func/worker_c_tests.blood:126` | `WcTestSheet` | `CellReader` | Add `read_unfiled`; rename `rows_hold_a_cell` → `holds_a_cell` → `.None` |
| **S1b** | `s1b_fml_a` | `pkg/calc_fml/sheet_read.blood:814` | `SheetRead.Empty` | `SheetRead` | Add `read_unfiled` → `.Blank`; rename `rows_hold_a_cell` → `holds_a_cell` → `.None` |
| **S1b** | `s1b_fml_a` | `pkg/calc_fml/sheet_read.blood:899` | `SheetRead.TraceReads` | `SheetRead` | Add `read_unfiled` (forward WITHOUT recording!); rename `rows_hold_a_cell` → `holds_a_cell` |
| **S1b** | `s1b_fml_a` | `pkg/calc_fml/sheet_read.blood:993` | `SheetRead.TraceWith` | `SheetRead` | *(Uses `..` forwarding: auto-forwards `read_unfiled` without logging & `holds_a_cell` — verify only)* |
| **S1b** | `s1b_fml_a` | `pkg/calc_fml/run_bridges.blood:736` | `FmlCellReader` | `CellReader` | Add `read_unfiled` (calls `SheetRead.read_unfiled`); rename `rows_hold_a_cell` → `holds_a_cell` |
| **S1b** | `s1b_fml_a` | `pkg/calc_fml/run_bridges.blood:836` | `FmlStreamingCellReader` | `CellReader` | *(Uses `..` forwarding: auto-forwards `read_unfiled` & `holds_a_cell` — verify only)* |
| **S1b** | `s1b_fml_a` | `pkg/calc_fml/run_bridges.blood:953` | `FmlHostFacts` | `HostFacts` | Add `calculated_each_time()` (sets `bridge.each_time = true`) & `rows_were_hidden` (forwards to `HostFacts`) |
| **S1b** | `s1b_fml_a` | `pkg/calc_fml/numbers.blood:329` | `NumTestReader` | `SheetRead` | Add `read_unfiled` → `.Blank`; rename `rows_hold_a_cell` → `holds_a_cell` → `.None` |
| **S1b** | `s1b_fml_b` | `pkg/calc_fml/run.blood:6935` | `TestSheetRead` | `SheetRead` | Add `read_unfiled`; rename `rows_hold_a_cell` → `holds_a_cell` |
| **S1b** | `s1b_fml_b` | `pkg/calc_fml/acceptance_tests.blood:650` | `AccSheetRead` | `SheetRead` | Add `read_unfiled`; rename `rows_hold_a_cell` → `holds_a_cell` |
| **S1b** | `s1b_fml_b` | `pkg/calc_fml/edges_tests.blood:42` | `EdgeSheetRead` | `SheetRead` | Add `read_unfiled`; rename `rows_hold_a_cell` → `holds_a_cell` |
| **S1b** | `s1b_fml_b` | `pkg/calc_fml/eval_tests.blood:23` | `EvalEverywhereSheet` | `SheetRead` | Add `read_unfiled`; rename `rows_hold_a_cell` → `holds_a_cell` |
| **S1b** | `s1b_fml_b` | `pkg/calc_fml/eval_tests.blood:249` | `NoFormulasHost` | `HostFacts` | *(Uses `..` forwarding: auto-forwards `calculated_each_time` & `rows_were_hidden` — verify only)* |
| **S1b** | `s1b_fml_b` | `pkg/calc_fml/eval_tests.blood:267` | `ReplayRunsSheet` | `SheetRead` | Add `read_unfiled`; rename `rows_hold_a_cell` → `holds_a_cell` |
| **S1b** | `s1b_fml_b` | `pkg/calc_fml/eval_tests.blood:1176` | `SheetGridRead` | `SheetRead` | Add `read_unfiled`; rename `rows_hold_a_cell` → `holds_a_cell` |
| **S1b** | `s1b_fml_b` | `pkg/calc_fml/retry_tests.blood:119, 791` | `GatedSheetRead`, `BloodWaitSheet` (2) | `SheetRead` | Add `read_unfiled`; rename `rows_hold_a_cell` → `holds_a_cell` (both layers) |
| **S1b** | `s1b_fml_b` | `pkg/calc_fml/sync_r3_tests.blood:150, 952` | `R3SheetRead`, `D2bSheetRead` (2) | `SheetRead` | Add `read_unfiled`; rename `rows_hold_a_cell` → `holds_a_cell` (both layers) |
| **S1b** | `s1b_fml_b` | `pkg/calc_fml/trace_tests.blood:61` | `TraceConstSheet` | `SheetRead` | Add `read_unfiled`; rename `rows_hold_a_cell` → `holds_a_cell` |
| **S1b** | `s1b_fml_b` | `pkg/calc_fml/verify_diff_tests.blood:505` | `PendingSheetRead` | `SheetRead` | Add `read_unfiled`; rename `rows_hold_a_cell` → `holds_a_cell` |
| **S2** | `s2_engine` | `pkg/calc_engine/read.blood:4302` | `SheetRead.Live` | `SheetRead` | Implement `read_unfiled` (**E8**, sets `read_past = true`, no `value_reads`) & `holds_a_cell(area)` (**E9**) |
| **S2** | `s2_engine` | `pkg/calc_engine/read.blood:5879` | `EngineHostFacts` | `HostFacts` | Add `calculated_each_time()` & `rows_were_hidden(sheet, first, last)` (**E9**) |
| **S2** | `s2_engine` | `pkg/calc_engine/read.blood:6228` | `HostFactsTried` | `HostFacts` | Forward `calculated_each_time()` & `rows_were_hidden(sheet, first, last)` |
| **S2** | `s2_engine` | `pkg/calc_engine/recalc.blood:732` | `SwallowWaitSheetRead` | `SheetRead` | *(Uses `..` forwarding: auto-forwards `read_unfiled` & `holds_a_cell` — verify only)* |
| **S2** | `s2_engine` | `pkg/calc_engine/data_table.blood:1621` | `SheetRead.WhatIf` | `SheetRead` | Implement `read_unfiled` & full `holds_a_cell(area)` (**E9**, incl. `tried_input_cells()`) |
| **S2** | `s2_engine` | `pkg/calc_engine/detached.blood:2359` | `DetachedWorkTraceReads` | `SheetRead` | *(Uses `..` forwarding: auto-forwards `read_unfiled` without recording into `value_reads` — verify only)* |
| **S2** | `s2_engine` | `tools/parity_driver/witnesses.blood:624, 655` | `WitnessCellReader`, `WitnessHostFacts` (2) | `CellReader`, `HostFacts` | Add `read_unfiled`, `holds_a_cell`, `calculated_each_time`, `rows_were_hidden` |
| **S2** | `s2_engine` | `tools/parity_driver/func_eval.blood:2259, 2358` | `WbCellReader`, `WbHostFacts` (2) | `CellReader`, `HostFacts` | Add `read_unfiled`, upgrade `holds_a_cell(area)`, add `calculated_each_time`, `rows_were_hidden` |
| **S2** | `s2_engine` | `tools/parity_driver/fml_captures.blood:720, 998, 2732, 2815` | `FmlWbSheetRead`, `FmlWbHostFacts`, `EvalFmlSheetRead`, `EvalFmlHostFacts` (4) | `SheetRead`, `HostFacts` | Add `read_unfiled`, `holds_a_cell`, `calculated_each_time`, `rows_were_hidden` (all 4 layers) |
| **S2** | `s2_ffi` | `pkg/calc_ffi/formula_session.blood:764, 956` | `FormulaSheetReader`, `FormulaHostFacts` (2) | `SheetRead`, `HostFacts` | Add `read_unfiled`, `holds_a_cell`, `calculated_each_time`, `rows_were_hidden` |
| **S2** | `s2_ffi` | `pkg/calc_ffi/direct.blood:209, 258` | `DirectCellReader`, `DirectNoWorkbook` (2) | `CellReader`, `HostFacts` | Add `read_unfiled`, `holds_a_cell`, `calculated_each_time`, `rows_were_hidden` |
| **S2** | `s2_doc` | `pkg/calc_doc/vba_write_tests.blood:225` | `VwtWorkbookLiteralSheet` | `SheetRead` | Add `read_unfiled` → `.Blank`; rename `rows_hold_a_cell` → `holds_a_cell` → `.None` |

---

## 4. 0-Forward-Cross-Wave-Edge Proof & Disjoint Parallel Worker Ownership

### 4.1 Strictly Acyclic 3-Wave Dependency DAG (`0` Forward Cross-Wave Edges)

```text
WAVE S1a (3 concurrent workers — source-only edits; Warm Barrier Holder checks all 5 pkgs once peers finish):
  worker_wa1_s1a_core   ──▶ pkg/calc_value (V1), pkg/calc_soft87 (N1–N2), pkg/calc_syntax (S1),
                            pkg/calc_doc_model (M1–M11), calcvba-bridge (B1), parity-driver-rust (H1)
  worker_wa1_s1a_func_a ──▶ pkg/calc_func part 1 (C1–C8, C20–C22, C29, C-CP)
  worker_wa1_s1a_func_b ──▶ pkg/calc_func part 2 (C9–C19, C23–C28)
      │  [Barrier: blood check --all-errors && blood lint on calc_value, calc_soft87, calc_syntax,
      │            calc_doc_model, calc_func; 0 forward edges into S1b or S2]
      ▼
WAVE S1b (2 concurrent workers — source-only edits; Warm Barrier Holder checks pkg/calc_fml):
  worker_wa1_s1b_fml_a  ──▶ pkg/calc_fml part 1 (F1–F13, F-UFE)
  worker_wa1_s1b_fml_b  ──▶ pkg/calc_fml part 2 (F14–F16 + remaining 7 test files)
      │  [Barrier: blood check pkg/calc_fml --all-errors && blood lint pkg/calc_fml;
      │            0 forward edges into S2; every S1 symbol consumed by S2 already compiles!]
      ▼
WAVE S2 (3 concurrent workers — source-only edits; Warm Barrier Holder checks workspace):
  worker_wa1_s2_engine  ──▶ pkg/calc_engine (E1–E22) + tools/parity_driver ({witnesses,func_eval,fml_captures}.blood)
  worker_wa1_s2_ffi     ──▶ pkg/calc_ffi (FFI1–FFI13) + tools/parity-gate (52 symbols + H2)
  worker_wa1_s2_doc     ──▶ pkg/calc_doc (D1–D15 + VwtWorkbookLiteralSheet)
      │  [Barrier: full-workspace blood check --all-errors && blood lint;
      │            note calc_ffi has 0 new symbol dependencies on calc_engine E1–E22!]
      ▼
CONSOLIDATED TEST & FIX PASS + H3 SYNC DOCS ──▶ COLLAPSED PARALLEL PHASE C GATE ──▶ FORENSIC AUDITOR ──▶ LEAN PHASE D COMMIT
```

**Formal Proof of `0` Forward Cross-Wave Edges:**
- **Wave S1a → Wave S1b / S2:** `calc_value` (0 internal deps), `calc_soft87` (`calc_value`), `calc_syntax` (`calc_value`), `calc_doc_model` (`calc_value`, `calc_syntax`), and `calc_func` (`calc_value`, `calc_soft87`, `calc_syntax`) depend on **ZERO** symbols in `calc_fml`, `calc_engine`, `calc_ffi`, or `calc_doc`. Every Wave S1a package compiles independently at the S1a barrier.
- **Wave S1b → Wave S2:** `calc_fml` depends ONLY on `[calc_value, calc_soft87, calc_syntax, calc_func]` (all finalized in Wave S1a; `F1` consumes `C1`, `F5` consumes `C5`, `F7` consumes `C7`, `F-UFE` consumes `C-CP`, `F14`/`F16` consume `C1`/`C2`/`C3`). `calc_fml` has **ZERO** references to Wave S2 packages.
- **Wave S2 intra-wave independence:**
  - `calc_engine` consumes ONLY Wave S1a/S1b symbols (`V1`, `C5`, `C-CP`, `M3`, `M4`, `M5`, `M9`, `F5`, `F12`, `F13`, `F-UFE`) — all already checked before Wave S2 launches!
  - `calc_doc` consumes ONLY Wave S1a/S1b symbols (`M1–M11`, `F1`, `F5`) — all already checked before Wave S2 launches!
  - `calc_ffi` (`FFI1–FFI13`) consumes ONLY existing `calc_engine` APIs (`EngineState.spill(first) -> Option<view Spill>` + `Spill.area()`, `relocate_formula`, etc.) + Wave S1a/S1b (`C5`, `F5`) — **ZERO** new symbols from `E1–E22`!
  - `tools/parity_driver` layer updates depend ONLY on Wave S1a/S1b `C5`/`F5` (`CellReader`, `HostFacts`, `SheetRead`), assigned exclusively to `worker_wa1_s2_engine`.

### 4.2 Exact Disjoint Worker File Ownership (`Intersection = ∅` Within Every Wave)

#### Wave S1a (`3` Concurrent Workers)

| Worker | Role | Exclusive Owned Files (Exact Paths) |
|---|---|---|
| **`worker_wa1_s1a_core`** | **Warm Wave S1a Barrier Holder** *(holds open until `func_a` & `func_b` finish, then runs `blood check --all-errors` + `blood lint` on `calc_value`, `calc_soft87`, `calc_syntax`, `calc_doc_model`, `calc_func`)* | `pkg/calc_value/{value,calc_value_tests}.blood`; `pkg/calc_soft87/{float_status,excel_policy,soft87_tests}.blood`; `pkg/calc_syntax/{parser,calc_syntax_tests}.blood`; `pkg/calc_doc_model/{serial [NEW],conditional,review,scenario,filter,definitions,name_table,chart,drawing,root,view_part,structural,core_tests}.blood`; `tools/bridges/calcvba-bridge/{Cargo.toml,Cargo.lock,src/lib.rs}`; `tools/parity-driver-rust/Cargo.toml` |
| **`worker_wa1_s1a_func_a`** | Source-only bulk edits (`C1–C8`, `C20–C22`, `C29`, `C-CP`) | `pkg/calc_func/{catalogue_types,catalogue_data,catalogue_file_tables,services,udf,comparison_core,value_text,address,format_code,fam_text_format,xml_xpath,fam_text_functions,regex_replace,regex_vm}.blood` (14 prod) + `pkg/calc_func/{worker_d_tests,sync_r2_tests,wave_b2_tests}.blood` (3 test) |
| **`worker_wa1_s1a_func_b`** | Source-only bulk edits (`C9–C19`, `C23–C28`) | `pkg/calc_func/{fam_aggregate,fam_arrays,fam_conditional,fam_financial,fam_grouping,fam_lambda_helpers,fam_lookup,fam_subtotal,fam_math,math_combinatorics,fam_rounding,fam_statistics,stats_ets,bond_core,bond_odd_disc,fin_tvm_cashflow,fin_depreciation,eng_convert,stats_order_rank}.blood` (19 prod) + `pkg/calc_func/{worker_a_tests,worker_b_tests,worker_c_tests}.blood` (3 test) |

- **Wave S1a Disjointness Check:** `s1a_core ∩ s1a_func_a = ∅`; `s1a_core ∩ s1a_func_b = ∅`; `s1a_func_a ∩ s1a_func_b = ∅` (`17` files vs `22` files in `pkg/calc_func/`, zero overlap; note `fam_lookup.blood` calls `CellReader.read_unfiled(key)` directly without touching `kit.blood`).

#### Wave S1b (`2` Concurrent Workers)

| Worker | Role | Exclusive Owned Files (Exact Paths) |
|---|---|---|
| **`worker_wa1_s1b_fml_a`** | **Warm Wave S1b Barrier Holder** *(holds open until `fml_b` finishes, then runs `blood check pkg/calc_fml --all-errors` + `blood lint pkg/calc_fml`)* | `pkg/calc_fml/{array_form,assist,callable,rtd,sheet_read,run_bridges,ref_structured,ref_text,ref_written,ref_transform,entry,refops,numbers,plan}.blood` (14 prod) + `pkg/calc_fml/{ref_tests,rtd_assist_tests}.blood` (2 test) |
| **`worker_wa1_s1b_fml_b`** | Source-only bulk edits (`F14–F16` + 7 test files incl. all `legacy.rs` tests in `sync_r3_tests.blood`) | `pkg/calc_fml/{compile,legacy,run}.blood` (3 prod) + `pkg/calc_fml/{acceptance_tests,edges_tests,eval_tests,retry_tests,sync_r3_tests,trace_tests,verify_diff_tests}.blood` (7 test) |

- **Wave S1b Disjointness Check:** `s1b_fml_a ∩ s1b_fml_b = ∅` (`16` files vs `10` files in `pkg/calc_fml/`, zero overlap; `F15` `legacy.rs` tests explicitly placed in `sync_r3_tests.blood` so `rtd_assist_tests.blood` stays 100% exclusive to `s1b_fml_a`).

#### Wave S2 (`3` Concurrent Workers)

| Worker | Role | Exclusive Owned Files (Exact Paths) |
|---|---|---|
| **`worker_wa1_s2_engine`** | **Warm Wave S2 Barrier Holder** *(holds open until `s2_ffi` & `s2_doc` finish, then runs full-workspace `blood check --all-errors` + `blood lint`)* | `pkg/calc_engine/{contract,data_table,detached,edit,read,recalc,recalc_plan,result,spill,state,structural,table_waits,engine_review_tests,engine_s1_s8_tests,sync_s2_tests [NEW]}.blood` (15 files) + `tools/parity_driver/{witnesses,func_eval,fml_captures}.blood` (3 files) |
| **`worker_wa1_s2_ffi`** | Source-only bulk edits (`FFI1–FFI13` + `H2`) | `pkg/calc_ffi/{exports_l1,exports_l2,exports_l3,engine,direct,table,formula_session,parts_entry,workbook,ffi_l1_tests,ffi_l2_tests,ffi_l3_branding_tests}.blood` + `pkg/calc_ffi/tests_c/{test_layout_assert,test_abi_full,loan_in_memory}.c` + `tools/parity-gate` |
| **`worker_wa1_s2_doc`** | Source-only bulk edits (`D1–D15` + `VwtWorkbookLiteralSheet`) | `pkg/calc_doc/{book_settings,edit,load_drawing,load_chart,load_chartex,load_filter,load_tables,load,load_sheet,load_external,load_review,load_scenario,load_conditional,load_sheet_names,save_controls,save_chart,save_chart_analysis,save_chart_cache,save_chart_create,save_chart_details,save_chart_font,save_chart_stored,save_filter,save_tables,save_template_merge,save_external_links,save_book_settings,save_conditional,save_conditional_bars,session_look,save_author,save_types,save_controls_edit,save,save_file_form,session,save_strings,save_sheet,save_structural}.blood` (39 prod) + `pkg/calc_doc/{vba_write_tests,drawing_save_tests,session_preserved_tests,acceptance_save_tests,d1_save_tests}.blood` (5 test) |

- **Wave S2 Disjointness Check:** `s2_engine`, `s2_ffi`, and `s2_doc` operate on strictly disjoint directories (`pkg/calc_engine` + `tools/parity_driver` vs `pkg/calc_ffi` + `tools/parity-gate` vs `pkg/calc_doc`). Intersection = `∅`.
- **`H3` Sync Docs (`docs/RUST_SYNC.md`, `docs/deviations/EXCEL_VS_RUST.md`, `docs/design/*-map.md`):** Applied cleanly during the Consolidated Test & Fix Pass / Phase D preparation after Wave S2 passes workspace check & test convergence.

---

## 5. Mandatory Preservation Guardrails — Deviations `#1–#6` (`EXCEL_VS_RUST.md`)

All **6 / 6** upstream Rust `DnaCalc` bugs logged in [`docs/deviations/EXCEL_VS_RUST.md`](../deviations/EXCEL_VS_RUST.md) were directly re-verified against `/home/antigravity/DnaCalc/DnaCalc` at `a9b172f498785559a47d425cad347145cf8f7a57`. **ALL 6 REMAIN UNFIXED UPSTREAM** and MUST be preserved intact per `AGENTS.md` §1.4:

| Dev # | Summary | Exact `$DNACALC_ROOT` Lines at `a9b172f4` | BloodCell Location (MUST PRESERVE) | Overlapping Sync Item(s) & Guardrail |
|---:|---|---|---|---|
| **#1** | `convert_notation` (`R1C1 -> A1`) fails on R1C1 trim-ranges with relative offsets (`selector.split(':')`) | `crates/calc-fml/src/reference/transform.rs:1735-1742` *(shifted from `1508-1515`)* | `pkg/calc_fml/ref_transform.blood:3114-3132` & `L3198` (`split_range_ends` at `L842`) | **F9** (`s1b_fml_a`): Keep `split_range_ends` and the R1C1 trim-range guard intact while adding `kept_at_the_edge`/`qualified_pair`/`Rect.pulled`/`stays`. |
| **#2** | `keep()` / `next_wave()` leak suspended `EvalContinuation` across spill rewaves | `crates/calc-engine/src/recalc.rs:7846-7937` (`next_wave`) & `7950-8024` (`keep`) | `pkg/calc_engine/recalc.blood` (`keep_circular()` & `next_wave()`) | **E1, E2, E4** (`s2_engine`): Integrate `work.settled.clear()`, `!work.held_through.contains(node)`, `work.seek(...)`, and `shared.placing()` WITHOUT dropping `work.suspended.remove(node)` / `work.local` / `work.kept` cleanup! |
| **#3** | `read_occupied` mutates `spill_anchor_read` / `iterative_reads` before flushing `BATCH = 256` buffer | `crates/calc-engine/src/read.rs:2084` (`BATCH`), `2115` (`formula_lookup`), `2124-2127` (`read_spill_anchor`) | `pkg/calc_engine/read.blood` (`live_read_area_runs`, deferred `pending_spill_anchor`, `ActiveAreaPrefix`/`live_trim_area_prefix`) | **E2, E8–E12** (`s2_engine`): Keep deferred `pending_spill_anchor` and `live_trim_area_prefix` untouched. |
| **#4** | Eager `WorkbookReader::overlays()` calls `self.overlay(at)` before row-major scan, leaking waits past early errors | `crates/calc-engine/src/read.rs:2434-2523` (`overlays`, `2515` `self.overlay(at)`), `3033` (`read_area`) | `pkg/calc_engine/read.blood` (`live_overlay_candidates_in` + lazy row-major `emit_gap_runs`) | **E9, E10, E11** (`s2_engine`): Keep lazy row-major `emit_gap_runs` completely untouched. |
| **#5** | `Observed::read_cell` omits terminal `CellRead::Missing` from `value_reads` | `crates/calc-engine/src/recalc.rs:8978-8982` | `pkg/calc_engine/read.blood` (`live_read_cell` / `stamp_areas` recording terminal non-pending `MissingInput(at)`) | **E8** (`s2_engine`): New `read_unfiled` (`recalc.rs:8994`) intentionally sets `read_past = true` WITHOUT recording into `value_reads`; keep `read_cell`'s Dev #5 terminal `MissingInput` recording strictly separate! |
| **#6** | `stage()` leaves stale pre-spill operands in `work.suspended` when `shared.iterates.is_some()` suppresses `ResultStamp` | `crates/calc-engine/src/recalc.rs:8607-8609` (`stage`) & `9569` (`iterates.is_some()`) | `pkg/calc_engine/recalc.blood` (`stage_result()` dropping pure non-async `work.suspended.remove(reader)` on `before != after`) | **E4** (`s2_engine`): New `came_before_spill` branch (`recalc.rs:8596-8606`) applies only when `is_evaluated(reader)` in `CalcScope.Range`; keep Dev #6's `work.suspended.remove(reader)` for parked readers! |

---

## 6. Deferred Items Table (Explicitly Out of Scope for Work Area 1)

| ID | Upstream Commits & Paths | Bucket | Deferral Target & Rationale |
|---|---|---|---|
| **C30** *(minus `CallPurpose`)* | `68b2288d5`, `8b7073e0f`, `abe0f904b`, `1e6a96e99`, `e44a87053` — `calc-func/src/udf.rs` (`BeyondArguments::HeldBack`, `exploring_function`, `is_exploring_function`, `UserFunctionContext::{purpose, hold_back}`, `RtdConnector::cells_moved`), `calc-func/tests/{compatibility_policy,integration}.rs`, 5 status `.tsv`/`.json` files | B3 | **Campaign 3 (`calc_host` / `calc_solver`):** Fast-calc / Goal Seek / Function Wizard / XLL host exploration surface (`CallPurpose` itself IS ported as **C-CP**). `compatibility_policy.rs` is a Rust-repo doc test. |
| **F17** *(minus `UserFunctionEffects.purpose`)* | `68b2288d5`, `8b7073e0f`, `c70e00dd4`, `c28135350`, `06a1d91de`, `50e112e68` — `calc-fml/src/eval/{allows.rs, slopes.rs}`, `UserFunctionEffects.beyond` | B3 | **Campaign 3 (`calc_solver` / `calc_host`):** Fast-calc / Gradients / Goal Seek taping (`Why`, `LocalSlopes`, `SlopeSource`, `BeyondArguments`). `UserFunctionEffects.{purpose, watching, asked, withholding}` ARE ported as **F-UFE**. |
| **D-ENG1** | `06a1d91de`, `c28135350`, `9c7c8c309` — `calc-engine/src/data_table/{fast_calc.rs, gradients.rs}` | B3 | **Campaign 3 (`calc_solver`):** Solver/Goal-Seek Jacobian & linearity taping (`SlopeSources`, `Total`, `Part`). |
| **D-FFI1..5** | `calc-hosting-ffi` (`dna_workbook_{open,save}*`, `dna_{member,class,release,allow_macros,read_files_with,give_file}`, `AutoValue`, `dotnet/`/`js/`/`python/`/`powershell/`/`vba/`/`wasm32`), `calc-formula-host/src/{rtd,session,shown,file,workbench_file}.rs` | B3 | **Campaign 3+ (`calc_host`, `calc_object_model`, `calc_formula_host`, language bindings):** Deferred L3 host/COM/VBA exports remain `DNA_NOT_MODELLED` / safe no-op after pointer/thread/UTF-16 checks. |
| **D16** | `436de9812`, `70edfe5a4` — `calc-doc/src/xlsb/back/mod.rs:448-490`, `calc-doc/src/save/mod.rs:1347-1434, 1554-1558` (XLSB `binary_changes`/`binary_parts` hunks); `calc-doc/src/xls/*` (`0` deltas) | B1 *(deferred)* | **Work Area 2 Chunk C2-4 (`xlsb/` BIFF12 & `xls/` BIFF5/7/8):** `BRT_SST_ITEM` unreferenced shared-string blanking and XLSB save wiring land cleanly when `xlsb/` is authored in Chunk C2-4. |

---

## 7. Purity Invariants, Execution Discipline & Exit Criteria

### 7.1 Zero-Compromise Purity Invariants
1. **Pure packages (`caps: []`, `0` `ffi`, `0` `unsafe` in `.blood`, `0` `std.Unsafe`, `0` system `libm`):** `calc_value`, `calc_soft87`, `calc_syntax`, `calc_func`, `calc_fml`, `calc_engine`, `calc_ovba_api`, `calc_xml`, `calc_doc_model`, `calc_doc`.
2. **Static archive isolation:** `libdnacalc.a` MUST retain `bridge_syms=0` (no `calcvba_bridge` / `bc_ovba_*` / `bc_cfb_*` symbols).
3. **Read-only oracle:** `$DNACALC_ROOT` (`/home/antigravity/DnaCalc/DnaCalc`) stays strictly read-only at `a9b172f498785559a47d425cad347145cf8f7a57` (`DNACALC_DIRTY=0`). All Cargo build artifacts stay inside `BloodCell/target/`.
4. **Git hygiene:** Never stage `.agents/teamwork/`, `.teamwork/`, `target/`, or `__pycache__/`.

### 7.2 Bulk-Edit-First, Test-After Discipline & 3-Worktree Build Lock (`docs/PROCESS.md` §3.1 & §4)
- **3-Worktree Safety Rule (All Heavy Builds & Tests):** Wrap every heavy `blood build --release`, `blood test`, `cargo build --release`, `cargo test`, `cargo update`, and `cargo fetch` invocation across all waves and passes with `flock /tmp/bloodcell-build.lock` (and `RUSTC_WRAPPER=sccache` for Cargo commands) to prevent multi-worktree contention on `/opt/cargo` and `.blood-cache`.
- **During Waves S1a, S1b, and S2:** Workers perform source-only edits and run **NO** full or unrelated test suites mid-wave. Only the designated Warm Wave Barrier Holder runs fast scoped `blood check pkg/<active> --all-errors` and `blood lint pkg/<active>` once all peers in that wave finish their edits!
  - **Wave S1a Online Bridge Cache Prerequisite (`worker_wa1_s1a_core`, B1/H1):** Immediately after bumping `tools/bridges/calcvba-bridge/Cargo.toml` to `rev = "8f658e997e963073a7bb6821623e1382539bc5af"`, `worker_wa1_s1a_core` FIRST runs an online Cargo refresh under the global lock:
    - `flock /tmp/bloodcell-build.lock env CARGO_HOME=/opt/cargo RUSTC_WRAPPER=sccache cargo update -p calcvba-ovba --manifest-path tools/bridges/calcvba-bridge/Cargo.toml`
    - `flock /tmp/bloodcell-build.lock env CARGO_HOME=/opt/cargo RUSTC_WRAPPER=sccache cargo fetch --manifest-path tools/bridges/calcvba-bridge/Cargo.toml`
    - Verify `git -C /opt/cargo/git/db/calcvba-348068a480d10b0f diff --stat 7b168006..8f658e99 -- crates/calcvba-ovba` produces empty output (`0` deltas), populating `/opt/cargo/git/db/calcvba-348068a480d10b0f` and regenerating `tools/bridges/calcvba-bridge/Cargo.lock` BEFORE any `--offline` builds/tests or `./tools/parity-gate`.
- **Post-Wave-S2 Consolidated Test & Fix Pass:**
  1. Run offline Rust bridge test (after B1's online fetch/lockfile refresh): `flock /tmp/bloodcell-build.lock env CARGO_HOME=/opt/cargo RUSTC_WRAPPER=sccache cargo test --offline --manifest-path tools/bridges/calcvba-bridge/Cargo.toml --target-dir target/rust-bridges`.
  2. Run fast `--dev --failed -x` package tests under `flock /tmp/bloodcell-build.lock` across touched Blood packages (`calc_value`, `calc_soft87`, `calc_syntax`, `calc_doc_model`, `calc_func`, `calc_fml`, `calc_engine`, `calc_ffi`, `calc_doc`) and fix any failures cleanly.
  3. Rebuild `parity-driver-rust` against `a9b172f4` (`flock /tmp/bloodcell-build.lock env CARGO_HOME=/opt/cargo RUSTC_WRAPPER=sccache cargo build --release --offline ...`), `target/blood/parity_driver`, `libdnacalc.so`, `libdnacalc.a`, `dnacalc_blood.h`, and `dnacalc` on Blood `v0.0.30` (under `flock /tmp/bloodcell-build.lock`).
  4. Apply **H3** (`docs/RUST_SYNC.md` → `a9b172f4` / `CalcVBA@8f658e99`, `docs/deviations/EXCEL_VS_RUST.md` updated upstream lines + Deviation `#1` BloodCell lines `ref_transform.blood:3114-3132` & `L3198`, `docs/design/*-map.md`).

### 7.3 Collapsed Parallel Phase C Verification & Lean Phase D Commit (`BLOOD_NO_VERDICT_CACHE=1`)
1. **Single Parallel Wave C1:**
   - **Gate Reviewer** *(sole serialized `blood test` owner)* runs the authoritative uncached gates ONCE:
     - `BLOOD_NO_VERDICT_CACHE=1 ./tools/parity-gate --milestone chunk5` (**`23/23 PASS`**, `52/52 dna_* + 5/5 dnacalc_rt_*`, `0` leaks, `10/10 C11`, `0` diffs across all 5 AMD corpora + `558/558` Intel silicon + `1,000/1,000` `engine-dag-fuzz` + `8/8` S1–S8).
     - `BLOOD_NO_VERDICT_CACHE=1 ./tools/parity-gate --milestone c2-3` (**`13/13 PASS`**, `xml-diff 118/118 0d`, `doc-model-diff 8/8 0d`, `ovba-diff 41/41 0d`, `doc-open-diff 115/115 0d`, `doc-roundtrip-diff 108/108 0d ok=107`, `libdnacalc.a bridge_syms=0`).
     - `BLOOD_NO_VERDICT_CACHE=1 ./tools/parity-gate --self-test` (**`PASS`**, verifying harness & `52`-symbol / `Cargo.lock` watch changes fail closed on planted faults).
   - **Read-Only Code Reviewer** (`--read-only-store`) verifies all 116 items, Deviations `#1–#6` preservation, `caps: []` / `0` `unsafe` / `0` `libm`, and zero lint warnings/errors in parallel.
   - **Read-Only Challengers** probe pre-built `target/blood/parity_driver` and `target/rust-oracle/release/parity-driver-rust` on new `a9b172f4` edge cases (UTF-16 `FILTERXML`, `ErrorWithReason`, `dna_convert`, `dna_engine_free`/`dna_workbook_close` `int32_t`, `SortedKey`/`taken_in`, unreferenced `<si>` blanking, iterative seek-before-sweep 20k chain, `holds_a_cell` bounding box) in parallel (Max 2 discovery iterations; frozen corpus on Iter 2+).
2. **Non-Skippable Forensic Auditor:** Verifies verbatim uncached gate totals, binary freshness, anti-hardcoding, `libdnacalc.a` `bridge_syms=0`, `52/52 dna_*` symbol parity, and `DNACALC_DIRTY=0`.
3. **Lean Phase D Commit & Push:** Run `BLOOD_NO_VERDICT_CACHE=1 bash ./tools/parity-stop-hook.sh` (`< 10s`, `< 1,500` chars, `EXIT=0`) — do NOT duplicate the full `--milestone` gates — explicitly stage touched files only, commit cleanly, and push to `origin/main` before starting Introspection Round #1.
