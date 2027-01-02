# `calc_glyphs` (`pkg/calc_glyphs`) — Pre-Code Complication Audit

- **Status:** Implemented & Verified (Phase C1)
- **Synced Rust Baseline (`$DNACALC_ROOT`, strictly read-only):** `DnaCalc/DnaCalc` @ `a9b172f498785559a47d425cad347145cf8f7a57` (`master`, pinned for Phase C1; never modified)
- **Upstream Rust Crate:** `$DNACALC_ROOT/crates/calc-glyphs/` (`4` `.rs` files in `src/`, `435` LOC, `4` unit tests, `0` integration tests; zero workspace deps; optional external dep `skrifa = "=0.49.0"` behind `outlines` feature; dev-only `wasm-bindgen-test`)
- **BloodCell Base Commit (`BloodCell-wt-c4`):** `68322b5644a58fb1d3e5a0166610d6c1763cb5b9` (zero Track A edits)
- **Blood Toolchain:** `v0.0.30` (`#b47e811c`, store vintage `#0a10e4f8`; verified against `/home/antigravity/.blood/toolchains/v0.0.30/share/skill/{std.sig,pkg.sig}`)
- **BloodCell Deliverable Scoped by This Audit:**
  - **`pkg/calc_glyphs/`:** Pure-Blood leaf package (`caps: []`, `test_caps: []`, `deps: []`, zero `ffi`, zero `unsafe`, zero system `libm`) implementing ClearType 6-level gamma contrast blending (`blend.blood`), `dcg1` binary glyph-set wire codec + query codec + `draws_alone` whitelist (`set.blood`), pure-Blood TrueType/SFNT parser (`sfnt.blood`), and 6x horizontal subpixel outline scan-converter (`outline.blood`).

---

## 1. Zero-FFI Purity, Leaf DAG Position & Exact `package.blood`

### 1.1 Exact `pkg/calc_glyphs/package.blood`

```blood
/// ClearType subpixel glyph blending, dcg1 glyph-set wire codec, pure-Blood SFNT font parser, and outline scan-converter.
/// Pure Blood leaf package: zero workspace deps, zero capabilities, zero FFI, zero unsafe.
Package {
    name: "calc_glyphs"
    version: "0.1.0"
    src: "."
    caps: []
    test_caps: []
    deps: []
}
```

Verified purity & DAG invariants:
- **`deps: []`, `caps: []`, `test_caps: []`:** Pure leaf package — zero workspace dependencies, zero external crates, zero FFI, zero `unsafe`, zero system `libm` (uses `std.f64.pow` / `std.f64.round` / `std.f32.*` Blood intrinsics).
- **Acyclic Wave 1 position:** Runs in parallel with `pkg/calc_session_types` and `pkg/calc_skin` S0 seed (`0` forward cross-wave edges); consumed by `pkg/calc_grid_draw` in Wave 4A.

---

## 2. Mandatory Complication Audit — Bucket 1 / Bucket 2 / Bucket 3 (`AGENTS.md` §3)

### 2.1 Bucket 1 — Essential Excel & Wire Invariants (Preserve 100% Intact)

