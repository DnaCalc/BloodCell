# `calc_skin` (`pkg/calc_skin`) — Pre-Code Complication Audit

- **Status:** Implemented & Verified (Phase C1)
- **Synced Rust Baseline (`$DNACALC_ROOT`, strictly read-only):** `DnaCalc/DnaCalc` @ `a9b172f498785559a47d425cad347145cf8f7a57` (`master`, pinned for Phase C1; never modified)
- **Upstream Rust Crate:** `$DNACALC_ROOT/crates/calc-skin/` (`40` `.rs` files: `38` `src/*.rs` = `16,361` LOC + `2` `tests/*.rs` = `123` LOC = **`16,484` `.rs` LOC**; plus `2` embedded `data/` files = `3,895` LOC: `data/contract-baseline.json` `3,363` lines & `data/handbook-index.tsv` `532` lines; **`62` total tests** = `57` unit + `5` integration, annotated with `#[cfg_attr(not(target_arch = "wasm32"), test)]`; external runtime deps `serde = "=1.0.229"`, `serde_json = "1"`; dev-only `wasm-bindgen`/`wasm-bindgen-test`)
- **BloodCell Base Commit (`BloodCell-wt-c4`):** `68322b5644a58fb1d3e5a0166610d6c1763cb5b9` (zero Track A edits)
- **Blood Toolchain:** `v0.0.30` (`#b47e811c`, store vintage `#0a10e4f8`; verified against `/home/antigravity/.blood/toolchains/v0.0.30/share/skill/{std.sig,pkg.sig}` and `/home/antigravity/ref-blood/std/json_derive_tests.blood`)
- **BloodCell Deliverable Scoped by This Audit:**
  - **`pkg/calc_skin/`:** Complete pure-Blood skin wire contract, workbook protocol, query/reply/event/tile framing, SVG shape & form-control geometry, IEEE-754 microscope, clipboard codecs, typeface metrics, contract negotiation (`1.124`), embedded handbook index & baseline, and additive BloodCell Edition branding (`edition.blood`). `caps: []`, `test_caps: []`, zero `ffi`, zero `unsafe`, zero system `libm`.

---

## 1. Zero-FFI Purity, Acyclic `68322b5` Base Alignment & Flat-Namespace Resolution

### 1.1 Exact `pkg/calc_skin/package.blood`

```blood
/// DNA Calc front-end/host wire contract, workbook protocol, visual geometry, clipboard, and BloodCell Edition tokens.
/// Pure Blood: zero capabilities, zero FFI, zero unsafe.
Package {
    name: "calc_skin"
    version: "0.1.0"
    src: "."
    caps: []
    test_caps: []
    deps: [
        Dep { name: "calc_value", source: .Path { path: "../calc_value" }, caps: [] }
        Dep { name: "calc_syntax", source: .Path { path: "../calc_syntax" }, caps: [] }
        Dep { name: "calc_fml", source: .Path { path: "../calc_fml" }, caps: [] }
        Dep { name: "calc_session_types", source: .Path { path: "../calc_session_types" }, caps: [] }
    ]
}
```

### 1.2 Acyclic `calc_fml` Dependency & Zero Track A Edits (`MacroSecurity` / `MacroPolicy`)

Verified directly against `BloodCell-wt-c4` @ `68322b5` and `git -C "$DNACALC_ROOT" diff --stat df269046..a9b172f4 -- crates/calc-macro-security`:
- Upstream `crates/calc-macro-security/src/lib.rs` has **0 diffs** between `df269046` and `a9b172f4`.
- At `68322b5`, BloodCell already implements `MacroPolicy`, `MacroSecurity`, `VbaPolicy`, `Pin`, `FileOrigin`, and `MacroBlock` verbatim inside `pkg/calc_fml/macro_security.blood`.
- **Single Canonical Type Guarantee:** Rather than duplicating `MacroSecurity`/`MacroPolicy` in a separate crate (which would cause nominal type mismatches in downstream `pkg/calc_formula_kernel` and `pkg/calc_host` that import both `calc_fml` and `calc_skin`), `pkg/calc_skin` depends directly on `pkg/calc_fml`.
- **Verified Strictly Acyclic:** `calc_fml` depends only on `calc_value`/`calc_syntax`/`calc_func`; `calc_skin` depends on `calc_value`/`calc_syntax`/`calc_fml`/`calc_session_types`; `calc_formula_kernel` depends on `calc_fml`/`calc_func`/`calc_skin`. Zero cycles, zero Track A edits.
- **Honest Bucket 2 Scope Note (`MacroPolicy` private `held` field at `68322b5`):** In `pkg/calc_fml/macro_security.blood`, `MacroPolicy`'s 4 fields (`level`, `pinned`, `own`, `held`) are private; public accessors (`default_level()`, `pinned()`, `own()`, `held()`) and constructors (`stored()`, `pinned_for_serve()`, `resolve()`, `for_file()`) reconstruct every reachable `MacroPolicy` state cleanly. Because `p.held()` returns `false` whenever `own` or `pinned` is `.Some(_)`, a raw JSON round-trip of the unnormalized combination `{"level":"Off","pinned":null,"own":"Guarded","held":true}` normalizes `held` to `false` (100% behaviorally identical on `level()`, `held()`, `runs_on_open()`, `summary()`, and `trust_source()`). Track A may optionally expose a raw `is_held_flag()` or `impl std.Json` on `MacroPolicy` post-merge if raw unnormalized field round-tripping is ever needed.

