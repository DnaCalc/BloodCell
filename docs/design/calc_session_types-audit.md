# `calc_session_types` (`pkg/calc_session_types`) — Pre-Code Complication Audit

- **Status:** Implemented & Verified (Phase C1)
- **Synced Rust Baseline (`$DNACALC_ROOT`, strictly read-only):** `DnaCalc/DnaCalc` @ `a9b172f498785559a47d425cad347145cf8f7a57` (`master`, pinned for Phase C1; never modified)
- **Upstream Rust Crate:** `$DNACALC_ROOT/crates/calc-session-types/` (`10` `.rs` files in `src/`, `1,969` LOC, `7` unit tests, `0` integration tests; external runtime dep `serde = "=1.0.229"`; dev-only `wasm-bindgen`/`wasm-bindgen-test`)
- **BloodCell Base Commit (`BloodCell-wt-c4`):** `68322b5644a58fb1d3e5a0166610d6c1763cb5b9` (zero Track A edits)
- **Blood Toolchain:** `v0.0.30` (`#b47e811c`, store vintage `#0a10e4f8`; verified against `/home/antigravity/.blood/toolchains/v0.0.30/share/skill/{std.sig,pkg.sig}`)
- **BloodCell Deliverable Scoped by This Audit:**
  - **`pkg/calc_session_types/`:** Pure-Blood session wire types, grid coordinates, address formatting/parsing (`SourceRef`), prefix-summed grid metrics (`Sizes`, `GridMetrics`, `TurnedText`), print plan / `&` header-footer parser, and Text-to-Columns (`TextSplit`, `DateOrder`). `caps: []`, `test_caps: []`, zero `ffi`, zero `unsafe`, zero system `libm`.

---

## 1. Zero-FFI Purity, Base Alignment & Exact `package.blood`

### 1.1 Exact `pkg/calc_session_types/package.blood`