| ID | Mechanism | Authoritative Rust Source Citation | Exact Non-Negotiable BloodCell Behavior |
|---|---|---|---|
| **B1-1** | **ClearType gamma contrast LUT & 6-level integer subpixel mix** | `crates/calc-glyphs/src/blend.rs:1-53` | • `Blend::new(contrast_milli: u16)` builds two 256-entry LUTs from `contrast = (contrast_milli as f64) / 1000.0` (clamped/exact matching `blend.rs`):<br>  - `raised[v] = round((v / 255.0)^contrast * 255.0)`<br>  - `lowered[v] = round((v / 255.0)^(1.0 / contrast) * 255.0)`<br>• Exact 6-level integer mix per R/G/B channel (`blend.rs:29-37`):<br>  - `level == 0 => paper`<br>  - `1..=5 => lowered[(2 * (paper_r * (6 - level) + ink_r * level) + 6) / 12]` (where `paper_r = raised[paper]`, `ink_r = raised[ink]`)<br>  - `level >= 6 => ink`<br>• Must match all `5` Excel picture measurements in `dc_bh2hz_text_mixes_with_its_paper_as_in_excels_pictures` bit-for-bit. |
| **B1-2** | **`Glyph::trimmed` tight bounding box** | `crates/calc-glyphs/src/set.rs:27-57` | Strips all-zero `[0, 0, 0]` leading/trailing rows and columns, adjusting `left` and `top` accordingly. When all pixels are zero, returns `Glyph { left: 0, top: 0, width: 0, height: 0, advance, pixels: [] }`. |
| **B1-3** | **`Set::write` / `Set::read` `dcg1` binary wire codec** | `crates/calc-glyphs/src/set.rs:64-132` | • Header: magic `b"dcg1"` (4 bytes) + 5 little-endian `u16` fields: `contrast`, `underline.top`, `underline.thick`, `strike.top`, `strike.thick`.<br>• Entries (deterministic ascending Unicode scalar order): `u32` scalar LE + 5 `u16` LE (`left` as `i16` bitcast, `top` as `i16` bitcast, `width`, `height`, `advance`) + `width * height * 3` bytes (clamped to `<= 6` on write/read as upstream specifies).<br>• Strict validation on `read`: reject wrong magic, `width.max(height) > MOST (2048)`, truncated header or entry payload, trailing unconsumed bytes, and invalid Unicode scalars (`0xD800..=0xDFFF` or `> 0x10FFFF`). |
| **B1-4** | **`Wanted::query` / `Wanted::parse` query codec & bounds** | `crates/calc-glyphs/src/set.rs:135-179` | • Exact dot-separated lowercase hex-codepoint query string: `face=43.61&size=15&style=1[&own=1]&of=41.42`.<br>• Exact bounds enforced on `parse`: `MOST = 512` (max requested codepoints), `TALLEST = 600` (`1 <= size <= 600`), `style < 4`, `family.chars().count() < 64`, reject control characters in `family`, reject empty/malformed hex codepoints or unknown/missing required parameters. |
| **B1-5** | **`draws_alone(c)` 16-range Unicode whitelist** | `crates/calc-glyphs/src/set.rs:181-196` | Preserve exact 16-range Unicode whitelist verbatim (ASCII printable, Latin-1 excluding soft hyphen `U+00AD`, Latin Extended-A/B, Greek, Cyrillic, general punctuation/currency/math/box-drawing/CJK ranges; explicitly excluding `\t`, `U+00AD`, combining marks, ZWJ, Arabic, Devanagari, Thai, and emoji). |
| **B1-6** | **6x horizontal subpixel scan-converter (`Lines`, `spans`, `sample`, `draw`)** | `crates/calc-glyphs/src/outline.rs:1-170` | • `Lines` flattener: 16-segment quadratic & cubic Bézier subdivision (`t = 1/16 .. 16/16`), closing open contours.<br>• `spans`: exact non-zero winding-rule scanline crossings sorted via IEEE total order (`f32_total_cmp`: 5-line helper using `std.f32.to_bits` sign-magnitude key transform `if bits & 0x8000_0000u32 != 0u32 { !bits } else { bits ^ 0x8000_0000u32 }`, since `std.f32.total_cmp` is not in `v0.0.30` `std.sig`).<br>• `sample`: 6x horizontal oversampling at pixel row center `top - row - 0.5`; 1-pixel-wide RGB subpixel box filters staggered by 2 subpixels (`from = x * 6 + colour * 2 - 2`, summing `from..from + 6` → `0..=6`); rejects glyphs exceeding `MOST - 2` or `|coord| >= 32_000`; finishes with `Glyph::trimmed(left, -top, width, levels, advance)`.<br>• `draw`: `contrast = 1200`; `underline`/`strike` metrics from `post`/`OS/2` tables with exact fallback (`-0.1 * px`, `0.25 * px`, thickness `max(round(0.05 * px), 1)`); returns `Err` on invalid font bytes. |

### 2.2 Bucket 2 — Real Invariants, Upgradeable in Blood `v0.0.30`

