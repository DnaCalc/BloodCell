# `calc_numeric` (`calc_soft87` & `calc_x87_hw`) — Pre-Code Complication Audit

- **Synced Rust Baseline:** `DnaCalc/DnaCalc` @ `487f6c21b10b0bd94f058cc0533047cc2b9bef87` (`master`, `2026-12-29T23:42:59+02:00`; `0` upstream deltas in `278a68fb..487f6c21`, synced from `77ec2d12ff138f566a396ca492e795b833f336f1`)
- **Blood Toolchain:** `v0.0.25` (verified against `/home/antigravity/.blood/toolchains/v0.0.25/share/skill/{std.sig,pkg.sig}`)
- **BloodCell Target Packages:**
  - `pkg/calc_soft87` (`caps: []`, pure Blood `v0.0.25`, zero FFI, zero `unsafe`, `deps: [calc_value]` + optional `uint` or pure `std.u64.Wide`)
  - `pkg/calc_x87_hw` (`caps: []`, `ffi` C shim `c/x87_hw.c`, zero `unsafe` in `.blood`, `deps: [calc_value, calc_soft87]`, runtime-gated via `std.os.host_arch_raw() is .Some(.X86_64)` + `X87Shim.is_available() == 1`)
- **Status:** Approved, Implemented (Chunk 1), & Verified Synced at `487f6c21` (`0` upstream deltas in `278a68fb..487f6c21`).
- **Scope:**
  - `crates/calc-func/src/ported/excel_numeric/` (`mod.rs`, `soft87.rs`, `x87.rs`, `x87_chains.rs`, `gammaln.rs`, `round15.rs`, `crt_pow.rs`, `crt_libm.rs`, `tables.rs`, `x87_excel_ground_truth.tsv`)
  - `crates/calc-func/src/float_status.rs`
  - `tools/arm-batch/questions.tsv` (224 rows) arithmetic, decimal-literal scaling, and cancellation primitives
  - `tools/intel-batch/questions.tsv` (558 rows × AMD & Intel modes) 21 worksheet numeric kernels (housed cleanly inside `pkg/calc_soft87` for Chunk 1 and reused directly by Chunk 2 `pkg/calc_func`)

---

## 1. Executive Summary & Architectural Contract

Microsoft Excel for Windows (64-bit, build `16.0.20527`–`16.0.20625`) executes its legacy scalar arithmetic and elementary transcendentals on the x87 FPU under control word **`CW = 0x133F`** (PC=64-bit significand, RC=round-to-nearest-even, all 6 exceptions masked), followed by explicit `binary64` (`FSTP qword`) stores between C statements. This causes **double rounding (`RN53(RN64(op))`)** on basic arithmetic (`+`, `-`, `*`, `/`, `1/x`, `sqrt`), **exact 80-bit intermediate chains** for `EXP`/`LN`/`LOG10`/`SIN`/`COS`/`TAN`/`ATAN`/`GEOMEAN`/`round15`/beta/Stirling helpers, and **microarchitecture-specific last-bit behavior** on the four hardware transcendental instructions **`F2XM1`, `FYL2X`, `FPATAN`, `FPTAN`** where AMD and Intel processors disagree by 1 ULP in extended precision.

BloodCell preserves 100% of this bit-exact contract (`0 ULP` via `std.f64.to_bits()`) across both `x86_64` and `aarch64` / `wasm32`:
1. **`pkg/calc_soft87` (`caps: []`)** depends on `calc_value` (importing `calc_value.Processor` [`.Default | .This | .Amd | .Intel`], `calc_value.ProcessorModel` [`.Intel | .Amd`], `calc_value.NumericMode`, `calc_value.BackendKind`, `calc_value.WorksheetErrorCode`, and `calc_value.CalcValue` with **zero duplicate definitions**) and implements the full IEEE-754 extended 80-bit (`Ext80`) engine, exact rounding for all IEEE-specified x87 ops, exact AMD (`AMD-23-1` / Ryzen 7 4800H) and Intel (`INTEL-6-60` / `INTEL-6-207`) vendor models for the four microcoded instructions, all Excel x87 chains, `gammaln`/`gamma`, `round15`/`decimal_scale`, `crt_pow`, `crt_libm`, portable `expm1`/`log1p`, `float_status`, and the 21 `intel-batch` + `arm-batch` numeric kernels.
2. **`pkg/calc_x87_hw` (`caps: []` + `ffi: c/x87_hw.c`)** depends on `calc_value` and `calc_soft87`, exposing an isolated C shim (`#if defined(__x86_64__) || defined(_M_X64)`) via a Blood `extern service X87Shim` (**zero `unsafe` in `.blood`**), gated at runtime via `std.os.host_arch_raw() is .Some(.X86_64)` and `X87Shim.is_available() == 1`. On `aarch64` / `wasm32` / non-x86_64, `is_available()` returns `0` cleanly and all execution runs on `calc_soft87`.

---

## 2. Three-Bucket Complication Classification

### Bucket 1 — Essential Excel Invariants (MUST Preserve 100% Bit-for-Bit)

Every item below has been empirically pinned against live Excel for Windows; altering any rounding barrier, constant bit pattern, flushing threshold, or operator association breaks 0-ULP parity.

