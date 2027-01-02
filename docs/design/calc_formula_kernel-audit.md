# `calc_formula_kernel` (`pkg/calc_formula_kernel`) — Pre-Code Complication Audit

- **Status:** Implemented & Verified (Phase C1)
- **Synced Rust Baseline (`$DNACALC_ROOT`, strictly read-only):** `DnaCalc/DnaCalc` @ `a9b172f498785559a47d425cad347145cf8f7a57` (`master`, pinned for Phase C1; never modified)
- **Upstream Rust Crate:** `$DNACALC_ROOT/crates/calc-formula-kernel/` (`6` `.rs` files in `src/`, `2,389` LOC, `14` unit tests, `0` integration tests; zero external runtime deps; dev-only `wasm-bindgen-test`)
- **BloodCell Base Commit (`BloodCell-wt-c4`):** `68322b5644a58fb1d3e5a0166610d6c1763cb5b9` (zero Track A edits)
- **Blood Toolchain:** `v0.0.30` (`#b47e811c`, store vintage `#0a10e4f8`; verified against `/home/antigravity/.blood/toolchains/v0.0.30/share/skill/{std.sig,pkg.sig}`)
- **BloodCell Deliverable Scoped by This Audit:**
  - **`pkg/calc_formula_kernel/`:** Pure-Blood formula display/diagnostics (`display.blood`), cell entry interpretation (`entry.blood`), partial expression evaluation & single-pass trace (`parts.blood`), formula editor cell-reference span & F4 anchor cycling (`references.blood`), and bounded array windowing / format picker / result projection (`result.blood`). `caps: []`, `test_caps: []`, zero `ffi`, zero `unsafe`, zero system `libm`. Unblocks Track B's `pkg/calc_host` once merged to `main`.

---

## 1. Zero-FFI Purity, `68322b5` Base Alignment & Exact `package.blood`

### 1.1 Exact `pkg/calc_formula_kernel/package.blood`

```blood
/// Shared formula display, entry parsing, partial evaluation/tracing, editor reference navigation, and result formatting.
/// Pure Blood: zero capabilities, zero FFI, zero unsafe.
Package {
    name: "calc_formula_kernel"
    version: "0.1.0"
    src: "."
    caps: []
    test_caps: []
    deps: [
        Dep { name: "calc_value", source: .Path { path: "../calc_value" }, caps: [] }
        Dep { name: "calc_soft87", source: .Path { path: "../calc_soft87" }, caps: [] }
        Dep { name: "calc_syntax", source: .Path { path: "../calc_syntax" }, caps: [] }
        Dep { name: "calc_func", source: .Path { path: "../calc_func" }, caps: [] }
        Dep { name: "calc_fml", source: .Path { path: "../calc_fml" }, caps: [] }
        Dep { name: "calc_session_types", source: .Path { path: "../calc_session_types" }, caps: [] }
        Dep { name: "calc_skin", source: .Path { path: "../calc_skin" }, caps: [] }
    ]
}
```

Verified purity & DAG invariants:
- **`caps: []`, `test_caps: []`, zero `ffi`, zero `unsafe`, zero system `libm`.**
- **Acyclic Wave 4A position:** Depends on read-only Track A packages (`calc_value`, `calc_soft87`, `calc_syntax`, `calc_func`, `calc_fml`) + Track C Waves 1–3 (`calc_session_types`, `calc_skin`). Runs **100% in parallel** with `pkg/calc_grid_draw` Wave 4A (`0` edges between `calc_formula_kernel` and `calc_grid_draw`/`calc_glyphs`).
- **Effect Signatures Required at `68322b5`:**
  - `calc_func.value_text_read_entry` declares `needs { calc_soft87.Fpu }` → `entry.blood` (`read_entry_in`, `interpret_entry_in`, `program_entry_in`) propagates `needs { calc_soft87.Fpu }`.
  - `calc_func.format_cell_text_localized` declares `needs { calc_soft87.Fpu, calc_func.Collation }` → `result.blood` (`formatted_text`, `formatted_view`, `formatted_view_windowed`) propagates `needs { calc_soft87.Fpu, calc_func.Collation }`.
  - Unit tests wire `provide { calc_soft87.SoftIntelFpu, calc_func.ExcelCollation }` cleanly with `test_caps: []`.

### 1.2 Verified `68322b5` Base Alignment & Self-Contained WA1 `argument_spans` Shim (Zero Track A Edits)

Symbol-by-symbol audit against `BloodCell-wt-c4` @ `68322b5` confirmed **100% of upstream symbols are already present** except **1** single 28-line helper (`calc_fml::assist::argument_spans`) added in WA1 (`df269046..a9b172f4`):

