# Rust ↔ BloodCell Sync Map — `pkg/calc_value`

- **BloodCell package:** `pkg/calc_value` (`namespace calc_value`, `caps: []`, `deps: []`, WASM32-clean, zero `unsafe`)
- **Synced Rust crate(s):**
  - `$DNACALC_ROOT/crates/calc-value/` (complete crate)
  - `$DNACALC_ROOT/crates/calc-func/src/processor.rs` (`Processor`, `ProcessorUnavailable`)
- **Synced Rust commit:** `a9b172f498785559a47d425cad347145cf8f7a57` (`master`, `2027-01-02`; synced from `df269046` / `487f6c21` / `278a68fb` / `77ec2d12`)
- **Blood toolchain:** `v0.0.30`
- **Status:** Approved, Implemented (Chunk 1), & Verified Synced at `a9b172f4` (Work Area 1b Wave S1a **V1**).
- **Diff command for future syncs:**
  ```bash
  git -C "$DNACALC_ROOT" log a9b172f498785559a47d425cad347145cf8f7a57..HEAD -- \
    crates/calc-value crates/calc-func/src/processor.rs
  ```

---

## 1. File-by-File Mapping

| Rust Source (`$DNACALC_ROOT`) | BloodCell File (`BloodCell/pkg/calc_value/`) | Notes |
|---|---|---|
| `crates/calc-value/Cargo.toml` | `package.blood` | `name: "calc_value"`, `version: "0.1.0"`, `caps: []`, `deps: []`. Registered in root `workspace.blood`. |
| `crates/calc-value/src/lib.rs` | `lib.blood` | Public facade helpers (`COPY_LIMIT`, `matrix_shape`, `stored_axis_size`, `stored_axis_size_with_digit_width` with `409.5` max row height per `57ef514a1`). All `.blood` files in `pkg/calc_value` share `namespace calc_value`, so `pub` symbols are automatically exported at package root without re-export boilerplate. |
| `crates/calc-value/src/id.rs` | `id.blood` | `IdError`, `GenerationalId` trait, `IdAllocator<T>`, `WorkbookId`, `SheetId`, `NameId`, `TableId`, `NodeId`, `NameScope`, `NameKey`. |
| `crates/calc-value/src/grid.rs` | `grid.blood` | `MAX_ROWS`, `MAX_COLUMNS`, `GridError`, `CellKey`, `GridArea` (incl. `joined`/`join_all` per `3ea7122ac`), `Selection`. |
| `crates/calc-value/src/numeric.rs` + `crates/calc-func/src/processor.rs` | `numeric.blood` | `NumericTargetId`, `ProcessorModel`, `NumericMode`, `BackendKind`, `Processor` (Apple Silicon `Default -> Intel` via `default_mode` per `7a73098d0`), `ProcessorUnavailable`. Canonical owner imported by `calc_soft87`, `calc_x87_hw`, `calc_func`, `calc_engine`, `calc_ffi`, and `parity_driver`. |
| `crates/calc-value/src/same_bits.rs` *(new in `f5bf73c9c`)* | `same_bits.blood` | Deterministic cross-arch `f64_larger`, `f64_smaller`, `f64_whole_power` (first-operand tie-break on `-0.0`/`+0.0`, non-NaN preference, `i32::MIN` safe repeated squaring). |
| `crates/calc-value/src/value.rs` | `value.blood` | `EXCEL_TEXT_MAX_UTF16_CODE_UNITS`, `WorksheetErrorCode`, `ExcelText`, `ArrayShape`, `CalcArray`, `ReferenceError`, `ReferenceLike`, `CallableArityShape`, `CallableHandle`, `CallableValue`, `UnreadWorkId`, `ImageFormat`, `ImageValue`, `CubeValue`, `CoreValue`, `CalcValue` (incl. `is_plain`, and **V1** `ValueMetadata.ErrorWithReason`, `CalcValue.{error_with_reason, is_error_with_reason}` transparent in `Eq` and distinct in `representation_eq`). |
| `crates/calc-value/src/address.rs` | `address.blood` | `column_letters`, `parse_address`, `quoted_sheet` (added in C2-1). |
| `crates/calc-value/src/case_folding.rs` | `case_folding.blood` | Unicode 15.0.0 `C`+`S` simple fold (202 runs / 1,454 rows) & `C`+`F` full fold (104 rows), `unicode_simple_case_fold`, `push_full_fold`. |
| `crates/calc-value/src/combining_marks.rs` | `combining_marks.blood` | Unicode 15.0.0 `Mn`+`Mc` (313 ranges), Unicode 15.1.0 `Mn` (346 ranges), Unicode 15.1.0 `Pc` (6 ranges), `is_combining_mark`, `is_nonspacing_mark`, `is_connector_punctuation`. |
| `crates/calc-value/src/name_case.rs` | `name_case.blood` | `fold_workbook_name`, `workbook_names_equal`, `fold_defined_name`, `defined_names_equal`, `fold_parameter_name`, `parameter_names_equal`. |
| Inline `#[cfg(test)] mod tests` across all tested Rust files | `calc_value_tests.blood` | Isolated into Blood's automatic test batch (`*_tests.blood`), porting all upstream unit tests plus Wave R1 (`SameBits`, `default_mode`, `409.5`, `joined`/`join_all`, `is_plain`) & wire-conversion tests. |