### 1.3 Exact 3 Flat-Namespace Symbol Collisions Inside `pkg/calc_skin`

Consistent with all 13 existing BloodCell packages, `pkg/calc_skin` uses flat `namespace calc_skin`. Exhaustive scan of all `38` upstream `src/*.rs` files identified **0** collisions with `calc_session_types` (separate package: `calc_session_types.PageSettings` vs `calc_skin.PageSettings`) and **exactly 3** intra-package collisions between `src/query.rs` and root modules:

| # | Upstream Rust Collision | BloodCell `namespace calc_skin` Resolution | Preserved JSON Wire Format |
|---:|---|---|---|
| 1 | `formula::CalcMode` (`Auto \| OnEnter`) vs `query::CalcMode` (`Automatic \| AutomaticExceptTables \| Manual`) | `CalcMode` (in `formula.blood`) vs **`QueryCalcMode`** (in `query.blood`) | Identical serde variant strings (`"Auto"`, `"Automatic"`, etc.) |
| 2 | `workbook::Placement` (answer struct) vs `query::Placement` (query struct `{ of: SourceRef }`) | `Placement` (in `workbook_core.blood`) vs **`PlacementQuery`** (in `query.blood`) | Identical `WorkbookQuery.Placement` wire encoding |
| 3 | `workbook::SpillBlockers` (answer struct) vs `query::SpillBlockers` (query struct `{ anchor: Key }`) | `SpillBlockers` (in `workbook_core.blood`) vs **`SpillBlockersQuery`** (in `query.blood`) | Identical `WorkbookQuery.SpillBlockers` wire encoding |

---

## 2. Blood `v0.0.30` `@derive(std.Json)` vs. Rust `serde_json` Wire-Compatibility Matrix

Verified directly against `/home/antigravity/ref-blood/std/json_derive_tests.blood` and `/home/antigravity/.blood/toolchains/v0.0.30/share/skill/std.sig`:

| Serde Feature / Rust Type Shape | Blood `v0.0.30` `@derive(std.Json)` Behavior | Required `pkg/calc_skin` Implementation | Scope / Affected Types |
|---|---|---|---|
| Plain named-field structs + `rename` / `rename_all` / `default` / `omit_empty` / `deny_unknown_fields` | **100% serde-identical** | `@derive(std.Json)` (+ field defaults `= true`, `@std.Json(omit_empty: true)`, `@std.Json(deny_unknown_fields: true)`) | Majority of structs (`WorkbookSummary`, `WorksheetGeometry`, `CellStyle`, `ThemeSettings`, `DrawnShape`, etc.) |
| `#[serde(transparent)]` single-field structs | **100% serde-identical** | `@derive(std.Json) @std.Json(transparent)` | `SurfaceId`, `SecretHandle`, `ActionToken`, `ContentHandle`, `ProposalId`, `FormulaLink` |
| Unit-only & named-field-only enums | **100% serde-identical** | `@derive(std.Json)` | `NodeKind`, `AddinKind`, `AddinState`, `BorderLine`, `FillPattern`, `HorizontalAlignment`, `VerticalAlignment`, etc. |
| **1-tuple (newtype) & multi-tuple enum variants** (`Foo(T)` → `{"Foo":v}`, `Bar(A,B)` → `{"Bar":[a,b]}`) | `@derive(std.Json)` wraps `Foo(T)` as `{"Foo":{"0":v}}` (**DIVERGES from `serde_json`!**) | **Custom `impl std.Json`** using 5-line `json_wire.blood` helpers (`write_newtype_variant`, `read_tagged_variant`) | All **`60`** externally-serialized enums in `calc-skin` containing any positional tuple variant (`RawValue`, `Refusal`, `Operation`, `ModelChange`, `ReviewChange`, `PresentationChange`, `WorkbookQuery`, `WorkbookRequest`, `WorkbookReply`, `Message`, `Event`, `Update`, `SurfaceBody`, `SurfaceMessage`, `SurfaceAnswer`, `SurfaceInput`, `FormatColor`, `CellBorder`, `CellFill`, `PathStep`, etc.) |
| **Fixed-size array fields** (`[u8; 3]`, `[f64; 2/3/4/6]`, `[i64; 2/4]`, `[str; 3]`, `[Option<EdgeStroke>; 4]`, `[SlicerItemLook; 4]`) | `[T; N]` does NOT implement `std.Json` in `v0.0.30` | **Bucket 2 wrapper structs:** `Rgb3`, `F64x2`, `F64x3`, `F64x4`, `F64x6`, `I64x2`, `I64x4`, `Str3`, `EdgeBorders4` in `json_wire.blood` (`S0`), plus **`SlicerItemLooks4`** (`[SlicerItemLook; 4]`) in `objects.blood` (Wave 2 `S1C`, co-located with `SlicerItemLook` for `0` forward edges), all with JSON-array `impl std.Json` | Lets every enclosing struct keep `@derive(std.Json)` cleanly (`CellStyle`, `DrawnShape`, `ShapeGradient`, `ObjectFrame`, `SlicerObject`, `FormatColor`, `WorkbookCell`, etc.) |
| **`PageNode` (`declarations.rs`)** (`#[serde(tag = "kind", rename_all = "kebab-case")]` + PascalCase aliases + recursive children) | `@derive(std.Json)` refuses `tag` on recursive enums (`json_derive_tests.blood:3008,3021`) AND refuses `alias` on enum variants (`:2420`) | **Custom `impl std.Json`** supporting `"kind"` internal tag in kebab-case AND PascalCase aliases on decode | `PageNode` (`declarations.blood`) |
| **`DockPanel` (`declarations.rs`)** (`#[serde(untagged)]`) | No untagged enum derive | **Custom `impl std.Json`** dispatching string vs object | `DockPanel` (`declarations.blood`) |
| **`char` fields** (`CommandNode.mnemonic`) | `char` has no `std.Json` impl | **Custom `impl std.Json`** encoding single-scalar JSON string | `CommandNode` (`nodes.blood`) |
| **`NonZeroU8` / `NonZeroU16`** (`declarations.rs`) | Not primitive in Blood | Validated `NonZeroU8` / `NonZeroU16` newtypes in `json_wire.blood` rejecting `0` on decode | `declarations.blood` |
| **String-keyed sorted maps (`BTreeMap<String, T>`)** (`10` fields across `customization.rs`, `declarations.rs`, `query.rs`, `surface.rs`) | Blood `v0.0.30` implements `std.Json` natively for **`std.BTreeMap<str, T>`** (`std.sig:1942`) with deterministic lexicographic key ordering matching Rust `BTreeMap` | Use **`std.BTreeMap<str, T>`** directly inside `@derive(std.Json)` (critical for `contract_examples()` & `contract-baseline.json`). On the 4 `skip_serializing_if = "BTreeMap::is_empty"` fields (`ThemeSettings.overrides`, `SkinManifest.pages`, `ViewManifest.{props, bind}`, `ViewChrome.context_menus`), omit empty maps in custom `impl std.Json`. | `UiCustomization.contextual`, `Arrangement.pages`, `ThemeSettings.overrides`, `ShellSettings.panels`, `PageNode.{bind, props}`, `SkinManifest.pages`, `ViewManifest.{props, bind}`, `ViewChrome.context_menus`, `Census.errors`, `Form.props`, `Pane.props` |
| **Non-`str` `BTreeMap` keys** (`BTreeMap<u64, CellStyle>`, `BTreeMap<ViewId, std.json.Value>`) | `std.Json` in `v0.0.30` implements JSON maps for `str` keys (`std.Map<str, T>` / `std.BTreeMap<str, T>`), not integer keys | **Custom `impl std.Json`** parsing/formatting decimal string keys (`u64` / `ViewId`) in sorted order | `TableStyles` (`clipboard.blood`), `Arrangement` (`declarations.blood`) |
| **Untyped JSON values (`serde_json::Value`)** | `std.json.Value` implements `std.Json` natively (`ref-blood/std/json/dom.blood:967`) | Use **`std.json.Value`** directly | `Answer<std.json.Value>`, `PageNode.props`, `Arrangement.views`, `ViewManifest.props` |
| **Foreign types without `std.Json`** (`calc_syntax.{AnchorId, DocId, NoteId}`, `calc_fml.{MacroSecurity, MacroPolicy}`) | Blood `orphan_impl` forbids foreign trait impls | Keep canonical foreign field types; use `calc_session_types.{write,read}_{anchor,doc,note}_id` + `calc_skin.{write,read}_macro_{security,policy}` in custom `impl std.Json` on the ~10 enclosing local structs/enums | `AddinSecurity`, `AddinCommand`, `FileMacros`, `MacroReview`, `AnchoredNote`, `Operation`, `WorkbookQuery`, `ModelChange`, `ReviewChange`, `PresentationChange`, `WorkbookRequest`, `WorkbookReply` |
| **Custom `skip_serializing_if` predicates** | `@std.Json(omit_empty: true)` covers `Option`, `FieldPatch`, `Vec`, `str`, and `std.Map<str, T>` ONLY (NOT `bool`, NOT `std.BTreeMap`, NOT custom predicates) | **Custom `impl std.Json`** omitting field when custom predicate holds | `bool` `Not::not` fields (e.g., `ViewChrome.sheet_tabs`), `std.BTreeMap.is_empty` (`ThemeSettings.overrides`, `SkinManifest.pages`, `ViewManifest.{props, bind}`, `ViewChrome.context_menus`), `RangeBorders.is_empty`, `CellBorders.is_empty`, `CellAlignment.is_default`, `CellFontEffects.is_empty`, `HeardClicks.none`, `SparklineEnd.is_each`, `ViewChrome.is_empty`, `Requirements.is_empty`, `no_borders`, `zeros`, `Value.is_null` |

---

## 3. Mandatory Complication Audit — Bucket 1 / Bucket 2 / Bucket 3 (`AGENTS.md` §3)

### 3.1 Bucket 1 — Essential Excel, Visual & Wire Invariants (Preserve 100% Intact)

