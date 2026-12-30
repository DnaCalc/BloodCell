# DNA Calc — BloodCell Edition

**DNA Calc — BloodCell Edition** is a clean-sheet, MIT-licensed, long-term
parallel implementation of the **DNA Calc** Excel-compatible spreadsheet stack
in **[Blood](https://blood-lang.org) (`v0.0.27`)**, maintained alongside the
Rust [`DnaCalc`](https://github.com/DnaCalc/DnaCalc) implementation and
distributed together on `dnacalc.com`.

- **Product & Edition:** `DNA Calc — BloodCell Edition`
- **Core standard:** **100% bit-exact parity with Excel for Windows**
  (`f64::to_bits()` 0-ULP equality, `-0.0`, error codes, coercions, dynamic
  arrays, and incremental/runtime-discovered dependency recalculation), verified
  mechanically against Excel's captured witness/formula corpora and the compiled
  Rust `DnaCalc` reference implementation.
- **Parallel maintenance:** BloodCell shares `DnaCalc`'s Excel witness/capture
  datasets directly (via `$DNACALC_ROOT`), aligns package boundaries to Rust
  crates, and tracks synced Rust commits in [`docs/RUST_SYNC.md`](docs/RUST_SYNC.md)
  so ongoing changes flow cleanly between both codebases.

## Campaign 1 Roadmap (Core Calculation Stack — Complete & Victory-Audited)

| Chunk | Scope | Exit Gate |
|---|---|---|
| **Chunk 0** | Differential parity harness (`tools/parity-gate`) & sync baseline | Verified Rust-vs-Excel baseline via `$DNACALC_ROOT`; fails closed on planted 1-ULP or behavioral faults |
| **Chunk 1** | `calc_value`, `calc_soft87`, `calc_x87_hw`, `calc_syntax` | 252/252 `x87_excel_ground_truth`, 224/224 `arm-batch`, 100% 0-ULP vs. Rust on 558 `intel-batch` rows (AMD & Intel) |
| **Chunk 2** | `calc_func` (full worksheet function bank) | 41,030/41,030 (0 ULP) witnesses + 100% match on 87,819 captured Excel formulas + exact `function-sweep.tsv` parity |
| **Chunk 3** | `calc_fml` (formula evaluator & coercion) | 100% match on 323 `calc-fml` captures + ported acceptance & edge suites |
| **Chunk 4** | `calc_engine` (incremental + runtime-discovered DAG) | 100% match on 1,719 `calc-engine` captures + S1–S8 + `pkg/verify` finite-state conformance proof + 1,000-DAG fuzz |
| **Chunk 5** | `calc_ffi` (Layer 1 + Layer 2 + Layer 3 C ABI) | 0 discrepancies across C ABI boundary + `blood profile --against` benchmark report |

See [`docs/ROADMAP.md`](docs/ROADMAP.md) for Campaigns 2–5 (`calc_doc` → `calc_host` → Skin/Render/Apps → VBA/Forms/Add-ins).

## Documentation

- [AGENTS.md](AGENTS.md) — Engineering, honesty, Complication Audit, Rust sync, and Blood `v0.0.27` standards
- [docs/PROCESS.md](docs/PROCESS.md) — Development, bounded verification, fast inner-loop vs. gate workflow, Blood/Rust tooling settings, and campaign sync rhythm
- [docs/ROADMAP.md](docs/ROADMAP.md) — Five-campaign master roadmap, Rust `CalcVBA`/`CalcForms` isolation strategy, and Campaign 2 dependency audit
- [docs/RUST_SYNC.md](docs/RUST_SYNC.md) — Synced Rust `DnaCalc` baseline SHA, crate-to-package map, and bidirectional sync rules
- [docs/BLOOD_LANGUAGE_TOOLING_REPORT.md](docs/BLOOD_LANGUAGE_TOOLING_REPORT.md) — Campaign 1 Blood language, runtime, and tooling field report
- [docs/specs/ENGINE_INVARIANTS.md](docs/specs/ENGINE_INVARIANTS.md) — Required recalculation & dynamic dependency invariants (S1–S8, B1–B3)
- [docs/specs/EDITION_BRANDING.md](docs/specs/EDITION_BRANDING.md) — `DNA Calc — BloodCell Edition` naming and Amber (`#FFB301`) visual identity spec
- [docs/BLOOD_TOOLCHAIN_NOTES.md](docs/BLOOD_TOOLCHAIN_NOTES.md) — Blood CLI, syntax, and runtime notes
