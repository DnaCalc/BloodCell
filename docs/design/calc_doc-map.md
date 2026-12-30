# `pkg/calc_doc` (Chunk C2-2 + C2-3 / C2-4 Roadmap) — Rust ↔ BloodCell Sync Map

- **Status:** Critic-Approved (Chunk C2-2 — `critic_c2_2_audit_v3`; C2-3 & C2-4 sections ready for addendum extension)
- **Synced Rust Baseline (`$DNACALC_ROOT`, strictly read-only):** `DnaCalc/DnaCalc` @ `df26904663ca356d8e2217c9f84227b7cc408e0c` (`master`, pinned for Chunks C2-0..C2-4; never modified)
- **Blood Toolchain:** `v0.0.27` (`#b574eb11`, store vintage `#b6a0044a`)
- **Oracle Root Env Var:** `$DNACALC_ROOT` (default `../DnaCalc`; strictly read-only, never vendored)
- **Companion Pre-Code Audit:** [`docs/design/calc_doc-audit.md`](calc_doc-audit.md)
- **Total Upstream Accounting:** `184 / 184` Rust `src/**/*.rs` files (`105,868` LOC, `170` unit tests) + `4 / 4` embedded runtime assets (`95,156` B) + `32` test/support files (`29,758` LOC, `362` integration tests):
  - **Chunk C2-2 (This Chunk):** `66` `.rs` files (`31,326` LOC, `66` unit tests) + `4` assets + hoisted Wave 1/2 helpers + `9` integration test suites + C2-2 `acceptance` subset + NIST FIPS-197 AES vectors + `115`-row `doc-open` differential parity
  - **Chunk C2-3 (Placeholder §5.1):** `70` `.rs` files (`44,870` LOC, `55` unit tests)
  - **Chunk C2-4 (Placeholder §5.2):** `48` `.rs` files (`29,672` LOC, `49` unit tests)
- **Diff Command for Future Syncs:**
  ```bash
  git -C "$DNACALC_ROOT" log df26904663ca356d8e2217c9f84227b7cc408e0c..HEAD -- \
    crates/calc-doc/
  ```

---

## 1. Complete 66-File Chunk C2-2 Rust → BloodCell Source Mapping

All `66` C2-2 Rust files (`31,326` LOC) live in flat `namespace calc_doc` under `pkg/calc_doc/` (`caps: []`, zero `ffi`, zero `unsafe`, zero `libm`).

### 1.1 Container, OPC, Policy, Source, Error, Crypto, Normalization & Root Modules (31 Rust Files)

