# Campaign 3 Host Core — Phase B1 Rust ↔ BloodCell Maintenance Map (`c3_phase_b1`)

- **Status:** Patched for Critic B1 Re-Review — All 6 Blockers Addressed (Track B, Phase B1)
- **Synced Rust Baseline (`$DNACALC_ROOT`, strictly read-only):** `DnaCalc/DnaCalc` @ `a9b172f498785559a47d425cad347145cf8f7a57`
- **BloodCell Base Worktree (`BloodCell-wt-c3`, branch `campaign3/host-core`):** `68322b5644a58fb1d3e5a0166610d6c1763cb5b9`
- **Pinned External Rust Bridge Revisions:**
  - `DnaCalc/CalcVBA.git` @ `8f658e997e963073a7bb6821623e1382539bc5af` (`calcvba-office 0.1.2`, `default-features = false`)
  - `DnaCalc/CalcForms.git` @ `1a38c09ebfa8c53434222df1e7d23f168768550f` (`calcforms-designer 0.0.0`, `calcforms-formfile 0.0.0`)
- **Blood Toolchain:** `blood 0.0.30 (#b47e811c, store vintage #0a10e4f8)`
- **Companion Pre-Code Audit:** [`docs/design/c3_phase_b1-audit.md`](c3_phase_b1-audit.md)
- **Future Rust Sync Diff Command:**
  ```bash
  git -C "$DNACALC_ROOT" log a9b172f498785559a47d425cad347145cf8f7a57..HEAD -- \
    crates/calc-clock \
    crates/calc-uncertain \
    crates/calc-solver \
    crates/calc-xll-values \
    crates/calc-object-model \
    crates/calc-host/Cargo.toml \
    Cargo.lock
  ```

---

## 1. Complete Module-by-Module Mapping (`$DNACALC_ROOT` @ `a9b172f4` → BloodCell)

### 1.1 External Rust Bridges (`calcvba-office` & `calcforms`) — Wave W1-A

| Upstream Source | BloodCell Bridge / Package Files | Notes & C-ABI Surface |
|---|---|---|
| `CalcVBA@8f658e99` `crates/calcvba-office/src/{lib,directory,storage,compression,folder}.rs` (used via `calc-host/src/automation/{macro_code,macro_editor}.rs`) | `tools/bridges/calcvba-office-bridge/{Cargo.toml, Cargo.lock, stage.sh, src/lib.rs}`<br>`pkg/calc_vba_office_api/{package.blood, types.blood, service.blood, vba_office_api_tests.blood}`<br>`pkg/calc_vba_office_bridge/{package.blood, raw_ffi.blood, wire.blood, live.blood, bridge_tests.blood}` | Exact **5** localized global C-ABI symbols (`bc_vba_office_{buf_free, buf_copy, read_bin, apply_ops, form_files}`) via `stage.sh`; pure `VbaOfficeBridge` (`caps: []`) + Law S1 `CalcvbaOfficeRaw` / `Live`; `VbaModule.{code, attribute, host_document_type}` in pure Blood. |
| `CalcForms@1a38c09e` `crates/calcforms-{designer,formfile}` (used via `calc-host/src/automation/{form_design,macro_code}.rs`) | `tools/bridges/calcforms-bridge/{Cargo.toml, Cargo.lock, stage.sh, src/lib.rs}`<br>`pkg/calc_forms_api/{package.blood, types.blood, service.blood, forms_api_tests.blood}`<br>`pkg/calc_forms_bridge/{package.blood, raw_ffi.blood, wire.blood, live.blood, bridge_tests.blood}` | Exact **8** localized global C-ABI symbols (`bc_forms_{buf_free, buf_copy, blank, open, apply, set_header, describe_form, describe_control}`) via `stage.sh`; pure `FormsBridge` (`caps: []`) + Law S1 `CalcformsRaw` / `Live`; `FormControlKind.{class_name, library, is_check, has_font}` in pure Blood. |

### 1.2 `crates/calc-clock` (2 files, 344 LOC) → `pkg/calc_clock` — Wave W1-B

| # | Upstream Rust File | LOC | BloodCell File (`pkg/calc_clock/`) | Structural Mapping |
|---:|---|---:|---|---|
| 1 | `crates/calc-clock/src/lib.rs` | 172 | `duration.blood` + `controls.blood` | `ClockDuration { secs: u64, nanos: u32 }` (Bucket 2 full-range duration), `PROG_ID`, `Controls`, `Ticker`, localized `RUNNING`/`PAUSED` tables. |
| 2 | `crates/calc-clock/src/server.rs` | 172 | `server.blood` | `Update`, `Server` backed by `std.BTreeMap<str, ClockModel>` & `std.BTreeMap<i32, ClockTopic>`. |
| — | `lib.rs` + `server.rs` `#[test]` modules | *(5 tests)* | `clock_tests.blood` | All 5 upstream tests ported 1:1. |

