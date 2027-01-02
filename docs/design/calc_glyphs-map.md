# `calc_glyphs` (`pkg/calc_glyphs`) — Rust ↔ BloodCell Sync Map

- **Status:** Implemented & Verified (Phase C1)
- **Synced Rust Baseline (`$DNACALC_ROOT`, strictly read-only):** `DnaCalc/DnaCalc` @ `a9b172f498785559a47d425cad347145cf8f7a57` (`master`, pinned for Phase C1; never modified)
- **Upstream Rust Crate:** `$DNACALC_ROOT/crates/calc-glyphs/` (`4` `.rs` files in `src/`, `435` LOC, `4` unit tests, `0` integration tests)
- **Blood Toolchain:** `v0.0.30` (`#b47e811c`, store vintage `#0a10e4f8`)
- **Workspace Dependencies:** None (`deps: []`, `caps: []`, `test_caps: []`, zero `ffi`, zero `unsafe`, zero system `libm`)
- **Companion Pre-Code Audit:** [`docs/design/calc_glyphs-audit.md`](calc_glyphs-audit.md)
- **Diff Command for Future Syncs:**
  ```bash
  git -C "$DNACALC_ROOT" log a9b172f498785559a47d425cad347145cf8f7a57..HEAD -- crates/calc-glyphs/
  ```

---

## 1. File-by-File Mapping (`crates/calc-glyphs/` → `pkg/calc_glyphs/`)

| # | Upstream Rust File (`$DNACALC_ROOT/crates/calc-glyphs/`) | LOC | Tests | BloodCell Destination (`pkg/calc_glyphs/`) | Role & Structural Notes |
|---:|---|---:|---:|---|---|
| 1 | `Cargo.toml` | 20 | 0 | `pkg/calc_glyphs/package.blood` | `deps: []`, `caps: []`, `test_caps: []`. Drops `skrifa = "=0.49.0"` (replaced by pure-Blood `sfnt.blood`, **B2-1**) and `wasm-bindgen-test` (**B3-2**). |
| 2 | `src/lib.rs` | 16 | 0 | *(flat `namespace calc_glyphs`)* | Flat namespace exports `Blend`, `Glyph`, `Line`, `Set`, `Wanted`, `draws_alone`, `SfntFont`, `OutlineCmd`, `outline_sample`, `outline_draw` directly (**B3-1**). |
| 3 | `src/blend.rs` | 53 | 1 | `pkg/calc_glyphs/blend.blood` | `Blend` gamma contrast LUT (`raised`/`lowered`) and exact 6-level integer ClearType subpixel mix. |
| 4 | `src/set.rs` | 196 | 2 | `pkg/calc_glyphs/set.blood` | `Glyph` (`trimmed`), `Line`, `Set` (`write`/`read` `dcg1` codec), `Wanted` (`query`/`parse`), `draws_alone` 16-range whitelist. |
| 5 | *(replaces `skrifa = "=0.49.0"`)* | — | — | `pkg/calc_glyphs/sfnt.blood` | Pure-Blood TTC/SFNT parser (`head`, `hhea`, `maxp`, `name`, `OS/2`, `post`, `cmap` 4/12, `hmtx`, `loca`, `glyf` simple+composite, `fvar`) shared by `outline.blood` and `pkg/calc_grid_draw`. |
| 6 | `src/outline.rs` | 170 | 1 | `pkg/calc_glyphs/outline.blood` | `Lines` 16-segment Bézier flattener, `spans` non-zero winding scanline intersection, `outline_sample` 6x horizontal subpixel box filter, `outline_draw` (unhinted `glyf` — see **B2-2**). |
| 7 | Inline `#[cfg(test)]` modules (`blend`, `outline`, `set`) | *(4 tests)* | 4 | `pkg/calc_glyphs/calc_glyphs_tests.blood` | All `4` ported upstream unit tests + synthetic SFNT parser/outline/error tests. |
| | **Total (`src/` `.rs` files)** | **435** | **4** | **`4` production `.blood` files + `1` test file** | **100% module coverage, `0` FFI** |

---

## 2. Symbol-by-Symbol Mapping

