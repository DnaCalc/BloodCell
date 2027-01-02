# `calc_session_types` (`pkg/calc_session_types`) — Rust ↔ BloodCell Sync Map

- **Status:** Implemented & Verified (Phase C1)
- **Synced Rust Baseline (`$DNACALC_ROOT`, strictly read-only):** `DnaCalc/DnaCalc` @ `a9b172f498785559a47d425cad347145cf8f7a57` (`master`, pinned for Phase C1; never modified)
- **Upstream Rust Crate:** `$DNACALC_ROOT/crates/calc-session-types/` (`10` `.rs` files in `src/`, `1,969` LOC, `7` unit tests, `0` integration tests)
- **Blood Toolchain:** `v0.0.30` (`#b47e811c`, store vintage `#0a10e4f8`)
- **Workspace Dependencies:** `calc_value`, `calc_syntax` (`caps: []`, `test_caps: []`, zero `ffi`, zero `unsafe`)
- **Companion Pre-Code Audit:** [`docs/design/calc_session_types-audit.md`](calc_session_types-audit.md)
- **Diff Command for Future Syncs:**
  ```bash
  git -C "$DNACALC_ROOT" log a9b172f498785559a47d425cad347145cf8f7a57..HEAD -- crates/calc-session-types/
  ```

---

## 1. File-by-File Mapping (`crates/calc-session-types/` → `pkg/calc_session_types/`)

