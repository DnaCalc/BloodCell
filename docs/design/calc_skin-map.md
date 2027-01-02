# `calc_skin` (`pkg/calc_skin`) — Rust ↔ BloodCell Sync Map

- **Status:** Implemented & Verified (Phase C1)
- **Synced Rust Baseline (`$DNACALC_ROOT`, strictly read-only):** `DnaCalc/DnaCalc` @ `a9b172f498785559a47d425cad347145cf8f7a57` (`master`, pinned for Phase C1; never modified)
- **Upstream Rust Crate:** `$DNACALC_ROOT/crates/calc-skin/` (`40` `.rs` files = `16,484` LOC: `38` `src/*.rs` `16,361` LOC + `2` `tests/*.rs` `123` LOC; `2` `data/` files = `3,895` LOC; `62` tests = `57` unit + `5` integration)
- **Blood Toolchain:** `v0.0.30` (`#b47e811c`, store vintage `#0a10e4f8`)
- **Workspace Dependencies:** `calc_value`, `calc_syntax`, `calc_fml`, `calc_session_types` (`caps: []`, `test_caps: []`, zero `ffi`, zero `unsafe`)
- **Companion Pre-Code Audit:** [`docs/design/calc_skin-audit.md`](calc_skin-audit.md)
- **Diff Command for Future Syncs:**
  ```bash
  git -C "$DNACALC_ROOT" log a9b172f498785559a47d425cad347145cf8f7a57..HEAD -- crates/calc-skin/
  ```

---

## 1. File-by-File Mapping (`crates/calc-skin/` → `pkg/calc_skin/`)

