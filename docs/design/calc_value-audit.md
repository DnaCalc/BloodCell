# Pre-Code Complication Audit — `pkg/calc_value`

- **Target BloodCell package:** `pkg/calc_value` (`caps: []`, `deps: []`, WASM32-clean, zero `unsafe`)
- **Synced Rust oracle sources:**
  - `$DNACALC_ROOT/crates/calc-value/` (`CONTRACT.md`, `Cargo.toml`, `src/{lib,grid,id,numeric,value,name_case,case_folding,combining_marks}.rs`)
  - `$DNACALC_ROOT/crates/calc-func/src/processor.rs` (`Processor`, `ProcessorUnavailable`)
- **Synced Rust commit:** `487f6c21b10b0bd94f058cc0533047cc2b9bef87` (`master`, `2026-12-29T23:42:59+02:00`; `0` upstream deltas in `278a68fb..487f6c21`, synced from `77ec2d12ff138f566a396ca492e795b833f336f1`)
- **Blood toolchain:** `v0.0.25` (verified against `/home/antigravity/.blood/toolchains/v0.0.25/share/skill/std.sig`)
- **Status:** Approved, Implemented (Chunk 1), & Verified Synced at `487f6c21` (`0` upstream deltas in `278a68fb..487f6c21`).

---

## Executive Summary

`calc-value` is the lowest-layer shared value, identity, coordinate, numeric-policy, and Unicode name-folding crate in `DnaCalc` (3,762 lines across 8 Rust source files, plus 60 lines in `calc-func/src/processor.rs`). Although small in line count, it encodes **23 distinct Bucket 1 Essential Excel Invariants** — many discovered through live Excel 16.0.20625 COM measurements (`dc-j9k.19`, `dc-h9u`, `dc-b1l`, `dc-7nl19`, `dc-n15y2`, `dc-hsa5.19`, `dc-cpr`, `dc-hjd`). Dropping *any* of these qualifications, equality distinctions, UTF-16 truncation behaviors, or Unicode folding tables would cause silent parity failures in Chunks 2–5.

At the same time, `calc-value` carries Rust-specific mechanisms (`Arc<dyn OpaqueCallable>`, `Arc<dyn Any + Send + Sync>`, `LazyLock<Arc<ValueMetadata>>`, `PhantomData<fn() -> T>`, `macro_rules!`, `CoreRef<'a>`, `wasm-bindgen-test` cfg-attrs) that cannot or should not be transcribed mechanically into Blood `0.0.25` (which has no `dyn` trait objects, uses `linear struct` for `std.sync.Shared<T>`, and supports inline value enums with `std.Box<T>` and `@derive`). Every such mechanism is audited below into Bucket 2 or Bucket 3 with explicit invariant preservation proofs.

### Cross-Package Interface Contract (Chunk 1 Acyclic Stack)
`pkg/calc_value` sits at the root of the Chunk 1 package DAG (`deps: []`, `caps: []`) and is the **single authoritative owner** of:
- `Processor` (`.Default | .This | .Amd | .Intel`), `ProcessorModel` (`.Intel | .Amd`), `NumericTargetId`, `NumericMode` (`.Fast | .Model | .Exact`), `BackendKind` (`.Hard | .HybridAmd | .HybridIntel | .SoftAmd | .SoftIntel`), and `ProcessorUnavailable` — imported directly by `calc_soft87`, `calc_x87_hw`, `calc_func`, `calc_engine`, `calc_ffi`, and `parity_driver` with zero duplicate definitions.
- `WorksheetErrorCode` (14 variants), `MAX_ROWS` (`1_048_576u32`), `MAX_COLUMNS` (`16_384u32`), and `is_combining_mark(cp: u32) -> bool` — imported directly by `calc_syntax` and `calc_soft87`.

---

## Bucket 1 — Essential Excel Invariants (Preserve 100% Intact)

Every item in this bucket is observable by Excel formulas, captures, or witnesses and MUST be preserved with zero approximation.

### 1.1 Worksheet Grid Bounds & `u64` Area Arithmetic (`grid.rs:10–244`)
- **Exact grid bounds:** `MAX_ROWS: u32 = 1_048_576` (`2^20`), `MAX_COLUMNS: u32 = 16_384` (`2^14`). Coordinates are **1-based** (`1..=MAX_ROWS`, `1..=MAX_COLUMNS`).
- **Validation order (`grid.rs:67–75`):** `CellKey::new(sheet, row, column)` checks **row first** (`row == 0 || row > MAX_ROWS` → `RowOutOfRange(row)`), then column (`column == 0 || column > MAX_COLUMNS` → `ColumnOutOfRange(column)`).
- **Canonical ordering (`grid.rs:55–62`):** `CellKey` orders lexicographically by `(sheet, row, column)`.
- **Corner normalization & sheet check (`grid.rs:107–121`):** `GridArea::new(first, last)` rejects `first.sheet != last.sheet` with `GridError::SheetMismatch { first, last }`, and normalizes `(top, left, bottom, right)` via `min`/`max` regardless of corner order.
- **`u64` cell count preventing `u32` overflow (`grid.rs:179–181`):** A full Excel worksheet contains `1_048_576 * 16_384 = 17_179_869_184` (`2^34`) cells, which overflows `u32::MAX` (`4_294_967_295`). `GridArea::cell_count` MUST widen both counts to `u64` before multiplying.
- **Exact rectangle intersection & subtraction (`grid.rs:184–236`):**
  - `intersection`: returns `None` if sheets differ or `top > bottom || left > right`.
  - `subtract(removed)`: returns `[self]` when disjoint (including different sheets), or up to **4 disjoint rectangles** (top strip, bottom strip, middle-left strip, middle-right strip) whose union equals `self \ removed` with zero overlap and exact cell-count conservation.