| ID | Mechanism | Authoritative Rust Source Citation | Exact Non-Negotiable BloodCell Behavior |
|---|---|---|---|
| **B1-1** | **Contract versioning, feature negotiation & admission walk** | `crates/calc-skin/src/contract.rs:1-907`, `data/contract-baseline.json` | `CONTRACT_MAJOR = 1`, `CONTRACT_MINOR = 124`, `FEATURES` (`"surfaces"` at minor 1), complete `ADDED` table (~250+ entries with exact family/variant/minor/feature), `added_entry` (exact variant beats `"*"` wildcard), embedded `BASELINE` (`data/contract-baseline.json`), `Offer.agree` (major mismatch → `Refusal.ContractMismatch`, lesser minor, feature intersection in `self`'s order filtered by `feature.minor <= minor`), `Agreement.{has, admits, admits_with}` (outermost-first enum variant walk returning first `Refusal.NotNegotiated`), `contract_examples()`. |
| **B1-2** | **Wire envelope, schema-first decode & JSON-exercising `InProcess` carrier** | `crates/calc-skin/src/wire.rs:1-305` | `SCHEMA_VERSION = 1`, `Envelope { schema, request, message }`. `decode` MUST validate `schema` **before** decoding `message` (returning `Refusal.SchemaMismatch` on mismatch, `Refusal.Transport` on JSON syntax/shape error). `InProcess` bounded FIFO carrier MUST serialize `Envelope` through JSON so in-process callers exercise the exact wire format. |
| **B1-3** | **`DNATILE2` binary tile framing, deduplication & pre-fanout budgets** | `crates/calc-skin/src/tiles.rs:1-411` | Exact magic `b"DNATILE2"`, `TILE_TAG = "dnacalc-tiles-v2"`, exact little-endian field order, `flags` bits (`bit0 = reset`, `bit1 = final_fragment`, any other bit refused), dictionary deduplication (key normalized to `Key(0,0,1,1)`), exact budget constants (`MAX_SUBSCRIPTIONS = 32`, `MAX_TILE_CELLS = 65_536`, `MAX_TILE_BYTES = 512 * 1024`, `MAX_TILE_RECORDS = 256`, etc.), retention byte formulas (`WorkbookCell`, `CellReview`, `CellHyperlink`, `PivotReference`) checked **before** expanding dictionary fan-out, exact error strings, trailing-bytes refusal. |
| **B1-4** | **IEEE-754 bit microscope & ULP comparison** | `crates/calc-skin/src/microscope.rs:1-193` | `FAMOUS_CASES`, `Microscope.of` (`hex` 16-char uppercase, `sign`, `exponent`, `mantissa`, `digits17` `{:.16e}`, `digits15` `{:.14e}`, `below`, `above`), `ordinal`/`from_ordinal` (`-0.0` and `+0.0` share ordinal `0`; crossing zero yields `±5e-324`; stopping at `±f64::MAX`), `ulp_distance` (`None` on NaN), `compare` (`Equal`, `EqualZeros` for `+0.0` vs `-0.0`, `NotComparable` on NaN, `WithinUlps`, `Different { ulps }`). |
| **B1-5** | **Clipboard TSV/CSV/HTML codecs, shortest decimal & FNV-1a naming** | `crates/calc-skin/src/clipboard.rs:1-464` | `COPY_CELL_LIMIT = 250_000`, `BOM = "\u{feff}"`; `number_text` (shortest binary64 round-trip via `std.text.push_f64_shortest`, `±0.0 → "0"`, non-finite → `"#NUM!"`, plain for exponent `-6..=20`, else `{mantissa}E±{:02}`); `value_text` (UTF-16 lossy text, `TRUE`/`FALSE`, blank `""`); RFC-4180 Excel quoting (`field`); `encode` (no trailing CRLF) vs `table` (every row ends with CRLF); `encode_html` (`data-dnacalc-clipboard`, `data-dnacalc-session`, `\n → <br>`); `grouped` thousands separators; `text_name` (normalize `\r\n`/`\r`→`\n`, strip one trailing `\n`, FNV-1a 64-bit `{len:x}-{hash:016x}`); `decode_text` (strip BOM, quoted multi-line/tab fields, unclosed quote treated as literal text); `CellStyle.under` + `deny_unknown_fields`. |
| **B1-6** | **Cell formatting names, `narrow_general`, & Excel font metrics (`CellFace`)** | `crates/calc-skin/src/{cell_format.rs:1-475, typeface.rs:1-259}` | `BorderLine` (14) & `FillPattern` (19) exact OOXML names (`name`/`named`); `narrow_general` (regional decimal separator, round to fewer decimals never to `0`, then `0..=5` scientific `E±{:02}`, then `"0"` if `|v| < 0.5`); `CellFace` exact metric table (Calibri, Aptos/Morrow Sans, Arial, Times New Roman, Courier New, Consolas, Cambria/Georgia/Garamond/Book Antiqua, Verdana, Tahoma, Segoe UI), 16-entry `CALIBRI_ROWS`, `digit` hinting rules, `stand_ins` pixel scaling, `screen_advance`, `css` hex-escaped font family (`\{:x} `) and `--dna-cell-*` custom properties. |
| **B1-7** | **ECMA-376 preset shape geometry & SVG/HTML `shape_markup`** | `crates/calc-skin/src/drawn_shape.rs:1-2280` | All ECMA-376 preset geometries (`PRESETS`, `drawn_geometry`, `open_geometry`, `geometry_path`, `text_rect`), bent/curved connectors + adjust values (`av` in 100000ths), `path_ends`/`flip_segments`/`path_data`, arrowheads (types & sizes), `dash_pattern`, `pattern_cells`/`pattern_half_cells` (exact 8x8 Excel bitmasks incl. `pct20`, `diagCross`), `gradient_defs` (linear & path/focus), outer shadows (zoom + rotation + alignment), `with_effects` (glow, soft_edge, reflection), picture crop/flip/group nesting, crisp 1px thin rectangle outline (`data-outline="crisp"`), clipped text overflow, level-line `height="1"` SVG floor, exact `shape_markup` output. |
| **B1-8** | **Protocol sub-modules (`formula`, `site`, `customization`, `addins`, `macros`, `editor`, `control_face`, `declarations`, `surface`, `query`, `workbook`)** | `crates/calc-skin/src/{formula,formula_tools,site,customization,addins,macros,editor,control_face,declarations,surface,query,workbook}.rs` | • `FormulaLink`/`ExplorerLink`: exact percent-encoding (`+` stays literal `+`, unreserved `A-Za-z0-9-_.~`), key order, default omission (`General`, `en-US`), `array_headers` off by default.<br>• `site.rs`: `SITE`, `HANDBOOK`, 15 `SitePage` routes, all 531 `handbook-index.tsv` rows, `_xlfn.` stripping.<br>• `customization.rs`: `is_callback_attribute` (`on[A-Z]*`, `get[A-Z]*`, `loadImage`, after last `:`).<br>• `addins.rs`: `AddinFeatures.of` (case-insensitive sort, dedup, truncate 200) & `with_commands` (filter `*_32hex`).<br>• `macros.rs`: `MACRO_IS_OFF`, `FileMacros.{undecided, offers_guarded, runs_at}`.<br>• `editor.rs`: `TextHistory` (256-entry FIFO cap, UTF-16 caret, duplicate-text suppression) & `replace_text` (UTF-16 indices).<br>• `control_face.rs`: exact HTML/SVG markup & `data-act` for all 8 form control kinds.<br>• `declarations.rs`: exact schemas (`dna.skin/1`, `dna.page/1`, `dna.arrangement/1`, `dna.view/1`), `Arrangement` presets (`default_preset` excluding `PANEL_ONLY`, `classic_only`, `app_only`, `chosen`, `reordered`), `PageNode` traversal.<br>• `surface.rs`: `SURFACES`, `SurfaceBody.{persists, apply, generation}`, `MsgBoxButtons.results` (`vbOK=1..vbNo=7`).<br>• `query.rs`: `CalcStatus.word` (`"Calculating"` when `running.is_some()`, `"Calculate"`, `"Circular reference"`, `""`), typed `Query` round-trip & mismatch refusal.<br>• `workbook.rs`: `worksheet_metrics` (outline gutters respecting `show_outline_symbols != Some(false)`), all 105 structs / 79 enums / 21 impl methods & `ObjectRect` geometry (`unturned`, `turned_extent`, `intersects`, `rect`). |

### 3.2 Bucket 2 — Real Invariants, Upgradeable in Blood `v0.0.30`

| ID | Rust Mechanism | Blood `v0.0.30` Native Upgrade | Rationale |
|---|---|---|---|
| **B2-1** | `serde` / `serde_json` | `std.Json` + `@derive(std.Json)` + `std.json.Value` + native `impl std.Json for std.BTreeMap<str, T>` + `json_wire.blood` helpers (`Rgb3`, `F64x2/3/4/6`, `I64x2/4`, `Str3`, `EdgeBorders4`, newtype-variant helpers, foreign ID/macro codecs) + `SlicerItemLooks4` in `objects.blood` (`S1C`) | 100% byte-for-byte wire compatibility (including deterministic sorted JSON map keys) with zero external deps and `caps: []`. |
| **B2-2** | `contract.rs` custom `serde::Serializer` (`Walk`) | Explicit `pub trait ContractWalk { fn walk_variants(v: Self, visit: (str, str) -> ()) }` | Zero reflection/serializer boilerplate while preserving outermost-first `(enum_name, variant_name)` visit order identically. |
| **B2-3** | `wire.rs` `InProcess` using `Rc<RefCell<VecDeque<Encoded>>>` | Value-typed `InProcessBus` / paired queue (`mut` methods, zero `RefCell`, zero `Shared`, `caps: []`) | Eliminates interior mutability & linear resource risks while still round-tripping every `Envelope` through JSON bytes. |
| **B2-4** | `include_str!("../data/...")` | Generated/embedded static `str` modules `contract_baseline_data.blood` & `handbook_index_data.blood` | Matches `pkg/calc_doc/assets_data.blood` pattern; zero runtime filesystem I/O (`caps: []`). |
| **B2-5** | Rust float formatting (`ryu` / `{:.16e}` / `{:.*}`) | `std.text.{push_f64_shortest, fmt_f64_sci, fmt_f64_fixed}` | Pure Blood stdlib, zero system `libm`. |

### 3.3 Bucket 3 — Accidental Rust / Borrow-Checker Ceremony

| ID | Rust Ceremony | Source Citation | Proof No Excel Corner Case Depends on It |
|---|---|---|---|
| **B3-1** | `query!` macro & `leaf!`/`compound!` serializer macros | `src/query.rs:1-480`, `src/contract.rs:500-750` | Expanded to plain Blood structs + `impl Query` / `impl ContractWalk`. Identical wire schemas. |
| **B3-2** | `Box<T>` recursive/size boxing, `Box<dyn FnOnce(...)>`, `&dyn Fn(...)`, `std::convert::Infallible`, `#[serde(default = "fn")]` | `src/workbook.rs`, `src/formula.rs`, `src/cell_format.rs`, `src/drawn_shape.rs` | Blood handles value structs, first-class closures, and struct field default values (`= true`) natively without `Box` ceremony. |
| **B3-3** | `wasm-bindgen-test` cfg attributes & `src/lib.rs` re-export facade | `Cargo.toml`, `src/lib.rs`, `src/*.rs` | Flat `namespace calc_skin` + native Blood `test "..."` blocks. |

---

## 4. Programmatically Verified Acyclic Wave Plan (`0` Forward Cross-Wave Edges)

Programmatically verified across all `38` upstream `crates/calc-skin/src/*.rs` files (`0` forward cross-wave symbol edges, `0` intra-wave cross-worker edges, `0` cycles):

| Phase C1 Wave | Worker(s) & Disjoint File Ownership | Upstream LOC | Allowed Dependencies ONLY |
|---|---|---:|---|
| **Wave 1 (`S0` Seed)** *(parallel with `calc_session_types` + `calc_glyphs`)* | **`w1_skin_s0`:** `package.blood`, `json_wire.blood`, `edition.blood`, `raw_value.blood`, `cell_format_enums.blood`, `nodes.blood`, `skin_core_types.blood` | ~700 | `calc_value`, `calc_syntax`, `calc_fml`, `calc_session_types` |
| **Wave 2 (`S1` — 3 Parallel Disjoint Workers)** | • **`w2_skin_s1a`:** `surface.blood`, `macros.blood`, `chat.blood`, `typeface.blood`, `microscope.blood`, `editor.blood`, `parts.blood`, `site.blood`, `handbook_index_data.blood`, `functions.blood`, `formula.blood`, `formula_tools.blood`<br>• **`w2_skin_s1b`:** `cell_format.blood`, `conditional.blood`, `customization.blood`, `declarations.blood`, `page_setup.blood`, `protection.blood`, `validation_rule.blood`, `workbook_properties.blood`, `calculation.blood`, `find.blood`, `special_cells.blood`, `filter.blood`, `pivot.blood`, `addins.blood`, `clipboard.blood`<br>• **`w2_skin_s1c`:** `drawn_shape.blood`, `instruments.blood`, `objects.blood`, `control_face.blood` | `2,613`<br>`3,236`<br>`3,708` | **Wave 1 (`S0` Seed) ONLY** (`0` cross-worker edges between S1A, S1B, S1C!) |
| **Wave 3 (`S2` → `S3` — 2 Disjoint Workers)** | • **`w3_skin_s2` (S2):** `workbook_core.blood`, `workbook_ops.blood`, `workbook_events.blood` (cohesive 3-file split of `workbook.rs`)<br>• **`w3_skin_s3` (S3, strictly after S2):** `tiles.blood`, `snapshot.blood`, `query.blood`, `wire.blood`, `contract.blood`, `contract_baseline_data.blood`, `skin_tests.blood` (all `62` upstream tests + branding/wire tests) | `4,020`<br>`2,556` + tests | S2 depends on Wave 1 + Wave 2 ONLY.<br>S3 depends on Wave 1 + Wave 2 + S2 ONLY (`0` forward edges!). |

### 4.1 Pinned `S0` Seed Contract (Wave 1 → Waves 2 & 3)

Every symbol in the `S0` seed is frozen before Wave 2 starts, breaking ALL mutual `workbook.rs` ↔ leaf-module Rust cycles cleanly (programmatically verified: **`67` S0 blocks, `353` intra-crate edges, `0` forward cross-wave edges, `0` intra-wave cross-worker edges**):

1. **`json_wire.blood`:**
   - Fixed-array wrappers (`@derive(Copy, Eq, Hash, Show)` + JSON-array `impl std.Json`): `Rgb3 { pub r: u8, pub g: u8, pub b: u8 }`, `F64x2`, `F64x3`, `F64x4`, `F64x6` (or reuse `calc_session_types.F64x6`), `I64x2`, `I64x4`, `Str3`, `EdgeBorders4`. *(Note: `SlicerItemLooks4` (`[SlicerItemLook; 4]`) lives in `objects.blood` Wave 2 `S1C` alongside `SlicerItemLook` so `S0` has `0` forward edges!)*
   - Sorted string-keyed maps: use Blood `v0.0.30`'s native `impl std.Json for std.BTreeMap<str, T>` directly for deterministic JSON key ordering matching Rust `BTreeMap<String, T>`, and `std.json.Value` for untyped JSON payloads (`Answer<std.json.Value>`, `PageNode.props`, `Arrangement.views`, etc.).
   - Validated non-zero wrappers: `NonZeroU8 { pub value: u8 }`, `NonZeroU16 { pub value: u16 }`.
   - Foreign-type JSON wire helpers: `write_macro_security`/`read_macro_security`, `write_macro_policy`/`read_macro_policy` (reusing `calc_session_types.{write,read}_{anchor,doc,note}_id`).
   - Variant JSON wire helpers: `write_newtype_variant`, `write_unit_variant`, `read_variant_tag_and_payload`.
   - `pub trait ContractWalk { fn walk_variants(v: Self, visit: (str, str) -> ()) }`.
   - `pub fn drafts_formula(text: str) -> bool` (`text.trim_start()` starts with `'='`, `'+'`, or `'-'`).
2. **`edition.blood`:** Pure BloodCell Edition string/color constants ONLY (`0` type dependencies on Wave 2; see §5). `ThemeSettings.bloodcell_strand_defaults() -> ThemeSettings` lives in `declarations.blood` (Wave 2 `S1B`).
3. **`raw_value.blood`:** `pub enum RawValue { Blank, Number(f64), Text(str), Bool(bool), Error(str) }` + `RawValue.display(v: RawValue) -> str` + serde-exact `impl std.Json`.
4. **`cell_format_enums.blood`:** `HorizontalAlignment`, `VerticalAlignment`, `TextOrientation`, `TextDirection`, `UnderlineStyle`, `FormatColor`, `ColorBlend`, `BlendStyle`, `BorderLine` (`name`/`named`), `EdgeStroke`, `RangeBorders` (`is_empty`), `FillPattern` (`name`/`named`).
5. **`nodes.blood`:** `NodeKind`, `NodeLine`, `Unavailable`, `Choice`, `CommandNode` (`of`, `button`, `toggle`, `menu`, `split`, `separator`, `mnemonic`, `opens`, `state_command`).
6. **`skin_core_types.blood` (closed set of cycle-breaking leaf types verified by programmatic transitive-closure scan):**
   - **Provenance & Shown (`workbook.rs:10-46`):** `Provenance`, `StaleCause`, `Shown<T> { pub value: T, pub provenance: Provenance }`.
   - **Refusal & transitive payload leaves (`workbook.rs:88-198`, `surface.rs:29,600-628`):** `Budget`, `Capability`, `ModelWriteDiff`, `SurfaceId` (`@std.Json(transparent)`), `SurfaceFault`, `EntryFault`, `Refusal` (all variants from `workbook.rs`), `ProposalId(pub str)` (`@std.Json(transparent)`), `ProposalStatus`, `CellFilter`.
   - **Hyperlinks & Notes (`workbook.rs:1591-1665`):** `CellHyperlink`, `HyperlinkTarget`, `NoteCorner`, `NoteRun`, `NoteLook` (`retained_bytes`, `pieces`; **`NoteLook.frame(n: NoteLook) -> ObjectFrame` is placed in `objects.blood` Wave 2 `S1C`** so `S0` has `0` dependency on `objects.blood`!), `OpenNote`.
   - **Chart & Series leaves (`workbook.rs:3005-3035`):** `ChartChoice`, `ChartLines`, `ChartPart`, `ErrorBars`, `LabelPlace`, `LegendPlace`, `LineDash`, `SeriesKind`, `SeriesLook`, `TextLook`, `TrendlineKind`.
   - **Tile & Snapshot leaves:** `TileBarrier`, `TileStamp`, `Publication`, `BindingKind`, `BindingRead`.
   - **Formula links (`formula.rs`):** `FormulaLink` (`@std.Json(transparent)`) + shared percent-encoding helpers (`encode_component` / `decode_component`) so both `FormulaLink` (`S0`) and `ExplorerLink` (`formula.blood`, `S1A`) share them with `0` forward edges.

### 4.2 Pinned `calc_skin` API Surface Exported to Wave 4 (`calc_formula_kernel` & `calc_grid_draw`)

- **Imported by `pkg/calc_formula_kernel` (Wave 4A):**
  - `drafts_formula(text: str) -> bool`
  - `parts`: `MAX_TRACE_STEPS: u64 = 120u64`, `PartValue`, `TraceStep`, `Trace`
  - (Plus `calc_session_types`: `SheetNames`, `address`, `area`, `cell`, `column_letters`, `parse_address`)
- **Imported by `pkg/calc_grid_draw` (Waves 4A & 4B, incl. `cell_icons` & `sparkline`):**
  - `AutoFitContents`, `AutoFitSample`, `BorderLine`, `CellAlignment` (`STACKED = 255u8`), `CellBorder`, `CellFace` (`line()`, `pixels(scale)`, `ascent_share()`, `descent_share()`, `digit_share()`, `stand_ins(n)`, `screen_advance(...)`, `known_advance(...)`), `CellFontEffects`, `CellIcon`, `CellMark`, `CellScript`, `DataBar`, `DrawnShape`, `EmptyPoints`, `FillArt`, `FillPattern`, `FormControlObject`, `GradientShape`, `HorizontalAlignment`, `NoteRun`, `ObjectFrame` (`rect(...)`), `ObjectRect` (`unturned(...)`, `turned_extent(...)`, `intersects(...)`), `OpenNote`, `PrintHeaderPicture`, `RAISED_SIZE`, `RawValue`, `ShapeParagraph` (`line_height(...)`), `ShapeParagraphRun`, `ShapeText`, `Sparkline`, `SparklineKind`, `TextPiece`, `TextScript`, `TextTurn`, `UnderlineStyle`, `VerticalAlignment`, `WorkbookCell` (`display_fill()`, `draws_text()`), `WorksheetPrint` (`header_picture(...)`, `settings`), `narrow_general`, `shape_markup`, `text_rect`, `worksheet_metrics`.
  - (Plus `calc_session_types`: `address`, `column_letters`, `Area`, `Key`, `GridMetrics`, `TurnedText`, `HeaderContext`, `HeaderRun`, `PrintPage`, `PrintRegion`, `header_runs`, `page_header`.)

---

## 5. Edition Branding Compliance (`docs/specs/EDITION_BRANDING.md`)

1. **Upstream Protocol / URL / Font Constants Preserved Verbatim:**
   - `site.blood`: `SITE = "https://dnacalc.com"`, `HANDBOOK = "https://handbook.dnacalc.com/catalogue/index.html"`, all 15 `SitePage` routes, all 531 `handbook-index.tsv` rows (`EDITION_BRANDING.md` §1 explicitly states BloodCell Edition is distributed from `dnacalc.com`).
   - `typeface.blood`: `"Morrow Sans"` / `"Morrow Sans Narrow"` / `"Morrow Sans Display"` stand-in font names (asserted verbatim by upstream tests).
   - `clipboard.blood` & `tiles.blood`: `"data-dnacalc-clipboard"`, `"data-dnacalc-session"`, `"dnacalc-tiles-v2"`, `b"DNATILE2"`.
   - `declarations.blood`: `"dna.skin/1"`, `"dna.view/1"`, `"dna.page/1"`, `"dna.arrangement/1"`.
2. **Additive BloodCell Edition Branding Module (`pkg/calc_skin/edition.blood` [Wave 1 `S0`, pure constants ONLY] + `declarations.blood` [Wave 2 `S1B`]):**
   - `edition.blood` (`S0`) contains pure constants ONLY (`caps: []`, one-word `BloodCell`, Strand palette with Amber `#FFB301`, **zero red/crimson anywhere**, zero Wave 2 type references):
     - `EDITION_PRODUCT: str = "DNA Calc"`
     - `EDITION_NAME: str = "BloodCell"`
     - `EDITION_SUBTITLE: str = "BloodCell Edition"`
     - `EDITION_DISPLAY_TITLE: str = "DNA Calc — BloodCell Edition"` (U+2014 em-dash)
     - `EDITION_DESKTOP_NAME: str = "DNA Calc (BloodCell Edition)"`
     - `EDITION_WEBSITE: str = "https://dnacalc.com"`
     - `EDITION_LICENCE: str = "MIT"`
     - `EDITION_BLOOD_VERSION: str = "0.0.30"`
     - `STRAND_PETROL: str = "#193F49"`
     - `STRAND_TEAL: str = "#318995"`
     - `STRAND_CYAN: str = "#3DB6CF"`
     - `STRAND_AMBER: str = "#FFB301"`
     - `STRAND_AMBER_ANSI_24BIT: str = "\x1b[38;2;255;179;1m"`
     - `STRAND_AMBER_ANSI_256: str = "\x1b[38;5;214m"`
   - Pure helper `ThemeSettings.bloodcell_strand_defaults() -> ThemeSettings` lives in **`declarations.blood` (Wave 2 `S1B`)** (referencing the `edition.blood` constants above) and returns Strand base + default density + `std.BTreeMap<str, str>` override map (`--dna-edition-accent: #FFB301`, `--dna-edition-ink: #193F49`, `--dna-strand-petrol: #193F49`, `--dna-strand-teal: #318995`, `--dna-strand-cyan: #3DB6CF`, `--dna-strand-amber: #FFB301`), keeping `S0` strictly acyclic and all upstream `calc-skin` parity tests untouched.

---

## 6. Verification Plan (Phase C1 Exit Gate)

- Port all **`62`** upstream tests verbatim (`57` unit tests across `cell_format`, `clipboard`, `contract`, `customization`, `drawn_shape` [28 tests], `formula`, `microscope`, `query`, `site`, `typeface` + `5` integration tests from `tests/contract.rs` & `tests/compare_bank.rs`).
- Add `edition.blood` branding assertions verifying exact `EDITION_BRANDING.md` naming, Strand Petrol/Teal/Cyan/Amber hex tokens, and zero red.
- Add JSON round-trip checks over `contract_examples()` and embedded `data/contract-baseline.json` validating exact `serde_json` wire compatibility on 1-tuple enum variants, fixed arrays, `PageNode`, `DockPanel`, `AnchorId`/`DocId`/`NoteId`, and `MacroSecurity`/`MacroPolicy`.
- Verify `blood check pkg/calc_skin --all-errors`, `blood lint pkg/calc_skin` (`0` errors, `0` warnings), and uncached `BLOOD_NO_VERDICT_CACHE=1` release + VM tests under `flock /tmp/bloodcell-build.lock`.
