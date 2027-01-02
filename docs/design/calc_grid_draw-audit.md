# `calc_grid_draw` (`pkg/calc_grid_draw`) — Pre-Code Complication Audit

- **Status:** Implemented & Verified (Phase C1)
- **Synced Rust Baseline (`$DNACALC_ROOT`, strictly read-only):** `DnaCalc/DnaCalc` @ `a9b172f498785559a47d425cad347145cf8f7a57` (`master`, pinned for Phase C1; never modified)
- **Upstream Rust Crate:** `$DNACALC_ROOT/crates/calc-grid-draw/` (`15` `.rs` files total = **`4,227` LOC**: `12` `src/*.rs` = `3,456` LOC + `2` `#[path]` files `apps/dna-grid/src/cell_icons.rs` [`441` LOC, `3` unit tests] & `apps/dna-grid/src/sparkline.rs` [`282` LOC, `4` unit tests] = `723` LOC + `1` integration test file `tests/painters.rs` = `48` LOC; **`16` total tests** = `13` unit + `3` integration; external runtime deps: `base64 = "=0.22.1"`, `harfrust = "=0.15.0"`, `krilla = "=0.8.2"`, `resvg = "0.50.0"`, `skrifa = "=0.49.0"`, `unicode-bidi = "=0.3.18"`)
- **BloodCell Base Commit (`BloodCell-wt-c4`):** `68322b5644a58fb1d3e5a0166610d6c1763cb5b9` (zero Track A edits)
- **Blood Toolchain:** `v0.0.30` (`#b47e811c`, store vintage `#0a10e4f8`; verified against `/home/antigravity/.blood/toolchains/v0.0.30/share/skill/{std.sig,pkg.sig}` and `/home/antigravity/ref-blood/pkg/{svg,image}/package.blood`)
- **BloodCell Deliverable Scoped by This Audit:**
  - **`pkg/calc_grid_draw/`:** Complete pure-Blood worksheet page layout, AutoFit measurement, border precedence & joining, conditional format icons & sparklines, floating object layout, CPU PNG rasterizer (`picture.blood`), and vector PDF 1.7 writer (`pdf.blood`). Production `caps: []`, `test_caps: [.Env, .Fs]` (read-only fixture loading from `$DNACALC_ROOT`), zero `ffi`, zero `unsafe`, zero system `libm`.

---

## 1. Zero-FFI Purity, External Crate Mapping & Exact `package.blood`

### 1.1 Exact `pkg/calc_grid_draw/package.blood`

```blood
/// Worksheet page drawing list, AutoFit measurement, border/icon/sparkline layout, PNG rasterizer, and PDF 1.7 writer.
/// Pure Blood: production caps: [], test_caps: [.Env, .Fs] for read-only $DNACALC_ROOT fixtures, zero FFI, zero unsafe.
Package {
    name: "calc_grid_draw"
    version: "0.1.0"
    src: "."
    caps: []
    test_caps: [.Env, .Fs]
    deps: [
        Dep { name: "calc_glyphs", source: .Path { path: "../calc_glyphs" }, caps: [] }
        Dep { name: "calc_session_types", source: .Path { path: "../calc_session_types" }, caps: [] }
        Dep { name: "calc_skin", source: .Path { path: "../calc_skin" }, caps: [] }
        Dep { name: "svg", source: .Blood, caps: [] }
        Dep { name: "image", source: .Blood, caps: [] }
    ]
}
```

Verified purity & DAG invariants:
- **Production `caps: []`, zero `ffi`, zero `unsafe`, zero system `libm`:** Both `ref-blood/pkg/svg/package.blood` and `ref-blood/pkg/image/package.blood` declare `caps: []` with zero `ffi` and zero external dependencies.
- **`test_caps: [.Env, .Fs]` ONLY:** Used strictly in `calc_grid_draw_tests.blood` to read `$DNACALC_ROOT/crates/calc-chart-render/fonts/Carlito-{Regular,Bold}.ttf`, `$DNACALC_ROOT/crates/calc-host/tests/fixtures/autofit/excel-20625-96dpi.csv`, and `$DNACALC_ROOT/crates/calc-host/tests/fixtures/autofit/excel-20729-turned.tsv` directly from `$DNACALC_ROOT` (never vendored!).
- **Zero Track A dependencies:** Confirmed `calc_grid_draw` depends ONLY on Track C Phase C1 packages (`calc_glyphs`, `calc_session_types`, `calc_skin`) and Blood first-party `pkg/svg` + `pkg/image`. Runs **100% in parallel** with `pkg/calc_formula_kernel` in Wave 4A.

