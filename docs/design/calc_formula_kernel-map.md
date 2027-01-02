# `calc_formula_kernel` (`pkg/calc_formula_kernel`) — Rust ↔ BloodCell Sync Map

- **Status:** Implemented & Verified (Phase C1)
- **Synced Rust Baseline (`$DNACALC_ROOT`, strictly read-only):** `DnaCalc/DnaCalc` @ `a9b172f498785559a47d425cad347145cf8f7a57` (`master`, pinned for Phase C1; never modified)
- **Upstream Rust Crate:** `$DNACALC_ROOT/crates/calc-formula-kernel/` (`6` `.rs` files in `src/`, `2,389` LOC, `14` unit tests, `0` integration tests)
- **Blood Toolchain:** `v0.0.30` (`#b47e811c`, store vintage `#0a10e4f8`)
- **Workspace Dependencies:** `calc_value`, `calc_soft87`, `calc_syntax`, `calc_func`, `calc_fml`, `calc_session_types`, `calc_skin` (`caps: []`, `test_caps: []`, zero `ffi`, zero `unsafe`)
- **Companion Pre-Code Audit:** [`docs/design/calc_formula_kernel-audit.md`](calc_formula_kernel-audit.md)
- **Diff Command for Future Syncs:**
  ```bash
  git -C "$DNACALC_ROOT" log a9b172f498785559a47d425cad347145cf8f7a57..HEAD -- crates/calc-formula-kernel/
  ```

---

## 1. File-by-File Mapping (`crates/calc-formula-kernel/` → `pkg/calc_formula_kernel/`)

| # | Upstream Rust File (`$DNACALC_ROOT/crates/calc-formula-kernel/`) | LOC | Tests | BloodCell Destination (`pkg/calc_formula_kernel/`) | Role & Structural Notes |
|---:|---|---:|---:|---|---|
| 1 | `Cargo.toml` | 19 | 0 | `pkg/calc_formula_kernel/package.blood` | `caps: []`, `test_caps: []`, deps: `calc_value`, `calc_soft87`, `calc_syntax`, `calc_func`, `calc_fml`, `calc_session_types`, `calc_skin`. |
| 2 | `src/lib.rs` | 9 | 0 | *(flat `namespace calc_formula_kernel`)* | Flat namespace exports all public symbols directly under `calc_formula_kernel.*` (**B3-2**). |
| 3 | `src/display.rs` | 363 | 2 | `pkg/calc_formula_kernel/display.blood` | `formula`, `value`, `formula_literal` (incl. `1e-5..1e15` scientific rule), `error_spelling`, `span`, `user_function_diagnostic`, `compile_owner`, `eval_owner`, `compile_error`, `bind_error`, `eval_fault`, `function_fault`, `function_label`, address re-exports. |
| 4 | `src/entry.rs` | 433 | 1 | `pkg/calc_formula_kernel/entry.blood` | `Entry`, `EntryRefusal`, `interpret_entry`, `interpret_entry_in`, `read_entry_in`, `program_entry_in`, `signed_formula`, `read_formula_entry`, `newer_error`, `is_plain_number`, `typed_number` (`needs { calc_soft87.Fpu }`). |
| 5 | `src/parts.rs` | 604 | 4 | `pkg/calc_formula_kernel/parts.blood` | `trait PartEvaluator`, self-contained `priv fn argument_spans` WA1 shim (post-merge 1-line delegation hook to `calc_fml.argument_spans`), `names_from_outside`, `evaluable`, `evaluate_part`, `trace`, `single_pass`. |
| 6 | `src/references.rs` | 210 | 0 | `pkg/calc_formula_kernel/references.blood` | `reference_span`, `point_reference_span`, `expects_reference`, `cycle_anchors`, `axis_endpoint`, `cell_reference_spans`. |
| 7 | `src/result.rs` | 770 | 7 | `pkg/calc_formula_kernel/result.blood` | `ValueState`, `Windowing`, `WindowCell`, `ArrayWindow`, `ArrayWindowError`, `array_window`, `first_window`, `scrolling_window`, `kind`, `shown`, `plain`, `error_meaning`, `ResultView`, `FormatChoice`, `format_choices`, `formatted_view`, `formatted_text`, `formatted_view_windowed` (`needs { calc_soft87.Fpu, calc_func.Collation }`). |
| 8 | Inline `#[cfg(test)]` modules (`display`, `entry`, `parts`, `result`) | *(14 tests)* | 14 | `pkg/calc_formula_kernel/calc_formula_kernel_tests.blood` | All `14` ported upstream unit tests + `references.blood` & `entry.blood` edge tests. |
| | **Total (`src/` `.rs` files)** | **2,389** | **14** | **`5` production `.blood` files + `1` test file** | **100% module coverage, `0` Track A edits** |

