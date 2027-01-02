# `calc_func` (Worksheet Function Bank & Catalogue) — Rust ↔ BloodCell Sync Map

- **Synced Rust Baseline:** `DnaCalc/DnaCalc` @ `a9b172f498785559a47d425cad347145cf8f7a57` (`master`, `2027-01-02`; synced from `df269046` / `487f6c21` / `278a68fb` / `77ec2d12`)
- **Blood Toolchain:** `v0.0.30`
- **Oracle Root Env Var:** `$DNACALC_ROOT` (default `../DnaCalc`; strictly read-only, never vendored)
- **BloodCell Package:** `pkg/calc_func` (`caps: []`, zero `unsafe`, zero FFI, WASM32-clean, `deps: [calc_value, calc_soft87, calc_syntax]`, `test_deps: [verify]`)
- **Status:** Approved, Implemented (Chunk 2), & Synced to `a9b172f4` (Work Area 1b Wave S1a **C1–C29 + C-CP**)
- **Diff command for future syncs:**
  ```bash
  git -C "$DNACALC_ROOT" log a9b172f498785559a47d425cad347145cf8f7a57..HEAD -- \
    crates/calc-catalogue \
    crates/calc-func \
    crates/calc-func/function-sweep.tsv
  ```

This map establishes an exact, zero-overlap, maintenance-ready correspondence between Rust `DnaCalc` (`crates/calc-catalogue` + `crates/calc-func`) and BloodCell (`pkg/calc_func` + `tools/parity_driver`) so future `git log a9b172f4..HEAD` updates translate cleanly.

---

## 1. Complete `549`-Entry Accounting Across All `36` Families (Zero Overlap)

### 1.1 Exact Inventory Reconciliation
- **Catalogue declarations (`DECLARATION_COUNT`):** **`549`** across **`36`** families (`35` in `FAMILIES` + `1` `unheld` `CODE = 325`):
  - **`532` named calls** matching `$DNACALC_ROOT/crates/calc-func/function-sweep.tsv` (`532` rows) **1-to-1** (sole spelling difference: `_EUROTOOL.EUROCONVERT` in catalogue vs `EUROCONVERT` in `function-sweep.tsv`):
    - **`522` `ticked`** (includes `CALL`, `REGISTER.ID`, `RTD`, `LET`, `LAMBDA`, `HAS`, `HASANY`, `HASALL`, `FLATTEN`, whose exact Excel/refusal semantics are held & verified)
    - **`4` `repair`** (all 4 implemented in Rust & 100% green on committed witnesses/captures: `ACCRINT`, `FORECAST.ETS.CONFINT`, `FORECAST.ETS.SEASONALITY`, `FORECAST.ETS.STAT`)
    - **`6` `deferred`** (`dc-mdn6p.23`: `JIS`, `COPILOT`, `DETECTLANGUAGE`, `PY`, `STOCKHISTORY`, `TRANSLATE`)
  - **`15` value/comparison/text operators** (`calc-catalogue/src/operators.rs`): `8` arithmetic (`+ - * / ^ unary- unary+ %`) + `6` comparison (`= <> < <= > >=`) + `1` text (`&`)
  - **`2` reference operators** (`calc-catalogue/src/unheld.rs`): `@` (`_xlfn.SINGLE`) and `#` (`_xlfn.ANCHORARRAY`)
  - **Plus `3` trim-reference operators** (`unheld::TRIM_REFERENCES`, separate from the `549` declarations): `".:"` (`_xlfn._TRO_LEADING`, mode `1`), `":."` (`_xlfn._TRO_TRAILING`, mode `2`), `".:."` (`_xlfn._TRO_ALL`, mode `3`)
- **Partition check:** `134 (Worker A) + 151 (Worker B) + 129 (Worker C) + 135 (Worker D) = 549` entries across `7 + 4 + 10 + 15 = 36` families (**0 overlap, 0 unassigned**).

### 1.2 All `36` Families, Exact `CODE`s & Worker Assignment

| Worker | Family Module | `CODE` | Entries | Kind / Notes |
|---|---|---:|---:|---|
| **A** | `arithmetic` | `1` | 8 | Operators (`+ - * / ^ unary- unary+ %`) |
| **A** | `rounding` | `6` | 15 | `ABS`, `SIGN`, `INT`, `TRUNC`, `ROUND`, `ROUNDUP`, `ROUNDDOWN`, `MROUND`, `CEILING`, `FLOOR`, `MOD`, `QUOTIENT`, `EVEN`, `ODD`, `ECMA.CEILING` |
| **A** | `math` | `100` | 52 | Trig/hyp/log/exp/sqrt/power/combinatorics/numerals/series + **`MDETERM`, `MINVERSE`, `MMULT`, `MUNIT`** |
| **A** | `rounding_more` | `101` | 5 | `CEILING.MATH`, `CEILING.PRECISE`, `FLOOR.MATH`, `FLOOR.PRECISE`, `ISO.CEILING` |
| **A** | `engineering` | `105` | 50 | Radix (`12`), Bit (`5`), Complex (`26`), Bessel (`4`), `DELTA`, `GESTEP`, `CONVERT` |
| **A** | `random` | `106` | 3 | `RAND`, `RANDBETWEEN`, **`RANDARRAY`** |
| **A** | `euro_tools` | `322` | 1 | `_EUROTOOL.EUROCONVERT` (add-in `EUROTOOL.XLAM`, export `EUROCONVERT`) |
| **A Subtotal** | **7 families** | — | **134** | `8` operators + `126` named calls |
| **B** | `aggregate` | `4` | 13 | `SUM`, `PRODUCT`, `SUMSQ`, `SUMPRODUCT`, `COUNT`, `COUNTA`, `COUNTBLANK`, `AVERAGE`, `AVERAGEA`, `MIN`, `MAX`, `MINA`, `MAXA` |
| **B** | `subtotal` | `102` | 2 | `SUBTOTAL`, `AGGREGATE` |
| **B** | `statistics` | `103` | 62 | Descriptive/order/rank/moments/paired/regression (`LINEST`/`LOGEST`/`TREND`/`GROWTH`) + `FORECAST.ETS*` (`4`, incl. 3 `repair`) |
| **B** | `distributions` | `104` | 74 | Normal/Log (`17`), Chi/F/T (`19`), Beta/Gamma/Weibull/Expon (`15`), Discrete (`11`), Error fn (`4`), Hypothesis tests (`8`) |
| **B Subtotal** | **4 families** | — | **151** | `151` named calls |
| **C** | `conditional` | `7` | 8 | `COUNTIF`, `COUNTIFS`, `SUMIF`, `SUMIFS`, `AVERAGEIF`, `AVERAGEIFS`, `MAXIFS`, `MINIFS` |
| **C** | `lookup` | `9` | 13 | `INDEX`, `MATCH`, `XMATCH`, `XLOOKUP`, `VLOOKUP`, `HLOOKUP`, `LOOKUP`, `CHOOSE`, `ROW`, `COLUMN`, `ROWS`, `COLUMNS`, `AREAS` |
| **C** | `offset` | `40` | 3 | `OFFSET`, `ISOMITTED`, `TRIMRANGE` |
| **C** | `dates` | `203` | 25 | `DATE`, `TIME`, `YEAR`, `MONTH`, `DAY`, `HOUR`, `MINUTE`, `SECOND`, `DAYS`, `DAYS360`, `DATEDIF`, `DATEVALUE`, `TIMEVALUE`, `EDATE`, `EOMONTH`, `WEEKDAY`, `WEEKNUM`, `ISOWEEKNUM`, `WORKDAY`, `WORKDAY.INTL`, `NETWORKDAYS`, `NETWORKDAYS.INTL`, `YEARFRAC`, `NOW`, `TODAY` |
| **C** | `financial` | `300` | 29 | TVM (`PV`..`EFFECT`), `CUMIPMT`/`CUMPRINC`, `IRR`/`XNPV`/`XIRR`, depreciation (`SLN`..`AMORDEGRC`), `DOLLARDE`/`DOLLARFR` |
| **C** | `bonds` | `301` | 26 | `PRICE`/`YIELD`/`DURATION`/`MDURATION`, `PRICEMAT`/`YIELDMAT`/`YIELDDISC`, `ACCRINT` (`repair`), `ACCRINTM`, `COUP*` (`6`), `DISC`/`INTRATE`/`RECEIVED`/`PRICEDISC`, `TBILL*` (`3`), `ODDF*`/`ODDL*` (`4`) |
| **C** | `arrays` | `310` | 16 | `SEQUENCE`, `FILTER`, `SORT`, `SORTBY`, `UNIQUE`, `TAKE`, `DROP`, `CHOOSEROWS`, `CHOOSECOLS`, `VSTACK`, `HSTACK`, `TOCOL`, `TOROW`, `WRAPROWS`, `WRAPCOLS`, `EXPAND` |
| **C** | `lambda_helpers` | `311` | 6 | `MAP`, `REDUCE`, `SCAN`, `BYROW`, `BYCOL`, `MAKEARRAY` |
| **C** | `group_pivot` | `320` | 1 | `PERCENTOF` |
| **C** | `grouping` | `321` | 2 | `GROUPBY`, `PIVOTBY` |
| **C Subtotal** | **10 families** | — | **129** | `129` named calls |
| **D** | `comparison` | `2` | 6 | Operators (`= <> < <= > >=`) |
| **D** | `text` | `3` | 1 | Operator (`&`) |
| **D** | `logical` | `5` | 7 | `IF` (lazy), `AND`, `OR`, `XOR`, `NOT`, `TRUE`, `FALSE` |
| **D** | `error_fallback` | `8` | 2 | `IFERROR` (lazy), `IFNA` (lazy) |
| **D** | `information` | `10` | 16 | `ISBLANK`, `ISERR`, `ISERROR`, `ISNA`, `ISNUMBER`, `ISTEXT`, `ISNONTEXT`, `ISLOGICAL`, `ISEVEN`, `ISODD`, `ISREF`, `ISFORMULA`, `TYPE`, `N`, `NA`, `ERROR.TYPE` |
| **D** | `reference_text` | `11` | 1 | `INDIRECT` |
| **D** | `text_functions` | `200` | 30 | `CHAR`, `CODE`, `UNICHAR`, `UNICODE`, `LEN*`, `LEFT*`, `RIGHT*`, `MID*`, `UPPER`, `LOWER`, `PROPER`, `TRIM`, `CLEAN`, `REPT`, `EXACT`, `FIND*`, `SEARCH*`, `REPLACE*`, `SUBSTITUTE`, `T`, `CONCATENATE`, `CONCAT`, `TEXTJOIN` |
| **D** | `logical_more` | `201` | 2 | `IFS`, `SWITCH` |
| **D** | `text_format` | `202` | 22 | `VALUE`, `TEXT`, `FIXED`, `DOLLAR`, `NUMBERVALUE`, `VALUETOTEXT`, `ARRAYTOTEXT`, `BAHTTEXT`, `ASC`, `DBCS`, `JIS` (`AbsentOnWindows`), `PHONETIC`, `TEXTBEFORE`, `TEXTAFTER`, `TEXTSPLIT`, `REGEX*` (`3`), `ENCODEURL`, `FILTERXML`, **`HYPERLINK`**, `USDOLLAR` |
| **D** | `host_facts` | `204` | 9 | `CELL`, `INFO`, `SHEET`, `SHEETS`, `FORMULATEXT`, `ADDRESS`, **`GETPIVOTDATA`**, **`TRANSPOSE`**, `FIELDVALUE` |
| **D** | `database` | `205` | 12 | `DAVERAGE`, `DCOUNT`, `DCOUNTA`, `DGET`, `DMAX`, `DMIN`, `DPRODUCT`, `DSTDEV`, `DSTDEVP`, `DSUM`, `DVAR`, `DVARP` |
| **D** | `fetching` | `323` | 2 | `WEBSERVICE`, `IMAGE` |
| **D** | `cube_functions` | `324` | 7 | `CUBEMEMBER`, `CUBEVALUE`, `CUBESET`, `CUBESETCOUNT`, `CUBERANKEDMEMBER`, `CUBEMEMBERPROPERTY`, `CUBEKPIMEMBER` |
| **D** | `unheld` | `325` | 16 | `CALL`, `REGISTER.ID`, `RTD`, `COPILOT`, `DETECTLANGUAGE`, `STOCKHISTORY`, `TRANSLATE`, `PY`, `LET`, `LAMBDA`, `HAS`, `HASANY`, `HASALL`, `FLATTEN`, `@`, `#` |
| **D** | `importing` | `326` | 2 | `IMPORTCSV`, `IMPORTTEXT` |
| **D Subtotal** | **15 families** | — | **135** | `7` operators + `2` ref ops (`@`/`#`) + `126` named calls |
| **Grand Total** | **36 families** | — | **549** | `532` named calls + `15` ops + `2` ref ops (`+ 3` trim-ref ops) |

