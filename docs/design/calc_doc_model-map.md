# `pkg/calc_doc_model` (+ `calc_engine` Rewire & `calc_catalogue` Alignment) — Rust ↔ BloodCell Sync Map

- **Status:** Implemented (C2-1) & Verified Synced at `a9b172f4` (Work Area 1b Wave S1a **M1–M11**)
- **Synced Rust Baseline (`$DNACALC_ROOT`, strictly read-only):** `DnaCalc/DnaCalc` @ `a9b172f498785559a47d425cad347145cf8f7a57` (`master`, synced from `df269046`)
- **Blood Toolchain:** `v0.0.30`
- **Oracle Root Env Var:** `$DNACALC_ROOT` (default `../DnaCalc`; strictly read-only, never vendored)
- **Companion Pre-Code Audit:** [`docs/design/calc_doc_model-audit.md`](calc_doc_model-audit.md)
- **Diff Commands for Future Syncs:**
  ```bash
  git -C "$DNACALC_ROOT" log a9b172f498785559a47d425cad347145cf8f7a57..HEAD -- \
    crates/calc-doc-model/ \
    crates/calc-value/src/address.rs \
    crates/calc-doc/tests/acceptance.rs \
    crates/calc-doc/tests/fixtures/cells_v1.json \
    crates/calc-doc/tests/fixtures/axes_v1.json \
    crates/calc-doc/tests/fixtures/sheets_v1.json \
    crates/calc-doc/tests/fixtures/skin_layout_v1.json
  ```

---

## 1. Complete 35-Module Rust → BloodCell File Mapping (`crates/calc-doc-model/`)

All `35` Rust `src/**/*.rs` files (`17,042` LOC) plus `src/presets/*`, `tests/*`, and prerequisite alignments map 1:1 into `pkg/calc_doc_model/` (`namespace calc_doc_model`, `caps: []`, `test_caps: []`, `deps: [calc_value, calc_syntax]`):

### 1.1 Core Workbook & Calculation-Shared Modules (Worker 2: `worker_c2_1_model_core`)