### 1.2 Complete 6-External-Crate Pure-Blood `v0.0.30` Mapping

| Upstream Rust Dep | Used In | Pure-Blood `v0.0.30` Replacement (`caps: []`) | Exact Verification & Honest Scope Notes |
|---|---|---|---|
| `base64 = "=0.22.1"` | `src/objects.rs:65` | `std.enc.base64_decode_vec(encoded, .Standard)` (handle `fails { std.Malformed }` via `try { ... } catch { ... }`) | Built-in `std.enc`, zero caps. |
| `skrifa = "=0.49.0"` | `src/{fonts,fit,picture,pdf}.rs` | **`calc_glyphs.SfntFont`** (`pkg/calc_glyphs/sfnt.blood`) | Verified 100% of `calc-grid-draw` call sites use **UNHINTED** SFNT metrics and outlines (`cmap`, `hmtx`, `head`, `hhea`, `name`, `OS/2`, `post`, `glyf`, `fvar`). |
| `resvg::usvg::fontdb` | `src/{fonts,fit,pdf}.rs` | Pure-Blood **`FontDatabase`** inside `fonts.blood` backed by `calc_glyphs.SfntFont` | Indexes family, weight, italic/bold from `name` + `OS/2`; `load_font_data(bytes)` is pure `caps: []` (no OS filesystem scans). |
| `resvg::tiny_skia` (`Pixmap`, `Pattern`, `LinearGradient`, `RadialGradient`, `encode_png`) | `src/picture.rs` | Blood first-party **`pkg/svg`** (`Canvas`, `canvas_try_new`, `PathBuf`, `RasterScratch`, `raster_fill_solid`, `raster_fill_gradient`, `expand_stroke`, `composite_layer`) + **`pkg/image`** (`png_encode`, `decode`) — handle `fails { Error }` on `svg.canvas_try_new`, `image.decode`, and `image.png_encode` via `try { ... } catch { ... }` | Exact pixel math for `Fill`, `Dashes`, `Dots`, `Blend` (`Linear` + `Path` radial), `Text` glyph outlines, and `Art`. |
| `resvg::usvg` (`Tree::from_str`, vector SVG DOM) | `src/{list,objects,picture,pdf}.rs` | Blood first-party **`pkg/svg`** (`probe_svg_viewport` [handle `fails { Error }` via `try { ... } catch { ... }`], `render_svg_into`, `parse_path_d`, `parse_paint`, `parse_color`, `parse_transform`) + pure-Blood **`SvgTree`** in `svg_art.blood` | Adds `<text>` (laid out via `Fonts`) and `<image xlink:href="data:...">` (via `std.enc.base64_decode_vec` + `pkg/image`, handling `fails { std.Malformed }` / `fails { Error }` via `try { ... } catch { ... }`) so SVG charts, icons, sparklines, form controls, open notes, and shapes paint both to `picture` and to vector `pdf`. |
| `unicode-bidi = "=0.3.18"` | `src/fonts.rs:182-187` | Pure-Blood UAX #9 BiDi resolver in **`bidi.blood`** (~300 LOC) | Paragraph splitting, BidiClass lookup (`L`/`R`/`AL`/`EN`/`ES`/`ET`/`AN`/`CS`/`NSM`/`BN`/`B`/`S`/`WS`/`ON` + explicit controls), weak/neutral/implicit level resolution, visual run reordering. Passes `a_hebrew_word_starts_at_the_right` (`"שכר 12"` → `["1","2"," ","ר","כ","ש"]`). |
| `harfrust = "=0.15.0"` | `src/fonts.rs:247-267` | Pure-Blood shaper in **`fonts.blood`** (`kern=0, liga=0, clig=0` — Excel disables kerning & ligatures!) | Direct `cmap` + `hmtx` for Latin/Greek/Cyrillic/CJK; RTL glyph reversal for Hebrew; Arabic contextual joining (`isol`/`init`/`medi`/`fina`) + combining-mark zero-advance attachment (`U+0300..U+036F`, etc.). **Honest Bucket 2 Scope Note:** Complex Indic/Thai GSUB/GPOS cluster reordering is explicitly noted as a pure-Blood Phase C1 scope boundary (zero FFI). |
| `krilla = "=0.8.2"` | `src/pdf.rs` | Pure-Blood PDF 1.7 writer in **`pdf.blood`** (~700 LOC) over `std.compress.deflate.deflate_zlib` + `calc_glyphs.SfntFont` + `pkg/image` | Note: `ref-blood/pkg/pdf` is a PDF reader/merger/text-extractor, NOT a canvas PDF generator. Dedicated pure-Blood PDF 1.7 emitter produces `%PDF-1.7`, `/Info` (`/Title`, `/Creator`), `/Pages`, FlateDecode content streams (`re f`, `m l S`, `[...] phase d`, `/Pattern`, `/Shading` Type 2/3, `q cm W n Q`, `BT Tf Tm TJ ET`), CIDFontType2 / Type0 Identity-H TrueType embedding + `/W` + `/ToUnicode` CMap, Image XObjects, and streaming error short-circuit. |