```blood
/// Shared workbook session coordinates, addressing, grid metrics, print headers, and text-split types.
/// Pure Blood: zero capabilities, zero FFI, zero unsafe.
Package {
    name: "calc_session_types"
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

Verified purity & DAG invariants:
- **`caps: []` and `test_caps: []`:** Zero host I/O, zero filesystem, zero network, zero env, zero clock/random.
- **Zero `ffi`, zero `unsafe`, zero system `libm`:** All floating-point math (`sin_cos`, `floor`, `ceil`, `round`) uses Blood `std.f64` intrinsics.
- **Acyclic Wave 1 position:** Depends ONLY on existing Track A packages `calc_value` and `calc_syntax` (read-only at `68322b5`); runs in parallel with `pkg/calc_glyphs` and `pkg/calc_skin` S0 seed (`0` forward cross-wave edges).

### 1.2 Verified Base Alignment Against `68322b5` (Zero Track A Edits)

Verified via `git -C "$DNACALC_ROOT" diff --stat df269046..a9b172f4 -- crates/calc-value/src/{address,grid,id,lib}.rs crates/calc-syntax/src/view_id.rs` (`0` diffs):

| Upstream Import | BloodCell `68322b5` Symbol | Status | Notes |
|---|---|---|---|
| `calc_value::{CellKey, GridArea, SheetId}` | `pkg/calc_value/{grid,id}.blood` | **PRESENT** | `SheetId.{slot, generation, from_parts}`, `CellKey.{new, sheet, row, column}`, `GridArea.{new, sheet, first, last, intersection}` |
| `calc_value::{column_letters, parse_address, quoted_sheet}` | `pkg/calc_value/address.blood` | **PRESENT** | Exact matches: `parse_address(str) -> Option<(u32, u32)>`, `column_letters(u32) -> str`, `quoted_sheet(str) -> str` |
| `calc_value::fold_workbook_name` | `pkg/calc_value/name_case.blood` | **PRESENT** | `pub fn fold_workbook_name(text: str) -> str` |
| `calc_syntax::{AnchorId, DocId, InvalidId, NoteId}` | `pkg/calc_syntax/view_id.blood` | **PRESENT** | `from_parts`, `parse`, `to_uuid_str` (canonical lowercase `8-4-4-4-12` UUID, rejects all-zero). Does not implement `std.Json` at `68322b5` → handled cleanly via `json_wire.blood` helpers (no orphan `impl`, zero Track A edits). |

---

## 2. Blood `v0.0.30` `@derive(std.Json)` vs. Rust `serde_json` Wire-Compatibility Matrix

Verified against `/home/antigravity/ref-blood/std/json_derive_tests.blood` and `/home/antigravity/.blood/toolchains/v0.0.30/share/skill/std.sig`:

| Rust Serde Shape in `calc-session-types` | Blood `v0.0.30` `@derive(std.Json)` Behavior | Required BloodCell Implementation | Affected Types in `pkg/calc_session_types` |
|---|---|---|---|
| Plain named-field structs (`{"a":1,"b":"x"}`) | **100% serde-identical** | `@derive(std.Json)` | `Stamp`, `HistoryEntry`, `StyleParts`, `PageBreak`, `PageSettings` (with `std.BTreeMap<str, T>` fields), `PageSetupChange`, `PageSetupState`, `PrintRegion`, `PrintPage`, `PlanBreaks`, `SheetBoundary`, `LimitedKey`, `Selection`, `HeaderRun` |
| `#[serde(transparent)]` newtype structs | **100% serde-identical** via `@std.Json(transparent)` | `@derive(std.Json) @std.Json(transparent)` | `WorkbookId`, `Revision`, `CalcGeneration`, `WatchId`, `EntryId`, `UnitId`, `ViewId` |
| Unit-only & named-field-only enums (incl. `rename_all = "kebab-case"`) | **100% serde-identical** | `@derive(std.Json)` (+ `@std.Json(rename_all: "kebab-case")` on `DateOrder`) | `Direction`, `ChangeKind`, `Origin`, `Reversibility`, `BorderStroke`, `BorderSide`, `FillAcross`, `SubtotalFunction`, `TablePart`, `SelectionCause`, `DateOrder`, `FillHandleChoice` |
| **String-keyed sorted maps (`BTreeMap<String, T>`)** (`PageSettings.{sections, headers}`) | Blood `v0.0.30` implements `std.Json` natively for `std.BTreeMap<str, T>` (`std.sig:1942`) with deterministic lexicographically sorted JSON keys matching Rust `BTreeMap` | Use **`std.BTreeMap<str, T>`** directly inside `@derive(std.Json)` (and omit empty maps via custom `impl std.Json` where Rust uses `skip_serializing_if = "BTreeMap::is_empty"`). | `PageSettings` (`sections: std.BTreeMap<str, std.BTreeMap<str, str>>`, `headers: std.BTreeMap<str, str>`) |
| **Multi-field tuple structs** (`[s, g, r, c]`, `[s, g]`, `[[...],[...]]`) | `@derive(std.Json)` emits object `{"0":...}` instead of JSON array | **Custom `impl std.Json`** emitting/parsing exact JSON array | `Key`, `Sheet`, `Area` |
| **Positional / 1-tuple (newtype) enum variants** (`Foo(T)` → `{"Foo":v}`) | `@derive(std.Json)` wraps as `{"Foo":{"0":v}}` (**DIVERGES from `serde_json`!**) | **Custom `impl std.Json`** emitting `{"Variant": val}` / `{"Variant": [a, b]}` | `NameScope` (`Sheet(Sheet)`), `SourceRef` (tuple variants), `Target` (`Cell(Key)`, `Area(Area)`, `Sheet(Sheet)`, `Name { .. }`, `ViewItem(ViewItemRef)`), `SplitColumn` (`Date(DateOrder)`) |
| **Fixed-size array `[f64; 6]`** (`PrintPlan.margins`) | `[T; N]` has no `std.Json` impl in `v0.0.30` | **`F64x6` wrapper** with JSON-array `impl std.Json` (in `json_wire.blood`) | `PrintPlan` |
| **`Option<char>`** (`TextSplit.Delimited.qualifier`) | `char` has no `std.Json` impl in `v0.0.30` | **Custom `impl std.Json`** encoding single Unicode scalar JSON string (`"..."`) / `null` + `rename_all = "kebab-case"` | `TextSplit` |
| **Foreign types without `std.Json`** (`calc_syntax.{AnchorId, DocId, NoteId}`) | Blood enforces `orphan_impl` (`errors.md:109`) | Keep canonical `calc_syntax.{AnchorId, DocId, NoteId}` field types directly; serialize via `json_wire.blood` helpers (`write_anchor_id`/`read_anchor_id`, `write_doc_id`/`read_doc_id`, `write_note_id`/`read_note_id`) inside custom `impl std.Json` on enclosing local types | `ViewItemRef`, `Bound` (and `Target` via `ViewItemRef`) |

---

## 3. Mandatory Complication Audit — Bucket 1 / Bucket 2 / Bucket 3 (`AGENTS.md` §3)

### 3.1 Bucket 1 — Essential Excel & Wire Invariants (Preserve 100% Intact)