### 1.3 Cross-Family Boundaries (Preventing Worker Overlap)
- **`MDETERM`, `MINVERSE`, `MMULT`, `MUNIT`** live in `math` (`CODE = 100`) -> **Worker A** (`math_matrix.blood`, `fam_math.blood`).
- **`TRANSPOSE`, `GETPIVOTDATA`** live in `host_facts` (`CODE = 204`) -> **Worker D** (`fam_host_facts.blood`).
- **`HYPERLINK`** lives in `text_format` (`CODE = 202`) -> **Worker D** (`fam_text_format.blood`).
- **`RANDARRAY`** lives in `random` (`CODE = 106`) -> **Worker A** (`fam_random.blood`).
- **`ported/misc_conversion_family.rs` split:** `convert_kernel` (`lines 140-972`) -> **Worker A** (`eng_convert.blood`); `bahttext_kernel` (`lines 5-138`) -> **Worker D** (`fam_text_format.blood`).

---

## 2. Exact Rust → BloodCell Module Mapping (`pkg/calc_func/*.blood`)

### 2.1 Wave B0 — Shared Foundation (Lands First, Partitioned Zero-Overlap Across B0-A / B0-B / B0-C)

| B0 Sub-Worker | BloodCell File (`pkg/calc_func/`) | Rust Source(s) (`$DNACALC_ROOT/crates/`) | Key Shared Interfaces Exported to Workers A–D |
|---|---|---|---|
| **B0-A** | `package.blood` (+ `workspace.blood`) | `calc-func/Cargo.toml`, `calc-catalogue/Cargo.toml` | `caps: []`, `deps: [calc_value, calc_soft87, calc_syntax]`, `test_deps: [verify]` |
| **B0-A** | `catalogue_types.blood` | `calc-catalogue/src/{declarations,arguments,file_call,host_reach,unheld,category}.rs` | `FunctionId`, `WorksheetDeclaration`, `EntryTraits`, `ParameterClass`, `EntryClass`, `ResultForm`, `ArgumentDemand`, `Availability`, `Implementation`, `TRIM_REFERENCES`, `TOOLPAK` (`105`), `AS_IS`, `ARRAY_RESULTS`, `ALWAYS_REFUSE_RANGES` |
| **B0-A** | `catalogue_data.blood`, `catalogue_file_tables.blood` | `calc-catalogue/src/{lib,registry,ported,operators,lifting,file_form_table,file_function_ids,help,argument_help,*}.rs`, `calc-func/src/{file_prefix,help}.rs` | All `549` declarations, `BY_SURFACE` binary search, `FILE_PREFIXES` (`524`, `lib.rs:2944`), `FunctionFileForm` (`517`), `FileShapeRule` (`6`), `EXCEL_FUNCTION_IDS` (`477`, `file_function_ids.rs:11-488`), `parameter_lifting`, `host_needs`, thin `file_prefix`/`help` helpers |
| **B0-A** | `entry.blood` | `calc-func/src/catalogue/entry.rs` (`484` LOC) | `OperandForm`, `fills_reference_place`, `is_reference_operand`, `EntryRule`, `FunctionCallTarget.{result_form, argument_groups, entry_class, check_entry, check_called}` (enforces `26`/`31` `agreed_rejection` rules in Wave B3 & reused by Chunk 3 `calc_fml`) |
| **B0-A** | `excel_version.blood` | `calc-func/src/excel_version.rs` | `ExcelVersion` (`2606..=2612`, `NEWEST = 2612`), `Change::{DateYearRange, FieldValueError}` |
| **B0-A** | `services.blood` | `calc-func/src/call.rs` (service traits & `EvalServices`) | Blood `service`s with `.Null` defaults: `CellReader`, `HostFacts`, `ReferenceText`, `RandomSource`, `WeekState`, `CallableInvoker`, `ConditionalObserver`, `Collation` (plus `CubeProvider` in `cube.blood`, bundled via `NullServices`); `EvalEnv`, `FunctionCallScratch`, `FunctionFault` (`11` variants) |
| **B0-A** | `kernel.blood`, `call.blood` | `calc-func/src/{kernel,call,catalogue}.rs` | `Site`, `Exit`, `Step`, `invoke`, `invoke_slice`, `prepare_eager`, `not_a_reference`, `given_as`, `admit_argument`, closed `enum ActiveTask` (`9` resumable fns) |
| **B0-A** | `kit.blood` | `calc-func/src/catalogue/kit.rs`, `ported/text_kernels.rs:24-34`, `lookup.rs` (`intersected`), `information.rs:493` (`error_type_number`), `arithmetic.rs:59` (`lotus_zeroed`) | `Read<N>`, `num`, `num_as_stored`, `flag`, `text_arg`, `out`, `out_with_subnormal`, `out_chosen`, `out_flushing_subnormal`, `date_integer_floor`, `intersect_area`, `f64_total_cmp`, `used_grid`, hoisted `error_type_number`, hoisted `lotus_zeroed` |
| **B0-A** | `kit_aggregate.blood` | `calc-func/src/catalogue/aggregate.rs:158-186, 861-1284` | `Origin`, `Held`, `each_value`, `each_number`, `direct_first`, `direct_from`, `mode_direct_first`, `held_arrays_last`, `read_through_held_arrays`, `read_reference`, `reader`, `number_of`, `times` |
| **B0-A** | `cross_worker.blood` | Cross-worker interface hub (see §2.3) | Shared lightweight contract types (`VarianceDivisor`, `PatternError`, `CrossRegex`, `CriterionOp`, `Criterion`) + Wave B1 `stub_*` forwarding wrappers for all `4` inter-worker edges; Wave B2 wires bodies directly with zero Worker A–D file edits |
| **B0-A** | `dispatch.blood` | `calc-func/src/catalogue.rs` | Single O(1) `match` hub from `FunctionId` to family kernels (stubbed to `NotImplemented` during B0; wired in Wave B2) |
| **B0-B** | `locale.blood`, `date_common.blood` | `calc-func/src/locale.rs`, `ported/date_kernels.rs` (shared serials) | `45` named `LocaleId`s + `CurrentExcelHost`, `FormatProfile` (owned `str`), `DateSystem`, `CalcEnvironment`, `excel_serial_from_ymd`, `ymd_from_excel_serial`, `serial_unbounded_1900`, `ymd_1900` |
| **B0-B** | `decimal.blood` | `calc-func/src/decimal.rs` | `ExactDecimal`, `Direction`, `Natural` |
| **B0-B** | `number_text.blood`, `number_words.blood`, `value_text.blood`, `coerce.blood` | `calc-func/src/{number_text,number_words,value_text,coerce}.rs`, `catalogue/text_format.rs:26-85` (`read_value`/`read_date`/`read_text`) | `Q0.64` 15-digit formatter, `value_text::decimal`, hoisted `read_value`/`read_date`/`read_text` (shared by Worker C `dates` & Worker D `text_format`), `coerce::{number, whole_number, logical, text, unbounded_number_argument}` |
| **B0-B** | `format_code.blood`, `format_engine.blood`, `format_datetime.blood`, `format_tables.blood`, `cell_info.blood` | `calc-func/src/format/*` (`17` files + `accents_excel.tsv`, `thai_excel.tsv`) | Complete number/date/time/fraction/scientific/text format engine, Gregorian/Japanese/Thai/Hijri/Um Al-Qura/Hebrew calendars, `cell_info::classify`, `const` tables |
| **B0-C** | `comparison_core.blood`, `collation.blood`, `collation_tables_{root,windows,hangul}.blood` | `calc-func/src/catalogue/comparison.rs` (core helpers) + `comparison/{collation,sort_key,root_collation,windows_collation,hangul_collation}.rs` | `Collation.Cached` layer, Pass 1 + Pass 2 collation, `texts`, `stretch_equal`, `text_bucket`, `text_order`, `compare_excel_numbers_15`, `compare_overflow_numbers`, `criteria_numbers`, Lotus compare |
| **B0-C** | `wildcard.blood` | `calc-func/src/catalogue/wildcard.rs` | `Pattern`, `has_wildcard`, `Truth::{Yes, No, Unknown}`, `matches_units` (shared by `SEARCH`, `MATCH`, `VLOOKUP`, `HLOOKUP`, `XMATCH`, `XLOOKUP`, `COUNTIF*`/`SUMIF*`, `DATABASE`) |