### 1.3 `crates/calc-uncertain` (1 file, 271 LOC) → `pkg/calc_uncertain` — Wave W1-B

| # | Upstream Rust File | LOC | BloodCell File (`pkg/calc_uncertain/`) | Structural Mapping |
|---:|---|---:|---|---|
| 1 | `libm-0.2.16/src/math/log.rs` (dep of `calc-uncertain`) | 119 *(~40 exec)* | `fdlibm_log.blood` | Exact 40-line SunPro/FreeBSD `e_log` (`LN2_HI`, `LN2_LO`, `LG1..LG7`, no FMA, zero `libm`). |
| 2 | `crates/calc-uncertain/src/lib.rs` | 271 | `uncertain.blood` | `FUNCTION`, `DESCRIPTION`, `ARGUMENTS`, `Range`, `Given<E>`, `Fault<E>`, `Call`, FNV-1a/SplitMix64/LHS-100 (`std.text.is_whitespace`, `std.text.lower_char` + `U+0130` 2-scalar expansion, `std.text.push_f64_shortest_compact` + plain-decimal helper), Wichura AS 241 using `std.f64.sqrt` + `fdlibm_log`. |
| — | `lib.rs` `#[test]` module | *(6 tests)* | `uncertain_tests.blood` | All 6 upstream tests including all 4 bit-exact `f64::to_bits()` witnesses. |

### 1.4 `crates/calc-solver` (2 src + 1 test, 674 LOC) → `pkg/calc_solver` — Wave W1-B

| # | Upstream Rust File | LOC | BloodCell File (`pkg/calc_solver/`) | Structural Mapping |
|---:|---|---:|---|---|
| 1 | `crates/calc-solver/src/lib.rs` | 174 | `types.blood` | `Problem`, `Aim`, `Variable`, `Constraint`, `Term`, `Relation`, `trait SolverModel`, `Linear`, `Options`, `Outcome`, `End`, `Best`, `Problem.tried`, `solve`. |
| 2 | `crates/calc-solver/src/linear.rs` + `microlp =0.9.0` | 182 *(+ `microlp`)* | `simplex.blood` + `mip.blood` + `linear.blood` | Pure-Blood Ruiz equilibration + Bounded-Variable Revised Primal/Dual Simplex (CSC + dense LU + Harris/Bland) + Branch-and-Bound MILP + two-pass confirmation + `std.time.Timer` (`needs { std.sys.Clock }`; library `caps: []`, `test_caps: [.Clock]`). |
| 3 | `crates/calc-solver/tests/linear.rs` | 318 *(8 tests)* | `solver_tests.blood` | All 8 integration tests ported 1:1 (incl. 3,000 xorshift64 LP/MILP, 30-var subset-sum stop/limit, 40×60 transport LP). |

### 1.5 `crates/calc-xll-values` (12 files, 2,055 LOC) → `pkg/calc_xll_values` — Wave W2-A

| # | Upstream Rust File | LOC | BloodCell File (`pkg/calc_xll_values/`) | Structural Mapping |
|---:|---|---:|---|---|
| 1 | `src/lib.rs` | 27 | *(flat `namespace calc_xll_values`)* | All files share `namespace calc_xll_values` (no re-export boilerplate needed). |
| 2 | `src/numbers.rs` | 103 | `numbers.blood` | XLOPER12 type bits, callback status codes, flags, `XLF_*`/`XLC_*`/`XL_*`, `XL_DNA_*`, `UNCALCED_RETURN`, shared `xml_escape_attr`. |
| 3 | `src/commands.rs` | 104 | `commands.blood` | Sorted **403-entry** (`0..=808`) `COMMANDS` table + binary-search `command_name`. |
| 4 | `src/signature.rs` | 226 | `signature.blood` | `XllType` (28 variants), `XllSignature`, `XllSignature.parse`. |
| 5 | `src/workbook.rs` | 68 | `workbook.blood` | `no_panes`, `service XllReadingEnv`, `service AddinNames`, `AddinNameMap`, `service MacroWorkbook`, `service MacroInfoContext`. |
| 6 | `src/values.rs` | 496 | `values.blood` | `SheetMap`, `error_number`, `error_operand_code`, `rectangle`, `sheet_by_name`, `Coerced`, `coerce_mask`, `coerce`, `xll_read_number_text` *(68322b5 adapter)*, `whole_argument`, `worksheet_value`, `numeric`, `LATER_WORKSHEET_FUNCTIONS` (112), `worksheet_name`, `normalize_return`. |
| 7 | `src/function_info.rs` | 145 | `function_info.blood` | `FUNCTION_INFO_NAMESPACE`, `function_info_file`, `help_topic`, `function_info` (via `calc_xml.XmlReader`), `function_info_rows`. |
| 8 | `src/registration.rs` | 87 | `registration.blood` | `RegistrationDocs`, `RegistrationDocs.descriptor` *(uses `std.Default.default()` for forward-compat with Track A `hidden: bool`)*, `registration_docs` (PyXLL `.#` trimming). |
| 9 | `src/information.rs` | 76 | `information.blood` | `INFORMATION` (25 entries), `is_information`, `too_many_arguments`, `information(...)` (`GET.WORKSPACE` 2/44 + `MacroWorkbook`/`MacroInfoContext`). |
| 10 | `src/nowhere.rs` | 76 | `nowhere.blood` | `leads_nowhere`, `may_lead_nowhere`, `is_address`. |
| 11 | `src/toolbars.rs` | 298 | `toolbars.blood` | `XLF_*_TOOLBAR`/`XLC_SHOW_TOOLBAR`, `OWN` (19 built-ins), `Toolbars` state machine & gap-carry quirk. |
| 12 | `src/ribbon.rs` | 349 | `ribbon.blood` | `XLF_ADD_MENU`..`XLF_GET_BAR` (8 consts), `RibbonText`, `AddinRibbon`, `is_menu_function`. |
| — | All 6 `#[test]` modules | *(11 tests)* | `xll_values_tests.blood` | All 11 upstream unit tests + edge-case tests. |