| # | Upstream Rust File (`$DNACALC_ROOT/crates/calc-doc-model/`) | LOC | Tests | BloodCell Destination | Structural & Sync Notes |
|---:|---|---:|---:|---|---|
| 1 | `Cargo.toml` + `CONTRACT.md` | 28 + 17 | 0 | `pkg/calc_doc_model/package.blood` | `caps: []`, `test_caps: []`, zero `ffi`, `deps: [calc_value, calc_syntax]` (replaces `serde`/`serde_json` with stdlib `std.json.Pull`). |
| 2 | `src/lib.rs` | 162 | 0 | *(flat `namespace calc_doc_model`)* | **B3-2:** Flat package namespace; `calc_value` and `calc_syntax` types referenced directly via package qualification. |
| 3 | `src/revision.rs` | 29 | 0 | `pkg/calc_doc_model/revision.blood` | `AuthoredRevision`, `AUTHORED_REVISION_INITIAL`, `checked_next`. |
| 4 | `src/sheet.rs` | 126 | 0 | `pkg/calc_doc_model/sheet.blood` | `SheetKey`, `SheetKind`, `SheetName`, `SheetNameError`, `SheetVisibility`, `SHEET_NAME_MAX_UTF16_CODE_UNITS = 31`. |
| 5 | `src/input.rs` | 314 | 0 | `pkg/calc_doc_model/input.blood` | `FiniteNumber`, `CellText`, `FormulaTextError` (`.Empty` only; leading `=` admitted per `input.rs:92` & `acceptance.rs:2059`), `FormulaText` (`form`, `explicit_form`, `unbound_sheets`, `settled_names`, `block`, `same_storage`, `text`/`rendered`, `inline_text_view`, `materialize`/`materialized`, `detached`), `CellInput` (with `.Error { code: WorksheetErrorCode }`). |
| 6 | `src/cache.rs` | 88 | 0 | `pkg/calc_doc_model/cache.blood` | `SourcePart`, `CachedValue` (incl. `Image { value: calc_value.ImageValue }` using existing `pkg/calc_value/value.blood:895`), `FileCached`. |
| 7 | `src/formula_block.rs` | 211 | 0 | `pkg/calc_doc_model/formula_block.blood` | `FormulaBlockId`, `FormulaSaveMode`, `FormulaMembership.{Dense, Runs}`, concrete value-typed `FormulaTemplateSource` with `FormulaTemplatePiece.{Kept, Column, Row}` (**B2 / §3.5**, supporting whole-row/col refs), `FormulaBlock` (`new`, `retaining`, `contains`), `FormulaSourceStats` (all `u64`, saturating `u64` on `extent_cells` and `source_utf16_units`). |
| 8 | `src/cells.rs` | 737 | 0 | `pkg/calc_doc_model/cells.blood` | `PAGE_ROWS = 256`, `PAGE_COLUMNS = 16`, `CellPage` (`columns: u16` mask, O(1) uniform-table popcount `get_view` + binary search, `same_storage`, `set_existing_in_place` 0-alloc fast path), arena-indexed `SheetPages` (`page_index: std.BTreeMap<u32, u32>` + `pages: Vec<CellPage>` with `swap_remove` + back-pointer update; direct 1-lookup 0-alloc `set_existing_in_place` forbidding `BTreeMap.remove`+`insert`, custom `Eq`, plus `group_columns` 64-page-row mask summary `dc-f4ueu`), row-major `OccupiedCells` / `for_each_in_area`. |
| 9 | `src/name_table.rs` | 754 | 5 | `pkg/calc_doc_model/name_table.blood` | `NameOrigin`, `NameNode`, `NameTable` (Unicode `NameKey`, non-recycled `NameId`, monotonic `binding_version`, `fork_pair` disjoint fork IDs/versions, imported duplicate fallback retention, `snapshot_keys`, `restore_records`, `restored_from`). |
| 10 | `src/conditional.rs` | 25 | 0 | `pkg/calc_doc_model/conditional.blood` | `ConditionalRuleSource` + `origin()`. |
| 11 | `src/validation.rs` | 33 | 0 | `pkg/calc_doc_model/validation.blood` | Full 17-field `Validation`. |
| 12 | `src/axis_layout.rs` | 516 | 3 | `pkg/calc_doc_model/axis_layout.blood` | `AxisFormat`, `AxisFormatEdit`, `OutlineGroup`, `AxisLayouts` (`rows_hidden_by_default`, `lists_row`, `cell_visible`, `has_hidden_bands`, `moved` + collapsed outline summary reattachment). |
| 13 | `src/filter.rs` | 229 | 0 | `pkg/calc_doc_model/filter.blood` | `CALENDAR_PERIODS` (32), `FilterOperator`, `FilterPredicate`, `FilterCriteria` (8 variants), `AutoFilter` (`arrows_alone`, `has_button`, `move_columns`, `valid`), `valid_date_group`. |
| 14 | `src/pivot.rs` | 522 | 0 | `pkg/calc_doc_model/pivot.blood` | Full `PivotState`, `PivotCaches`, `PivotCache`, `PivotSnapshot`, `PivotSnapshotOrigin`, `PivotCacheField`, `PivotCalculatedItem`, `PivotCacheGroup`, `SheetPivots`, `PivotTable` (`collapsed`, `sliced_off`, `page_places`, `extent`, `is_frame`), `PivotStyle`, `PivotFormat*`, `PivotFilter*`, `PivotItem`, `period_days`, `date_of`, `serial_of`. Replaces Campaign 1's `CollapsedPivot` stub. |
| 15 | `src/pivot_groups.rs` | 321 | 2 | `pkg/calc_doc_model/pivot_groups.blood` | `GroupUnit` (`PERIODS`), `GroupRange` (`of`, `is_valid`, `attributes`, `numbers`, `count`, `labels(r, whole, fmt_number, fmt_date, fmt_day, fmt_month) -> Vec<str>`, `place`) — replaces capturing-closure `GroupText` struct with 4 second-class function parameters (**B2 / §3.8**, `dc-2y7n7`). |
| 16 | `src/table_names.rs` | 335 | 5 | `pkg/calc_doc_model/table_names.blood` | `FreeColumnNames`, `free_column_name`, `numbered_duplicate`, `typed_header`, `table_display_name`, `added_column_name`. |
| 17 | `src/definitions.rs` | 1,731 | 1 | `pkg/calc_doc_model/definitions.blood` | Full `Definitions` (all `34` fields; rare/heavy doc subtrees boxed in `Option<Box<T>>` with `Option<view T>` borrowing accessors, owned-default getters, empty-to-`.None` normalization, and custom `Eq`), `ArrayKind`, `ArrayFormula`, height-bounded `Arrays` (`dc-h25d7.6`), `DefinedName`, `ExternalBook`/`ExternalName`/`ExternalSheet`, `DataModel`/`ModelMeasure`/`ModelRelationship`/`ModelSnapshot*`, `Table`/`TableSource`/`TableStyle`/`TableWords`, `UnloadedCell`, `IterationSettings`, `DataTable`/`DataTableInputs`, `RowHidden`, `lost_slicers`/`without_lost_slicers`. |
| 18 | `src/op.rs` | 482 | 0 | `pkg/calc_doc_model/op.blood` | All `40` `WorkbookOp` variants, `OpBatch`, `RetainedName`, `NameRestoration`, `FrozenPanes`, `SplitPanes`, `PaneLayout`, `Axis`, `AxisChange`, `AxisEdit`, `AxisEditError`, `SheetEdit` (incl. `InsertChartSheet`). |
| 19 | `src/root.rs` | 1,895 | 2 | `pkg/calc_doc_model/root.blood` | `SheetEntry`, `ModelRootError` (6 variants), `ApplyError` (14 variants + `after`, no `SheetIdExhausted`), `ModelRoot` (`new`, `with_cells`, `with_layout`, `with_definitions`, `with_initial_*`, `with_file_identity`, `with_external_books`, `with_view_part`, `with_imported_worksheets`, `with_formula_storage` via `FormulaBlockId` identity, `layout_view`/`view_part_view` + owned-default getters + empty-to-`.None` normalization + custom `Eq`, `pin`, `same_lineage`, `same_edition`, `restored`, `apply`, `apply_in_place` 0-alloc fast path, `array_entered`, `table_is_empty`, `totals_formula`, `formula_source_stats`). |
| 20 | `src/structural.rs` | 1,547 | 2 | `pkg/calc_doc_model/structural.blood` | `StructuralChange`, `service FormulaRewriter default Unchanged`, `moved_position`, `kept_position`, `source_position`, `moved_run`, `moved_cell`, `moved_area`, `moved_anchor`, `ModelRoot.apply_structural(r, batch, issue_sheet: () -> SheetId) -> ModelRoot needs { FormulaRewriter } fails { ApplyError }`, `calculated_cells_of_new_rows`, `PivotEditRefusal` + `pivots_after_axis_edit` / `pivots_after_rename`. |
| 21 | `src/shared.rs` | 80 | 1 | *(retired — **B3-1**; value-immutability test in `core_tests.blood`)* | Replaced by Blood value semantics + `Option<Box<T>>` (since `std.sync.Shared` is linear). |