- **Exact error display strings (`grid.rs:31–51`):** Preserve exact wording in `Show`/display formatting.

### 1.2 Generational Identities & Retirement (`id.rs:14–266`)
- **5 distinct nominal ID types:** `WorkbookId`, `SheetId`, `NameId`, `TableId`, `NodeId`, each carrying `(slot: u32, generation: u32)` and ordering by `(slot, generation)`.
- **Allocator semantics (`id.rs:67–116`):**
  - New slots start at `slot = slots.len()`, `generation = 0`.
  - Free slots reuse in **LIFO** order (`free.pop()`), advancing `generation` by `+1` on release.
  - **Generation-wrap retirement (`id.rs:100–107`):** Releasing a live slot whose `generation == u32::MAX` (`checked_add(1)` overflows) transitions the slot to `Retired` and does **not** push it to `free`, so stale IDs can never alias reissued IDs.
  - **Exhaustion (`id.rs:71–75`):** When `free` is empty and `slots.len() >= limit` (default `u32::MAX`), `next_id`/`issue` fail with `IdError::Exhausted`.
  - **Liveness checks (`id.rs:94–115`):** `release` on an unissued, already-released, wrong-generation, or retired ID fails with `IdError::NotLive`.
  - **Non-cloneable allocator (`id.rs:119`):** `IdAllocator` MUST NOT be `Copy` or `Clone` so two allocators cannot accidentally issue colliding IDs.
  - **`from_parts(slot, generation)` (`id.rs:183`):** Required for reconstructing IDs across wire/worker boundaries (not live in any local allocator).
- **`NameScope` & `NameKey` (`id.rs:233–256`):** `NameScope::Workbook | NameScope::Sheet(SheetId)` ordered with `Workbook < Sheet(_)`; `NameKey::new(scope, spelling)` normalizes `folded` via `fold_defined_name(spelling)`.

### 1.3 Fourteen Worksheet Error Codes (`value.rs:20–92`)
- **Exact 14 variants in exact declaration order and exact canonical Excel spellings:**
  1. `Null` → `"#NULL!"`
  2. `Div0` → `"#DIV/0!"`
  3. `Value` → `"#VALUE!"`
  4. `Ref` → `"#REF!"`
  5. `Name` → `"#NAME?"`
  6. `Num` → `"#NUM!"`
  7. `NA` → `"#N/A"`
  8. `Busy` → `"#BUSY!"`
  9. `GettingData` → `"#GETTING_DATA"`
  10. `Spill` → `"#SPILL!"`
  11. `Calc` → `"#CALC!"`
  12. `Field` → `"#FIELD!"`
  13. `Blocked` → `"#BLOCKED!"`
  14. `Connect` → `"#CONNECT!"`
- `WorksheetErrorCode::all()` returns all 14 distinct codes in this exact order.

### 1.4 `ExcelText` UTF-16 Representation & Surrogate Truncation (`value.rs:16, 96–140`)
- **`EXCEL_TEXT_MAX_UTF16_CODE_UNITS = 32_767` (`value.rs:16`).**
- **Arbitrary UTF-16 code units (`[u16]`):** `ExcelText` MUST store raw `u16` code units (NOT UTF-8 `str`), because Excel text can hold **unpaired / lone surrogates** (e.g., `CHAR`/interop truncation splitting a 2-unit astral character at unit 32,767).
- **`from_utf16_code_units`:** Preserves exact code units with **no truncation**.
- **`from_interop_assignment(input: str)`:** Encodes UTF-8 to UTF-16 and truncates at `32_767` UTF-16 code units, intentionally allowing a dangling high surrogate at index `32_766` (e.g., `"\u{1F600}".repeat(40_000)` → length `32_767`, last unit `0xD83D`).
- **`has_dangling_high_surrogate_tail()`:** True iff the final code unit lies in `0xD800..=0xDBFF`.
- **`to_string_lossy()`:** Decodes UTF-16 replacing every unpaired surrogate with `U+FFFD`.
- **Equality & hashing:** Exact `u16` code-unit sequence comparison.