| ID | Mechanism | Authoritative Rust Source Citation | Exact Non-Negotiable BloodCell Behavior |
|---|---|---|---|
| **B1-1** | **Sheet-qualified A1 formatting & missing-sheet fallback** | `crates/calc-session-types/src/address.rs:1-87` | `SheetNames` missing-sheet fallback MUST return `"(no sheet)"`. `local_area` omits `:last` when `area.0 == area.1` (single-cell area). Sheet quoting delegates directly to `calc_value.quoted_sheet` (quotes when empty, spaces/special chars, cell-reference-like names, R1C1-like names, or single quotes doubled `''`). Re-export/delegate `column_letters`, `parse_address`, `quoted_sheet` from `calc_value`. |
| **B1-2** | **Wire coordinate layout & fixpoint merge expansion** | `crates/calc-session-types/src/grid.rs:1-92` | `Key(u32, u32, u32, u32)` = `(slot, generation, row, col)` serialized as `[slot, gen, row, col]`; `Sheet(u32, u32)` as `[slot, gen]`; `Area(Key, Key)` as `[first, last]`. `Area::opposite(anchor)` flips each axis independently across the bounding box. `expand_for_merges(area, merges)` MUST loop to a fixpoint (re-scanning all merges whenever any overlapping merge expands `area`, because an expansion can touch an earlier merge in the slice). |
| **B1-3** | **`SourceRef::parse` & `SourceRef::display` exact grammar & precedence** | `crates/calc-session-types/src/source_address.rs:1-286` | Preserve exact parse precedence: (1) `obj:sheet/name` prefix (URL-like object ref), (2) sheet qualifier split tracking single-quote state (`''` unescaping), (3) trailing `#` spill indicator, (4) comma-separated A1 areas (`$A$1`, whole-row `20:30` → `A20:XFD30`, whole-col `$B:C` → `B1:C1048576`) and R1C1 areas (`R[-1]C[3]`, `R5C`, `R` relative to `active`), (5) `"..."` quoted object names (`""` unescaping), (6) bare `Sheet!` whole-sheet ref, (7) defined names via `AddressBook` (`fold_workbook_name` case-insensitive matching; unqualified checks workbook-scope first, then detects ambiguity across sheets → `AddressError.AmbiguousName`), (8) unqualified table selectors (`#All`, `#Data`, `#Headers`, `#Totals`, single column; `[]:@` inside selector → `RequiresResolution`), (9) fallback `RequiresResolution`. `SourceRef::display` round-trips exact sheet quoting and A1/R1C1 formatting. |
| **B1-4** | **Prefix-summed sparse `Sizes`, display rounding, OOXML `sheet_metrics`, `TurnedText`, & ASCII advance table** | `crates/calc-session-types/src/metrics.rs:1-539` | • `Sizes`: prefix-summed sparse overrides over default band size + `rest_hidden` mode (unnamed bands have size `0.0`); `start(band)`, `band_at(pos)` binary search, `runs` with `gap` coalescing, `visible(band)` scanning forward then backward fallback.<br>• `GridMetrics::scaled(scale)`: non-finite or `<= 0.0` returns unchanged. `scaled_for_display(scale, dpr)`: rounds each band to device pixels **before** computing prefix sums (matching Excel/browser subpixel grid stability).<br>• `sheet_metrics`: exact OOXML formulas `column_px = floor(((256.0 * chars + floor(128.0 / digit)) / 256.0) * digit)`, `row_px = floor(points * 96.0 / 72.0)`, default column width `ceil((base * digit + 5.0) / 8.0) * 8.0`, `header_h = 22.0 + col_outline * 16.0`, `header_w = 64.0 + row_outline * 16.0`.<br>• `TurnedText`: exact 672-case Excel 16.0.20729 rotated/stacked text geometry (`degrees == 255` stacked, `±90`, general angle via `std.f64.sin_cos`).<br>• `normal_label_advance`: exact ASCII advance lookup table (`3..=12` px per codepoint). |
| **B1-5** | **Print limits, PB1 break format, `&` header/footer parser, & even-page index rule** | `crates/calc-session-types/src/print.rs:1-410` | • `MAX_PRINT_PAGES`, `MAX_PRINT_CELLS`, `PrintLimits.{PREVIEW, FILE}`.<br>• `PageSettings.{flag, print_gridlines, number}`.<br>• `PrintPlan.breaks_text`: exact tab-separated PB1 macro format (`-4135` manual / `-4105` auto).<br>• `header_runs`: full Excel `&` escape grammar — `&L`/`&C`/`&R` alignment switches, `&&` literal `&`, `&P` / `&P+N` / `&P-N` (up to 5 digits), `&N`, `&A`, `&F`, `&D`, `&T`, `&B`, `&I`, `&U`, `&E` (double underline), `&S` (strike), `&X` (super), `&Y` (sub), `&"font,style"`, `&Krrggbb` OR `&K` + 2-digit theme slot + signed percent tint (exact slot swap `0↔1, 2↔3` and HSL lightness math), `&1..=409` point size, `&[` silent strip, `&G` picture run, `&Z` path; missing picture error tag MUST contain `"(dc-971p.57)"`.<br>• `page_header`: selects even header/footer by printout position `(page_index + 1) % 2 == 0` (**NOT** printed `&P` page number with `first_page_number` offset!). |
| **B1-6** | **Text-to-Columns (`TextSplit`) & `DateOrder` 2-digit year pivot** | `crates/calc-session-types/src/text_split.rs:1-191` | • `SPLIT_REPLACES = "There's already data here."`.<br>• `TextSplit`, `SplitColumn`, `DateOrder` use `kebab-case` JSON wire names.<br>• `TextSplit.fields`: qualifier recognized **only** at field start, doubled qualifier (`""`) unescapes inside quoted field, `join` coalesces consecutive delimiters, `Fixed` trims each slice.<br>• `TextSplit.lined_up`: column-break inference from aligned whitespace columns.<br>• `DateOrder.read`: accepts 6-digit or 8-digit run-together strings OR `/`, `-`, `.`, ` ` separated tokens; 2-digit year pivot `< 30 → 2000 + y` else `1900 + y`; Gregorian leap-year validation; valid year range `1900..=9999`. |
| **B1-7** | **History, Target & Excel `SUBTOTAL` codes** | `crates/calc-session-types/src/{history.rs:1-206, target.rs:1-123, style_parts.rs:1-12}` | `SubtotalFunction.{ALL, label, word, code}` exact Excel SUBTOTAL codes `1..=11` and exact `"StdDevp"` / `"Varp"` spelling; `#[serde(transparent)]` IDs; exact `StyleParts` 6-flag layout. |