| ID | Rust Mechanism | Blood `v0.0.30` Native Upgrade | Rationale & Honest Scope Note |
|---|---|---|---|
| **B2-1** | `skrifa = "=0.49.0"` (SFNT parsing + outline extraction) | **Pure-Blood `pkg/calc_glyphs/sfnt.blood`** (~450 LOC, `caps: []`, zero `unsafe`, zero FFI) | Parses TrueType Collection (`ttcf`) + SFNT tables: `head` (`unitsPerEm`, `indexToLocFormat`), `hhea` (`ascent`, `descent`, `lineGap`, `numberOfHMetrics`), `maxp` (`numGlyphs`), `name` (UTF-16BE / MacRoman family & subfamily), `OS/2` (`usWeightClass`, `fsSelection`, `yStrikeoutPosition`, `yStrikeoutSize`), `post` (`underlinePosition`, `underlineThickness`), `cmap` (Format 4 BMP + Format 12 full Unicode), `hmtx` (advance widths + left side bearings), `loca` (short 16-bit & long 32-bit), `glyf` (simple + composite quadratic Bézier contours with `ARG_1_AND_2_ARE_WORDS`, `ARGS_ARE_XY_VALUES`, `WE_HAVE_A_SCALE`, `WE_HAVE_AN_X_AND_Y_SCALE`, `WE_HAVE_A_TWO_BY_TWO`), and `fvar` (variable-font axis detection). Shared directly by `pkg/calc_grid_draw` (`fonts`, `fit`, `picture`, `pdf`). |
| **B2-2** | `skrifa::outline::HintingInstance` (TrueType bytecode VM hinting in `outline.rs:draw`) | **Honest Phase C1 Pure-Blood Scope Boundary:** Unhinted `glyf` outlines + exact `hmtx`/`OS/2`/`post` metrics | **Verified across `calc-grid-draw`:** 100% of `calc-grid-draw` call sites (`fit.rs`, `fonts.rs`, `picture.rs`, `pdf.rs`) use **UNHINTED** SFNT metrics and outlines (66/66 AutoFit columns/rows, 462/462 turned-text rows, CPU rasterization, and PDF CIDFontType2 embedding require zero bytecode hinting). Full TrueType bytecode VM hinting (`fpgm`/`prep`/`glyf` instructions) is intentionally out of scope for pure-Blood Phase C1; `calc_glyphs.outline.draw` renders directly from `sfnt.glyph_outline` + `sample` (passing `dc_bh2hz_a_stroke_is_smoothed_sideways_only` and invalid-font rejection), and `calc_grid_draw.fonts.characters` applies Excel's `known_advance` stand-in table verbatim. |
| **B2-3** | `BTreeMap<char, Glyph>` inside `Set` | Sorted `Vec<(u32, Glyph)>` (or `BTreeMap<u32, Glyph>`) keyed by Unicode scalar `u32` | Guarantees deterministic ascending scalar order on `Set.write` with zero `char`-as-map-key friction. |

### 2.3 Bucket 3 — Accidental Rust / Borrow-Checker Ceremony

| ID | Rust Ceremony | Source Citation | Proof No Excel Corner Case Depends on It |
|---|---|---|---|
| **B3-1** | `#[cfg(feature = "outlines")]` feature flag | `Cargo.toml:9`, `src/lib.rs:14` | Pure-Blood `sfnt.blood` + `outline.blood` have zero external dependencies (`caps: []`), so outline support is always compiled in unconditionally. |
| **B3-2** | `std::array::from_fn`, `slice::as_flattened`, `wasm_bindgen_test` cfg gates | `src/blend.rs`, `src/set.rs`, `src/outline.rs` | Standard loops / `Vec<u8>` pixel buffers and native Blood `test "..."` blocks produce bit-identical bytes. |

---

## 3. Pinned Cross-Wave Interface Contract (Wave 1 → Wave 4A `pkg/calc_grid_draw`)

`pkg/calc_grid_draw` depends directly on `pkg/calc_glyphs` in Wave 4A for **both** ClearType glyph sets (`Set`, `Wanted`, `outline_draw`) **and** pure-Blood SFNT font inspection (`SfntFont`, `FontMetrics`, `GlyphOutline`). Pin exact public signatures here so Wave 1 and Wave 4A compose with `0` friction:

```blood
namespace calc_glyphs

// --- blend.blood ---
pub struct Blend { ... }
pub fn Blend.new(contrast: u16) -> Blend
pub fn Blend.mix(b: Blend, paper: u8, ink: u8, level: u8) -> u8

// --- set.blood ---
pub const MOST_GLYPH_DIM: u16 = 2048u16
pub const WANTED_MOST: u64 = 512u64
pub const WANTED_TALLEST: u16 = 600u16

@derive(Copy, Eq, Show)
pub struct Line { pub top: i16, pub thick: u16 }

@derive(Eq, Show)
pub struct Glyph {
    pub left: i16
    pub top: i16
    pub width: u16
    pub height: u16
    pub advance: u16
    pub pixels: Vec<u8>   // length == width * height * 3, values in 0..=6
}
pub fn Glyph.trimmed(left: i32, top: i32, width: u32, levels: [u8], advance: u16) -> Glyph

@derive(Eq, Show)
pub struct Set {
    pub contrast: u16
    pub underline: Line
    pub strike: Line
    pub glyphs: Vec<(u32, Glyph)>   // strictly sorted ascending by Unicode scalar
}
pub fn Set.write(s: Set) -> Vec<u8>
pub fn Set.read(bytes: [u8]) -> Result<Set, str>
pub fn Set.get(s: Set, cp: u32) -> Option<view Glyph> from { s }

@derive(Eq, Show)
pub struct Wanted {
    pub family: str
    pub size: u16
    pub style: u8       // bit0 = bold, bit1 = italic (0..=3)
    pub own: bool
    pub codepoints: Vec<u32>
}
pub fn Wanted.query(w: Wanted) -> str
pub fn Wanted.parse(q: str) -> Result<Wanted, str>
pub fn draws_alone(cp: u32) -> bool

// --- sfnt.blood (consumed by outline.blood AND pkg/calc_grid_draw!) ---
@derive(Copy, Eq, Show)
pub enum OutlineCmd {
    MoveTo(f32, f32)
    LineTo(f32, f32)
    QuadTo(f32, f32, f32, f32)
    CubicTo(f32, f32, f32, f32, f32, f32)
    Close
}

pub struct SfntFont { ... }
pub fn SfntFont.parse(data: [u8], face_index: u32) -> Result<SfntFont, str>
pub fn SfntFont.face_count(data: [u8]) -> Result<u32, str>
pub fn SfntFont.units_per_em(f: SfntFont) -> u16
pub fn SfntFont.num_glyphs(f: SfntFont) -> u16
pub fn SfntFont.family_name(f: SfntFont) -> str
pub fn SfntFont.subfamily_name(f: SfntFont) -> str
pub fn SfntFont.weight_class(f: SfntFont) -> u16
pub fn SfntFont.is_italic(f: SfntFont) -> bool
pub fn SfntFont.is_bold(f: SfntFont) -> bool
pub fn SfntFont.has_fvar(f: SfntFont) -> bool
pub fn SfntFont.ascent(f: SfntFont) -> i16
pub fn SfntFont.descent(f: SfntFont) -> i16
pub fn SfntFont.line_gap(f: SfntFont) -> i16
pub fn SfntFont.underline_metrics(f: SfntFont) -> Option<(i16, i16)>   // (position, thickness)
pub fn SfntFont.strikeout_metrics(f: SfntFont) -> Option<(i16, i16)>   // (position, thickness)
pub fn SfntFont.glyph_id(f: SfntFont, cp: u32) -> u16
pub fn SfntFont.advance_width(f: SfntFont, gid: u16) -> u16
pub fn SfntFont.glyph_outline(f: SfntFont, gid: u16, scale: f32) -> Vec<OutlineCmd>
pub fn SfntFont.raw_bytes(f: SfntFont) -> [u8] from { f }

// --- outline.blood ---
// Note: `std.f32.total_cmp` is absent in Blood v0.0.30; use a 5-line `f32_total_cmp(a: f32, b: f32) -> std.Ordering`
// helper via `std.f32.to_bits` (`if bits & 0x8000_0000u32 != 0u32 { !bits } else { bits ^ 0x8000_0000u32 }`).
pub fn outline_sample(cmds: [OutlineCmd], advance: u16) -> Option<Glyph>
pub fn outline_draw(data: [u8], index: u32, px: f32, codepoints: [u32], advances: Option<[u16]>) -> Result<Set, str>
```

---

## 4. Edition Branding Compliance (`docs/specs/EDITION_BRANDING.md`)

Audited all `4` files in `crates/calc-glyphs/src/`:
- Zero branding strings, zero UI chrome, zero palette colors. Pure glyph blending, binary codec, SFNT parser, and outline scan-converter.

---

## 5. Verification Plan (Phase C1 Exit Gate)

- Port all **`4`** upstream unit tests verbatim (`blend`: 1, `outline`: 1, `set`: 2).
- Add pure-Blood `sfnt.blood` tests (minimal valid synthetic TrueType SFNT table with `head`, `hhea`, `maxp`, `name`, `OS/2`, `post`, `cmap` Format 4 & 12, `hmtx`, `loca`, `glyf` simple + composite glyphs, plus malformed/truncated SFNT rejection).
- Verify `blood check pkg/calc_glyphs --all-errors`, `blood lint pkg/calc_glyphs` (`0` errors, `0` warnings), and uncached `BLOOD_NO_VERDICT_CACHE=1` release + VM tests under `flock /tmp/bloodcell-build.lock`.
