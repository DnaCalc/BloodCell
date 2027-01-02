# `calc_numeric` (`calc_soft87` & `calc_x87_hw`) — Rust ↔ BloodCell Sync Map

- **Synced Rust Baseline:** `DnaCalc/DnaCalc` @ `a9b172f498785559a47d425cad347145cf8f7a57` (`master`, `2027-01-02`; synced from `df269046` / `487f6c21` / `278a68fb` / `77ec2d12`)
- **Blood Toolchain:** `v0.0.30`
- **Oracle Root Env Var:** `$DNACALC_ROOT` (default `../DnaCalc`; read-only, never vendored)
- **Status:** Approved, Implemented (Chunk 1), & Verified Synced at `a9b172f4` (Work Area 1b Wave S1a **N1–N2**).
- **Diff command for future syncs:**
  ```bash
  git -C "$DNACALC_ROOT" log a9b172f498785559a47d425cad347145cf8f7a57..HEAD -- \
    crates/calc-func/src/ported/excel_numeric \
    crates/calc-func/src/float_status.rs \
    crates/calc-func/src/ported/real_policy.rs \
    tools/arm-batch/questions.tsv \
    tools/intel-batch/questions.tsv
  ```

This map keeps a strict 1:1 module, symbol, and test correspondence between Rust `DnaCalc` and BloodCell `pkg/calc_soft87` + `pkg/calc_x87_hw` so future `git -C "$DNACALC_ROOT" log a9b172f4..HEAD` diffs translate directly.

---

## 1. Package Manifests, Dependencies & Module Mapping

### 1.0 Package Manifest & Cross-Package Interface Contract

| Package | `caps` & `ffi` | `deps` | Shared Types Imported (No Duplication) |
|---|---|---|---|
| `pkg/calc_soft87` | `caps: []` (pure, zero FFI, zero `unsafe`, WASM32-clean) | `Dep { name: "calc_value", caps: [] }` (zero external deps; pure internal `u128.blood` built on `std.u64.{Wide, mul_wide, div_rem_wide, carrying_add, borrowing_sub}`). | Imports `calc_value.{Processor, ProcessorModel, NumericMode, BackendKind, ProcessorUnavailable, WorksheetErrorCode, CalcValue}`. Never redefines `Processor` or `NumericMode`. |
| `pkg/calc_x87_hw` | `caps: []`, `ffi: Ffi { symbols: ["calc_x87_*"], common: Link { c_sources: ["c/x87_hw.c"], include_dirs: ["c"], c_flags: ["-O2"] } }`, **zero `unsafe` in `.blood`** | `Dep { name: "calc_value", caps: [] }`, `Dep { name: "calc_soft87", caps: [] }`. Direct dependents (e.g., `parity_driver`, `calc_func`) declare `Dep { name: "calc_x87_hw", allow_ffi: true }` (with workspace `Grant { via: [...], allow_ffi: true }` for transitive consumers). | Imports `calc_value.{Processor, ProcessorModel, NumericMode, BackendKind}` and `calc_soft87.{Ext80, Fpu, SoftFpu, SoftAmdFpu, SoftIntelFpu}`. Runtime-gated via `std.os.host_arch_raw() is .Some(.X86_64)` + `X87Shim.is_available() == 1`. |

### 1.1 `pkg/calc_soft87` (`caps: []`, pure Blood `v0.0.25`, zero FFI, zero `unsafe`)