### 1.6 `crates/calc-object-model` (18 crate `.rs` + 3 test `.rs` + 10 assets) → `pkg/calc_object_model` — Wave W1-C & W2-B

| # | Upstream Rust File / Asset | LOC / Size | Wave | BloodCell File (`pkg/calc_object_model/`) | Structural Mapping |
|---:|---|---:|---|---|---|
| 1 | `descriptor/*.json` (9 files) | 4,557,889 B raw | W1-C | `descriptor_bundle.blood` | Mechanically generated raw-deflate chunks (`201,020 B` deflate-9, `<= 16 KiB` slices) + `descriptor_bundled_json_parts()` via `std.compress.deflate.inflate_raw`. |
| 2 | `data/command-bars.tsv` | 84,638 B raw | W1-C | `command_bars_data.blood` | Mechanically generated raw-deflate chunks (`17,370 B` deflate-9) + `command_bars_bundled_tsv()`. |
| 3 | `src/lib.rs` | 57 | W1-C | *(flat `namespace calc_object_model`)* | Flat package namespace. |
| 4 | `build.rs` | 10 | W2-B | `descriptor_tests.blood` | Replaced by bundle parse + live `$DNACALC_ROOT` byte-for-byte anti-drift test. |
| 5 | `src/descriptor.rs` | 864 | W1-C | `descriptor.blood` | `Descriptor`, `InterfaceId`, `TypeInfo`, `Member`, `Param`, `TypeRef`, `Guid`, `Capability` (14), `Need` (31), `direct_members`, `reach`/`needs` overlays, `MemberIndex` (explicit value, no `OnceLock`). |
| 6 | `src/object.rs` | 1,066 | W1-C | `object.blood` | `ObjectRef`, `ObjectKey` (**38** incl. `Note`), `ReportItem` (**108** incl. `ListRow`, `Scenario`), **25** supporting key enums in `object.rs` (+ `RangeAxis` moved here from `geometry.rs` = **26** supporting enums total to eliminate cycle). |
| 7 | `src/value.rs` | 112 | W1-C | `value.blood` | `AutoValue` (15), `AutoArrayShape`, `AutoArray` (`std.Box<AutoArray>`). |
| 8 | `src/file_dialog.rs` | 62 | W1-C | `file_dialog.blood` | `FileType`, `FileDialog`, `file_types`. |
| 9 | `src/model.rs` | 366 | W1-C | `model.blood` | `Call`, `AutoError` (7), `service ObjectModel` (**12** methods incl. `released` & `record_refusal`; only `command_bars()` decoupled to `CommandBarsAccess` to break cycle), `Handlers`, `coverage`. |
| 10 | `src/events.rs` | 38 | W1-C | `events.blood` | `service EventSource` (`raise`, `raise_with_cancel`). |
| 11 | `src/sheet_controls.rs` | 13 | W1-C | `sheet_controls.blood` | `service SheetControlHost` (`create`, `object`, `end`). |
| 12 | `src/policy.rs` | 331 | W1-C | `policy.blood` | Re-exports/uses `calc_fml.MacroSecurity`; `Provision` (7), `HostKind` (7 + 31×7 matrix + `std.os.target()`), `HostProfile`, `Unavailable`, `check_availability`, `PolicyAudit`, `PolicyChecker`. |
| 13 | `src/geometry.rs` | 578 | W1-C | `geometry.blood` | `ReferenceStyle`, `AddressOptions`, `boolean`, `flag`, `type_mismatch`, `bad_count`, `address`, `address_of_view`, `address_default`, `union`, `row`, `column`, `count`, `count_value`, `text_number`, `integer` (`std.f64.round_ties_even`), `item`, `offset`, `resize`, `entire_row`, `entire_column`. |
| 14 | `src/classes.rs` | 144 | W1-C | `classes.blood` | `ClassEntry`, `ActivationError`, `ClassTable` (`standard` registering `Excel.Application`). |
| 15 | `src/profile.rs` | 122 | W1-C | `profile.blood` | `service ApplicationHost` (15 methods). |
| 16 | `src/profile/worksheet_function.rs` | 258 | W1-C | `worksheet_function.blood` | `wf_register`, `catalogue_name`, `wf_dispatch(through_application: bool)` (no `thread_local!`), `function_result`, `catalogue_call`, `to_calc`, `from_calc`. |
| 17 | `src/profile/values_only.rs` | 413 | W2-B | `values_only.blood` | `object()`, `ValuesOnly` (44+ app/Book1/Range handlers + 420 `WorksheetFunction` members + `PolicyChecker`). |
| 18 | `src/command_bars.rs` | 1,680 | W2-B | `command_bars.blood` | `CommandBars` state machine + `service CommandBarsAccess`, `SelectedCellFilter`, `Menu`, `PopupMenu`, `MenuItem`, `ShortcutMenu`, `TurnedEntry`, `plain_caption` (208 bars, 3,142 controls). |
| 19 | `src/addin_calls.rs` | 405 | W2-B | `addin_calls.blood` | `AddinObjects`, `service AddinMessageHost`, `xlDnaObject` wire protocol & RLE type-letter packing. |
| 20 | `src/addin_events.rs` | 293 | W2-B | `addin_events.blood` | `EVENTS` (5 interfaces), `asks`, `service AddinCommandRunner`, `Listeners`, `AddinEvents`. |
| 21 | `tests/{integration,descriptor}.rs` + `descriptor.rs::guide_tests` | 152 | W2-B | `descriptor_tests.blood` | 6 `descriptor.rs` tests + `guide_tests` (`$DNACALC_ROOT/docs/user/macros.md`) + **live `$DNACALC_ROOT` byte-for-byte anti-drift bundle check**. |
| 22 | `tests/profiles.rs` + unit tests (`classes`, `command_bars`, `file_dialog`) | 994 | W2-B | `object_model_tests.blood` | All 19 `profiles.rs` tests (incl. live `$DNACALC_ROOT` E11 trace) + 5 `command_bars` + 2 `classes` + 1 `file_dialog` + `addin_calls`/`addin_events` tests. |