---

## 2. Constants Mapping

| Rust Constant & Location | Value & Type | BloodCell Constant & File |
|---|---|---|
| `grid::MAX_ROWS` (`grid.rs:10`) | `1_048_576u32` | `pub const MAX_ROWS: u32 = 1_048_576u32` (`grid.blood`) |
| `grid::MAX_COLUMNS` (`grid.rs:13`) | `16_384u32` | `pub const MAX_COLUMNS: u32 = 16_384u32` (`grid.blood`) |
| `lib::COPY_LIMIT` (`lib.rs:116`) | `1_048_576u64` (`MAX_ROWS as u64`) | `pub const COPY_LIMIT: u64 = 1_048_576u64` (`lib.blood`) |
| `value::EXCEL_TEXT_MAX_UTF16_CODE_UNITS` (`value.rs:16`) | `32_767usize` | `pub const EXCEL_TEXT_MAX_UTF16_CODE_UNITS: u64 = 32_767u64` (`value.blood`) |
| `case_folding::SIMPLE_FOLD_RUNS` (`case_folding.rs:100`) | 202 runs (1,454 `C`+`S` rows) | `SIMPLE_START/END: [u32; 202]`, `SIMPLE_STRIDE: [u8; 202]`, `SIMPLE_DELTA: [i32; 202]` (`case_folding.blood`) |
| `case_folding::FULL_FOLDS` (`case_folding.rs:304`) | 104 `F` rows (3-u32 padded) | `FULL_FROM: [u32; 104]`, `FULL_TO0/TO1/TO2: [u32; 104]` (`case_folding.blood`) |
| `combining_marks::COMBINING_MARK_RANGES` (`combining_marks.rs:55`) | 313 `(low, high)` ranges | `COMBINING_LO/HI: [u32; 313]` (`combining_marks.blood`) |
| `combining_marks::NONSPACING_MARK_RANGES` (`combining_marks.rs:193`) | 346 `(low, high)` ranges | `NONSPACING_LO/HI: [u32; 346]` (`combining_marks.blood`) |
| `combining_marks::CONNECTOR_PUNCTUATION_RANGES` (`combining_marks.rs:289`) | 6 `(low, high)` ranges | `CONNECTOR_LO/HI: [u32; 6]` (`combining_marks.blood`) |

---

## 3. Type & Function Mapping

### 3.1 `id.rs` → `id.blood`
| Rust Symbol | BloodCell Symbol | Structural Difference (if any) |
|---|---|---|
| `IdError::{Exhausted, NotLive}` | `pub enum IdError { Exhausted, NotLive }` | Used with `fails { IdError }`. |
| `WorkbookId`, `SheetId`, `NameId`, `TableId`, `NodeId` | Identical names, `@derive(Copy, Eq, Ord, Hash, Show)` | Implement `GenerationalId` trait instead of `macro_rules!`. Exact `slot() -> u32`, `generation() -> u32`, `from_parts(u32, u32) -> Self`. |
| `IdAllocator<T>` (`new`, `slot_count`, `next_id`, `issue`, `release`, `is_live`) | `pub struct IdAllocator<T>` + `impl` methods | Plain affine struct (non-`Copy`; Critic Advisory A2: structurally `Clone` in Blood `0.0.25` with explicit doc warning against cloning), no `PhantomData`. `slot_count() -> u64`. `next_id`/`issue` `fails { IdError }`; `release` `fails { IdError }`. Includes package-private `id_allocator_set_limit_for_test` & `id_allocator_set_slot_generation_for_test` helpers for unit tests. |
| `NameScope::{Workbook, Sheet(SheetId)}` | `pub enum NameScope { Workbook, Sheet { sheet: SheetId } }` | `@derive(Copy, Eq, Ord, Hash, Show)`; tag order preserves `Workbook < Sheet`. |
| `NameKey { scope, folded }` + `NameKey::new` | `pub struct NameKey { pub scope: NameScope, pub folded: str }` + `NameKey.new` | Exact `fold_defined_name` normalization. |