### 1.5 `CalcArray` Shape, Row-Major Layout, Nesting, Reference Tracking & `ArrayExposure` (`value.rs:143–373`)
- **Non-empty rectangular invariant (`value.rs:212–222, 254–268`):** `ArrayShape { rows, cols }` refuses `rows == 0`, `cols == 0`, overflow in `rows.checked_mul(cols)`, ragged `from_rows`, or `cells.len() != rows * cols`.
- **Row-major indexing (`value.rs:339–355`):** Element `(row, col)` is at `row * cols + col` with checked multiplication/addition; `row_slice(row)` spans `[row * cols .. (row + 1) * cols]`.
- **Nested arrays and missing elements allowed (`value.rs:159–160, 1433–1442`):** `GROUPBY`/`PIVOTBY` can place a LAMBDA's array result inside a cell of an outer array, and arrays may hold `CoreValue::Missing`.
- **Four-state `ArrayExposure` (`value.rs:162–177, 194–199, 285–324`):** Essential for Excel 16.0.20625 `GROUPBY`/`PIVOTBY` boxed-array coercion (`eval1 q7/q11`, `sweep280`):
  - `Ordinary` (default, and set by `ordinary()` and `shown_as_spill()`)
  - `Boxed` (set by `boxed()`)
  - `ValueBoxed` (set by `value_boxed()`)
  - `OverBox` (set by `over_box()`)
  - **Subtle predicate invariant (`value.rs:292–294`):** `is_boxed()` returns **`true` for BOTH `Boxed` AND `ValueBoxed`**, and `false` for `Ordinary` and `OverBox`! `is_value_boxed()` is true only for `ValueBoxed`; `is_over_box()` is true only for `OverBox`.
  - **`with_cells` preserves `shape` AND `exposure` (`value.rs:226–233`)**, while recomputing cached `references`.
- **`holds_references` invariant (`value.rs:189–191, 248–250`):** True iff any cell has core `Reference(_)` AND `!cell.is_group_cell_reference()` (a reference stored in a `GROUPBY`/`PIVOTBY` group cell does NOT count as a reference-array element). Cached on `CalcArray` for O(1) checks.
- **`holds_arrays` invariant (`value.rs:327–331`):** True iff any cell has core `Array(_)` and is not callable.
- **`shown_as_spill()` (`value.rs:276–282`):** Maps each cell via `CalcValue::shown_as_spill_cell`, preserving shape and resetting exposure to `Ordinary`.

### 1.6 `ReferenceLike` Cell-vs-Area Distinction, Multi-Area Order & 3-D Spans (`value.rs:377–535`)
- **Cell (`E2`) vs. 1-cell Area (`E2:E2`) (`value.rs:405–438, 443–478`):**
  - `ReferenceLike::cell(key)` creates `OneCell` (`is_cell() == true`); `ReferenceLike::area(area)` creates `One` (`is_cell() == false`).
  - `picked(area)` returns `OneCell` when `area.cell_count() == 1`, else `One`.
  - `as_area()` strips `OneCell` to `One` (`SWITCH`/`IFS` behavior).
  - **CRITICAL EQUALITY/HASH INVARIANT (`value.rs:426–438`):** `PartialEq`, `Eq`, and `Hash` compare ONLY `areas()` — so `ReferenceLike::cell(e2) == ReferenceLike::area(GridArea::cell(e2))` MUST be `true` and produce identical hashes, even though `is_cell()` differs!
- **Union reference (`from_areas`, `value.rs:483–494`):**
  - Empty `areas` → `ReferenceError::NoAreas`.
  - Different sheets → `ReferenceError::SheetMismatch { first, other }` where `other` is the **first** area on a different sheet (and a released+reissued `SheetId` with a higher generation IS a different sheet!).
  - Single area → `One(area)` (NOT `OneCell`).
  - Two or more areas → `Many` preserving exact order AND duplicate areas (Excel union keeps duplicates).
- **3-D reference (`three_d`, `value.rs:501–509`):**
  - Empty `areas` → `ReferenceError::NoAreas`.
  - Allows areas on **multiple sheets** in workbook sheet order.
  - `sheet()` returns `areas[0].sheet()`; `spans_sheets()` returns true iff any area has `area.sheet() != areas[0].sheet()`.

### 1.7 `CalcValue` Core Variants, 8 Metadata Qualifications & Four Equality Relations (`value.rs:615–1310`)
- **`CoreValue` (8 variants):** `Number(f64)`, `Text(ExcelText)`, `Logical(bool)`, `Error(WorksheetErrorCode)`, `Empty`, `Missing`, `Array(CalcArray)`, `Reference(ReferenceLike)`.
- **Number domain & `-0.0` preservation (`CONTRACT.md:19–24`, `value.rs:1303–1305`):**
  - `CalcValue::number(f64)` stores the exact IEEE-754 `f64` bit pattern (preserving `-0.0` `0x8000_0000_0000_0000`, subnormals, and NaN payload bits).
