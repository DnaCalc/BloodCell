# BloodCell — DNA Calc in Blood

Clean-sheet, MIT-licensed re-implementation of the **DNA Calc** Excel-compatible
calculation stack in **[Blood](https://blood-lang.org) (`v0.0.23`)**.

- **Product name:** DNA Calc — **BloodCell Edition** (parallel Blood-based edition on `dnacalc.com`)
- **Excluded scope:** `CalcDb`
- **Core standard:** **100% bit-exact parity with Excel for Windows**
  (`f64::to_bits()` 0-ULP equality, `-0.0`, error codes, coercions, dynamic
  arrays, and incremental/runtime-discovered dependency recalculation), verified
  mechanically against Excel's captured witness/formula corpora and the compiled
  Rust [`DnaCalc`](https://github.com/DnaCalc/DnaCalc) reference implementation.

## Campaign 1 Roadmap (Core Calculation Stack)

| Chunk | Scope | Exit Gate |
|---|---|---|
| **Chunk 0** | Differential parity harness (`tools/parity-gate`) | Verified Rust-vs-Excel baseline; fails closed on planted 1-ULP or behavioral faults |
| **Chunk 1** | `calc_value`, `calc_soft87`, `calc_x87_hw`, `calc_syntax` | 252/252 `x87_excel_ground_truth`, 224/224 `arm-batch`, 100% 0-ULP vs. Rust on 558 `intel-batch` rows (AMD & Intel) |
| **Chunk 2** | `calc_func` (521 implemented + exact 11 deferred = 532/532) | 41,030/41,030 (0 ULP) witnesses + 100% match on 87,819 captured Excel formulas |
| **Chunk 3** | `calc_fml` (formula evaluator & coercion) | 100% match on 323 `calc-fml` captures + ported acceptance & edge suites |
| **Chunk 4** | `calc_engine` (incremental + runtime-discovered DAG) | 100% match on 1,719 `calc-engine` captures + S1–S8 + `pkg/verify` finite-state conformance proof + 1,000-DAG fuzz |
| **Chunk 5** | `calc_ffi` (Layer 1 + Layer 2 + Layer 3 C ABI) | 0 discrepancies across C ABI boundary + `blood profile --against` benchmark report |

## Documentation

- [AGENTS.md](AGENTS.md) — Engineering, honesty, Complication Audit, and Blood `v0.0.23` standards
- [docs/specs/ENGINE_INVARIANTS.md](docs/specs/ENGINE_INVARIANTS.md) — Required recalculation & dynamic dependency invariants (S1–S8, B1–B3)
- [docs/specs/REVIEW_AND_MAC_CHECKLIST.md](docs/specs/REVIEW_AND_MAC_CHECKLIST.md) — Baseline review (`2026-12-25`) & Mac PRs `#1`–`#5` requirements checklist
- [docs/specs/EDITION_BRANDING.md](docs/specs/EDITION_BRANDING.md) — `DNA Calc — BloodCell Edition` naming and Amber (`#FFB301`) visual identity spec
- [docs/BLOOD_TOOLCHAIN_NOTES.md](docs/BLOOD_TOOLCHAIN_NOTES.md) — Blood `v0.0.23` CLI & syntax reference