### 1.2 Document Metadata & Wire Batch JSON v1 Modules (Worker 3: `worker_c2_1_model_doc_wire`)

| # | Upstream Rust File (`$DNACALC_ROOT/crates/calc-doc-model/`) | LOC | Tests | BloodCell Destination | Structural & Sync Notes |
|---:|---|---:|---:|---|---|
| 22 | `src/style.rs` | 790 | 3 | `pkg/calc_doc_model/style.blood` | `NumberFormat`, `StyleColor`, `Font` (`outline`/`shadow` independent of `underline`), `TextRun`, `RichText`, `Fill`, `GradientFill`/`Stop`, `Border`/`BorderEdge`, `Alignment`, `Protection`, `CellFormat`, `CellStyle`, `TableStyles`/`CustomTableStyle`/`TableStyleElement`, `DifferentialFormat`, `WorkbookColors`, `StyleSources`, `ThemeLooks`, `StyleTable`, `StyleRun`, `StyleRuns` (`coalesced_cells`, `assign`, `regions`, `moved`, `without_sheet`), `style_intersection`, `number_format_like`, `builtin_number_format` (55 built-ins). |
| 23 | `src/drawing.rs` | 999 | 1 | `pkg/calc_doc_model/drawing.blood` | All drawing/shape/slicer/control types (`ShapeKind`, `Slicer` with `cache: str` & `filters(s, tables: [Table]) -> bool`, `PivotSlicer*`, `ShapeColour` with `Box<ShapeColour>`, `ShapeFill`, `CustomGeometry`, `GeometryPath`/`Command`, `Shape` incl. `slicer: Option<Box<Slicer>>`, `FormControl`, `DrawnObject`, `SheetShapes`, `ThemeFormats`, `PictureMedia`, `split_macro`, `file_macro`, `DEFAULT_TEXT_SIZE`). |
| 24 | `src/chart.rs` | 776 | 0 | `pkg/calc_doc_model/chart.blood` | All chart types (`DrawingPoint`, `ChartAnchor`, `ChartData`, `ChartTrendline`, `ChartLabels` + `LABEL_FIELDS`, `ChartErrorBars`, `ChartMarker`, `ChartPaint`, `ChartPlace`, `ChartEdge`, `ChartGradient`, `ChartBorder`, `ChartDataTable`, `ChartShape*`, `ChartBlanks`, `ChartLooks`, `ChartTextStyle`, `MovedPoint`, `Binning`, `ChartSeries`, `ChartAxis`, `ChartPlot`, `Chart`, `SheetCharts`). |
| 25 | `src/preset_geometry.rs` | 215 | 1 | `pkg/calc_doc_model/preset_geometry.blood` | `DEGREE = 60_000.0`, `preset(name, adjust)` (O(log 186) binary search + single-shape parse, zero `OnceLock`), `preset_names() -> [str; 186]`, `Guides` (built-ins + all 17 ECMA-376 ops using pure-Blood `std.f64.{sin,cos,tan,atan2,sqrt}`), `connection_sites`. |
| — | `src/presets/preset-shapes.txt` + `make-presets.py` | 8,361 + 66 | 0 | `tools/gen_preset_shapes.py` → `pkg/calc_doc_model/preset_shapes_data.blood` | Deterministic generator emitting sorted `[str; 186]` `PRESET_SHAPE_NAMES` + `PRESET_SHAPE_BODIES` recording source SHA-256 & pinned Rust SHA `df269046`. |
| 26 | `src/layout.rs` | 813 | 2 | `pkg/calc_doc_model/layout.blood` | `BlockId`, `PlacementId` (strict 36-char lowercase UUID), `BlockKind`, `ViewKind`, `LocatorName` (`_dna.block.`), `Block`, `CanvasArea`, `Placement`, `Spot`, `SkinLayoutEdit`, `LayoutError` (11 variants), `SkinLayout`. |
| 27 | `src/view_part.rs` | 546 | 0 | `pkg/calc_doc_model/view_part.blood` | `VIEW_PART_NAMESPACE`, `TRAIL_LIMIT = 256`, `NamedTarget`, `AnchorResolution`, `ViewAnchor`, `ViewNote`, `ViewDocument`, `ViewSkin`, `ViewTrail*`, `ViewPart` (`anchors() -> Vec<ViewAnchor>`, `mapped(v, sheets, map)`, `with_sheet_renamed(v, from, to)`, `with_table_renamed`, `readdress` via `std.json.Value` using `decode_value_bytes` + `encode<std.json.Value>`). |
| 28 | `src/review.rs` | 364 | 0 | `pkg/calc_doc_model/review.blood` | `ReviewSource`, `ReviewNote`, `NoteFrame`, `NoteCorner`, `NoteStyle`, `NoteSpan`, `NoteStylePatch`, `ReviewLink`, `note_segments`, `review_thread_text`. |
| 29 | `src/page_setup.rs` | 190 | 0 | `pkg/calc_doc_model/page_setup.blood` | `PAGE_SECTIONS`, `HEADER_FIELDS`, `PageBreak`, `PageSetup` (`get`, `set`, `validate`). |
| 30 | `src/header_picture.rs` | 98 | 0 | `pkg/calc_doc_model/header_picture.blood` | `HEADER_PICTURE_PLACES`, `VML_ONE = 65_536`, `is_header_picture_place`, `header_picture_place`, `HeaderPicture` (`new`, `svg`). |
| 31 | `src/sparkline.rs` | 56 | 0 | `pkg/calc_doc_model/sparkline.blood` | `Sparkline`, `SparklineGroup` (`colour`). |
| 32 | `src/scenario.rs` | 34 | 0 | `pkg/calc_doc_model/scenario.blood` | `ScenarioInput`, `WorksheetScenario`, `WorksheetScenarios`. |
| 33 | `src/wire/json.rs` | 279 | 0 | `pkg/calc_doc_model/wire_json.blood` | Duplicate-key-retaining `Node` parsed via `std.json.Pull.with_surrogates(bytes, .Reject)` + `next_field_key_bytes` (with scope-ending `match` extraction ending the `{ p, scratch }` borrow before recursive `parse_node` — **§3.1 / B-6**) + `read_raw` + `at_end`; `lone_member`, `lone_text`, `lone_unsigned`, `Fields`, hex/UTF-16 helpers. |
| 34 | `src/wire/value.rs` | 451 | 0 | `pkg/calc_doc_model/wire_value.blood` | Wire serializers/deserializers for `u32`, `NonZeroU32`, `SheetKey`, `SheetName`, `SheetVisibility`, `CellInput` (all 5 kinds + explicit/implicit `FormulaText`), `BlockId`, `PlacementId`, `Option<PlacementId>`, `BlockKind`, `FiniteNumber`, `Spot`. |
| 35* | `src/wire/capability.rs` | 667 | 0 | `pkg/calc_doc_model/wire_capability.blood` | Authoritative descriptor constants + `op_capabilities() -> Vec<OpCapability>` and explicit table-driven dispatch for all 4 v1 capabilities (`cells`, `axes`, `sheets`, `skin_layout`) & 16 ops (`WireOp`, `ModelRoot` `SheetId`↔`SheetKey` resolution, `claimed` keys). |
| 36* | `src/wire/mod.rs` | 553 | 0 | `pkg/calc_doc_model/wire_mod.blood` | `BATCH_FORMAT`, `BATCH_VERSION = 1`, `OpCapability { name, version, operations: Vec<str> }`, `op_capabilities() -> Vec<OpCapability>`, `DecodeError` (18 variants), `EncodeError` (20 variants), `encode_batch`, `decode_batch`, `check_version`. |