| # | Upstream Rust File (`$DNACALC_ROOT/crates/calc-doc/src/`) | LOC | Unit Tests | BloodCell Destination (`pkg/calc_doc/`) | Wave / Owner | Structural & Sync Notes |
|---:|---|---:|---:|---|---|---|
| — | `Cargo.toml` + `CONTRACT.md` | 66 + 30 | 0 | `package.blood` | Wave 2.1 (A) | `caps: []`, `test_caps: [.Env, .Fs]`, pure `deps: [calc_value, calc_syntax, calc_func, calc_fml, calc_xml, calc_doc_model, calc_ovba_api, xml]`, pure `test_deps: [verify]` ONLY (zero `ffi`, zero `allow_ffi: true`, zero `calc_vba_bridge` — passes both `--release` and `--engine vm`). |
| 1 | `source.rs` | 169 | 0 | `source.blood` | Wave 2.1 (A) | `SourceError`, `SinkError`, `MemorySource`, value-typed `PackageSource.{Memory, External}` + `pub shareable service ExternalPackageSource default None` (**B2-4**, zero `dyn Trait` / zero `Shared`). |
| 2 | `policy.rs` | 56 | 0 | `policy.blood` | Wave 2.1 (A) | `PackageLimits` (`1 GiB`, `20_000`, `1 GiB`, `4 GiB`, `64 MiB`, `200`), `OpenPolicy { package, xml }`. |
| 3 | `error.rs` | 352 | 0 | `error.blood` | Wave 2.1 (A) | `UnsafeName` (6 variants), `OpenError` (25 variants), `PartReadError` (8 variants), exact `.display()` + bare-variant `open_error_tag` helpers. |
| 4 | `zip/crc32.rs` | 51 | 0 | `zip_crc32.blood` | Wave 2.1 (A) | Thin `Crc32` wrapper over `std.hash.crc32` / `std.hash.crc32_from` (`@intrinsic("crc32_ieee_update")`, **B2-1**). |
| 5 | `zip/name.rs` | 30 | 0 | `zip_name.blood` | Wave 2.1 (A) | `check(name) fails { UnsafeName }`: `Empty`, `Absolute`, `Colon`, `ControlCharacter`, `EmptySegment`, `DotSegment`. |
| 6 | `zip/mod.rs` | 700 | 0 | `zip.blood` | Wave 2.1 (A) | Full EOCD/ZIP64/central-dir/local-header/data-descriptor/overlap/`span_crc`/`deflate_bound` + **`std.compress.deflate.inflate_consumed`** (NEVER `inflate_raw`!) with `WINDOW` (`32_768`), `size_hint = min_u64(raw.len*2, declared)` (explicit `min_u64` helper; `std.u64` has no `min` helper in `v0.0.27`), subtraction-safe `02-01` / `02-07` / `02-12`. |
| 7 | `opc.rs` | 605 | 0 | `opc.blood` | Wave 2.1 (A) | `Part`, `ContentTypes`, `TargetMode`, `Relationship`, `Relationships`, `Package`, irregular-archive + Override-case rebuild via `zip_write.new_archive_from`, Excel ID-less `<Relationship>` tolerance (`opc.rs:563`). |
| 8 | `xml.rs` | 5 | 0 | *(retired — **B3-1**)* | — | 5-line Rust `pub use calc_xml::*` facade; Blood qualifies `calc_xml.*` directly. |
| — | *(New: FIPS-197 AES, replacing `aes = "=0.8.4"`)* | — | — | `aes.blood` | Wave 2.1 (B) | Pure-Blood `@overflow(wrap)` FIPS-197 AES-128/192/256 ECB + CBC (~240 LOC, **B2-3**), verified by NIST FIPS-197 Appendix B & C.1–C.3 tests. |
| 9 | `password.rs` | 197 | 1 | `password.blood` | Wave 2.1 (B) | `MAX_SPIN = 10_000_000` (`02-02`), `PasswordHash`, `BookProtection`, zero-alloc `std.crypto.Sha512` spin loop (`number_first` flag), Base64, XML-escaped `attributes()` (`02-03`), + hoisted MS-XLS 16-bit XOR `password_verifier`. |
| 10 | `encryption.rs` | 515 | 0 | `encryption.blood` | Wave 2.1 (B) | MS-OFFCRYPTO via `service calc_ovba_api.OvbaBridge` (`cfb_read_streams`, `cfb_write`), `VelvetSweatshop`, Standard (Excel 2007 SHA-1/AES-ECB) & Agile (`OpenPolicy.xml` `02-11`, SHA-1/256/384/512 + AES-CBC 4096B segments), deterministic `HmacSha512` re-encrypt + `\x06DataSpaces`, + hoisted `is_legacy` 8B signature sniffer. |
| 11 | `strict.rs` | 282 | 2 | `strict.blood` | Wave 2.1 (B) | Strict Open XML (`http://purl.oclc.org/ooxml/`) → Transitional rewrite (namespaces, DrawingML/chart percentages, `conformance`, ISO date `<c t="d">`). |
| 12 | `alternate_styles.rs` | 172 | 1 | `alternate_styles.blood` | Wave 2.1 (B) | Hancom Office `mc:AlternateContent` style-list fallback resolution (refusing Microsoft choices and lost-namespace fallbacks). |
| 13 | `usual_form.rs` | 220 | 0 | `usual_form.blood` | Wave 2.1 (B) | Retry-only third-party normalization (ISO-8859-1 → UTF-8, dangling styles rel, `state="show"`, bad cell refs `B`/`2_1`, empty `<f>` beside `<v>`, `<v>` beside `<is>`). |
| 14 | `blank.rs` | 304 | 2 | `blank.blood` | Wave 2.1 (B) | `blank_package`, `blank_package_named*`, `blank_package_for_sheets*`, `blank_package_with_sheets` (`Aptos Narrow`, `compatibilityVersion = 2` `dc-e0vif`). |
| 15 | `book_settings.rs` | 117 | 1 | `book_settings.blood` | Wave 2.3 (A) | `BookPassword`, `BookSettings` (embeds `Option<Queries>` & `Option<Vec<CustomView>>`), `book_numbers`, `names_book`, UTF-16LE worksheet `custom_properties` (zero Wave 2.1/2.2 callers; only called by Wave 2.3 A `lib`/`load`/`load_properties`). |
| 16 | `vba.rs` | 117 | 0 | `vba.blood` | Wave 2.1 (B) | `VBA_PROJECT_CONTENT_TYPE`, `VbaReadPolicy` (`8 MiB`), `VbaProjectPart`, `VbaReadError`, opaque `vbaProject.bin` reader. |
| 17 | `cell_styles.rs` | 150 | 0 | `cell_styles.blood` | Wave 2.1 (C) | `BuiltInCellStyle`, `built_in_cell_styles`, `unused_cell_styles`, `name_built_in_styles`, `use_cell_style` over `CELL_STYLES_TSV` (`assets_data.blood`). |
| 18 | `table_style.rs` | 334 | 0 | `table_style.blood` | Wave 2.1 (C) | ECMA-376 §18.8.41 table style cascade + `written_format` over `TABLE_STYLES_TSV` (`assets_data.blood`). |
| 19 | `pivot_style.rs` | 474 | 0 | `pivot_style.blood` | Wave 2.1 (C) | Excel 16.0.20625 15-part PivotTable style cascade (`dc-j9amg`) over `PIVOT_STYLES_TSV` (`assets_data.blood`). |
| 20 | `look.rs` | 856 | 4 | `look.blood` | Wave 2.1 (C) | `LookColor`, `BarLook`, `IconLook`, `CellLook`, `Appearance`, Windows HLS (`0..=240`) tint arithmetic, color-scale/data-bar/icon-set/top-bottom/average/duplicate evaluators (uses `conditional_types.blood` in Wave 2.1 C). |
| 21 | `rich_text.rs` | 235 | 2 | `rich_text.blood` | Wave 2.2 (B) | `rich_text`, `rich_record`, `shared` rich-run parser over `sharedStrings.xml` (`<r>/<rPr>/<t>`, paired with `load_styles.blood` `font_child`). |
| 22 | `custom_xml.rs` | 164 | 1 | `custom_xml.blood` | Wave 2.1 (C) | `CustomXmlItem`, `CustomXmlPart`, `HeldPart`, `held_parts`, `as_utf8` (UTF-16 LE/BE → UTF-8), `parts_in`/`parts_matching`, CRC-32 `item_id`. |
| 23 | `custom_views.rs` | 234 | 0 | `custom_views.blood` | Wave 2.3 (A) | `CustomView`, `SheetLook`, `name_stem`, `held(...)` read path via hoisted `xml_reader.element_sources`, `load_page_setup.read`, `load_filter.read`, and `LoadedSheet` (`look_xml`/`view_xml` filter serialization completed in C2-3). |
| 24 | `queries.rs` | 143 | 0 | `queries.blood` | Wave 2.3 (A) | `Connection`, `QueryTable`, `TextColumn`, `Queries`, `held(...)` over `connections.xml` & `queryTable` parts (takes `&LoadedSheet`, calls `load_metadata.related`). |
| 25 | `ribbon.rs` | 143 | 2 | `ribbon.blood` | Wave 2.1 (C) | `REL_2006`, `REL_2007`, `REL_QUICK_ACCESS`, `of_package` (Office 2010 > 2007 precedence + optional QAT merge via `calc_xml.RibbonDocument`). |
| 26 | `office_ui.rs` | 881 | 7 | `office_ui.blood` | Wave 2.1 (C) | `CUSTOM_UI_2006`, `CUSTOM_UI_2009`, `OfficeUi`, `UiElement`, `UiId`, `UiPlace`, byte-preserving ribbon settings editor (`MAX_BYTES = 4 MiB`, `MAX_ELEMENTS = 20_000`). |
| 27 | `mashup.rs` | 594 | 3 | `mashup.blood` | Wave 2.1 (C) | `MASHUP`, `Mashup`, `MashupQuery`, `[MS-QDEFF]` 8.1 binary envelope + embedded ZIP `Formulas/Section1.m` + `PermissionList` + `LocalPackageMetadataFile`. |
| 28 | `mashup/language.rs` | 568 | 2 | `mashup_language.blood` | Wave 2.1 (C) | Power Query M recursive-descent parser (`DEEPEST = 200`, `names_read`, `is_plain`, `#!"..."` identifiers, `#(...)` escapes). |
| 29 | `formula_sources.rs` | 253 | 0 | `formula_sources.blood` | Wave 2.2 (A) | `FormulaSourceBudget`, `RegroupedFormulaSources`, `regroup_formula_sources` keyed by `FormulaBlockId` (replacing `Arc::as_ptr`, **B2-6**; paired with `load_shift.blood` / `load_sheet.blood`). |
| 30 | `edit.rs` | 599 | 0 | `edit.blood` | Wave 2.1 (C) | `PreparedEdit`, `EditError`, `check_formula`, `prepare_edit`, `prepare_structural_edit`, `prepare_sheet_edit`, `vacates_chart_sheet`, `accompanies_sheet` (`A-07`, `error_constant_held` via hoisted `rich_error_type`). |
| 31 | `lib.rs` | 407 | 0 | `lib.blood` | Wave 2.3 (A) | `OpenedDocument`, `archive_files`, `open`, `open_with_password` (ZIP → MS-OFFCRYPTO decrypt → `strict.convert` → `alternate_styles.resolve`; `.xls`/`.xlsb` branches wired in C2-4). |

