# `calc_grid_draw` (`pkg/calc_grid_draw`) — Rust ↔ BloodCell Sync Map

- **Status:** Implemented & Verified (Phase C1)
- **Synced Rust Baseline (`$DNACALC_ROOT`, strictly read-only):** `DnaCalc/DnaCalc` @ `a9b172f498785559a47d425cad347145cf8f7a57` (`master`, pinned for Phase C1; never modified)
- **Upstream Rust Crate:** `$DNACALC_ROOT/crates/calc-grid-draw/` (`15` `.rs` files = `4,227` LOC: `12` `src/*.rs` `3,456` LOC + `2` `#[path]` files `apps/dna-grid/src/{cell_icons.rs [441 LOC], sparkline.rs [282 LOC]}` `723` LOC + `1` `tests/painters.rs` `48` LOC; `16` total tests = `13` unit + `3` integration)
- **Blood Toolchain:** `v0.0.30` (`#b47e811c`, store vintage `#0a10e4f8`)
- **Dependencies:** `calc_glyphs`, `calc_session_types`, `calc_skin`, `svg` (`.Blood`), `image` (`.Blood`) (`caps: []`, `test_caps: [.Env, .Fs]`, zero `ffi`, zero `unsafe`, zero system `libm`)
- **Companion Pre-Code Audit:** [`docs/design/calc_grid_draw-audit.md`](calc_grid_draw-audit.md)
- **Diff Command for Future Syncs:**
  ```bash
  git -C "$DNACALC_ROOT" log a9b172f498785559a47d425cad347145cf8f7a57..HEAD -- \
    crates/calc-grid-draw/ \
    apps/dna-grid/src/cell_icons.rs \
    apps/dna-grid/src/sparkline.rs
  ```

---

## 1. File-by-File Mapping (`crates/calc-grid-draw/` + `apps/dna-grid/src/` → `pkg/calc_grid_draw/`)

| # | Upstream Rust File (`$DNACALC_ROOT/`) | LOC | Tests | Wave | BloodCell Destination (`pkg/calc_grid_draw/`) | Role & Structural Notes |
|---:|---|---:|---:|---|---|---|
| 1 | `crates/calc-grid-draw/Cargo.toml` | 29 | 0 | W4A | `package.blood` | `caps: []`, `test_caps: [.Env, .Fs]`; deps `calc_glyphs`, `calc_session_types`, `calc_skin`, `svg` (`.Blood`), `image` (`.Blood`). Drops all 6 external Rust crates (**B2-1**). |
| 2 | `crates/calc-grid-draw/src/lib.rs` | 25 | 0 | W4A | *(flat `namespace calc_grid_draw`)* | Flat namespace exports all public symbols directly (**B3-2**). |
| 3 | `crates/calc-grid-draw/src/list.rs` | 159 | 0 | W4A | `list.blood` | `Color`, `Matrix`, `Rect`, `Face`, `Glyph`, `Text`, `Item`, `DrawingList`, `blend_line`, `blend_ellipse`, `reach` (imports `calc_skin.GradientShape` directly — `0` dep on `marks`). |
| 4 | *(replaces `unicode-bidi = "=0.3.18"`)* | — | — | W4A | `bidi.blood` | Pure-Blood UAX #9 BiDi paragraph/level/visual-run resolver. |
| 5 | `crates/calc-grid-draw/src/fonts.rs` | 304 | 2 | W4A | `fonts.blood` | Pure-Blood `FontDatabase` + `Fonts` (backed by `calc_glyphs.SfntFont`, `bidi.blood`, and pure-Blood shaper with `kern=0, liga=0, clig=0`), `Style`, `Line`, `Run`, `drawn_pixels`, `characters`, `width`, `line`. |
| 6 | `crates/calc-grid-draw/src/text.rs` | 179 | 0 | W4A | `text.blood` | `Look`, `Place`, `place`, `spread`, `wrap`, `breaks`, `number`. |
| 7 | `crates/calc-grid-draw/src/borders.rs` | 181 | 2 | W4A | `borders.blood` | `border_line`, `border_width`, `border_stronger`, `Stroke`, `paint_borders` (600 DPI widths, 6 dash arrays, 13-level precedence, `SlantDashDot` step). |
| 8 | `crates/calc-grid-draw/src/fit.rs` | 228 | 2 | W4A | `fit.blood` | `Fonts.fit` 96 DPI AutoFit measurement for columns, rows, scripts, icons, and turned text. |
| 9 | `apps/dna-grid/src/cell_icons.rs` *(via `#[path]`)* | 441 | 3 | W4A | `cell_icons.blood` | First-class internal module: all 20 Excel icon sets, 6-point size interpolation, icon/checkbox/DataBar geometry; flat-namespace prefixed `icon_place`, `icon_image` (**B2-3**). |
| 10 | `apps/dna-grid/src/sparkline.rs` *(via `#[path]`)* | 282 | 4 | W4A | `sparkline.blood` | First-class internal module: Line/Column/WinLoss SVG generation, date-axis, zoom-snapped line weights; flat-namespace prefixed `sparkline_image` (**B2-3**). |
| 11 | *(replaces `resvg::usvg` DOM)* | — | — | W4A | `svg_art.blood` | Pure-Blood `SvgTree` & `parse_svg_art` over `pkg/svg` (`probe_svg_viewport` `fails { Error }`) + `Fonts` `<text>` + `std.enc.base64_decode_vec` (`fails { std.Malformed }`) / `pkg/image.decode` (`fails { Error }`) handled via `try { ... } catch { ... }`. |
| 12 | `crates/calc-grid-draw/src/picture.rs` | 211 | 0 | W4A | `picture.blood` | `MOST_PIXELS`, `Pixmap`, `picture_draw`, `picture_png`, `picture_art`, `picture_shade` over `pkg/svg` (`canvas_try_new` `fails { Error }`) + `pkg/image` (`png_encode`/`decode` `fails { Error }`) handled via `try { ... } catch { ... }`. |
| 13 | `crates/calc-grid-draw/src/pdf.rs` | 512 | 0 | W4A | `pdf.blood` | Pure-Blood PDF 1.7 writer over `std.compress.deflate.deflate_zlib` + `calc_glyphs.SfntFont` + `pkg/image`; `/Creator` = `"DNA Calc — BloodCell Edition"`. |
| 14 | `crates/calc-grid-draw/src/marks.rs` | 150 | 0 | W4B | `marks.blood` | `Spot`, `paint`, `bar`, `fill`, `tile` (uses Wave 4A `cell_icons`, `sparkline`, `svg_art`). |
| 15 | `crates/calc-grid-draw/src/sheet.rs` | 705 | 0 | W4B | `sheet.blood` | `Region`, 7-stage cell fill/gridline/border/mark/text/overflow/turned-text painting. |
| 16 | `crates/calc-grid-draw/src/objects.rs` | 488 | 0 | W4B | `objects.blood` | Charts, cropped/flipped/rotated pictures, `DrawnShape` + `ShapeText`, form controls, open notes. |
| 17 | `crates/calc-grid-draw/src/page.rs` | 314 | 0 | W4B | `page.blood` | `PRINTER_DPI`, `START`, `Clock`, `Paper`, `page`, print headers/footers, headings, notes pages. |
| 18 | `crates/calc-grid-draw/tests/painters.rs` (48L, 3 tests) + inline `#[cfg(test)]` (13 tests) | 48 (+ inline) | 16 | W4B | `calc_grid_draw_tests.blood` | All `16` upstream tests (`13` unit + `3` integration), reading Carlito TTF & AutoFit CSV/TSV read-only from `$DNACALC_ROOT`. |
| | **Total (`.rs` files)** | **4,227** | **16** | **2 Waves** | **`15` production `.blood` files + `1` test file** | **`0` forward Wave 4A → 4B edges (programmatically proved)** |