### 3.2 Bucket 2 — Real Invariants, Upgradeable in Blood `v0.0.30`

| ID | Rust Mechanism | Blood `v0.0.30` Native Upgrade | Rationale |
|---|---|---|---|
| **B2-1** | `serde` derive + `#[serde(transparent)]` + `#[serde(rename_all)]` | `@derive(std.Json)` + native `impl std.Json for std.BTreeMap<str, T>` + `json_wire.blood` helpers for tuple structs (`Key`/`Sheet`/`Area`), 1-tuple enum variants (`NameScope`/`SourceRef`/`Target`/`SplitColumn`), `F64x6`, `Option<char>`, and foreign `calc_syntax` IDs | 100% byte-for-byte wire compatibility with Rust `serde_json` (including sorted map keys) without touching Track A `pkg/calc_syntax`. |
| **B2-2** | `trait SheetNames` / `trait AddressBook` with `&dyn` borrows | Clean Blood `pub trait SheetNames` and `pub trait AddressBook` (zero-cost monomorphization, zero lifetime params) | Eliminates `&'a` and `&(impl SheetNames + ?Sized)` ceremony while keeping identical method signatures. |
| **B2-3** | `std::f64` trig/rounding & slice sorting / `BTreeMap` | `std.f64.{sin_cos, floor, ceil, round}`, `std.sort.sort_by_key`, native `std.BTreeMap<str, T>` (`impl std.Json` in `v0.0.30`) | Pure Blood, `caps: []`, zero system `libm`, zero `unsafe`. |

### 3.3 Bucket 3 — Accidental Rust / Borrow-Checker Ceremony

| ID | Rust Ceremony | Source Citation | Proof No Excel Corner Case Depends on It |
|---|---|---|---|
| **B3-1** | `counter!` declarative macro & `From<u64>` boilerplate | `src/history.rs:1-35` | Replaced by explicit `@derive(Copy, Eq, Ord, Hash, Show, std.Json) @std.Json(transparent)` structs (`WorkbookId`, `Revision`, `CalcGeneration`, `WatchId`, `EntryId`, `UnitId`, `ViewId`). Identical JSON representation (`u64`). |
| **B3-2** | Lifetime parameters on `SheetBands<'a>` & `HeaderContext<'a>` | `src/metrics.rs:410`, `src/print.rs:170` | Blood value-typed structs hold `Vec` / slices directly with zero lifetime annotations. |
| **B3-3** | `wasm-bindgen` / `wasm-bindgen-test` dev-deps and `#[cfg_attr]` gates | `Cargo.toml:16-19`, `src/*.rs` | Blood `test "..."` blocks run natively and under `--engine vm` without target-conditional attributes. |
| **B3-4** | `src/lib.rs` module re-export facade | `src/lib.rs:1-23` | Blood flat `namespace calc_session_types` exposes all public symbols directly under `calc_session_types.*` (zero name collisions). |