*(Non-Rust `crates/calc-object-model/{cpp/,dotnet/}` Windows COM/CLR interop files are excluded — not compiled by the Rust crate.)*

---

## 2. Complete 1:1 Upstream Test Mapping (`64/64` Crate Tests + Bridge & Anti-Drift Tests)

### 2.1 `pkg/calc_clock/clock_tests.blood` (`5/5`)

| # | Upstream Rust Test (`crates/calc-clock`) | BloodCell Test Name |
|---:|---|---|
| 1 | `src/lib.rs::arguments_have_defaults_and_wrong_ones_are_refused` | `test_arguments_have_defaults_and_wrong_ones_are_refused` |
| 2 | `src/lib.rs::it_counts_one_at_a_time_and_only_for_a_ready_workbook` | `test_it_counts_one_at_a_time_and_only_for_a_ready_workbook` |
| 3 | `src/server.rs::a_slow_excel_gets_every_tick` | `test_a_slow_excel_gets_every_tick` |
| 4 | `src/server.rs::a_model_keeps_its_tick_when_its_arguments_change_in_either_order` | `test_a_model_keeps_its_tick_when_its_arguments_change_in_either_order` |
| 5 | `src/server.rs::a_second_formula_that_takes_the_model_leaves_an_error_in_the_first` | `test_a_second_formula_that_takes_the_model_leaves_an_error_in_the_first` |

### 2.2 `pkg/calc_uncertain/uncertain_tests.blood` (`6/6`)

| # | Upstream Rust Test (`crates/calc-uncertain/src/lib.rs`) | BloodCell Test Name |
|---:|---|---|
| 1 | `the_normal_distribution_is_that_of_the_tables` | `test_the_normal_distribution_is_that_of_the_tables` |
| 2 | `a_tenth_of_the_worlds_is_below_low_and_a_tenth_above_high` | `test_a_tenth_of_the_worlds_is_below_low_and_a_tenth_above_high` |
| 3 | `each_hundred_runs_has_one_value_in_every_hundredth` | `test_each_hundred_runs_has_one_value_in_every_hundredth` |
| 4 | `one_name_moves_together_and_two_names_apart` | `test_one_name_moves_together_and_two_names_apart` |
| 5 | `a_range_keeps_its_sign_and_its_order` | `test_a_range_keeps_its_sign_and_its_order` |
| 6 | `the_answers_stay_the_same_to_the_last_bit` *(4 exact `u64` bit witnesses)* | `test_the_answers_stay_the_same_to_the_last_bit` |

### 2.3 `pkg/calc_solver/solver_tests.blood` (`8/8`)