*\*Note on file count:* Rows 2–36 correspond to the exact `35` `src/**/*.rs` files (`31` in `src/*.rs` + `4` in `src/wire/*.rs`).

### 1.3 Prerequisite & Sibling Alignment Mappings

| Upstream Rust Crate / File | BloodCell Destination | Alignment Disposition |
|---|---|---|
| `crates/calc-value/src/address.rs` (`78` LOC) | `pkg/calc_value/address.blood` *(new additive file, Worker 2)* | Ports `column_letters`, `parse_address`, `quoted_sheet` directly into `pkg/calc_value` (zero edits to existing Campaign 1 `pkg/calc_value` files). |
| `crates/calc-value/src/value.rs` (`ImageFormat`, `ImageValue`) | `pkg/calc_value/value.blood:794-990` *(already present)* | Verified 100% bit-exact at `df269046`; zero edits required. |
| `crates/calc-syntax/src/{lib,view_id}.rs` (`FormulaForm`, `SemanticTemplateKey`, `AnchorId`, `DocId`, `NoteId`) | `pkg/calc_syntax/{dialect,view_id}.blood` *(already present)* | Verified 100% bit-exact at `df269046`; zero edits required. |
| `crates/calc-catalogue/` (`40` files, `19,597` LOC) | **Retained in `pkg/calc_func/{catalogue_types,catalogue_file_tables,catalogue_data}.blood`** | All 7 symbols used by `calc-doc` are already exported; avoids 72-file Campaign 1 churn (`calc-doc` already depends on `calc-fml` → `calc-func`). |