- **8 mutually exclusive metadata qualifications (`value.rs:817–826`):**
  1. **`Callable(CallableValue)`** (`value.rs:1094–1099`): worksheet-visible core MUST be `Error(WorksheetErrorCode::Calc)` (`#CALC!`). Equality compares `arity == other.arity && handle == other.handle` — **`summary` is IGNORED in equality** (`value.rs:608–612, 1701–1712`).
  2. **`ExcelOverflow`** (`value.rs:919–929`): constructed ONLY via `CalcValue::excel_overflow_number(value: f64) -> Option<Self>`, returning `None` if `!value.is_nan()`. Core is `Number(value)`. Ordinary `CalcValue::number(nan)` NEVER carries `ExcelOverflow`.
  3. **`Image(ImageValue)`** (`value.rs:637–780, 1215–1220`): worksheet-visible core MUST be `Error(WorksheetErrorCode::Value)` (`#VALUE!`). `ImageFormat` has 7 variants (`Png`, `Jpeg`, `Gif`, `Bmp`, `Tiff`, `Ico`, `Webp`) with exact magic-byte `sniff`, `extension`, and `content_type`. `ImageValue` equality & hash normalize optional `height`/`width` via `size_bits`: `0.0` and `-0.0` → `Some(0)`, any `NaN` → `Some(f64::NAN.to_bits())`, others → `Some(v.to_bits())`.
  4. **`Cube(CubeValue)`** (`value.rs:706–713, 1224–1229`): worksheet-visible core is `Text(caption)`. Holds `{ connection, tuples, set }`. Two cube values with identical caption but different tuples/`set`/connection MUST NOT compare equal, and a cube value MUST NOT equal plain `Text(caption)` (`dc-hsa5.19`).
  5. **`SheetNamedReference`** (`value.rs:935–946`): core is `Reference(r)`. Used by `INDIRECT("Sheet1!A1")` so `UNIQUE` keeps sheet-named references distinct from unqualified references (`dc-7nl19`).
  6. **`GroupCellReference`** (`value.rs:954–964`): core is `Reference(r)`. Used by `GROUPBY`/`PIVOTBY` LAMBDA reference results; excluded from `CalcArray::holds_references()`.
  7. **`Written`** (`value.rs:972–1015`):
     - `CalcValue::written(v: f64)` attaches `Written` ONLY when `v.fract() == 0.0 && (0.0..=65535.0).contains(&v)` (Excel `PtgInt` whole-number token range `[0, 65535]`; Note: `-0.0` satisfies `(-0.0).fract() == 0.0 && 0.0 <= -0.0 <= 65535.0` in IEEE-754!). Otherwise returns plain `CalcValue::number(v)`.
     - `CalcValue::written_reference(r)` attaches `Written` to a `Reference(r)`.
     - `worked_out(self)` strips `Written` (`metadata = None`), leaving all other qualifications untouched.
     - **CRITICAL:** `Written` is **transparent** to BOTH `==` (`PartialEq`) AND `representation_eq` (`value.rs:885–898, 1278–1283`)! Only `is_written()` distinguishes it.
  8. **`Unread(CellKey, Option<Work>)`** (`value.rs:1023–1055`): worksheet-visible core MUST be `Error(WorksheetErrorCode::Calc)`. Holds the unread `CellKey` and optional shared deferred work identity; `same_unread` compares `cell == other.cell` and handle/pointer equality on `work`.
- **Distinct equality relations (`value.rs:860–899, 1250–1309`):**
  - **`PartialEq` (`==`):**
    - If EITHER side is `ExcelOverflow`: true iff BOTH are `ExcelOverflow` AND `as_number().map(to_bits)` match (so two identical-bit `ExcelOverflow` NaNs are `==`, unlike plain `NaN != NaN`, and `ExcelOverflow` is never `==` to plain `Number(NaN)`!).
    - Otherwise: `core == other.core` (IEEE float `==`: `0.0 == -0.0`, `NaN != NaN`) AND matching callable, image, cube, `is_sheet_named_reference`, `is_group_cell_reference`, and `same_unread` (`Written` ignored).
  - **`representation_eq`:**
    - Exact qualification match (with `None` and `Written` treated as equivalent).
    - Core match with **bit-exact** `f64::to_bits()` (`-0.0` ≠ `+0.0`, identical-bit `NaN` == `NaN`) and recursive `CalcArray::representation_eq`.
  - **`same_callable`:** True iff both carry `Callable` metadata and `left == right` (non-callables always return `false`, even two plain `#CALC!` errors).
- **`shown_as_spill_cell()` (`value.rs:1164–1175`):**
  - Callable → strips metadata, returns plain `Error(Calc)`.
  - `Empty` or `Missing` → returns `Number(0.0)`.
  - `Array` or `Reference` → returns `Error(Value)` (`#VALUE!`, `dc-b1l`).
  - Everything else → cloned unchanged (preserving numbers, text, bool, errors, `ExcelOverflow`, `Image`, `Cube`, etc.).

### 1.8 Numeric Policy & Processor Selection (`numeric.rs:11–97`, `calc-func/src/processor.rs:10–60`)
- **`NumericTargetId`:** 4 non-empty strings `(excel_build, channel, compatibility, environment)`; constructor returns `None` if ANY part is empty.
- **`ProcessorModel`:** `Intel | Amd` — distinguishes the 4 x87 instructions (`F2XM1`, `FYL2X`, `FPATAN`, `FPTAN`) where Intel and AMD silicon differ by 1 ULP.
- **`NumericMode`:** `Fast` (default) | `Model(ProcessorModel)` | `Exact(NumericTargetId)`. No process-global numeric mode exists; mode is passed explicitly.
- **`Processor`:** `Default` (default) | `This` | `Amd` | `Intel`, plus `ProcessorUnavailable` (`"This build cannot calculate with the machine's own x87 instructions"`).
  - `Default` → `NumericMode::Fast`.
  - `This` → `Ok(NumericMode::Fast)` iff active backend is hardware x87 (`BackendKind.Hard` / `"hard"`), else `Err(ProcessorUnavailable)`.
  - `Intel` → `Ok(NumericMode::Model(ProcessorModel::Intel))`.
  - `Amd` → `Ok(NumericMode::Model(ProcessorModel::Amd))`.
  - `in_use(mode)` NEVER returns `Processor::Default`: `Model(Intel)` → `.Intel`; `Model(Amd)` → `.Amd`; `Fast | Exact(_)` maps `BackendKind.Hard` → `.This`, `BackendKind.HybridIntel | BackendKind.SoftIntel` → `.Intel`, and `BackendKind.HybridAmd | BackendKind.SoftAmd` → `.Amd`.