| Rust Source (`$DNACALC_ROOT/crates/calc-func/src/`) | Lines | BloodCell Module (`pkg/calc_soft87/`) | Responsibility |
|---|---:|---|---|
| `ported/excel_numeric/soft87.rs` | 4,717 | `u128.blood`, `ext80.blood`, `big128.blood`, `fp68.blood`, `vendor_amd.blood`, `vendor_intel.blood` | `U128` (`std.u64` widening arithmetic), `Ext80` (`@repr(C)` `[u8; 10]`), CW constants, `Unpacked`, exact ops (`add/sub/mul/div/sqrt/rndint/scale/prem1_quo/load/store/ROM`), 128-bit `Big`, 68-bit `Fp68`, `Exact128`, AMD-23-1 & INTEL-6-60/207 models for `F2XM1`/`FYL2X`/`FPATAN`/`FPTAN` |
| `ported/excel_numeric/mod.rs` | 1,982 | `fpu.blood`, `ops.blood`, `portable.blood` | `service Fpu` + layers (`SoftFpu`, `SoftAmdFpu`, `SoftIntelFpu`, `CountingFpu`), `excel_x87_{add,sub,mul,div,recip,mul_add,mul_div,sub_sub,bin_floor,pow10}`, `excel_{sin,cos,tan,atan,atan_reduced,atan_plus,sqrt,sqrt_staged}`, `stored_horner`, `exp_portable`, `log_portable`, `excel_expm1{,_internal,_spilled}`, `excel_log1p` |
| `ported/excel_numeric/tables.rs` | 1,334 | `portable_tables.blood` | Arm optimized-routines `EXP_TAB[256]`, `LOG_TAB[128]`, `LOG_TAB2[128]`, `EXP_POLY`, `LOG_POLY`, `LOG_POLY1` |
| `ported/excel_numeric/x87_chains.rs` | 1,913 | `chains.blood`, `beta_chains.blood` | `excel_exp`, `excel_log`, `excel_log10`, `excel_exp_{compensated,running,running_over,of_sum}`, `stirling_series_stored`, `excel_stirling_recurrence`, `excel_log1p_times`, `excel_rlog1`, `excel_deviance_series`, `excel_geomean`, `excel_beta_{basym,power_series,bup160_rescaled,fraction,up_sum,bgrat_prefactor,bgrat}` |
| `ported/excel_numeric/gammaln.rs` | 530 | `gammaln.blood` | `gammaln_excel` (6 bands `B1`–`B3`, `recurrence`, `stirl8`), `gamma_excel` (`SEED_N/D`, `STIRLING_MULTIPLIER[16]`, `gamma_from_reflection`) |
| `ported/excel_numeric/round15.rs` | 222 | `round15.blood` | `UP[2][15]`, `UP_256`, `DOWN[2][15]`, `DOWN_256`, `excel_x87_round_15`, `excel_x87_decimal_scale` |
| `ported/excel_numeric/crt_pow.rs` | 761 | `crt_pow.blood`, `crt_pow_tables.blood` | `crt_pow` (Arm FMA3 `EXP_TABLE_BITS=8`, `T[128]`, `EXP_TAB[512]`, `std.f64.fma`) |
| `ported/excel_numeric/crt_libm.rs` | 1,741 | `crt_libm.blood`, `crt_libm_tables.blood` | `crt_{log,log10,exp,sin,cos,sinh,cosh,atan2,hypot}` + all AOCL-LibM / win-libm tables (`std.f64.fma`) |
| `float_status.rs` | 1,247 | `float_status.blood` | `Place`, `FloatStatus` state/service, `CUMULATIVE` (20), `RECIPROCAL_FORMS` (7), `CLEARED_PER_LAMBDA` (2), formula/criterion pass/clear/check sets, `tested`/`raised_to`/`negative_power`/`call`/`begin`/`end`/`met` |
| `lib.rs:168-175`, `coerce.rs:63-161`, `value_text.rs:628-652`, `ported/real_policy.rs:1-120` | ~220 | `excel_policy.blood` | `adjust_final_sum`, `excel_underflow_to_zero`, `excel_negate`, `excel_hi16_zero`, `number_is_true`, `number_literal` (15-digit decimal scaling via `excel_x87_decimal_scale`), `value_order`, `f64_frexp_exp`, `f64_scalbn` |
| Chunk 1 Batch Kernels (`arm-batch` + 21 `intel-batch` fns — see Section 2 below) | ~3,500 | `kernels_elem.blood`, `kernels_bessel.blood`, `kernels_power_fin.blood`, `kernels_dist_common.blood`, `kernels_dist_beta_gamma.blood`, `kernels_dist_binom_weibull.blood`, `kernels_logest.blood`, `kernels_arm_eval.blood`, `kernels_tests.blood` | Pure numeric kernels & `arm-batch` evaluator reused verbatim by Chunk 2 `pkg/calc_func` |