| # | Upstream Rust File (`$DNACALC_ROOT/crates/calc-session-types/`) | LOC | Tests | BloodCell Destination (`pkg/calc_session_types/`) | Role & Structural Notes |
|---:|---|---:|---:|---|---|
| 1 | `Cargo.toml` | 19 | 0 | `pkg/calc_session_types/package.blood` | `caps: []`, `test_caps: []`, deps: `calc_value`, `calc_syntax`; drops `serde` crate (uses `std.Json`/`std.json`) and `wasm-bindgen-test` (**B3-3**). |
| 2 | `src/lib.rs` | 23 | 0 | *(flat `namespace calc_session_types`)* + `json_wire.blood` | Flat namespace exports all public symbols directly (**B3-4**); `json_wire.blood` provides `F64x6`, `char` JSON helpers, newtype-variant helpers, and `AnchorId`/`DocId`/`NoteId` wire codecs (string-keyed sorted maps use Blood `v0.0.30`'s native `impl std.Json for std.BTreeMap<str, T>`). |
| 3 | `src/address.rs` | 87 | 1 | `pkg/calc_session_types/address.blood` | `trait SheetNames`, `cell`, `area`, `local_area`, `address`, plus forwarding helpers `column_letters`, `parse_address`, `quoted_sheet` from `calc_value`. |
| 4 | `src/grid.rs` | 92 | 0 | `pkg/calc_session_types/grid.blood` | `Key`, `Sheet`, `Direction`, `Area`, `expand_for_merges`, plus custom JSON-array `impl std.Json` for `Key`/`Sheet`/`Area`. |
| 5 | `src/history.rs` | 206 | 0 | `pkg/calc_session_types/history.blood` | `WorkbookId`, `Revision`, `CalcGeneration`, `WatchId`, `EntryId`, `Stamp`, `ChangeKind`, `Origin`, `Reversibility`, `HistoryEntry`, `UnitId`, `BorderStroke`, `BorderSide`, `FillAcross`, `SubtotalFunction`, `FillHandleChoice`. |
| 6 | `src/metrics.rs` | 539 | 2 | `pkg/calc_session_types/metrics.blood` | `Sizes`, `GridMetrics`, `ColumnBand`, `RowBand`, `SheetBands`, `sheet_metrics`, `TurnedText`, `normal_label_advance`. |
| 7 | `src/print.rs` | 410 | 1 | `pkg/calc_session_types/print.blood` | `MAX_PRINT_PAGES`, `MAX_PRINT_CELLS`, `PrintLimits`, `PageBreak`, `PageSettings`, `PageSetupChange`, `PageSetupState`, `PrintRegion`, `PrintPage`, `PrintPlan`, `PlanBreaks`, `HeaderRun`, `HeaderContext`, `header_runs`, `page_header`. |
| 8 | `src/source_address.rs` | 286 | 0 | `pkg/calc_session_types/source_address.blood` | `trait AddressBook`, `Notation`, `AddressError`, `SourceRef.parse`, `SourceRef.display`. |
| 9 | `src/style_parts.rs` | 12 | 0 | `pkg/calc_session_types/style_parts.blood` | `StyleParts` (6 boolean flags). |
| 10 | `src/target.rs` | 123 | 0 | `pkg/calc_session_types/target.blood` | `ViewId`, `NameScope`, `TablePart`, `SourceRef`, `ViewItemRef`, `SheetBoundary`, `LimitedKey`, `Target`, `Bound`, `Selection`, `SelectionCause`, with custom `serde_json`-exact `impl std.Json`. |
| 11 | `src/text_split.rs` | 191 | 3 | `pkg/calc_session_types/text_split.blood` | `SPLIT_REPLACES`, `TextSplit`, `SplitColumn`, `DateOrder` (`ALL`, `read`), with custom `serde_json`-exact `impl std.Json`. |
| 12 | Inline `#[cfg(test)]` modules (`address`, `metrics`, `print`, `text_split`) | *(7 tests)* | 7 | `pkg/calc_session_types/session_types_tests.blood` | All `7` ported upstream unit tests + JSON wire round-trip & `SourceRef` parse/display tests. |
| | **Total (`src/` `.rs` files)** | **1,969** | **7** | **`10` production `.blood` files + `1` test file** | **100% module coverage, `0` dropped symbols** |

---

## 2. Key Symbol-by-Symbol Mapping & Wire Layout

| Rust Symbol (`calc_session_types::*`) | BloodCell Symbol (`calc_session_types.*`) | Wire / Behavioral Contract |
|---|---|---|
| `grid::{Key, Sheet, Direction, Area, expand_for_merges}` | `Key`, `Sheet`, `Direction`, `Area`, `expand_for_merges` | `Key`/`Sheet`/`Area` custom `impl std.Json` as JSON arrays; `expand_for_merges` loops to fixpoint. |
| `address::{SheetNames, cell, area, local_area, address, column_letters, parse_address, quoted_sheet}` | `trait SheetNames`, `cell`, `area`, `local_area`, `address`, `column_letters`, `parse_address`, `quoted_sheet` | Missing sheet returns `"(no sheet)"`; single-cell `local_area` omits `:last`. |
| `history::{WorkbookId, Revision, CalcGeneration, WatchId, EntryId, UnitId}` | `@derive(Copy, Eq, Ord, Hash, Show, std.Json) @std.Json(transparent)` structs | Transparent `u64` JSON encoding; `counter!` macro expanded explicitly (**B3-1**). |
| `history::{Stamp, ChangeKind, Origin, Reversibility, HistoryEntry, BorderStroke, BorderSide, FillAcross, SubtotalFunction, FillHandleChoice}` | Matching structs/enums with `@derive(std.Json)` | `SubtotalFunction.{ALL, label, word, code}` preserves `1..=11` and `"StdDevp"`/`"Varp"`. |
| `target::{ViewId, NameScope, TablePart, SourceRef, ViewItemRef, SheetBoundary, LimitedKey, Target, Bound, Selection, SelectionCause}` | Matching structs/enums + custom `impl std.Json` on `NameScope`, `SourceRef`, `ViewItemRef`, `Target`, `Bound` | Foreign `calc_syntax.{AnchorId, DocId, NoteId}` encoded as lowercase UUID strings via `json_wire.blood`; 1-tuple enum variants serialize as `{"Tag": val}`. |
| `source_address::{AddressBook, Notation, AddressError}` + `SourceRef::{parse, display}` | `trait AddressBook`, `Notation`, `AddressError`, `SourceRef.parse`, `SourceRef.display` | Exact precedence (`obj:` → quoted sheet → `#` spill → A1/R1C1 areas → `"..."` object → `Sheet!` → defined name → table selector → `RequiresResolution`). |
| `metrics::{Sizes, GridMetrics, ColumnBand, RowBand, SheetBands, sheet_metrics, TurnedText, normal_label_advance}` | Matching structs/functions (`SheetBands` owns slices/`Vec`, zero lifetime params) | Exact OOXML width/height formulas, `rest_hidden`, `scaled_for_display` per-band rounding before prefix sums, 672-case `TurnedText`, ASCII advance table. |
| `print::{MAX_PRINT_PAGES, MAX_PRINT_CELLS, PrintLimits, PageBreak, PageSettings, PageSetupChange, PageSetupState, PrintRegion, PrintPage, PrintPlan, PlanBreaks, HeaderRun, HeaderContext, header_runs, page_header}` | Matching constants/structs/functions (`PageSettings.{sections, headers}` use native `std.BTreeMap<str, T>`, `PrintPlan.margins: F64x6`) | Exact `&` header/footer parser (incl. `&K` theme/tint HSL math & `"(dc-971p.57)"`), PB1 `breaks_text`, printout-index even/odd rule in `page_header`. |
| `text_split::{SPLIT_REPLACES, TextSplit, SplitColumn, DateOrder}` | Matching const/enums with `kebab-case` custom `impl std.Json` | `Option<char>` qualifier serialized as 1-char JSON string / `null`; `DateOrder.read` 1930–2029 pivot & leap-year check. |
| `style_parts::StyleParts` | `@derive(Copy, Eq, Show, std.Json) pub struct StyleParts` | 6 boolean flags. |

---

## 3. Complete Upstream Test → BloodCell Test Inventory (`7` Unit Tests)

| # | Rust Test Function | Upstream File | Exact Invariants Verified | BloodCell Target (`session_types_tests.blood`) |
|---:|---|---|---|---|
| 1 | `sheet_names_that_need_quotes_are_quoted` | `src/address.rs` | `cell`/`area`/`address` quoting for plain sheets, spaces, single-quote doubling, cell-like names, missing sheet `"(no sheet)"`. | `test "address sheet names that need quotes are quoted"` |
| 2 | `dc_pybuk__rows_a_sheet_does_not_name_take_no_room_where_they_are_hidden` | `src/metrics.rs` | `Sizes` with `rest_hidden = true` gives unnamed bands `0.0` height, exact `start`/`band_at`/`visible`. | `test "dc-pybuk unnamed rows take no room when rest_hidden"` |
| 3 | `dc_2y7n7__only_the_rows_that_show_count_in_a_window` | `src/metrics.rs` | `GridMetrics.{shown_rows, count_rows, row_after}` skips zero-height hidden rows accurately. | `test "dc-2y7n7 only shown rows count in window"` |
| 4 | `headers_decode_fields_styles_escaped_ampersands_and_refuse_missing_pictures` | `src/print.rs` | `header_runs` `&L/&C/&R`, `&&`, `&P±N`, `&N/&A/&F/&D/&T`, styles `&B/&I/&U/&E/&S/&X/&Y`, `&"font,style"`, `&K` hex & theme tint, `&size`, `&G` picture & `"(dc-971p.57)"` error, `page_header` even/odd index. | `test "print headers decode fields styles escaped ampersands and refuse missing pictures"` |
| 5 | `a_text_is_cut_at_its_delimiters_outside_the_qualifier` | `src/text_split.rs` | `TextSplit.Delimited` qualifier at field start, doubled qualifier escape, `join` consecutive delimiters. | `test "text_split delimited cuts outside qualifier"` |
| 6 | `a_fixed_width_text_is_cut_after_so_many_characters` | `src/text_split.rs` | `TextSplit.Fixed` character-width slicing, trimming, and `lined_up` break inference. | `test "text_split fixed width cuts after character offsets"` |
| 7 | `a_date_is_read_in_the_order_given` | `src/text_split.rs` | `DateOrder.read` across `MDY`/`DMY`/`YMD`/`MYD`/`DYM`/`YDM`, 6/8-digit run-together, 1930–2029 pivot, leap years. | `test "text_split date is read in the order given"` |

Plus BloodCell-added wire-parity tests in `session_types_tests.blood`:
- `test "json wire round trip matches serde_json for tuple structs newtype variants and foreign ids"`
- `test "source_address parse and display round trip a1 r1c1 whole bands spills objects names and tables"`
- `test "expand_for_merges loops to fixpoint on chained overlapping merges"`

---

## 4. Intentional Blood-Native Structural Differences & Future Sync Rules

| Upstream Rust Pattern | BloodCell Equivalent | Future Sync Translation Rule |
|---|---|---|
| `counter!` macro for 64-bit IDs | Explicit `@std.Json(transparent)` structs in `history.blood` | Add any new counter ID as a 3-line `@std.Json(transparent)` struct. |
| `#[derive(Serialize, Deserialize)]` on tuple structs & 1-tuple enum variants | Custom `impl std.Json` using `json_wire.blood` | Any new tuple variant added to `NameScope`/`SourceRef`/`Target`/`SplitColumn` MUST update its custom `impl std.Json` to preserve `{"Tag": val}` wire format. |
| `[f64; 6]` in `PrintPlan`; `BTreeMap<String, T>` in `PageSettings` | `F64x6` wrapper struct in `json_wire.blood` + native `std.BTreeMap<str, T>` (`impl std.Json` in `v0.0.30`) | Same 6-element JSON array and lexicographically sorted JSON object keys on the wire. |
| `SheetBands<'a>` / `HeaderContext<'a>` lifetimes | Owned `Vec` / slice fields | Translate new fields 1:1 without lifetime annotations. |
| `crates/calc-session-types/src/lib.rs` re-exports | Flat `namespace calc_session_types` | New `pub` items become directly visible under `calc_session_types.*`. |