---

## 4. Pinned Cross-Wave Interface Contract (Wave 1 → Wave 2/3/4)

`pkg/calc_session_types` is built in **Wave 1** (1 single worker, ~1,969 LOC) and consumed by `pkg/calc_skin` (Waves 1–3), `pkg/calc_formula_kernel` (Wave 4A), and `pkg/calc_grid_draw` (Waves 4A–4B).

Pinned exports consumed downstream:
- **Coordinates (`grid.blood`):** `Key(u32, u32, u32, u32)` (with `sheet()`, `row()`, `column()`, `to_cell_key()`, `from_cell_key()`), `Sheet(u32, u32)`, `Direction`, `Area(Key, Key)` (with `opposite()`, `normalized()`, `contains()`), `expand_for_merges()`.
- **Addressing (`address.blood`, `source_address.blood`):** `trait SheetNames { fn sheet_name(s: Self, sheet: Sheet) -> Option<str> }`, `cell<S: SheetNames>`, `area<S: SheetNames>`, `local_area`, `address`, `column_letters`, `parse_address`, `quoted_sheet`, `trait AddressBook`, `Notation`, `AddressError`, `SourceRef.{parse, display}`.
- **History / Targets (`history.blood`, `target.blood`, `style_parts.blood`):** `WorkbookId`, `Revision`, `CalcGeneration`, `WatchId`, `EntryId`, `Stamp`, `ChangeKind`, `Origin`, `Reversibility`, `HistoryEntry`, `UnitId`, `BorderStroke`, `BorderSide`, `FillAcross`, `SubtotalFunction`, `FillHandleChoice`, `ViewId`, `NameScope`, `TablePart`, `SourceRef`, `ViewItemRef`, `SheetBoundary`, `LimitedKey`, `Target`, `Bound`, `Selection`, `SelectionCause`, `StyleParts`.
- **Metrics & Print (`metrics.blood`, `print.blood`):** `Sizes`, `GridMetrics`, `ColumnBand`, `RowBand`, `SheetBands`, `sheet_metrics`, `TurnedText`, `normal_label_advance`, `PrintLimits`, `PageBreak`, `PageSettings`, `PageSetupChange`, `PageSetupState`, `PrintRegion`, `PrintPage`, `PrintPlan`, `PlanBreaks`, `HeaderRun`, `HeaderContext`, `header_runs`, `page_header`.
- **JSON Wire Helpers (`json_wire.blood`):** `F64x6`, `write_anchor_id`/`read_anchor_id`, `write_doc_id`/`read_doc_id`, `write_note_id`/`read_note_id`, `encode_anchor_id`/`decode_anchor_id`, `encode_doc_id`/`decode_doc_id`, `encode_note_id`/`decode_note_id` (reused by `pkg/calc_skin`!; string-keyed sorted maps use Blood `v0.0.30`'s native `impl std.Json for std.BTreeMap<str, T>` directly).

---

## 5. Edition Branding Compliance (`docs/specs/EDITION_BRANDING.md`)

Audited all `10` source files in `crates/calc-session-types/src/`:
- Zero UI chrome, zero palette colors, zero product/edition strings.
- All user-visible strings (`"(no sheet)"`, `"There's already data here."`, `"(dc-971p.57)"`, `"StdDevp"`, `"Varp"`) are Excel/protocol invariants preserved verbatim.

---

## 6. Verification Plan (Phase C1 Exit Gate)

- Port all **`7`** upstream unit tests verbatim (`address`: 1, `metrics`: 2, `print`: 1, `text_split`: 3).
- Add wire-compatibility JSON round-trip tests covering every custom `impl std.Json` type (`Key`, `Sheet`, `Area`, `NameScope`, `SourceRef`, `Target`, `ViewItemRef`, `Bound`, `SplitColumn`, `TextSplit`, `PrintPlan`, `HistoryEntry`) asserting exact `serde_json` wire layout (`[1,2,3,4]`, `{"Sheet":[1,2]}`, `"kebab-case"`, UUID strings).
- Add `SourceRef.parse` / `SourceRef.display` tests covering A1, R1C1, whole-row/col, spill `#`, quoted sheets, defined names, ambiguity error, and table selectors.
- Verify `blood check pkg/calc_session_types --all-errors`, `blood lint pkg/calc_session_types` (`0` errors, `0` warnings), and uncached `BLOOD_NO_VERDICT_CACHE=1` release + VM tests under `flock /tmp/bloodcell-build.lock`.