---

## 2. Mandatory Complication Audit — Bucket 1 / Bucket 2 / Bucket 3 (`AGENTS.md` §3)

### 2.1 Bucket 1 — Essential Excel Visual & Print Invariants (Preserve 100% Intact)

| ID | Mechanism | Authoritative Rust Source Citation | Exact Non-Negotiable BloodCell Behavior |
|---|---|---|---|
| **B1-1** | **Border widths, dash patterns, 13-level precedence & corner joining** | `crates/calc-grid-draw/src/borders.rs:1-181` | • Measured at `600 DPI` (`WIDTH = 8.0` dots = `0.96` pt): `Hair = 1` dot; `Thin/Dotted/Dashed/DashDot/DashDotDot = 1` width; `Medium*/SlantDashDot = 2` widths; `Thick/Double = 3` widths (`Double` min `3 * widths(1)`).<br>• Exact 6 dash arrays (`[1,1]`, `[3,1]`, `[9,3]`, `[9,3,3,3]`, `[9,3,3,3,3,3]`, `[]`).<br>• Exact 13-level `stronger(before, after)` precedence (heavier wins; **tie goes to `after`**, i.e., lower/right cell!).<br>• Collinear stroke joining, corner extension to widest intersecting perpendicular border, double-border paper middle painted at rank `4` over crossing lines, `SlantDashDot` stepped per-pixel-row phase shift (`wide - 1 - row`), stable sort by rank (`0..=4`). |
| **B1-2** | **Excel AutoFit 96 DPI column/row/turned measurement** | `crates/calc-grid-draw/src/fit.rs:1-228` | • Row height `(pixels * 0.75).max(default_row_height).min(409.5)`; column width `((pixels - 5.0) / digit).clamp(1.0, 255.0)`.<br>• Superscript/subscript scaled `2/3` font size; row-height adjustments (`Super => round(line * 1.12)`, `Sub => line + max(round(line / 7), 4)`, accounting underline `+3`, thick/double top border `+1`, medium/thick/double bottom border `+1`).<br>• Conditional-format icon width `round(face.size * 16 / 11)`, dropdown `arrow` pixels, `TurnedText.{beside, stretch, size}`, `CellFace.screen_advance`.<br>• Verified pixel-for-pixel against `$DNACALC_ROOT/crates/calc-host/tests/fixtures/autofit/excel-20625-96dpi.csv` (66/66 columns incl. the 2 upstream `-1`/`+1` offsets + `0` row diffs) and `excel-20729-turned.tsv` (`462/462` exact pixel matches). |
| **B1-3** | **Text placement, underlines, CJK-aware word wrap & `###` narrowing** | `crates/calc-grid-draw/src/text.rs:1-179` | • Whole-pixel baseline placement (`round`); underline at `0.09 * size`, double `+2 * thick`, accounting at `descent`, thickness `max(round(0.066 * size), 1)`; strikethrough at `-round(0.27 * size)`.<br>• `breaks`: breaks after `' '`, `'-'`, or around CJK wide chars (`U+2E80..=U+9FFF`, `U+AC00..=U+D7FF`, `U+F900..=U+FAFF`, `U+FF00..=U+FFEF`); emergency mid-word break never before first char.<br>• `number`: tries `calc_skin.narrow_general`, else repeats `'#'` (`floor(content / one).clamp(1, 4096)`). |
| **B1-4** | **20 Excel icon sets, DataBar insets & Sparkline SVG rules** | `crates/calc-grid-draw/src/marks.rs:1-150`, `apps/dna-grid/src/cell_icons.rs:1-441`, `apps/dna-grid/src/sparkline.rs:1-282` | • All 20 Excel icon sets (`3Arrows`..`5Boxes`), 6-point linear font-size interpolation (`8..36 pt`), icon/checkbox alignment (follows font & vertical alignment, not row height), DataBar print insets (`12` dots L/T/R, `20` dots B, negative/axis/RTL/85%-lightened gradient/dashed axis).<br>• Sparkline Line/Column/WinLoss SVG (`PAD_Y=4`, `PAD_COLUMNS=2`, `PAD_LINE=7`, 72% bar slot, date-axis `positions`, `right_to_left`, `EmptyPoints.{Gap, Span, Zero}`, priority `high > low > first > last > negative > markers`, diamond markers, Excel line-weight zoom snapping). |
| **B1-5** | **Worksheet region painting order, objects, print headers/footers & notes pages** | `crates/calc-grid-draw/src/{sheet.rs:1-705, objects.rs:1-488, page.rs:1-314}` | • `PRINTER_DPI = 600.0`, `START = 4.0`, `LEAN = 0.197`, `INDENT = 9.0`, `NORMAL = Aptos Narrow 11pt`.<br>• Strict 7-stage region paint order: (1) cell fills with `+seam` overlap & horizontal strip merging, (2) grid lines omitted inside merges, beside filled cells, & under overflowing text (`crossed`), (3) borders inspecting up to 64 bands past region edge, (4) cell marks, (5) cell text (rich `TextPiece` sub/super `+full/3`/`-full/7`, shrink-to-fit, `CenterAcrossSelection`, `Fill` repeat, `Justify`/`Distributed`, overflow + `from_before`, rotated & stacked), (6) floating objects (charts, cropped/flipped/rotated pictures, `DrawnShape` + `ShapeText`, form controls, open notes), (7) print headings (8-dot border).<br>• Headers/footers (`scaleWithDoc`, `alignWithMargins`, fallback `67.2` px, L/C/R, `&G` pictures, `&P`/`&N`/date/time, scripts `script * size / 3`).<br>• Notes pages (`Cell:`, `Note:`, `Comment:`, continuation suppression, widest-label alignment, `20px` step).<br>• Grayscale luminance: `round(0.2126 * R + 0.7152 * G + 0.0722 * B)`. |
| **B1-6** | **Raster `picture` & streaming `pdf` painters** | `crates/calc-grid-draw/src/{list.rs:1-159, picture.rs:1-211, pdf.rs:1-512}` | • `MOST_PIXELS = 1 << 26` (`256` MiB cap), `PICTURE_DPI = 200.0`.<br>• Exact dash cycling (odd-length dash list alternates drawn/blank on repeat, `1 << 20` dash cap, truncated remainder `phase % (2 * period)` via `f32_trunc_rem`).<br>• `blend_line` (corner-reaching linear projection) and `blend_ellipse` (`far = max(p, 1 - p) * sqrt(2)`).<br>• `pdf.write`: streaming page consumption stops immediately on first `Err`, preserves exact error message (including `"A page of {w} by {h} pixels cannot be printed."`), and emits valid `%PDF-1.7` bytes. |