### 1.2 35-File OOXML Loader (`src/load/*.rs` → `pkg/calc_doc/load_*.blood`)

| # | Upstream Rust File (`$DNACALC_ROOT/crates/calc-doc/src/load/`) | LOC | Unit Tests | BloodCell Destination (`pkg/calc_doc/`) | Wave / Owner | Structural & Sync Notes |
|---:|---|---:|---:|---|---|---|
| — | *(Shared primitives extracted from `load/mod.rs`)* | *(in #66)* | 0 | `load_common.blood` | Wave 2.1 (A) | `MAIN_NAMESPACE`, `RELATIONSHIP_ATTRIBUTES`, `FORMULA_MAX_UTF16_CODE_UNITS`, `Events`, `read_xml`, `collapsed`, `relationship_attribute`, `SourcePart`, `CachedValue`, `FileCached`, `LoadRepair`, `FileProtection`, `EditRange`, `Consolidation` — eliminates all Wave 2.1/2.2 → Wave 2.3 edges. |
| — | *(Pure conditional-format types extracted from `load/conditional.rs:19-237, 567`)* | *(in #46)* | 0 | `conditional_types.blood` | Wave 2.1 (C) | `ConditionalFormat`, `Threshold` (`formula`, `threshold_formula`), `ColorScale`, `DataBar`, `BarExtension`, `BarAxis`, `IconSet` (`is_extension`), `NO_ICON`, `EXTENSION_ICON_SETS`, `ConditionalRule` (`differential`, `check_formulas`, `has_unheld_extension`) — depends ONLY on `calc_doc_model`, letting `look.blood` (Wave 2.1 C) compile cleanly at the Wave 2.1 barrier. |
| 32 | `load/error.rs` | 274 | 0 | `load_error.blood` | Wave 2.1 (A) | `LoadError` (14 variants), `CellError` (17 variants), exact `.display()` & bare-variant `load_error_tag`. |
| 33 | `load/address.rs` | 92 | 1 | `load_address.blood` | Wave 2.1 (A) | `column_letters`, `row_number`, `cell`, `area`, grid edge bounds (`1..=1_048_576`, `1..=16_384`). |
| 34 | `load/iso_date.rs` | 160 | 1 | `load_iso_date.blood` | Wave 2.1 (A) | `serial` (transitional 1900 w/ 1900-02-29=60 & 1904) vs `strict_serial` (1899-12-30 epoch). |
| 35 | `load/strings.rs` | 125 | 1 | `load_strings.blood` | Wave 2.1 (A) | `_xHHHH_` UTF-16 `decode`, `string_item` (`<t>` + `<r>/<t>`, skipping `<rPh>`), `shared_strings`. |
| 36 | `load/shift.rs` | 589 | 2 | `load_shift.blood` | Wave 2.2 (A) | Relative reference occurrence mover `Moves` emitting `Vec<calc_doc_model.FormulaTemplatePiece>` directly (**B2-6**). |
| 37 | `load/metadata.rs` | 561 | 0 | `load_metadata.blood` | Wave 2.2 (A) | `CellMeta` (`XLDAPR` dynamic arrays), `ValueMeta` (`XLRICHVALUE` `_error`/`_webimage`, `mdxMetadata`), `xl/richData/` reader. |
| 38 | `load/external.rs` | 405 | 0 | `load_external.blood` | Wave 2.2 (A) | `externalLink` cached books, sheets, cells, blanks, defined names (`dc-ylr`). |
| 39 | `load/manifest.rs` | 666 | 0 | `load_manifest.blood` | Wave 2.2 (A) | DNA view manifest (`urn:dnacalc:view-manifest` v1), `_dna.block.<32hex>` locators, `LayoutWarning`s (always non-fatal). |
| 40 | `load/sheet_names.rs` | 345 | 2 | `load_sheet_names.blood` | Wave 2.3 (A) | `names_a_sheet`, `in_sheet`, `in_workbook` (takes `&LoadedSheet`, uses hoisted `is_xlsb_unread_part`). |
| 41 | `load/sheet.rs` | 1,939 | 3 | `load_sheet.blood` | Wave 2.2 (A) | Owns `FormulaRecord`, `SharedFormula`, `SharedSource`; sparse cell/formula/array/dataTable/shared-group loader, `opened()` (`-0.0`/subnormal → `+0.0`), reader tolerance repairs, `without_signed_zeros`, `template_key` rejection cache, + hoisted `text_sources` extractor (via `xml_reader.Reader`). |
| 42 | `load/styles.rs` | 461 | 0 | `load_styles.blood` | Wave 2.2 (B) | `numFmts`, `fonts` (incl. `font_child` & `vertAlign` `font_effects`), `fills`, `borders`, `cellStyleXfs`, `cellXfs`, `cellStyles` (`name_built_in_styles`), `dxfs`, `tableStyles`, `colors`. |
| 43 | `load/theme.rs` | 140 | 0 | `load_theme.blood` | Wave 2.2 (B) | `Theme`, `read_theme_parts`, `read_formats` (using `OFFICE_FORMATS_XML` in `assets_data.blood`), `theme_file` (`.thmx` / raw XML). |
| 44 | `load/checkboxes.rs` | 98 | 0 | `load_checkboxes.blood` | Wave 2.2 (B) | Feature property bag checkbox format complements (`xl/featurePropertyBag/`). |
| 45 | `load/tab_color.rs` | 25 | 0 | `load_tab_color.blood` | Wave 2.2 (B) | `sheetPr/tabColor` reader for worksheets, chart sheets, and dialog sheets. |
| 46 | `load/conditional.rs` | 859 | 0 | `load_conditional.blood` | Wave 2.2 (B) | XML reader for standard `cfRule` + `x14` data-bar/icon-set/extension rules over Wave 2.1 C `conditional_types.blood` value types (using hoisted `icon_count`) + hoisted `conditional_sources` extractor (via `xml_reader.Reader`). |
| 47 | `load/validation.rs` | 283 | 0 | `load_validation.blood` | Wave 2.2 (B) | Standard + `x14` `dataValidations`, `movement_supported`, + hoisted `validation_sources` extractor (via `xml_reader.Reader`). |
| 48 | `load/filter.rs` | 554 | 0 | `load_filter.blood` | Wave 2.2 (B) | `autoFilter`, `filterColumn` (8 criteria kinds), shared physical/manual row visibility reconciliation. |
| 49 | `load/geometry.rs` | 650 | 0 | `load_geometry.blood` | Wave 2.2 (B) | `SheetGeometry`, `ColumnSpan`, `RowFormat`, `SheetView`, `SheetViewMode`, `SheetZooms`, frozen/split panes. |
| 50 | `load/outline.rs` | 227 | 0 | `load_outline.blood` | Wave 2.2 (B) | Row/column outline levels (`<= 7`), `collapsed` flags, summary below/right settings. |
| 51 | `load/page_setup.rs` | 280 | 1 | `load_page_setup.blood` | Wave 2.2 (B) | `pageMargins`, `printOptions`, `pageSetup`, `headerFooter`, `rowBreaks`, `colBreaks` (read pass; save-preflight `check_print_objects` on `LoadedWorkbook` completed in C2-3). |
| 52 | `load/header_pictures.rs` | 100 | 0 | `load_header_pictures.blood` | Wave 2.2 (B) | Legacy VML header/footer pictures (`LH`/`CH`/`RH`/`LF`/`CF`/`RF`). |
| 53 | `load/sparkline.rs` | 94 | 0 | `load_sparkline.blood` | Wave 2.2 (B) | `x14:sparklineGroups` reader (`dc-zjsg.7`). |
| 54 | `load/scenario.rs` | 106 | 0 | `load_scenario.blood` | Wave 2.2 (B) | Worksheet `scenarios` / `scenario` / `inputCells` reader. |
| 55 | `load/tables.rs` | 567 | 0 | `load_tables.blood` | Wave 2.2 (C) | `ListObject` (`xl/tables/table*.xml`), table columns, calculated formulas, totals, query/XML flags, table `autoFilter`. |
| 56 | `load/pivot.rs` | 1,418 | 0 | `load_pivot.blood` | Wave 2.2 (C) | `PivotCaches`, `SheetPivots`, bounded `read_records` (`<= 100,000` records, `<= 1,000,000` items), calculated items/groups/filters/styles. |
| 57 | `load/data_model.rs` | 606 | 2 | `load_data_model.blood` | Wave 2.2 (C) | PowerPivot / CUBE connections, measures, relationships, `TextConnection`, `TextQueryTable` (`text_query_tables` takes lightweight `SheetPartRef { id, part }` slices so zero Wave 2.2 → 2.3 edge). |
| 58 | `load/review.rs` | 611 | 2 | `load_review.blood` | Wave 2.2 (C) | Legacy notes + VML note boxes (`NoteFrame`), threaded comments, `personList`, hyperlinks + hoisted `review_sources` & `review_rich_spans` (via `xml_reader.Reader`). |
| 59 | `load/properties.rs` | 282 | 0 | `load_properties.blood` | Wave 2.3 (A) | Core (`docProps/core.xml`), extended (`app.xml`, incl. `of_excel_2007`), and custom (`custom.xml`) properties on `LoadedWorkbook`. |
| 60 | `load/slicers.rs` | 118 | 0 | `load_slicers.blood` | Wave 2.2 (C) | Slicer caches & `connect(...)` wiring into `PivotState`. |
| 61 | `load/places.rs` | 203 | 0 | `load_places.blood` | Wave 2.2 (C) | `SheetPlaces` (occupied/styled/merged/table/pivot/filter extents). |
| 62 | `load/identities.rs` | 155 | 1 | `load_identities.blood` | Wave 2.2 (D) | Drawing/chart/shape unique identity disambiguation (`dc-p1ef1.16`). |
| 63 | `load/drawing.rs` | 1,864 | 1 | `load_drawing.blood` | Wave 2.2 (D) | Owns `SheetActiveXControl` (paired with `ChartAnchor` in `load_chart.blood`); DrawingML shapes, groups, pictures, text equations, theme formats, legacy form controls, ActiveX `OLEObjects`. |
| 64 | `load/chart.rs` | 2,666 | 17 | `load_chart.blood` | Wave 2.2 (D) | Classic `c:chartSpace` (all plot types, axes, data labels, error bars, trendlines, stock lines, shared `PointBudget` `dc-pun36`) + hoisted `chart_kept_formulas` (via `xml_reader.Reader`). |
| 65 | `load/chartex.rs` | 518 | 2 | `load_chartex.blood` | Wave 2.2 (D) | Excel 2016+ `cx:chartSpace` (waterfall, treemap, sunburst, funnel, boxWhisker, histogram) sharing `PointBudget`. |
| 66 | `load/mod.rs` | 3,358 | 0 | `load.blood` | Wave 2.3 (A) | `LoadedWorkbook` (value struct, no `Arc<Answers>` `Mutex`, **B2-7**), `LoadedSheet`, `DateSystem`, `CalcMode`, `DisplayObjects`, `load`, `load_preserving_sheet_ids`, `usual_form` fallback retry. *(Shared helpers/types extracted to `load_common.blood` Wave 2.1 A, `FormulaRecord`/`SharedFormula` to `load_sheet.blood` Wave 2.2 A, `SheetActiveXControl` to `load_drawing.blood` Wave 2.2 D; save-preflight `check_*` methods deferred to C2-3.)* |

---

## 2. Embedded Static Assets & Hoisted Cross-Chunk Helpers

### 2.1 Deterministic Asset Generator (`tools/gen_calc_doc_assets.py` → `pkg/calc_doc/assets_data.blood`)

| # | Upstream Asset (`$DNACALC_ROOT/crates/calc-doc/`) | Bytes | SHA-256 (Pinned @ `df269046`) | BloodCell Constant | Consumer |
|---:|---|---:|---|---|---|
| 1 | `data/cell-styles.tsv` | `4,143` | `26974ecc2863ca0e0c3844ab8a532299a467d7e6fea259597a22858cfeaa3548` | `CELL_STYLES_TSV: str` | `cell_styles.blood` |
| 2 | `data/table-styles.tsv` | `22,229` | `8ca71e79a8ee291f205000f349e95aaa5e0f78ff83bcb680c447f62eebcd9bf5` | `TABLE_STYLES_TSV: str` | `table_style.blood` |
| 3 | `data/pivot-styles.tsv` | `66,545` | `bd0b2737a766e2a13f4d6980b46370af758b49d8a2f630939587911e996971fc` | `PIVOT_STYLES_TSV: str` | `pivot_style.blood` |
| 4 | `src/load/office_formats.xml` | `2,239` | `7c0c6d0b67839337393c5a3e830d70703bcf95df2387357ab7d33c0aef32461d` | `OFFICE_FORMATS_XML: str` | `load_theme.blood` |

### 2.2 Hoisted Cross-Chunk Helpers (Landing in C2-2 to Eliminate Circular Edges)

| # | Helper | Upstream Origin | BloodCell Destination | Wave / Owner |
|---:|---|---|---|---|
| H1 | `new_archive`, `new_archive_from`, `SpreadsheetFormat` | `src/save/mod.rs:903-1117` + `SpreadsheetFormat` | `pkg/calc_doc/zip_write.blood` | Wave 2.1 (A) |
| H2 | `xstring`, `xstring_attribute`, `needs_preserve`, `attribute_value`, `number` (`[1e-5, 1e15)` exact threshold), `a1`, `RawTag`, `Splice` | `src/save/text.rs` (439 LOC, 3 tests) | `pkg/calc_doc/xml_text.blood` | Wave 2.1 (A) |
| H2b | Full XML tag-span `Reader`, `Spanned`, `ReaderError`, `element_sources`, `element_source_at`, `without_revision_ids` | `src/save/reader.rs` (237 LOC, 1 test) | `pkg/calc_doc/xml_reader.blood` | Wave 2.1 (A) |
| H3 | MS-XLS 16-bit XOR `password_verifier` & `is_legacy` 8-byte signature sniffer | `src/xls/crypto.rs:254-263` + `src/xls/mod.rs:80-102` | `password.blood` & `encryption.blood` | Wave 2.1 (B) |
| H4 | `icon_count`, `rich_error_type` / `is_rich_error`, `is_xlsb_unread_part` | `save/conditional.rs:449`, `save/array_metadata.rs:295`, `xlsb/mod.rs:114` | `pkg/calc_doc/meta_helpers.blood` | Wave 2.1 (C) |
| H5 | Lean read-side source extractors (`text_sources`, `conditional_sources`, `validation_sources`, `review_sources`/`rich_spans`, `chart_kept_formulas` — all over hoisted `xml_reader.Reader` — plus `view_part_read`) | `save/{sheet,conditional,validation,review,chart/formulas,view_part}.rs` | Respective `load_*.blood` + `load_view_part.blood` | Wave 2.2 (A/B/C/D) |

---

## 3. Complete C2-2 Test Suite & Differential Parity Mapping

| # | Upstream Suite (`$DNACALC_ROOT/crates/calc-doc/`) | Cases | BloodCell Destination | Notes |
|---:|---|---:|---|---|
| 1 | `src/` C2-2 unit tests (22 files) + `save/text.rs` (3) + `save/reader.rs` (1) | `66 + 3 + 1 = 70` | Co-located `test "..."` blocks or `pkg/calc_doc/unit_tests.blood` | All 70 unit tests (`alternate_styles`, `blank`, `book_settings`, `custom_xml`, `look`, `mashup`, `mashup/language`, `office_ui`, `password`, `ribbon`, `rich_text`, `strict`, `xml_text`, `xml_reader`, and all 13 `load/*` test modules). |
| 2 | NIST FIPS-197 AES-128 / 192 / 256 ECB & CBC + SP 800-38A | `4` tests (`8+` vectors) | Co-located in `pkg/calc_doc/aes.blood` (lines 375–585) | Appendix B + C.1/C.2/C.3 known-answer vectors + SP 800-38A CBC/ECB + multi-segment CBC round-trips (`4096`B MS-OFFCRYPTO segments), co-located in `aes.blood` instead of a separate `aes_tests.blood`. |
| 3 | `tests/hostile_zip.rs` | `23` | `pkg/calc_doc/hostile_zip_tests.blood` | Truncation/bit-flip fuzz, entry-count/ratio/aggregate-ratio (`02-07`), ZIP64 overflow (`02-01`), unsafe names, duplicates, overlaps, CRC mismatch, DTD/depth/attr/UTF-8, rich-workbook damage, damaged VBA, bad theme hex. |
| 4 | `tests/hostile_errors.rs` | `9` | `pkg/calc_doc/hostile_errors_tests.blood` | Exhaustive `OpenError`/`PartReadError` matrix (using `ExternalPackageSource` test layers), deflate-bomb allocation budget, hostile sheet/part XML, `dc-pun36` linear/budget/chart-point checks, ratio floor. |
| 5 | `tests/encrypted_packages.rs` *(open cases)* | `1` *(+2 in C2-3)* | `pkg/calc_doc/encrypted_tests.blood` + `tools/parity_driver/doc_open.blood` | `pkg/calc_doc/encrypted_tests.blood` runs 100% pure Blood over `calc_ovba_api.Null` / `calc_ovba_api.Mock` (full MS-OFFCRYPTO Agile & Standard decryption + deterministic Agile re-encryption round-trips, passing under BOTH `--release` AND `--engine vm`). Live OLE2 CFB encrypted-fixture integration tests on `encrypted/{agile,standard-128,standard-256}.xlsx` (`pässwörd` succeeds; `None` → `PasswordRequired`; `"wrong"` → `WrongPassword`) run inside `tools/parity_driver` wired with `provide { calc_vba_bridge.CalcvbaRaw, calc_vba_bridge.Live }`. |
| 6 | `tests/open_tolerance.rs` | `8` | `pkg/calc_doc/tolerance_tests.blood` | Irregular archives, contradictory archives refused, third-party cells, addressless rich text, Hancom `AlternateContent`, Excel-opened vs Excel-refused forms, ISO-8859-1 + ID-less relationship. |
| 7 | `tests/reader_tolerance.rs` *(open/load cases)* | `10` *(+2 save in C2-3)* | `pkg/calc_doc/tolerance_tests.blood` | Controls without repair, empty `rId`, dangling `rId`, array `<f ca="1"/>` vs dropped `<f>`, duplicate `sheetId` renumbering, `-0.0`/subnormal → `+0.0`, inline string without `<is>`. |
| 8 | `tests/strict_packages.rs` *(open case)* | `1` *(+1 save in C2-3)* | `pkg/calc_doc/tolerance_tests.blood` | Strict Open XML workbook opens with ISO dates converted to serial numbers. |
| 9 | `tests/table_styles.rs`, `tests/font_effects.rs`, `tests/custom_views.rs` | `5 + 1 + 1 = 7` | `pkg/calc_doc/styles_views_tests.blood` | Built-in/custom table styles, built-in cell styles, `vertAlign` font field, Excel custom views load. |
| 10 | `tests/acceptance.rs` *(C2-2 open/load subset)* | `9` | `pkg/calc_doc/acceptance_open_tests.blood` | `cdoc_m1_1__malformed_zip`, `cdoc_m1_2__authored_vs_cache`, `loading_other_sheets_does_not_copy_previously_loaded_dimensions`, `loading_cells_does_not_allocate_a_workbook_sized_input_vector`, `cdoc_m1_2__sparse_extent`, `dc_0k9__hidden_rows_load`, `dc_hsa5_7__sparse_shared_members_retain_one_source`, `dc_hsa5_9__cell_edits_prune_members_without_rendering_the_source`, `cdoc_m2_1__unknown_version`. |
| 11 | Live Differential Parity (`tools/parity-driver-rust/src/c2_doc.rs`) | **`115` rows** | `tools/parity_driver/doc_open.blood` + `tools/parity-gate --milestone c2-2` | All `109` OOXML fixtures (`89 .xlsx + 19 .xlsm + 1 .xlam`) + `6` encrypted password probes (`#no_password`, `#wrong_password`) = `115` rows, `0` diffs vs Rust `calc-doc` (`BLOOD_NO_VERDICT_CACHE=1`), wired with `provide { calc_vba_bridge.CalcvbaRaw, calc_vba_bridge.Live }`. |

---

## 4. Chunk C2-2 Disjoint Parallel Worker Ownership Plan (2–4 Workers per Wave)

Every worker in a wave owns a strictly disjoint file set in `pkg/calc_doc/`. Within Wave 2.1 and Wave 2.2, parallel workers edit disjoint files in the same `pkg/calc_doc` package and **`blood check --all-errors` runs once at each wave barrier** (serialized per `docs/PROCESS.md` §5). The cross-wave compilation graph is **strictly acyclic**: **zero** Wave 2.1 → Wave 2.2/2.3 edges and **zero** Wave 2.2 → Wave 2.3 edges.

| Wave | Worker | Exclusive File Ownership | Depends On |
|---|---|---|---|
| **Wave 2.1** (3 workers) | `worker_c2_2_w1_container` | `pkg/calc_doc/package.blood`, `source.blood`, `policy.blood`, `error.blood`, `zip_crc32.blood`, `zip_name.blood`, `zip.blood`, `zip_write.blood`, `opc.blood`, `xml_text.blood`, `xml_reader.blood`, `load_common.blood`, `load_error.blood`, `load_address.blood`, `load_iso_date.blood`, `load_strings.blood` | `calc_xml`, `calc_doc_model`, `calc_ovba_api` |
| **Wave 2.1** | `worker_c2_2_w1_crypto_norm` | `pkg/calc_doc/aes.blood`, `password.blood`, `encryption.blood`, `strict.blood`, `alternate_styles.blood`, `usual_form.blood`, `blank.blood`, `vba.blood` | Wave 2.1 A types (`opc`, `zip_write`, `xml_text`, `load_common`, `load_address`, `load_iso_date`) |
| **Wave 2.1** | `worker_c2_2_w1_styles_aux` | `tools/gen_calc_doc_assets.py`, `pkg/calc_doc/assets_data.blood`, `meta_helpers.blood`, `conditional_types.blood`, `cell_styles.blood`, `table_style.blood`, `pivot_style.blood`, `look.blood`, `custom_xml.blood`, `ribbon.blood`, `office_ui.blood`, `mashup.blood`, `mashup_language.blood`, `edit.blood` | Wave 2.1 A types + `calc_fml`/`calc_syntax` |
| **Wave 2.2** (4 workers) | `worker_c2_2_w2_load_core` | `pkg/calc_doc/load_shift.blood`, `load_metadata.blood`, `load_external.blood`, `load_manifest.blood`, `load_sheet.blood`, `formula_sources.blood`, `load_view_part.blood` | Wave 2.1 |
| **Wave 2.2** | `worker_c2_2_w2_load_styles` | `pkg/calc_doc/load_styles.blood`, `rich_text.blood`, `load_theme.blood`, `load_checkboxes.blood`, `load_tab_color.blood`, `load_conditional.blood`, `load_validation.blood`, `load_filter.blood`, `load_geometry.blood`, `load_outline.blood`, `load_page_setup.blood`, `load_header_pictures.blood`, `load_sparkline.blood`, `load_scenario.blood` | Wave 2.1 |
| **Wave 2.2** | `worker_c2_2_w2_load_tables` | `pkg/calc_doc/load_tables.blood`, `load_pivot.blood`, `load_data_model.blood`, `load_review.blood`, `load_slicers.blood`, `load_places.blood` | Wave 2.1 |
| **Wave 2.2** | `worker_c2_2_w2_load_draw` | `pkg/calc_doc/load_identities.blood`, `load_drawing.blood`, `load_chart.blood`, `load_chartex.blood` | Wave 2.1 |
| **Wave 2.3** (2 workers) | `worker_c2_2_w3_assembly` | `pkg/calc_doc/load.blood`, `pkg/calc_doc/load_properties.blood`, `pkg/calc_doc/load_sheet_names.blood`, `pkg/calc_doc/book_settings.blood`, `pkg/calc_doc/custom_views.blood`, `pkg/calc_doc/queries.blood`, `pkg/calc_doc/lib.blood`, `workspace.blood` (add `"pkg/calc_doc"`) | Wave 2.2 |
| **Wave 2.3** | `worker_c2_2_w3_tests_parity` | Pure `pkg/calc_doc/{hostile_zip,hostile_errors,encrypted,tolerance,styles_views,acceptance_open}_tests.blood` (`calc_ovba_api.{Null,Mock}`; NIST FIPS-197 AES-128/192/256 ECB/CBC + SP 800-38A + 4096B segment tests co-located in `pkg/calc_doc/aes.blood`), `tools/parity_driver/{package.blood,doc_open.blood,main.blood}` (115-row `doc-open` + live OLE2 CFB encrypted-fixture tests via `provide { calc_vba_bridge.CalcvbaRaw, calc_vba_bridge.Live }`), `tools/parity-gate` (`--milestone c2-2`) | Wave 2.3 assembly |

---

## 5. Structured Placeholder Tables for Chunks C2-3 & C2-4 (Completing `184 / 184` Files)

### 5.1 Chunk C2-3 — Preserving OOXML Writer, VBA Authoring & Session Codec (`70` Rust Files, `44,870` LOC, `55` Unit Tests)

*To be audited & populated in Chunk C2-3 (`docs/design/calc_doc-c2-3-audit.md` + addendum here):*

| Group | Rust Files (`$DNACALC_ROOT/crates/calc-doc/src/`) | Count | LOC | Unit Tests | Planned BloodCell Prefix (`pkg/calc_doc/`) |
|---|---|---:|---:|---:|---|
| Root C2-3 | `vba_write.rs` (236), `session.rs` (1,101, 8 tests), `session_look.rs` (638) | 3 | 1,975 | 8 | `vba_write.blood`, `session.blood`, `session_look.blood` |
| `save/` Core & Parts | `save/mod.rs` (2,114), `author.rs` (2,043), `structural.rs` (2,597, 1), `sheet.rs` (1,805, 1), `review.rs` (1,848, 2), `pivot.rs` (1,901, 1), `styles.rs` (1,440, 6), `view_part.rs` (1,329), `parts.rs` (1,039), `shapes.rs` (1,014), `template_merge.rs` (955), `conditional.rs` (924), `array_metadata.rs` (863, 1), `controls_edit.rs` (833), `tables.rs` (652), `controls.rs` (589), `page_setup.rs` (579, 3), `conditional_bars.rs` (578, 4), `template_styles.rs` (563), `manifest.rs` (521), `panes.rs` (511), `tests.rs` (464, 6), `sheets.rs` (455), `text.rs` *(hoisted to C2-2 `xml_text.blood`)* (439, 3), `filter.rs` (371), `validation.rs` (346), `geometry.rs` (330), `slicers.rs` (330), `book_settings.rs` (310), `document_properties.rs` (291), `vba_argument_help.rs` (283, 1), `outline.rs` (269), `strings.rs` (253), `scenario.rs` (240), `external_links.rs` (238), `reader.rs` *(hoisted to C2-2 `xml_reader.blood`)* (237, 1), `queries.rs` (231), `checkboxes.rs` (211, 3), `relocate.rs` (207), `sparkline.rs` (193), `file_form.rs` (174), `controls_new.rs` (170), `protection.rs` (162), `header_pictures.rs` (152), `deleted_sheets.rs` (127, 1), `theme_part.rs` (126), `merges.rs` (125), `diff.rs` (113), `custom_xml_parts.rs` (58), `tab_color.rs` (37), `chart.rs` (2,905, 5) | 51 | 34,545 | 38 | `save.blood`, `save_*.blood` |
| `save/chart/` | `stored.rs` (1,788, 2), `create.rs` (1,556, 1), `details.rs` (856), `font.rs` (794, 2), `modern.rs` (677), `colour.rs` (578, 4), `looks.rs` (365), `analysis.rs` (350), `filter.rs` (293), `formulas.rs` (281), `cache.rs` (252), `inside.rs` (169), `space.rs` (126), `orders.rs` (98), `points.rs` (89), `copied.rs` (78) | 16 | 8,350 | 9 | `save_chart_*.blood` |
| **C2-3 Subtotal** | **70 Rust source files** | **70** | **44,870** | **55** | Plus `LoadedWorkbook::check_*` save-preflight wiring in `load.blood` & `doc-roundtrip` parity |

### 5.2 Chunk C2-4 — Binary Formats: `.xlsb` (BIFF12) & `.xls` (BIFF2/3/4/5/7/8) (`48` Rust Files, `29,672` LOC, `49` Unit Tests)

*To be audited & populated in Chunk C2-4 (`docs/design/calc_doc-c2-4-audit.md` + addendum here):*

| Group | Rust Files (`$DNACALC_ROOT/crates/calc-doc/src/`) | Count | LOC | Unit Tests | Planned BloodCell Prefix (`pkg/calc_doc/`) |
|---|---|---:|---:|---:|---|
| `xlsb/` | `encode.rs` (2,325, 12), `sheet.rs` (2,152), `formula.rs` (1,365, 1), `write.rs` (1,188, 7), `parts.rs` (1,086), `styles.rs` (878), `workbook.rs` (753), `parameters.rs` (646), `mod.rs` (557), `protection.rs` (442, 3), `commands.rs` (401), `security.rs` (240, 1), `records.rs` (222, 1), `filter.rs` (196) | 14 | 12,451 | 25 | `xlsb.blood`, `xlsb_*.blood` |
| `xlsb/back/` | `sheet.rs` (1,006), `sections.rs` (870), `mod.rs` (594), `workbook.rs` (581), `styles.rs` (519), `moved.rs` (458), `table.rs` (323), `formulas.rs` (311, 1), `filter.rs` (249), `package.rs` (249), `metadata.rs` (167), `comments.rs` (107) | 12 | 5,434 | 1 | `xlsb_back_*.blood` |
| `xls/` | `mod.rs` (1,299), `chart.rs` (1,219), `drawing.rs` (1,158), `pivot_view.rs` (1,089, 4), `features.rs` (1,085), `sheet.rs` (1,007, 1), `styles.rs` (851), `crypto.rs` (570, 2), `rules.rs` (562), `pivot_cache.rs` (533, 8), `workbook.rs` (489), `strings.rs` (402, 5), `raw.rs` (329), `properties.rs` (306, 2), `v5.rs` (212), `external_cache.rs` (190), `codepage.rs` (148, 1), `scenario.rs` (141), `records.rs` (99, 1), `formula.rs` (91), `cfb.rs` (4), `cfb_write.rs` (3) | 22 | 11,787 | 23 | `xls.blood`, `xls_*.blood` + pure-Blood `xls_codepage_{932,936,949,950}.blood` (`102.9` KiB WHATWG decode tables) |
| **C2-4 Subtotal** | **48 Rust source files** | **48** | **29,672** | **49** | Plus `xls_cfb.blood` over `service OvbaBridge` & full 126-row `doc-open` + `doc-roundtrip` parity |

**Grand Total Verification:** `66` (C2-2) + `70` (C2-3) + `48` (C2-4) = **`184 / 184` Rust source files** (`31,326 + 44,870 + 29,672 = 105,868` LOC; `66 + 55 + 49 = 170` unit tests).

---

## 6. Intentional Blood-Native Structural Differences & Future Sync Translation Rules

| Upstream Rust Pattern | BloodCell Equivalent | Future Sync Translation Rule |
|---|---|---|
| `miniz_oxide` + manual `zip/crc32.rs` | `std.compress.deflate.inflate_consumed` (with `WINDOW` + `size_hint = min_u64(raw*2, declared)` via explicit `min_u64` helper) + `deflate_level(..., 6)` + `std.hash.crc32_from` | Never replace `inflate_consumed` with `inflate_raw`/`inflate`; keep exact `consumed == raw.len()` and `deflate_bound` checks. |
| `aes = "=0.8.4"` + `sha2` + `xls::sha1`/`md5` (`libm`) | Pure-Blood `aes.blood` (`@overflow(wrap)`) + `std.crypto.{Sha1, Sha256, Sha384, Sha512, md5, HmacSha512}` | Reuse stack hashers via `.reset()` + `finish_into` in spin loops; zero `libm`. |
| `calcvba-ovba` direct dep in `encryption.rs` | `service calc_ovba_api.OvbaBridge` (`needs { OvbaBridge }`) | Keep `pkg/calc_doc` `caps: []` and 100% FFI-free in BOTH `deps` and `test_deps` (pure tests use `calc_ovba_api.{Null, Mock}` so both `--release` and `--engine vm` pass); bind `provide { calc_vba_bridge.CalcvbaRaw, calc_vba_bridge.Live }` ONLY at binary roots (`tools/parity_driver`) or separate integration test packages outside `pkg/calc_doc`. |
| `Arc<dyn PackageRead>` (`source.rs`) | Value-typed `PackageSource.{Memory, External}` + `service ExternalPackageSource default None` | Production callers use `PackageSource.Memory`; hostile tests & future OS file adapters provide `layer`s for `ExternalPackageSource`. |
| `include_bytes!` + `LazyLock` (`cell_styles`, `table_style`, `pivot_style`, `theme`) | `tools/gen_calc_doc_assets.py` → `pkg/calc_doc/assets_data.blood` (`const` `.rodata`) | If upstream edits any of the 4 assets, re-run `python3 tools/gen_calc_doc_assets.py "$DNACALC_ROOT"` and update SHA-256 table in §2.1. |
| `Arc<dyn FormulaTemplateSource>` + `Arc::as_ptr` (`load/sheet.rs`, `formula_sources.rs`) | Concrete `calc_doc_model.FormulaTemplateSource` (`FormulaTemplatePiece`) + `FormulaBlockId` identity | `load_shift.blood` builds `Vec<FormulaTemplatePiece>` directly; `formula_sources.blood` keys blocks by `FormulaBlockId`. |
| `LoadedWorkbook.answers: Arc<Answers>` (`Mutex<BTreeMap>`) | Non-linear value `LoadedWorkbook` without `Mutex`/`Shared` | Never store linear `std.sync.Shared` in `Package`, `OpenedDocument`, `LoadedWorkbook`, or `LoadedSheet`. |
| Rust `format!("{:?}", enum)` in `c2_doc.rs` | Explicit `rust_debug_*` helpers in `tools/parity_driver/doc_open.blood` | Never pass Blood `@derive(Show)` output into `canonical_workbook_digest` or `open_error_tag`/`load_error_tag` (Blood includes type prefix). |
| Rust `format!("{value}")` / `format!("{value:e}")` (`save/text.rs:107-121`) | `std.text.push_f64_shortest_compact` + explicit `[1e-5, 1e15)` positional vs uppercase `E+`/`E-` scientific conversion (`xml_text.blood`) | Never use `Show for f64` (`push_f64_shortest`, which appends `.0` to integers) in XML `<v>` serialization; explicitly convert positional outputs like `9007199254740992` to `9.007199254740992E+15` when `|v| >= 1e15` or `0 < |v| < 1e-5` and any scientific output to positional when `1e-5 <= |v| < 1e15` (verified by all 3 `save/text.rs` unit tests). |