| # | Upstream Rust Test (`crates/calc-solver/tests/linear.rs`) | BloodCell Test Name |
|---:|---|---|
| 1 | `known_answers` | `test_known_answers` |
| 2 | `whole_numbers` | `test_whole_numbers` |
| 3 | `a_value_to_reach_and_no_objective` | `test_a_value_to_reach_and_no_objective` |
| 4 | `no_answer_says_why` | `test_no_answer_says_why` |
| 5 | `limits_at_the_edges` | `test_limits_at_the_edges` |
| 6 | `small_models_match_trying_everything` *(3,000 random LP/MILP)* | `test_small_models_match_trying_everything` |
| 7 | `a_search_can_be_stopped_and_limited` *(30-var subset-sum)* | `test_a_search_can_be_stopped_and_limited` |
| 8 | `a_search_of_many_turns_finds_the_best` *(40×60 transport LP)* | `test_a_search_of_many_turns_finds_the_best` |

### 2.4 `pkg/calc_xll_values/xll_values_tests.blood` (`11/11`)

| # | Upstream Rust Test (`crates/calc-xll-values/src/`) | BloodCell Test Name |
|---:|---|---|
| 1 | `values.rs::encode_and_decode_round_trip_and_reject_out_of_range_handles` | `test_sheet_map_round_trip_and_out_of_range` |
| 2 | `values.rs::text_becomes_a_number_in_the_language_and_the_year_of_the_calculation` | `test_text_becomes_a_number_in_language_and_year` |
| 3 | `signature.rs::x0_observed_signatures_and_invalid_combinations` | `test_x0_observed_signatures_and_invalid_combinations` |
| 4 | `function_info.rs::the_xml_document_describes_functions_and_their_arguments` | `test_function_info_xml_describes_functions_and_args` |
| 5 | `function_info.rs::the_worksheet_describes_functions_by_row` | `test_function_info_worksheet_describes_by_row` |
| 6 | `function_info.rs::the_file_stands_beside_the_add_in` | `test_function_info_file_stands_beside_addin` |
| 7 | `nowhere.rs::an_address_is_told_from_other_expressions` | `test_an_address_is_told_from_other_expressions` |
| 8 | `ribbon.rs::menus_come_and_go_as_excel_dna_asks_for_them` | `test_menus_come_and_go_as_excel_dna_asks_for_them` |
| 9 | `ribbon.rs::a_menu_goes_within_a_menu` | `test_a_menu_goes_within_a_menu` |
| 10 | `ribbon.rs::an_add_in_hears_what_the_person_did_in_order` | `test_an_addin_hears_what_the_person_did_in_order` |
| 11 | `toolbars.rs::a_toolbar_answers_as_excel_does` | `test_a_toolbar_answers_as_excel_does` |

### 2.5 `pkg/calc_object_model/{descriptor_tests,object_model_tests}.blood` (`34/34` + Anti-Drift)

