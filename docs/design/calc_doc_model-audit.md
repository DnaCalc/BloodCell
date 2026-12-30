# `pkg/calc_doc_model` (+ Zero-Regression `pkg/calc_engine` Rewire & `calc_catalogue` Alignment) — Pre-Code Complication Audit

- **Status:** Implemented (C2-1) — Critic-Approved & Verified (Campaign 2, Chunk C2-1)
- **Synced Rust Baseline (`$DNACALC_ROOT`, strictly read-only):** `DnaCalc/DnaCalc` @ `df26904663ca356d8e2217c9f84227b7cc408e0c` (`master`, pinned for Chunks C2-0..C2-4; never modified)
- **Blood Toolchain:** `v0.0.27` (`#b574eb11`, store vintage `#b6a0044a`; verified against `/home/antigravity/.blood/toolchains/v0.0.27/share/skill/{std.sig,pkg.sig,SKILL.md,references/language.md}` and `/home/antigravity/ref-blood/std/json/cursor.blood`)
- **Upstream Rust Scope Audited:**
  - `$DNACALC_ROOT/crates/calc-doc-model/` (`Cargo.toml`, `CONTRACT.md`, all `35` `src/**/*.rs` = `17,042` Rust LOC, `src/presets/{preset-shapes.txt,make-presets.py}` = `8,427` LOC, `tests/number_formats_by_number.rs` + `fixtures/number-formats-by-number.tsv` = `55` rows, `29` Rust unit/integration tests)
  - `$DNACALC_ROOT/crates/calc-doc/tests/acceptance.rs` lines `1380–3600` (`cdoc_m0_1__op_roundtrip` + `cdoc_m0_1__no_engine_dependency`, `4` golden v1 batch JSONs in `crates/calc-doc/tests/fixtures/{cells,axes,sheets,skin_layout}_v1.json`)
  - `$DNACALC_ROOT/crates/calc-value/src/{value.rs,address.rs}` vs BloodCell `pkg/calc_value/`
  - `$DNACALC_ROOT/crates/calc-catalogue/` vs BloodCell `pkg/calc_func/`
- **BloodCell Deliverables Scoped by This Audit (Chunk C2-1):**
  1. **`pkg/calc_value/address.blood` (tiny strictly additive helper, `78` LOC):** Ports `$DNACALC_ROOT/crates/calc-value/src/address.rs` (`column_letters`, `parse_address`, `quoted_sheet`) with zero edits to existing Campaign 1 files.
  2. **`pkg/calc_doc_model/` (Sub-Step C2-1a):** Pure Blood (`caps: []`, `test_caps: []`, zero `ffi`, zero `unsafe`, `deps: [calc_value, calc_syntax]`) implementing the full engine-neutral authored workbook model + duplicate-key-rejecting batch JSON v1 wire codec over `std.json.Pull.with_surrogates(bytes, .Reject)`.
  3. **`tools/gen_preset_shapes.py`:** Deterministic generator producing `pkg/calc_doc_model/preset_shapes_data.blood` from `$DNACALC_ROOT/crates/calc-doc-model/src/presets/preset-shapes.txt` (`186` ECMA-376 shapes, recording exact source SHA-256 & pinned Rust SHA).
  4. **Zero-Regression `pkg/calc_engine` Rewire & Differential Harness Wiring (Sub-Step C2-1b):** Places `pkg/calc_doc_model` cleanly below BOTH `pkg/calc_engine` and `pkg/calc_doc`, deletes `pkg/calc_engine/{model_types,model_root}.blood`, updates `28` internal `calc_engine` files + `4` external files (`pkg/calc_ffi/workbook.blood`, `tools/parity_driver/engine_{captures,dag,bench}.blood`), upgrades `CollapsedPivot` stub to full `PivotState`, preserves all `6` `EXCEL_VS_RUST.md` deviations and all `6` `@budget(max_heap_allocs: 0)` tests, and implements live `doc-model-batch` (`8` rows) in `tools/parity_driver/` + `tools/parity-gate --milestone c2-1`.

---

## 1. Zero-FFI Purity, Dependency DAG & Upstream Prerequisite Audit

### 1.1 Pure-Blood Manifest & Dependency Closure (`cdoc_m0_1__no_engine_dependency`)

`pkg/calc_doc_model/package.blood` MUST satisfy the strict engine-neutral dependency boundary enforced by `$DNACALC_ROOT/crates/calc-doc-model/src/lib.rs:3` and `crates/calc-doc/tests/acceptance.rs:3406-3450`:

```blood
Package {
    name: "calc_doc_model"
    version: "0.1.0"
    src: "."
    caps: []
    test_caps: []
    deps: [
        Dep { name: "calc_value", source: .Path { path: "../calc_value" }, caps: [] }
        Dep { name: "calc_syntax", source: .Path { path: "../calc_syntax" }, caps: [] }
    ]
}
```

- **Zero FFI / zero `unsafe` / zero ambient I/O:** `caps: []`, `test_caps: []`, zero `ffi:` block, zero `allow_ffi: true`, zero `std.Unsafe`, zero `libm` (`std.f64.{sin, cos, tan, atan2, sqrt}` in `preset_geometry.blood` are pure-Blood built-ins per `std.sig:2477-2530, 3166`).
- **Forbidden transitive dependencies:** `calc_doc_model` MUST NEVER depend on `calc_engine`, `calc_fml`, `calc_func`, `calc_doc`, `calc_xml`, `calc_ovba_api`, `calc_vba_bridge`, or `calc_ffi`.
- **Workspace DAG position:** `pkg/calc_doc_model` sits **below both `pkg/calc_engine` and `pkg/calc_doc`**, matching Rust `DnaCalc`'s crate DAG 1:1:
  ```
  pkg/calc_value ──┬──► pkg/calc_syntax ──┬──► pkg/calc_doc_model ──┬──► pkg/calc_engine ──► pkg/calc_ffi
                   │                      │                         └──► pkg/calc_doc (C2-2..C2-4)
                   └──────────────────────┴──► pkg/calc_func ──► pkg/calc_fml ──┘
  ```
  Because Blood `v0.0.27` has no `pub use` re-exports and no struct/enum type aliases (`references/language.md:9-13, 176`), placing `pkg/calc_doc_model` below `pkg/calc_engine` eliminates permanent dual definitions, eliminates O(N) adapter copies across Campaign 3+ `calc_host`, preserves `@budget(max_heap_allocs: 0)` on `calc_engine`, and keeps future Rust resyncs (`git log df269046..HEAD -- crates/calc-doc-model`) single-sourced.

### 1.2 Verified Prerequisite Check: `pkg/calc_value` & `pkg/calc_syntax` at `df269046`

Directly verified against `$DNACALC_ROOT/crates/calc-{value,syntax}/src/` and BloodCell `pkg/calc_{value,syntax}/`:

1. **`ImageValue` & `ImageFormat` (`CachedValue.Image`):** **ALREADY PRESENT AND BIT-EXACT in `pkg/calc_value/value.blood:794-990`!**
   - Verified `ImageFormat` (`Png`, `Jpeg`, `Gif`, `Bmp`, `Tiff`, `Ico`, `Webp` with `sniff`, `extension`, `content_type`), `ImageValue` (`source`, `alt_text`, `sizing`, `height`, `width`, `format`, `bytes`, `picture`, `Eq`, `Hash`, `Show`), `CalcValue.image`, `CalcValue.image_value`, and full unit tests in `pkg/calc_value/calc_value_tests.blood:606-610, 1216-1260`. **Zero edits required for `ImageValue`.**
2. **`calc_syntax` types (`FormulaForm`, `TemplatePlacement`, `SemanticTemplateKey`, `AnchorId`, `DocId`, `NoteId`):** **ALREADY PRESENT AND BIT-EXACT** in `pkg/calc_syntax/dialect.blood:5-35` and `pkg/calc_syntax/view_id.blood:114-185` (with unit tests in `pkg/calc_syntax/calc_syntax_tests.blood:365-390`). **Zero edits required in `pkg/calc_syntax`.**
3. **SURFACED GAP — `crates/calc-value/src/address.rs` (`78` LOC):**
   - Both `$DNACALC_ROOT/crates/calc-doc-model/src/view_part.rs:5` and `structural.rs:17` import `calc_value::{column_letters, parse_address, quoted_sheet}` (and future `calc_doc`/`calc_host` call them extensively).
   - Verified via `rg` that `pkg/calc_value/` does **not** yet export `column_letters`, `parse_address`, or `quoted_sheet`.
   - **Action (strictly additive, zero Campaign 1 churn):** Add `pkg/calc_value/address.blood` (`~85` LOC pure Blood, `caps: []`) implementing `column_letters(column: u32) -> str`, `parse_address(text: str) -> Option<(u32, u32)>`, and `quoted_sheet(name: str) -> str` verbatim from `$DNACALC_ROOT/crates/calc-value/src/address.rs:1-78` (+ unit tests in `pkg/calc_value/address.blood`). Zero existing files in `pkg/calc_value/` are edited.

### 1.3 `calc_catalogue` Alignment Decision (Keep in `pkg/calc_func` for Campaign 2)

Directly verified by `rg -n 'calc_catalogue' $DNACALC_ROOT/crates/calc-{xml,doc-model,doc}` and `rg -c` across BloodCell:
1. Neither `calc-xml` nor `calc-doc-model` depends on `calc-catalogue` (**0** occurrences).
2. `calc-doc` uses **exactly 7 symbols** from `calc-catalogue`:
   - `PARAMETER_PREFIX` (`"_xlpm."`), `USER_DEFINED_FUNCTION_PREFIX` (`"_xludf."`), `strip_ascii_prefix`, `binary_function`, `binary_named_call_spelling`, `EXCEL_FUNCTION_IDS`, and `declaration(SUM)`.
3. **All 7 symbols ALREADY exist and are exported in BloodCell `pkg/calc_func/{catalogue_types,catalogue_file_tables,catalogue_data}.blood`:**
   - `PARAMETER_PREFIX`, `USER_DEFINED_FUNCTION_PREFIX`, `OPTIONAL_PARAMETER_PREFIX`, `FUNCTION_VALUE_PREFIX`, `strip_ascii_prefix`, `binary_function`, `xlsb_function_for_name`, `binary_named_call_spelling`, `EXCEL_FUNCTION_ID_COUNT` (`477`), `EXCEL_FUNCTION_NUM`, `EXCEL_FUNCTION_NAME`, `EXCEL_FUNCTION_ARITY`, `declaration`, `named`.
4. `crates/calc-doc/Cargo.toml:25` ALREADY depends directly on `calc-fml` (which depends on `calc-func`), so extracting `pkg/calc_catalogue` would **not** remove `pkg/calc_func` from `pkg/calc_doc`'s transitive dependency closure.
5. Because Blood `v0.0.27` has no `pub use` re-exports, extracting `pkg/calc_catalogue` below `pkg/calc_func` would force renaming catalogue paths across **72 files in 5 Campaign 1 packages** (`49` in `calc_func` + `23` across `calc_fml`, `calc_engine`, `calc_ffi`, `parity_driver`) for zero decoupling or compile-time benefit.
6. **Decision:** **Keep `calc_catalogue` inside `pkg/calc_func` for Campaign 2** (`0` Campaign 1 churn, `0` regression risk). `pkg/calc_doc` (Chunks C2-2..C2-4) consumes those 7 symbols directly from `pkg/calc_func` alongside `pkg/calc_fml`. Revisit extraction only in Campaign 5 if `calc_xll_values` genuinely needs `calc_catalogue` without `calc_func`.

---

## 2. Bucket 1 — Essential Excel & Wire-Protocol Invariants (All 35 Rust Modules)

Every invariant below is **non-negotiable** and MUST be preserved 100% intact in `pkg/calc_doc_model`.

### 2.1 Core Authored Values, Revision, Sheets, Provenance & Formula Blocks