| # | Upstream Rust File (`$DNACALC_ROOT/crates/calc-skin/`) | LOC | Tests | Wave / Worker | BloodCell Destination (`pkg/calc_skin/`) | Role & Structural Notes |
|---:|---|---:|---:|---|---|---|
| 1 | `Cargo.toml` | 24 | 0 | W1 (`S0`) | `package.blood` | `caps: []`, `test_caps: []`; deps `calc_value`, `calc_syntax`, `calc_fml` (canonical `MacroSecurity`/`MacroPolicy`), `calc_session_types`. |
| 2 | `src/lib.rs` | 79 | 0 | W1 (`S0`) | `json_wire.blood` + `edition.blood` + `skin_core_types.blood` | Flat `namespace calc_skin`; `drafts_formula` + array/foreign/variant JSON wire helpers (sorted string maps use Blood `v0.0.30`'s native `impl std.Json for std.BTreeMap<str, T>`) + `ContractWalk` + pure-constant BloodCell Edition branding (`edition.blood`) + closed `S0` leaf types. |
| 3 | `src/nodes.rs` | 149 | 0 | W1 (`S0`) | `nodes.blood` | `NodeKind`, `NodeLine`, `Unavailable`, `Choice`, `CommandNode` (custom `char` JSON for `mnemonic`). |
| 4 | `src/surface.rs` | 706 | 0 | W1 (`S0`) + W2 (`S1A`) | `skin_core_types.blood` (`SurfaceId`, `SurfaceFault`, `EntryFault`) + `surface.blood` | `SurfaceId`, `SurfaceFault`, `EntryFault` pinned in `S0` (referenced by `Refusal`); `SURFACES`, `SurfaceRequest`, `SurfaceOwner`, `SurfaceBody`, `Prompt`, `MsgBoxButtons`, `Form`, `Pane`, `Service`, `SurfacePatch`, `SurfaceMessage`, `SurfaceAnswer`, `SurfaceInput`, `DebugFacts`, etc. in `surface.blood`. |
| 5 | `src/macros.rs` | 134 | 0 | W2 (`S1A`) | `macros.blood` | `MACRO_IS_OFF`, `FileMacros`, `MacroReview`, `MacroDenial`, `MacroRun`, `ViewRequest`, `PressedKey` (uses `calc_fml.{MacroPolicy, MacroSecurity}`). |
| 6 | `src/chat.rs` | 45 | 0 | W2 (`S1A`) | `chat.blood` | `AgentChat`, `ChatLine`, `ChatProposal`, `AgentDoor`. |
| 7 | `src/typeface.rs` | 259 | 3 | W2 (`S1A`) | `typeface.blood` | `CellFace`, `CALIBRI_ROWS`, metric ratios, `stand_ins`, `known_advance`, `screen_advance`, `line`, `css`. |
| 8 | `src/microscope.rs` | 193 | 5 | W2 (`S1A`) | `microscope.blood` | `FAMOUS_CASES`, `Neighbour`, `Microscope`, `ulp_distance`, `Comparison`, `compare`. |
| 9 | `src/editor.rs` | 82 | 0 | W2 (`S1A`) | `editor.blood` | `TextHistory` (256-entry cap, UTF-16 caret), `EditorState`, `replace_text`, `trait ViewState`. |
| 10 | `src/parts.rs` | 44 | 0 | W2 (`S1A`) | `parts.blood` | `MAX_TRACE_STEPS = 120`, `PartValue`, `TraceStep`, `Trace`. |
| 11 | `src/site.rs` + `data/handbook-index.tsv` | 161 + 532 | 2 | W2 (`S1A`) | `site.blood` + `handbook_index_data.blood` | `SITE`, `HANDBOOK`, `HANDBOOK_INDEX` (531 rows embedded statically), `HandbookPage`, `handbook_pages`, `handbook_page`, `SitePage` (15 routes). |
| 12 | `src/functions.rs` | 70 | 0 | W2 (`S1A`) | `functions.blood` | `FunctionSource`, `FunctionArgument`, `FunctionFacts` (`web_help`), `FunctionList`, `web_page`. |
| 13 | `src/formula.rs` | 563 | 4 | W1 (`S0`) + W2 (`S1A`) | `raw_value.blood` (`RawValue`) + `skin_core_types.blood` (`FormulaLink`, `encode_component`, `decode_component`) + `formula.blood` | `RawValue`, `FormulaLink`, and shared percent-encoding helpers pinned in `S0` (zero forward edges to `S1A`); `Trial`, `ScratchSheet`, `CallerSnapshot`, `ArrayPosition`, `ARRAY_PAGE_ROWS/COLUMNS`, `TestInput`, `FormulaQuery/Answer/Reply/Port`, `CalcMode`, `ExplorerLink` in `formula.blood`. |
| 14 | `src/formula_tools.rs` | 356 | 0 | W2 (`S1A`) | `formula_tools.blood` | `SCHEMA`, `ConditionalRule`, `TestSuite/Case/Verdict/Outcome`, `FormulaOperation`, `NativeWorkbook*`, `Provider*`, `Boundary*`, `Stage`. |
| 15 | `src/cell_format.rs` | 475 | 1 | W1 (`S0`) + W2 (`S1B`) | `cell_format_enums.blood` + `cell_format.blood` | Core enums/strokes in S0; `NumberFormatShortcut`, `CellFormatting`, `CellFormatFacts`, `FormatSample`, `narrow_general` in `cell_format.blood`. |
| 16 | `src/conditional.rs` | 236 | 0 | W2 (`S1B`) | `conditional.blood` | `DATA_BARS`, `COLOR_SCALES`, `ICON_SETS`, `ConditionalTest`, `BarFill`, `DatePeriod`, `ScaleValue`, `ConditionalRule*`. |
| 17 | `src/customization.rs` | 145 | 1 | W2 (`S1B`) | `customization.blood` | `CustomizationFormat`, `UiName`, `UiAnchor`, `UiItem`, `UiToolbar`, `UiCustomization`, `UiEdit`, `is_callback_attribute`. |
| 18 | `src/declarations.rs` | 459 | 0 | W2 (`S1B`) | `declarations.blood` | `SkinManifest`, `ThemeSettings` (incl. `ThemeSettings.bloodcell_strand_defaults()` using `edition.blood` constants), `ShellSettings`, `DockPanel` (custom untagged JSON), `Keymap`, `Page`, `PageNode` (custom tagged+alias JSON), `Arrangement`, `ViewManifest`, `ViewChrome` (`std.BTreeMap<str, T>`). |
| 19 | `src/page_setup.rs` | 152 | 0 | W2 (`S1B`) | `page_setup.blood` | `PageOrientation`, `PageScaling`, `FirstPageNumber`, `PageOrder`, `PrintComments`, `PrintErrors`, `PageMargins`, `PageSettings`. |
| 20 | `src/protection.rs` | 103 | 0 | W2 (`S1B`) | `protection.blood` | `PASSWORD_LIMIT`, `SheetAllowance`, `SheetProtection`, `EditRange`, `EditRangeChange`, `StructureProtection`, `SecretHandle`, `ProtectionTarget`. |
| 21 | `src/validation_rule.rs` | 86 | 0 | W2 (`S1B`) | `validation_rule.blood` | `ValidationAllow`, `ValidationOperator` (`takes_two`), `ValidationAlert`, `ValidationRule`. |
| 22 | `src/workbook_properties.rs` | 43 | 0 | W2 (`S1B`) | `workbook_properties.blood` | `WorkbookPropertyKind`, `WorkbookProperties`, `CustomWorkbookProperty`. |
| 23 | `src/calculation.rs` | 85 | 0 | W2 (`S1B`) | `calculation.blood` | `CalculationScope`, `ScopePort`, `CalculationNeed{Kind}`, `CalculationObstacle{Kind}`. |
| 24 | `src/find.rs` | 79 | 0 | W2 (`S1B`) | `find.blood` | `FindOptions`, `FindMatch`, `FindMatches`, `FindStep`, `FindScope`, `FindWithin`, `FindOrder`, `FindLookIn`. |
| 25 | `src/special_cells.rs` | 53 | 0 | W2 (`S1B`) | `special_cells.blood` | `ValueKinds` (`ALL`), `SpecialCells`, `SpecialCellsFound`. |
| 26 | `src/filter.rs` | 147 | 0 | W2 (`S1B`) | `filter.blood` | `FilterColor`, `ChosenColor`, `FilterCondition`, `PivotSort`, `PivotTest`, `PivotTop`, `PivotRule`, `FilterContent`, `FilterTest`, `FilterPeriod`, `ColumnFilter`. |
| 27 | `src/pivot.rs` | 519 | 0 | W2 (`S1B`) | `pivot.blood` | 18 structs + 13 enums for PivotTable layout/edit/facts (`has_base_field`, `has_base_item`, `source_name`). |
| 28 | `src/addins.rs` | 190 | 0 | W2 (`S1B`) | `addins.blood` | `AddinKind`, `AddinState`, `AddinOrigin`, `AddinFeatures` (`NAMED=200`, `of`, `with_commands`), `AddinSummary`, `AddinSecurity`, `AddinWay`, `AddinRoute`, `AddinList`, `AddinCommand`. |
| 29 | `src/clipboard.rs` | 464 | 7 | W2 (`S1B`) | `clipboard.blood` | `CellStyle` (`under`, `deny_unknown_fields`), `TableStyles` (custom `BTreeMap<u64, CellStyle>` JSON), `encode_html`, `COPY_CELL_LIMIT`, `BOM`, `Separator`, `number_text`, `value_text`, `field`, `encode`, `encode_tsv`, `table`, `file_text`, `grouped`, `file_name`, `text_name` (FNV-1a), `decode_text`. |
| 30 | `src/drawn_shape.rs` | 2,280 | 28 | W2 (`S1C`) | `drawn_shape.blood` | All ECMA-376 preset geometries, connectors, adjust values, arrowheads, dashes, 8x8 Excel patterns, gradients, shadows, effects, picture crop/flip/groups, `shape_markup`, `text_rect`, `RAISED_SIZE`. |
| 31 | `src/instruments.rs` | 498 | 0 | W2 (`S1C`) | `instruments.blood` | 36 structs + 11 enums for workbook inspection (charts, tables, pivots, scenarios, links, dependency atlas, anchored notes, issues, iterations, contributions). |
| 32 | `src/objects.rs` | 802 | 0 | W2 (`S1C`) | `objects.blood` | 33 structs + 14 enums for worksheet objects (charts, slicers incl. `SlicerItemLooks4`, drawings, live controls, pictures, sparklines, form controls, `ObjectFrame`/`ObjectRect` geometry, plus `NoteLook.frame()` helper). |
| 33 | `src/control_face.rs` | 128 | 0 | W2 (`S1C`) | `control_face.blood` | `ControlFace`, `control_markup` (8 form control kinds). |
| 34 | `src/workbook.rs` | 4,020 | 0 | W1 (`S0`) + W3 (`S2`) | `skin_core_types.blood` (`Provenance`, `StaleCause`, `Shown<T>`, `Budget`, `Capability`, `ModelWriteDiff`, `Refusal`, `NoteLook`, `SeriesKind`, & other leaf cycle-breakers) + `workbook_core.blood`, `workbook_ops.blood`, `workbook_events.blood` | Leaf cycle-breakers pinned in `S0`; remaining `workbook.rs` split cleanly into 3 cohesive `S2` files: core data/cell/summary/geometry/print/autofit (`workbook_core`), queries/operations/model/review/presentation changes (`workbook_ops`), events/updates/frames/`WorkbookPort`/`worksheet_metrics` (`workbook_events`). |
| 35 | `src/tiles.rs` | 411 | 0 | W1 (`S0`) + W3 (`S3`) | `skin_core_types.blood` (`TileBarrier`/`TileStamp`/`Publication`) + `tiles.blood` | `TileCell`/`TileGeometry`, budget constants, `retained_bytes`, `TILE_TAG`, `MAGIC = b"DNATILE2"`, `encode_tiles`, `decode_tiles`. |
| 36 | `src/snapshot.rs` | 56 | 0 | W1 (`S0`) + W3 (`S3`) | `skin_core_types.blood` (`BindingKind`/`BindingRead`) + `snapshot.blood` | `BindingValue`, `BindingSample`, `BindingSnapshot.get`. |
| 37 | `src/query.rs` | 877 | 2 | W3 (`S3`) | `query.blood` | `trait Query`, exact `100` `query!` typed query structs (renamed `QueryCalcMode`, `PlacementQuery`, `SpillBlockersQuery`), `NumericComparison`, `Census`, `ColumnEntryChoices`, `PivotFilterChoices`, `CalcActivity`, `CalcStatus` (`word`), `HistoryList`. |
| 38 | `src/wire.rs` | 305 | 0 | W3 (`S3`) | `wire.blood` | `SCHEMA_VERSION = 1`, `Message`, `WorkbookRequest`, `WorkbookReply`, `Envelope`, `Packet`, `trait Carrier`, `InProcess` JSON-exercising FIFO carrier, `decode`. |
| 39 | `src/contract.rs` + `data/contract-baseline.json` | 907 + 3,363 | 4 | W3 (`S3`) | `contract.blood` + `contract_baseline_data.blood` | `CONTRACT_MAJOR = 1`, `CONTRACT_MINOR = 124`, `FEATURES`, `ADDED`, `added_entry`, `BASELINE`, `Example`, `contract_examples`, `Offer`, `Agreement`, `ContractWalk` impls. |
| 40 | `tests/contract.rs` (107L, 4 tests) + `tests/compare_bank.rs` (16L, 1 test) + inline `#[cfg(test)]` (57 tests) | 123 (+ inline) | 62 | W3 (`S3`) | `skin_tests.blood` | All `62` upstream tests (`57` unit + `5` integration) + `edition.blood` branding tests + wire-format round-trip tests. |
| | **Total (`.rs` files)** | **16,484** | **62** | **3 Waves (6 workers)** | **`46` production `.blood` files + `1` test file** | **`0` forward cross-wave edges (programmatically proved)** |

---

## 2. Flat-Namespace Renames & Wire Equivalence Table

| Upstream Rust Path | BloodCell Symbol (`calc_skin.*`) | Wire Format |
|---|---|---|
| `calc_skin::query::CalcMode` | `calc_skin.QueryCalcMode` | Identical (`"Automatic"`, `"AutomaticExceptTables"`, `"Manual"`) |
| `calc_skin::query::Placement` | `calc_skin.PlacementQuery` | Identical (`WorkbookQuery.Placement`) |
| `calc_skin::query::SpillBlockers` | `calc_skin.SpillBlockersQuery` | Identical (`WorkbookQuery.SpillBlockers`) |
| `calc_skin::formula::CalcMode` | `calc_skin.CalcMode` | Identical (`"Auto"`, `"OnEnter"`) |
| `calc_skin::workbook::Placement` | `calc_skin.Placement` | Identical |
| `calc_skin::workbook::SpillBlockers` | `calc_skin.SpillBlockers` | Identical |

---

## 3. Complete Upstream Test → BloodCell Test Inventory (`62` Tests: `57` Unit + `5` Integration)

| Upstream File | Count | Exact Upstream Test Names (All Ported 1:1 to `pkg/calc_skin/skin_tests.blood`) |
|---|---:|---|
| `src/cell_format.rs` | 1 | `dc_a5pyx__a_general_number_narrows_under_a_decimal_comma_too` |
| `src/clipboard.rs` | 7 | `a_text_keeps_its_name_when_a_platform_changes_its_line_ends`, `numbers_are_the_shortest_decimal_that_reads_back_exactly`, `values_are_written_as_excel_reads_them_back`, `fields_are_quoted_only_for_the_separator_line_breaks_and_quotes`, `tables_end_every_row_and_keep_blank_rows_and_empty_strings`, `grid_copy_text_has_no_line_end_after_the_last_row`, `saved_tables_are_named_by_their_size` |
| `src/contract.rs` | 4 | `two_sides_settle_on_the_lesser_minor_and_the_features_both_list`, `this_build_lists_each_feature_once_and_no_addition_is_ahead_of_its_minor`, `every_variant_in_a_message_is_visited_under_its_enum`, `a_message_goes_out_only_when_its_minor_and_feature_are_negotiated` |
| `src/customization.rs` | 1 | `callbacks_are_told_from_properties` |
| `src/drawn_shape.rs` | 28 | `dc_zjsg_2__preset_paths`, `dc_zjsg_2__markup_has_fill_outline_dash_and_padded_anchored_paragraphs`, `mixed_text_runs_keep_their_properties_and_escape_text`, `dc_zjsg_2__a_line_has_no_fill_and_an_undrawn_geometry_has_no_markup`, `dc_zjsg_2__polygon_presets_follow_the_definitions_and_their_adjusts`, `dc_zjsg_2__a_regular_pentagon_touches_the_top_the_sides_and_the_bottom`, `dc_zjsg_2__block_arrows_take_shaft_and_head_from_their_adjusts`, `dc_zjsg_2__callouts_put_the_tail_on_the_side_the_point_lies_beyond`, `dc_zjsg_2__flowchart_shapes_and_round_rectangle_adjust`, `dc_zjsg_2__every_listed_preset_has_a_path_and_nothing_else_does`, `dc_zjsg_2__a_triangle_arrowhead_sits_on_the_end_and_shortens_the_line`, `dc_zjsg_2__arrowhead_types_and_sizes`, `dc_zjsg_2__linear_gradients_run_at_their_angle_across_the_box`, `dc_zjsg_2__path_gradients_spread_from_their_focus_and_fill_the_shape`, `dc_zjsg_2__rotation_is_the_callers_and_a_vertical_flip_turns_text`, `dc_zjsg_2__pattern_cells_cover_their_share_and_mirror_their_diagonals`, `dc_zjsg_2__a_group_draws_its_children_in_boxes_of_its_own`, `dc_zjsg_3__a_crop_scales_and_shifts_the_image_so_the_kept_part_fills_the_box`, `dc_zjsg_3__a_picture_draws_its_placeholder_and_its_outline`, `dc_zjsg_2__bent_and_curved_connectors_follow_their_definitions`, `dc_zjsg_2__a_bent_connectors_arrowheads_follow_its_end_segments`, `dc_zjsg_2__a_presets_text_rectangle_is_not_the_whole_frame`, `dc_zjsg_2__an_outer_shadow_is_a_second_pass_under_the_shape`, `dc_zjsg_2__pictures_in_groups_are_drawn_in_the_boxes_of_their_ancestors`, `dc_zjsg_2__pct20_and_diagCross_cells_are_excels`, `dc_zjsg_2__a_rectangles_thin_outline_is_whole_pixels`, `dc_a5pyx__clipped_text_leaves_out_lines_that_do_not_fit`, `dc_a5pyx__a_level_line_has_an_svg_to_be_drawn_in` |
| `src/formula.rs` | 4 | `fragment_preserves_exact_formula_text`, `every_link_key_round_trips`, `links_keep_todays_formula_fragments_and_leave_defaults_out`, `array_headers_are_a_link_key_off_by_default` |
| `src/microscope.rs` | 5 | `point_one_plus_point_two_is_three_ulps_from_point_three_neighbours`, `fields_split_the_ieee_layout`, `neighbours_cross_zero_and_stop_at_the_largest_finite`, `compare_reports_equal_within_and_different`, `divergence_m5_zeros_and_nan_compare_honestly` |
| `src/query.rs` | 2 | `an_answer_decodes_to_its_query_type_or_refuses`, `the_status_word_follows_excel` |
| `src/site.rs` | 2 | `handbook_pages_resolve_by_name`, `routes_are_distinct_site_paths` |
| `src/typeface.rs` | 3 | `calibri_takes_excels_pixels_digits_and_row_heights`, `dc_wzvrp_aptos_has_a_stand_in_as_wide_and_excels_digits`, `a_name_cannot_leave_its_quotes` |
| `tests/compare_bank.rs` | 1 | `dc_a1r06__compare_says_zeros_of_opposite_sign_and_nan_honestly` |
| `tests/contract.rs` | 4 | `a_frame_and_its_binary_payload_cross_the_same_carrier`, `stable_ids_round_trip_as_strings_without_javascript_number_loss`, `local_source_references_preserve_sheet_quoting_and_refuse_ambiguous_names`, `a_person_is_not_offered_the_command_an_add_in_registers_for_itself` |
| **Total** | **62** | **All `57` unit + `5` integration tests + BloodCell `edition.blood` & JSON wire-parity tests** |

---

## 4. Intentional Blood-Native Structural Differences & Future Sync Rules

| Upstream Rust Pattern | BloodCell Equivalent | Future Sync Translation Rule |
|---|---|---|
| `calc-macro-security` standalone crate | `pkg/calc_fml/macro_security.blood` imported via `calc_fml` dep | Any upstream change to `crates/calc-macro-security` syncs into `pkg/calc_fml/macro_security.blood` (Track A), automatically visible in `calc_skin`. |
| `serde` derive on 1-tuple enum variants / `[T; N]` / `BTreeMap<String, T>` / `PageNode` / `DockPanel` | Custom `impl std.Json` + native `impl std.Json for std.BTreeMap<str, T>` + `json_wire.blood` wrappers (`Rgb3`, `F64x*`, etc.) + `SlicerItemLooks4` (`objects.blood`) | When upstream adds a tuple enum variant, `BTreeMap<String, T>`, or fixed-array field, use `std.BTreeMap<str, T>` or update the corresponding `impl std.Json` (and `ContractWalk` if contract-gated). |
| `contract.rs` `serde::Serializer` `Walk` | `trait ContractWalk` | Any new enum variant added to `ADDED` gets a 1-line arm in its `impl ContractWalk`. |
| `InProcess` `Rc<RefCell<VecDeque>>` | Value-typed `InProcessBus` (`mut` methods) | Same FIFO + JSON-round-trip semantics, zero `RefCell`. |
| `include_str!("../data/...")` | `contract_baseline_data.blood` & `handbook_index_data.blood` | Regenerate static constants from `$DNACALC_ROOT/crates/calc-skin/data/` on future contract/handbook syncs. |
| Additive BloodCell Edition tokens | `edition.blood` (`S0`, pure constants) + `ThemeSettings.bloodcell_strand_defaults()` (`declarations.blood`, `S1B`) | BloodCell-only additive surface per `docs/specs/EDITION_BRANDING.md`; never alters upstream parity tests. |