### 1.9 Unicode Case-Folding, Combining Marks & Three Excel Name-Folding Rules (`case_folding.rs`, `combining_marks.rs`, `name_case.rs`)
- **Unicode 15.0.0 `CaseFolding.txt` without Turkic `T` rows (`case_folding.rs:14–409`):**
  - `SIMPLE_FOLD_RUNS`: exact **202** sorted disjoint runs `(start, end, stride, delta)` covering **1,454** `C`+`S` rows (`ẞ` → `ß`, `ς` → `σ`, `İ`/`ı`/`ß` unchanged).
  - `FULL_FOLDS`: exact **104** sorted `F` rows `(from, [u32; 3])` (`ß`/`ẞ` → `"ss"`, `İ` → `"i\u{0307}"`, ligatures `ﬁ` → `"fi"`, 3-codepoint Greek rows like `U+0390`).
  - Off-stride code points inside a `stride == 2` run fold to themselves.
- **Unicode category range tables (`combining_marks.rs:55–292`):**
  - `COMBINING_MARK_RANGES` (`Mn` + `Mc`, Unicode 15.0.0): exact **313** sorted disjoint inclusive ranges (`is_combining_mark`; excludes `Me`).
  - `NONSPACING_MARK_RANGES` (`Mn`, Unicode 15.1.0): exact **346** sorted disjoint inclusive ranges (`is_nonspacing_mark`).
  - `CONNECTOR_PUNCTUATION_RANGES` (`Pc`, Unicode 15.1.0): exact **6** sorted disjoint inclusive ranges (`is_connector_punctuation`).
- **Three distinct Excel name comparison rules (`name_case.rs:12–139`):**
  1. **Workbook names** (table/column names): `fold_workbook_name` / `workbook_names_equal` = Full Unicode case fold (`C` + `F`). Preserves accents, width, normalization (no NFC/NFD), and keeps Turkic `İ` ≠ `I` and `ı` ≠ `I`.
  2. **Defined names** (`NameKey`): `fold_defined_name` / `defined_names_equal` = Full Unicode case fold (`C` + `F`) **plus** Excel's 3 measured collation ligature expansions (`dc-hjd`):
     - `Æ` (`U+00C6`) / `æ` (`U+00E6`) → `"ae"`
     - `Œ` (`U+0152`) / `œ` (`U+0153`) → `"oe"`
     - `Ĳ` (`U+0132`) / `ĳ` (`U+0133`) → `"ij"`
  3. **LET / LAMBDA parameter names:** `fold_parameter_name` / `parameter_names_equal` = Simple Unicode case fold (`C` + `S`, 1-to-1 code point: `ẞ == ß`, `ς == σ`, `ß != SS`, `Æ != AE`, `İ != I`, `ı != I`).
- **ASCII fast path agreement:** For ASCII inputs, all three folds equal `to_ascii_lowercase` and equality comparisons allocate nothing.

### 1.10 Clipboard Matrix Shape & ECMA-376 Stored Axis Size (`lib.rs:116–173`)
- **`COPY_LIMIT: u64 = MAX_ROWS as u64` (`1_048_576`).**
- **`matrix_shape`:** Rejects empty, zero-width, or ragged tables with `"Paste a rectangular table"`, and tables with `rows * cols > COPY_LIMIT` (overflow-safe) with `"The clipboard table is too large"`.
- **`stored_axis_size` & `stored_axis_size_with_digit_width`:**
  - Limits: `409.0` (rows) / `255.0` (columns); rejects non-finite, `< 0.0`, or `> limit`.
  - `0.0` → `Ok(None)` (hidden).
  - Rows (`rows == true`) → `Ok(Some(value))`.
  - `stored_axis_size` rejects `!rows && value > 0.0 && value < 1.0`, else delegates with `digit_width = 7`.
  - Rejects `digit_width == 0`.
  - Exact ECMA-376 18.3.1.13 pixel/padding calculation:
    - `pixels = if value < 1.0 { round(value * (dw + 5.0)) } else { value * dw + 5.0 }` (half-away-from-zero `round`)
    - `stored_width = trunc(pixels / dw * 256.0) / 256.0`
    - Returns `Some(stored_width)` iff `pixels != 0.0`, else `None`.

---

## Bucket 2 — Real Invariants, Upgradeable in Blood `0.0.25`

Every item below preserves the **100% identical observable invariant**, using a cleaner, faster, or language-compatible Blood `0.0.25` design.