---

## 2. Complete Upstream Test → BloodCell Test Inventory (`16` Tests: `13` Unit + `3` Integration)

| # | Rust Test Function | Upstream File | Exact Invariants Verified | BloodCell Target (`calc_grid_draw_tests.blood`) |
|---:|---|---|---|---|
| 1 | `lines_are_as_wide_as_excel_prints_them` | `src/borders.rs` | 600 DPI border widths (`Hair`, `Thin`, `Medium`, `Thick`, `Double`). | `test "borders lines are as wide as excel prints them"` |
| 2 | `dashes_are_as_long_as_excel_prints_them` | `src/borders.rs` | Exact 6 border dash arrays & `SlantDashDot` stepping. | `test "borders dashes are as long as excel prints them"` |
| 3 | `columns_and_rows_are_as_excel_fits_them` | `src/fit.rs` | Pixel-for-pixel match on `$DNACALC_ROOT/.../excel-20625-96dpi.csv` (66 columns incl. the 2 known `-1`/`+1` offsets + `0` row diffs) using Carlito TTF. | `test "fit columns and rows are as excel fits them"` |
| 4 | `turned_text_fits_as_in_excel` | `src/fit.rs` | Pixel-for-pixel match on all `462` data rows of `$DNACALC_ROOT/.../excel-20729-turned.tsv` using Carlito TTF. | `test "fit turned text fits as in excel"` |
| 5 | `a_stand_in_is_as_large_on_a_screen_as_its_digits_ask_for` | `src/fonts.rs` | `drawn_pixels` scales Carlito stand-in to match Excel's Calibri digit width. | `test "fonts stand in is as large on screen as digits ask for"` |
| 6 | `a_hebrew_word_starts_at_the_right` | `src/fonts.rs` | UAX #9 BiDi visual reordering (`"שכר 12"` → `["1","2"," ","ר","כ","ש"]`). | `test "fonts hebrew word starts at the right"` |
| 7 | `every_icon_of_excels_twenty_sets_has_its_own_drawing` | `apps/dna-grid/src/cell_icons.rs` | All 20 Excel conditional-format icon sets produce distinct valid SVG drawings. | `test "cell_icons every icon of excels twenty sets has its own drawing"` |
| 8 | `data_bars_stand_where_excel_draws_them` | `apps/dna-grid/src/cell_icons.rs` | DataBar positive/negative/axis/RTL layout geometry. | `test "cell_icons data bars stand where excel draws them"` |
| 9 | `an_icon_follows_the_font_and_the_vertical_alignment_not_the_row` | `apps/dna-grid/src/cell_icons.rs` | Icon sizing follows font size & vertical alignment rather than row height. | `test "cell_icons icon follows font and vertical alignment not row"` |
| 10 | `dc_zjsg_7__a_line_spans_the_cell_and_a_gap_lifts_the_pen` | `apps/dna-grid/src/sparkline.rs` | Line sparkline coordinates and `EmptyPoints.{Gap, Span, Zero}` path lifting. | `test "dc-zjsg-7 sparkline line spans cell and gap lifts pen"` |
| 11 | `dc_zjsg_7__markers_columns_and_win_loss` | `apps/dna-grid/src/sparkline.rs` | Marker priority colors, Column 72% bar slots, and WinLoss bars. | `test "dc-zjsg-7 sparkline markers columns and win loss"` |
| 12 | `dc_zjsg_7__on_a_date_axis_points_stand_at_their_dates` | `apps/dna-grid/src/sparkline.rs` | Date-axis proportional x positioning and `right_to_left`. | `test "dc-zjsg-7 sparkline date axis points stand at their dates"` |
| 13 | `dw4_dc_zjsg_7__line_weight_snaps_to_excel_pixels_at_each_zoom` | `apps/dna-grid/src/sparkline.rs` | Excel line-weight pixel snapping across zoom levels. | `test "dw4-dc-zjsg-7 sparkline line weight snaps to excel pixels"` |
| 14 | `a_picture_has_the_pixels_of_the_list` | `tests/painters.rs` | `picture_draw` & `picture_png` rasterize `DrawingList` items to exact pixel colors & valid PNG bytes. | `test "painters picture has the pixels of the list"` |
| 15 | `a_blend_runs_from_its_first_colour_to_its_last` | `tests/painters.rs` | Linear and path radial `Item.Blend` gradients interpolate accurately from first stop to last stop. | `test "painters blend runs from first colour to last"` |
| 16 | `a_pdf_stops_at_a_page_that_cannot_be_printed` | `tests/painters.rs` | `pdf_write` emits valid `%PDF-` bytes (with `/Creator (DNA Calc — BloodCell Edition)`) and stops immediately on first unprintable page or iterator `Err`. | `test "painters pdf stops at page that cannot be printed"` |