| # | Upstream Rust Test (`crates/calc-object-model`) | BloodCell File & Test Name |
|---:|---|---|
| 1 | `src/descriptor.rs::the_help_page_lists_what_guarded_allows` | `descriptor_tests.blood::test_the_help_page_lists_what_guarded_allows` |
| 2 | `tests/descriptor.rs::application_slots_and_dispids_match_the_measured_layout` | `descriptor_tests.blood::test_application_slots_and_dispids_match_measured_layout` |
| 3 | `tests/descriptor.rs::range_and_events_are_dispinterfaces` | `descriptor_tests.blood::test_range_and_events_are_dispinterfaces` |
| 4 | `tests/descriptor.rs::office_types_resolve_by_qualified_name_and_through_their_bases` | `descriptor_tests.blood::test_office_types_resolve_by_qualified_name_and_bases` |
| 5 | `tests/descriptor.rs::descriptor_reach_overlay_resolves_every_entry` | `descriptor_tests.blood::test_descriptor_reach_overlay_resolves_every_entry` |
| 6 | `tests/descriptor.rs::dc_9x1fr_c_api_commands_declare_reach_and_needs` | `descriptor_tests.blood::test_dc_9x1fr_c_api_commands_declare_reach_and_needs` |
| 7 | `tests/descriptor.rs::dc_9x1fr_c_api_functions_distinguish_path_and_locale_items` | `descriptor_tests.blood::test_dc_9x1fr_c_api_functions_distinguish_path_and_locale` |
| + | *(BloodCell anti-drift oracle check)* | `descriptor_tests.blood::test_bundled_assets_match_live_dnacalc_root` |
| 8 | `src/file_dialog.rs::a_filter_is_pairs_of_a_label_and_its_patterns` | `object_model_tests.blood::test_file_dialog_filter_pairs` |
| 9 | `src/classes.rs::standard_table_activates_excel_application_by_progid_and_clsid` | `object_model_tests.blood::test_standard_table_activates_excel_application` |
| 10 | `src/classes.rs::a_factory_refusal_is_the_activation_error` | `object_model_tests.blood::test_factory_refusal_is_activation_error` |
| 11 | `src/command_bars.rs::addin_compatibility_find_control_keeps_order_and_filters_tag_type_and_visibility` | `object_model_tests.blood::test_command_bars_find_control_order_and_filters` |
| 12 | `src/command_bars.rs::popup_bar_keeps_its_controls_out_of_the_persistent_menu` | `object_model_tests.blood::test_command_bars_popup_keeps_controls_out` |
| 13 | `src/command_bars.rs::addin_compatibility_built_in_menus_host_commands_without_displaying_builtin_items` | `object_model_tests.blood::test_command_bars_builtin_menus_host_commands` |
| 14 | `src/command_bars.rs::addin_menu_buttons_keep_a_style_and_both_menu_bars_exist` | `object_model_tests.blood::test_command_bars_menu_buttons_style_and_both_bars` |
| 15 | `src/command_bars.rs::shortcut_menus_turn_off_and_the_active_menu_bar_is_the_worksheets` | `object_model_tests.blood::test_command_bars_shortcut_menus_and_active_bar` |
| 16 | `tests/profiles.rs::values_only_forwards_each_projected_refusal_once_to_its_host` | `object_model_tests.blood::test_values_only_forwards_each_projected_refusal_once` |
| 17 | `tests/profiles.rs::address_flags_multi_area_external_and_absolute_r1c1` | `object_model_tests.blood::test_address_flags_multi_area_external_and_absolute_r1c1` |
| 18 | `tests/profiles.rs::measured_relative_r1c1_uses_a1_origin_or_relative_to_and_omits_zero_offsets` | `object_model_tests.blood::test_measured_relative_r1c1_origin_and_zero_offsets` |
| 19 | `tests/profiles.rs::union_preserves_order_multiplicity_and_first_area_views` | `object_model_tests.blood::test_union_preserves_order_multiplicity_and_views` |
| 20 | `tests/profiles.rs::measured_union_drops_an_identical_area_and_merges_adjacent_same_width` | `object_model_tests.blood::test_measured_union_drops_duplicate_and_merges_adjacent` |
| 21 | `tests/profiles.rs::relative_addresses_match_the_retained_excel_e11_trace` | `object_model_tests.blood::test_relative_addresses_match_retained_excel_e11_trace` |
| 22 | `tests/profiles.rs::cross_sheet_union_is_excel_1004_and_large_count_is_double` | `object_model_tests.blood::test_cross_sheet_union_is_1004_and_large_count_double` |
| 23 | `tests/profiles.rs::values_only_application_uses_host_and_descriptor_handlers` | `object_model_tests.blood::test_values_only_application_uses_host_and_descriptor` |
| 24 | `tests/profiles.rs::application_quit_asks_the_host_to_quit` | `object_model_tests.blood::test_application_quit_asks_host_to_quit` |
| 25 | `tests/profiles.rs::application_visible_and_user_control_reach_the_host` | `object_model_tests.blood::test_application_visible_and_user_control_reach_host` |
| 26 | `tests/profiles.rs::automation_security_is_a_values_only_descriptor_member` | `object_model_tests.blood::test_automation_security_is_values_only_member` |
| 27 | `tests/profiles.rs::values_only_preserves_book1_shell_and_uniform_workbook_refusals` | `object_model_tests.blood::test_values_only_preserves_book1_and_refusals` |
| 28 | `tests/profiles.rs::values_only_window_parent_is_the_book1_workbook` | `object_model_tests.blood::test_values_only_window_parent_is_book1` |
| 29 | `tests/profiles.rs::worksheet_functions_share_the_catalogue_for_scalars_arrays_and_dotted_names` | `object_model_tests.blood::test_worksheet_functions_share_catalogue` |
| 30 | `tests/profiles.rs::worksheet_function_errors_are_1004_with_explicitly_unmeasured_e7_description` | `object_model_tests.blood::test_worksheet_function_errors_are_1004_e7` |
| 31 | `tests/profiles.rs::values_only_descriptor_coverage_lists_every_registered_member` | `object_model_tests.blood::test_values_only_descriptor_coverage_lists_every_member` |
| 32 | `tests/profiles.rs::values_only_inline_ranges_have_no_geometry_path_without_a_workbook` | `object_model_tests.blood::test_values_only_inline_ranges_have_no_geometry_path` |
| 33 | `tests/profiles.rs::values_only_checks_local_host_availability_before_not_modelled` | `object_model_tests.blood::test_values_only_checks_local_availability_first` |
| 34 | `tests/profiles.rs::values_only_respects_all_seven_host_profiles` | `object_model_tests.blood::test_values_only_respects_all_seven_host_profiles` |

### 2.6 Isolated Bridge Verification Tests (Wave W1-A)