| # | Rust Mechanism | Observable Invariant | Blood `0.0.25` Upgrade | Why Better in Blood `0.0.25` |
|---|---|---|---|---|
| 2.1 | `Option<Arc<ValueMetadata>>` + `static LazyLock<Arc<ValueMetadata>>` (`written_mark()`) (`value.rs:812–834`) | Compact `CalcValue` stack footprint (so deep recursive scalar `IF` fits 1 MB stack); zero-cost `Written` tag | Inline enum `ValueMetadata` with zero-payload unit variants (`None`, `ExcelOverflow`, `SheetNamedReference`, `GroupCellReference`, `Written`) and `std.Box<...>` ONLY for rare rich variants (`Callable`, `Image`, `Cube`, `Unread`) | Zero heap allocation & zero atomic refcount contention for `Written`, `ExcelOverflow`, `SheetNamedReference`, `GroupCellReference`; avoids `linear struct std.sync.Shared` (which would make `CalcValue` linear!); keeps `ValueMetadata` 16 bytes (tag + 1 box pointer). |
| 2.2 | `Arc<dyn OpaqueCallable>` + `Any` downcasting + `Arc::ptr_eq` (`value.rs:567–612`) | Opaque callable identity with `==` comparing `arity` + handle identity (ignoring `summary`), no downward dependency on `calc_fml` | Typed `@derive(Copy, Eq, Ord, Hash, Show)` **`CallableHandle { pub id: u64 }`** issued by `calc_fml`'s closure table (`SlotMap` / arena) | Blood `0.0.25` has **no `dyn` trait objects** (`unsupported_type`) and `Shared<T>` is linear. `CallableHandle { id: u64 }` is `Copy`, `Portable`, zero-vtable, and preserves exact handle identity semantics (`a.arity == b.arity && a.handle == b.handle`, ignoring `summary`). |
| 2.3 | `ValueMetadata::Unread(CellKey, Option<Arc<dyn Any + Send + Sync>>)` + `Arc::ptr_eq` (`value.rs:825, 1033–1055, 1258–1271`) | Carries unread `CellKey` and optional shared deferred-work identity compared by identity | Typed `@derive(Copy, Eq, Ord, Hash, Show)` **`UnreadWorkId { pub id: u64 }`** inside boxed `UnreadMetadata { pub cell: CellKey, pub work: Option<UnreadWorkId> }` | Same reason as 2.2: no `dyn Any` in Blood `0.0.25`; `calc_fml` owns the `Deferred` work arena keyed by `UnreadWorkId`; `same_unread` becomes simple `cell == other.cell && work == other.work`. |
| 2.4 | `Arc<[u16]>`, `Arc<[CalcValue]>`, `Arc<[GridArea]>`, `Arc<[u8]>`, `Arc<str>` (`value.rs`, `numeric.rs`) | Immutable value semantics, thread-safe (`Portable`), zero-alloc single-area `ReferenceLike` | Affine value structs owning `Vec<u16>`, `Vec<CalcValue>`, `Vec<GridArea>`, `Vec<u8>`, `str`; `ReferenceLike` holds inline `[GridArea; 1]` for `OneCell`/`One` and `Vec<GridArea>` for `Many`; zero-clone borrowing via `view` / `[T]` slices | In Blood `0.0.25`, `std.sync.Shared<T>` is `linear` (cannot be discarded or stored in standard collections), whereas `Vec`/`str` are affine, discardable, `Portable`, and borrow by default on function parameters with zero copies. |
| 2.5 | `macro_rules! generational_id!` + `PhantomData<fn() -> T>` (`id.rs:120–266`) | 5 distinct nominal ID types, single non-cloneable allocator implementation, LIFO reuse, `u32::MAX` retirement | Trait `pub trait GenerationalId { fn slot(self) -> u32; fn generation(self) -> u32; fn from_parts(slot: u32, generation: u32) -> Self }` + single generic `pub struct IdAllocator<T>` (affine by default — not `Copy`, not `Clone`) + 5 tiny `@derive(Copy, Eq, Ord, Hash, Show)` structs | Zero macros, zero `PhantomData` ceremony, exact `(slot, generation)` layout, exact `from_parts`/`next_id`/`limit` semantics (whereas `std.SlotMap` starts at gen 1 and lacks `next_id`/`from_parts(u32, u32)`). |
| 2.6 | `String::from_utf16_lossy` & `.encode_utf16().take(32_767)` (`value.rs:111–139`) | Exact UTF-16 encoding, 32,767 code-unit truncation (preserving dangling high surrogate), lossy UTF-8 conversion | Blood `0.0.25` built-in `std.utf16.{utf8_to_utf16, utf16_to_utf8_lossy, is_high_surrogate}` (`std.sig:6914–6920`) | Uses verified `0.0.25` stdlib UTF-16 codec directly; truncates `Vec<u16>` via `.truncate(32_767u64)` after encoding (or bounded push loop to avoid over-allocating on huge inputs). |
| 2.7 | `String::push(char)` in `name_case.rs` / `case_folding.rs` | Exact UTF-8 folded string keys without ASCII-only `str.push_byte` trap | `std.bytes.Bytes.with_capacity(...)` + `b.push_scalar(cp)` / `b.push_str(...)` + `std.bytes.Bytes.into_str(move b)` (or `std.text.Builder` with `push_scalar`/`push_str`/`finish`) | Avoids Blood's `str.push_byte` ASCII-only trap (`byte >= 0x80` traps!) with zero-copy UTF-8 construction. |
| 2.8 | `Processor` living in `calc-func/src/processor.rs` calling `excel_numeric::backend_name()` | Shared 4-variant `Processor` enum (`Default`, `This`, `Amd`, `Intel`) and `ProcessorUnavailable` | Place `Processor`, `ProcessorUnavailable`, and pure `BackendKind` (`Hard`, `HybridAmd`, `HybridIntel`, `SoftAmd`, `SoftIntel`) mapping in `pkg/calc_value` (per `PROJECT.md` §Interface Contracts), with `numeric_mode_for` / `in_use_for` | Eliminates circular dependency so `calc_value`, `calc_soft87`, `calc_x87_hw`, `calc_func`, `calc_engine`, `calc_ffi`, and `parity_driver` all share one canonical `Processor` enum. `calc_func` wraps with active backend query. |
| 2.9 | `const SIMPLE_FOLD_RUNS: &[(u32, u32, u8, i32)]`, `FULL_FOLDS: &[(u32, [u32; 3])]`, `*_RANGES: &[(u32, u32)]` | Exact O(log N) binary search over Unicode 15.0.0/15.1.0 tables | Parallel primitive `const` fixed arrays (`[u32; 202]`, `[u8; 202]`, `[i32; 202]`, `[u32; 104]`, `[u32; 312]`, `[u32; 313]`, `[u32; 346]`, `[u32; 6]`) with zero-alloc binary search | Guaranteed valid `const` layout in Blood `0.0.25`, tighter cache lines during binary search (keys contiguous in `[u32; N]`), zero runtime initialization. |
| 2.10 | `Result<T, E>` on `CellKey::new`, `GridArea::new`, `ReferenceLike::from_areas`/`three_d`, `IdAllocator::issue`/`release`/`next_id`, `matrix_shape`, `stored_axis_size*` | Typed error reporting for every invalid input | Blood typed `fails { GridError }`, `fails { ReferenceError }`, `fails { IdError }`, `fails { AxisSizeError }`, `fails { MatrixShapeError }` | Idiomatic Blood `0.0.25` error channel (`?` / `try ... catch`), zero `Result` wrapper boilerplate, exact typed failure payloads preserved. |