---

## 2. Complete Upstream Test & Differential Contract Mapping

### 2.1 All `29` Rust `calc-doc-model` Unit & Integration Tests

| # | Upstream Rust File & Line | Upstream Test Name | BloodCell Test Target | Notes |
|---:|---|---|---|---|
| 1 | `src/axis_layout.rs:443` | `dc_pybuk__rows_without_an_entry_are_hidden_where_the_sheet_says_so` | `pkg/calc_doc_model/core_tests.blood` | `rows_hidden_by_default`, `lists_row`, clearing defaults on unset |
| 2 | `src/axis_layout.rs:467` | `inserted_bands_inherit_size_but_not_hiding_and_deleted_bands_disappear` | `pkg/calc_doc_model/core_tests.blood` | Insert inherits `first - 1` size with `hidden = false`; delete removes |
| 3 | `src/axis_layout.rs:494` | `physical_visibility_and_calculation_hidden_rows_stay_consistent` | `pkg/calc_doc_model/core_tests.blood` | `AxisLayouts` visibility synced with calc `hidden_rows` |
| 4 | `src/definitions.rs:1690` | `arrays_are_found_as_a_walk_over_all_finds_them` | `pkg/calc_doc_model/core_tests.blood` | Height-bounded `Arrays::reaching` vs brute-force scan (`dc-h25d7.6`) |
| 5 | `src/drawing.rs:986` | `a_mark_in_an_argument_names_no_workbook` | `pkg/calc_doc_model/doc_wire_tests.blood` | `split_macro` quote-aware `!` parsing |
| 6 | `src/layout.rs:765` | `ids_have_one_text` | `pkg/calc_doc_model/doc_wire_tests.blood` | `BlockId`/`PlacementId` canonical 36-char lowercase UUID round-trip & strict parse |
| 7 | `src/layout.rs:787` | `locator_names` | `pkg/calc_doc_model/doc_wire_tests.blood` | `LocatorName` validation (length, chars, A1/R1C1 rejection, `for_block`) |
| 8 | `src/name_table.rs:579` | `names_keep_scope_case_fold_snapshots_and_nonrecycled_ids` | `pkg/calc_doc_model/core_tests.blood` | Unicode case fold, scope separation, monotonic `NameId` |
| 9 | `src/name_table.rs:606` | `editing_a_name_copies_one_page_and_one_definition_without_flattening` | `pkg/calc_doc_model/core_tests.blood` | Snapshot isolation & `replace_definition` preserving `NameId` |
| 10 | `src/name_table.rs:646` | `bulk_rewrites_preserve_ids_and_order_without_reviving_removed_names` | `pkg/calc_doc_model/core_tests.blood` | Bulk structural rewrite keeps `NameId`s & order; deleted names stay dead |
| 11 | `src/name_table.rs:664` | `forks_share_allocation_but_never_reuse_ids_or_binding_versions` | `pkg/calc_doc_model/core_tests.blood` | Two forked tables (`fork_pair`) never collide on `NameId` or `binding_version` |
| 12 | `src/name_table.rs:706` | `imported_duplicates_keep_first_lookup_and_fall_back_after_removal` | `pkg/calc_doc_model/core_tests.blood` | Primary lookup returns first imported; removal promotes duplicate fallback |
| 13 | `src/pivot_groups.rs:288` | `dc_2y7n7__ranges_of_numbers_are_excels` | `pkg/calc_doc_model/core_tests.blood` | Numeric pivot grouping bounds, `1e-9` exactness, integer `-1` labels, `place` |
| 14 | `src/pivot_groups.rs:302` | `dc_2y7n7__ranges_of_dates_are_excels` | `pkg/calc_doc_model/core_tests.blood` | Date/time pivot grouping (`Seconds..Years`, `Qtr1..4`, multi-day ranges) |
| 15 | `src/preset_geometry.rs:203` | `dc_zjsg_5__connection_sites_come_from_the_standards_definitions` | `pkg/calc_doc_model/doc_wire_tests.blood` | `rect` 4 sites, `triangle` 6 sites apex `(0.5, 0.0)`, `preset_names().len() == 186` |
| 16 | `src/root.rs:1687` | `pages_match_an_ordered_map_under_random_batches` | `pkg/calc_doc_model/core_tests.blood` | Randomized `SetCell`/`Clear` batches: paged `ModelRoot` matches reference `BTreeMap` |
| 17 | `src/root.rs:1819` | `with_cells_matches_apply` | `pkg/calc_doc_model/core_tests.blood` | `ModelRoot::with_cells` produces identical pages/cells to `ModelRoot::apply` |
| 18 | `src/shared.rs:70` | `a_copy_stays_as_it_was_when_the_other_changes` | `pkg/calc_doc_model/core_tests.blood` | Value-immutability clone isolation (**B2 §3.2**: replaces `Arc::ptr_eq` with value equality/isolation) |
| 19 | `src/structural.rs:1118` | `pages_before_an_edit_stay_shared` | `pkg/calc_doc_model/core_tests.blood` | Unchanged pages before structural row/col edit remain equal & old root immutable (**B2 §3.2**) |
| 20 | `src/structural.rs:1167` | `definitions_move_with_the_rows` | `pkg/calc_doc_model/core_tests.blood` | Arrays, tables, hidden rows, unloaded cells, data tables move/drop under row insert/delete |
| 21 | `src/style.rs:660` | `per_cell_records_join_into_rectangles_without_bridging_gaps_or_formats` | `pkg/calc_doc_model/doc_wire_tests.blood` | `StyleRuns::coalesced_cells` exact non-bridging horizontal-then-vertical merge |
| 22 | `src/style.rs:710` | `overlapping_regions_match_all_positions_and_never_bridge_an_empty_intersection` | `pkg/calc_doc_model/doc_wire_tests.blood` | `StyleRuns::regions` & `style_intersection` |
| 23 | `src/style.rs:747` | `whole_axis_defaults_survive_edge_changes_below_finite_exceptions` | `pkg/calc_doc_model/doc_wire_tests.blood` | `StyleRuns::assign` + `moved` preserving whole-row/col defaults |
| 24 | `src/table_names.rs:188` | `an_added_column_is_named_as_excel_names_it` | `pkg/calc_doc_model/core_tests.blood` | Full `m7-names` matrix (`Column5 -> Column6`, `Col9 -> Col10`, collision -> `Column52`) |
| 25 | `src/table_names.rs:240` | `a_blank_header_is_the_smallest_free_column_number` | `pkg/calc_doc_model/core_tests.blood` | `free_column_name` & `FreeColumnNames` |
| 26 | `src/table_names.rs:265` | `a_repeated_header_takes_the_smallest_number_from_two` | `pkg/calc_doc_model/core_tests.blood` | `numbered_duplicate` |
| 27 | `src/table_names.rs:280` | `of_two_columns_with_one_name_the_right_one_gets_the_number` | `pkg/calc_doc_model/core_tests.blood` | `typed_header` right-column numbering rule |
| 28 | `src/table_names.rs:303` | `a_display_name_is_derived_as_excel_derives_it` | `pkg/calc_doc_model/core_tests.blood` | `table_display_name` (A1/R1C1/TRUE/FALSE/collision rules) |
| 29 | `tests/number_formats_by_number.rs:5` | `a_number_without_a_code_is_the_format_of_excel` | `pkg/calc_doc_model/doc_wire_tests.blood` *(in-memory, `test_caps: []`)* + `tools/parity_driver/doc_model_batch.blood` *(live `$DNACALC_ROOT` TSV)* | All `55` rows of `tests/fixtures/number-formats-by-number.tsv` + `builtin_number_format(82) is .None` (live TSV read directly from `$DNACALC_ROOT` in `parity_driver`; pure in-memory spot/unit checks in `doc_wire_tests.blood` to keep `test_caps: []`). |