### 2.2 Wave B1 — Parallel Family Workers (`A`, `B`, `C`, `D` — Strictly Disjoint Files)

#### Worker A (`134` Entries — Math, Trig, Rounding, Engineering, Complex, Random, Euro)

| BloodCell File (`pkg/calc_func/`) | Rust Source(s) (`crates/calc-func/src/`) | Entries | Direct `pkg/calc_soft87` Reuse vs. New Kernel |
|---|---|---:|---|
| `fam_arithmetic.blood` | `catalogue/arithmetic.rs` | 8 | Reuses `excel_x87_*`, `power_kernel`, `adjust_final_sum`, `excel_hi16_zero`, `float_status` |
| `fam_rounding.blood` | `catalogue/rounding.rs`, `ported/ceiling_floor_family.rs` | 15 | Reuses `excel_x87_{div,mul,round_15}`, `ten_to`, `excel_hi16_zero`, `beyond_every_number`, `float_status` + **NEW** rounding/MOD/ceiling/floor logic (exports `round_in_kernel`) |
| `fam_rounding_more.blood` | `catalogue/rounding_more.rs` | 5 | Calls `fam_rounding` `ceiling_floor` kernels |
| `math_trig_hyp.blood` | `ported/{acosh,acot,asinh,atan2,atanh,cosh,cot,coth,csc,csch,degrees,log10_fn,log_fn,radians,sec,sech,sinh,sqrtpi,tanh}.rs` | — | **NEW** (~420 LOC) calling `calc_soft87.{excel_x87_*, excel_exp, excel_log, excel_log10, excel_expm1_spilled, excel_sqrt_staged, excel_atan_plus, excel_atan_reduced, ExcelRealPolicy}` |
| `math_combinatorics.blood` | `ported/{fact,factdouble,factorial_common,combin,combina,permut_fn,permutationa_fn,gcd_fn,lcm_fn,gcd_lcm_common,multinomial}.rs` | — | **NEW** (~450 LOC) calling `calc_soft87.{U128, excel_x87_*, excel_log10, power_kernel, ten_to}` |
| `math_numerals.blood` | `ported/{arabic_fn,roman_fn,base_fn,decimal_fn}.rs` | — | **NEW** (~300 LOC, pure integer/UTF-16) |
| `math_matrix.blood` | `ported/matrix_family.rs` | — | **NEW** (~240 LOC) calling `calc_soft87.{excel_x87_*, excel_stored_mul, excel_hi16_zero}` |
| `fam_math.blood` | `catalogue/math.rs` | 52 | **100% REUSE** of `calc_soft87.kernels_elem` (`EXP`, `LN`, `SIN`, `COS`, `TAN`, `ATAN`, `ASIN`, `ACOS`, `ACOTH`), `sqrt_kernel`, `power_kernel` + wraps `math_*` |
| `eng_radix_bits.blood` | `ported/{engineering_radix_family,bit_common,bit*_fn,delta_fn,gestep_fn}.rs` | — | **NEW** calling `calc_soft87.value_order` |
| `eng_complex.blood` | `ported/complex_family.rs` | — | **NEW** calling `calc_soft87.{excel_x87_*, excel_{sin,cos,exp,log,sqrt_staged}}` + B0 `ExactDecimal` |
| `eng_convert.blood` | `ported/misc_conversion_family.rs:140-972` (`convert_kernel` ONLY) | — | **NEW** calling `calc_soft87.excel_x87_*` |
| `fam_engineering.blood` | `catalogue/engineering.rs` | 50 | **100% REUSE** of `calc_soft87.kernels_bessel` (`BESSELI/J/K/Y`) + wraps `eng_*` |
| `fam_random.blood` | `catalogue/random.rs` | 3 | **NEW** using `service RandomSource`, `excel_hi16_zero`, B0 `date_integer_floor` |
| `fam_euro_tools.blood` | `catalogue/euro_tools.rs` | 1 | **NEW** using `fam_rounding.nearest_digits_exact` + B0 `locale.FormatProfile` |

#### Worker B (`151` Entries — Aggregates, Subtotal/Aggregate, Statistics, ETS, Distributions)