---

## Bucket 3 — Accidental Rust / Borrow-Checker Ceremony (Simplify with Proof)

Every item below exists solely because of Rust's trait/lifetime/target-cfg machinery; removing or simplifying it has **zero observable impact on Excel semantics**.

| # | Rust Ceremony | Where | Proof No Excel Corner Case Depends on It |
|---|---|---|---|
| 3.1 | `CoreRef<'a>` lifetime-parameterized view enum (`value.rs:787–805, 1108–1119`) | `value.rs` | `value.rs:782–785` explicitly documents `CoreRef<'a>` as an internal Rust storage-migration shim (`dc-dxm step 1`). In Blood `0.0.25`, parameters borrow by default (`match v.core` borrows without cloning or lifetime parameters!), so callers match directly on `v.core()` / `v.core` (`view CoreValue`). Providing `core(v) -> view CoreValue` (plus all scalar/compound accessors `as_number`, `as_text`, `as_logical`, `as_error`, `as_array`, `as_reference`, `is_empty`, `is_missing`) covers 100% of callers without a redundant mirror enum. |
| 3.2 | `#[cfg_attr(not(target_arch = "wasm32"), test)]` / `#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]` + `[target.'cfg(target_arch = "wasm32")'.dev-dependencies]` | Every test + `Cargo.toml:21–23` | Pure Rust `wasm-bindgen-test` runner boilerplate. Blood `pkg/calc_value` enforces WASM32 purity cleanly via `caps: []` in `package.blood` and native `test "..." { ... }` blocks. |
| 3.3 | `std::error::Error` impls & manual `fmt::Debug` / `PartialEq` / `Eq` boilerplate where `@derive` suffices | `grid.rs:53`, `id.rs:33, 146–154`, `value.rs:402`, `processor.rs:34` | Rust requires explicit `impl std::error::Error` for `?` interop and manual `Debug` for `PhantomData`/`Arc<dyn Any>`. Blood `fails { E }` requires no error trait, and `@derive(Copy, Eq, Ord, Hash, Show, Default)` covers value types cleanly (keeping manual `Eq`/`Hash` ONLY where Excel semantics require custom rules: `ReferenceLike`, `ImageValue`, `CallableValue`, `CalcArray`, `CalcValue`). |
| 3.4 | `PhantomData<fn() -> T>` variance marker in `IdAllocator<T>` (`id.rs:122`) | `id.rs` | Exists only to satisfy Rust's unused type parameter & `Send + Sync` variance rules. Blood allows phantom type parameters without `PhantomData` (note Blood `language.md:144` relaxes phantom params automatically). |
| 3.5 | `#[must_use]` / `#[allow(non_snake_case)]` / `#[rustfmt::skip]` / `#![warn(missing_docs)]` | Throughout | Rust compiler lint/formatter attributes with zero runtime effect. Blood's `blood check && blood lint` handles hygiene. |
| 3.6 | `static WRITTEN: LazyLock<Arc<ValueMetadata>>` (`value.rs:830–834`) | `value.rs` | Rust workaround to avoid heap-allocating `Arc::new(ValueMetadata::Written)` on every literal/reference push. Eliminated completely by Bucket 2.1's zero-payload `ValueMetadata.Written` enum variant. |
| 3.7 | `Cargo.toml` no-features comment guarding `Arc` vs `Rc` (`Cargo.toml:13–15`) | `Cargo.toml` | Rust single-target `Send + Sync` `Arc` policy; in Blood `0.0.25`, affine value types + `caps: []` are unconditionally `Portable` and identical on native and WASM32 with no feature flags. |