#### 1.1 x87 Format, Control Words & Exact Operations (`soft87.rs`, `x87.rs`)
- **80-bit memory image (`Ext80`, `soft87.rs:33`):** 10 bytes little-endian: bytes `0..8` = 64-bit significand with **explicit integer bit** (bit 63), bytes `8..10` = `sign << 15 | biased_exp` (`BIAS = 16383 = 0x3FFF`).
- **Control words (`soft87.rs:46-50`, `x87.rs:27,245-249`, `x87_chains.rs:30`, `round15.rs:41`, `mod.rs:908`):**
  - `CW_PC64_RN = 0x133F` (PC=64, RC=nearest-even, all 6 exceptions masked — Excel's default CW)
  - `CW_PC53_RN = 0x123F` (PC=53, RN)
  - `CW_PC24_RN = 0x103F` (PC=24, RN)
  - `CW_PC64_RD = 0x173F` (`CW | 0x0400`, round down — used by `excel_x87_bin_floor` and vendor tests)
  - `CW_PC64_RU = 0x1B3F` (`CW | 0x0800`, round up — used by vendor tests)
  - `CW_PC64_RZ = 0x1F3F` (`CW | 0x0C00`, round toward zero / `CHOP` — used by `round15.rs:41` and `x87_chains.rs:30`)
- **x87 ROM constants (`soft87.rs:329-356`):**
  - `FLDPI`: `exp=1, sig=0xC90F_DAA2_2168_C235`
  - `FLDL2E`: `exp=0, sig=0xB8AA_3B29_5C17_F0BC`
  - `FLDL2T`: `exp=1, sig=0xD49A_784B_CD1B_8AFE`
  - `FLDLN2`: `exp=-1, sig=0xB172_17F7_D1CF_79AC`
  - `FLDLG2`: `exp=-2, sig=0x9A20_9A84_FBCF_F799`
  - `FLD1`: `exp=0, sig=0x8000_0000_0000_0000`
- **Real indefinite quiet NaN (`soft87.rs:165-167`):** `neg=true, biased=0x7FFF, sig=0xC000_0000_0000_0000`.
- **Exact IEEE-754 extended ops (`soft87.rs:257-671`):** `ext_from_f64` (exact widening including binary64 subnormal normalization and qNaN payload `0xC000_0000_0000_0000 | (frac << 11)`), `ext_to_f64` (binary64 store honoring RC only, ignoring PC, handling subnormal shift `-(exp + 1011)` and overflow per RC), `ext_add`, `ext_sub`, `ext_mul`, `ext_div`, `ext_sqrt`, `ext_rndint`, `ext_scale` (`x * 2^trunc(k)` clamping `|k| >= 2^31`), `ext_prem1_quo` (exact IEEE remainder + low 3 bits of `|Q|`: `bit0=Q0(C1), bit1=Q1(C3), bit2=Q2(C0)`).
- **Double-rounded binary64 primitives (`mod.rs:827-982`, `mod.rs:1304-1306`):**
  - `excel_x87_{add, sub, mul, div, recip}` (`RN53(RN64(op))`), `excel_sqrt_staged` (`RN53(RN64(sqrt(x)))`)
  - Extended multi-op helpers (NO intermediate binary64 store): `excel_x87_mul_add`, `excel_x87_mul_div`, `excel_x87_sub_sub`, `excel_x87_bin_floor` (`floor(25*(max-min)/min)` via `FRNDINT` under `CW | 0x0400`), `excel_x87_pow10(k)` (right-to-left binary exponentiation at PC=64, producing `0x5A17_A2EC_C414_A040` for `10^126`, 1 ULP above nearest).
- **Hardware CW/exception hygiene (`x87.rs:39-46, 700-717`):** Every hardware x87 entry MUST save caller CW (`fnstcw`), load target CW (`fldcw`), execute balanced stack ops, clear sticky exception flags (`fnclex`), and restore caller CW (`fldcw`).

#### 1.2 Vendor Models for the Four Microcoded Instructions (`soft87.rs:1479-2759`)
- **Precision control ignored (`soft87.rs:1484-1486`):** All vendor models force `transcendental_cw(cw) = cw | 0x0300` (PC=64), while honoring RC (bits 10..11). Exact-rounding reference `Soft` keeps caller's PC.
- **128-bit `Big` substrate (`soft87.rs:680-1047`):** Constants `LN2_M = 0xB172_17F7_D1CF_79AB_C9E3_B398_03F2_F6AF`, `PI_M = 0xC90F_DAA2_2168_C234_C4C6_628B_80DC_1CD1`, `SQRT2_M = 0xB504_F333_F9DE_6484_597D_89B3_754A_BE9F`, `HALF_PI_320` (6 limbs), `PI66 = 0x3_243F_6A88_85A3_08D3`, `negligible` threshold `term.lead() < sum.lead() - 140`.
- **68-bit `Fp68` substrate (`soft87.rs:1834-2008`):** Exact RN-even 68-bit arithmetic (`mul_rn`, `add_guarded`, `add_rn`, `sub_rn`, `div_guarded`, `div_rn`, `div_to_ext`) used across all four AMD-23-1 models.
- **AMD (`SoftAmd` / `HybridAmd`, Excel's reference Ryzen 7 4800H / AMD-23-1):**
  - `amd::ext_f2xm1` (`f2xm1_amd_rat68`, `soft87.rs:2013-2088`): Special exact `-0.5` at `x = -1`; `[7/6]` rational `F2XM1_AMD_P[4]` / `F2XM1_AMD_Q[4]` in `Fp68`, reconstructed via `(2*num) / (qw - num)` via `div_to_ext`.
  - `amd::ext_fyl2x` (`fyl2x_amd`, `soft87.rs:1698-1756`): Split `f * 2^k` (`f > SQRT2_M` shifts by -1), `z = (f-1)/(f+1)`, `linear = z * (2 * LOG2E_NEAR67)` in `Fp68`, rational `FYL2X_AMD_P[4]`/`FYL2X_AMD_Q[5]`, `lead = k + linear`, `log = lead + correction`, exact product with `y` via `fyl2x_times_cut(..., 68)`.
  - `amd::ext_fpatan` (`fpatan_amd`, `soft87.rs:2342-2409`): `q - q^3 * P(q^2)/Q(q^2)` with 8-term `FPATAN_AMD_P`/`FPATAN_AMD_Q` in `Fp68`; direct octant uses `add_guarded` without intermediate 68-bit rounding; other octants round `angle = q.sub_rn(residual)` before combining with `round_big68(Big::pi())`.
  - `amd::ext_tan` (`fptan_amd`, `soft87.rs:2625-2692`): `|x| >= 2^63` returns `*x`; `reduce_half_pi_66`; `r.e < -34` collapses both polynomials to `FPTAN_AMD_CONSTANT`; else `FPTAN_AMD_P[4]`/`FPTAN_AMD_Q[4]`; even `num/den`, odd `den/(-num)`.
- **Intel (`SoftIntel` / `HybridIntel`, INTEL-6-60 / INTEL-6-207):**
  - `intel::ext_f2xm1` (`f2xm1_cut67`, `f2xm1_table64`, `soft87.rs:1759-1829, 2120-2155`): `exp == -2 || exp == -1` uses 1/64 or 1/32 table with `LN2_F2XM1_INTEL`, `T = RN67(2^(sc)-1)`, `P = RN64(1+T)`, `cut67(P * RN64(t64 + Q))`; `< 2^-68` returns `x * ln2` rounded once; `[-1/4, 1/4]` cuts `t = x * LN2_F2XM1_INTEL` to 67 bits + `t64` (ties-away!) `* cut68(R)` rounded to 64 bits. *(Historical Chunk 1 baseline note: at `77ec2d12`, `SoftIntel` differed from Intel silicon on 1/558 `intel-batch` row, row `87` `EXP(0xbfcbd6dbaf60d52a)` — closed to `558/558` at `278a68fb` via `fae4a82e7`, so `SoftIntel` now matches both Rust and Intel silicon `558/558` with `0` diffs; see §5.)*
  - `intel::ext_fyl2x` (`fyl2x_intel`, `soft87.rs:1502-1647`): Near-one `[7/8, 9/8)` uses 6-term `FYL2X_INTEL_NEAR_ONE` split even/odd Horner; elsewhere 32-entry `FYL2X_INTEL_LOG2` + 3-term `FYL2X_INTEL_TABLE`; cut to 67 bits then exact `fyl2x_times_cut(..., 67)`.
  - `intel::ext_fpatan` (`fpatan_intel`, `soft87.rs:2162-2337`): `j = round(32*num/den)`; `j < 2` uses cut67 quotient (exact if `q.e < -40`, else `q - cut67(q * cut67(z * RN64(g(z))))`); `j >= 2` uses `RN67(atan(j/32))` + `cut67(fpatan_poly9(r))` with `FPATAN_G[4]`; outside first octant combines with `RN67(pi)` or `RN67(pi/2)`.
  - `intel::ext_tan` (`fptan_intel`, `soft87.rs:2413-2622`): `exp >= 62` falls back to exact `ext_tan`; `exp < -68` returns exact operand; else `reduce_half_pi_66` + `fptan_sincos_intel` (`FPTAN_SMALL_H[6]`, `FPTAN_SMALL_G[6]` below `1/4`, quarter-binade table + `FPTAN_TABLE_P[4]`, `FPTAN_TABLE_Q[4]` from `1/4`) + `S/C` or `-C/S`.

#### 1.3 Excel x87 Chains (`x87_chains.rs`, `mod.rs:509-592`, `round15.rs`, `gammaln.rs`)
- **EXP (`x87_chains.rs:53-85`):** `t = x * FLDL2E`, `whole = FRNDINT(t)`, `frac = t - whole`; **negative `frac` takes reciprocal** `1 / (1 + F2XM1(-frac))`, non-negative takes `1 + F2XM1(frac)`, then `FSCALE(m, whole)` and single store.
- **LN / LOG10 (`x87_chains.rs:692-719`):** Special-value guards (`NaN`, `<0 -> NaN`, `0 -> -Inf`, `+Inf -> +Inf`, `1 -> +0.0`), then `store(FYL2X(FLDLN2|FLDLG2, load(x)))`.
- **SIN / COS / TAN (`mod.rs:537-581, 789-821`):** Shared 8087 `FPTAN` quadrant chain (`FPREM1(|x|, FLDPI/2)` -> `t = FPTAN(r)` -> `sqrt(t^2/(1+t^2))` or `sqrt(1/(1+t^2))` in extended PC=64); `COS` has exact shortcut `|x| < 2^-26` (`0x3E50_0000_0000_0000`) -> `1.0` (`2^-26` itself enters chain); `TAN` uses `FPREM1(x, FLDPI/2)`, `FPTAN`, `-1/t` on odd quadrants.
- **ATAN / ATAN_REDUCED / ATAN_PLUS (`mod.rs:509-527`):** `|x| <= 1` -> `FPATAN(x, 1)`; `|x| > 1` -> `store(FLDPI/2 - FPATAN(1, |x|)).copysign(x)`.
- **Compensated exponentials (`x87_chains.rs:100-216`):** `excel_exp_compensated` (separate `exp(d1) * exp(d2)` factors via magnitude-ordered Fast2Sum), `excel_exp_running` (accumulated `dropped` sum, single `EXP(dropped)` factor), `excel_exp_running_over` (`(EXP(dropped)/x) * EXP(stored)`), `excel_exp_of_sum`.
- **Stirling, log1p, deviance, beta chains (`x87_chains.rs:219-689, 1439-1912`):** `STIRLING_TERMS[10]`, `stirling_series_stored`, `excel_stirling_recurrence`, `excel_log1p_times` (subnormal `u -> 0`, `|u| <= 2*EPS -> u*(1-u/2)`, `|u| < 0.375 -> 2*(v + atanh_tail(v))`, else `LN(1+u)`), `excel_rlog1`, `excel_deviance_series`, `excel_beta_basym`, `excel_beta_power_series`, `excel_beta_bup160_rescaled`, `excel_beta_fraction`, `excel_beta_up_sum`, `excel_beta_bgrat_prefactor`, `excel_beta_bgrat` (`BGRAT_D`).
- **GEOMEAN (`x87_chains.rs:748-809`):** Bit-field significand split (subnormals read with implicit leading 1!), stored x87 significand product, exponent wrapping mod 2048 via `join`.
- **15-digit rounding & decimal literal scaling (`round15.rs:27-161`, `coerce.rs:78-161`, `value_text.rs:628-652`):**
  - Hex-digit power-of-10 tables `UP[2][15]`, `UP_256`, `DOWN[2][15]`, `DOWN_256` (32 exact `Ext80` constants!).
  - `excel_x87_round_15`: `k = (b * 10_000).div_euclid(33_219) - 14`, `CHOP = CW | 0x0C00` comparison `< 1e14`, `FRNDINT(scaled + 0.5, CHOP)`, scale back.
  - `excel_x87_decimal_scale(coeff, j)`: single binary64 store after `scale(load(coeff), j)`. Used for **formula numeric literals** (`number_literal` in `coerce.rs:159`, critical for `arm-batch` rows 211–224!).
- **GAMMALN & GAMMA (`gammaln.rs:18-382`):** All 6 bands (`x < 0.7`, `B1_N[10]/B1_D[9]`, `B2_N[8]/B2_D[8]`, `B3_P[9]/B3_Q[9]`, `recurrence`, `stirl8`), plus `SEED_N[8]/SEED_D[7]`, `q0 = 0xbed0_0000_0000_0000`, `STIRLING_MULTIPLIER[16]`, `SQRT_2PI = 0x4004_0D93_1FF6_2706`, `gamma_from_reflection`, `gamma_excel`.

#### 1.4 CRT / Portable Math Cores (`crt_pow.rs`, `crt_libm.rs`, `tables.rs`, `mod.rs:646-1297`)
- **`crt_pow` (`crt_pow.rs:14-643`):** Arm optimized-routines `pow` on FMA3 path (`EXP_TABLE_BITS=8`, `T[128]`, `EXP_TAB[512]`, `A[7]`, `EXP_POLY[4]`) — **MUST use exact IEEE-754 single-rounded `std.f64.fma`**.
- **`crt_libm` (`crt_libm.rs:64-1560`):** Windows x64 FMA3 runtime `crt_log`, `crt_log10`, `crt_exp`, `crt_sin`, `crt_cos`, `crt_sinh`, `crt_cosh`, `crt_atan2`, `crt_hypot` with exact FMA placement and all AOCL-LibM / win-libm tables (`LOG_LEAD/TAIL/F_INV[257]`, `LOG10_LEAD/TAIL[257]`, `EXP_2_JBY64{,_HEAD,_TAIL}[64]`, `EIGHT_BY_PI[160]`, `SINH/COSH_{LEAD,TAIL}[37]`, `EXP2_JBY32_{LEAD,TRAIL}[32]`, `ATAN_JBY256_{LEAD,TAIL}[241]`).
- **Portable no-FMA core (`mod.rs:600-770, 1044-1297`, `tables.rs`):** `exp_portable`, `log_portable`, `excel_expm1`, `excel_log1p`, `excel_expm1_internal`, `excel_expm1_spilled`, `excel_sqrt`. **MUST NOT contract `a*b + c` into FMA.**

#### 1.5 Floating-Point Overflow Status (`float_status.rs`)
- **Excel's sticky overflow-status flag (`float_status.rs:1-730`):** Two contexts (`Place::Formula`, `Place::Criterion`), raised by testing `is_excel_overflow` in `IF`/`IFS`/`SWITCH`/`CHOOSE`/negation/`&`/criterion/regression/cumulative arg/etc., and governed by exact per-function dispatch tables:
  - `CUMULATIVE` (20 distribution functions with a `cumulative` argument index whose overflow test raises status regardless of other args: `BETA.DIST:3`, `BINOM.DIST:3`, `BINOMDIST:3`, `CHISQ.DIST:2`, `EXPON.DIST:2`, `EXPONDIST:2`, `F.DIST:3`, `GAMMA.DIST:3`, `GAMMADIST:3`, `HYPGEOM.DIST:4`, `LOGNORM.DIST:3`, `NEGBINOM.DIST:3`, `NORM.DIST:3`, `NORM.S.DIST:1`, `NORMDIST:3`, `POISSON:2`, `POISSON.DIST:2`, `T.DIST:2`, `WEIBULL:3`, `WEIBULL.DIST:3`)
  - `RECIPROCAL_FORMS` (7 functions whose reciprocal turns to 0 while status is raised and lowers status: `COT`, `COTH`, `CSC`, `CSCH`, `SEC`, `SECH`, `TANH`)
  - `CLEARED_PER_LAMBDA` (2 functions clearing status before each LAMBDA call and at end: `GROUPBY`, `PIVOTBY`)
  - Formula vs Criterion pass/clear/check sets (`FORMULA_PASSES`, `FORMULA_CLEARS`, `FORMULA_CHECKS`, `CRITERION_PASSES`, `CRITERION_CLEARS`, `CRITERION_CHECKS`), plus `raised_to` / `negative_power` (`^` & `POWER` negative-exponent rules) and `conversion_stopped` (required/repeated argument conversion error hands on without checking/clearing in formulas).

#### 1.6 `arm-batch` & `intel-batch` Worksheet Rules
- **`adjust_final_sum(left, result)` (`calc-func/src/lib.rs:168-175`):** If `result != 0.0 && exp(left) - exp(result) >= 50` (biased binary64 exponent difference), return `+0.0`. Applied on `SUM`, `AVERAGE`, and final formula `+`/`-`.
- **Subnormal flushing rules:**
  - `+`, `-`, `SUM`, `SUMPRODUCT` final sum: **preserve** computed subnormals.
  - `*`, `/`, `SUMPRODUCT` per-term product: **flush** subnormal results to `+0.0`; `/` treats any subnormal divisor as `#DIV/0!`.
  - `excel_hi16_zero(x)` (`catalogue/kit.rs:317-319`): `(x.to_bits() >> 48) == 0` (`true` for `+0.0` AND positive subnormals `< 2^-1026`, `false` for `-0.0` and all negative/normal values — Excel's `negate` leaves them unchanged, `number_is_true` reads `x != 0.0 && (x.to_bits() >> 48) != 0`, `WEIBULL`/`BETA`/`GAMMA`/`POWER`/`RATE` domain guards check it).
- **All 21 `intel-batch` kernels:** Exact staging, flushing, error precedence, and iteration limits in `EXP`, `LN`, `SIN`, `COS`, `TAN`, `ASIN`, `ACOS`, `ATAN`, `ACOTH`, `BESSELJ`, `BESSELY`, `GAMMA`, `GAMMA.DIST`, `GAMMA.INV`, `BETA.DIST`, `BETADIST`, `BINOM.DIST`, `WEIBULL.DIST`, `FV`, `RATE`, `LOGEST` (detailed in `calc_numeric-map.md`).

---

### Bucket 2 — Real Invariants, Upgradeable in Blood `v0.0.25`

| Mechanism in Rust `DnaCalc` | Observable Invariant to Preserve | Blood `v0.0.25` Native Upgrade |
|---|---|---|
| `pub(crate) trait Fpu` + `Selected` + `thread_local! { ANSWERING }` + `AnsweringAs` RAII guard (`mod.rs:115-332`) | Every chain runs identically over `Soft`, `SoftAmd`, `SoftIntel`, `Hard`, `HybridAmd`, `HybridIntel`, or `Counting`; callers can dynamically switch processor model per workbook/call (`calc_value.Processor` / `calc_value.NumericMode`) | **`service Fpu`** with compile-time layers (`SoftFpu`, `SoftAmdFpu`, `SoftIntelFpu`, `HardFpu`, `HybridAmdFpu`, `HybridIntelFpu`) and optional wrapping layer `CountingFpu: Fpu, FpuCountControl needs { Fpu }`. Callers simply write `provide { SoftAmdFpu } { ... }` or `provide { SoftIntelFpu } { ... }` — **zero thread-local state, zero vtable overhead, compile-time monomorphized dispatch, thread-safe for parallel waves!** |
| `thread_local! { FPU_COUNTS, FOUR_CALLS }` (`mod.rs:407-446`) | Exact operation counts and recorded `(instruction, st1, st0, result)` calls for the four microcoded ops | Wrapping layer `CountingFpu` backed by `Shared<Mutex<FpuTrace>>` (or local test harness state) — zero global TLS mutation, safe under `Tasks.Deterministic` and `PoolTasks` |
| Inline Rust `core::arch::asm!` in `x87.rs` (`#[cfg(any(target_arch="x86", target_arch="x86_64"))]`) | Hardware x87 instructions on x86_64 with exact CW save/restore (`0x133F`) + `fnclex`; portable software fallback on ARM64 / WASM32 | Isolated `c/x87_hw.c` in `pkg/calc_x87_hw` with `#if defined(__x86_64__) || defined(_M_X64)` + Blood `extern service X87Shim` (**zero `unsafe` in `.blood`**). Runtime availability check via `std.os.host_arch_raw() is .Some(.X86_64)` and `X87Shim.is_available() == 1`. Pass `@repr(C) struct Ext80 { bytes: [u8; 10] }` directly (`const Ext80 *` / `Ext80 *` in C ABI). |
| Rust primitive `u128` / `i128` in `soft87.rs` | Exact 128-bit unsigned arithmetic for `round_shift`, `ext_add/mul/div/sqrt/prem1_quo`, `Big`, `Fp68`, `fyl2x_times_cut`, `reduce_half_pi_66` | Blood `v0.0.25` has no built-in `u128` primitive and traps on integer overflow. Either declare `Dep { name: "uint", source: .Blood }` (`caps: []`, verified in `v0.0.25/share/skill/pkg.sig` providing `uint.U128` & `uint.U256`) or build a focused zero-dep `U128` directly over `std.u64.{Wide, mul_wide, div_rem_wide, carrying_add, borrowing_sub}` with explicit wrapping/overflowing ops — zero runtime overflow traps! |
| `FloatStatus` passed as `Option<&'m FloatStatus>` (`Cell<bool>`) inside `EvalServices` & `Site` (`float_status.rs`) | Exact formula/criterion overflow-status flag propagation across calls | Explicit Blood **`service FloatStatus`** (with `NoFloatStatus`, `FormulaFloatStatus`, `CriterionFloatStatus` layers) or explicit mutable `FloatStatusState` struct passed cleanly without interior-mutability `Cell` hacks |
| `x87_chains.rs` reaching up into `crate::ported::{beta_gamma_stats_family, discrete_dist, special_dist_family, special_math_common}` | Acyclic module boundaries while sharing `erfc_kernel`, `stirling_error`, `excel_ln_beta` | Keep all pure x87 / distribution math helpers acyclic inside `pkg/calc_soft87` (with sub-modules `soft87`, `chains`, `gammaln`, `round15`, `crt_pow`, `crt_libm`, `portable`, `float_status`, `kernels/*`), so Chunk 2 `pkg/calc_func` simply depends on `calc_soft87` with zero circularity |
| `libm::frexp` (`round15.rs:42`) & `libm::scalbn` (`x87_chains.rs:805`) | Exact binary exponent extraction & scaling | Pure 10-line IEEE-754 bit-manipulation helpers in `calc_soft87` (`f64_frexp_exp`, `f64_scalbn`) using `std.f64.to_bits`/`from_bits` — zero external `libm` dependency |

---

### Bucket 3 — Accidental Rust / Borrow-Checker Ceremony (Simplify with Proof)

| Rust Ceremony | Location | Proof of Non-Dependence & BloodCell Simplification |
|---|---|---|
| 6 Cargo feature/arch `#[cfg(...)]` aliases (`Chosen`, `SoftTwin`, `Native`) + duplicated `#[cfg(...)]` fast paths in `excel_x87_{add,sub,mul,div,recip,atan,atan_reduced}` | `mod.rs:207-260, 827-1039` | Pure Rust compile-time cfg matrix compensating for lack of effect layers and `#[cfg]` explosion; Blood `service Fpu` + runtime `is_available()` selects `HardFpu`/`HybridAmdFpu`/`HybridIntelFpu`/`SoftAmdFpu`/`SoftIntelFpu` cleanly with zero duplicated wrappers. |
| `thread_local! { ANSWERING }` + `AnsweringAs` RAII struct with `PhantomData<*const ()>` | `mod.rs:262-294` | Pure Rust workaround because `calc-func` kernels don't thread `NumericMode` through every helper; Blood `needs { Fpu }` threads the provider lexically via `provide { ... }` with zero TLS and zero `Drop` guards. |
| `crate::declared::uses(ContextFacility::NumericMode)` | `mod.rs:268`, `kernel.rs:302` | Rust internal test-only audit hook verifying catalogue declarations match runtime reads; in Blood, `needs { Fpu }` enforces dependency tracking **statically at compile time**. |
| `macro_rules! fpu_backend!`, `of_selected!`, `ext_binop!`, `ext_unop!`, `ext_prem!`, `ext_const!` | `mod.rs:132,301`, `x87.rs:295,342,536,624` | Rust macro boilerplate for generating trait impls and asm wrappers; replaced by direct Blood layer definitions and clean C functions in `c/x87_hw.c`. |
| Research-only `x87::raw` ops (`ext_prem`, `ext_fyl2xp1`, `ext_sin`, `ext_cos`) & `fyl2x_log2_chopped` / `pow_direct` | `x87.rs:388-395, 458-482, 574-578`, `soft87.rs:1491`, `x87_chains.rs:724` | Strictly `#[cfg(test)]` / `research-x87` racer primitives never called by any Excel worksheet function (`Fpu` trait itself only has the 13 operations: `add, sub, mul, div, sqrt, rndint, scale, prem1_quo, f2xm1, fyl2x, fpatan, tan, store`). Omit unused research primitives from production `Fpu` service; keep `Exact128` / `ext_fyl2xp1` only if needed for unit tests. |
| `#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]` | Everywhere in tests | Rust wasm-bindgen test boilerplate; Blood `test "..."` runs uniformly across targets. |
| `crate::trace::is_active()` / `hit()` / `observe_boundary()` instrumentation in `rate_secant` | `financial_time_value_family.rs:358-657` | Smart-fuzzer coverage probes with zero effect on computed results; omit from pure numeric kernel. |
| `D<const STORED_PC64: bool>` operator-overloading newtype in `bessel.rs` | `bessel.rs:54-92` | Rust `core::ops` trait ceremony; replace with explicit `ftz_add`/`ftz_sub`/`ftz_mul`/`ftz_div` helper functions (even clearer at call sites and zero generic monomorphization noise). |

---

## 3. Blood `v0.0.25` Toolchain Hazards & Mandatory Mitigations

1. **Runtime Integer Overflow Traps (CRITICAL):** Blood `v0.0.25` traps on `+`, `-`, `*`, unary `-`, and shifts that overflow.
   - **Mitigation:** In `soft87`, `crt_pow`, `crt_libm`, and `reduce_large`, EVERY intentional wrap (`wrapping_add`, `wrapping_sub`, `wrapping_mul`, `wrapping_neg`, `2u64.wrapping_mul(i)` in `crt_pow::zeroinfnan`, exponent field updates in `crt_libm`) MUST use `std.u64.wrapping_*` or `uint.U128.wrapping_*` / `overflowing_*` / `@overflow(wrap)`. Shift counts MUST be guarded (`shift < 64` or `shift < 128`) before calling `<<` / `>>`.
2. **No Native `u128`/`i128` Primitives:**
   - **Mitigation:** Verified against `/home/antigravity/.blood/toolchains/v0.0.25/share/skill/pkg.sig` (lines 17952–18120): first-party Blood `pkg/uint` (`Dep { name: "uint", source: .Blood }`, `caps: []`) provides `uint.U128` and `uint.U256` with `from_halves`, `from_wide`, `to_wide`, `mul_wide -> U256`, `div_rem_u64`, `div_rem`, `isqrt`, `leading_zeros`, `trailing_zeros`, `shl`, `shr`, `overflowing_add`, `wrapping_sub`, `bit_and/or/xor/not`. Alternatively, `calc_soft87` may keep zero external package dependencies by implementing a compact internal `U128` directly over `std.u64.{Wide, mul_wide, div_rem_wide, carrying_add, borrowing_sub}` (exact same bit-level semantics).
3. **FMA vs. No-FMA Contract:**
   - `crt_pow` and `crt_libm` REQUIRE single-rounded IEEE-754 FMA via **`std.f64.fma(a, b, c)`**. Add a dedicated unit test verifying `std.f64.fma` is single-rounded (e.g. `(1.0 + 2^-52) * (1.0 + 2^-52) - (1.0 + 2^-51) == 2^-104`).
   - `exp_portable`, `log_portable`, `excel_expm1`, `excel_log1p` REQUIRE **NO FMA contraction** on `a * b + c` (pin with the 20 `GOLDEN` bit-exact rows from `mod.rs:1743-1765`).
4. **C FFI Shim Portability (`pkg/calc_x87_hw/c/x87_hw.c`):**
   - Blood `v0.0.25` has OS-only `@target(os: ...)` (no `@target(arch: ...)`). Gate architecture in C via `#if (defined(__x86_64__) || defined(_M_X64)) && (defined(__GNUC__) || defined(__clang__))` (using standard AT&T inline asm `fnstcw`, `fldcw`, `fldt`, `fstpt`, `fldl`, `fstpl`, `fnclex`, `cpuid`), returning `is_available() == 1` there and `0` (safe stub returning `0.0` / zeroed `Ext80`) on `aarch64`, `wasm32`, or MSVC without inline asm.
   - In `.blood`, gate hardware x87 execution and tests via `std.os.host_arch_raw() is .Some(.X86_64)` AND `X87Shim.is_available() == 1`, with **zero `unsafe`** anywhere in `.blood`.
   - Note in `workspace.blood`: any package importing `calc_x87_hw` requires `Dep { name: "calc_x87_hw", allow_ffi: true }` (and transitive consumers require a workspace `Grant { via: [...], allow_ffi: true }`). Keep `pkg/calc_soft87` 100% FFI-free (`caps: []`, no `ffi` block) so it works everywhere including `wasm32`!
   - **Never** pass `Ext80` by value across C FFI if alignment/struct-return ABI differs: Blood `extern service` passes `@repr(C) struct Ext80 { bytes: [u8; 10] }` as `const Ext80 *` (for `x: Ext80`) and `Ext80 *` (for `mut out: Ext80`) automatically — exact match for `fldt (%[x])` and `fstpt (%[out])`!
5. **`std.f64` Helpers Missing from `std.sig`:**
   - `std.sig` does not expose `is_subnormal` or `is_normal` on `f64` directly. Implement exact bit helpers in `calc_soft87`:
     - `is_subnormal(x: f64) -> bool`: `let abs = std.f64.to_bits(x) & 0x7FFF_FFFF_FFFF_FFFF; abs != 0 && abs < 0x0010_0000_0000_0000`
     - `is_normal(x: f64) -> bool`: `let exp = (std.f64.to_bits(x) >> 52) & 0x7FF; exp != 0 && exp != 0x7FF`
     - `is_sign_negative(x: f64) -> bool`: `(std.f64.to_bits(x) >> 63) != 0`
     - `excel_hi16_zero(x: f64) -> bool`: `(std.f64.to_bits(x) >> 48) == 0` (exact match to Rust `catalogue/kit.rs:317-319`: `true` for `+0.0` and positive subnormals `< 2^-1026`, `false` for `-0.0` and all negative/normal values).
6. **Intel vs. AMD Test Host Discipline:**
   - Because Linux CI/dev VMs often run on `GenuineIntel` silicon while AMD Excel truth comes from Ryzen 7 4800H (`AuthenticAMD`), all AMD Excel ground-truth tests MUST explicitly select `calc_value.Processor.Amd` / `provide { SoftAmdFpu }` (or `HybridAmdFpu`), never silently assuming the host CPU is AMD.
   - Hardware x87 verification tests (`calc_x87_hw`) compare `HardFpu` against `SoftFpu` on all **exact** x87 operations (0 diffs across 400,000+ random cases), verify `CW` save/restore under `CW_PC64_RN` and `CW_PC64_RZ`, and compare `HardFpu` against `SoftAmdFpu` or `SoftIntelFpu` according to `X87Shim.cpuid_vendor()`.

---

## 4. Verification Plan for Chunk 1 Exit Gate

1. **Unit & Hardware Parity Tests (`BLOOD_NO_VERDICT_CACHE=1 blood test`):**
   - `calc_soft87`: all `Ext80` exact ops, `Big`/`Fp68`, AMD & Intel vendor canary pins (from `soft87.rs:2776-3150`), `round15` power-of-10 table & boundary pins, `ten_to` negative-exponent `-308..0` parity pins, `gammaln`/`gamma` band & recurrence pins, `crt_pow` & `crt_libm` special values and differential spots, `GOLDEN` 20 no-FMA portable pins, `std.f64.fma` single-rounding pin, `trig_pin_mismatches`, `beta_basym_underflow_is_monotone`, `float_status` table & state transitions.
   - `calc_x87_hw` (gated on `std.os.host_arch_raw() is .Some(.X86_64)` + `X87Shim.is_available() == 1`): `HardFpu == SoftFpu` on 400,000 random double-rounded `+ - * / 1/x sqrt`, `HybridAmdFpu == SoftAmdFpu` & `HybridIntelFpu == SoftIntelFpu`, `CW` restoration under `CW_PC64_RN` and `CW_PC64_RZ`, CPUID vendor detection.
2. **Oracle Corpora via `./tools/parity-gate --milestone chunk1`:**
   - `x87_excel_ground_truth.tsv` (`calc_value.Processor.Amd`): **252 / 252** (`EXP` 139/139, `LN` 113/113, `0` failed, 0 ULP).
   - `tools/arm-batch/questions.tsv` (`calc_value.Processor.Amd`): **224 / 224** (210 `rounding` + 14 `from workbooks`, `0` failed, 0 ULP vs `extended_then_double` and Rust).
   - `tools/intel-batch/questions.tsv`:
     - **AMD mode (`calc_value.Processor.Amd`):** **558 / 558** (`last-bit` 222/222, `ordinary` 336/336, `0` failed, 0 ULP vs AMD Excel & Rust).
     - **Intel mode (`calc_value.Processor.Intel`):** **558 / 558** 0-ULP match vs Rust `SoftIntel` AND **558 / 558** vs Intel silicon (`last-bit` 222/222, `ordinary` 336/336, `0` diffs; row `87` `EXP` = `0x3fe9beba0a17700f` closed by `fae4a82e7`).

---

## 5. Wave R1 Sync Audit Addendum (`77ec2d12` → `278a68fb4147d0d954cb6c0c8b82d635f5a2d31e`)

- **Bucket 1 — X1 (`be30e6a92`, `fae4a82e7`):** Upgraded `pkg/calc_soft87/vendor_intel.blood` (`intel_nan`, `round_intel`, `f2xm1_cut67`, `f2xm1_table64`, `fyl2x_intel*`, `fpatan_intel*`, `fptan_intel`, `sincos_reduced_intel`, `tiny_angle_intel`), closing row `87` `EXP` (`0x3fe9beba0a17700e` → `0x3fe9beba0a17700f`) for **`558 / 558`** vs Intel silicon (`0` diffs) and updated `kernels_tests.blood` (`G3`).
- **Bucket 1 — X2 (`a53090905`):** Adjusted `F2XM1_AMD_P[3].m` in `pkg/calc_soft87/vendor_amd.blood` (`0xca971a0ec1c941429` → `0xca971a0ec1c941403`).
- **Bucket 1 / B2 gate — X4 (`206251557`, `9d905dc16`):** Added cached Windows-on-ARM 64-bit significand probe (`keeps_64_bits`) in `pkg/calc_x87_hw/c/x87_hw.c` (`calc_x87_is_available()`) so 53-bit x87 emulators cleanly fall back to `calc_soft87`.