| ID | Rust Module | Essential Excel / Model Invariant |
|---|---|---|
| **B1-1** | `revision.rs` | `AuthoredRevision(u64)`: `INITIAL = 0`, `new(u64)`, `get() -> u64`, `checked_next() -> Option<AuthoredRevision>` returning `.None` at `u64::MAX` (`18446744073709551615`). |
| **B1-2** | `sheet.rs` | `SheetKey(u32)` (document-stable key, distinct from session `SheetId`); `SheetKind::{Worksheet, Chart}` (default `Worksheet`); `SheetVisibility::{Visible, Hidden, VeryHidden}`; `SHEET_NAME_MAX_UTF16_CODE_UNITS = 31`; `SheetName::new` enforces 1..=31 UTF-16 code units, forbids all 7 code units `:` (`0x3A`), `\` (`0x5C`), `/` (`0x2F`), `?` (`0x3F`), `*` (`0x2A`), `[` (`0x5B`), `]` (`0x5D`), and forbids leading/trailing `'` (`0x27`) — exact `SheetNameError` variants (`Empty`, `TooLong { units }`, `ForbiddenCharacter { unit }`, `BoundaryApostrophe`) and exact Display strings (`acceptance.rs:2079-2087`). |
| **B1-3** | `input.rs` | `FiniteNumber(f64)`: rejects `NaN`/`±Inf`, equality and hashing compare exact `f64::to_bits()` (`-0.0` `0x8000_0000_0000_0000` != `+0.0` `0x0000_0000_0000_0000`, subnormals preserved bit-for-bit). `CellText(ExcelText)`: enforces `len_utf16_code_units() <= 32,767`, preserves unpaired UTF-16 surrogates, admits empty string. `FormulaText`: **`FormulaTextError` has ONLY `.Empty` — verified directly in `input.rs:91-94, 128-139` and `acceptance.rs:2053-2075` that a leading `=` (`"=A1"`, `"=="`) is ADMITTED verbatim** *(note: `wire/mod.rs:124` has a stale comment saying "or begins with `=`", superseded by `input.rs:92` and `acceptance.rs:2059`)*. Preserves `form: FormulaForm` (`Legacy` default on `new` with `explicit_form = false`; `with_form` sets `explicit_form = true`), `unbound_sheets` (case-insensitive dedup, `dc-s2nf4`), `settled_names` (matched via `calc_value.defined_names_equal`), `rewritten()` (preserves `form`, `explicit_form`, `unbound_sheets`, `settled_names`), `detached()`, `materialized()`, `rendered()`, and `same_storage()` (distinguishes `explicit_form` and block membership even when rendered text is equal). `CellInput::{Number, Text, Logical, Error, Formula}` never holds calculated or cached values. |
| **B1-4** | `cache.rs` | Strict provenance separation: `SourcePart { name, crc32, size }`, `CachedValue::{Number(FiniteNumber), Text(CellText), Logical(bool), Error(WorksheetErrorCode), Image(calc_value.ImageValue)}` with `to_value() -> CalcValue`, and `FileCached { value, source }`. File caches never count as calculated and never appear inside `CellInput`. |
| **B1-5** | `formula_block.rs` | `FormulaBlockId { sheet: SheetId, local: u32 }`, `FormulaSaveMode::{SharedGroup, Individual}` (`Legacy -> SharedGroup`, `Dynamic -> Individual`), `FormulaMembership::{Dense, Runs(Vec<(u64, u64)>)}` (inclusive sorted disjoint row-major offsets), `FormulaBlock` (`id`, `extent`, `membership`, `member_count`, `key: Option<SemanticTemplateKey>`, `form`, `source`), `FormulaBlock::new` validation (`id.sheet == extent.sheet`, `extent.contains(anchor)`, non-empty source, `key` matches `form` & `TemplatePlacement::Cell`, non-empty members containing `anchor` unless `retaining`), `FormulaBlock::retaining` (preserves original `anchor` even if anchor cell is later deleted!), `FormulaBlock::contains(at)` via binary search over `Runs`, and `FormulaSourceStats` (`formula_cells`, `retained_sources`, `inline_sources`, `retained_members`, `materialized_members`, `membership_runs: u64`, plus `extent_cells: u64` and `source_utf16_units: u64` using saturating `u64` arithmetic since Blood `v0.0.27` has no `u128` primitive and even 1,000,000 full sheets is `1.7e16 < u64::MAX = 1.84e19`; never renders member text). |

### 2.2 Sparse Paged Cell Storage, NameTable, Definitions, Operations, Root & Structural Edits