---

## Key Subtle Traps Highlighted for Implementation & Review

1. **`CalcValue.Eq` vs `CalcValue.representation_eq` (`value.rs:884–899, 1277–1309`):**
   - `CalcValue.number(0.0) == CalcValue.number(-0.0)` is **`true`**, while `representation_eq` is **`false`**.
   - `CalcValue.number(NaN) == CalcValue.number(NaN)` is **`false`**, while `representation_eq` is **`true`** (same bits).
   - `CalcValue.excel_overflow_number(nan)` IS `==` to another `excel_overflow_number` with identical bits (EVEN THOUGH it is a NaN!), and is NEVER `==` to plain `CalcValue.number(nan)`.
   - `CalcValue.written(1.0) == CalcValue.number(1.0)` is **`true`** AND `representation_eq` is **`true`**!
2. **`CalcArray.is_boxed()` includes `ValueBoxed` (`value.rs:292–294`):**
   - `is_boxed()` MUST return `true` for BOTH `.Boxed` AND `.ValueBoxed` (NOT `.OverBox`!).
3. **`ReferenceLike.Eq` and `Hash` ignore `OneCell` vs `One` (`value.rs:426–438`):**
   - `ReferenceLike.cell(a1) == ReferenceLike.area(GridArea.cell(a1))` MUST be `true` and produce identical hashes, while `is_cell()` returns `true` vs `false`.
4. **`CallableValue.Eq` ignores `summary` (`value.rs:608–612`):**
   - Only `arity` and `handle` participate in equality!
5. **`CalcValue.written(-0.0)` edge (`value.rs:973`):**
   - In Rust, `(-0.0_f64).fract() == 0.0 && (0.0..=65535.0).contains(&-0.0)` evaluates to `true`. Ensure Blood's `std.f64.fract(v) == 0.0 && v >= 0.0 && v <= 65535.0` matches identically (and check `v.is_finite()` implicitly via `>= 0.0 && <= 65535.0`, which is `false` for `NaN`/`Inf`).
6. **`std.f64.round` in `stored_axis_size_with_digit_width` (`lib.rs:167`):**
   - Rust `f64::round` is round-half-away-from-zero (`std.f64.round` in Blood `0.0.25`, NOT `std.f64.round_ties_even`).
7. **Overflow safety in Blood `0.0.25`:**
   - Default `+`, `-`, `*` trap on overflow in Blood! Always use `std.u64.checked_mul`/`checked_add` in `ArrayShape.cell_count`, `CalcArray.get`/`row_slice`, and `matrix_shape`; widen `u32` to `u64` in `GridArea.cell_count`; use `std.u32.checked_add` in `SlotTable.release`; and compute `cp + delta` in `case_folding.simple_fold` via `i64` (`(cp.to_i64() + delta.to_i64()).to_u32()`).
8. **UTF-8 construction safety in Blood `0.0.25`:**
   - NEVER call `str.push_byte` with bytes `>= 0x80` (traps!). Use `std.bytes.Bytes` (`push_scalar` / `push_str` / `into_str`) or `std.text.Builder` (`push_scalar` / `push_str` / `finish`).

---

## Wave R1 Sync Audit Addendum (`77ec2d12` → `278a68fb4147d0d954cb6c0c8b82d635f5a2d31e`)

Synced `5` direct commits in `crates/calc-value` + `crates/calc-func/src/processor.rs`:
- **Bucket 1 — X3 (`7a73098d0`):** `Processor.Default` resolves to `NumericMode.Model { model: .Intel }` on Apple Silicon (`macOS` + `aarch64`, tested via pure `default_mode(apple: bool)` helper) and `NumericMode.Fast` elsewhere; exact 4 `Processor` variants preserved.
- **Bucket 1 — X5 (`f5bf73c9c`):** Added `pkg/calc_value/same_bits.blood` (`f64_larger`, `f64_smaller`, `f64_whole_power`) ensuring cross-arch (`x86_64` vs `aarch64`) bit determinism on `-0.0`/`+0.0`, `NaN`, and integer powers including `i32::MIN`.
- **Bucket 1 — X6 (`57ef514a1`):** Raised Excel max row height from `409.0` to `409.5` points in `lib.blood` (`stored_axis_size_with_digit_width`).
- **Bucket 2 — X10 (`3ea7122ac`, `950f33958`):** Added `GridArea.joined` / `GridArea.join_all` (`grid.blood`) and `CalcValue.is_plain` (`value.blood`).