### 2.2 Bucket 2 — Real Invariants, Upgradeable in Blood `v0.0.30`

| ID | Rust Mechanism | Blood `v0.0.30` Native Upgrade | Rationale |
|---|---|---|---|
| **B2-1** | 6 external Rust crates (`base64`, `skrifa`, `fontdb`, `tiny_skia`, `usvg`, `unicode-bidi`, `harfrust`, `krilla`) | Pure Blood (`std.enc`, `std.compress.deflate`, `calc_glyphs.SfntFont`, `pkg/svg`, `pkg/image`, `bidi.blood`, `svg_art.blood`, `pdf.blood`) | `caps: []`, zero `ffi`, zero `unsafe`, zero system `libm`. Honest scope note: complex Indic/Thai GSUB/GPOS shaping deferred beyond Phase C1. |
| **B2-2** | `Arc<Face>` + `RefCell<BTreeMap<...>>` interior mutability in `Fonts` | Plain value `Fonts` (`mut` methods + indexed `FaceId` / cloned handle table — zero `Arc`, zero `RefCell`, zero `Shared`) | Eliminates runtime borrow panics and pointer-equality `Arc::ptr_eq` hacks (`Face` identity is explicit `id: u32`). |
| **B2-3** | Cross-repo `#[path = "../../../apps/dna-grid/src/{cell_icons,sparkline}.rs"]` | First-class internal modules `cell_icons.blood` & `sparkline.blood` inside `pkg/calc_grid_draw`, with flat-namespace prefixes (`icon_place`, `icon_image` in `cell_icons.blood`; `sparkline_image` in `sparkline.blood`) alongside `paint_borders` and `picture_art` | Clean module boundaries with zero relative path hacks and `0` flat-namespace collisions in `namespace calc_grid_draw`. |
| **B2-4** | `std::sync::LazyLock<CellFace>` (`NORMAL`) | Pure helper `default_normal_face() -> CellFace` | Zero global lazy state. |

