# Rust `DnaCalc` ↔ BloodCell Synchronization Ledger

**DNA Calc — BloodCell Edition** is a long-term parallel implementation
maintained alongside the Rust [`DnaCalc`](https://github.com/DnaCalc/DnaCalc)
codebase. Both editions share the same Excel for Windows 0-ULP target and the
same captured Excel witness/formula corpora.

## Synced Rust Baseline

| Field | Value |
|---|---|
| Upstream repository | `DnaCalc/DnaCalc` |
| Last synced commit | `77ec2d12ff138f566a396ca492e795b833f336f1` |
| Sync date | `2026-12-27T11:19:13Z` |
| Oracle root env var | `DNACALC_ROOT` (default `../DnaCalc`) |

## Recorded Rust-vs-Excel Baseline

Recorded verbatim by `BLOOD_NO_VERDICT_CACHE=1 ./tools/parity-gate --record-baseline` against read-only `DnaCalc` commit `77ec2d12ff138f566a396ca492e795b833f336f1` (`2026-12-27T11:19:13Z`):

| Corpus | Mode | Files | Passed / Matched | Pinned / Agreed / Deferred | Failed / Mismatched | Total Denominator |
|---|---|---:|---:|---|---:|---:|
| `x87_excel_ground_truth.tsv` | `Processor::Amd` | 1 | 252 (`EXP` 139/139, `LN` 113/113) | 0 | 0 | 252 |
| `tools/arm-batch/questions.tsv` | `Processor::Amd` | 1 | 224 (`answers-amd` 224/224) | 0 | 0 | 224 |
| `tools/intel-batch/questions.tsv` | `Processor::Amd` | 1 | 558 (`last-bit` 222/222, `ordinary` 336/336) | 0 | 0 | 558 |
| `tools/intel-batch/questions.tsv` | `Processor::Intel` (vs silicon) | 1 | 557 (`last-bit` 221/222, `ordinary` 336/336) | 1 documented upstream diff (row `87` `EXP`; all 558 canonical rows emitted) | 1 | 558 |
| `crates/calc-func/tests/witnesses/*.json` | `Processor::Amd` | 288 | 41,017 Excel-matched (41,030 w/ pins) | 13 pinned (`WEEKNUM`: 13) | 0 | 41,030 |
| `crates/calc-func/tests/captures/` (`.xlsx`-backed) | `Processor::Amd` | 85 | 75,845 | 31 `agreed_rejection` (75,876/75,876 = 100.0%) | 0 | 75,876 |
| `crates/calc-func/tests/captures/` (`fn4_questions` synthetic) | `Processor::Amd` | 5 | 7,020 | 260 `not_modeled` (`WEEKNUM`), 4,663 `missing_fixture` | 0 | 11,943 |
| `crates/calc-func/tests/captures/` (combined) | `Processor::Amd` | 90 | 82,865 | 31 `agreed_rejection`, 260 `not_modeled`, 4,663 `missing_fixture` | 0 | 87,819 |
| `crates/calc-fml/tests/captures/` | `Processor::Amd` | 3 | 323 | 0 | 0 | 323 |
| `crates/calc-engine/tests/captures/` | `Processor::Amd` | 7 | 1,719 | 0 | 0 | 1,719 |
| **Grand Total (5 AMD Excel Oracle Corpora)** | `Processor::Amd` | **391** | **126,958** | **13 pinned + 31 agreed_rej + 260 not_modeled + 4,663 missing_fixture** | **0** | **131,925** |

## Crate-to-Package Alignment

Keeping package boundaries aligned makes ongoing `git log <last-synced>..HEAD`
diffs in Rust straightforward to translate into BloodCell while allowing
idiomatic Blood architecture inside each package.

| Rust Crate (`DnaCalc`) | BloodCell Package | Design & Sync Map | Campaign | Status |
|---|---|---|---|---|
| `calc-value` | `calc_value` | `docs/design/calc_value-map.md` | 1 (Chunk 1) | Synced (Chunk 1 — 100% 0-ULP) |
| `calc-func` (`excel_numeric` / x87) | `calc_soft87`, `calc_x87_hw` | `docs/design/calc_numeric-map.md` | 1 (Chunk 1) | Synced (Chunk 1 — 100% 0-ULP) |
| `calc-fml` (syntax/parser) | `calc_syntax` | `docs/design/calc_syntax-map.md` | 1 (Chunk 1) | Synced (Chunk 1 — 100% 0-ULP) |
| `calc-func` (worksheet functions) | `calc_func` | `docs/design/calc_func-map.md` | 1 (Chunk 2) | Synced (Chunk 2 — 100% 0-ULP) |
| `calc-fml` (evaluator & coercion) | `calc_fml` | `docs/design/calc_fml-map.md` | 1 (Chunk 3) | Synced (Chunk 3 — 100% 0-ULP) |
| `calc-engine` | `calc_engine` | `docs/design/calc_engine-map.md` | 1 (Chunk 4) | DONE (100% parity — Synced Chunk 4, 0-ULP) |
| `calc-ffi` (C ABI layers 1–3) | `calc_ffi` | `docs/design/calc_ffi-map.md` | 1 (Chunk 5) | Pending |
| `calc-doc`, `calc-host`, `CalcVBA`, `CalcForms`, add-ins, UI | Campaign 2+ packages | TBD | 2+ | Planned |

## Chunk 1 BloodCell Parity Verification

Verified with `BLOOD_NO_VERDICT_CACHE=1` against read-only `DnaCalc` commit `77ec2d12ff138f566a396ca492e795b833f336f1` (`calc_value`, `calc_soft87`, `calc_x87_hw`, `calc_syntax`; explicit `caps: []` on all pure packages; zero `unsafe` in `.blood`):

| Check / Corpus | Mode / Scope | Result |
|---|---|---|
| `x87_excel_ground_truth.tsv` (`calc_soft87`) | `Processor::Amd` (0-ULP) | `252 / 252` (`0` diffs) |
| `x87-hw` hardware shim (`calc_x87_hw`) | `HybridAmd` + CW/SW + ops | `252 / 252` `HybridAmd`, CW/SW `111`, ops `2,201` |
| `tools/arm-batch/questions.tsv` | `Processor::Amd` (0-ULP) | `224 / 224` (`0` diffs) |
| `tools/intel-batch/questions.tsv` | `Processor::Amd` (0-ULP) | `558 / 558` (`0` diffs) |
| `tools/intel-batch/questions.tsv` | `Processor::Intel` vs Rust (0-ULP) | `558 / 558` (`0` diffs) |
| Gate `syntax-diff` (`calc_syntax` vs Rust) | Differential lex+parse+round-trip | `2,058 / 2,058` (`0` diffs) |
| Adversarial & full-capture `calc_syntax` vs Rust | All Excel captures + fuzz/pairs/whitespace | `64,715 / 64,715` (`0` diffs); `60,377 / 60,377` round-trip/shape/idempotence |
| Blood workspace suite (`blood check && blood lint && blood test`) | `calc_value`, `calc_soft87`, `calc_x87_hw`, `calc_syntax`, `parity_driver` | `122 / 122` tests passing (`0` lint warnings/errors) |

## Chunk 2 BloodCell Parity Verification

Verified with `BLOOD_NO_VERDICT_CACHE=1` against read-only `DnaCalc` commit `77ec2d12ff138f566a396ca492e795b833f336f1` (`pkg/calc_func` covering 36 function families, catalogue, pure-Blood PCRE2 regex VM, and pure-Blood XPath 1.0 `FILTERXML`; explicit `caps: []` on `pkg/calc_func` and all pure packages; `0` `unsafe` in `.blood`; `109 / 109` sync map verified in `docs/design/calc_func-map.md`):

| Check / Corpus | Mode / Scope | Result |
|---|---|---|
| `crates/calc-func/tests/witnesses/*.json` (`288` files) | `Processor::Amd` (0-ULP) | `41,017` attested Excel 0-ULP + `13` unattested `WEEKNUM` `WeekState` pins = `41,030 / 41,030` (`0` diffs vs Rust) |
| `crates/calc-func/tests/captures/` (`90` files: `85` `.xlsx` + `5` `fn4_questions`) | `Processor::Amd` (0-ULP) | `82,865` matched + `31` `agreed_rejection` + `260` `not_modeled` + `4,663` `missing_fixture` = `87,819 / 87,819` (`0` mismatched, `0` diffs vs Rust) |
| Catalogue & Sweep Inventory (`function-sweep.tsv` + `unheld.rs`) | Live `$DNACALC_ROOT` sync check | `532 / 532` `function-sweep.tsv` + `16 / 16` `unheld.rs` + `3 / 3` trim-refs + `549 / 549` declarations (`0` diffs) |
| Adversarial Differential Probes (Iter 1–4 vs live Rust `DnaCalc`) | Families A/B/C/D, UTF-8/catalogue, `H1`–`H3`, seeded fuzz (`20261227`–`20261229`) | Iter 1: `28,092` cases + `2` Blood suites (`0` `calc_func` diffs); Iter 2: `265` Family D/`func_eval` cases + `13 / 13` planted faults caught; Iter 3: `2,988` cases (`90` `H1`–`H3` + `2,798` seeded across `315` fns + `100` workbook fuzz) + `477` UTF-8 `func_eval` probes; Iter 4: `6,074 / 6,074` seeded (`4,199` across `381` fns + `1,875` deep ULP-cliff/solver stress across `28` fns) + `1,265 / 1,265` UTF-8 catalogue API calls (`253` inputs × `5` APIs, `0` crashes, `0` diffs) + `15 / 15` planted faults caught |
| Blood workspace suite (`blood check --all-errors && blood lint && blood test`) | `calc_value`, `calc_soft87`, `calc_x87_hw`, `calc_syntax`, `calc_func`, `parity_driver` | `179 / 179` tests passing (`0` lint warnings/errors, `caps: []`, `0` `unsafe`) |

## Chunk 3 BloodCell Parity Verification

Verified with `BLOOD_NO_VERDICT_CACHE=1` against read-only `DnaCalc` commit `77ec2d12ff138f566a396ca492e795b833f336f1` (`pkg/calc_fml` covering reference binding, compile, VM evaluator, `@` implicit intersection, array lifting/broadcasting, `LET`/`LAMBDA`/HOFs, short-circuit control flow, `SheetRead` + `TraceReads` + `fails { EvalWait }`, `assist`, `rtd`, and `calc-macro-security`; explicit `caps: []` on `pkg/calc_fml` and all pure packages; `0` `unsafe` in `.blood`; `34 / 34` sync map verified in `docs/design/calc_fml-map.md`):

| Check / Corpus | Mode / Scope | Result |
|---|---|---|
| `crates/calc-fml/tests/captures/` (`3` files) | `Processor::Amd` (0-ULP) | `323 / 323` (`0` diffs vs Rust) |
| Gate `fml-diff` (`calc_fml` vs live Rust `calc-fml`) | Differential formula evaluation | `276 / 276` (`0` diffs) |
| Ported `calc-fml` acceptance & edge suites | `sheet_probes`, `ww28_criteria`, Excel entry rows, `transposed.tsv`, `numbers_at_the_edges` | `6,359 / 6,359` `sheet_probes`, `156 / 156` `ww28_criteria`, `4,551 / 4,551` Excel entry rows, `120 / 120` `transposed.tsv`, `16 / 16` `numbers_at_the_edges` |
| Blood `pkg/verify` differential fuzzing | `verify.compare` + `std.Tape` | `5 / 5` suites passing (also surfaced `1` upstream Rust bug in `convert_notation` R1C1→A1 trim-range round-trip, logged in `docs/deviations/EXCEL_VS_RUST.md`) |
| Adversarial Differential Probes (Iter 1–3 vs live Rust `calc-fml`) | Formula eval, `SheetRead`/`TraceReads`/`EvalWait`, UTF-8/Unicode scalars (`1,112,064 / 1,112,064`), planted faults | `15,848+` adversarial differential probes across Iter 1–3 (`8,093` + `6,398` + `7,373` + `382` = `22,246` total, `0` diffs post-`D1`/`D2` fixes; `6 / 6` planted faults caught on real 323-row `fml-captures`) |
| Blood workspace suite (`blood check --all-errors && blood lint && blood test`) | `calc_value`, `calc_soft87`, `calc_x87_hw`, `calc_syntax`, `calc_func`, `calc_fml`, `parity_driver` | `429 / 429` tests passing (`0` lint warnings/errors, `caps: []`, `0` `unsafe`) |

## Chunk 4 BloodCell Parity Verification

Verified with `BLOOD_NO_VERDICT_CACHE=1` against read-only `DnaCalc` commit `77ec2d12ff138f566a396ca492e795b833f336f1` (`DNACALC_DIRTY=0`; `pkg/calc_engine` covering the full incremental + runtime-discovered DAG engine, `ModelRoot`/`OpBatch`, `placed`/`dynamic` edge split, `no_longer_read`, cold `EvalWait`, dynamic cycles, Gauss-Seidel iteration, spill rewave, leveled spatial block index, `RecalcTrace`, `Tasks.Deterministic` + `PoolTasks` parallel waves, `Arena`/`SlotMap`/`@derive(SoA)`/`Worklist`, explicit `caps: []`, `0` `unsafe` in `.blood`, `42/42` `calc-engine` + `34/34` `calc-doc-model` sync map in `docs/design/calc_engine-map.md`):

| Check / Corpus | Mode / Scope | Result |
|---|---|---|
| Canonical Parity Gate (`./tools/parity-gate --milestone chunk4`) | Full 19-check uncached gate (`BLOOD_NO_VERDICT_CACHE=1`) | `19 / 19 PASS` (`0` diffs across all Chunk 1–4 corpora; `planted faults`: `drv=4/4 x87=4/4 wit=2/2 fml=2/2 eng=2/2 caught`) |
| Blood workspace tests (`--all-reaching --release` + `--engine vm`) | All 8 workspace members incl. `pkg/calc_engine` (`289/289` native + `3/3` VM) | `716 / 716` native release tests PASS + `5 / 5` VM tests PASS (incl. all 3 `calc_engine_det_*` `Tasks.Deterministic` tests; `0` lint warnings/errors) |
| `crates/calc-engine/tests/captures/` (`7` files) | `Processor::Amd` (0-ULP) | `1,719 / 1,719` (`mm=0`, vs Rust `0` diffs) |
| `ENGINE_INVARIANTS.md` S1–S8 | `RecalcTrace` + `PoolTasks` | `8 / 8` scenarios PASS |
| `engine-dag-fuzz` (`1,000` DAGs) | Serial == Parallel == Rust (`--mode both`) | `1,000 / 1,000` DAGs, `24,154 / 24,154` probes (`ser==par==Rust`, `0` diffs) |
| Blood `pkg/verify` finite-state model checking (`verify_model_tests.blood`) | Exhaustive `Model<S, A>` `conform` + `verify.breaks` mutation gate | Exhaustive `conform` `.Proved` (`is_exhausted()`) vs independent naive fixpoint oracle + `verify.breaks` `5 / 5` `EngineMutant` bugs caught as `.ConformDrift` |
| Steady-state hot-path allocation budgets (`bench_b1_b3.blood`) | `@budget(max_heap_allocs: 0)` probes | `3 / 3` `@budget(max_heap_allocs: 0)` probes PASS |
| B1 / B2 / B3 Head-to-Head Benchmark Parity (`docs/benchmarks/chunk4-engine-profile.md`) | Interleaved `blood profile --against` (`ck=verified`) + `blood bench --save chunk4` | Exact byte-for-byte FNV-1a checksum parity on `B1` (`10,000` cells), `B2` (`500` `INDIRECT`s), `B3` (`1,000` running totals) (`0` diffs vs Rust) |
| Upstream Rust Bugs Logged (`docs/deviations/EXCEL_VS_RUST.md`) | Verified line-for-line against live `$DNACALC_ROOT` @ `77ec2d12` | Entries `#1`–`#6` logged (Entry `#1` from Chunk 3 `calc-fml`, Entries `#2`–`#6` from Chunk 4 `calc-engine`; BloodCell matches Excel on all 6) |

## Ongoing Sync Workflow

1. **Zero stale oracle copies:** `./tools/parity-gate` reads witnesses,
   captures, `x87_excel_ground_truth.tsv`, `arm-batch`, `intel-batch`, and
   `function-sweep.tsv` directly from `$DNACALC_ROOT`.
2. **Pulling Rust changes into BloodCell:**
   - Run `git -C "$DNACALC_ROOT" log --stat <last-synced>..HEAD` to inspect
     behavioral changes and newly added witnesses/captures.
   - Re-run `./tools/parity-gate` against the updated `$DNACALC_ROOT` to list
     exact deltas, update the corresponding BloodCell packages and
     `docs/design/<pkg>-map.md`, and advance `Last synced commit` above once
     100% green.
3. **Feeding Excel discoveries back to Rust:**
   - Whenever BloodCell (or Excel testing) uncovers an edge case where Rust
     `DnaCalc` disagrees with Excel, log a minimal reproducer in
     `docs/deviations/EXCEL_VS_RUST.md` so the Rust codebase can be updated too.

## Platform Portability Notes (Tracked Across Syncs)

- **Campaign 1:** Never hard-code Linux home paths for `$DNACALC_ROOT` or
  fixtures; gate hardware x87 tests (`calc_x87_hw`) to `x86_64` while
  `calc_soft87` runs identically on `x86_64` and Apple Silicon (`aarch64`).
- **Campaign 2+ (VBA JIT):** Support both `x86_64` and `aarch64` backends with
  exact VBA runtime error semantics (division by zero → runtime error 11;
  integer overflow → runtime error 6).