---

## 2. Key Symbol-by-Symbol Mapping

| Rust Symbol (`calc_formula_kernel::*`) | BloodCell Symbol (`calc_formula_kernel.*`) | Notes & Exact Behavioral Contract |
|---|---|---|
| `display::{formula, value, formula_literal, error_spelling, span, user_function_diagnostic, compile_owner, eval_owner, compile_error, bind_error, eval_fault, function_fault, function_label}` | Matching functions in `display.blood` | `LITERAL_CELLS = 65_536`; scientific notation for `0 < abs < 1e-5 \|\| abs >= 1e15`; typed ownership only. |
| `entry::{Entry, EntryRefusal, interpret_entry, interpret_entry_in, read_entry_in, program_entry_in, signed_formula, read_formula_entry, newer_error, is_plain_number, typed_number}` | Matching enums & functions in `entry.blood` (`needs { calc_soft87.Fpu }`) | `#GETTING_DATA` → `.GettingData`; 15-digit truncation; `program_entry_in` turns `Signed`/`EmptyFormula` into `Entry.Text`. |
| `parts::{PartEvaluator, names_from_outside, evaluable, evaluate_part, trace, single_pass}` | `trait PartEvaluator` + matching functions in `parts.blood` | Includes pure-Blood `priv fn argument_spans` WA1 shim (replace with 1-line `calc_fml.argument_spans` call after Track A merges WA1). |
| `references::{reference_span, point_reference_span, expects_reference, cycle_anchors}` | Matching functions in `references.blood` | UTF-16 code-unit spans; 4-step A1 and 2-step whole-axis F4 anchor cycle. |
| `result::{MAX_ARRAY_WINDOW_CELLS, FIRST_WINDOW_ROWS, MAX_SCROLL_WINDOW_*, ValueState, Windowing, WindowCell, ArrayWindow, ArrayWindowError, array_window, first_window, scrolling_window, kind, shown, plain, error_meaning, ResultView, FormatChoice, format_choices, formatted_view, formatted_text, formatted_view_windowed}` | Matching constants, structs, enums & functions in `result.blood` (`needs { calc_soft87.Fpu, calc_func.Collation }`) | Overflow check before formatting; 28/22 locale format choices; exact 14 error meanings. |

---

## 3. Complete Upstream Test → BloodCell Test Inventory (`14` Unit Tests)