---

## 3. Intentional Blood-Native Structural Differences & Future Sync Rules

| Upstream Rust Pattern | BloodCell Equivalent | Future Sync Translation Rule |
|---|---|---|
| `#[path = "../../../apps/dna-grid/src/{cell_icons,sparkline}.rs"]` | `cell_icons.blood` (`icon_place`, `icon_image`) & `sparkline.blood` (`sparkline_image`) | Include `apps/dna-grid/src/{cell_icons,sparkline}.rs` in `git log` sync diffs (see header command); keep flat-namespace prefixes (`icon_*`, `sparkline_*`, `paint_borders`, `picture_art`) to guarantee `0` collisions in `namespace calc_grid_draw`. |
| `base64`, `skrifa`, `fontdb`, `tiny_skia`, `usvg`, `unicode-bidi`, `harfrust`, `krilla` | Pure Blood: `std.enc`, `calc_glyphs.SfntFont`, `FontDatabase`, `pkg/svg`, `pkg/image`, `bidi.blood`, `svg_art.blood`, `pdf.blood` | All drawing-list rules (`borders`, `fit`, `text`, `marks`, `sheet`, `objects`, `page`) translate 1:1; handle `fails { std.Malformed }` on `std.enc.base64_decode_vec` and `fails { Error }` on `svg.canvas_try_new`/`svg.probe_svg_viewport`/`image.decode`/`image.png_encode` via `try { ... } catch { ... }`. Honest scope boundary: complex Indic/Thai GSUB/GPOS shaping deferred beyond Phase C1. |
| `Arc<Face>` + `RefCell` cache in `Fonts` | Value-typed `Fonts` with explicit `Face.id: u32` (`mut` methods) | Zero `Arc`/`RefCell`; face deduplication keys on `Face.id`. |
| `pdf.rs:27` `.creator("DNA Calc")` | `/Creator` set to `"DNA Calc — BloodCell Edition"` | Per `docs/specs/EDITION_BRANDING.md` §1 & §3.5; never touch worksheet/icon/sparkline/control colors (§2 Rule 3). |
| `include_bytes!`/`include_str!` on Carlito & AutoFit fixtures | Runtime read from `$DNACALC_ROOT` via `test_caps: [.Env, .Fs]` | Never vendor fixtures into BloodCell; upstream fixture updates take effect immediately on next test run. |