### 1.2 `pkg/calc_x87_hw` (`caps: []` + `ffi` C shim `c/x87_hw.c`, zero `unsafe` in `.blood`)

| Rust Source (`$DNACALC_ROOT/crates/calc-func/src/`) | Lines | BloodCell Module (`pkg/calc_x87_hw/`) | Responsibility |
|---|---:|---|---|
| `ported/excel_numeric/x87.rs` | 719 | `c/x87_hw.c`, `shim.blood`, `layers.blood` | `extern service X87Shim`: `is_available()`, `cpuid_vendor()`, `read_cw()`, `read_sw()`, `set_cw()`, `clear_exceptions()`, fast binary64 ops (`add/sub/mul/div/recip/sqrt/atan/atan_reduced`), raw 80-bit `Ext80` ops (`ext_from_f64`, `ext_to_f64`, `ext_add/sub/mul/div/sqrt/rndint/scale/prem1_quo/f2xm1/fyl2x/fpatan/tan`), plus `HardFpu`, `HybridAmdFpu`, `HybridIntelFpu` layers implementing `calc_soft87.Fpu` |
| `tests/f1_support/x87_cpu.rs` | — | `hw_tests.blood` | Hardware-vs-software exact-op fuzzing, CW save/restore (`0x133F` & `0x1F3F`), CPUID vendor pin checks (all runtime-gated on `std.os.host_arch_raw() is .Some(.X86_64)` + `X87Shim.is_available() == 1`) |

---

## 2. Exact Call-Graph & Source Map for `arm-batch` (224 Rows) and `intel-batch` (558 Rows)

### 2.1 `tools/arm-batch/questions.tsv` (224 rows, AMD mode)

| Function / Kind | Rows | Rust Source (`$DNACALC_ROOT/crates/calc-func/src/`) | Key Operations & Staging |
|---|---:|---|---|
| `+`, `-` (`rounding`) | 30 + 30 | `catalogue/arithmetic.rs:38-79`, `kernel.rs:323-332`, `lib.rs:168-175` | `excel_x87_add` / `excel_x87_sub`; final formula `+`/`-` applies `adjust_final_sum(left, res)`; subnormals preserved |
| `*`, `/` (`rounding`) | 30 + 30 | `catalogue/arithmetic.rs:81-110`, `kernel.rs:335-365` | `excel_x87_mul` / `excel_x87_div`; subnormal divisor -> `#DIV/0!`; subnormal result flushed to `+0.0` |
| `SQRT` (`rounding`) | 30 | `ported/sqrt_fn.rs:3-8` | `n < 0 -> #NUM!`, else `excel_sqrt_staged(n)` (`RN53(RN64(sqrt(n)))`) |
| `SUM` (`rounding`) | 30 | `catalogue/aggregate.rs:93-141` | Sequential left fold `total = excel_x87_add(total, n)`, tracking `last_left`; final `adjust_final_sum(last_left, total)` |
| `SUMPRODUCT` (`rounding`) | 30 | `catalogue/aggregate.rs:677-763` | Per-row `prod = excel_underflow_to_zero(excel_x87_mul(a, b))`, accumulated via `total = excel_x87_add(total, prod)` (no `adjust_final_sum`) |
| `arithmetic` (`from workbooks`) | 14 | `coerce.rs:159`, `value_text.rs:628-652`, `catalogue/arithmetic.rs` | Compound literal expressions (`+`, `-`, `*`, `/`, unary `-`, parens); **MUST parse numeric literals via `number_literal` (`excel_x87_decimal_scale`, 15 significant digits)** and apply `adjust_final_sum` on final top-level `+`/`-` |