| Upstream Rust Symbol | BloodCell `68322b5` Status | Exact `68322b5` Location / Signature |
|---|---|---|
| `CalcValue`, `CoreValue`, `CalcArray`, `ExcelText`, `EXCEL_TEXT_MAX_UTF16_CODE_UNITS`, `WorksheetErrorCode` (all 14 variants incl. `GettingData`), `is_excel_overflow()`, `excel_overflow_number(f64)` | **PRESENT** | `pkg/calc_value/value.blood` (`32_767u64`, all 14 error codes, overflow helpers present) |
| `SyntaxTree`, `SyntaxNodeId`, `SyntaxNodeData`, `SyntaxKind`, `Token`, `TokenKind`, `TextSpan` (`covering`), `lex`, `parse_formula` | **PRESENT** | `pkg/calc_syntax/` |
| `display_formula`, `LocalBinding`, `local_bindings_at`, `call_at`, `binding_form`, `CompileError` (`owner`), `Gap`, `Rejection`, `GrammarRule`, `rejection_detail`, `check_entry`, `canonicalize_entry_numbers`, `literal_forced_calls`, `BindError` (12 variants), `EvalFault` (7 variants), `RecordedNode`, `RecordedNodes`, `RecordedLambda` | **PRESENT** | `pkg/calc_fml/{assist,compile,entry,ref_bind,plan}.blood` (note `EntryRejection.rejection` field name) |
| `CalcEnvironment`, `EntryFormat`, `read_entry_text` | **PRESENT (`calc_func` naming)** | `calc_func.value_text_read_entry(units, calc_func.ReadContext.new(prof, env.date_system, env.now)) -> Result<(f64, EntryFormat), Unread> needs { calc_soft87.Fpu }` (`.Ok(p) => Ok(Some(p))`, `.Err(.Rejected) => Ok(None)`, `.Err(.NotModelled) => Err(())`) |
| `FormatProfile` (`for_culture`), `DateSystem`, `LocaleId`, `format_profile`, `general_format`, `cell_text_localized`, `CellFormatError`, `FunctionFault` (11 variants), `FunctionId`, `Notation`, `BindingForm`, `catalogue_resolve_opt` | **PRESENT (`calc_func` naming)** | `calc_func.format_general` (`format_engine.blood:404`) & `calc_func.format_cell_text_localized` (`format_engine.blood:3918`) — both already handle `excel_overflow_number` at `68322b5`! |
| **`calc_fml::assist::argument_spans`** | **MISSING AT `68322b5` (WA1 DELTA `dc-sei2d`)** | **Self-contained pure-Blood `priv fn argument_spans` shim inside `pkg/calc_formula_kernel/parts.blood`** (zero Track A edits!). |

#### Exact Self-Contained Pure-Blood `argument_spans` Shim (`pkg/calc_formula_kernel/parts.blood`)
Exact port of `$DNACALC_ROOT/crates/calc-fml/src/assist.rs:968-996`:
1. Iterative DFS from `tree.root_id()` using `tree.node_view(nid)`.
2. Locate node where `node.kind == .CallExpr && node.span == call`, then find its `.ArgumentList` child `args_nid`.
3. Track `start = args_node.span.start`, `empty = true`.
4. Scan `args_node.children`:
   - At index `0`, `.Token(tid)` with `kind == .LParen` → `start = tok.span.end()`.
   - `.Token(tid)` with `kind == .Comma` → push `TextSpan.new(start, tok.span.start - start)` (saturating), set `start = tok.span.end()`, `empty = false`.
   - `.Node(cid)` → `empty = empty && (tree.node_view(cid).span.len == 0u64)`.
5. If `!empty`, locate closing non-missing `.RParen` token at the end of `args_node.children` (fallback `call.end()`), and push final `TextSpan.new(start, end - start)`.
- **1-Line Post-Merge Hook Note:** Once Track A merges WA1 (`a9b172f4`) into `main`, `parts.blood` can replace this private helper with a 1-line delegation `calc_fml.argument_spans(tree, call)`.

### 1.3 All 8 Critical Deltas vs. Stale `pkg/calc_ffi/parts_entry.blood` (`df269046` → `a9b172f4`)

`pkg/calc_ffi/parts_entry.blood` (`1,526` lines, Campaign 1, read-only Track A file — **do NOT edit**) reflects `df269046`. `pkg/calc_formula_kernel` MUST implement all **8** `a9b172f4` deltas cleanly:

| # | Upstream Citation (`a9b172f4`) | Stale `calc_ffi/parts_entry.blood` (`df269046`) | Required `pkg/calc_formula_kernel` (`a9b172f4`) Behavior |
|---:|---|---|---|
| 1 | `src/entry.rs:294` | Maps `"#GETTING_DATA"` → `.NA` (`parts_entry.blood:1308`) | Maps `"#GETTING_DATA"` → **`WorksheetErrorCode.GettingData`** |
| 2 | `src/entry.rs:302` | Missing `newer_error` | Export `newer_error(text)` matching `Calc \| Spill \| Field \| Blocked \| Connect` (ASCII case-insensitive; intentionally excludes `#BUSY!`) |
| 3 | `src/entry.rs:183` | Missing `program_entry_in` | Export `program_entry_in` converting `EntryRefusal.Signed` and `EntryRefusal.EmptyFormula` into `Entry.Text` (`EntryFormat.General`) |
| 4 | `src/display.rs:51-57` | Always calls `format_f64_shortest(n)` (`parts_entry.blood:372`) | Non-zero numbers with `abs < 1e-5 \|\| abs >= 1e15` format in lowercase scientific notation (`e`, no `+` on positive exponent, shortest round-trip mantissa) |
| 5 | `src/parts.rs:58-121` | Naive identifier lexing (`parts_entry.blood:967-1066`); misses inner `LET`/`LAMBDA` shadowing & transitive `LAMBDA` waiting | Full `names_from_outside` (`call_at` + `argument_spans` + `binding_form` + `local_bindings_at`) + transitive `scope: Vec<(str, Result<str, str>)>` propagation |
| 6 | `src/parts.rs:231-450` | Only basic `trace_steps`; lacks `PartEvaluator`, fallback AST walk, `shown_result`, `pass_is_shown`, small-array literal threshold | Full `PartEvaluator`, post-order AST `operands` fallback, `shown_result` / `pass_is_shown`, and small-array literal formatting (`rows * cols <= 64 && literal.len() <= 1024`) |
| 7 | `src/references.rs:1-211` | Completely absent from `calc_ffi` | Complete `references.blood`: `reference_span`, `point_reference_span`, `expects_reference`, `cycle_anchors`, `axis_endpoint`, `cell_reference_spans` |
| 8 | `src/result.rs:1-770` | Only `plain`, `shown`, `formatted_text` | Complete `result.blood`: `ValueState`, `Windowing`, `WindowCell`, `ArrayWindow`, `ArrayWindowError`, `array_window`, `first_window`, `scrolling_window`, `ResultView`, `error_meaning` (all 14 codes), `FormatChoice`, `format_choices` (28 / 22 whitespace-thousands), `formatted_view`, `formatted_view_windowed` |

---

## 2. Mandatory Complication Audit — Bucket 1 / Bucket 2 / Bucket 3 (`AGENTS.md` §3)

### 2.1 Bucket 1 — Essential Excel Invariants (Preserve 100% Intact)