### 2.2 Wire Batch JSON v1 Acceptance Tests (`crates/calc-doc/tests/acceptance.rs:1380-3600`)

> **Fixture Purity Boundary (`test_caps: []` vs. `AGENTS.md` §1.3):** `pkg/calc_doc_model/doc_wire_tests.blood` stays 100% pure in-memory (`test_caps: []`, zero `Fs` capability) and tests wire round-trips, edge cases, and all `18` `DecodeError` / `20` `EncodeError` refusals programmatically without vendoring fixture files on disk. Live file verification of `$DNACALC_ROOT/crates/calc-doc-model/tests/fixtures/number-formats-by-number.tsv` and the `4` golden `$DNACALC_ROOT/crates/calc-doc/tests/fixtures/{cells,axes,sheets,skin_layout}_v1.json` files runs directly against `$DNACALC_ROOT` inside `tools/parity_driver/doc_model_batch.blood` (§2.3 below).

| Upstream Acceptance Case | Lines | Coverage Ported to `pkg/calc_doc_model/doc_wire_tests.blood` |
|---|---|---|
| `cdoc_m0_1__op_roundtrip` | `1656–3325` | • Two independent sessions with different `SheetId`s (`session(0)` vs `session(7)`) for keys `1, 2, 5, 7`<br>• All `4` golden v1 capability batch shapes (`cells`, `axes`, `sheets`, `skin_layout`) programmatically verified in memory (plus live `$DNACALC_ROOT` byte-exact file round-trip in `tools/parity_driver/doc_model_batch.blood`)<br>• All `16` operations across all `4` capabilities (`op_capabilities()`) solo round-trip<br>• Edge values: `-0.0` (`8000000000000000`), min subnormal (`0000000000000001`), max finite (`7fefffffffffffff`), 32,767-unit text, dangling high-surrogate `00410062d83d`, all 14 error wire names, `XFD1048576`, `base = u64::MAX`, pretty-printed/reordered JSON re-encoding to canonical bytes<br>• Leading `=` formulas (`"=A1"`, `"=="`, `"+A1"`, `"-1"`, `"A1=1"`) admitted; empty formula refused<br>• Full refusal table covering all `18` `DecodeError` variants & exact `at` paths: format/version & capability/version precedence BEFORE `UnknownField`, duplicate `format`/`version`/`capability`/args/escaped keys, fractional `1.5` in place of `args` object, trailing text `"{} x"`, empty input, unclosed `[`, invalid UTF-8, `2^64`, `-0`, 32-unit sheet names & all 7 forbidden chars & boundary `'`, `UnknownSheetKey` on all 11 sheet-naming ops, `SheetKeyInUse`, `InvalidCell`, `InvertedArea`, `InvalidAxisEdit`, and `EncodeError` refusals (`UnknownSheet`, `SheetKeyInUse`, and all non-v1 `WorkbookOp` variants). |
| `cdoc_m0_1__no_engine_dependency` | `3419–3600` | Verified statically by `pkg/calc_doc_model/package.blood` (`deps: [calc_value, calc_syntax]`, `caps: []`) + decoder tests verifying cached/calculated fields beside `CellInput` are refused (`UnknownField`) and value literals never decode as formulas. |