| # | Rust Test Function | Upstream File | Exact Invariants Verified | BloodCell Target (`calc_formula_kernel_tests.blood`) |
|---:|---|---|---|---|
| 1 | `folded_names_get_display_spelling_without_changing_runtime_detail` | `src/display.rs` | `user_function_diagnostic` uppercases prefix before first `": "` without mutating runtime detail. | `test "display folded names get display spelling without changing runtime detail"` |
| 2 | `only_typed_ownership_is_reported` | `src/display.rs` | `compile_owner` / `eval_owner` report typed ownership only, never guessing from strings. | `test "display only typed ownership is reported"` |
| 3 | `an_exponent_at_the_end_of_the_integers_is_read` | `src/entry.rs` | `typed_number` handles `1e9223372036854775807` & `0.000001e-9223372036854775808` without integer overflow panic. | `test "entry exponent at end of integers is read without overflow"` |
| 4 | `a_part_is_evaluated_with_the_names_in_scope_there` | `src/parts.rs` | All 8 `LET`/`LAMBDA` scoping, shadowing, and transitive parameter-wait cases in `evaluable`. | `test "parts part is evaluated with names in scope there"` |
| 5 | `a_formula_that_does_not_run_again_keeps_its_shown_result` | `src/parts.rs` | `pass_is_shown` / `shown_result` retains previous display when a formula is not re-executed. | `test "parts formula that does not run again keeps shown result"` |
| 6 | `a_single_pass_trace_lists_nodes_in_run_order_and_marks_skipped_ones` | `src/parts.rs` | `single_pass` execution order, nesting depth, `LET` `"  (stored as ...)"`, `skipped: true`, `REDUCE`/repeat hiding. | `test "parts single pass trace lists nodes in run order and marks skipped ones"` |
| 7 | `trace_summarizes_large_arrays_and_keeps_small_literals` | `src/parts.rs` | `<= 64` cells & `<= 1024` bytes render as `{...}` literal; larger arrays summarize as `{RxC array}`. | `test "parts trace summarizes large arrays and keeps small literals"` |
| 8 | `values_and_arrays_project_with_their_types` | `src/result.rs` | `ResultView` scalar & array projection across number, text, bool, error, blank, array. | `test "result values and arrays project with their types"` |
| 9 | `numbers_show_as_a_cell_shows_them_with_the_exact_decimal_beside` | `src/result.rs` | `ResultView.exact` populated iff `as_number().is_some() && plain != text`. | `test "result numbers show as cell shows them with exact decimal beside"` |
| 10 | `array_windows_stay_bounded` | `src/result.rs` | `MAX_ARRAY_WINDOW_CELLS = 4_096`, `FIRST_WINDOW_ROWS = 32`, `ArrayWindowError` refusal. | `test "result array windows stay bounded"` |
| 11 | `a_scrolling_window_holds_thousands_of_rows_within_its_bounds` | `src/result.rs` | `scrolling_window` within `50_000` cells / `10_000` rows / `200` cols. | `test "result scrolling window holds thousands of rows within bounds"` |
| 12 | `qualified_overflow_uses_measured_general_and_custom_formats` | `src/result.rs` | `CalcValue.excel_overflow_number` formats identically through `plain`, `format_general`, and `formatted_text`. | `test "result qualified overflow uses measured general and custom formats"` |
| 13 | `every_picker_choice_formats_a_number_in_every_locale` | `src/result.rs` | All 28/22 `format_choices` format cleanly across `en-US`, `de-DE`, `fr-FR`, `en-ZA`, etc. | `test "result every picker choice formats number in every locale"` |
| 14 | `scalar_and_array_formats_share_the_cell_formatter` | `src/result.rs` | `formatted_view_windowed` formats scalar and every `ArrayWindow` cell identically. | `test "result scalar and array formats share cell formatter"` |

---

## 4. Intentional Blood-Native Structural Differences & Future Sync Rules

| Upstream Rust Pattern | BloodCell Equivalent | Future Sync Translation Rule |
|---|---|---|
| `calc_fml::assist::argument_spans` (WA1 delta) | `priv fn argument_spans` in `pkg/calc_formula_kernel/parts.blood` | Post-merge 1-line hook: replace body with `calc_fml.argument_spans(tree, call)` after Track A merges WA1 (`a9b172f4`). |
| `calc_fml::read_entry_text` / `calc_func::general_format` / `calc_func::cell_text_localized` | `calc_func.value_text_read_entry` / `calc_func.format_general` / `calc_func.format_cell_text_localized` | Explicit `needs { calc_soft87.Fpu }` / `needs { calc_soft87.Fpu, calc_func.Collation }` effect annotations. |
| `&mut dyn PartEvaluator` / `&(impl SheetNames + ?Sized)` | Monomorphized `trait PartEvaluator` / `calc_session_types.SheetNames` | Zero vtable overhead; any new trait method translates 1:1. |
| `pkg/calc_ffi/parts_entry.blood` (Campaign 1 subset) | Untouched Track A file | Post-merge cleanup in a future campaign can optionally delegate `calc_ffi/parts_entry.blood` to `pkg/calc_formula_kernel`. |