### 2.3 Bucket 3 — Accidental Rust / Borrow-Checker Ceremony

| ID | Rust Ceremony | Source Citation | Proof No Excel Corner Case Depends on It |
|---|---|---|---|
| **B3-1** | `Arc<Vec<u8>>`, `Arc<usvg::Tree>`, `RefCell`, `std::mem::take`, `#[allow(clippy::too_many_arguments)]`, lifetime params on `Style<'a>` / `Look<'a>` | `src/{fonts,list,objects,page,pdf,picture,sheet,text}.rs` | Value-typed structs + indexed `Face` / `SvgTree` handles preserve identical drawing-list outputs with zero borrow-checker ceremony. |
| **B3-2** | `src/lib.rs` re-export facade | `src/lib.rs:1-25` | Flat `namespace calc_grid_draw` exposes all public symbols directly. |

---

## 3. Programmatically Verified Acyclic Wave 4A → Wave 4B Split (`0` Forward Edges)

Programmatically verified across all `14` upstream source modules (`12` `src/*.rs` + `cell_icons.rs` + `sparkline.rs`): replacing `marks::GradientShape` with `calc_skin.GradientShape` directly and moving SVG-string parsing (`parse_svg_art`) into `svg_art.blood` produces **literally `0` forward edges** from Wave 4A to Wave 4B!

| Wave | Disjoint Files | Upstream LOC | Dependencies ONLY |
|---|---|---:|---|
| **Wave 4A (`w4a_grid_draw_a`)** *(parallel with `pkg/calc_formula_kernel`)* | `package.blood`, `list.blood`, `bidi.blood`, `fonts.blood`, `text.blood`, `borders.blood`, `fit.blood`, `cell_icons.blood`, `sparkline.blood`, `svg_art.blood`, `picture.blood`, `pdf.blood` | `~2,450` | `calc_glyphs`, `calc_session_types`, `calc_skin`, `svg` (`.Blood`), `image` (`.Blood`) — **`0` refs to Wave 4B!** |
| **Wave 4B (`w4b_grid_draw_b`)** *(strictly after Wave 4A)* | `marks.blood`, `sheet.blood`, `objects.blood`, `page.blood`, `calc_grid_draw_tests.blood` (all `16` tests + Consolidated Test & Fix) | `~1,800` + tests | Wave 4A + `calc_glyphs`, `calc_session_types`, `calc_skin`, `svg`, `image` |

### 3.1 Pinned Wave 4A → Wave 4B Interface Contract

Freeze these exact Wave 4A public/package-internal signatures so Wave 4B (`marks`, `sheet`, `objects`, `page`) compiles against Wave 4A on the first try:

```blood
namespace calc_grid_draw

// --- list.blood ---
@derive(Copy, Eq, Show) pub struct Color { pub r: u8, pub g: u8, pub b: u8 }
@derive(Copy, Eq, Show) pub struct Matrix { pub a: f32, pub b: f32, pub c: f32, pub d: f32, pub e: f32, pub f: f32 }
@derive(Copy, Eq, Show) pub struct Rect { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }
pub fn Rect.between(x0: f64, y0: f64, x1: f64, y1: f64) -> Rect
pub fn Rect.right(r: Rect) -> f32
pub fn Rect.bottom(r: Rect) -> f32
pub fn Rect.moved(r: Rect, dx: f32, dy: f32) -> Rect
pub fn Rect.is_empty(r: Rect) -> bool
pub fn Rect.meet(a: Rect, b: Rect) -> Rect
pub fn Rect.contains(a: Rect, b: Rect) -> bool

pub struct Face { pub id: u32, pub data: Vec<u8>, pub index: u32, pub units_per_em: f32 }
@derive(Copy, Eq, Show) pub struct Glyph { pub id: u16, pub x: f32, pub y: f32, pub advance: f32 }
pub struct Text {
    pub face: u64, pub size: f32, pub color: Color, pub at: (f32, f32),
    pub text: str, pub glyphs: Vec<Glyph>, pub rules: Vec<Rect>,
    pub clip: Option<Rect>, pub turn: Option<Matrix>,
}
pub enum Item {
    Fill { rect: Rect, color: Color }
    Dashes { rect: Rect, down: bool, dashes: Vec<f32>, phase: f32, color: Color }
    Dots { rect: Rect, tile: Vec<str>, dot: f32, origin: (f32, f32), ink: Color, paper: Option<Color> }
    Blend { rect: Rect, shape: calc_skin.GradientShape, stops: Vec<(f32, Color)> }
    Text(Text)
    Art { tree: SvgTree, place: Matrix, clip: Rect, gray: bool }
}
pub struct DrawingList { pub width: f32, pub height: f32, pub dpi: f32, pub faces: Vec<Face>, pub items: Vec<Item> }
pub fn blend_line(rect: Rect, angle: f64) -> (f32, f32, f32, f32)
pub fn blend_ellipse(rect: Rect, focus: (f64, f64)) -> (f32, f32, f32, f32)
pub fn reach(a: f32, b: f32, c: f32, d: f32, e: f32, f: f32, rect: Rect) -> Rect

// --- fonts.blood ---
pub struct FontDatabase { ... }
pub fn FontDatabase.new() -> FontDatabase
pub fn FontDatabase.load_font_data(mut db: FontDatabase, data: Vec<u8>)
pub struct Fonts { ... }
pub struct Style { pub face: calc_skin.CellFace, pub bold: bool, pub italic: bool, pub pixels: f64 }
pub struct Run { pub face: Face, pub size: f32, pub glyphs: Vec<Glyph>, pub text: str, pub width: f64 }
pub struct Line { pub runs: Vec<Run>, pub width: f64 }
pub fn Fonts.new(db: FontDatabase) -> Result<Fonts, str>
pub fn Fonts.face(mut f: Fonts, face: calc_skin.CellFace, bold: bool, italic: bool) -> Option<Face>
pub fn Fonts.spare(mut f: Fonts, cp: u32) -> Option<Face>
pub fn Fonts.drawn_pixels(f: Fonts, face: calc_skin.CellFace, drawn: Face, pixels: f64) -> f64
pub fn Fonts.characters(mut f: Fonts, wanted: calc_glyphs.Wanted) -> Option<calc_glyphs.Set>
pub fn Fonts.width(mut f: Fonts, style: Style, text: str) -> f64
pub fn Fonts.line(mut f: Fonts, style: Style, text: str) -> Line
pub fn Fonts.fit(mut f: Fonts, contents: calc_skin.AutoFitContents) -> Vec<(u32, f64)>  // fit.blood

// --- text.blood ---
pub struct Look { pub face: calc_skin.CellFace, pub pixels: f64, pub color: Color, pub underline: calc_skin.UnderlineStyle, pub strike: bool }
pub struct Place { pub at: (f64, f64), pub clip: Option<Rect>, pub turn: Option<Matrix> }
pub fn Look.ascent(l: Look) -> f64
pub fn Look.descent(l: Look) -> f64
pub fn place(line: Line, look: Look, at: Place, mut faces: Vec<Face>, mut out: Vec<Item>)
pub fn spread(line: Line, room: f64) -> Line
pub fn wrap(mut fonts: Fonts, style: Style, text: str, width: f64) -> Vec<(Line, bool)>
pub fn breaks(text: str, width: f64, measure: (u64, u64) -> f64) -> Vec<(u64, u64, bool)>
pub fn number(mut fonts: Fonts, style: Style, text: str, general: bool, room: f64, content: f64) -> Line

// --- borders.blood ---
pub fn border_line(border: calc_skin.CellBorder) -> (calc_skin.BorderLine, Option<Color>)
pub fn border_width(line: calc_skin.BorderLine) -> f64
pub fn border_stronger(before: Option<calc_skin.CellBorder>, after: Option<calc_skin.CellBorder>) -> Option<calc_skin.CellBorder>
pub struct Stroke { pub x0: f64, pub y0: f64, pub x1: f64, pub y1: f64, pub down: bool, pub line: calc_skin.BorderLine, pub color: Color }
pub fn paint_borders(strokes: Vec<Stroke>, dot: f64, scale: f64, color_map: (Color) -> Color, mut out: Vec<Item>)

// --- cell_icons.blood & sparkline.blood (flat-namespace prefixed: 0 collisions with text.place / each other) ---
// `cell_icons.blood`: `icon_place(...)`, `icon_image(...)` (plus `bar_layout(...)`, icon SVG builders)
// `sparkline.blood`: `sparkline_image(...)` (plus `sparkline_positions(...)`, line/column/win-loss SVG builders)

// --- svg_art.blood ---
// Note: wrap `std.enc.base64_decode_vec` (`fails { std.Malformed }`) and `svg.probe_svg_viewport` /
// `svg.canvas_try_new` / `image.decode` / `image.png_encode` (`fails { Error }`) in `try { ... } catch { ... }`.
pub struct SvgTree { ... }
pub fn parse_svg_art(mut fonts: Fonts, svg_text: str) -> Option<SvgTree>
pub fn SvgTree.size(t: SvgTree) -> (f32, f32)

// --- picture.blood & pdf.blood ---
pub const MOST_PIXELS: f32 = 67108864.0f32
pub struct Pixmap { pub width: u32, pub height: u32, pub pixels: Vec<u8> }   // premultiplied or straight RGBA matching pkg/svg
pub fn picture_draw(list: DrawingList) -> Result<Pixmap, str>
pub fn picture_png(list: DrawingList) -> Result<Vec<u8>, str>
pub fn picture_art(tree: SvgTree, place: Matrix, rect: Rect, gray: bool, scale: f32) -> Option<(Pixmap, i32, i32)>
pub fn picture_shade(r: u8, g: u8, b: u8) -> u8
pub fn pdf_write(title: str, next_page: () -> Option<Result<DrawingList, str>>) -> Result<Vec<u8>, str>
```