| BloodCell File (`pkg/calc_func/`) | Rust Source(s) (`crates/calc-func/src/`) | Entries | Direct `pkg/calc_soft87` Reuse vs. New Kernel |
|---|---|---:|---|
| `fam_aggregate.blood` | `catalogue/aggregate.rs` (kernels only) | 13 | Reuses `adjust_final_sum`, `excel_x87_*`, B0 `kit_aggregate`, `compare_overflow_numbers` |
| `fam_subtotal.blood` | `catalogue/subtotal.rs`, `ported/subtotal_aggregate_family.rs` | 2 | **NEW** calling `adjust_final_sum`, `excel_x87_*`, `value_order`, B0 `kit_aggregate`/`intersect_area` |
| `stats_variance.blood` | `ported/variance_common.rs` | — | **NEW** calling `excel_x87_*`, `excel_sqrt_staged`, `excel_underflow_to_zero` (exports `variance_from_values`, `stdev_from_values` to Worker D) |
| `stats_moments_paired.blood` | `ported/{avedev_fn,moment_stats_family,paired_stats_common,standardize_fn,fisher_fn,fisherinv_fn}.rs` | — | **NEW** calling `excel_x87_*`, `excel_sqrt_staged`, `excel_log`, `excel_exp`, `adjust_final_sum` |
| `stats_order_rank.blood` | `ported/{percentile_common,percentrank_common,rank_common}.rs` | — | **NEW** calling `excel_x87_*` + B0 `ExactDecimal`, `f64_total_cmp` |
| `stats_regression.blood` | `ported/regression_forecast_family.rs` (surface/5-row stats) | — | **REUSE (~35%)** of `calc_soft87.kernels_logest` (`least_squares_model`, `LinearRegressionModel`, `FitKind`) + **NEW** surface/stats layer |
| `stats_c_sort.blood`, `stats_ets.blood` | `catalogue/statistics/{c_sort,ets}.rs` | — | **NEW** MSVC CRT `qsort` + faithful `ets.rs` calling `calc_soft87.{excel_x87_*, excel_sin, excel_cos, excel_sqrt_staged, norm_s_inv_kernel}` + B0 `date_common` |
| `fam_statistics.blood` | `catalogue/statistics.rs` | 62 | Reuses `calc_soft87.excel_geomean`, `value_order`, `beyond_every_number`, `float_status` + wraps `stats_*` |
| `dist_normal_log.blood` | `ported/{normal_dist_common,normal_log_family,gauss_fn,phi_fn}.rs` | — | **REUSE (~55%)** of `calc_soft87.kernels_dist_common` (`erf_approx`, `erfc_upper`, `norm_s_inv_kernel`, `gamma_inv_half_unit`) + **NEW** (~220 LOC) |
| `dist_beta_inv.blood` | `ported/beta_gamma_stats_family.rs` (`beta_inv_*`, `beta_dist_kernel`) | — | **REUSE (~60%)** of `calc_soft87.kernels_dist_beta_gamma` (`bratio_checked`, `regularized_beta_checked`, `beta_dist_worksheet`, `betadist_worksheet`, `gamma_dist_kernel`, `gamma_inv_kernel`) + **NEW** (~400 LOC) |
| `dist_chi_f_t.blood` | `ported/chi_f_t_family.rs` | — | **NEW** (~660 LOC) calling `calc_soft87.{gratio_checked, bratio_checked, regularized_beta_checked, beta_density_checked, gamma_dist_kernel, gamma_inv_kernel, norm_s_inv_kernel, excel_exp_running*, excel_log1p_times}` |
| `dist_discrete.blood` | `ported/discrete_dist.rs` | — | **REUSE (~55%)** of `calc_soft87.{stirling_error, deviance*, poisson_mass_checked, expon_dist_kernel, binom_dist_kernel, binom_normalizer}` + **NEW** (~360 LOC) |
| `dist_special.blood` | `ported/special_dist_family.rs` | — | **REUSE (~85%)** of `calc_soft87.{erf_precise_kernel, erfc_kernel, gamma_kernel, gammaln_kernel, weibull_dist_kernel}` + **NEW** (~40 LOC thin wrappers) |
| `dist_hypothesis.blood` | `ported/{confidence_test_family,statistical_tests_family}.rs` | — | **NEW** calling `excel_x87_*`, `excel_sqrt_staged`, `norm_s_inv_kernel`, `dist_chi_f_t` *(named `dist_hypothesis.blood` rather than a `*_tests` suffix so Blood does not auto-isolate it into a test-only batch)* |
| `fam_distributions.blood` | `catalogue/distributions.rs` | 74 | Reuses `calc_soft87.kernels_dist_*` + wraps `dist_*` |

#### Worker C (`129` Entries — Financial, Bonds, Dates, Lookup, Offset, Arrays, Conditional, Grouping, Lambda Helpers)

| BloodCell File (`pkg/calc_func/`) | Rust Source(s) (`crates/calc-func/src/`) | Entries | Direct `pkg/calc_soft87` Reuse vs. New Kernel |
|---|---|---:|---|
| `day_count.blood` | `ported/day_count_common.rs`, `ported/coupon_family.rs` | — | **NEW** unified day-count with explicit `Us30360Mode`/`Feb1900Policy` enums + `COUP*` schedule logic |
| `fam_dates.blood` | `catalogue/dates.rs`, `ported/date_kernels.rs` | 25 | **NEW** using `service WeekState`, B0 `date_common`/hoisted `value_text.read_date`/`date_integer_floor`, `day_count` |
| `fin_tvm_cashflow.blood`, `fin_depreciation.blood`, `fam_financial.blood` | `catalogue/financial.rs`, `ported/{financial_time_value,cashflow_rate,cumulative_finance,depreciation,amor_depreciation,dollar_fraction}_family.rs` | 29 | **REUSE** of `calc_soft87.kernels_power_fin` (`power_kernel*`, `integer_power`, `fv_kernel`, `rate_guess`, `rate_kernel`) + B0 hoisted `kit.lotus_zeroed` + **NEW** rest (calls `stub_round_in_kernel` -> Worker A `round_in_kernel`) |
| `bond_core.blood`, `bond_odd_disc.blood`, `fam_bonds.blood` | `catalogue/bonds.rs`, `ported/{bond_core,odd_bond,discount_bill_yearfrac}_family.rs` | 26 | **NEW** calling `day_count` & `calc_soft87.{excel_x87_*, excel_log, excel_exp, excel_sqrt_staged, integer_power}` (incl. allocation-free `ACCRINT`) |
| `lookup_index.blood`, `fam_lookup.blood` | `catalogue/lookup.rs`, `catalogue/lookup/index.rs` | 13 | **NEW** (`LineIndex`, `MATCH`/`XMATCH`/`XLOOKUP`/`VLOOKUP`/`HLOOKUP`/`LOOKUP`/`INDEX`/`CHOOSE`/`ROW*`/`COLUMN*`/`AREAS`; uses B0 hoisted `kit.error_type_number`; calls `stub_parse_regex_pattern`/`stub_regex_matches_first` -> Worker D `regex_vm` for mode `3`) |
| `fam_offset.blood` | `catalogue/offset.rs` | 3 | **NEW** (`OFFSET`, `ISOMITTED`, `TRIMRANGE`) |
| `fam_arrays.blood` | `catalogue/arrays.rs`, `ported/dynamic_array_reshape_family.rs` | 16 | **NEW** (incl. resumable `SequenceTask`, natural bottom-up merge sort `sorted_indices`, B0 hoisted `kit.error_type_number`) |
| `fam_conditional.blood` | `catalogue/conditional.rs` | 8 | **NEW** (exports `database_criterion`, `criterion_verdict`, and `lift` wired via `cross_worker.blood` in Wave B2) |
| `fam_group_pivot.blood`, `fam_grouping.blood` | `catalogue/group_pivot.rs`, `catalogue/grouping.rs` | 3 | **NEW** (`PERCENTOF` using B0 `kit_aggregate.read_through_held_arrays`; resumable `GROUPBY`/`PIVOTBY` using `service CallableInvoker` & B0 `kit.error_type_number`) |
| `fam_lambda_helpers.blood` | `catalogue/lambda_helpers.rs` | 6 | **NEW** (all 6 resumable `HelperTask` functions using `service CallableInvoker`) |

#### Worker D (`135` Entries — Comparison Ops, Text, Format Wrappers, Pure-Blood PCRE2 Regex, `FILTERXML`, Logical, Info, `INDIRECT`, Host Facts, Database, Cube, Fetch/Import/Unheld)