- **`tools/bridges/calcvba-office-bridge/src/lib.rs` (`cargo test`):** NULL/0-len/corrupt-wire/invalid-UTF-8/depth-128 refusal (`STATUS_BAD_INPUT=5`), `read_bin` locked vs execution fallback, `apply_ops` round-trip (`PutModule`, `SetModuleSource`, `RenameModule`, `RemoveModule`, `PutForm`, `SetProperties`, `AddReference`, `RemoveReference`), `form_files`.
- **`pkg/calc_vba_office_api/vba_office_api_tests.blood`:** Pure `VbaModule.{code, attribute, host_document_type}`, `Null` & `Mock` layers (`caps: []`).
- **`pkg/calc_vba_office_bridge/bridge_tests.blood`:** Full Blood ↔ Rust round-trip via `provide { CalcvbaOfficeRaw, Live }` including live `$DNACALC_ROOT` `.xlsm`/`.xls` VBA binaries, locked-project fallback, and hostile wire rejection.
- **`tools/bridges/calcforms-bridge/src/lib.rs` (`cargo test`):** NULL/0-len/invalid-JSON/depth-128 refusal, `blank` → `apply` (all 11 designer ops) → `set_header` → `open` → `describe_form` / `describe_control` (present & missing node → status `2`).
- **`pkg/calc_forms_api/forms_api_tests.blood`:** Pure `FormControlKind.{class_name, library, is_check, has_font}`, `Null` & `Mock` layers (`caps: []`).
- **`pkg/calc_forms_bridge/bridge_tests.blood`:** Full Blood ↔ Rust round-trip via `provide { CalcformsRaw, Live }` covering `blank`, `apply` (controls, nested Frame/MultiPage/TabStrip, pages), `set_header`, `open`, `describe_form`, `describe_control`, and malformed `.frm`/`.frx` error fidelity.

---

## 3. Intentional Blood-Native Upgrades & Temporary `68322b5` Adapters

### 3.1 Intentional Blood-Native Structural Differences (Bucket 2 / Bucket 3)

| Rust Mechanism | BloodCell Replacement | Sync Translation Rule |
|---|---|---|
| Mutable `calcvba_office::Project` & `calcforms_formfile::FormFile` | Stateless `pub shareable service VbaOfficeBridge` (`VbaOfficeOp` replay) & `pub shareable service FormsBridge` (`(frm, frx, project)`) | Any new `calc-host` call on `Project` adds an algebraic `VbaOfficeOp` variant; any new `FormFile` query adds a stateless method on `FormsBridge`. Retired cleanly in Campaign 5. |
| `std::time::Duration` (`calc-clock`) | `ClockDuration { secs: u64, nanos: u32 }` | Exact range equivalence to Rust `Duration` without Blood `std.time.Duration` `i64` ns overflow. |
| `libm = "0.2"` (`calc-uncertain`) | `std.f64.sqrt` + 40-line `fdlibm_log.blood` | Zero external `libm`; 0-ULP identical to `libm 0.2.16`. |
| `microlp = "=0.9.0"` + `web-time` (`calc-solver`) | Pure-Blood Ruiz + Bounded-Variable Revised Primal/Dual Simplex + Branch-and-Bound + `std.sys.Clock` | Preserves 100% of `calc-solver`'s external contract (`Problem`, `Options`, `Outcome`, `End`, `Best`) with zero FFI. |
| `OnceLock<Descriptor>`, `thread_local!`, `Rc<RefCell<...>>`, `ObjectModel::command_bars(&self)` | Immutable `Descriptor` value, explicit `through_application: bool`, compile-time `service`s, standalone `CommandBars` + `service CommandBarsAccess` | Zero globals, zero TLS, zero `RefCell` runtime borrow panics, zero `model.blood <-> command_bars.blood` cycle. |
| `include_bytes!` (`descriptor/*.json`, `command-bars.tsv`) | Chunked raw-deflate `.rodata` arrays inflated via `std.compress.deflate.inflate_raw` + live `$DNACALC_ROOT` byte-for-byte anti-drift test | Whenever `$DNACALC_ROOT` updates any JSON/TSV asset, the anti-drift test fails immediately; re-run the generator script to refresh the two bundle files. |

### 3.2 Temporary `68322b5` Compatibility Adapters (Strictly Inside `pkg/calc_xll_values`)

1. **`CallableDescriptor` construction (`pkg/calc_xll_values/registration.blood`):** Uses `let d: calc_fml.CallableDescriptor = std.Default.default()` + field assignment for the 9 existing fields. **Sync note:** Automatically stays valid and sets `hidden = false` with zero edits as soon as Track A merges WA1 (`pub hidden: bool = false`).
2. **`xll_read_number_text` (`pkg/calc_xll_values/values.blood`):** Local 10-line wrapper returning `Result<Option<f64>, ()>` matching `calc_func::read_number_text` 1:1 (`Unread.Rejected -> .Ok(.None)`, `Unread.NotModelled | profile == .None -> .Err(())` → `"dc-snz.2: xlCoerce text parsing is not modelled"`), calling `calc_func.ReadContext.new` + `calc_func.value_text_read_entry`. **Sync note:** Identical 3-way semantics; can optionally delegate after Track A merges WA1.
3. **`MacroWorkbook` / `MacroInfoContext` / `AddinNames` (`pkg/calc_xll_values/workbook.blood`):** Compile-time Blood services replacing Rust's `dyn MacroWorkbook` / `dyn UserFunctionContext`. **Sync note:** Permanent Blood-idiomatic design; `pkg/calc_host` provides concrete layers in Phase B2.