| ID | Mechanism | Authoritative Rust Source Citation | Exact Non-Negotiable BloodCell Behavior |
|---|---|---|---|
| **B1-1** | **Formula literal serialization & typed ownership diagnostics** | `crates/calc-formula-kernel/src/display.rs:1-363` | • `LITERAL_CELLS = 65_536` (`1 << 16`); finite check rejects `NaN`/`Inf`; non-zero numbers outside `[1e-5, 1e15)` use scientific notation (`e`, no `+` on positive exponent); strings double `""`; `Empty` → `"0"` (scalar and inside arrays); `Missing`/`Reference`/nested `Array` refused; row `;`, col `,`.<br>• `value` exact human labels (`number X`, `text "X"`, `logical TRUE/FALSE`, `error #...`, `blank`, `omitted argument`, `array of R rows by C columns`, `reference`).<br>• `user_function_diagnostic`: ASCII uppercase ONLY before first `": "`, leaving runtime detail byte-for-byte unchanged.<br>• `compile_owner` / `eval_owner`: typed work-package ownership ONLY (`NotModelled`/`NotHeld`/`Deferred`), NEVER inferred from display text.<br>• Exact wording for `compile_error`, `bind_error`, `eval_fault`, `function_fault`, `function_label`. |
| **B1-2** | **Cell entry precedence, 15-digit truncation (`typed_number`), & signed formulas** | `crates/calc-formula-kernel/src/entry.rs:1-433` | • Exact `read_entry_in` precedence: empty → `None`; plain decimal number (gated on `!contains('.') \|\| decimal_separator == "."`, setting `EntryFormat.Code("0.00E+00")` whenever `e`/`E` is present even if out of range and stored as text!) → `unmarked_entry` (`=` formula with `check_entry(..., false)` measured-rule rejection + `canonicalize_entry_numbers` + `literal_forced_calls`; `'` forced text; ASCII case-insensitive `TRUE`/`FALSE`; classic 8 error literals `#NULL!`, `#DIV/0!`, `#VALUE!`, `#REF!`, `#NAME?`, `#NUM!`, `#N/A`, `#GETTING_DATA` → `.GettingData`) → locale `value_text_read_entry` (leading `+`/`-` non-number → `EntryRefusal.Signed`) → `number_shaped` refusal → text (max `32_767` UTF-16 code units).<br>• `typed_number`: **CUT (truncation, NEVER rounding) to 15 significant digits**; `>= 1e308` → `None`; `< f64::MIN_POSITIVE && >= 1e-309` → `Some(0.0)` (no subnormals); `< 1e-309` → `None`; all-zeros preserves `-0.0` vs `+0.0`; extreme integer exponents (`1e9223372036854775807`, `0.000001e-9223372036854775808`) saturate safely without overflow panic.<br>• `program_entry_in` turns `Signed`/`EmptyFormula` into `Entry.Text`.<br>• `signed_formula`: `@` + alphabetic → `UnknownFunction`; `+1:30` or `+$5` → `Malformed`; otherwise `={text}`.<br>• `newer_error`: `Calc \| Spill \| Field \| Blocked \| Connect` (excluding `#BUSY!`). |
| **B1-3** | **Scoped partial evaluation & single-pass expression trace** | `crates/calc-formula-kernel/src/parts.rs:1-604` | • All spans in UTF-16 code units; leading `=` stripped when `start == 0`.<br>• `names_from_outside` + `evaluable`: tracks shadowed `LET`/`LAMBDA` bindings in declaration order and transitively propagates `LAMBDA`-parameter wait dependencies through `LET` values (verified by 8-case test `a_part_is_evaluated_with_the_names_in_scope_there`).<br>• `steps_for`: excludes `FormulaRoot`, `ArgumentList`, literals, `OmittedArgExpr`, `MissingExpr`, `UnsupportedExpr` unless the whole formula is a single non-grouped constant (`only_a_constant`).<br>• `operands`: atomic leaf treatment for `QualifiedReferenceExpr`, `SheetSpan3DReferenceExpr`, `ArrayLiteralExpr`, `IdentifierExpr`, `QuotedIdentifierExpr`, pure-ref `RangeExpr`; excludes declared name slots in `LET`/`LAMBDA`.<br>• `single_pass`: filters `REDUCE` lambda bodies (`hidden_reduce`) and `iteration > 0` repeats (`hidden_repeat`), computes nesting `depth` from distinct `(start, end)` spans across ALL recorded nodes, caps at `MAX_TRACE_STEPS = 120`, appends `"  (stored as <name>)"` for `LET` bindings, marks `value.is_none()` as `skipped: true` with `"not evaluated"`.<br>• `value_for_step_value`: small arrays (`rows * cols <= 64 && formula_literal.len() <= 1024`) render as `{1,2;3,4}`, larger arrays as `{RxC array}`. |
| **B1-4** | **Formula editor reference spans & F4 anchor cycling** | `crates/calc-formula-kernel/src/references.rs:1-210` | • UTF-16 code-unit offsets; guarded by `calc_skin.drafts_formula`.<br>• `cell_reference_spans`: A1 addresses + whole-row (`1:30`, `$1:$30`, `1..=1_048_576`) & whole-col (`A:C`, `$A:$C`) endpoints adjacent to `:`; excludes tokens followed by `!` or `(`.<br>• `reference_span`: caret `start == end` prefers `s.start < start && start <= s.end()`, fallback `s.start == start`; range selection returns `TextSpan.covering(first, last)`.<br>• `point_reference_span`: expands left across `Bang`, sheet name, optional 3D `Colon` + start sheet, optional `BracketedQualifier`.<br>• `expects_reference`: false inside `StringLiteral`/`QuotedIdentifier`/`BracketedQualifier`; true after `= + - * / ^ & ( , ; < <= > >= <> :`.<br>• `cycle_anchors` (F4): 4-step `A1 → $A$1 → A$1 → $A1 → A1`, 2-step whole-axis `A → $A → A`; collapsed caret lands at `new_end`, non-empty selection spans `span.start..new_end`. |
| **B1-5** | **Bounded array windows, overflow formatting, & locale format picker** | `crates/calc-formula-kernel/src/result.rs:1-770` | • Constants: `MAX_ARRAY_WINDOW_CELLS = 4_096`, `FIRST_WINDOW_ROWS = 32`, `MAX_SCROLL_WINDOW_CELLS = 50_000`, `MAX_SCROLL_WINDOW_ROWS = 10_000`, `MAX_SCROLL_WINDOW_COLS = 200`.<br>• `plain`: checks `value.is_excel_overflow()` FIRST (formats with `EnUs` `format_general` → `"2E+308"`, `"1.7977E+308"`); exact `error_meaning` strings for all 14 `WorksheetErrorCode` variants; exact `ValueState.{label, explanation}`.<br>• `ResultView.windowed`: attaches `exact: Some(plain)` iff `as_number().is_some() && plain != text`.<br>• `format_choices(profile)`: exact 28 choices (or 22 when `thousands_separator` is all-whitespace like `en-ZA`/`fr-FR`, offering only improper fractions `?/?`, `??/??`, `?/8` and splicing Fraction group immediately before Date).<br>• `formatted_view_windowed`: skips empty/blank or case-insensitive `"General"`, applies `formatted_text` to scalars and every cell in `ArrayWindow`, maps `CellFormatError.{Unshowable, NotModelled}` to exact user strings. |