| ID | Rust Module | Essential Excel / Model Invariant |
|---|---|---|
| **B1-6** | `cells.rs` | Fixed block geometry: `PAGE_ROWS = 256`, `PAGE_COLUMNS = 16` (`4,096` page rows × `1,024` page cols = exact `MAX_ROWS × MAX_COLUMNS`; `place = (row_off * 16 + col_off) <= 4095` fits `u16`). `CellPage`: sorted ascending `places: Vec<u16>`, parallel `inputs: Vec<CellInput>`, `columns: u16` column-occupancy bitmask, never empty (`build` returns `.None` when empty). `CellPage.get` / `get_view` O(1) uniform-table popcount fast-path (`columns_before`) with binary-search fallback (`cells.rs:189-197`). `CellPage.same_storage()` checks `FormulaText.same_storage()`. **`group_columns` 64-page-row column-mask summary (`dc-f4ueu`, `cells.rs:361-367`):** walking `D:D` beside a full column `A` MUST skip groups/pages whose column mask has zero intersection with query bounds (`O(N)` instead of `O(N^2)`). Row-major `OccupiedCells` / `for_each_in_area` yields `(CellKey, view CellInput)` in strict row-major order (by row, then column) without visiting pages outside bounds. `with_cells_moved` detaches any `FormulaText` block member whose moved coordinate differs from `member_at()`. Campaign 1 zero-alloc fast path: `CellPage.set_existing_in_place` + `ModelRoot.apply_in_place` MUST allocate `0` heap bytes when updating an existing cell in place (`bench_b1_b3.blood:502-523`). |
| **B1-7** | `name_table.rs` | `NameOrigin { lineage: u64, record: NameId }`, `NameNode { id, origin, key, definition, version }`, `NameTable`: full Unicode case-folded lookup via `calc_value.NameKey` (`fold_workbook_name`), monotonic non-recycled `NameId` and `binding_version` across edits AND forks (removed `NameId` is never reissued in the same lineage), file-order preservation (`nodes()` / `definitions()`), `replace_definition` preserving `NameId` and skipping no-op writes, imported duplicate-key fallback retention (`matching()` yields primary first then remaining duplicates in file order; removing primary promotes next duplicate!), `restored_from` & `snapshot_keys` & `restore_records` (`RestoreNames`), and equality comparing live definitions in order (`name_table.rs:94-100`). |
| **B1-8** | `definitions.rs` | Full workbook definitions: `ArrayKind::{Legacy, Dynamic { collapsed }}`, `ArrayFormula` + `Arrays` height-bounded `tallest` index (`dc-h25d7.6`, `definitions.rs:527-546` — `tallest` excluded from `Eq`), `DefinedName` (incl. `hidden`, `comment`, `function`, `vb_procedure`, `xlm`), `ExternalBook` (`retarget` updates `file_name` from last `/` or `\`, mirrors `absolute_target` if `Some`, clears `sheet.cached`), `ExternalName`, `ExternalSheet` (`cached`, `refresh_error`, `cells`, `blanks`), `DataModel`, `ModelMeasure`, `ModelRelationship`, `ModelSnapshot`, `ModelSnapshotProvenance::{WorksheetTables, DecodedModel}`, `ModelSnapshotTable`, `Table` (`new_column_id` monotonic past `last_column_id`, `TableSource::{Query, Xml}`, `TableWords`, `TableStyle` with `medium_accent_theme` `2..=7 -> index+2`), `UnloadedCell::{RichValue, UnresolvedValueMetadata, DataTable, MacroSheet, RejectedFormula { rule, cached }}`, `IterationSettings` (`EXCEL_DEFAULT = { enabled: false, max_iterations: 100, max_change_bits: 0x3f50_624d_d2f1_a9fc }`), `DataTable` (`CELL_LIMIT = 1 << 20`, `row > 1 && col > 1`, `deleted: [bool; 2]`, `what_if`, `moved` preserving `deleted` flags), `DataTableInputs::{Row, Column, Both}`, `RowHidden::{Manual, Filtered}`, and all `34` `Definitions` fields (`text_sources`, `rich_strings`, `styles`, `conditional`, `validations`, `scenarios`, `merges`, `watches`, `review`, `links`, `page_setups`, `tab_colors`, `charts`, `shapes`, `controls`, `stackings`, `sparklines`, `pivots`, `data_model`, `axis_layouts`, `panes`, `filters`, `arrays`, `names`, `tables`, `unloaded`, `hidden_rows`, `macro_enabled`, `vba_argument_help_edits`, `iteration`, `data_tables`, `workbook_name`, `formats`, `external_books`), plus `not_available(at)`, `after_edits(...)`, `sheets()`, `with_unmoved(...)`, `lost_slicers`, and `without_lost_slicers`. |
| **B1-9** | `op.rs` | All `40` upstream `WorkbookOp` variants (`SetTextSources`, `SetStyles`, `SetAutoFilter`, `SetTables`, `SetPageSetup`, `SetTabColor`, `SetCharts`, `SetShapes`, `SetControls`, `SetStacking`, `SetSparklines`, `SetPivots`, `SetDataModel`, `SetValidations`, `SetScenarios`, `SetWatches`, `SetMerges`, `SetReviewLinks`, `SetReviewNotes`, `SetConditionalRules`, `SetCell`, `Clear`, `SetArray`, `SetDataTable`, `SetFormat`, `SetNameFormula`, `RestoreNames`, `SetVbaArgumentHelp`, `RetargetExternalBook`, `SetIteration`, `SetAxisFormat`, `SetDefaultRowHeight`, `SetRowsHiddenByDefault`, `SetDefaultColumnWidth`, `SetFrozenPanes`, `SetPaneLayout`, `EditAxis`, `EditSheet`, `EditSkinLayout`, `EditView` — exact 40 enum variants in `op.rs:33-204`). `RetainedName`, `NameRestoration`. `FrozenPanes` (`(rows != 0 || cols != 0) && rows < MAX_ROWS && cols < MAX_COLUMNS`, `moved`), `SplitPanes` (finite `x >= 0, y >= 0`, `x > 0 || y > 0`, `1 <= row <= MAX_ROWS`, `1 <= col <= MAX_COLUMNS`, `x`/`y` stored as `u64` bits), `PaneLayout::{Frozen, Split}` (`moved`). `Axis::{Rows, Columns}`, `AxisChange::{Insert, Delete}`, `AxisEditError::{FirstOutOfRange, ZeroCount, PastGridEnd}`, `AxisEdit` (`new` bounds check `count <= size - first + 1`, `last() = first + count - 1`). `SheetEdit::{Insert, InsertChartSheet, Rename, Move, Remove, SetVisibility}` (`position: u32 >= 1` / `NonZeroU32`). `OpBatch { base, operations }`. |
| **B1-10** | `root.rs` | `SheetEntry` (`id`, `key`, `name`, `visibility`, `kind`, `lotus_evaluation`), `ModelRootError` (all 6 variants: `DuplicateSheetKey`, `DuplicateSheetId`, `CellOnUnknownSheet`, `BlockOnUnknownSheet`, `DefinitionOnUnknownSheet`, `ArrayWithoutFormula`), `ApplyError` (all 14 variants: `StaleBase`, `RevisionExhausted`, `UnknownSheet`, `AxisEdit`, `SheetEdit`, `PivotStructural`, `Layout`, `ArrayInput`, `ArrayOverlap`, `ForeignRoot`, `UnknownName`, `ExternalBookTarget`, `InvalidNameRestoration`, `ReadOnlyViewPart` + `after(n)` offset shift; no `SheetIdExhausted`). `ModelRoot`: `new`, `with_cells`, `with_layout`, `with_definitions`, `with_initial_data_model`, `with_initial_pivots`, `with_file_identity`, `with_external_books`, `with_view_part`, `with_imported_worksheets`, **`with_formula_storage` (`root.rs:427-515`, replacing only proven-equal legacy non-array/non-data-table/non-table formula storage at the same revision/lineage/edition without stranding partial blocks, keyed by `FormulaBlockId` identity in place of `Arc::as_ptr`/`Arc::ptr_eq` — §3.5)**, `pin`, `same_lineage`, `same_edition`, `edition`, `restored` (preserves `lineage`, allocates new `edition`, bumps `revision`, runs `NameTable::restored_from`, keeps session `workbook_name`/`macro_enabled`), `array_entered` (`dc-v3ikr.52` dynamic array standing re-entry shrink), `table_is_empty`, `totals_formula`, `formula_source_stats`, `apply` (presentation-only `EditView` keeps `revision` unchanged!; validates all sheets/arrays/names/views/panes/auto-filters/page-setups/scenarios/merges/review/external-book-retarget/rows-hidden-by-default auto-listing; prunes `FormulaBlock` survivors; checks legacy `ArrayOverlap` against retained non-touched anchors; `ModelRoot` custom `Eq` compares `revision`, `sheets`, `cells`, `layout`, `view_part`, `definitions` — NOT `lineage`/`edition`, treating `.None` equal to `.Some(b)` when empty/default per §3.2). |
| **B1-11** | `structural.rs` | `StructuralChange::{Axis, RenameSheet, RemoveSheet, MoveSheet}`, `FormulaRewriter` (`relocate`, `formula`, `name`), coordinate transforms `moved_position`, `kept_position`, `source_position` (inserted band inherits `first - 1` or `None` at 1), `moved_run`, `moved_cell`, `moved_area`, `moved_anchor` (respecting `editAs`: `absolute`, `oneCell`, `twoCell`, dropping when both corners deleted). `ModelRoot::apply_structural` runs interleaved non-structural batches + `EditAxis`/`EditSheet` under a single checked revision increment, rewriting cells, names, arrays (requiring surviving anchor), tables (`edit_table_columns`, `column_formulas_follow`, `calculated_cells_of_new_rows`, auto-inserting header text cells for newly inserted columns, moving table `AutoFilter`), `unloaded`, `hidden_rows`, `styles.runs`, `panes`, `axis_layouts`, `data_tables`, `formats`, `text_sources`, `conditional` (relocating rule formulas when anchor shifts!), `validations`, `merges`, `watches`, `review` (`NoteFrame::moved`), `links`, `charts`, `shapes`, `controls`, `sparklines`, `scenarios`, `layout` block anchors, `view_part` anchors, and `PivotState` via `pivots_after_axis_edit` / `pivots_after_rename` + **`PivotEditRefusal::{Unplaceable, InsideOutput { table }}`** with Excel's verbatim message strings (`structural.rs:1373-1382`, including `table.extent()` report-filter protection, full-span delete removing the pivot while keeping its cache, and worksheet `source_range` / `whole_run` rewrite). |

### 2.3 Remaining 17 Domain & Document Modules

| ID | Rust Module | Essential Excel / OOXML Invariant |
|---|---|---|
| **B1-12** | `conditional.rs` | `ConditionalRuleSource { source: Vec<u8>, areas, priority, stop, formulas, threshold_formulas, authored }`, `origin() -> Option<CellKey>` (first cell of first area). |
| **B1-13** | `validation.rs` | `Validation` (all 17 fields incl. `authored_copy`, `source`, `areas: Vec<(u32, u32, u32, u32)>`, `kind`, `operator`, `allow_blank`, `show_input`, `show_error`, `in_cell_dropdown`, `error_style`, `error_title`, `error`, `prompt_title`, `prompt`, `ime_mode`, `formula1`, `formula2`). |
| **B1-14** | `axis_layout.rs` | `AxisFormat` (`size: Option<FiniteNumber>` `>= 0.0`, `hidden`, `custom`, `best_fit`, `outline_level <= 7`, `collapsed < 128` bitmask), `AxisFormatEdit`, `OutlineGroup`, `AxisLayouts` (`rows_hidden_by_default`, `lists_row`, `set_rows_hidden_by_default` clearing default entries when turned off, `cell_visible`, `has_hidden_bands`, `moved` inheriting `first - 1` size with `hidden = false` and `collapsed = 0`, and reattaching surviving collapsed outline groups to their derived summary band!). |
| **B1-15** | `filter.rs` | `CALENDAR_PERIODS` (all 32 exact strings), `FilterOperator` (`xml`, `from_xml`, `symbol`), `FilterPredicate`, `FilterCriteria` (all 8 variants: `Values`, `Dates`, `Top`, `Color`, `Icon`, `Average`, `Calendar`, `Custom`), `AutoFilter` (`arrows_alone`, `has_button`, `move_columns`, `valid` enforcing `MOST_CHOICES = 1_048_576`, `<= 32,767` UTF-16 units, `Top` `0 < p <= 100` or integer `1..=500`, `Icon` `1..=32` & `index < 5`, `Custom` `1..=2` predicates, `filtered_rows` strictly below header row and within area), `valid_date_group` (1..=6 components: year 1..=9999, month 1..=12, day 1..=31, hour 0..=23, min 0..=59, sec 0..=59). |
| **B1-16** | `pivot.rs` | Full `PivotState`, `PivotCaches`, `PivotCache`, `PivotSnapshot`, `PivotSnapshotOrigin::{SourceRead, FileRecords, DataModel}`, `PivotCacheField`, `PivotCalculatedItem`, `PivotCacheGroup`, `SheetPivots`, `PivotTable` (`collapsed`, `sliced_off`, `page_places`, `extent` including report filters + blank row, `is_frame`), `PivotStyle`, `PivotFormat*`, `PivotFilter*`, `PivotPageField`, `PivotDataField`, `PivotField`, `PivotAxisItem`, `PivotItem` (incl. `date_serial`/`of_date_serial`), `PivotIssue`, `period_days`, `date_of`, `serial_of`. |
| **B1-17** | `pivot_groups.rs` | Excel 16.0.20729 PivotTable grouping (`dc-2y7n7`): `GroupUnit::{Range, Seconds, Minutes, Hours, Days, Months, Quarters, Years}`, `PERIODS`, `GroupRange` (`of`, `is_valid` with `MOST = 100_000` and date cap `2_958_466.0`, `attributes`, `numbers` `1e-9` exactness tolerance, `count`, `labels` with `<before`, `low-high` integer `-1` adjustment, `>after`, `:02` seconds/minutes/hours, `Qtr1..4`, item `place` bucketing; in Blood `v0.0.27`, `GroupRange.labels` receives the 4 formatter callbacks directly as second-class function parameters instead of a capturing-closure `GroupText` struct — see §3.8). |
| **B1-18** | `style.rs` | `NumberFormat`, `StyleColor`, `Font` (independent `outline` and `shadow` flags beside `underline`, `bold_off`/`italic_off` for dxf), `TextRun`, `RichText`, `Fill`, `GradientFill`, `GradientStop`, `BorderEdge`, `Border` (incl. `vertical`/`horizontal`), `Alignment` (`justify_last_line`, `reading_order`), `Protection`, `CellFormat` (`quote_prefix`, `pivot_button`, `checkbox`, `apply_*`), `CellStyle` (`is_named` matching both `name` and `local_name` case-insensitively), `TableStyles`, `CustomTableStyle`, `TableStyleElement`, `DifferentialFormat`, `WorkbookColors`, `StyleSources`, `ThemeLooks`, `StyleTable` (`number_format_code`, `number_format_code_with`), **`number_format_like` & `builtin_number_format` matching ALL 55 rows of `fixtures/number-formats-by-number.tsv` + `82 -> None`**, `StyleRun`, `StyleRuns` (`coalesced_cells` horizontal-then-vertical non-bridging merge, `assign` keeping whole-axis defaults below finite exceptions without sorting, `regions` with 64-step coalescing, `moved` preserving full-row/col defaults and inheriting `first - 1` on insert, `style_intersection`). |
| **B1-19** | `drawing.rs` | All drawing-layer types (`ShapeKind`, `DrawingSource`, `CrossFilter`, `Slicer` with `ROW_HEIGHT = 257_175`, `cache: str`, & `filters()`, `PivotSlicer`, `PivotSlicerItem`, `ShapeColour` with recursive `Modified(Box<ShapeColour>, Vec<(str, i64)>)`, `ShapeFill`, `ShapePattern`, `ShapeStyleRef`, `ShapeStyle`, `GeometryPoint`, `GeometryCommand`, `GeometryPath`, `CustomGeometry`, `ShapeGradient`, `ShapeEffects`, `ShapeShadow`, `ShapeGlow`, `ShapeReflection`, `LineEnd`, `ShapeLine`, `ShapeLink`, `ShapeConnection`, `ShapeFit`, `ShapeTextRun`, `RunLook`, `ParagraphLook`, `TextSpace`, `ShapeBody`, `ShapeEquation`, `ShapePicture`, `PictureMedia`, `ThemeFormats`, `Shape` (incl. `slicer: Option<Box<Slicer>>`), `DrawingNode`, `ControlFont`, `ControlList`, `ControlLook`, `FormControl`, `DrawnObject`, `SheetShapes`, `DEFAULT_TEXT_SIZE`, and **`split_macro` / `file_macro`** — preserving quote-aware `!` splitting so `'!'` inside arguments names no workbook, `drawing.rs:986`). |
| **B1-20** | `chart.rs` | All chart types (`DrawingPoint`, `ChartAnchor::{TwoCell, OneCell, Absolute}`, `ChartData`, `ChartTrendline`, `ChartLabels` with `LABEL_FIELDS`, `shows()`, `between()` slice `\n` vs `, `, `ChartErrorBars` with default `end_cap: true`, `ChartMarker`, `ChartPaint`, `ChartPlace`, `ChartEdge`, `ChartGradient`, `ChartBorder`, `ChartDataTable`, `ChartShape`, `ChartShapeEnd`, `ChartBlanks`, `ChartLooks`, `ChartTextStyle`, `MovedPoint`, `Binning`, `ChartSeries`, `ChartAxis`, `ChartPlot`, `Chart`, `SheetCharts`). |
| **B1-21** | `preset_geometry.rs` + `presets/preset-shapes.txt` | All **186** ECMA-376 Part 1 preset shapes (`preset(name, adjust)`, `preset_names() -> [str; 186]` returning all 186 names), `DEGREE = 60_000.0`, `Guides` with all built-in names (`w`, `h`, `l`, `t`, `r`, `b`, `hc`, `vc`, `ss`, `ls`, `cd2`, `cd4`, `cd8`, `3cd4`, `3cd8`, `5cd8`, `7cd8`, `wd{2,3,4,5,6,8,10,12,32}`, `hd{...}`, `ssd{2,4,6,8,16,32}`) and all 17 ECMA-376 20.1.9.11 formula ops (`*/`, `+-`, `+/`, `?:`, `abs`, `at2`, `cat2`, `cos`, `max`, `min`, `mod`, `pin`, `sat2`, `sin`, `sqrt`, `tan`, `val`/default), and `connection_sites(geometry, w, h)` (`rect` 4 sites, `triangle` 6 sites with apex `(0.5, 0.0)`). |
| **B1-22** | `layout.rs` | `BlockId` & `PlacementId` (nonzero 128-bit IDs formatted/parsed strictly as 36-char lowercase `8-4-4-4-12` UUID, rejecting zero, uppercase, braces, bad hyphens), `BlockKind::{Prose, Calculation}`, `ViewKind::{Notebook, Tree, Canvas, Grid}`, `LocatorName` (`PREFIX = "_dna.block."`, `for_block` = `_dna.block.` + 32 lowercase hex digits, 1..=255 ASCII `[A-Za-z_][A-Za-z0-9_.]*`, rejecting A1 cell refs and R1C1 refs, `is()` via `workbook_names_equal`), `Block`, `CanvasArea`, `Placement`, `Spot::{Notebook, Tree, Canvas, Grid}`, `SkinLayoutEdit`, `LayoutError` (all 11 variants & exact Display strings), `SkinLayout` (validation, tree cycle detection, `BlockPlaced`/`HasChildren` refusal, `moved` across axis edits, `without_sheet`). |
| **B1-23** | `view_part.rs` | `VIEW_PART_NAMESPACE = "urn:dnacalc:views:v1"`, `TRAIL_LIMIT = 256`, `NamedTarget::{Name, Table}`, `AnchorResolution::{Bound, Relocated, Orphan}`, `ViewAnchor` (`cells`, `spill`, `orphan`, `object`, `named`, `orphan_saved`, `relocated`, `from_relocation`, `confirmed`, `resolution`), `ViewNote`, `ViewDocument`, `ViewSkin`, `ViewTrailOutcome`, `ViewTrailEvent`, `ViewTrail`, `ViewPart` (`is_opaque`, `mapped(v, sheets, map)`, `with_sheet_renamed(v, from, to)`, `with_table_renamed(v, from, to)`, `readdress` rewriting document JSON `"address"` strings via `std.json.Value` and `calc_value.{column_letters, parse_address, quoted_sheet, fold_workbook_name}`). |
| **B1-24** | `review.rs` | `ReviewSource::{NewNote, Note, Thread}`, `ReviewNote`, `NoteFrame` (`unstated`, `of_anchor`, `anchor`, `moved` via `kept_position`), `NoteCorner`, `NoteStyle`, `NoteSpan` (UTF-16 offsets, scalar boundary checks), `NoteStylePatch`, `ReviewLink`, `note_segments`, `review_thread_text`. |
| **B1-25** | `table_names.rs` | Excel 16.0.20527/20729 table naming (`dc-8wp.16`, `dc-piw0.10`): `free_column_name`, `FreeColumnNames`, `numbered_duplicate` (from 2), `typed_header` (right-hand column gets number even when left-hand column was edited), `table_display_name` (trim spaces, drop `]`, map ` -![\t` to `_`, leading `_` for empty/bad-start/R1C1, trailing `_` for A1/`R`/`C`/`TRUE`/`FALSE`, `_1`/`_2`... collision suffix), `added_column_name` (left neighbor trailing `1..=18` ASCII digits increments by 1, falling back to `numbered_duplicate` if taken, else `free_column_name`). |
| **B1-26** | `page_setup.rs` | `PAGE_SECTIONS` (5 sections, exact field lists), `HEADER_FIELDS` (6 fields), `PageBreak`, `PageSetup` (`get`, `set` auto-populating 6 default `pageMargins` `0.7/0.7/0.75/0.75/0.3/0.3`, `validate` enforcing all 6 margins if present, `<= 255` UTF-16 header units, `<= 1026` breaks within grid bounds, `validate_attribute` for `scale` `10..=400`, `paperWidth`/`paperHeight` unit suffixes `mm/cm/in/pt/pc/pi`, booleans `true/false/0/1`, etc.). |
| **B1-27** | `header_picture.rs` | `HEADER_PICTURE_PLACES = ["LH", "CH", "RH", "LF", "CF", "RF"]`, `VML_ONE = 65_536`, `is_header_picture_place`, `header_picture_place`, `HeaderPicture` (`new`, `svg` with `feColorMatrix`/`feComponentTransfer` sRGB filter). |
| **B1-28** | `sparkline.rs` | `Sparkline { data, cell }`, `SparklineGroup` (all 20 fields + `colour(element)`). |
| **B1-29** | `scenario.rs` | `ScenarioInput { at, value: ExcelText, number_format, deleted, undone }`, `WorksheetScenario`, `WorksheetScenarios { entries, unread }`. |

### 2.4 Wire Batch JSON v1 Protocol Invariants (`wire/{mod,capability,value,json}.rs`)

| ID | Invariant | Exact Specification (Verified from `wire/*.rs` & `acceptance.rs:1656-3325`) |
|---|---|---|
| **B1-30** | **Canonical frame & output byte layout** | `BATCH_FORMAT = "dnacalc/workbook-op-batch"`, `BATCH_VERSION = 1`. Compact JSON, zero whitespace, fixed key order: `{"format":"dnacalc/workbook-op-batch","version":1,"base":<u64>,"operations":[<env>,...]}`. Each envelope: `{"capability":"<cap>","version":1,"op":"<op>","args":{<fields in exact declaration order>}}`. Byte-for-byte identical to `crates/calc-doc/tests/fixtures/{cells,axes,sheets,skin_layout}_v1.json`. |
| **B1-31** | **All 4 v1 capabilities & 16 operations** | `op_capabilities()` returns exactly 4 capabilities in order:<br>1. `cells` v1: `set_cell { sheet, row, column, input }`, `clear { sheet, top, left, bottom, right }`<br>2. `axes` v1: `insert_rows`, `delete_rows`, `insert_columns`, `delete_columns` (each `{ sheet, first, count }`)<br>3. `sheets` v1: `insert { key, name, position }`, `rename { sheet, name }`, `move { sheet, position }`, `remove { sheet }`, `set_visibility { sheet, visibility }`<br>4. `skin_layout` v1: `create_block { block, kind, sheet, top, left, bottom, right }`, `remove_block { block }`, `add_placement { placement, block, spot }`, `move_placement { placement, spot }`, `remove_placement { placement }`. |
| **B1-32** | **All 18 `DecodeError` variants & exact `at` paths** | Exact 18 variants: `Syntax { detail }`, `UnknownFormat { at, format }`, `UnsupportedVersion { at, envelope, found, supported }`, `UnknownCapability { at, capability }`, `UnknownOperation { at, capability, operation }`, `UnknownField { at, field }`, `DuplicateField { at, field }`, `MissingField { at, field }`, `Malformed { at, expected }`, `NonFiniteNumber { at, bits }`, `TextTooLong { at, units }`, `InvalidFormula { at, error }`, `InvalidSheetName { at, error }`, `UnknownSheetKey { at, key }`, `SheetKeyInUse { at, key }`, `InvalidCell { at, error }`, `InvertedArea { at }`, `InvalidAxisEdit { at, error }`. Exact `at` paths: `$`, `$.format`, `$.version`, `$.base`, `$.operations`, `$.operations[i]`, `$.operations[i].capability`, `$.operations[i].version`, `$.operations[i].op`, `$.operations[i].args`, `$.operations[i].args.<field>`, `$.operations[i].args.input.<kind>`, `$.operations[i].args.spot.<view>.<field>`. Exact `expected` strings in `Malformed` (e.g., `"an object"`, `"a string"`, `"an integer from 0 to 18446744073709551615"`, `"an integer from 0 to 4294967295"`, `"an integer from 1 to 4294967295"`, `"an array of operations"`, `"4 lowercase hex digits per UTF-16 code unit"`, `"16 lowercase hex digits of binary64 bits"`, `"\"visible\", \"hidden\" or \"very_hidden\""`, `"exactly one of number, text, logical, error or formula"`, `"true or false"`, `"the wire name of a worksheet error code"`, `"a formula with explicit form and text"`, `"\"prose\" or \"calculation\""`, `"exactly one of notebook, tree, canvas or grid"`). |
| **B1-33** | **Exact fail-closed precedence (`format`→`version`, `capability`→`version`)** | Frame: check `lone_text("$", "format")` → `UnknownFormat` BEFORE `lone_unsigned("$", "version")` → `UnsupportedVersion` BEFORE `Fields::new("$", FRAME_FIELDS)` (`UnknownField`/`DuplicateField`/`MissingField`). Envelope: check `lone_text(at, "capability")` → `UnknownCapability` BEFORE `lone_unsigned(at, "version")` → `UnsupportedVersion` BEFORE `Fields::new(at, ENVELOPE_FIELDS)` → `op` → `args`. Thus a v2 message with extra unknown fields MUST fail `UnsupportedVersion` (never `UnknownField`), and a duplicate `format`/`version`/`capability` alongside an unknown field MUST fail `DuplicateField` (never `UnknownField`) (`acceptance.rs:2432-2663`). |
| **B1-34** | **Strict `DuplicateField` refusal at EVERY nesting level** | Every JSON object at frame, envelope, `args`, `input`, `formula` explicit object, `spot`, and `spot.<view>` levels keeps all parsed `(key, Node)` pairs in source order; any repeated decoded key (including JSON-escaped equivalents like `"\u0066ormat"`) fails `DecodeError.DuplicateField { at, field }`. |
| **B1-35** | **Exact wire encodings for scalars, text, errors, formulas, UUIDs, spots** | • `u64` decimal integers `0..=18446744073709551615` (rejects negatives, `-0`, `1.0`/`1.5`, `1e2`, `2^64`, strings).<br>• `FiniteNumber`: exactly 16 lowercase hex digits (`8000000000000000` for `-0.0`, `0000000000000001` min subnormal, `7fefffffffffffff` max finite; `NaN`/`±Inf` → `NonFiniteNumber`).<br>• `ExcelText`/`SheetName`: 4 lowercase hex digits per UTF-16 code unit (preserving unpaired surrogates like `00410062d83d`).<br>• `WorksheetErrorCode`: exact 14 lowercase wire names (`null`, `div0`, `value`, `ref`, `name`, `num`, `na`, `busy`, `getting_data`, `spill`, `calc`, `field`, `blocked`, `connect`).<br>• `FormulaText`: implicit form encodes as `{"formula":"<hex>"}`, explicit form encodes as `{"formula":{"form":"dynamic"|"legacy","text":"<hex>"}}`; decoder accepts both.<br>• `BlockId`/`PlacementId`: 36-char lowercase UUID (`8-4-4-4-12`), nonzero; `Option<PlacementId>` is `null` or UUID.<br>• `Spot`: single-key tagged object (`notebook`/`tree`/`canvas`/`grid`).<br>• Sheet key resolution uses `root` as-is (does not observe earlier `insert`/`remove` in the same batch), while `claimed` tracks `SheetKeyInUse` across multiple inserts in the same batch. |
| **B1-36** | **All 20 `EncodeError` variants & exact operation check order** | Exact 20 variants in `wire/mod.rs:221-287`: `VbaArgumentHelp`, `ExternalBookTarget`, `ViewPart`, `TextSources`, `PageSetup`, `TabColor`, `Charts`, `Pivots`, `ReviewNotes`, `AutoFilter`, `Tables`, `ConditionalRules`, `UnknownSheet`, `SheetKeyInUse`, `ArrayFormula`, `CellFormat`, `NameFormula`, `Iteration`, `FrozenPanes`, `AxisFormat`. `encode_batch` checks each operation in batch index order, refusing non-v1 `WorkbookOp` variants (`wire/mod.rs:383-468`, including `SetShapes`/`SetControls`/`SetStacking`/`SetSparklines`/`InsertChartSheet -> Charts`, `SetMerges`/`SetWatches`/`SetValidations`/`SetScenarios -> ReviewNotes`, `SetStyles -> CellFormat`, `SetDataTable -> ArrayFormula`, `SetDataModel -> Pivots`, `RestoreNames -> NameFormula`, `SetPaneLayout -> FrozenPanes`, `SetDefaultRowHeight`/`SetRowsHiddenByDefault`/`SetDefaultColumnWidth -> AxisFormat`) before checking `UnknownSheet` / `SheetKeyInUse`. |

---

## 3. Bucket 2 — Real Invariants, Upgraded Idiomatically in Blood `v0.0.27`

Every Blood `v0.0.27` API below has been directly verified against `std.sig`, `references/language.md`, and `/home/antigravity/ref-blood/std/json/cursor.blood`.

### 3.1 Duplicate-Key-Retaining JSON Parser Over `std.json.Pull.with_surrogates(bytes, .Reject)`

Replaces `serde = "=1.0.229"` + `serde_json = "=1.0.154"` (`NodeVisitor`) with ~110 LOC pure-Blood recursive descent over `std.json.Pull`:

- **Verified `std.sig` / `cursor.blood` signatures:**
  - `std.json.Pull.with_surrogates(src: [u8], surrogates: std.json.Surrogates) -> std.json.Pull` (`std.sig:1975`, `cursor.blood:1511`; `std.json.Surrogates.Reject` rejects unpaired surrogate escapes in JSON strings/keys, matching `serde_json`).
  - `std.json.MAX_DEPTH: u64 = 128` (`std.sig:2047`; enforced automatically inside `enter_object` and `enter_array`, matching `serde_json`'s default recursion limit of `128`).
  - `Pull.peek_kind(p) -> std.json.Kind fails { std.json.Bad }` (`std.sig:1984`).
  - `Pull.read_null(mut p)`, `Pull.read_bool(mut p) -> bool`, `Pull.read_str(mut p) -> str`, `Pull.read_raw(mut p) -> [u8]` (`std.sig:1985-1993`).
  - `Pull.enter_array(mut p)`, `Pull.next_elem_kind(mut p) -> Option<std.json.Kind>` (`std.sig:1978, 1980`).
  - `Pull.enter_object(mut p)` (`std.sig:1979`).
  - **`Pull.next_field_key_bytes(mut p, mut scratch: std.bytes.Bytes) -> Option<[u8]> from { p, scratch } fails { std.json.Bad }` (`std.sig:1983`, `cursor.blood:1673-1712`):**
    - **CRITICAL VERIFIED FINDING:** `Pull.next_field_key(mut p)` (`cursor.blood:1657-1662`) returns the **raw unquoted byte slice** WITHOUT decoding JSON escape sequences! Using `next_field_key()` directly would miss escaped duplicate keys such as `{"format":"...","\u0066ormat":"..."}`.
    - By contrast, `Pull.next_field_key_bytes(mut p, mut scratch)` borrows the input zero-copy for plain keys AND decodes JSON escapes (honoring `p.surrogates = .Reject`) into reusable `scratch: std.bytes.Bytes` for escaped keys, yielding valid UTF-8 bytes converted via `std.text.from_utf8_slice(kb)` into owned `str` and pushed into `Vec<(str, Node)>` in exact source order WITHOUT deduplicating!
    - **MANDATORY BORROW-LIFETIME SCOPE RULE (B-6):** Because `next_field_key_bytes` returns `Option<[u8]> from { p, scratch }`, the borrowed slice `kb` borrows BOTH `p` and `scratch`. Writing `while p.next_field_key_bytes(mut scratch)? is .Some(kb) { ... parse_node(mut p, mut scratch)? }` keeps `kb` live across the recursive `mut p`/`mut scratch` call and will be rejected by Blood's borrow checker! Workers MUST extract `key_opt: Option<str>` inside a scope-ending `match` block (converting `std.text.from_utf8_slice(kb)`'s `std.Malformed` to `DecodeError.Syntax`) so `kb`'s borrow ends **before** recursing into `parse_node(mut p, mut scratch)?`:
      ```blood
      loop {
          let key_opt: Option<str> = match p.next_field_key_bytes(mut scratch)? {
              .Some(kb) => {
                  let k: str = try {
                      std.text.from_utf8_slice(kb)?
                  } catch {
                      std.Malformed { .. } => fail DecodeError.Syntax { detail: "invalid UTF-8 in JSON object key" }
                  }
                  .Some(k)
              }
              .None => .None
          }
          // `kb`'s borrow from `{ p, scratch }` has ended here; safe to recurse:
          match key_opt {
              .Some(key) => {
                  let val: Node = parse_node(mut p, mut scratch)?
                  fields.push((key, val))
              }
              .None => break
          }
      }
      ```
  - **Number classification (`Kind.Number`):** Call `let raw: [u8] = p.read_raw()?` (validates full RFC 8259 number grammar — malformed numbers like `01`, `1.`, `-` fail `std.json.Bad` → `DecodeError.Syntax`). Then scan `raw`:
    - If every byte is `'0'..'9'` (note RFC 8259 already ruled out leading zeros like `01`, and `-0`, negatives, fractions `1.0`/`1.5`, exponents `1e2` all contain non-digit bytes `-`, `.`, `e`, `E`), parse with checked `u64` (`acc * 10 + d <= u64::MAX`): fits → `Node.Unsigned(val)`, overflow (`>= 2^64`) → `Node.OtherNumber`.
    - Otherwise → `Node.OtherNumber`.
    - Why `read_raw()` beats trying `read_u64()` + fallback: `read_u64()` consumes/fails via `std.json.Bad` on `-1`/`1.5`/`2^64`, whereas `read_raw()` succeeds cleanly on EVERY valid RFC 8259 number and fails ONLY on genuine JSON syntax errors, giving 100% clean separation between `DecodeError.Syntax` and `DecodeError.Malformed`!
  - **Trailing-byte & empty-input rejection:** After reading the single root `Node`, check `if !p.at_end() { fail DecodeError.Syntax { detail: "trailing characters after JSON value" } }` (`std.sig:1977`, `cursor.blood:1536`). Any `std.json.Bad` from `Pull` maps to `DecodeError.Syntax { detail: bad.format() }` (always non-empty, matching `acceptance.rs:2038-2051`).
  - **Document JSON address rewriting (`view_part.blood` `readdress`):** Whereas wire batch decoding uses `std.json.Pull` to reject duplicate keys, `ViewPart.readdress` (`view_part.rs:480-512`) parses arbitrary ViewDocument JSON bodies to update `"address"` fields beside known `"anchor"`/`"id"` keys. In Blood `v0.0.27`, `view_part.blood` uses `std.json.Value` directly via `std.json.decode_value_bytes(doc.body.as_bytes(), std.json.MAX_DEPTH)` (`std.sig:2051`) and re-serializes changed bodies with `std.json.encode<std.json.Value>(body)` (`std.sig:1928`) — zero `serde_json` dependency, pure `caps: []`.

### 3.2 Value Semantics + `Option<Box<T>>` Replacing Linear `std.sync.Shared<T>` & `Arc<T>`

- Verified directly in `std.sig:5194`: `std.sync.Shared<T>` is a **`linear struct`** (non-`Discard`). Storing `Shared<T>` inside `ModelRoot` or `Definitions` would make `ModelRoot` linear, breaking `Discard`, `Vec<ModelRoot>`, `Option<ModelRoot>`, test assertions, and all Campaign 1 `calc_engine`/`calc_ffi` callers.
- **Blood-native design:**
  - `ModelRoot`, `Definitions`, `SheetPages`, `CellPage`, `NameTable`, `StyleTable`, `AxisLayouts`, `PivotState`, `DataModel`, `SkinLayout`, and `ViewPart` are all standard non-linear (`Discard + Portable + Shareable`) value types.
  - **Zero-allocation cold footprint for calc-only workbooks (B1–B3 & `@budget` preservation):** Heavy document-only subtrees inside `ModelRoot` and `Definitions` are stored as `Option<Box<T>>` (default `.None` = 8-byte null pointer, **0 heap allocations** when absent!):
    - On `ModelRoot`: `layout: Option<Box<SkinLayout>>`, `view_part: Option<Box<ViewPart>>`.
    - On `Definitions`: `styles: Option<Box<StyleTable>>`, `pivots: Option<Box<PivotState>>`, `data_model: Option<Box<DataModel>>`, `rich_strings: Option<Box<std.BTreeMap<u32, RichText>>>`, `text_sources: Option<Box<std.BTreeMap<CellKey, Vec<u8>>>>`, and optional boxed doc maps for `charts`, `shapes`, `controls`, `stackings`, `sparklines`, `page_setups`, `review`, `links`, `scenarios`, `validations`, `conditional`, `tab_colors`, `watches`, `merges`, `panes`, `vba_argument_help_edits`.
    - **MANDATORY `Option<view T>` ACCESSOR, EMPTY-TO-`.None` NORMALIZATION & CUSTOM `Eq` RULE (B-1):**
      - Because `SkinLayout`, `ViewPart`, `StyleTable`, `PivotState`, and `DataModel` hold `Vec`/`BTreeMap` fields and are **NOT `const`-constructible** in Blood `v0.0.27`, a function CANNOT return `view T` pointing to a static or local empty default when `.None` (`view_escapes`).
      - Therefore, every `Option<Box<T>>` field MUST expose:
        1. **Zero-copy borrowing accessor returning `Option<view T>`:**
           - `ModelRoot.layout_view(r: ModelRoot) -> Option<view SkinLayout> from { r }`
           - `ModelRoot.view_part_view(r: ModelRoot) -> Option<view ViewPart> from { r }`
           - `Definitions.styles_view(d: Definitions) -> Option<view StyleTable> from { d }`
           - `Definitions.pivots_view(d: Definitions) -> Option<view PivotState> from { d }`
           - `Definitions.data_model_view(d: Definitions) -> Option<view DataModel> from { d }`
           (and matching `*_view` accessors for any other boxed `Definitions` subtrees).
        2. **Owned-default getter returning `T`:**
           - `ModelRoot.layout(r: ModelRoot) -> SkinLayout` (returns `SkinLayout.empty()` when `.None`, clones boxed value when `.Some`)
           - `ModelRoot.view_part(r: ModelRoot) -> ViewPart` (returns `ViewPart.empty()` when `.None`)
           - `Definitions.styles(d: Definitions) -> StyleTable` (returns `StyleTable.default()` when `.None`)
           - `Definitions.pivots(d: Definitions) -> PivotState` (returns `PivotState.default()` when `.None`)
           - `Definitions.data_model(d: Definitions) -> DataModel` (returns `DataModel.default()` when `.None`)
        3. **Empty-to-`.None` normalization in every mutator:** Every builder/setter/edit path (`with_layout`, `EditSkinLayout`, `with_view_part`, `EditView`, `SetStyles`, `SetPivots`, `SetDataModel`, `apply_structural`, etc.) MUST normalize empty/default boxed subtrees back to `.None` (e.g., removing the last `SkinLayout` block or calling `SetStyles(StyleTable.default())` stores `.None`).
        4. **Custom `impl std.Eq` on `ModelRoot` and `Definitions`:** Derived `Eq` on `Option<Box<T>>` treats `.None != .Some(Box(T.empty()))`. Both `ModelRoot` and `Definitions` MUST implement custom `std.Eq` via a shared helper `opt_box_eq(a, b, is_empty)` that treats `.None` as equal to `.Some(b)` whenever `is_empty(b.view())` is `true` (and for `ModelRoot`, compares `revision`, `sheets`, `cells`, `layout`, `view_part`, `definitions` while excluding `lineage`/`edition`).
    - When `ModelRoot.apply_in_place` runs on a calc-only workbook (Campaign 1 B1–B3), all `.None` doc boxes copy as null pointers with **0 heap allocations and 0 deep clones**.
  - **Mapping of the 2 Rust `Arc::ptr_eq` unit tests:**
    - `shared.rs:70` (`a_copy_stays_as_it_was_when_the_other_changes`) and `structural.rs:1118` (`pages_before_an_edit_stay_shared`) assert `Arc::ptr_eq` in Rust.
    - Under Blood's value semantics, `ModelRoot.apply()` and `ModelRoot.apply_structural()` preserve **100% of observable immutability** (the pre-edit `ModelRoot` retains exact pre-edit revision, sheets, pages, and cell inputs untouched while the new `ModelRoot` holds the updated pages). In BloodCell tests, the two `Arc::ptr_eq` assertions translate directly to observable value-immutability & unchanged-page equality assertions (`old_root.page_of(at) == new_root.page_of(at)` + `old_root.cell(edited_at)` unchanged).

### 3.3 Paged 256×16 `CellPage` + Arena-Indexed `SheetPages` with `view CellInput` & `@budget(max_heap_allocs: 0)` Fast Path

- Verified Blood `v0.0.27` `view` rules (`references/language.md:119-120` and live Campaign 1 code in `pkg/calc_engine/model_root.blood:570-572`): returning `Option<view CellInput>` from a read-borrowed receiver (`p: CellPage`, `s: SheetPages`, `r: ModelRoot`) borrows directly from the page's `Vec<CellInput>` with **zero clone and zero heap allocation**.
- **CRITICAL BLOOD `v0.0.27` `BTreeMap` CONSTRAINT (B-2):** Directly verified in `std.sig:434-456` and `ref-blood/std/btree/btree.blood:730-850`, `std.BTreeMap` has **NO `get_mut` and NO `update` method**. Removing and re-inserting a `CellPage` via `BTreeMap.remove` + `BTreeMap.insert` can trigger `btree_rebalance_after_remove` / `btree_alloc_val` node splits — **allocating on the heap and breaking `@budget(max_heap_allocs: 0)`!** Calling `BTreeMap.remove` + `insert` on the in-place update path is **strictly forbidden**.
- **Blood-native arena-indexed `SheetPages` layout (preferred design):**
  - `CellPage { page_row: u16, page_column: u16, places: Vec<u16>, inputs: Vec<CellInput>, columns: u16 }`:
    - Exact `PAGE_ROWS = 256`, `PAGE_COLUMNS = 16`, ascending `places`, `columns: u16` bitmask.
    - `CellPage.get_view(p: CellPage, row: u32, col: u32) -> Option<view CellInput> from { p }` using the exact O(1) uniform-table popcount probe (`columns_before`) + binary search fallback (`cells.rs:189-197`).
    - `CellPage.set_existing_in_place(mut p: CellPage, place: u16, move input: CellInput) -> bool`: if `place` already exists in `p.places`, overwrites `p.inputs[idx] = move input` in place with **0 heap allocations** and returns `true` (used by `ModelRoot.apply_in_place` to preserve `bench_b1_b3.blood:502-523`'s `@budget(max_heap_allocs: 0)` gate!).
  - `SheetPages` uses a flat arena + sorted key index (mirroring `std.BTreeMap`'s own `values`/`val_node` arena design):
    - `page_index: std.BTreeMap<u32, u32>` mapping packed row-major page ID `page_key(page_row, page_col) = (page_row << 10) | page_col` (`page_row < 4096`, `page_col < 1024`, fits in 22 bits of `u32`, preserving natural row-major page order!) → dense `slot: u32` in `pages`.
    - `pages: Vec<CellPage>`: dense page storage. When an empty page is removed, perform `pages.swap_remove(slot)` and update the moved last page's `page_index` entry back-pointer to `slot`.
    - **Hot-path performance & `@budget(max_heap_allocs: 0)` guarantee:**
      - `SheetPages.get_view(s: SheetPages, row: u32, col: u32) -> Option<view CellInput> from { s }` is a single `page_index.get(pk)` lookup followed by a 1-hop `s.pages[slot].get_view(row, col)` (0 clones, 0 allocs).
      - `SheetPages.set_existing_in_place(mut s: SheetPages, row: u32, col: u32, move input: CellInput) -> bool` is a direct 1-lookup `s.page_index.get(pk)` → `s.pages[slot].set_existing_in_place(place, move input)` with **0 heap allocations, 0 sentinel pages, and 0 `BTreeMap` mutations**.
      - Custom `impl std.Eq` on `SheetPages` iterates `page_index` in sorted `page_key` order and compares the corresponding `pages[slot]` values (so `swap_remove` slot ordering never affects observable equality!).
    - `group_columns: std.BTreeMap<u32, std.BTreeMap<u32, u16>>` (64-page-row group → `page_col` → OR of `CellPage.columns` masks, preserving the exact `dc-f4ueu` O(N) column-skip invariant from `cells.rs:361-367`!).
    - `for_each_in_area(s: SheetPages, sheet: SheetId, area: GridArea, visit: (CellKey, view CellInput) -> bool)` + `occupied_cells(...)` delivering exact row-major iteration (walking `page_index` in ascending `page_key` order) without cloning `CellInput`s and skipping empty groups/pages via `group_columns` and `page.columns & col_mask != 0`.
  - `ModelRoot.apply_in_place(mut r: ModelRoot, batch: OpBatch) fails { ApplyError }` is retained alongside immutable `ModelRoot.apply(r: ModelRoot, batch: OpBatch) -> ModelRoot fails { ApplyError }` so Campaign 1's `bench_b1_b3.blood` `@budget(max_heap_allocs: 0)` and B1–B3 speedups stay 100% intact.

### 3.4 Compact Static Table Design for `preset-shapes.txt` (`186` Shapes, Zero `OnceLock`, Zero Compile Blowup)

- Blood `v0.0.27` has no `include_bytes!`/`include_str!` macro.
- Generating nested struct/Vec literals for `8,361` lines of preset commands would inflate AST size and slow compilation.
- **Blood-native upgrade:**
  - Create deterministic generator `tools/gen_preset_shapes.py` reading `$DNACALC_ROOT/crates/calc-doc-model/src/presets/preset-shapes.txt` (`118,062` bytes, `186` shapes) and writing `pkg/calc_doc_model/preset_shapes_data.blood` containing:
    - Header comment recording exact pinned Rust SHA (`df26904663ca356d8e2217c9f84227b7cc408e0c`) and exact SHA-256 of `preset-shapes.txt`.
    - `pub const PRESET_SHAPE_COUNT: u64 = 186u64`
    - `pub const PRESET_SHAPE_NAMES: [str; 186] = [ ... ]` *(sorted strictly ascending lexicographically by ASCII byte order)*
    - `pub const PRESET_SHAPE_BODIES: [str; 186] = [ ... ]` *(parallel array; each entry is one raw compact string containing the preset's `a`/`g`/`x`/`r`/`p`/`M`/`L`/`A`/`Q`/`C`/`Z` lines separated by `\n`)*.
  - `preset(name: str, adjust: [(str, i64)]) -> Option<CustomGeometry>` performs an `O(log 186) <= 8` step binary search on `PRESET_SHAPE_NAMES` and parses **only** that single ~45-line preset body on demand (`< 10 µs`), applying `adjust` overrides (`"val $v"`).
  - **`pub fn preset_names() -> [str; 186]`** returns `PRESET_SHAPE_NAMES` directly (fixed-size array matching Blood `v0.0.27`'s slice-lender rule, since unsized `[str]` cannot be returned from a zero-argument function; fixed arrays auto-borrow to `[str]` at slice call sites, matching `WorksheetErrorCode.all() -> [WorksheetErrorCode; 14]`).
  - **Benefits:** Only `372` flat string constants (fast compile, benefits from Blood `v0.0.27` bulk-copy constant array literals `#12030`), **zero `OnceLock`**, **zero global mutable state**, 100% `caps: []` and `Shareable`.

### 3.5 Concrete Value-Typed `FormulaTemplateSource` & `FormulaBlockId` Storage Identity (Zero `Arc<dyn Trait>`, Zero `OnceLock`)

- Verified across the entire `$DNACALC_ROOT` workspace that `crates/calc-doc/src/load/sheet.rs:183` (`SharedSource`) is the **sole** implementation of `FormulaTemplateSource` in Rust, and `crates/calc-doc/src/load/shift.rs:190-202` represents shifted shared-formula spans using a 3-variant `Piece` enum (`Kept`, `Column`, `Row`) so shared formulas with **whole-row (`1:3`) and whole-column (`A:C`) references** render accurately without requiring both axes on every span.
- In Blood `v0.0.27` (no `Arc<dyn Trait>` and no `@interior_mut` `OnceLock` in user packages per `language.md:149`), represent `FormulaTemplateSource` as a pure value struct matching `shift.rs:190-202`:
  ```blood
  pub enum FormulaTemplatePiece {
      Kept { text: str }
      Column { value: u32, absolute: bool, text: str }
      Row { value: u32, absolute: bool, text: str }
  }
  pub struct FormulaTemplateSource {
      pub anchor: calc_value.CellKey
      pub source: calc_value.ExcelText
      pub pieces: Vec<FormulaTemplatePiece>
  }
  ```
  - `FormulaTemplateSource.render(src: FormulaTemplateSource, at: calc_value.CellKey) -> calc_value.ExcelText` returns `src.source.clone()` when `at == src.anchor` or `src.pieces.is_empty()`, otherwise walks `src.pieces`, shifting relative `Column` pieces by `(at.col - anchor.col)` (formatted via `calc_value.column_letters`) and relative `Row` pieces by `(at.row - anchor.row)` while emitting `Kept` and `absolute == true` pieces verbatim.
  - `FormulaBlock` stores `id: FormulaBlockId`, `extent: GridArea`, `membership: FormulaMembership`, `member_count: u64`, `key: Option<SemanticTemplateKey>`, `form: FormulaForm`, `source: FormulaTemplateSource`.
  - `FormulaSourceStats` uses `u64` for all counts, including `extent_cells: u64` and `source_utf16_units: u64` accumulated via saturating `u64` arithmetic (since Blood `v0.0.27` has no `u128` primitive).
  - `FormulaText` stores `inline_text: Option<ExcelText>`, `block: Option<Box<FormulaBlock>>`, `member_at: Option<CellKey>`, `form`, `explicit_form`, `unbound_sheets`, `settled_names`.
    - `FormulaText.rendered(f: FormulaText) -> calc_value.ExcelText` (and Campaign 1 compatibility alias `FormulaText.text(f: FormulaText) -> calc_value.ExcelText`) returns the cached `inline_text` or renders `block.source.render(member_at)` on demand without mutating `f`.
    - `FormulaText.inline_text_view(f: FormulaText) -> Option<view calc_value.ExcelText> from { f }` borrows `inline_text` zero-copy when materialized/inline.
    - `FormulaText.materialize(mut f: FormulaText)` caches `inline_text`; `FormulaText.materialized(f: FormulaText) -> bool` reports `inline_text is .Some(_)`.
    - **Block identity via `FormulaBlockId` (replacing Rust `Arc::as_ptr` / `Arc::ptr_eq`):** Both `FormulaText.same_storage` and **`ModelRoot.with_formula_storage(r: ModelRoot, replacements: Vec<(calc_value.CellKey, FormulaText)>) -> Option<ModelRoot>`** (`root.rs:427-515`, called by `crates/calc-doc/src/formula_sources.rs:245`) identify shared blocks by `block.id()` (`FormulaBlockId`) rather than heap pointer address. `with_formula_storage` enforces every upstream invariant: legacy-only, not inside an array/data-table/table, `text.member_at() == Some(at)`, `held.form() == text.form()`, `held.is_form_explicit() == text.is_form_explicit()`, `held.rendered() == block.source().render(at)`, no duplicate target cells, no stranded half-replaced old `FormulaBlockId`, exact `member_count` match per target `FormulaBlockId`, and identical `(revision, lineage, edition)` on the returned `ModelRoot`. Fully `Discard + Eq + Show + Shareable`!

### 3.6 Explicit Table-Driven Capability Dispatch Replacing `macro_rules!` (`wire_capability.blood`)

- Replaces Rust's nested `capability!` / `capabilities!` `macro_rules!` (`wire/capability.rs:92-243`) with clean explicit Blood types and functions in `wire_capability.blood` (B-1):
  - Because Blood `v0.0.27` cannot store unsized slices (`[str]`) inside `const` structs or return unsized `[OpCapability]` from zero-arg functions, define:
    ```blood
    @derive(Eq, Show)
    pub struct OpCapability {
        pub name: str
        pub version: u32
        pub operations: Vec<str>
    }
    pub fn op_capabilities() -> Vec<OpCapability>
    ```
  - `op_capabilities()` constructs the 4 v1 capability descriptors (`cells`, `axes`, `sheets`, `skin_layout`) from a single authoritative descriptor table/constants in `wire_capability.blood` (`CAP_CELLS_OPS: [str; 2]`, `CAP_AXES_OPS: [str; 4]`, `CAP_SHEETS_OPS: [str; 5]`, `CAP_SKIN_LAYOUT_OPS: [str; 5]`), paired with an exhaustive `match` over `WireOp` (`Cells`, `Axes`, `Sheets`, `Layouts`) so `op_capabilities()`, writer, and decoder stay strictly in sync without macro complexity.

### 3.7 `FormulaRewriter` as a Pure Blood `service` with Default `Unchanged` Layer

- Matches Campaign 1's proven pattern (`pkg/calc_engine/model_root.blood:973-1019`):
  ```blood
  pub service FormulaRewriter default FormulaRewriter.Unchanged {
      fn relocate(root: ModelRoot, formula: FormulaText, from: calc_value.CellKey, to: calc_value.CellKey) -> Option<FormulaText>
      fn formula(root: ModelRoot, formula: FormulaText, at: calc_value.CellKey, change: StructuralChange) -> Option<FormulaText>
      fn name(root: ModelRoot, formula: str, scope: calc_value.NameScope, change: StructuralChange) -> Option<str>
  }
  ```
  - Zero vtable overhead, zero `&dyn FormulaRewriter` lifetime plumbing; `pkg/calc_engine/structural.blood` provides `layer LiveFormulaRewriter: calc_doc_model.FormulaRewriter`.
  - **Single pinned `ModelRoot.apply_structural` signature (B-5):**
    ```blood
    pub fn ModelRoot.apply_structural(
        r: ModelRoot,
        batch: OpBatch,
        issue_sheet: () -> calc_value.SheetId,
    ) -> ModelRoot needs { FormulaRewriter } fails { ApplyError }
    ```
    Matching Rust `structural.rs:262` exactly, with **no** `SheetIdExhausted` variant on `ApplyError` (the caller's `issue_sheet` callback issues monotonic `SheetId`s).

### 3.8 Second-Class Function Parameters Replacing `GroupText<'a>` Capturing-Closure Struct (`pivot_groups.blood`)

- Verified in `$DNACALC_ROOT/crates/calc-doc-model/src/pivot_groups.rs:58-65` and `$DNACALC_ROOT/crates/calc-host/src/pivot_groups.rs:100-138`: Rust's `GroupText<'a>` stores 4 `&'a dyn Fn(f64) -> String` callbacks (`number`, `date`, `day`, `month`), and `calc-host` passes **capturing** closures (capturing locale profile state).
- In Blood `v0.0.27` (`references/language.md:303-305`, `references/traps.md:44-45`), structs CANNOT store capturing closures (only capture-free `fn(f64) -> str` pointers).
- **Blood-native upgrade (B-3):** Eliminate the `GroupText` struct and pass the 4 formatters directly as second-class function parameters to `GroupRange.labels`, which accepts both capturing closures and plain functions with zero allocation and zero dynamic dispatch:
  ```blood
  pub fn GroupRange.labels(
      r: GroupRange,
      whole: bool,
      fmt_number: f64 -> str,
      fmt_date: f64 -> str,
      fmt_day: f64 -> str,
      fmt_month: f64 -> str,
  ) -> Vec<str>
  ```

---

## 4. Bucket 3 — Accidental Rust / Borrow-Checker Ceremony (Simplified with Proof)

| ID | Rust Mechanism | Source Citation | Proof Zero Excel Behavior Depends on It |
|---|---|---|---|
| **B3-1** | `src/shared.rs` (`Shared<T>` `Arc::make_mut` + `Deref`/`DerefMut`/`IntoIterator` boilerplate) | `crates/calc-doc-model/src/shared.rs:1-80` | Pure Rust CoW optimization wrapper around `Arc<T>`; `PartialEq` explicitly falls back to value equality (`Arc::ptr_eq \|\| self.0 == other.0`). Blood's value semantics + `Option<Box<T>>` provide identical observable immutability and equality without linear `Shared<T>`. |
| **B3-2** | `src/lib.rs` re-export facade (`mod ...; pub use ...;`) | `crates/calc-doc-model/src/lib.rs:56-162` | Rust module-tree visibility glue. Blood uses flat `namespace calc_doc_model` across all `.blood` files in `pkg/calc_doc_model/`. |
| **B3-3** | `serde_json` `arbitrary_precision` `$serde_json::private::Number` workaround | `crates/calc-doc-model/src/wire/json.rs:13-20, 81-86` | Exists solely because Cargo feature unification could enable `serde_json/arbitrary_precision`, turning non-`u64` numbers into synthetic 1-key objects. Nonexistent under Blood's `std.json.Pull.read_raw()`. |
| **B3-4** | `OnceLock` lazy global cache (`PRESET_TABLE` → `HashMap`, `NameTable.flat`, `FormulaStorage::Member.text`) | `preset_geometry.rs:17-74`, `name_table.rs:83, 168-171`, `input.rs:117, 237-239` | Rust thread-safe interior-mutability caches (disallowed as `@interior_mut` in Blood user packages per `language.md:149`). Replaced cleanly by binary search over sorted `[str; 186]` (`preset_geometry`), direct `definitions()` iteration (`NameTable`), and explicit `rendered()` / `materialize()` (`FormulaText`). |
| **B3-5** | `AtomicU64` global `NEXT_LINEAGE` / `NEXT_EDITION` / `Allocation` counters inside `ModelRoot` & `NameTable` | `root.rs:18-28`, `name_table.rs:17-41` | Rust uses process-global atomics to avoid passing counters into `ModelRoot::new` / `NameTable::new`. In Blood (`caps: []`, zero global mutable state), `ModelRoot` and `NameTable` use deterministic structural hash-seeded `lineage`/`edition` (continuing Campaign 1's proven `mix_edition(r.edition, hash_op_batch(batch))` + `ModelRoot.new_with_lineage` / monotonic counter on `NameTable`), preserving `same_lineage`, `same_edition`, and non-recycled monotonic `NameId`/`binding_version` across forks (explicitly passing/bumping `next_slot`/`next_version` or `NameTable.fork()`). *Note: Verify `name_table.rs:664` (`forks_share_allocation_but_never_reuse_ids_or_binding_versions`) — if two independently forked `NameTable`s from the same parent must not issue colliding `NameId`s or `binding_version`s, we can either carry an explicit `NameAllocator` handle or derive disjoint per-fork `generation` tags on `NameId` / deterministic fork counters! Let's specify the exact fork test contract below.* |
| **B3-6** | `opaque_id!` & `capability!` / `capabilities!` `macro_rules!` | `layout.rs:58-104`, `wire/capability.rs:92-243` | Rust codegen macros for 2 UUID structs and 4 v1 wire capabilities. Explicit Blood structs/functions are shorter, clearer, and type-check faster. |

> **Fork Allocation Note (B3-5 verification on `name_table.rs:664`):** In Rust, `NameTable::clone()` shares `Arc<Allocation { next_slot: AtomicU64, next_version: AtomicU64 }>` across clones so two forks `a` and `b` cloned from `base` issue distinct `NameId`s and distinct `binding_version`s. In Blood `v0.0.27`, pure `caps: []` packages have no `static mut` / global atomics, while `std.sync.Atomic<u64>` IS available in `std` (non-linear? Let's verify: `std.sync.Atomic` is a value wrapper around an atomic cell or non-copy — wait: `std.sync.Atomic` is `linear` or non-`Copy`!). Because `ModelRoot` must stay `Discard + Shareable` and `caps: []`, Worker 2 (`worker_c2_1_model_core`) MUST support `NameTable.fork_pair(base) -> (NameTable, NameTable)` (which assigns distinct `generation` bits via `NameId.from_parts(slot, gen)` and staggered/distinct `binding_version` parity or epoch offsets to forks so two forked tables NEVER collide on `NameId` or `binding_version`), AND `NameTable.insert_record` / `replace_definition` NEVER reuse removed `NameId`s or repeat `binding_version`s in any linear edit sequence!

---

## 5. Sub-Step C2-1a Parallel Split & Shared Interface Contract

Sub-Step C2-1a builds `pkg/calc_doc_model` standalone (with zero edits to `pkg/calc_engine` yet) using **two parallel workers with 100% disjoint file scopes**, plus the tiny additive `pkg/calc_value/address.blood` owned by Worker 2.

### 5.1 Disjoint File Ownership Table (Sub-Step C2-1a)

| Owner | Exact File List (Strictly Disjoint) | Scope |
|---|---|---|
| **Worker 2** (`worker_c2_1_model_core`) | • `pkg/calc_value/address.blood` *(strictly additive: `column_letters`, `parse_address`, `quoted_sheet` + tests)*<br>• `pkg/calc_doc_model/package.blood`<br>• `pkg/calc_doc_model/revision.blood`<br>• `pkg/calc_doc_model/sheet.blood`<br>• `pkg/calc_doc_model/input.blood`<br>• `pkg/calc_doc_model/cache.blood`<br>• `pkg/calc_doc_model/formula_block.blood`<br>• `pkg/calc_doc_model/cells.blood`<br>• `pkg/calc_doc_model/name_table.blood`<br>• `pkg/calc_doc_model/conditional.blood`<br>• `pkg/calc_doc_model/validation.blood`<br>• `pkg/calc_doc_model/axis_layout.blood`<br>• `pkg/calc_doc_model/filter.blood`<br>• `pkg/calc_doc_model/pivot.blood`<br>• `pkg/calc_doc_model/pivot_groups.blood`<br>• `pkg/calc_doc_model/table_names.blood`<br>• `pkg/calc_doc_model/definitions.blood`<br>• `pkg/calc_doc_model/op.blood`<br>• `pkg/calc_doc_model/root.blood`<br>• `pkg/calc_doc_model/structural.blood`<br>• `pkg/calc_doc_model/core_tests.blood` *(ports all 22 core Rust unit tests from `axis_layout`, `definitions`, `name_table`, `pivot_groups`, `root`, `shared`, `structural`, `table_names`)* | Core workbook model, paged cells, NameTable, Definitions, WorkbookOp, ModelRoot, structural edits, PivotState, pivot_groups, table_names, axis_layout, filter, conditional, validation. |
| **Worker 3** (`worker_c2_1_model_doc_wire`) | • `tools/gen_preset_shapes.py`<br>• `pkg/calc_doc_model/preset_shapes_data.blood` *(generated)*<br>• `pkg/calc_doc_model/preset_geometry.blood`<br>• `pkg/calc_doc_model/style.blood`<br>• `pkg/calc_doc_model/drawing.blood`<br>• `pkg/calc_doc_model/chart.blood`<br>• `pkg/calc_doc_model/layout.blood`<br>• `pkg/calc_doc_model/view_part.blood`<br>• `pkg/calc_doc_model/review.blood`<br>• `pkg/calc_doc_model/page_setup.blood`<br>• `pkg/calc_doc_model/header_picture.blood`<br>• `pkg/calc_doc_model/sparkline.blood`<br>• `pkg/calc_doc_model/scenario.blood`<br>• `pkg/calc_doc_model/wire_json.blood`<br>• `pkg/calc_doc_model/wire_value.blood`<br>• `pkg/calc_doc_model/wire_capability.blood`<br>• `pkg/calc_doc_model/wire_mod.blood`<br>• `pkg/calc_doc_model/doc_wire_tests.blood` *(ports all 7 doc Rust tests from `style`, `drawing`, `layout`, `preset_geometry`, `number_formats_by_number` + full wire JSON v1 acceptance suite from `acceptance.rs:1656-3450`)* | Document metadata (`style`, `drawing`, `chart`, `preset_geometry`, `layout`, `view_part`, `review`, `page_setup`, `header_picture`, `sparkline`, `scenario`) + complete wire JSON v1 codec (`wire_{json,value,capability,mod}`). |

### 5.2 Exact Cross-Boundary Type & Method Contract (Worker 2 ↔ Worker 3)

Both workers write in `namespace calc_doc_model` and MUST adhere strictly to these exact type names, field names, and companion method signatures so the package compiles together cleanly on the first merge:

#### A. Types/Functions Exported by Worker 2 & Consumed by Worker 3

1. **From `revision.blood`:**
   - `pub struct AuthoredRevision` (`@derive(Copy, Eq, Ord, Hash, Show)`)
   - `pub const AUTHORED_REVISION_INITIAL: AuthoredRevision`
   - `AuthoredRevision.new(value: u64) -> AuthoredRevision`, `AuthoredRevision.get(r: AuthoredRevision) -> u64`, `AuthoredRevision.checked_next(r: AuthoredRevision) -> Option<AuthoredRevision>`
2. **From `sheet.blood`:**
   - `pub struct SheetKey` (`@derive(Copy, Eq, Ord, Hash, Show)`): `SheetKey.new(value: u32) -> SheetKey`, `SheetKey.get(k: SheetKey) -> u32`
   - `pub enum SheetKind { Worksheet, Chart }` (`@derive(Copy, Eq, Hash, Show)`)
   - `pub enum SheetVisibility { Visible, Hidden, VeryHidden }` (`@derive(Copy, Eq, Hash, Show)`)
   - `pub const SHEET_NAME_MAX_UTF16_CODE_UNITS: u64 = 31u64`
   - `pub enum SheetNameError { Empty, TooLong { units: u64 }, ForbiddenCharacter { unit: u16 }, BoundaryApostrophe }` (`@derive(Copy, Eq, Hash)`, `impl std.Show`)
   - `pub struct SheetName` (`@derive(Eq, Hash, Show)`): `SheetName.new(move text: calc_value.ExcelText) -> SheetName fails { SheetNameError }`, `SheetName.from_str(name: str) -> SheetName fails { SheetNameError }`, `SheetName.text(n: SheetName) -> view calc_value.ExcelText`
3. **From `input.blood`:**
   - `pub struct FiniteNumber` (`@derive(Copy, Show)`, bit-exact `Eq`/`Hash`): `FiniteNumber.new(value: f64) -> Option<FiniteNumber>`, `FiniteNumber.from_bits(bits: u64) -> Option<FiniteNumber>`, `FiniteNumber.get(n: FiniteNumber) -> f64`, `FiniteNumber.to_bits(n: FiniteNumber) -> u64`
   - `pub struct CellText` (`@derive(Eq, Hash, Show)`): `CellText.new(move text: calc_value.ExcelText) -> Option<CellText>`, `CellText.text(t: CellText) -> view calc_value.ExcelText`
   - `pub enum FormulaTextError { Empty }` (`@derive(Copy, Eq, Hash)`, `impl std.Show`)
   - `pub struct FormulaText`: `FormulaText.new(move text: calc_value.ExcelText) -> FormulaText fails { FormulaTextError }`, `FormulaText.with_form(move text: calc_value.ExcelText, form: calc_syntax.FormulaForm) -> FormulaText fails { FormulaTextError }`, `FormulaText.form(f: FormulaText) -> calc_syntax.FormulaForm`, `FormulaText.is_form_explicit(f: FormulaText) -> bool`, `FormulaText.text(f: FormulaText) -> calc_value.ExcelText`, `FormulaText.rendered(f: FormulaText) -> calc_value.ExcelText`, `FormulaText.inline_text_view(f: FormulaText) -> Option<view calc_value.ExcelText> from { f }`, `FormulaText.materialize(mut f: FormulaText)`, `FormulaText.materialized(f: FormulaText) -> bool`
   - `pub enum CellInput { Number { value: FiniteNumber }, Text { value: CellText }, Logical { value: bool }, Error { code: calc_value.WorksheetErrorCode }, Formula { value: FormulaText } }` (`@derive(Eq, Hash, Show)`) *(pinned `.Error { code }` matching Campaign 1's 30+ `.Error { code }` sites; Rule P' `.Error(c)` also remains valid)*
   - `pub struct FormulaSourceStats` (`formula_cells`, `retained_sources`, `inline_sources`, `retained_members`, `materialized_members`, `membership_runs`, `extent_cells`, `source_utf16_units`: all `u64`, saturating arithmetic on `extent_cells` and `source_utf16_units`)
4. **From `op.blood`:**
   - `pub enum Axis { Rows, Columns }` (`Axis.size(a: Axis) -> u32`)
   - `pub enum AxisChange { Insert, Delete }`
   - `pub enum AxisEditError { FirstOutOfRange { axis: Axis, first: u32 }, ZeroCount, PastGridEnd { axis: Axis, first: u32, count: u32 } }`
   - `pub struct AxisEdit` (`AxisEdit.new(sheet: calc_value.SheetId, axis: Axis, change: AxisChange, first: u32, count: u32) -> AxisEdit fails { AxisEditError }`, `.sheet()`, `.axis()`, `.change()`, `.first()`, `.count()`, `.last()`)
   - `pub enum SheetEdit { Insert { key: SheetKey, name: SheetName, position: u32 }, InsertChartSheet { key: SheetKey, name: SheetName, position: u32 }, Rename { sheet: calc_value.SheetId, name: SheetName }, Move { sheet: calc_value.SheetId, position: u32 }, Remove { sheet: calc_value.SheetId }, SetVisibility { sheet: calc_value.SheetId, visibility: SheetVisibility } }` *(note: wire codec validates `position >= 1`)*
   - `pub enum WorkbookOp` (exact 40 variants — all single-payload variants use named fields `{ ... }` documented in §5.2C below so `wire_capability.blood` and `root.blood` match identically!)
   - `pub struct OpBatch { pub base: AuthoredRevision, pub operations: Vec<WorkbookOp> }`
5. **From `root.blood` & `structural.blood`:**
   - `pub struct SheetEntry`: `SheetEntry.id(s) -> calc_value.SheetId`, `SheetEntry.key(s) -> SheetKey`, `SheetEntry.name(s) -> view SheetName`
   - `pub struct ModelRoot`: `ModelRoot.sheet_by_id(r: ModelRoot, id: calc_value.SheetId) -> Option<view SheetEntry> from { r }`, `ModelRoot.sheet_by_key(r: ModelRoot, key: SheetKey) -> Option<view SheetEntry> from { r }`, `ModelRoot.layout_view(r: ModelRoot) -> Option<view SkinLayout> from { r }`, `ModelRoot.layout(r: ModelRoot) -> SkinLayout`, `ModelRoot.view_part_view(r: ModelRoot) -> Option<view ViewPart> from { r }`, `ModelRoot.view_part(r: ModelRoot) -> ViewPart`, `ModelRoot.with_formula_storage(r: ModelRoot, replacements: Vec<(calc_value.CellKey, FormulaText)>) -> Option<ModelRoot>`, `ModelRoot.apply_structural(r: ModelRoot, batch: OpBatch, issue_sheet: () -> calc_value.SheetId) -> ModelRoot needs { FormulaRewriter } fails { ApplyError }`
   - `pub fn moved_position(edit: AxisEdit, index: u32) -> Option<u32>`
   - `pub fn kept_position(edit: AxisEdit, index: u32) -> u32`
   - `pub fn moved_area(edit: AxisEdit, area: calc_value.GridArea) -> Option<calc_value.GridArea>`
   - `pub fn moved_cell(edit: AxisEdit, at: calc_value.CellKey) -> Option<calc_value.CellKey>`
6. **From `definitions.blood`:**
   - `pub struct Table` (fields `id: u32`, `column_ids: Vec<u32>`, `display_name: str`, `sheet: calc_value.SheetId`, `area: calc_value.GridArea`, etc. — consumed by `Slicer.filters(s, tables: [Table]) -> bool` in `drawing.blood`).
   - `Definitions.styles_view(d: Definitions) -> Option<view StyleTable> from { d }`, `Definitions.styles(d: Definitions) -> StyleTable`, `Definitions.pivots_view(d: Definitions) -> Option<view PivotState> from { d }`, `Definitions.pivots(d: Definitions) -> PivotState`, `Definitions.data_model_view(d: Definitions) -> Option<view DataModel> from { d }`, `Definitions.data_model(d: Definitions) -> DataModel`.

#### B. Types/Functions Exported by Worker 3 & Consumed by Worker 2

1. **From `style.blood`:**
   - `pub struct StyleColor` (`@derive(Eq, Hash, Show)`, `impl std.Default`)
   - `pub struct RichText` (`@derive(Eq, Show)`, `impl std.Default`)
   - `pub struct StyleRun { pub area: calc_value.GridArea, pub format: u32 }`
   - `pub struct StyleRuns`: `StyleRuns.empty() -> StyleRuns`, `StyleRuns.is_empty(s: StyleRuns) -> bool`, `StyleRuns.moved(s: StyleRuns, edit: AxisEdit) -> StyleRuns`, `StyleRuns.without_sheet(s: StyleRuns, sheet: calc_value.SheetId) -> StyleRuns`
   - `pub struct StyleTable`: `StyleTable.default() -> StyleTable` (field `pub runs: StyleRuns`), `StyleTable.is_default(s: StyleTable) -> bool`, `pub fn builtin_number_format(id: u32) -> Option<str>`, `pub fn number_format_like(id: u32) -> u32`
2. **From `layout.blood`:**
   - `pub struct BlockId` (`@derive(Copy, Eq, Ord, Hash)`, `impl std.Show`), `BlockId.new(hi: u64, lo: u64) -> Option<BlockId>`, `BlockId.parse(text: str) -> Option<BlockId>`, `BlockId.to_uuid_str(id: BlockId) -> str`
   - `pub struct PlacementId` (`@derive(Copy, Eq, Ord, Hash)`, `impl std.Show`), `PlacementId.new(hi: u64, lo: u64) -> Option<PlacementId>`, `PlacementId.parse(text: str) -> Option<PlacementId>`, `PlacementId.to_uuid_str(id: PlacementId) -> str`
   - `pub enum BlockKind { Prose, Calculation }`, `pub enum ViewKind { Notebook, Tree, Canvas, Grid }`, `pub struct CanvasArea`, `pub enum Spot`, `pub struct LocatorName`, `pub struct Block`, `pub struct Placement`
   - `pub enum SkinLayoutEdit { CreateBlock { block: BlockId, kind: BlockKind, anchor: calc_value.GridArea }, RemoveBlock { block: BlockId }, AddPlacement { placement: PlacementId, block: BlockId, spot: Spot }, MovePlacement { placement: PlacementId, spot: Spot }, RemovePlacement { placement: PlacementId } }`
   - `pub enum LayoutError` (all 11 variants, `@derive(Copy, Eq, Hash)`, `impl std.Show`)
   - `pub struct SkinLayout`: `SkinLayout.empty() -> SkinLayout`, `SkinLayout.is_empty(l: SkinLayout) -> bool`, `SkinLayout.blocks(l: SkinLayout) -> [Block]`, `SkinLayout.edit(mut l: SkinLayout, edit: SkinLayoutEdit) fails { LayoutError }`, `SkinLayout.moved(l: SkinLayout, edit: AxisEdit) -> SkinLayout`, `SkinLayout.without_sheet(l: SkinLayout, sheet: calc_value.SheetId) -> SkinLayout`
3. **From `view_part.blood`:**
   - `pub struct ViewPart` (stores `anchors: std.BTreeMap<calc_syntax.AnchorId, ViewAnchor>`, uses `std.json.Value` via `std.json.decode_value_bytes` + `std.json.encode<std.json.Value>` inside `readdress`):
     - `ViewPart.empty() -> ViewPart`, `ViewPart.is_empty(v: ViewPart) -> bool`, `ViewPart.is_opaque(v: ViewPart) -> bool`
     - `ViewPart.anchors(v: ViewPart) -> Vec<ViewAnchor>` (and/or `ViewPart.for_each_anchor(v: ViewPart, visit: (view ViewAnchor) -> bool)`)
     - `ViewPart.mapped(v: ViewPart, sheets: [SheetEntry], map: (calc_value.GridArea, bool) -> Option<calc_value.GridArea>) -> Option<ViewPart>` *(called by `structural.blood` for both axis edits and sheet removal; takes `sheets: [SheetEntry]` so `readdress` can rewrite document JSON `"address"` strings)*
     - `ViewPart.with_sheet_renamed(v: ViewPart, from: str, to: str) -> Option<ViewPart>` *(called by `structural.blood` on `SheetEdit.Rename`)*
     - `ViewPart.with_table_renamed(v: ViewPart, from: str, to: str) -> Option<ViewPart>`
   - `pub struct ViewAnchor`: `ViewAnchor.area(a: ViewAnchor) -> Option<calc_value.GridArea>`
4. **From `chart.blood`, `drawing.blood`, `review.blood`, `page_setup.blood`, `sparkline.blood`, `scenario.blood`:**
   - `DrawingPoint`, `ChartAnchor`, `Chart` (`pub anchor: Option<ChartAnchor>`), `Slicer` (`pub cache: str`, `Slicer.filters(s: Slicer, tables: [Table]) -> bool` — consumed by `Definitions.lost_slicers` / `Definitions.without_lost_slicers` in `definitions.blood`), `Shape` (`pub anchor: Option<ChartAnchor>`, `pub edit_as: Option<str>`, `pub slicer: Option<Box<Slicer>>`), `FormControl` (`pub anchor: Option<ChartAnchor>`), `DrawnObject`, `SparklineGroup` (`pub sparklines: Vec<Sparkline>`), `ReviewNote` (`pub at: calc_value.CellKey`, `pub frame: Option<NoteFrame>`), `NoteFrame.moved(f: NoteFrame, edit: AxisEdit, at: calc_value.CellKey, to: calc_value.CellKey) -> NoteFrame`, `ReviewLink` (`pub area: calc_value.GridArea`), `PageSetup` (`PageSetup.validate(p: PageSetup) -> Result<(), str>`), `WorksheetScenarios` (`pub entries: Vec<WorksheetScenario>`).

#### C. Canonical `WorkbookOp` Variant Field Names (Shared by `op.blood`, `root.blood`, `wire_capability.blood`, `wire_mod.blood`)

To guarantee zero field-name drift between Worker 2 (`op.blood`, `root.blood`) and Worker 3 (`wire_mod.blood`, `wire_capability.blood`), every `WorkbookOp` variant uses exact named fields:
- `.SetCell { at: calc_value.CellKey, input: CellInput }`
- `.Clear { area: calc_value.GridArea }`
- `.SetArray { array: ArrayFormula, input: CellInput }`
- `.SetDataTable { table: DataTable }`
- `.SetFormat { at: calc_value.CellKey, format: Option<u32> }`
- `.SetNameFormula { name: str, scope: calc_value.NameScope, formula: Option<str> }`
- `.RestoreNames { snapshots: Vec<NameRestoration> }`
- `.SetVbaArgumentHelp { procedure: str, arguments: Vec<calc_value.ExcelText> }`
- `.RetargetExternalBook { number: u32, target: str }`
- `.SetIteration { settings: IterationSettings }`
- `.SetAxisFormat { edit: AxisFormatEdit }`
- `.SetDefaultRowHeight { sheet: calc_value.SheetId, height: Option<FiniteNumber> }`
- `.SetRowsHiddenByDefault { sheet: calc_value.SheetId, hidden: bool }`
- `.SetDefaultColumnWidth { sheet: calc_value.SheetId, width: Option<FiniteNumber> }`
- `.SetFrozenPanes { sheet: calc_value.SheetId, panes: Option<FrozenPanes> }`
- `.SetPaneLayout { sheet: calc_value.SheetId, layout: Option<PaneLayout> }`
- `.EditAxis { edit: AxisEdit }`
- `.EditSheet { edit: SheetEdit }`
- `.EditSkinLayout { edit: SkinLayoutEdit }`
- `.EditView { view_part: ViewPart }`
- `.SetTextSources { sources: std.BTreeMap<calc_value.CellKey, Vec<u8>> }`
- `.SetStyles { styles: StyleTable }`
- `.SetAutoFilter { sheet: calc_value.SheetId, filter: Option<AutoFilter> }`
- `.SetTables { tables: Vec<Table> }`
- `.SetPageSetup { sheet: calc_value.SheetId, setup: PageSetup }`
- `.SetTabColor { sheet: calc_value.SheetId, color: Option<StyleColor> }`
- `.SetCharts { sheet: calc_value.SheetId, charts: Vec<Chart> }`
- `.SetShapes { sheet: calc_value.SheetId, shapes: Vec<Shape> }`
- `.SetControls { sheet: calc_value.SheetId, controls: Vec<FormControl> }`
- `.SetStacking { sheet: calc_value.SheetId, order: Vec<DrawnObject> }`
- `.SetSparklines { sheet: calc_value.SheetId, groups: Vec<SparklineGroup> }`
- `.SetPivots { pivots: PivotState }`
- `.SetDataModel { model: DataModel }`
- `.SetValidations { sheet: calc_value.SheetId, rules: Vec<Validation> }`
- `.SetScenarios { sheet: calc_value.SheetId, records: Option<WorksheetScenarios> }`
- `.SetWatches { sheet: calc_value.SheetId, cells: Vec<calc_value.CellKey> }`
- `.SetMerges { sheet: calc_value.SheetId, areas: Vec<calc_value.GridArea> }`
- `.SetReviewLinks { sheet: calc_value.SheetId, links: Vec<ReviewLink> }`
- `.SetReviewNotes { sheet: calc_value.SheetId, notes: Vec<ReviewNote> }`
- `.SetConditionalRules { sheet: calc_value.SheetId, rules: Vec<ConditionalRuleSource> }`

---

## 6. Sub-Step C2-1b — Zero-Regression `pkg/calc_engine` Rewire & Differential Harness Blueprint

Executed strictly **after** Sub-Step C2-1a passes `blood check`, `blood lint`, and `blood test pkg/calc_doc_model --release` + `--engine vm` (100% green).

### 6.1 Exact Package & File Migration Checklist

1. **Workspace & Manifest Updates:**
   - `workspace.blood`: add `"pkg/calc_doc_model"` (and `"pkg/calc_xml"`).
   - `pkg/calc_engine/package.blood`: add `Dep { name: "calc_doc_model", source: .Path { path: "../calc_doc_model" }, caps: [] }`.
   - `pkg/calc_ffi/package.blood`: add `Dep { name: "calc_doc_model", source: .Path { path: "../calc_doc_model" }, caps: [] }` (keeps `libdnacalc.a` 100% pure — zero external FFI!).
   - `tools/parity_driver/package.blood`: add `Dep { name: "calc_doc_model", source: .Path { path: "../calc_doc_model" }, caps: [] }`.
2. **Delete Replaced Campaign 1 Model Subset:**
   - Delete `pkg/calc_engine/model_types.blood` (`2,225` LOC) and `pkg/calc_engine/model_root.blood` (`2,890` LOC).
3. **Update All `28` Internal `pkg/calc_engine/` Files (`14` production + `14` test):**
   - Production files (`14`): `contract.blood`, `data_table.blood`, `detached.blood`, `edit.blood`, `graph.blood`, `read.blood`, `recalc.blood`, `recalc_parallel.blood`, `recalc_plan.blood`, `result.blood`, `spill.blood`, `state.blood`, `structural.blood`, `table_waits.blood`.
   - Test files (`14`): `acceptance_tests.blood`, `bench_b1_b3.blood`, `detached_tests.blood`, `engine_review_tests.blood`, `engine_s1_s8_tests.blood`, `graph_model_tests.blood`, `plain_numbers_tests.blood`, `read_dt_tests.blood`, `recalc_tests.blood`, `state_contract_tests.blood`, `structural_tests.blood`, `sync_d2b_tests.blood`, `sync_r4_tests.blood`, `verify_model_tests.blood`.
   - Qualify model types with `calc_doc_model.*` (`ModelRoot`, `SheetEntry`, `SheetKey`, `SheetKind`, `SheetName`, `SheetVisibility`, `CellInput`, `FiniteNumber`, `CellText`, `FormulaText`, `FileCached`, `CachedValue`, `SourcePart`, `Definitions`, `OpBatch`, `WorkbookOp`, `AuthoredRevision`, `ArrayFormula`, `ArrayKind`, `DataTable`, `DataTableInputs`, `DefinedName`, `Table`, `AutoFilter`, `RowHidden`, `ExternalBook`, `IterationSettings`, `NameTable`, `StructuralChange`, `AxisEdit`, `SheetEdit`, `FormulaBlock`, `UnloadedCell`, `Axis`, `AxisChange`, `RetainedName`, `NameRestoration`, `ConditionalRuleSource`, `Validation`, `FormulaRewriter`, `ApplyError`, `ModelRootError`, `builtin_number_format`, `number_format_like`).
   - **Cross-package `priv` field reads (`references/language.md:63-68`):** Existing `pkg/calc_engine` code reads several `SheetEntry`/`Definitions` fields directly while they lived in the same package (e.g., `sheets[i].id`, `sheets[i].name`, `root.definitions.names`). In C2-1b, convert these cleanly to public getters (`sheets[i].id()`, `sheets[i].name()`, `root.definitions_view().name_table()`, etc.) wherever `calc_doc_model` keeps fields `priv`.
   - **Exhaustive `ApplyError` `catch` updates:** Update the exhaustive `ApplyError` `catch` blocks in `pkg/calc_engine/bench_b1_b3.blood:509-521` and `pkg/calc_ffi/workbook.blood:546-554` to remove the retired `SheetIdExhausted` arm and handle the full 14-variant `calc_doc_model.ApplyError` enum (`PivotStructural`, `Layout`, `ExternalBookTarget`, `ReadOnlyViewPart`).
4. **Update Exact `4` External Files (`210` references):**
   - `pkg/calc_ffi/workbook.blood` (`42` refs, incl. exhaustive `ApplyError` `catch` at lines `546-554`)
   - `tools/parity_driver/engine_captures.blood` (`50` refs)
   - `tools/parity_driver/engine_dag.blood` (`86` refs)
   - `tools/parity_driver/engine_bench.blood` (`32` refs)
5. **Cleanly Retire the 9 Campaign 1-Only `WorkbookOp` Convenience Variants:**
   - Replace Campaign 1 test/engine shortcuts without polluting `calc_doc_model.WorkbookOp`:
     - `RemoveName { name, scope }` → `.SetNameFormula { name, scope, formula: .None }`
     - `ClearArray { anchor }` → `.Clear { area: GridArea.cell(anchor) }`
     - `ClearDataTable { area }` → `.Clear { area }`
     - `SetCollapsedPivots { sheet, pivots }` → `.SetPivots { pivots: PivotState }`
     - `SetHiddenRows { rows }` → `.SetAxisFormat { edit }` (manual hiding) / `.SetAutoFilter` (filtered hiding) / `ModelRoot.with_definitions` in initial test setup
     - `SetListedRows { sheet, rows }` → `.SetAxisFormat` (for explicit visible/listed rows under `rows_hidden_by_default`)
     - `SetExternalBooks { books }` → `ModelRoot.with_external_books(root, books)`
     - `SetUnloadedCells { cells }` → `ModelRoot.with_definitions(...)` (initial load provenance)
     - `SetLotusEvaluation { sheet, enabled }` → `SheetEntry.with_lotus_evaluation(...)` at root construction.
6. **Upgrade `CollapsedPivot` Stub to Full `calc_doc_model.PivotState`:**
   - Replace `CollapsedPivot` in `pkg/calc_engine/{read,contract,spill,state,edit}.blood` and the `4` test files (`state_contract_tests.blood`, `graph_model_tests.blood`, `engine_s1_s8_tests.blood`, `read_dt_tests.blood`) with `calc_doc_model.PivotState` / `calc_doc_model.SheetPivots` / `calc_doc_model.PivotTable` (`table.collapsed`, `table.area`, `pivots.sheet(sheet)`).
7. **Zero-Regression Protection for All 6 `docs/deviations/EXCEL_VS_RUST.md` Entries & All 6 `@budget` Gates:**
   - Confirmed Deviations #1 (`calc_fml/ref_transform.blood`), #2 (`calc_engine/recalc.blood`), #3–#5 (`calc_engine/read.blood`), and #6 (`calc_engine/recalc.blood`) do NOT live in `model_types.blood` or `model_root.blood`; C2-1b MUST keep every single one of those 6 invariants intact and pass their regression tests in `sync_r4_tests.blood` / `recalc_tests.blood` / `read_dt_tests.blood`.
   - All `6` `@budget(max_heap_allocs: 0)` probes in `pkg/calc_engine/bench_b1_b3.blood:325-540` — especially `budget_probe_model_root_set_existing_cell_in_place` (`L502`) via `ModelRoot.apply_in_place` + `CellPage.set_existing_in_place` — MUST pass with `0` heap allocations!
8. **Wire Live `doc-model-batch` (`8` rows) in `tools/parity_driver/` + `tools/parity-gate`:**
   - Add `tools/parity_driver/doc_model_batch.blood` matching `tools/parity-driver-rust/src/c2_doc_model.rs:1-235` row-for-row:
     - `4` golden batch JSON fixtures (`batch:cells_v1.json`, `batch:axes_v1.json`, `batch:sheets_v1.json`, `batch:skin_layout_v1.json`) via `decode_batch` + `encode_batch` exact byte round-trip + SHA-256 + `count = op_count` + `detail = "bytes=<len>"`
     - `1` TSV verification row (`model:number_formats_tsv`: all `55` rows of `number-formats-by-number.tsv` + `builtin_number_format(82) is .None`, exact `Sha256` over `(u32_le(id), str(actual ?? "<NONE>"))`)
     - `3` negative decode probes (`batch:probe:dup_frame_key`, `batch:probe:dup_op_key`, `batch:probe:unsupported_version`) matching exact `err:DuplicateField` / `err:UnsupportedVersion` status tags and SHA-256.
   - Replace the exit-`2` stub in `tools/parity_driver/main.blood:373` and update `tools/parity_driver/parity_driver_tests.blood:384`.
   - Upgrade `tools/parity-gate` `--milestone c2-1` / `--suite doc-model` from Rust-baseline-only to live Rust-vs-BloodCell differential `compare-doc` (`8/8` rows, `0` diffs), plus run Campaign 1 regression verification (`BLOOD_NO_VERDICT_CACHE=1 ./tools/parity-gate --milestone chunk5` + `--milestone c2-1`).