---

## 4. Exact Phase B1 Build, Verification & Exit-Gate Commands

All commands run in `/home/antigravity/DnaCalc/BloodCell-wt-c3` with `export PATH="/home/antigravity/.blood/bin:$PATH"` and `DNACALC_ROOT=/home/antigravity/DnaCalc/DnaCalc` (read-only):

### 4.1 Bulk-Edit Inner Loop (100% Unlocked Parallel)
```bash
blood check pkg/<active> --all-errors
blood lint pkg/<active>
```

### 4.2 Bridge Staticlib Build, Symbol Localization & Atomic Staging (Serialized via Global Lock)
```bash
# Always build and stage via stage.sh so gitignored vendor/lib/lib*.a archives
# localize all non-ABI Rust std/alloc/core symbols (exact 5 bc_vba_office_* and
# exact 8 bc_forms_* global defined symbols), enabling clean multi-bridge co-linking
# in tools/parity-gate and Phase B2 (pkg/calc_host).
# Each stage.sh strips mold linker env vars, uses target/rust-bridges + sccache,
# tries --offline first (falling back online if Cargo.lock deps aren't cached),
# verifies nm -g --defined-only (fail-closed), and atomically stages regular files.
flock -o /tmp/bloodcell-build.lock bash -c '
  ./tools/bridges/calcvba-office-bridge/stage.sh
  ./tools/bridges/calcforms-bridge/stage.sh
  unset CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS
  export RUSTC_WRAPPER=sccache
  export CARGO_TARGET_DIR=/home/antigravity/DnaCalc/BloodCell-wt-c3/target/rust-bridges
  cargo test --manifest-path tools/bridges/calcvba-office-bridge/Cargo.toml
  cargo test --manifest-path tools/bridges/calcforms-bridge/Cargo.toml
'
# Verify exact 5 / 8 global defined symbols in staged regular .a files (NEVER symlinks):
#   nm -g --defined-only pkg/calc_vba_office_bridge/vendor/lib/libcalcvba_office_bridge.a  # exact 5 bc_vba_office_*
#   nm -g --defined-only pkg/calc_forms_bridge/vendor/lib/libcalcforms_bridge.a            # exact 8 bc_forms_*
```

### 4.3 Phase B1 Uncached Exit Gate (Run ONCE via Gate Reviewer Under Global Lock)
```bash
flock /tmp/bloodcell-build.lock bash -c '
  export PATH="/home/antigravity/.blood/bin:$PATH"
  export DNACALC_ROOT=/home/antigravity/DnaCalc/DnaCalc
  export BLOOD_NO_VERDICT_CACHE=1
  blood check --all-errors \
    pkg/calc_vba_office_api pkg/calc_vba_office_bridge \
    pkg/calc_forms_api pkg/calc_forms_bridge \
    pkg/calc_clock pkg/calc_uncertain pkg/calc_solver \
    pkg/calc_xll_values pkg/calc_object_model
  blood lint \
    pkg/calc_vba_office_api pkg/calc_vba_office_bridge \
    pkg/calc_forms_api pkg/calc_forms_bridge \
    pkg/calc_clock pkg/calc_uncertain pkg/calc_solver \
    pkg/calc_xll_values pkg/calc_object_model
  blood test --release \
    pkg/calc_vba_office_api pkg/calc_vba_office_bridge \
    pkg/calc_forms_api pkg/calc_forms_bridge \
    pkg/calc_clock pkg/calc_uncertain pkg/calc_solver \
    pkg/calc_xll_values pkg/calc_object_model
  blood test --engine vm \
    pkg/calc_vba_office_api pkg/calc_forms_api \
    pkg/calc_clock pkg/calc_uncertain pkg/calc_solver \
    pkg/calc_xll_values
'
```
- **Purity & Hygiene Gate Assertions:**
  - `rg '\bunsafe\b|std\.Unsafe' pkg/calc_{vba_office_api,vba_office_bridge,forms_api,forms_bridge,clock,uncertain,solver,xll_values,object_model}/` → `0` hits.
  - All 7 pure packages declare `caps: []` and contain `0` `ffi` blocks and `0` `libm` dependencies.
  - `git -C /home/antigravity/DnaCalc/DnaCalc status --porcelain` → empty (`DNACALC_DIRTY=0`).
  - `git diff --name-only 68322b5..HEAD` touches **0** Track A or Track C files (only Phase B1 packages, bridges, `docs/design/c3_phase_b1-{audit,map}.md`, and `workspace.blood` scaffolded in Wave W0; root `.gitignore` stays untouched because line 6 already ignores `*.a`).