### 2.3 Live `doc-model-batch` Differential Contract (`8` Rows, `0` Diffs)

Mirrors `tools/parity-driver-rust/src/c2_doc_model.rs:1-235` bit-for-bit in `tools/parity_driver/doc_model_batch.blood` and gated by `tools/parity-gate --milestone c2-1` / `--suite doc-model`:

| Row # | Canonical JSONL `id` | Operation & Exact Output Fields |
|---:|---|---|
| 1 | `batch:cells_v1.json` | Read `$DNACALC_ROOT/crates/calc-doc/tests/fixtures/cells_v1.json` (strip trailing `\r\n`/`\n`), `decode_batch` + `encode_batch` against fixture root (`rev=41`, keys `1,2,5,7`), assert exact byte match → `status: "ok"`, `sha256`, `count: op_count`, `detail: "bytes=<len>"` |
| 2 | `batch:axes_v1.json` | Same round-trip & SHA-256 on `axes_v1.json` |
| 3 | `batch:sheets_v1.json` | Same round-trip & SHA-256 on `sheets_v1.json` |
| 4 | `batch:skin_layout_v1.json` | Same round-trip & SHA-256 on `skin_layout_v1.json` |
| 5 | `model:number_formats_tsv` | Read `$DNACALC_ROOT/crates/calc-doc-model/tests/fixtures/number-formats-by-number.tsv` (`55` rows), call `builtin_number_format(id)`, assert exact match + `builtin_number_format(82) is .None`, feed `(u32_le(id), str(actual ?? "<NONE>"))` into `Sha256` → `status: "ok"`, `sha256`, `count: 55`, `detail: "mismatches=0"` |
| 6 | `batch:probe:dup_frame_key` | Decode duplicate `"format"` frame JSON → `status: "err:DuplicateField"`, `sha256: sha256("err:DuplicateField")`, `count: 0`, `detail: "expected=err:DuplicateField"` |
| 7 | `batch:probe:dup_op_key` | Decode duplicate `"row"` op-args JSON → `status: "err:DuplicateField"`, `sha256: sha256("err:DuplicateField")`, `count: 0`, `detail: "expected=err:DuplicateField"` |
| 8 | `batch:probe:unsupported_version` | Decode `version: 99` frame JSON → `status: "err:UnsupportedVersion"`, `sha256: sha256("err:UnsupportedVersion")`, `count: 0`, `detail: "expected=err:UnsupportedVersion"` |

---

## 3. Intentional Blood-Native Structural Differences & Future Sync Translation Rules