### 3.2 `grid.rs` → `grid.blood`
| Rust Symbol | BloodCell Symbol | Structural Difference (if any) |
|---|---|---|
| `GridError::{RowOutOfRange(u32), ColumnOutOfRange(u32), SheetMismatch { first, last }}` | `pub enum GridError { RowOutOfRange { row: u32 }, ColumnOutOfRange { column: u32 }, SheetMismatch { first: SheetId, last: SheetId } }` | Used with `fails { GridError }`. Manual `Show` matches exact Rust `Display` strings. |
| `CellKey` (`new`, `sheet`, `row`, `column`) | `pub struct CellKey` (`new` `fails { GridError }`, `sheet`, `row`, `column`) | `@derive(Copy, Eq, Ord, Hash, Show)`. Private fields; orders by `(sheet, row, column)`. |
| `GridArea` (`new`, `cell`, `full_sheet`, `sheet`, `first`, `last`, `row_count`, `column_count`, `cell_count`, `intersection`, `subtract`, `contains`) | `pub struct GridArea` (identical method names) | `@derive(Copy, Eq, Hash, Show)`. `cell_count() -> u64`. `new` `fails { GridError }`. |
| `Selection { active, areas }` + `Selection::cell` | `pub struct Selection { pub active: Option<CellKey>, pub areas: Vec<GridArea> }` + `Selection.cell` | `@derive(Eq, Show, Default)`. |

### 3.3 `numeric.rs` + `calc-func/src/processor.rs` → `numeric.blood`
| Rust Symbol | BloodCell Symbol | Structural Difference (if any) |
|---|---|---|
| `NumericTargetId` (`new`, `excel_build`, `channel`, `compatibility`, `environment`) | `pub struct NumericTargetId` (identical methods) | Stores `str` fields directly (no `Arc<str>`). `new` returns `Option<NumericTargetId>`. |
| `ProcessorModel::{Intel, Amd}` | `pub enum ProcessorModel { Intel, Amd }` | `@derive(Copy, Eq, Hash, Show)`. |
| `NumericMode::{Fast, Model(ProcessorModel), Exact(NumericTargetId)}` + `target()` | `pub enum NumericMode { Fast, Model { model: ProcessorModel }, Exact { target: NumericTargetId } }` + `target()` | `@derive(Eq, Hash, Show)` + `impl std.Default` returning `.Fast`. |
| `calc_func::processor::Processor::{Default, This, Intel, Amd}` | `pub enum Processor { Default, This, Amd, Intel }` | Placed in `calc_value` so all lower/upper crates (`calc_soft87`, `calc_x87_hw`, `calc_func`, `calc_engine`, `calc_ffi`, `parity_driver`) share one definition. `@derive(Copy, Eq, Hash, Show)` + `impl std.Default` returning `.Default`. |
| `calc_func::processor::ProcessorUnavailable` | `pub struct ProcessorUnavailable` | `@derive(Copy, Eq, Show)` with exact message string (`"This build cannot calculate with the machine's own x87 instructions"`). |
| `Processor::{numeric_mode, in_use}` | `BackendKind::{Hard, HybridAmd, HybridIntel, SoftAmd, SoftIntel}` + `Processor.in_use_for(mode, backend)` + `Processor.numeric_mode_for(self, backend) fails { ProcessorUnavailable }` | Pure backend-parameterized logic in `calc_value` (`Hard => .This`, `HybridIntel \| SoftIntel => .Intel`, `HybridAmd \| SoftAmd => .Amd`); `calc_func` (Chunk 2) supplies `active_backend()` for zero-arg `Processor::numeric_mode`/`in_use`. |