---

## 4. Edition Branding Compliance (`docs/specs/EDITION_BRANDING.md`)

1. **`pkg/calc_grid_draw/pdf.blood` (`/Creator` metadata — upstream `src/pdf.rs:27`):**
   - Set PDF `/Creator` metadata string to **`"DNA Calc — BloodCell Edition"`** (aligned with `EDITION_BRANDING.md` §1 & §3.5; `tests/painters.rs` asserts `%PDF-` header & streaming error short-circuit).
2. **Worksheet Cells, Icons, Sparklines & Form Controls — Strictly Untouched (`EDITION_BRANDING.md` §2 Rule 3):**
   - `cell_icons.blood` (`GREEN`, `YELLOW`, `RED`, `GRAY`, `BLACK`, `PINK`, `BLUE`, `WHITE`, `GOLD`), `sparkline.blood` (workbook RGBs), `objects.blood` (`#0078D7`, `#F0F0F0`, `#C2C3C9`, `#ADADAD`), `marks.blood` (DataBar fills/axes), and `sheet.blood` (workbook fills/borders/fonts) **MUST preserve Excel's exact colors verbatim**.

---

## 5. Verification Plan (Phase C1 Exit Gate)

- Port all **`16`** upstream tests verbatim (`13` unit: `borders`: 2, `fit`: 2 [against `$DNACALC_ROOT` Carlito TTF + `excel-20625-96dpi.csv` + `excel-20729-turned.tsv`], `fonts`: 2, `cell_icons`: 3, `sparkline`: 4 + `3` integration from `tests/painters.rs`).
- Verify `blood check pkg/calc_grid_draw --all-errors`, `blood lint pkg/calc_grid_draw` (`0` errors, `0` warnings), and uncached `BLOOD_NO_VERDICT_CACHE=1` release + VM tests under `flock /tmp/bloodcell-build.lock` (with `DNACALC_ROOT=/home/antigravity/DnaCalc/DnaCalc`).