### 2.2 `tools/intel-batch/questions.tsv` (558 rows: 222 `last-bit` + 336 `ordinary`, BOTH AMD and Intel modes)

| # | Function | Rows (`lb`/`ord`) | Rust Source (`$DNACALC_ROOT/crates/calc-func/src/ported/`) | Exact Dependencies (`calc_soft87` + shared helpers) |
|---:|---|---:|---|---|
| 1 | `EXP` | 4 / 16 | `exp_fn.rs:4-8` | `excel_exp` (`F2XM1`) |
| 2 | `LN` | 28 / 16 | `ln_fn.rs:3-9` | `excel_log` (`FYL2X`) |
| 3 | `SIN` | 5 / 16 | `sin.rs:5-7` | `excel_sin` (`FPTAN`), `ArgDomainGuard::CircularTrigOverflow` (`\|x\| >= 2^27`) |
| 4 | `COS` | 34 / 16 | `cos.rs:5-7` | `excel_cos` (`FPTAN`, `\|x\| < 2^-26 -> 1.0`), `CircularTrigOverflow` |
| 5 | `TAN` | 91 / 16 | `tan.rs:4-6` | `excel_tan` (`FPTAN`), `CircularTrigOverflow` |
| 6 | `ATAN` | 23 / 16 | `atan.rs:3-5` | `excel_atan_reduced` (`FPATAN`) |
| 7 | `ASIN` | 1 / 16 | `asin.rs:7-23` | `t = sub(1, n)`, `u = sub(2, t)`, `excel_atan_reduced(div(n, excel_sqrt_staged(mul(t, u))))`, subnormal -> `0.0` |
| 8 | `ACOS` | 1 / 16 | `acos.rs:3-13` | `excel_x87_sub(FRAC_PI_2, asin_kernel(n))` |
| 9 | `ACOTH` | 16 / 16 | `acoth.rs:10-63` | Switch `ACOTH_SERIES_FLOOR = 3.69662725` (`0x400d_92b1_4ec2_04f3`): `<` uses `0.5 * excel_log(div(a+1, a-1))`; `>=` uses 32-term x87 inverse-odd-power series |
| 10 | `BESSELJ` | 1 / 16 | `bessel.rs:221-420`, `bessel_rational.rs:20-288` | `admit_phase` (`0.785398164`, `2.356194491`), `j0`/`j1` low rational (`<8`), `j0_large`/`j1_large` (`excel_sin`/`excel_cos`, Excel's `AMP_J0`/`AMP_J1`/`PHASE_J0`), `forward_jy`, `jn` backward recurrence |
| 11 | `BESSELY` | 2 / 16 | `bessel.rs:268-445`, `bessel_rational.rs:52-295` | `y0`/`y1` low rational (`excel_log`, `W = 0.636619772`), `y0_large`/`y1_large` (`excel_sin`/`excel_cos`), `forward_jy` |
| 12 | `GAMMA` | 3 / 16 | `special_dist_family.rs:73-137`, `excel_numeric/gammaln.rs:202-382` | Exact int `1..88` reverse factorial, `>=89` `gamma_excel`, half-integer `sqrt(pi)` (`0x3ffc_5bf8_91b4_ef6b`) + `gamma_from_reflection`, general `gamma_excel` (`excel_sin`, `excel_exp`, `excel_log`) |
| 13 | `WEIBULL.DIST` | 1 / 16 | `special_dist_family.rs:155-272` | `excel_x87_{div,mul,sub}`, `excel_log`, `excel_exp`, `excel_pow_chain`, `excel_expm1_spilled`, `excel_negate`, `excel_underflow_to_zero` |
| 14 | `FV` | 1 / 16 | `financial_time_value_family.rs:153-208`, `power_fn.rs:6-228` | `power_kernel_with_pos_overflow` (`binexp_positive`, `ten_to`, `excel_x87_round_15`, `excel_sqrt_staged`, `excel_log`, `excel_exp`, `excel_x87_recip`), `payment_balance`, `excel_negate` |
| 15 | `RATE` | 1 / 16 | `financial_time_value_family.rs:356-680`, `power_fn.rs:6-228` | `rate_guess`, `rate_secant` (200 steps, `RATE_TOLERANCE=1e-7`, `RATE_FINAL_TOLERANCE=1e-4`, flat-slope nudge, overflow restart, `asymptotic_accept`) |
| 16 | `LOGEST` | 2 / 16 | `regression_forecast_family.rs:529-856, 1085-1108` | `excel_log` on `known_y`, Householder QR `least_squares` (`COLLINEAR_REMAINDER = 2^-41`, `excel_sqrt_staged`, `excel_x87_{add,sub,mul,div}`), `excel_exp` on fitted slope(s) & intercept; scalar legacy cell takes first coefficient `row[0]` |
| 17 | `BINOM.DIST` | 1 / 16 | `discrete_dist.rs:48-444`, `special_math_common.rs:863-1160` | `stirling_error`, `deviance`, `excel_exp_running`, `excel_log1p_times`, `bratio` (for `cumulative = TRUE`) |
| 18 | `BETA.DIST` | 3 / 16 | `beta_gamma_stats_family.rs:10-144`, `discrete_dist.rs:189-284`, `special_math_common.rs:631-1185` | `beta_dist_worksheet` -> `regularized_beta_checked` (`bratio_checked`: `bpser`, `bup`, `bfrac`, `bgrat`, `basym`, `bup160_rescaled`, `excel_ln_beta`) and `beta_density_checked` |
| 19 | `BETADIST` | 1 / 16 | `beta_gamma_stats_family.rs:46-55` | Delegates to `beta_dist_worksheet(x, a, b, true, lower, upper)` (defaults `lower=0, upper=1`) |
| 20 | `GAMMA.DIST` | 2 / 16 | `beta_gamma_stats_family.rs:652-769`, `special_math_common.rs:96-625`, `discrete_dist.rs:301-384`, `special_dist_family.rs:27-71`, `normal_dist_common.rs` | `gratio_checked` (`gratio_series`, `gratio_cf`, `gratio_cf_lower`, `gratio_temme`, `gratio_gam1`), `erf_approx`/`erfc_upper`, `expon_dist_kernel`, `poisson_mass_checked` |
| 21 | `GAMMA.INV` | 1 / 16 | `beta_gamma_stats_family.rs:531-640, 783-1005`, `normal_log_family.rs:102-340` | `goldstein_initial_unit`, `huge_shape_inverse_error`, `gamma_halley_unit`, `gamma_inv_half_unit`, `norm_s_inv_kernel` (AS 241 tail + 3-piece inverse erf ratio), `gamma_dist_kernel`, `gratio_checked` |

*Note on `power_fn::ten_to(scale)` (`power_fn.rs:58-64`):* In Rust, `ten_to` constructs `ExactDecimal::unit(scale).rounded_pc64()`. As the doc comment and unit test `power_fn.rs:236-252` prove, `ten_to(k)` for `0 <= k <= 308` equals `excel_x87_pow10(k as u32)` (nearest binary64 for all `k` except `k = 126`, where it is `0x5A17_A2EC_C414_A040`), and for `-308 <= k < 0` it is evaluated directly via `SoftFpu.store(SoftFpu.div(ext_one(), pow10_ext(-k), CW), CW)` (pinned bit-for-bit against Rust `ten_to` across `-308..=308` in `calc_soft87` unit tests — zero need to pull `ExactDecimal` into `calc_soft87`!).

---

## 3. Test & Oracle Mapping

| Rust Test / Oracle | Location (`$DNACALC_ROOT/`) | BloodCell Equivalent | Denominator / Gate |
|---|---|---|---:|
| `exp_and_ln_against_live_excel` | `crates/calc-func/src/ported/excel_numeric/x87_excel_ground_truth.tsv` | `tools/parity_driver x87` + `calc_soft87` test | **252 / 252** (AMD: 139 `EXP` + 113 `LN`) |
| `arm-batch` | `tools/arm-batch/questions.tsv` (`answers-amd.tsv`) | `tools/parity_driver arm-batch` | **224 / 224** (AMD, 0 ULP) |
| `intel-batch` | `tools/intel-batch/questions.tsv` (`answers-amd.tsv`) | `tools/parity_driver intel-batch --processor amd\|intel\|both` | **558 / 558** AMD; **558 / 558** vs Rust Intel AND **558 / 558** vs Intel silicon (`0` diffs; row `87` `EXP` closed by `fae4a82e7`) |
| `soft87::tests::*` | `ported/excel_numeric/soft87.rs:2762-4717` | `pkg/calc_soft87/soft87_tests.blood` | Vendor PC-ignore, AMD/Intel canary pins for all 4 microcoded ops (incl. Wave R1 **X1**/**X2** pins), `Ext80` exact-op edge cases |
| `x87::tests::*` + `software_x87_arithmetic_matches_the_x87_hardware` + `hybrid_backends_give_the_soft_backends_bits` | `x87.rs:680-718`, `mod.rs:1437-1495`, `x87_chains.rs:1095-1137` | `pkg/calc_x87_hw/hw_tests.blood` (runtime-gated to `x86_64`) | 400k random exact ops + 300 hybrid-vs-soft chains + CW save/restore (`0x133F` & `0x1F3F`) + Windows-on-ARM 64-bit probe (**X4**) |
| `round15::tests::*`, `power_fn::tests::*` (`ten_to` `-308..=308`), `gammaln::tests::*`, `crt_pow::tests::special_values`, `mod.rs::golden_matches_cr`, `trig_matches_live_excel_pinned_witnesses`, `float_status::tests::*` | Respective Rust modules | `pkg/calc_soft87/*_tests.blood` | 100% ported unit & boundary tests + `std.f64.fma` single-rounding assertion + `kernels_tests.blood` (`558/558` Intel silicon) |

---

## 4. Wave R1 Sync Additions (`77ec2d12` → `278a68fb4147d0d954cb6c0c8b82d635f5a2d31e`)

- **`pkg/calc_soft87/vendor_intel.blood` (X1, `be30e6a92`/`fae4a82e7`):** Full Intel x87 `F2XM1`/`FYL2X`/`FPATAN`/`FPTAN` + NaN payload + exponent-limit rounding upgrade (`558 / 558` vs Intel silicon, `0` diffs).
- **`pkg/calc_soft87/vendor_amd.blood` (X2, `a53090905`):** Updated `F2XM1_AMD_P[3].m` (`0xca971a0ec1c941403`).
- **`pkg/calc_x87_hw/c/x87_hw.c` (X4, `206251557`/`9d905dc16`):** Cached 64-bit significand check in `calc_x87_is_available()` for Windows-on-ARM x64 emulation fallback.

## 5. Work Area 1b Sync Additions (`df269046` → `a9b172f498785559a47d425cad347145cf8f7a57`)

- **`pkg/calc_soft87/float_status.blood` (N1, `bf82343e9`):** Added `"MULTINOMIAL"` in `FORMULA_PASSES` (`234 → 235`) and `"NA"` in `FORMULA_CLEARS` (`156 → 157`).
- **`pkg/calc_soft87/excel_policy.blood` (N2, `2f8b6e29b`):** Added `excel_last_sum(sum, last)` (`excel_x87_add` returning `0.0` on finite-input overflow to non-finite, consumed by `pkg/calc_func` bond kernels **C23**).