### 3.4 `value.rs` → `value.blood`
| Rust Symbol | BloodCell Symbol | Structural Difference (if any) |
|---|---|---|
| `WorksheetErrorCode` (14 variants, `excel_spelling`, `all`) | `pub enum WorksheetErrorCode` (exact 14 variants, `excel_spelling`, `all`, plus `from_excel_spelling`) | `@derive(Copy, Eq, Hash, Show)`. Shared directly with `calc_syntax` and `calc_soft87`. |
| `ExcelText` (`from_utf16_code_units`, `from_interop_assignment`, `len_utf16_code_units`, `utf16_code_units`, `to_string_lossy`, `has_dangling_high_surrogate_tail`) | `pub struct ExcelText { units: Vec<u16> }` (identical methods) | Uses `Vec<u16>` + `std.utf16.{utf8_to_utf16, utf16_to_utf8_lossy, is_high_surrogate}`. |
| `ArrayShape { rows, cols }` + `cell_count` | `pub struct ArrayShape { pub rows: u64, pub cols: u64 }` + `cell_count() -> Option<u64>` | Uses `u64` (Blood's native length type) + `std.u64.checked_mul`. |
| `ArrayExposure` (`Ordinary`, `Boxed`, `ValueBoxed`, `OverBox`) | `enum ArrayExposure` (identical 4 variants) | Identical semantics; `is_boxed()` matches `Boxed \| ValueBoxed`. |
| `CalcArray` (`new`, `with_cells`, `from_scalar`, `holds_references`, `from_rows`, `shape`, `shown_as_spill`, `boxed`, `is_boxed`, `value_boxed`, `is_value_boxed`, `over_box`, `is_over_box`, `ordinary`, `holds_arrays`, `cell_count`, `get`, `row_slice`, `iter_row_major`, `representation_eq`) | `pub struct CalcArray` (identical methods; `cells_view() -> [CalcValue]` replaces `iter_row_major`) | Owns `Vec<CalcValue>`. Uses Blood `0.0.25` built-in structural `.clone()` (Critic Advisory A1: zero `impl std.Clone`). `Eq` matches shape + exposure + cells. |
| `ReferenceError::{NoAreas, SheetMismatch { first, other }}` | `pub enum ReferenceError { NoAreas, SheetMismatch { first: SheetId, other: SheetId } }` | Used with `fails { ReferenceError }`. |
| `ReferenceLike` (`cell`, `area`, `is_cell`, `picked`, `as_area`, `from_areas`, `three_d`, `sheet`, `spans_sheets`, `areas`, `area_count`) | `pub struct ReferenceLike` (identical methods + `area_at(i)`) | Inline `[GridArea; 1]` for `OneCell`/`One`, `Vec<GridArea>` for `Many`. Custom `Eq`/`Hash` compare `areas` only (ignoring `OneCell` vs `One`). |
| `CallableArityShape { min, max }` (`exact`, `range`, `accepts`) | `pub struct CallableArityShape { pub min: u64, pub max: u64 }` | `@derive(Copy, Eq, Hash, Show)`. |
| `trait OpaqueCallable` + `Arc<dyn OpaqueCallable>` | `pub struct CallableHandle { pub id: u64 }` | **Intentional Blood-native replacement** (Bucket 2.2): Blood `0.0.25` has no `dyn` trait objects and `Shared` is linear. `calc_fml` allocates handles in its closure arena. |
| `CallableValue` (`new`, `arity`, `summary`, `handle`) | `pub struct CallableValue` (identical methods, `handle: CallableHandle`) | Custom `Eq`: `a.arity == b.arity && a.handle == b.handle` (ignores `summary`). |
| `Arc<dyn Any + Send + Sync>` in `ValueMetadata::Unread` | `pub struct UnreadWorkId { pub id: u64 }` | **Intentional Blood-native replacement** (Bucket 2.3): `calc_fml` stores `Deferred` work in an arena keyed by `UnreadWorkId`. |
| `ImageFormat` (7 variants, `sniff`, `extension`, `content_type`) | `pub enum ImageFormat` (identical) | `@derive(Copy, Eq, Hash, Show)`. |
| `ImageValue` + `picture` | `pub struct ImageValue` + `picture` | Custom `Eq`/`Hash` with `size_bits` normalization (`-0.0 == 0.0`, all NaNs equal). |
| `CubeValue` | `pub struct CubeValue` | `@derive(Eq, Show)`. |
| `CoreValue` (8 variants) | `pub enum CoreValue` (exact 8 variants) | Custom `Eq` using IEEE float equality (`0.0 == -0.0`, `NaN != NaN`). |
| `CoreRef<'a>` | Eliminated (Bucket 3.1) | Blood borrows `view CoreValue` directly via `v.core()` with zero lifetime plumbing or allocation. |
| `CalcValue` (all constructors, predicates, projections, `shown_as_spill_cell`, `worked_out`, `same_callable`, `representation_eq`, `PartialEq`) | `pub struct CalcValue` (identical surface + `is_callable()`, `is_unread()`, `clone`) | Inline zero-alloc unit variants in `ValueMetadata` (`None`, `ExcelOverflow`, `SheetNamedReference`, `GroupCellReference`, `Written`); `std.Box` only for `Callable`/`Image`/`Cube`/`Unread`. |

### 3.5 Unicode & Name Folding (`case_folding.rs`, `combining_marks.rs`, `name_case.rs` → `*.blood`)
| Rust Function | BloodCell Function | Notes |
|---|---|---|
| `unicode_simple_case_fold(ch: char) -> char` | `pub fn unicode_simple_case_fold(cp: u32) -> u32` | Operates on Unicode scalar `u32` (matches `std.text.Char` underlying type). |
| `push_full_fold(ch: char, out: &mut String)` | `pub fn push_full_fold(cp: u32, mut out: std.bytes.Bytes)` | Uses `Bytes.push_scalar` (zero UTF-8/ASCII traps). |
| `is_combining_mark(ch: char) -> bool` | `pub fn is_combining_mark(cp: u32) -> bool` | Binary search over 313 `Mn`+`Mc` ranges. Also called by `calc_syntax.lexer`. |
| `is_nonspacing_mark(ch: char) -> bool` | `pub fn is_nonspacing_mark(cp: u32) -> bool` | Binary search over 346 `Mn` ranges. |
| `is_connector_punctuation(ch: char) -> bool` | `pub fn is_connector_punctuation(cp: u32) -> bool` | Binary search over 6 `Pc` ranges. |
| `fold_workbook_name` / `workbook_names_equal` | Identical names (`str -> str` / `(str, str) -> bool`) | Full fold (`C`+`F`) + ASCII fast path. |
| `fold_defined_name` / `defined_names_equal` | Identical names | Full fold (`C`+`F`) + `Æ/æ→ae`, `Œ/œ→oe`, `Ĳ/ĳ→ij` + ASCII fast path. |
| `fold_parameter_name` / `parameter_names_equal` | Identical names | Simple fold (`C`+`S`) + zero-alloc streaming equality + ASCII fast path. |

### 3.6 `lib.rs` Helpers → `lib.blood`
| Rust Function | BloodCell Function | Notes |
|---|---|---|
| `matrix_shape(rows: &[Vec<String>]) -> Result<(u32, u32), String>` | `pub fn matrix_shape(rows: Vec<Vec<str>>) -> (u32, u32) fails { MatrixShapeError }` | Uses `std.u64.checked_mul` against `COPY_LIMIT`. |
| `stored_axis_size(rows: bool, value: f64)` | `pub fn stored_axis_size(rows: bool, value: f64) -> Option<f64> fails { AxisSizeError }` | Exact ECMA-376 18.3.1.13 formula. |
| `stored_axis_size_with_digit_width(rows, value, digit_width)` | `pub fn stored_axis_size_with_digit_width(rows: bool, value: f64, digit_width: u32) -> Option<f64> fails { AxisSizeError }` | Uses `std.f64.round` (half-away-from-zero) + `std.f64.trunc`. |

---

## 4. Upstream Unit Test Mapping (36 / 36 Upstream Tests)

| Rust Module | Count | Rust Test Names | BloodCell Test File |
|---|---:|---|---|
| `grid.rs` | 2 | `an_area_normalizes_its_corners_and_counts_its_cells`, `subtraction_matches_cell_membership_without_overlap_for_every_small_rectangle` | `calc_value_tests.blood` |
| `id.rs` | 4 | `a_released_slot_is_issued_again_under_the_next_generation`, `a_slot_whose_generation_would_wrap_is_retired_and_never_reused`, `an_allocator_with_every_slot_live_or_retired_is_exhausted`, `an_id_the_allocator_never_issued_is_not_live` | `calc_value_tests.blood` |
| `numeric.rs` | 1 | `fast_is_the_default_and_exact_names_its_target` | `calc_value_tests.blood` |
| `value.rs` | 16 | `dc_dxm__core_ref_views_each_kind_of_value`, `interop_assignment_truncates_ascii_to_32767_utf16_units`, `interop_assignment_can_leave_dangling_surrogate_tail`, `calc_array_preserves_shape_and_row_major_access`, `calc_array_admits_nested_arrays_and_missing_elements`, `calc_value_scalar_projection_helpers_are_core_explicit`, `calc_value_reference_and_array_projection_helpers_are_typed`, `union_reference_keeps_typed_areas_in_order`, `a_union_reference_holds_areas_of_one_sheet_only`, `calc_value_callable_constructor_and_projection`, `a_sheet_named_reference_reads_as_its_reference`, `cube_members_with_one_caption_are_not_equal`, `representation_equality_is_stricter_than_partial_eq`, `callable_values_are_equal_only_when_they_share_a_handle`, `callable_arity_shape_exact_accepts_only_matching_arity`, `there_are_fourteen_distinct_worksheet_error_codes` | `calc_value_tests.blood` |
| `case_folding.rs` | 4 | `ascii_letters_fold_to_lowercase_and_every_other_ascii_char_is_fixed`, `simple_fold_matches_the_c_and_s_rows`, `full_fold_expands_the_f_rows_and_defers_to_simple_fold_otherwise`, `tables_are_sorted_disjoint_and_carry_every_row` | `calc_value_tests.blood` |
| `combining_marks.rs` | 3 | `table_is_sorted_and_non_overlapping`, `recognises_marks_that_is_alphabetic_does_not`, `rejects_letters_digits_punctuation_and_symbols` | `calc_value_tests.blood` |
| `name_case.rs` | 6 | `ascii_names_compare_exactly_as_eq_ignore_ascii_case`, `ascii_fast_path_agrees_with_the_table_fold`, `workbook_names_follow_the_measured_full_fold_rows`, `turkish_i_forms_stay_distinct_in_both_rules`, `parameter_names_follow_the_measured_simple_fold_rows`, `collation_expansions_are_used_in_defined_names` | `calc_value_tests.blood` |

*(Total: `2 + 4 + 1 + 16 + 4 + 3 + 6 = 36` upstream unit tests. Every single one is ported verbatim in semantics, plus additional BloodCell tests for `Processor`, `BackendKind`, `written`/`worked_out`, `group_cell_reference`, `unread`/`unread_with_work`, `ArrayExposure`, `ImageFormat::sniff`, `ImageValue` `size_bits`, `three_d`, `shown_as_spill`, `full_sheet.cell_count() == 17_179_869_184`, `matrix_shape`, `stored_axis_size*`, and `NONSPACING_MARK_RANGES`/`CONNECTOR_PUNCTUATION_RANGES` sortedness.)*

---

## 5. Guide for Translating Future Rust Commits (`git log 487f6c21..HEAD`)

1. **New `ValueMetadata` qualification in Rust `value.rs`:** Add a unit variant (if payload-free) or `std.Box<...>` variant (if payload-bearing) to BloodCell's `ValueMetadata` enum in `value.blood`; update `Eq` and `representation_eq` to match Rust's exact rules.
2. **New `WorksheetErrorCode` variant:** Append in exact declaration order to `WorksheetErrorCode`, update `excel_spelling`, `from_excel_spelling`, `all()`, and the `there_are_N_distinct_worksheet_error_codes` test.
3. **New `ArrayExposure` state or `CalcArray` flag:** Mirror directly in `ArrayExposure` / `CalcArray` in `value.blood`.
4. **Unicode version bump in `case_folding.rs` / `combining_marks.rs`:** Regenerate the parallel `const` primitive arrays in `case_folding.blood` / `combining_marks.blood` directly from the Rust source tables and update the table-length assertions in `calc_value_tests.blood`.
5. **Changes to `crates/calc-func/src/processor.rs`:** Reflect enum/variant/mapping changes in `numeric.blood` (`Processor`, `BackendKind`, `default_mode`, `numeric_mode_for`, `in_use_for`) and update `pkg/calc_ffi/engine.blood`.
6. **Wave R1 Sync (`77ec2d12` → `278a68fb`):** Landed **X3** (`default_mode` Apple Silicon Intel default in `numeric.blood`), **X5** (`same_bits.blood`), **X6** (`409.5` row height in `lib.blood`), and **X10** (`GridArea.joined`/`join_all` in `grid.blood`, `CalcValue.is_plain` in `value.blood`).
7. **Work Area 1b Sync (`df269046` → `a9b172f4`):** Landed **V1** (`bf82343e9`, `758249538`) — `ValueMetadata.ErrorWithReason`, `CalcValue.error_with_reason`, `CalcValue.is_error_with_reason`, `Show` `", with_reason: true"`, transparent `Eq`, strict `representation_eq`, `is_plain() == false`.