| Rust Symbol (`calc_glyphs::*`) | BloodCell Symbol (`calc_glyphs.*`) | Notes & Exact Behavioral Contract |
|---|---|---|
| `Blend::new(u16)`, `Blend::mix(u8, u8, u8) -> u8` | `Blend.new(contrast: u16) -> Blend`, `Blend.mix(b, paper, ink, level) -> u8` | Exact 256-entry `raised`/`lowered` LUTs and `(2 * (paper_r * (6 - l) + ink_r * l) + 6) / 12` formula. |
| `Line { top: i16, thick: u16 }` | `Line { pub top: i16, pub thick: u16 }` | Exact wire layout. |
| `Glyph { left, top, width, height, advance, pixels }` + `Glyph::trimmed` | `Glyph` + `Glyph.trimmed` | Trims all-zero RGB border rows/columns; all-blank returns zero-sized glyph keeping `advance`. |
| `Set { contrast, underline, strike, glyphs }` + `Set::{write, read}` | `Set` + `Set.{write, read, get}` | Exact `dcg1` little-endian binary format, `MOST = 2048` cap, strict EOF/scalar validation. |
| `Wanted { family, size, style, own, characters }` + `Wanted::{query, parse}` | `Wanted` + `Wanted.{query, parse}` | Exact hex-codepoint dot-separated query codec (`MOST = 512`, `TALLEST = 600`, `style < 4`, `family < 64` non-control chars). |
| `draws_alone(char) -> bool` | `draws_alone(cp: u32) -> bool` | Exact 16-range Unicode whitelist. |
| `outline::{Lines, spans, sample, draw}` | `outline_sample`, `outline_draw` (with internal `Lines` / `spans`) | 16-segment Bézier flattening, `total_cmp` non-zero winding spans, 6x staggered RGB subpixel filter. |
| *(upstream `skrifa::FontRef`)* | `SfntFont`, `OutlineCmd` (`sfnt.blood`) | Pure-Blood SFNT parser consumed by both `outline.blood` and `pkg/calc_grid_draw`. |

---

## 3. Complete Upstream Test → BloodCell Test Inventory (`4` Unit Tests)

| # | Rust Test Function | Upstream File | Exact Invariants Verified | BloodCell Target (`calc_glyphs_tests.blood`) |
|---:|---|---|---|---|
| 1 | `dc_bh2hz_text_mixes_with_its_paper_as_in_excels_pictures` | `src/blend.rs` | Bit-exact match against all `5` measured Excel ClearType RGB picture samples across contrast LUT & 6-level mix. | `test "dc-bh2hz text mixes with its paper as in excels pictures"` |
| 2 | `dc_bh2hz_a_stroke_is_smoothed_sideways_only` | `src/outline.rs` | 6x horizontal RGB subpixel smoothing (`outline_sample`) produces fractional R/G/B subpixel edges horizontally with sharp vertical row boundaries, and `outline_draw` rejects invalid font bytes. | `test "dc-bh2hz a stroke is smoothed sideways only"` |
| 3 | `dc_bh2hz_a_set_and_its_question_arrive_as_they_were_sent` | `src/set.rs` | `Set.write`/`Set.read` `dcg1` round-trip (including trim & error cases) and `Wanted.query`/`Wanted.parse` round-trip & bounds validation. | `test "dc-bh2hz a set and its question arrive as they were sent"` |
| 4 | `dc_bh2hz_only_characters_that_stand_alone_are_set_by_themselves` | `src/set.rs` | `draws_alone` accepts standalone Latin/Greek/Cyrillic/digits/CJK and rejects `\t`, `U+00AD`, combining marks, Arabic, Devanagari, Thai, ZWJ, and emoji. | `test "dc-bh2hz only characters that stand alone are set by themselves"` |

---

## 4. Intentional Blood-Native Structural Differences & Future Sync Rules

| Upstream Rust Pattern | BloodCell Equivalent | Future Sync Translation Rule |
|---|---|---|
| `skrifa = "=0.49.0"` + `HintingInstance` | Pure-Blood `sfnt.blood` (unhinted `glyf` outlines + exact `hmtx`/`OS/2`/`post`/`cmap`) | All metric/outline/encoding rules translate 1:1 into `sfnt.blood` and `outline.blood`. Documented Phase C1 pure-Blood scope boundary: TrueType bytecode VM hinting (`fpgm`/`prep`) is omitted (**B2-2**). |
| `#[cfg(feature = "outlines")]` | Unconditional compilation | Zero external deps; no feature flag needed. |
| `BTreeMap<char, Glyph>` | Sorted `Vec<(u32, Glyph)>` | Preserves ascending scalar wire order identically. |