| BloodCell File (`pkg/calc_func/`) | Rust Source(s) (`crates/calc-func/src/`) | Entries | Purpose & Dependencies |
|---|---|---:|---|
| `fam_comparison.blood` | `catalogue/comparison.rs` (6 operator wrappers) | 6 | Wraps B0 `comparison_core` (`=`, `<>`, `<`, `<=`, `>`, `>=`) |
| `fam_text.blood`, `text_kernels.blood`, `fam_text_functions.blood` | `catalogue/text.rs`, `catalogue/text_functions.rs`, `ported/{text_kernels,text_more}.rs` | 31 | `&` + all 30 `text_functions` in pure `[u16]`/`Vec<u16>` + `TEXTBEFORE`/`TEXTAFTER`/`TEXTSPLIT` kernels |
| `fam_text_format.blood` | `catalogue/text_format.rs:87-1334, 1936-1972`, `ported/misc_conversion_family.rs:5-138` (`bahttext_kernel` ONLY) | 21 (+1 in `xml_xpath`) | `VALUE`, `TEXT`, `FIXED`, `DOLLAR`, `USDOLLAR`, `NUMBERVALUE`, `VALUETOTEXT`, `ARRAYTOTEXT`, `BAHTTEXT`, `ASC`, `DBCS`, `JIS`, `PHONETIC`, `TEXTBEFORE`, `TEXTAFTER`, `TEXTSPLIT`, `REGEX*`, `ENCODEURL`, `HYPERLINK` (uses B0 hoisted `value_text.{read_value, read_date, read_text}`) |
| `xml_xpath.blood` | `catalogue/text_format.rs:1335-1934` (replaces `sxd-document` & `sxd-xpath`) | (1: `FILTERXML`) | Pure-Blood (`caps: []`) flat-arena XML 1.0 parser + full XPath 1.0 evaluator (13 axes, 27 functions) + Excel `FILTERXML` wrapper |
| `regex_tables.blood`, `regex_unicode.blood`, `regex_class.blood`, `regex_parse.blood`, `regex_size.blood`, `regex_compile.blood`, `regex_vm.blood`, `regex_replace.blood` | `ported/regex/{tables,unicode,class,parse,size,compile,vm,replace,mod}.rs` | — | Pure-Blood (`caps: []`) PCRE2 10.45/10.46 engine + mechanically emitted UCD 16.0.0 `const` tables (exports `parse_regex_pattern` & `regex_matches_first` wired via `cross_worker.blood` in Wave B2) |
| `fam_logical.blood` | `catalogue/{logical,logical_more,error_fallback}.rs` | 11 | `IF`, `AND`, `OR`, `XOR`, `NOT`, `TRUE`, `FALSE`, `IFS`, `SWITCH` (+ whole-result helpers), `IFERROR`, `IFNA` |
| `fam_information.blood` | `catalogue/{information,reference_text}.rs` | 17 | All `16` `information` functions (reuses B0 hoisted `kit.error_type_number`) + `INDIRECT` (using `service ReferenceText`) |
| `address.blood`, `fam_host_facts.blood` | `catalogue/host_facts.rs`, `ported/address.rs` | 9 | `ADDRESS` (`address.blood`, reuses `calc_syntax.name_classes` & `a1_column`), `CELL`, `INFO`, `SHEET`, `SHEETS`, `FORMULATEXT`, `GETPIVOTDATA`, `TRANSPOSE`, `FIELDVALUE` |
| `fam_database.blood` | `catalogue/database.rs` | 12 | All `12` `D*` functions + `records_meeting` (calls `stub_variance_from_values`/`stub_stdev_from_values` -> Worker B and `stub_database_criterion`/`stub_criterion_verdict` -> Worker C) |
| `cube.blood`, `fam_cube.blood` | `catalogue/cube_functions.rs`, `cube.rs` | 7 | `service CubeProvider` (`.Null` default) + `CubeModel` MDX subset (`cube.blood`) + all `7` `CUBE*` functions (`fam_cube.blood`, calls `stub_lift` -> Worker C `lift`) |
| `fetch.blood`, `import.blood`, `udf.blood`, `fam_external.blood` | `catalogue/{fetching,importing,unheld}.rs`, `fetch.rs`, `import.rs`, `udf.rs` | 20 | `WEBSERVICE`, `IMAGE` (`fetch.blood`), `IMPORTCSV`, `IMPORTTEXT` (`import.blood`), `UDF` helpers (`udf.blood`), `RTD` (`#N/A` no connector), and all `16` `unheld` entries (`fam_external.blood`) |

### 2.3 Cross-Worker Dependencies, Exact Blood `0.0.25` Signatures & Wave B1 Parallel Build Contract

#### A. Shared Primitives Hoisted to Wave B0 (Eliminating Surprise Cross-Worker Edges)
All tiny cross-family helpers live in Wave B0 before Workers A–D start:
- **Wave B0-A `kit.blood`:** `lotus_zeroed(arguments: [calc_value.CalcValue], lotus: bool) -> Option<Vec<calc_value.CalcValue>>` (`arithmetic.rs:59`, shared by Worker A `arithmetic`/`math`/`rounding` & Worker C `financial.rs:540`); `error_type_number(code: calc_value.WorksheetErrorCode) -> u8` (`information.rs:493`, shared by Worker C `arrays.rs:23`/`lookup.rs:66`/`grouping.rs:57` & Worker D `information`); `intersect_area` (`lookup.rs`, shared by Worker B `subtotal.rs:398` & Worker C `lookup`).
- **Wave B0-A `kit_aggregate.blood`:** `read_through_held_arrays(arguments: [calc_value.CalcValue]) -> Option<Vec<calc_value.CalcValue>>` (`aggregate.rs:886`, shared by Worker B `aggregate` & Worker C `group_pivot.rs:34`).
- **Wave B0-B `value_text.blood`:** `read_value(site: Site, a: [calc_value.CalcValue], index: u64) -> Result<Reading, Exit> needs { calc_soft87.Fpu }`, `read_date(site: Site, a: [calc_value.CalcValue], index: u64) -> Result<Reading, Exit> needs { calc_soft87.Fpu }`, and `read_text(site: Site, units: [u16], argument: Option<u64>, dates_first: bool) -> Result<Option<Reading>, Exit> needs { calc_soft87.Fpu }` (`text_format.rs:26-85`, shared by Worker C `dates.rs:406, 413` & Worker D `text_format`).

#### B. The `4` Remaining Inter-Worker Interfaces (Exact Verified Blood `0.0.25` Signatures)
Every cross-worker call uses exact Blood `0.0.25` types with zero placeholders:

1. **Worker A (`fam_rounding.blood`) → Worker C (`fin_depreciation.blood`: `DB`, `AMORDEGRC`):**
   ```blood
   pub fn round_in_kernel(number: f64, places: f64) -> Option<f64> needs { calc_soft87.Fpu }
   ```
2. **Worker B (`stats_variance.blood`) → Worker D (`fam_database.blood`: `DVAR`, `DVARP`, `DSTDEV`, `DSTDEVP`):**
   *(Uses shared `@derive(Copy, Eq, Show) pub enum VarianceDivisor { Population, Sample }` declared in Wave B0-A `cross_worker.blood`.)*
   ```blood
   pub fn variance_from_values(
       values: [f64],
       divisor: VarianceDivisor,
   ) -> Result<f64, calc_value.WorksheetErrorCode> needs { calc_soft87.Fpu }

   pub fn stdev_from_values(
       values: [f64],
       divisor: VarianceDivisor,
   ) -> Result<f64, calc_value.WorksheetErrorCode> needs { calc_soft87.Fpu }
   ```
3. **Worker D (`regex_vm.blood`) → Worker C (`fam_lookup.blood`: `XMATCH`, `XLOOKUP` `match_mode = 3`):**
   *(Uses shared `@derive(Copy, Eq, Show) pub enum PatternError { Unsupported, Invalid, TooLong }` and opaque wrapper `pub struct CrossRegex` in Wave B0-A `cross_worker.blood`; `fam_lookup.blood` validates UTF-16 → UTF-8 via `std.utf16.utf16_to_utf8_strict` first so lone surrogates fail `#VALUE!`, while `PatternError.Unsupported` maps to `not_modelled` and `PatternError.Invalid` to `#VALUE!`.)*
   ```blood
   pub fn parse_regex_pattern(
       pattern: str,
       case_sensitive: bool,
   ) -> Result<RegexPattern, PatternError>

   pub fn regex_matches_first(
       pattern: RegexPattern,
       text: str,
   ) -> Result<bool, PatternError>
   ```