### 2.2 Bucket 2 — Real Invariants, Upgradeable in Blood `v0.0.30`

| ID | Rust Mechanism | Blood `v0.0.30` Native Upgrade | Rationale |
|---|---|---|---|
| **B2-1** | `trait PartEvaluator` (`&mut dyn PartEvaluator`) & `&(impl SheetNames + ?Sized)` | Monomorphized `pub trait PartEvaluator` (with `mut` receiver) & `calc_session_types.SheetNames` | Zero vtable overhead, zero `&mut dyn` lifetime ceremony, matches `calc_xml.AskRibbon` and `calc_func.PreparedArguments`. |
| **B2-2** | `BTreeSet<(usize, usize)>` in `single_pass` | `Set<SpanBounds>` / sorted `Vec<SpanBounds>` | Clean value-typed span deduplication. |
| **B2-3** | Implicit thread-local FPU / collation | Explicit Blood `needs { calc_soft87.Fpu }` / `needs { calc_soft87.Fpu, calc_func.Collation }` | Compile-time verified effect propagation, zero globals, `caps: []`. |

### 2.3 Bucket 3 — Accidental Rust / Borrow-Checker Ceremony

| ID | Rust Ceremony | Source Citation | Proof No Excel Corner Case Depends on It |
|---|---|---|---|
| **B3-1** | `impl std::error::Error`, `impl fmt::Display`, `Cow`/`Box` annotations, `wasm_bindgen_test` | `src/*.rs`, `Cargo.toml` | Standard Blood `display()` methods, value `str` SSO, and native `test "..."` blocks. |
| **B3-2** | `src/lib.rs` re-export facade | `src/lib.rs:1-9` | Flat `namespace calc_formula_kernel` exposes all public symbols directly under `calc_formula_kernel.*`. |

---

## 3. Edition Branding Compliance (`docs/specs/EDITION_BRANDING.md`)

Audited all `6` source files in `crates/calc-formula-kernel/src/`:
- `result.rs:49,51,54` (`ValueState.explanation`): uses product name `"DNA Calc"` (`"Calculated by DNA Calc. Agreement with Excel has not been checked here."`) — **100% aligned** with `EDITION_BRANDING.md` §1 (Product name: `DNA Calc`); preserve verbatim.
- `result.rs:554` (`format_choices`): `"$#,##0.00;[Red]-$#,##0.00"` (`"Dollar, negatives in red"`) — Excel worksheet number-format code; **MUST NOT recolor** per `EDITION_BRANDING.md` §2 Rule 3.
- Zero application chrome or palette definitions in this package.

---

## 4. Verification Plan (Phase C1 Exit Gate)

- Port all **`14`** upstream unit tests verbatim (`display`: 2, `entry`: 1, `parts`: 4, `result`: 7).
- Add targeted unit tests for `references.blood` (`reference_span`, `point_reference_span`, `expects_reference`, `cycle_anchors` 4-step & 2-step cycles, whole-row/col spans) and `entry.blood` (`#GETTING_DATA`, `newer_error`, `program_entry_in`, 15-digit truncation, subnormal flush).
- Verify `blood check pkg/calc_formula_kernel --all-errors`, `blood lint pkg/calc_formula_kernel` (`0` errors, `0` warnings), and uncached `BLOOD_NO_VERDICT_CACHE=1` release + VM tests under `flock /tmp/bloodcell-build.lock`.