| Upstream Rust Pattern | BloodCell Equivalent | Future Diff Translation Rule |
|---|---|---|
| `Arc<T>` & `Shared<T>` (`shared.rs`) | Non-linear value types + 0-or-1-element `Vec<T>` cold slots (`opt_slot_some`/`opt_slot_eq` in `definitions.blood` & `root.blood`) on heavy/rare doc subtrees with `Option<view T>` borrowing accessors, owned-default getters, empty-to-`.None` normalization, and custom `Eq` | Never introduce linear `std.sync.Shared<T>` into `ModelRoot`/`Definitions`; add new heavy doc fields using the 0-or-1-element `Vec<T>` cold slot helper (zero heap allocation when empty, no `Box` deref-view ceremony), normalize empty back to empty, and update custom `Eq` to preserve B1–B3 zero-alloc calc footprint. |
| `serde` + `serde_json` (`NodeVisitor`, `serde_json::Value`) | `std.json.Pull.with_surrogates(bytes, .Reject)` + scope-ended `next_field_key_bytes` + `read_raw` (`wire_json.blood`); `std.json.Value` (`decode_value_bytes` + `encode<std.json.Value>`) in `view_part.blood` | Any new wire v2 capability or field translates directly to `wire_capability.blood` & `wire_value.blood`; `wire_json.blood` stays untouched. |
| `macro_rules! capability!` / `capabilities!` | Authoritative descriptor constants + `op_capabilities() -> Vec<OpCapability>` (`OpCapability { name, version, operations: Vec<str> }`) + exhaustive `WireOp` match (`wire_capability.blood`) | When upstream adds a wire op/capability, add it in one place to the descriptor constants, `op_capabilities()`, `WireOp`, `write`, `read_envelope`, `from_op`, and `into_op`. |
| `include_bytes!("presets/preset-shapes.txt")` + `OnceLock<HashMap>` | `tools/gen_preset_shapes.py` → sorted `[str; 186]` in `preset_shapes_data.blood` + `preset_names() -> [str; 186]` + binary search | If upstream updates `preset-shapes.txt`, re-run `python3 tools/gen_preset_shapes.py "$DNACALC_ROOT"` and verify SHA-256 header updates. |
| `Arc<dyn FormulaTemplateSource>` + `OnceLock<ExcelText>` + `Arc::ptr_eq` | Concrete value-typed `FormulaTemplateSource` (`anchor`, `source`, `pieces: Vec<FormulaTemplatePiece>`) + `FormulaBlockId` identity (`same_storage`, `with_formula_storage`) + explicit `text()`/`rendered()`/`inline_text_view()`/`materialize()` | Any new shared-formula rendering rule extends `FormulaTemplatePiece`/`FormulaTemplateSource` directly without `dyn Trait`, `Arc::ptr_eq`, or interior mutability. |
| `GroupText<'a>` struct holding 4 `&'a dyn Fn(f64) -> String` (`pivot_groups.rs`) | Second-class function parameters on `GroupRange.labels(r, whole, fmt_number, fmt_date, fmt_day, fmt_month) -> Vec<str>` (`pivot_groups.blood`) | Blood `v0.0.27` structs cannot hold capturing closures; keep formatter callbacks as second-class function parameters when syncing `pivot_groups.rs` or `calc-host/src/pivot_groups.rs`. |
| `PivotCondition.test` field identifier (`pivot.rs`) | Raw identifier `PivotCondition.r#test` (`pivot.blood`) | `test` is a reserved keyword in Blood `v0.0.27`; raw identifier `r#test` preserves 1:1 naming parity with Rust `calc-doc-model`. |
| `&dyn FormulaRewriter` | Pure Blood `service FormulaRewriter default Unchanged` (`structural.blood`) + `ModelRoot.apply_structural(r, batch, issue_sheet: () -> SheetId) -> ModelRoot needs { FormulaRewriter } fails { ApplyError }` | Live engine provides `layer LiveFormulaRewriter: calc_doc_model.FormulaRewriter` in `pkg/calc_engine/structural.blood`. |
| `ModelRoot::apply` only (CoW via `Arc`) + `BTreeMap` pages | Both immutable `ModelRoot.apply` AND zero-alloc `ModelRoot.apply_in_place` + arena-indexed `SheetPages` (`page_index: std.BTreeMap<u32, u32>` + `pages: Vec<CellPage>`) + `CellPage.set_existing_in_place` | Keep `apply` and `apply_in_place` behaviorally identical; never call `BTreeMap.remove`+`insert` on the in-place path so all 6 `@budget(max_heap_allocs: 0)` Campaign 1 probes remain green. |
| `crates/calc-catalogue` separate crate | Retained in `pkg/calc_func` for Campaign 2 (`0` Campaign 1 churn) | Sync `calc-catalogue` changes into `pkg/calc_func/catalogue_*.blood` as documented in `docs/design/calc_func-map.md`. |

---

## 4. Work Area 1b Sync Additions (`df269046` → `a9b172f498785559a47d425cad347145cf8f7a57`)

- **M1 (`serial.blood` [NEW]):** `Serial` (`Copy`, `Show`, `Default` via `std.sync.next_unique_id()`, custom transparent `Eq` → `true` & `Hash` → `0u64`); added `serial: Serial` to `ConditionalRuleSource`, `ReviewNote`, `WorksheetScenario` + `BTreeSet<u32>` deduplication in `Definitions.with_conditional_rules`.
- **M2–M3 (`filter.blood`, `definitions.blood`, `structural.blood`):** Added `SortedLook`, `SortedKey` (`values`, `in_files`, `format`, `map_format`), upgraded `AutoFilter.sorted` & `Table.sorted` to `Vec<SortedKey>`, added `AutoFilter.{taken_in, given_area, map_formats}` and structural `taken_in` recomputation.
- **M4–M6 (`definitions.blood`, `name_table.blood`, `structural.blood`):** Added `LeftOutOfSubtotals` + `ExternalSheet.{unsupported, left_out}`, folder-aware `Definitions.external_file_names()`, `UNNUMBERED`, `Table.{column_key, column_place}`, `DataTable.input_cells()`, `Definitions.{bands_hidden, with_names_of}`, and `NameTable.version()`.
- **M7–M11 (`chart.blood`, `drawing.blood`, `root.blood`, `view_part.blood`, `structural.blood`):** Added `label_field_mark`/`label_field_of`/`label_with_fields`, `Chart.followed_edits`, `Shape.{text_link_now, rewrite_current_text_links}`, `ModelRoot.array_containing` dynamic-cell filter + `ModelRoot.area_holds_a_cell`, `ViewPart.{with_table_gone, following_charts, without_gone_tables}` + whole-band `vp_cells_of`, and sheet-rename rewrites for `FormControl.{link, range}` & `SparklineGroup.{data, dates}`.