4. **Worker C (`fam_conditional.blood`) → Worker D (`fam_database.blood`, `fam_cube.blood`):**
   *(Uses shared `pub enum CriterionOp` and `pub enum Criterion` in Wave B0-A `cross_worker.blood` — depending only on Wave B0 types `f64`, `bool`, `calc_value.WorksheetErrorCode`, `Vec<u16>`, and Wave B0-C `wildcard.Pattern` — plus Wave B0-C `Truth = { Yes, No, Unknown }`.)*
   ```blood
   pub fn database_criterion(
       site: Site,
       index: u64,
       value: calc_value.CalcValue,
   ) -> Result<Option<Criterion>, Exit> needs { calc_soft87.Fpu }

   pub fn criterion_verdict(
       criterion: Criterion,
       site: Site,
       index: u64,
       value: calc_value.CalcValue,
   ) -> Result<Truth, Exit> needs { calc_soft87.Fpu, Collation }

   pub fn lift(
       id: FunctionId,
       arguments: [calc_value.CalcValue],
       mut env: EvalEnv,
       kernel: ([calc_value.CalcValue], mut EvalEnv) -> calc_value.CalcValue fails E,
   ) -> calc_value.CalcValue fails { FunctionFault, E }
   ```

#### C. Wave B1 Parallel Build & Wave B2 Wiring Contract (Zero File Conflicts)
Because all `.blood` files in `pkg/calc_func/` compile together in one package batch, **Wave B0-A** creates `pkg/calc_func/cross_worker.blood` containing:
- The shared contract types above (`VarianceDivisor`, `PatternError`, `CrossRegex` stub holding `{ pub pattern: str, pub case_sensitive: bool }`, `CriterionOp`, `Criterion`).
- Eight minimal `stub_*` forwarding functions matching the exact signatures above (`stub_round_in_kernel`, `stub_variance_from_values`, `stub_stdev_from_values`, `stub_parse_regex_pattern` returning `Result<CrossRegex, PatternError>`, `stub_regex_matches_first` taking `CrossRegex`, `stub_database_criterion`, `stub_criterion_verdict`, and `stub_lift` forwarding directly to `kernel(arguments, mut env)?` when unlifted or failing `FunctionFault.NotImplemented`).
- **During Wave B1 (parallel):** Workers A, B, C, and D edit ONLY their own disjoint files. Producers implement the real `pub fn`s in their owned files (`fam_rounding.blood`, `stats_variance.blood`, `regex_vm.blood`, `fam_conditional.blood`); consumers call `stub_*` from `cross_worker.blood` (never importing another B1 Worker's not-yet-written file). Thus all 4 Workers pass `blood check` and run their own unit tests in parallel with **zero file conflicts and zero circular wait between Workers C and D**.
- **During Wave B2 (single integration step):** After all 4 B1 Workers land, the Wave B2 Integration Worker edits ONLY `dispatch.blood` (wiring all `549` `FunctionId`s) and `cross_worker.blood` (changing `CrossRegex` to wrap `RegexPattern` and replacing the 8 `stub_*` bodies with 1-line forwarding calls to `round_in_kernel`, `variance_from_values`, `stdev_from_values`, `parse_regex_pattern`, `regex_matches_first`, `database_criterion`, `criterion_verdict`, and `lift`) — **zero edits to Worker A–D files required**.

### 2.4 Deferred, Absorbed & Omitted Rust Files (100% `crates/calc-func/src/` Accounting)
Every file in `$DNACALC_ROOT/crates/calc-func/src/` not listed in §2.1–§2.2 is explicitly accounted for below:
- **Deferred to Campaign 2+ (`calc_host` UI drag-fill):**
  - `crates/calc-func/src/fill_line.rs` (`372` LOC: `FillShown`, `FillAsk`, `FillLine`, `FillValue`, `Range.AutoFill` drag-fill helper): verified `0` callers in `calc-func`/`calc-fml`/`calc-engine`/`calc-ffi`; used solely by `crates/calc-host/src/copy.rs:1764` (`calc-host/tests/automation.rs:6404`).
- **Absorbed thin re-exports & Chunk 1 reuse:**
  - `crates/calc-func/src/file_prefix.rs` (`14` LOC) → absorbed into Wave B0-A `catalogue_file_tables.blood`.
  - `crates/calc-func/src/help.rs` (`98` LOC) → absorbed into Wave B0-A `catalogue_data.blood`.
  - `crates/calc-func/src/processor.rs` (`60` LOC) → already modeled by Chunk 1 `calc_value.Processor` + `calc_soft87.Fpu`.
  - `crates/calc-func/src/float_status.rs` & `lib.rs` (`adjust_final_sum`) → already ported and bit-verified in Chunk 1 `pkg/calc_soft87`.
- **Omitted Rust-only ceremony & dead files (Bucket 3 proof):**
  - `crates/calc-func/src/declared.rs` (debug-only `thread_local! { RUNNING }` audit → enforced at compile time via Blood `needs { ... }`) and `crates/calc-func/src/trace.rs` (no-op-when-inactive fuzzer branch tracer).
  - `crates/calc-func/src/ported/combinatorics_common.rs` (`27` LOC), `excel_numeric_compare.rs` (`64` LOC), `double_double.rs` (`97` LOC): verified `0` production callers anywhere in `$DNACALC_ROOT/crates/` (self-tests only). If a future upstream commit adds callers, `git log 278a68fb4147d0d954cb6c0c8b82d635f5a2d31e..HEAD` surfaces them immediately.

---

## 3. Rust Test Suite → BloodCell Test & Parity-Driver Mapping

### 3.1 Unit & Integration Tests (`pkg/calc_func/*_tests.blood`)
| Rust Test Source (`$DNACALC_ROOT/crates/calc-func/`) | BloodCell Target (`pkg/calc_func/`) | Coverage |
|---|---|---|
| `calc-catalogue` metadata, `entry.rs`, `decimal.rs`, `format/*`, `coerce.rs` | `wave_b0_tests.blood` | Catalogue `549`-entry invariants, entry rules, `ExactDecimal`, number/date formatting, coercion |
| `catalogue/comparison/hangul_pairs.tsv` (`9,000` pairs) | `collation_tests.blood` | 100% of Windows Hangul collation pairs + two-pass ASCII/diacritic/surrogate pins |
| `tests/f1_math.rs` (`59` fns), `tests/f1_engineering.rs` (`128` fns) | `worker_a_tests.blood` | Rounding/MOD/trig/matrix/complex/radix/bit/CONVERT/EUROCONVERT edge cases |
| `tests/f1_stats.rs` (`473` fns), `tests/regression_overflow_bank.rs` (`35` witnesses) | `worker_b_tests.blood` | Aggregates, `SUBTOTAL`/`AGGREGATE`, stats, regression overflow, `c_sort`, ETS, all 74 distributions |
| `tests/f2_dates.rs`, `tests/f3_arrays.rs`, `tests/f3_financial.rs` (`12,433` LOC) | `worker_c_tests.blood` | Dates/`WeekState`/1904, bonds/30-360/`ACCRINT`, financial, lookup/`LineIndex`, arrays/merge-sort, conditional, `GROUPBY`/`PIVOTBY`, lambda helpers |
| `tests/f2_text.rs` (`3,608` LOC), `tests/excel_versions.rs`, `ported/regex/tests.rs` (`10` suites), `text_format.rs:1975-2152` | `worker_d_tests.blood` | UTF-16 surrogates, Version 1 vs 2, `FILTERXML` depth/PUA/namespaces/`string(number)`/`lang()`, all 10 PCRE2 regex suites, `FIELDVALUE` 2611 vs 2612, DB/Cube/Unheld |
| End-to-end `dispatch.blood` + cross-worker `cross_worker.blood` integration | `wave_b2_tests.blood` | Full `549`-entry dispatch wiring, cross-worker regex/variance/rounding/conditional edges, `ActiveTask` resumables |

### 3.2 `tools/parity_driver` Subcommands & Wave B3 Capture Mini-Evaluator Blueprint
1. **`parity_driver sweep-check --dnacalc-root <p>`:**
   - Parses `$DNACALC_ROOT/crates/calc-func/function-sweep.tsv` (`532` rows) and verifies 1-to-1 match with `calc_func` catalogue (`522` ticked, `4` repair, `6` deferred; `16/16` `unheld.rs`; `3/3` trim-ref ops; `549` total entries).
2. **`parity_driver witnesses [--dnacalc-root <p>] [--file <FN>] [--limit N] [--out <p>] [--summary-json <p>]`:**
   - Streams all `288` JSON files (`41,030` rows) via `std.json.Cursor` under `provide { calc_soft87.SoftAmdFpu, calc_func.Collation.Cached }`.
   - Implements exact `S`/`A`/`Q` sheet layout, `Value2` subnormal/`-0.0` flushing on non-literals, DB-field error->`#VALUE!`, `BulkSheet` (`HostFacts`), `AttestedWeek` (`WeekState`), `finalize_value`, and `OFFSET(0)`/`CELL(1)` `WitnessReferencePosition` remapping.
   - **Exit gate:** **`41,030 / 41,030`** (`41,017` Excel 0-ULP + `13` pinned `WEEKNUM`, `0` diffs vs Rust).
3. **`parity_driver eval-captures --models <dir_or_jsonl> [--out <p>] [--summary-json <p>]`:**
   - Consumes canonical `ModelRoot` JSONL already exported by `tools/parity-driver-rust/src/export_model.rs` (zero `.xlsx` parser needed in Campaign 1!).
   - Runs a focused Chunk 2 mini-evaluator (using `calc_syntax.parse_formula` + `calc_func.entry.{check_entry, check_called}` + `calc_func.{invoke, invoke_slice}`) covering every construct observed in the 90-file census:
     - **Needed:** literals (`number_literal`), cell/range/sheet refs, spill refs (`J20#` — `20,305`), trim-range ops (`.:` / `:.` / `.:.` — `6`), `@` (`2,852`), array literals `{...}` (`16,674`), `_xlfn.`/`_xlws.`/`_xlpm.`/`_xleta.`/`_FV` prefixes, `LET` (`37`), `LAMBDA` + optional `[param]` (`153`), HOFs (`71`), `GROUPBY`/`PIVOTBY` (`2,059`), `INDIRECT`/`OFFSET` (`8`/`29`), `HostFacts` (`808`), `SUBTOTAL`/`AGGREGATE` (`19`, `1` hidden-row workbook `catalogue`), `DATABASE` (`30`), `EUROCONVERT` add-in (`128`), `8` simple defined names (`hjd`), legacy CSE arrays (`18` workbooks), and all `31` `agreed_rejection` admission rules (`5` grammar + `26` via `entry.blood` `check_entry`/`check_called` & binder duplicate-param check).
     - **Verified absent (`0` occurrences — deferred cleanly to Chunk 3 `calc_fml`):** structured tables, pivot tables, external workbook links, data tables, shared formulas, 3-D sheet refs, Lotus sheets, iterative calc, precision-as-displayed, mergeCells.
   - **Exit gate:** **`87,819 / 87,819`** (`75,845` `.xlsx` matched + `31` `agreed_rejection` + `7,020` `fn4` matched + `260` `not_modeled` + `4,663` `missing_fixture`; `0` diffs vs Rust).

### 3.3 `< 25s` `--quick-status --milestone chunk2` Strategy (Stop Hook Contract)
- Always exports `BLOOD_NO_VERDICT_CACHE=1` (zero verdict caching; BloodCell evaluates freshly on every run).
- Caches only the static `.xlsx -> ModelRoot` JSONL export under `target/model-cache/<dnacalc-sha>/` (invalidated automatically on `$DNACALC_ROOT` HEAD SHA change).
- `--quick-status --milestone chunk2` executes: `blood check` (~0.05s) + `blood lint` (~0.7s) + `sweep-check` (~0.02s) + Chunk 1 numeric/syntax checks (~0.6s) + release `parity_driver witnesses` (all `41,030` rows, ~1–2s) + representative capture slice (`hjd`, `dc6qki_arith`, `dcj9k_*`, `dczsn1_collation`, `fn5_regex_results`, ~5,000 formulas in ~1–2s) -> **total ~4–6s (`<< 25s`)**, concise summary in last 1,500 chars.
- Full `./tools/parity-gate --milestone chunk2` runs ALL `41,030` witnesses + ALL `87,819` captures + `532`/`16`/`3` sweep audit + planted witness 1-ULP & error-swap negative checks.

---

## 4. Upstream Sync Watchlist (`4` `repair` + `6` `deferred` + `16` `unheld`)

Track these explicitly on every future `git -C "$DNACALC_ROOT" log 278a68fb4147d0d954cb6c0c8b82d635f5a2d31e..HEAD` sync:

### 4.1 The `4` `repair` Functions (`function-sweep.tsv`)
| Function | `function-sweep.tsv` Line | Family | Rust Bead | Current Status @ `77ec2d12ff` & BloodCell Directive |
|---|---:|---|---|---|
| `ACCRINT` | `L118` | `Bonds` | `dc-mdn6p.8` | **0 Excel parity diffs.** Tag is for 3 internal cleanups (`step_in_range` `1..=2_958_465`, unified allocation-free backward loop, `pos(rate_)`). BloodCell applies the clean allocation-free backward loop while matching every bit. |
| `FORECAST.ETS.CONFINT` | `L217` | `ETS` | `dc-mdn6p.12` | **100.0% pass** on all `4,808` committed ETS captures; note that `ets.rs` @ `77ec2d12ff` already removed `sum_and_error`/`exact_sum` (`ets.rs:900-918` is Bucket 1 essential `const PARAMETERS`) and landed the calendar-snap fix at `ets.rs:2226-2232`. Worker B ports `ets.rs` @ `77ec2d12ff` verbatim; re-sync when `dc-mdn6p.12` lands upstream. |
| `FORECAST.ETS.SEASONALITY` | `L218` | `ETS` | `dc-mdn6p.12` | **100.0% pass** on committed ETS captures; `detect_period` (`ets.rs:1541-1824`) scheduled for upstream rework. Port faithfully as-is; re-sync when `dc-mdn6p.12` lands. |
| `FORECAST.ETS.STAT` | `L219` | `ETS` | `dc-mdn6p.12` | **100.0% pass** on committed ETS captures; 3 noted items (`is_far`/`walked_positions` `686-719,807-820,881`, `.rev()` sum `766`, `STAT 8` `site.number` `2231-2233`). Port faithfully as-is; re-sync when `dc-mdn6p.12` lands. |

### 4.2 The `6` `deferred` Functions (`function-sweep.tsv`, `dc-mdn6p.23`)
`JIS` (`L523`, `Availability::AbsentOnWindows` -> `#NAME?`), `COPILOT` (`L529`, `Deferred(ExternalService)`), `DETECTLANGUAGE` (`L530`, `Deferred(ExternalService)`), `PY` (`L531`, `Deferred(Python)`), `STOCKHISTORY` (`L532`, `Deferred(ExternalService)`), `TRANSLATE` (`L533`, `Deferred(ExternalService)`).

### 4.3 The `16` `unheld.rs` Entries (`CODE = 325`) & `3` Trim-Ref Ops
- `1`: `CALL` (`MacroSheetOnly`, `NotHeld("dc-snz.2")`)
- `2`: `REGISTER.ID` (`MacroSheetOnly`, `NotHeld("dc-snz.2")`)
- `3`: `RTD` (`HostRoute::Rtd`, `Held` -> `#N/A` without connector)
- `4..7`: `COPILOT`, `DETECTLANGUAGE`, `STOCKHISTORY`, `TRANSLATE` (`Deferred(ExternalService)`)
- `8`: `PY` (`Deferred(Python)`)
- `9..10`: `LET`, `LAMBDA` (`Binding`)
- `11..14`: `HAS`, `HASANY`, `HASALL`, `FLATTEN` (`ListsInCellsBeta`, `Deferred(ListsInCells)`; `#NAME?` when `compatibility_version < 3`)
- `15..16`: `@` (`_xlfn.SINGLE`), `#` (`_xlfn.ANCHORARRAY`) (`Operator`, `Binding`)
- `TRIM_REFERENCES` (`FilePrefix::Xlfn`): `".:"` (`_xlfn._TRO_LEADING`, `1`), `":."` (`_xlfn._TRO_TRAILING`, `2`), `".:."` (`_xlfn._TRO_ALL`, `3`).

---

## 5. Complete Record of the `13` `WEEKNUM.json` Witness Pins

Out of all `41,030` rows across `288` witness JSON files, **only these `13` rows in `WEEKNUM.json`** (`r1` `w111-date-boundaries-20260929` and `r2` `w111-date-conversion-20260929`, both lacking `invocation.week_start`) are pinned to `calc_func = "fault:NotImplemented"` (`dates.rs:458-459`) because out-of-range `WEEKNUM` return types (`floor(rt) < 0` or `>= 22`) read uninitialized pass-level `WeekState` in Excel (`dc-amhpx`):

| Row | Witness ID | `serial` | `return_type` | Excel Batch Value | Rust & BloodCell `calc_func` |
|---:|---|---:|---:|---|---|
| 12 | `date-boundary-WEEKNUM-00194` | `0.0` | `255.0` | `0.0` | `fault:NotImplemented` |
| 13 | `date-boundary-WEEKNUM-00195` | `0.0` | `256.0` | `1.0` | `fault:NotImplemented` |
| 14 | `date-boundary-WEEKNUM-00196` | `0.0` | `257.0` | `#NUM!` | `fault:NotImplemented` |
| 15 | `date-boundary-WEEKNUM-00197` | `0.0` | `2147483648.0` | `#NUM!` | `fault:NotImplemented` |
| 18 | `date-boundary-WEEKNUM-01610` | `365.0` | `28.0` | `#NUM!` | `fault:NotImplemented` |
| 19 | `date-boundary-WEEKNUM-01750` | `366.0` | `33.0` | `#NUM!` | `fault:NotImplemented` |
| 20 | `date-boundary-WEEKNUM-01889` | `367.0` | `37.0` | `1.0` | `fault:NotImplemented` |
| 22 | `date-boundary-WEEKNUM-02685` | `43831.0` | `29.9999999` | `#NUM!` | `fault:NotImplemented` |
| 24 | `date-boundary-WEEKNUM-00454` | `2958464.0` | `28.0` | `#NUM!` | `fault:NotImplemented` |
| 25 | `date-boundary-WEEKNUM-00880` | `2958465.99999999` | `-1.0` | `53.0` | `fault:NotImplemented` |
| 31 | `date-conversion-WEEKNUM-02773` | `1.0` | `54.0` | `#NUM!` | `fault:NotImplemented` |
| 32 | `date-conversion-WEEKNUM-02592` | `59.0` | `105.0` | `#NUM!` | `fault:NotImplemented` |
| 34 | `date-conversion-WEEKNUM-01477` | `43831.0` | `84.0` | `#NUM!` | `fault:NotImplemented` |

If a future `$DNACALC_ROOT` commit re-records `r1`/`r2` with an attested `invocation.week_start`, BloodCell's `AttestedWeek` service will automatically evaluate them without any code change.

---

## 6. Wave R2 Sync Additions (`77ec2d12` → `278a68fb4147d0d954cb6c0c8b82d635f5a2d31e`)

| Upstream Rust File / Feature | BloodCell File (`pkg/calc_func/`) | Wave R2 Symbols & Notes |
|---|---|---|
| `calc-catalogue/src/arguments.rs` (`86dabc17d`) | `catalogue_types.blood` | `bounds_lifted_text(spelling)` (`CHOOSE`, `IFERROR`, `IFNA`, **X7**). |
| `calc-func/src/catalogue/information.rs` (`86dabc17d`) | `fam_information.blood` | `inf_error_type` returns `3.0` (`#VALUE!`) for `CoreValue.Text` `> 255` UTF-16 units (**X7**). |
| `calc-func/src/call.rs`, `catalogue/{aggregate,conditional}.rs` (`5c50db974`, `098fb00b7`) | `services.blood`, `kit_aggregate.blood`, `fam_conditional.blood` | `CellReader.read_ready_area(area)` + `open_cells` / `open_rows` / `areas_between` excluded-row fallback (**X8**, **G1**). |
| `calc-func/src/catalogue/{database,kit,arrays}.rs` (`f54b7d107`) | `fam_database.blood`, `kit.blood`, `fam_arrays.blood` | `database_ready` binary-halving + `read_column` fallback across all `D*` functions (**X9**). |
| `calc-func/src/{format/calendars, ported/depreciation_family, catalogue/*, ported/*}.rs` (`f5bf73c9c`) | `fin_depreciation.blood`, `format_datetime.blood`, `format_engine.blood`, `fam_{rounding,random}.blood`, `dist_{beta_inv,discrete,hypothesis}.blood`, `eng_complex.blood`, `stats_ets.blood` | Zero system `libm` (`calc_soft87.{exp_portable, crt_exp, crt_sin, crt_cos}`) + `calc_value.{f64_larger, f64_smaller, f64_whole_power}` (**X5**). |

---

## 7. Deliverable 2b Wave 2b-1 Sync Additions (`278a68fb` → `487f6c21b10b0bd94f058cc0533047cc2b9bef87`)

| Upstream Rust File / Feature | BloodCell File (`pkg/calc_func/`) | Wave 2b-1 Symbols & Notes |
|---|---|---|
| `calc-catalogue/src/lib.rs:161-168` (`15a13c6bd`) | `catalogue_types.blood` | `FunctionFileForm.base(form, count) -> Option<bool>` (**C2b-1**). |
| `calc-func/src/catalogue/host_facts.rs:324-331` (`7b845bb04`) | `fam_host_facts.blood` | Multi-area cross-sheet `CELL("address", ref)` qualifies only the first area (**C2b-2**). |
| `calc-func/src/format/cell_info.rs` (`7b845bb04`) | `cell_info.blood` | `CellInfoToken.Escaped { ch: u32 }`, trailing scaling comma rule in `ci_number_class`, 2-section color rule in `cell_info_classify` (**C2b-3**, **G2b-5**). |
| Wave 2b-1 unit tests | `sync_r2_tests.blood` | 3 dedicated tests (`R2bHostFacts` + `C2b-1..3` incl. all 7 new `cell_info_classify` cases). |

---

## 8. Work Area 1b Wave S1a Sync Additions (`df269046` → `a9b172f498785559a47d425cad347145cf8f7a57`)

| Items | BloodCell File(s) (`pkg/calc_func/`) | Summary |
|---|---|---|
| **C1–C4** | `catalogue_types.blood`, `catalogue_data.blood`, `catalogue_file_tables.blood` | `takes_one_choice`, `refuses_a_blank_value` (30-fn table), `TD_LAST_REF` on `ThreeD.at` (`IF`/`IFS`), `parameter_lifting` lazy selector / `BranchOnCondition`, `LegacyPlace` updates (`MUNIT`/`SEQUENCE`/`REGEXEXTRACT`/`RANDARRAY`/`TEXTSPLIT`/`TEXTBEFORE`/`TEXTAFTER`). |
| **C5, C-CP** | `services.blood`, `udf.blood` | `CellReader.{read_unfiled, holds_a_cell(area)}`, `HostFacts.{calculated_each_time, rows_were_hidden}`, `CallPurpose` (`Calculation`, `Search`, `Exploring`, `Entry`; `is_exploratory`, `word`); Fast-Calc/Goal-Seek `BeyondArguments::HeldBack` / `exploring_function` / `RtdConnector::cells_moved` (**C30**) deferred to Campaign 3. |
| **C6–C8** | `comparison_core.blood`, `value_text.blood`, `address.blood`, `format_code.blood` | `number_order`, `with_ascii_digits`, `after_leading_axis`, `compile_anew` `"a/p"` & section `system` inheritance. |
| **C9–C19** | `fam_{aggregate,arrays,conditional,financial,grouping,lambda_helpers,lookup,subtotal,math,rounding,statistics}.blood`, `math_combinatorics.blood`, `stats_ets.blood` | `SUM` `Missing` → `#N/A`, `COUNTBLANK` 5-way `holds_a_cell`, `SORTBY` lazy later keys, `SUMIF`/`AVERAGEIF` `calculated_each_time`, `AMOR*`/`VDB`, 6 `GROUPBY`/`PIVOTBY` fixes, `SCAN` displayed accumulator, `MATCH`/`AGGREGATE`/`LOOKUP` `read_unfiled`, `MULTINOMIAL`/`GCD`/`LCM`, `MOD` subnormal, `PROB` `#DIV/0!`, 5 `FORECAST.ETS*` fixes. |
| **C20–C29** | `fam_text_format.blood`, `xml_xpath.blood`, `fam_text_functions.blood`, `bond_{core,odd_disc}.blood`, `fin_{tvm_cashflow,depreciation}.blood`, `eng_convert.blood`, `stats_order_rank.blood`, `regex_{replace,vm}.blood` | 7 `text_format` fixes (`ErrorWithReason` on `REGEX*`, `VALUETOTEXT`/`ARRAYTOTEXT`/`TEXTSPLIT`), UTF-16 `FILTERXML` `substring()` + `fx_xml_timestamp`, `TEXTJOIN` missing `ignore_empty`, `coupon_per_period` + `excel_last_sum`, `XIRR` `w < tol`, `DB`/`VDB`/`DDB`, `EXPAND`/`TOCOL`, `CONVERT` `Rank`/`Reau`, `stat_chosen_place`, `Piece.Bad`/`\g<name>` + GB12/GB13 flag pairs. |


