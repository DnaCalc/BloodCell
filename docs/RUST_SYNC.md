# Rust `DnaCalc` ↔ BloodCell Synchronization Ledger

**DNA Calc — BloodCell Edition** is a long-term parallel implementation
maintained alongside the Rust [`DnaCalc`](https://github.com/DnaCalc/DnaCalc)
codebase. Both editions share the same Excel for Windows 0-ULP target and the
same captured Excel witness/formula corpora.

## Synced Rust Baseline

| Field | Value |
|---|---|
| Upstream repository | `DnaCalc/DnaCalc` |
| Last synced commit | `a9b172f498785559a47d425cad347145cf8f7a57` *(Work Area 1b Full-Stack Resync; `CalcVBA` @ `8f658e997e963073a7bb6821623e1382539bc5af`)* |
| Sync date | `2027-01-02` (`+1,042` commits from `df269046`; `+1,993` total from `77ec2d12`; Blood `v0.0.30`) |
| Oracle root env var | `DNACALC_ROOT` (default `../DnaCalc`) |

## Recorded Rust-vs-Excel Baseline

Verified with `BLOOD_NO_VERDICT_CACHE=1` on Blood `v0.0.27` against read-only `DnaCalc` commit `df26904663ca356d8e2217c9f84227b7cc408e0c` (`14/14` `--quick-status` in `5.81s`; `23/23` `--milestone chunk5` in `140.48s`; `12/12` `--self-test` in `31.45s`):

| Corpus | Mode | Files | Passed / Matched | Pinned / Agreed / Deferred | Failed / Mismatched | Total Denominator |
|---|---|---:|---:|---|---:|---:|
| `x87_excel_ground_truth.tsv` | `Processor::Amd` | 1 | 252 (`EXP` 139/139, `LN` 113/113) | 0 | 0 | 252 |
| `tools/arm-batch/questions.tsv` | `Processor::Amd` | 1 | 224 (`answers-amd` 224/224) | 0 | 0 | 224 |
| `tools/intel-batch/questions.tsv` | `Processor::Amd` | 1 | 558 (`last-bit` 222/222, `ordinary` 336/336) | 0 | 0 | 558 |
| `tools/intel-batch/questions.tsv` | `Processor::Intel` (vs silicon) | 1 | 558 (`last-bit` 222/222, `ordinary` 336/336) | 0 | 0 | 558 |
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
| `calc-value` | `calc_value` | `docs/design/calc_value-map.md` | 1 (Chunk 1) | Synced to `a9b172f4` (Work Area 1b **V1** `ErrorWithReason` — 100% 0-ULP) |
| `calc-func` (`excel_numeric` / x87) | `calc_soft87`, `calc_x87_hw` | `docs/design/calc_numeric-map.md` | 1 (Chunk 1) | Synced to `a9b172f4` (Work Area 1b **N1–N2** `float_status`/`excel_last_sum` — 558/558 AMD & Intel silicon, 0-ULP) |
| `calc-fml` (syntax/parser) | `calc_syntax` | `docs/design/calc_syntax-map.md` | 1 (Chunk 1) | Synced to `a9b172f4` (Work Area 1b **S1** `begins_grouping` — 100% 0-ULP) |
| `calc-func` + `calc-catalogue` (worksheet functions & catalogue) | `calc_func` (`calc_catalogue` retained in `pkg/calc_func`) | `docs/design/calc_func-map.md` | 1 (Chunk 2) | Synced to `a9b172f4` (Work Area 1b **C1–C29 + C-CP** — `532/532` sweep + `549/549` decls, `41,030/41,030` witnesses, `87,819/87,819` captures, 0 system `libm`, 100% 0-ULP) |
| `calc-fml` (evaluator & coercion) | `calc_fml` | `docs/design/calc_fml-map.md` | 1 (Chunk 3) | Synced to `a9b172f4` (Work Area 1b **F1–F16 + F-UFE** — `323/323` captures, `276/276` `fml-diff`, Deviation `#1` preserved, 100% 0-ULP) |
| `calc-engine` | `calc_engine` (rewired onto `pkg/calc_doc_model`) | `docs/design/calc_engine-map.md` | 1 (Chunk 4) / 2 (C2-1 rewire) | Synced to `a9b172f4` (Work Area 1b **E1–E22** — `1,719/1,719` captures, `1,000/1,000` DAGs / `24,154/24,154` probes, `8/8` S1–S8, Deviations `#2–#6` preserved, 100% 0-ULP) |
| `calc-ffi` (C ABI layers 1–3) | `calc_ffi` | `docs/design/calc_ffi-map.md` | 1 (Chunk 5) | Synced to `a9b172f4` (Work Area 1b **FFI1–FFI13** — **`52/52` `dna_*` (+ `dna_convert`) + `5/5` `dnacalc_rt_*`**, `10/10` C11 incl. `unload.c`, `libdnacalc.a` `bridge_syms=0`) |
| `CalcVBA` (`calcvba-ovba`) / `DnaCalc/BloodBasic` (`pkg/vba_ovba`) | `calc_ovba_api`, `calc_vba_bridge` | `docs/design/calc_vba_bridge-map.md` | 2 (Chunk C2-0 / Pure-Blood Swap) | Pure-Blood `DnaCalc/BloodBasic` `pkg/vba_ovba@430d04ec` (`caps: []`, `0` FFI, `wasm32-wasip1` `4.4M` MVP binary; Rust `calcvba-bridge` retired; unanimous Phase C: `--milestone c2-3` `13/13` PASS, `--self-test` `15/15` PASS, `ovba-diff` `41/41` `0d` SHA-256 vs Rust `calcvba-ovba@8f658e99`, `calc_vba_bridge` VM `1/1`, Forensic Auditor `AUDIT PASS`) |
| `calc-xml` | `calc_xml` | `docs/design/calc_xml-map.md` | 2 (Chunk C2-1) | Synced to `a9b172f4` (`0` upstream deltas in `df269046..a9b172f4` — `caps: []`, `xml-diff` `118/118` 0d) |
| `calc-doc-model` | `calc_doc_model` | `docs/design/calc_doc_model-map.md` | 2 (Chunk C2-1) | Synced to `a9b172f4` (Work Area 1b **M1–M11** — `caps: []`, `doc-model-diff` `8/8` 0d) |
| `calc-doc` (C2-2 + C2-3 OOXML Loader, Preserving Writer, VBA Write & Session Codec) | `calc_doc` | `docs/design/calc_doc-map.md` | 2 (Chunks C2-2 & C2-3) | Synced to `a9b172f4` (Work Area 1b **D1–D15** — `caps: []`, `doc-open-diff` `115/115` `0d`, `doc-roundtrip-diff` `108/108` `0d` `ok=107`; C2-4 `xlsb/`/`xls/` + **D16** next) |
| `calc-host`, `CalcVBA` (native), `CalcForms`, add-ins, UI | Campaign 2+ packages (`C2-4+`) | TBD | 2+ | In progress / Planned |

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

## Chunk 5 BloodCell Parity Verification & Campaign 1 Final Sync Audit

Verified uncached (`BLOOD_NO_VERDICT_CACHE=1`) against read-only `DnaCalc` commit `77ec2d12ff138f566a396ca492e795b833f336f1` (`DNACALC_DIRTY=0`; Rust Resync Pass queued as Post-Chunk-5 Deliverable 2). `pkg/calc_ffi` implements all three C ABI layers (`dnacalc_functions.h`, `dnacalc_formulas.h`, `dnacalc.h`) plus the `DNA Calc — BloodCell Edition` CLI (`--version`/`--about`) with `0` `unsafe` keywords in `.blood`, `0` `std.Unsafe` outside `pkg/calc_ffi`, `6/6` pure core packages declaring `caps: []` and zero `ffi`, `0` external `libs`/`ld_flags`, and Critic-approved `docs/design/calc_ffi-{audit,map}.md`.

### Verbatim `./tools/parity-gate --milestone chunk5` Totals (`23/23 PASS`, `569.17s`)

```text
=== BloodCell Parity Gate --milestone chunk5 ===
  [PASS] blood check                    ok: check [0.01s]
  [PASS] blood lint                     ok (0 warnings/errors; 163 advice) [2.42s]
  [PASS] blood test --all-reaching --release ok passed=746/746 (failed=0 skipped=0; 5/5 VM-refused verified) [310.97s]
  [PASS] blood test --engine vm         ok passed=5/5 (1:1 match with 5 native VM-refused) [225.09s]
  [PASS] x87 (AMD)                      252/252 (EXP=139/139, LN=113/113, vs Rust 0 diffs) [0.05s]
  [PASS] x87-hw (x86_64)                252/252 HybridAmd + CW/SW 111 + ops 2201 (GenuineIntel) [0.00s]
  [PASS] arm-batch (AMD)                224/224 (answers-amd=224/224, vs Rust 0 diffs) [0.06s]
  [PASS] intel-batch (AMD)              558/558 (lb=222/222, ord=336/336, vs Rust 0 diffs) [0.17s]
  [PASS] intel-batch (Intel)            558/558 vs Rust (557/558 vs silicon, 0 diffs) [0.16s]
  [PASS] syntax-diff                    2042 captures + 16 edge (2058/2058, rt=2054, 0 diffs) [0.19s]
  [PASS] sweep-check                    532/532 sweep + 16/16 unheld + 3/3 trim + 549/549 decls [0.02s]
  [PASS] witnesses (288 files)          41017+13pin/41030 (unexp=0, strict=fail/13, vs Rust 0 diffs) [1.71s]
  [PASS] func-captures (90 files)       82865+31rej+260nm+4663mf/87819 (mm=0, vs Rust 0 diffs) [22.65s]
  [PASS] fml-captures (3 files)         323/323 (mm=0, vs Rust 0 diffs) [0.07s]
  [PASS] fml-diff                       276/276 vs Rust (259v+16cf+1ef, 0 diffs) [0.07s]
  [PASS] engine-captures (7 files)      1719/1719 (mm=0, vs Rust 0 diffs) [0.20s]
  [PASS] engine-s1-s8                   8/8 scenarios PASS (RecalcTrace + PoolTasks) [0.02s]
  [PASS] engine-dag-fuzz (1000 DAGs)    1000/1000 DAGs, 24154/24154 probes (ser==par==Rust, 0 diffs) [1.40s]
  [PASS] planted faults (neg)           drv=4/4 x87=4/4 wit=2/2 fml=2/2 eng=2/2 ffi=6/6 caught [0.07s]
  [PASS] ffi-build                      ok (.so/.a/.h/cli fresh, 0 macro collisions) [0.01s]
  [PASS] ffi-symbols                    51/51 dna_* + 5/5 dnacalc_rt_* (.so & .a, 0 leaks) [0.11s]
  [PASS] ffi-c11-abi                    9/9 C11 (.so & .a, mortgage+explain+loan byte-exact) [3.65s]
  [PASS] cli-branding                   piped+5 PTY modes PASS (Amber #FFB301/214, Licence: MIT, 0 red) [0.03s]
RESULT: PASS (23/23 checks, BLOOD_NO_VERDICT_CACHE=1, 569.17s)
```

| Check / Corpus | Mode / Scope | Result |
|---|---|---|
| Canonical Parity Gate (`./tools/parity-gate --milestone chunk5`) | Full 23-check uncached gate (`BLOOD_NO_VERDICT_CACHE=1`) | `23 / 23 PASS` in `569.17s` (`0` diffs across ALL Chunk 1–4 corpora + all Chunk 5 FFI & branding gates) |
| Blood workspace tests (`--all-reaching --release` + `--engine vm`) | All 9 workspace packages (`calc_value`, `calc_soft87`, `calc_x87_hw`, `calc_syntax`, `calc_func`, `calc_fml`, `calc_engine`, `calc_ffi`, `parity_driver`) | `746 / 746` native release tests PASS (incl. `30 / 30` `pkg/calc_ffi`) + `5 / 5` VM tests PASS (`0` lint warnings/errors) |
| Exported C ABI Symbols (`libdnacalc.so` & `libdnacalc.a` + `dnacalc_blood.h`) | `nm -D` (`.so`) & `nm -g` (`.a`) cross-checked vs live `$DNACALC_ROOT` `.rs` & `.h` | `51 / 51` `dna_*` (`14` L1 + `17` L2 + `20` L3) + `5 / 5` `dnacalc_rt_*`, `0` leaked symbols on BOTH `.so` & `.a`, `0` `DNA_*` macro collisions |
| C11 ABI & Upstream Examples (`cc -std=c11 -Wall -Wextra -Werror -pedantic -pthread`) | Both `libdnacalc.so` & `libdnacalc.a` (`9/9` runs) | `9 / 9` C11 PASS incl. `test_layout_assert`, `test_abi_full` (`356 / 356`, `trap=0`), and byte-exact stdout match on `mortgage.c`, `explain.c`, and `loan_in_memory.c` |
| Edition CLI Branding (`docs/specs/EDITION_BRANDING.md` §3.4) | `target/blood/dnacalc` `--version`/`-V`/`--about` piped + 5 PTY modes (`truecolor`, `256color`, `NO_COLOR=1`, `NO_COLOR=""`, `TERM=dumb`) | `PASS` (Amber `#FFB301`/`214`, British `Licence: MIT`, em-dash `—`, column-9 alignment, `0` ANSI red, `0` escape leaks in plain modes) |
| Negative Planted-Fault Probes (`--milestone chunk5` & `--suite ffi`) | Driver, x87, witnesses, fml, engine, and FFI probes | `20 / 20` caught (`drv=4/4 x87=4/4 wit=2/2 fml=2/2 eng=2/2 ffi=6/6`) |
| Live B1 / B2 / B3 Checksum Parity (`bench-engine` vs Rust) | Serial & parallel-4 vs `parity-driver-rust` | `0` diffs on `b1`, `b2`, `b3` (exact FNV-1a match) |
| Independent Forensic Audit (`auditor_chunk5_forensic`) | Anti-hardcoding, dynamic C11 probe on `.so` & `.a`, freshness, `ldd`, boundary & repo hygiene | **CLEAN** (`0` integrity violations, `0` `unsafe` in `.blood`, `0` `std.Unsafe` outside `pkg/calc_ffi`, `6/6` pure crates `caps: []`, `DNACALC_DIRTY=0`) |
| **Campaign 1 Final Sync Audit (`77ec2d12ff138f566a396ca492e795b833f336f1`)** | **All 9 workspace packages (`calc_value`..`calc_ffi` + `parity_driver`)** | **100% synced & bit-exact (`0 ULP`) across all Campaign 1 crates, 5 Excel oracle corpora (`131,925` rows), 51/51 native C ABI symbols, and CLI branding (`DNACALC_DIRTY=0`)** |

## Deliverable 2 — Rust Resynchronization (`77ec2d12` → `278a68fb`)

Resynchronized all 8 Campaign 1 BloodCell packages (`calc_value`, `calc_soft87`, `calc_x87_hw`, `calc_syntax`, `calc_func`, `calc_fml`, `calc_engine`, `calc_ffi`) + `tools/parity-gate` across **`900` upstream commits** (`77ec2d12ff138f566a396ca492e795b833f336f1` → `278a68fb4147d0d954cb6c0c8b82d635f5a2d31e`, `2026-12-29T18:08:42+02:00`; `DNACALC_DIRTY=0`) per Critic-approved [`docs/design/rust-sync-77ec2d12-to-278a68fb.md`](design/rust-sync-77ec2d12-to-278a68fb.md) (**51 / 51** Must-Port items across Waves R1–R5, preserving all **6 / 6** Excel-exact fixes in [`docs/deviations/EXCEL_VS_RUST.md`](deviations/EXCEL_VS_RUST.md)):

| Wave | Scope & Items | Key Synced Invariants & Verified Results (`BLOOD_NO_VERDICT_CACHE=1`) |
|---|---|---|
| **Wave R1** | `pkg/calc_value`, `pkg/calc_soft87`, `pkg/calc_x87_hw` (**X1–X4**, **X5** `same_bits.blood`, **X6**, **X10**) | Full Intel x87 silicon model upgrade closing row `87` `EXP` (`0x3fe9beba0a17700f` → **`558 / 558`** Intel silicon, `0` diffs), AMD `F2XM1_AMD_P[3].m`, Apple Silicon Intel default, Windows-on-ARM 64-bit x87 probe, `SameBits` (`f64_larger`/`f64_smaller`/`f64_whole_power`), `409.5` max row height, `GridArea.joined`/`join_all`, `CalcValue.is_plain`. |
| **Wave R2** | `pkg/calc_func` (**X5** zero system `libm`, **X7–X9**, **G1** part 1) | `0` production `std.f64.{sin,cos,tan,exp,ln,log,pow,min,max,clamp}` across `calc_value`/`calc_soft87`/`calc_func`; `bounds_lifted_text` & `ERROR.TYPE` >255 UTF-16 → `3.0`; `CellReader.read_ready_area` + excluded-row `SUMIF*`/`COUNTIFS`/`D*` non-circularity; `41,030/41,030` witnesses + `87,819/87,819` captures (`0` diffs). |
| **Wave R3** | `pkg/calc_fml` (**F1–F15**, **G1** part 2) | `register_id` call-through-value, `HYPERLINK` array+array + `bounds_lifted_text` 255-unit cap, sparse `SheetReadyRead` companion service, `LAMBDA`/name `tail: true` & `1×1` near-zero, `own_calls`/`joins_references`/`draws`, 3-D `named_span`, `overwrites`, 1-row `[@Column]` `across`, `without_signed_zeros`, `whole_lines`/`(1,max)`, `name_shows_intersection`, `bind_text` vs `bind_text_with_spill`, `relocated_sorted`/`shortened` (preserving Deviation `#1`), `after_cut`; `323/323` captures + `276/276` `fml-diff` (`0` diffs). |
| **Wave R4** | `pkg/calc_engine` (**D1–D3**, **E1–E18**, **G1** part 3, **G2**, **G4** part 1) | Valueless file-loaded cycle `""` start (**E1**, closing all `666/666` Family `f6` `engine-dag-fuzz` diffs → `1,000/1,000` DAGs / `24,154/24,154` probes `0` diffs), `DataTable` overhaul + `table_waits.blood` (**D1**, **E8**), `settled_names` (**D2**, **E11**), `number_format_like`/`builtin_number_format` (**D3**), `EvalSelection.SinglePass` (**E3**), sparse `SheetReadyRead.Live` (**E4**), spilled `SUBTOTAL` (**E5**), CSE `cell_by_cell` + `keep_circular` `cached_arrays` (**E12**), selective hidden-row invalidation (**E13**), dynamic `wave_limit(state)` (`32..=1024`, **E14**), `SetTables` spill blocking over blanks (**E17**), preserving Deviations `#2–#6`. |
| **Wave R5** | `pkg/calc_ffi`, `tools/parity-gate`, `docs/design/*-{audit,map}.md`, `docs/RUST_SYNC.md` (**C1–C5**, **G4** part 2) | `HYPERLINK` `[0,1]` collapse + `bounds_lifted_text` 255-unit cap in `direct.blood` + 5 ported `text.rs` assertions (**C1**); `program_entry_in("=")` as General text (**C2**); Apple Silicon `DNA_PROCESSOR_DEFAULT` → `DNA_PROCESSOR_INTEL` (**C3**); `bc_pin_dso_nodelete` static constructor in `c/fpu_guard.c` (**C4**); `tools/parity-gate` Intel silicon `558/558` + verbatim `unload.c` gate (**C5**). Verified: `pkg/calc_ffi` `31/31 PASS` (`0` lint); `--suite ffi` **`5/5 PASS`** (`51/51 dna_* + 5/5 dnacalc_rt_*`, `0` leaks, **`10/10 C11` incl. `unload.c` `ended\n` `EXIT=0`**); `--suite intel` **`2/2 PASS`** (`558/558` AMD + **`558/558` Intel silicon `0` diffs**); `--self-test` **`12/12 PASS`**; `--quick-status --milestone chunk5` **`14/14 PASS`** (`4.60s`, `972` chars); clean-env `parity-stop-hook.sh` `EXIT=0` (`4.74s`). |

## Deliverable 2b — Catch-Up Resynchronization (`278a68fb` → `487f6c21`)

Completed catch-up resynchronization across **`+36` upstream commits** (`278a68fb4147d0d954cb6c0c8b82d635f5a2d31e` → `487f6c21b10b0bd94f058cc0533047cc2b9bef87`, `2026-12-29T23:42:59+02:00`; `+936` total from `77ec2d12`; `DNACALC_DIRTY=0`) per Critic-approved [`docs/design/rust-sync-278a68fb-to-487f6c21.md`](design/rust-sync-278a68fb-to-487f6c21.md) (**16 / 16** Must-Port items across Waves 2b-1..2b-3 + **7 / 7** Mandatory Worker Guardrails `G2b-1..7`, preserving ALL **6 / 6** Excel-exact fixes in [`docs/deviations/EXCEL_VS_RUST.md`](deviations/EXCEL_VS_RUST.md); `0` upstream deltas in `calc_value`, `calc_soft87`, `calc_x87_hw`, `calc_syntax`, and `calc_ffi`):

| Wave | Scope & Items | Key Synced Invariants & Verified Results (`BLOOD_NO_VERDICT_CACHE=1`) |
|---|---|---|
| **Wave 2b-1** | `pkg/calc_func` (**C2b-1..3**, **G2b-5** part 1) | `FunctionFileForm.base` (**C2b-1**), cross-sheet multi-area `CELL("address", ref)` first-area qualification (**C2b-2**), `CellInfoToken.Escaped { ch: u32 }` + trailing scaling comma rule + 2-section color rule (**C2b-3**). Verified: `pkg/calc_func` `54/54 PASS` (`0` lint), `--suite sweep` (`532/532`), `--suite witnesses` (`41,030/41,030`), `--suite func-captures` (`87,819/87,819`, `0` diffs). |
| **Wave 2b-2** | `pkg/calc_fml` (**F2b-1..5**, **G2b-2**, **G2b-3**, **G2b-6**, **G2b-7**) | `IFERROR`/`IFNA` fallback reference & blank-cell preservation (`fallback_reference`, `range_fallback`, per-arg `place_for_argument`, **F2b-1**), generalized recursive 3-D `named_span` (**F2b-2**), legacy `@` readback overhaul (`ReadbackShape.Untold`, `Union`/`Intersection`/`Grouping`, `SWITCH`/`IFS` `paired_result`, 2-arg `INDEX` excluding `TRIMRANGE(`, `@XLOOKUP` `LookupRange`, **F2b-3**), `ReferenceOperand.instantiate_for_record -> Result` cross-sheet criteria (**F2b-4**), copy/fill `keeps_second` preserving Deviation `#1` (**F2b-5**). Verified: `pkg/calc_fml` `265/265` native + `2/2` VM (`267/267 PASS`, `0` lint), `--suite fml-captures` (`323/323`), `--suite fml-diff` (`276/276`, `0` diffs). |
| **Wave 2b-3** | `pkg/calc_engine`, `tools/parity_driver/engine_captures.blood`, `docs/RUST_SYNC.md`, `docs/design/*-{audit,map}.md` (**D2b-1**, **E2b-1..7**, **G2b-1**, **G2b-4**, **G2b-5** parts 2–3, **G2b-7**) | Minimal Campaign 1 `AutoFilter` + `Table.filter` + `WorkbookOp.SetAutoFilter` + `Definitions.{filters, hidden_rows_count_as_filtered}` + structural `move_auto_filter` (**D2b-1**); filtered-sheet `SUBTOTAL`/`AGGREGATE` lossless `filtered_rows` union + `filter_goes`/`filter_reaches`/`rows_hidden_again`/`filter_applied_again` + `below_header` + `last_used_column` + `try_reuse_unchanged` SUBTOTAL `dependencies` check (**E2b-1**); Unicode `HostFacts.sheet_named` (**E2b-2**); CSE `cell_by_cell` adaptive retry loop via `CseProbe` (**E2b-3**); `rebuilt_holding_results` preserving `entered` (**E2b-4**); `reach_new_rows` reversed-row `A3:A2` (**E2b-5**); `ScheduleStep.Begin { wave_limit: u32 }` (**E2b-6**); `engine_review_tests.blood` `SUM(Ja!A2:Ja!B3)` (**E2b-7**); strictly preserving Deviations `#2–#6`. Verified: `pkg/calc_engine` **`314/314` native release + `3/3` VM (`317/317 PASS`, `0` lint)**; all 5 artifacts rebuilt (`parity_driver`, `libdnacalc.so`, `dnacalc_blood.h`, `libdnacalc.a`, `dnacalc`); `--suite engine-captures` (`1,719/1,719`, `0` diffs); `--suite engine-s1-s8` (`8/8 PASS`); `--suite engine-dag-fuzz` (`1,000/1,000` DAGs, `24,154/24,154` probes, `ser==par==Rust`, `0` diffs); `--suite ffi` **`5/5 PASS`** (`51/51 dna_* + 5/5 dnacalc_rt_*`, `0` leaks, `10/10 C11` incl. `unload.c`); `--quick-status --milestone chunk5` **`14/14 PASS`** (`5.43s`, `972` chars); clean-env `parity-stop-hook.sh` `EXIT=0` (`4.88s`). |

## Campaign 2 — Chunk C2-1 Parity Verification (`calc_xml`, `calc_doc_model`, `calc_engine` Rewire)

Verified uncached (`BLOOD_NO_VERDICT_CACHE=1`) on Blood `v0.0.27` against pinned read-only `DnaCalc` commit `df26904663ca356d8e2217c9f84227b7cc408e0c` (`DNACALC_DIRTY=0`). Implemented pure-Blood `pkg/calc_xml` (`caps: []`, first-party `pkg/xml`, zero FFI/unsafe) and `pkg/calc_doc_model` (`caps: []`, `std.json.Pull`, deterministic `186` preset shapes via `tools/gen_preset_shapes.py`, zero FFI/unsafe) plus additive `pkg/calc_value/address.blood`; rewired `pkg/calc_engine` and `pkg/calc_ffi` onto `pkg/calc_doc_model` (deleting Campaign 1 `pkg/calc_engine/model_types.blood` and `pkg/calc_engine/model_root.blood` stubs); retained `calc_catalogue` in `pkg/calc_func` (`532/532` sweep + `549/549` decls, zero duplication); Critic-approved [`docs/design/calc_xml-audit.md`](design/calc_xml-audit.md), [`docs/design/calc_xml-map.md`](design/calc_xml-map.md), [`docs/design/calc_doc_model-audit.md`](design/calc_doc_model-audit.md), and [`docs/design/calc_doc_model-map.md`](design/calc_doc_model-map.md).

### Verbatim `./tools/parity-gate --milestone c2-1` Totals (`10/10 PASS`, `43.78s`)

```text
=== BloodCell Parity Gate --milestone c2-1 ===
  [PASS] blood check                    ok: check [0.02s]
  [PASS] blood lint                     ok (0 warnings/errors; 7 advice) [3.31s]
  [PASS] blood test (c2-1, --release)   ok passed=109/109 (failed=0 skipped=0 refused=0) [38.78s]
  [PASS] calc_ovba_api (VM)             ok passed=3/3 (VM pure) [1.04s]
  [PASS] calcvba-bridge cargo test      ok 3/3 Rust C-ABI tests passed [0.05s]
  [PASS] xml-diff                       118/118 (0d, xml=78 rels=29 ui=5 probes=6) [0.05s]
  [PASS] doc-model-diff                 8/8 (0d, batches=4 nf=55 probes=3) [0.04s]
  [PASS] ovba-diff                      41/41 (0d, Rust==Blood SHA-256) [0.03s]
  [PASS] c2-planted-faults (neg)        driver=4/4 + file-level=4/4 caught (sha256, status, count, drop) [0.02s]
  [PASS] libdnacalc.a purity            dag=clean archive=regular libdnacalc.a bridge_syms=0 [0.39s]
RESULT: PASS (10/10 checks, BLOOD_NO_VERDICT_CACHE=1, 43.78s)
```

| Check / Corpus | Mode / Scope | Result |
|---|---|---|
| Canonical C2-1 Gate (`./tools/parity-gate --milestone c2-1`) | Uncached (`BLOOD_NO_VERDICT_CACHE=1`) | `10 / 10 PASS` (`43.78s`, `0` lint warnings/errors, `libdnacalc.a` `bridge_syms=0`) |
| `xml-diff` (`pkg/calc_xml` vs Rust `calc-xml`) | Live fixture XML + rels + RibbonX + probes | `118 / 118` (`0d`, `xml=78 rels=29 ui=5 probes=6`; raw stdout SHA-256 `212bf3fb...` exact match) |
| `doc-model-diff` (`pkg/calc_doc_model` vs Rust `calc-doc-model`) | Live batch JSON + builtin number formats + probes | `8 / 8` (`0d`, `batches=4 nf=55 probes=3`; raw stdout SHA-256 `049337a1...` exact match) |
| `ovba-diff` (`pkg/calc_vba_bridge` vs Rust `calcvba-ovba`) | Round-trip + hostile CFB SHA-256 parity | `41 / 41` (`0d`, Rust==Blood SHA-256) |
| `pkg/calc_xml` unit & VM suites | `--release` & `--engine vm` (`caps: []`) | `25 / 25` native release + `25 / 25` VM (`0` failed/skipped/refused) |
| `pkg/calc_doc_model` unit & VM suites | `--release` & `--engine vm` (`caps: []`) | `44 / 44` native release + `44 / 44` VM (`0` failed/skipped/refused) |
| Zero-Regression Campaign 1 Gate (`./tools/parity-gate --milestone chunk5`) | Full 23-check uncached gate + `@budget` probe | `23 / 23 PASS` (`900 / 900` `--all-reaching --release` + `4 / 4` VM, `305.53s`; `6 / 6` `@budget(max_heap_allocs: 0)` verified via `blood test pkg/calc_engine --release -k budget` `9 / 9 PASS`; `0` diffs across all Campaign 1 corpora & FFI) |
| Harness Self-Test & Quick Status (`--self-test`, `--suite c2-all`, `--quick-status --milestone c2-1`) | Uncached (`BLOOD_NO_VERDICT_CACHE=1`) | `--self-test` `15 / 15 PASS` (`56.94s`), `--suite c2-all` `8 / 8 PASS` (`1.78s`), `--quick-status --milestone c2-1` `6 / 6 PASS` (`0.21s`, `494` chars) |
| Independent Forensic Audit (`auditor_c2_1_forensic`) | Anti-hardcoding, zero-FFI/unsafe, `libdnacalc.a` purity, deterministic `gen_preset_shapes.py`, `$DNACALC_ROOT` purity | **CLEAN** (`0` integrity violations, `0` `unsafe`/FFI leaks, `DNACALC_DIRTY=0`) |

## Campaign 2 — Chunk C2-2 Parity Verification (`pkg/calc_doc` Container, Crypto, Policy & OOXML Loader)

Verified uncached (`BLOOD_NO_VERDICT_CACHE=1`) on Blood `v0.0.27` against pinned read-only `DnaCalc` commit `df26904663ca356d8e2217c9f84227b7cc408e0c` (`DNACALC_DIRTY=0`). Implemented 100% pure-Blood `pkg/calc_doc` (`caps: []`, `81` `.blood` files, zero `ffi`/`unsafe`/`std.Unsafe`/`libm`, abstract `service calc_ovba_api.OvbaBridge` for OLE2 CFB decoupling): output-bounded OPC ZIP over `std.compress.deflate.inflate_consumed` + `std.crc32_ieee_update` (irregular-archive preservation, checked ZIP64 arithmetic, pre-rebuild aggregate expansion cap), pure-Blood FIPS-197 AES-128/192/256 ECB/CBC + MS-OFFCRYPTO Standard/Agile decryption + ECMA-376/XOR password verifiers (`MAX_SPIN = 10_000_000`, attribute escaping, `OpenPolicy.xml` enforcement), Strict Open XML & Hancom `mc:AlternateContent` normalization, deterministic `assets_data.blood` via `tools/gen_calc_doc_assets.py` (`4` assets, `95,156` raw bytes), and the complete `.xlsx`/`.xlsm`/`.xlam` OOXML loader (`load/` + `usual_form` retry). Fixed a genuine cross-page shared-formula pruning bug in `pkg/calc_doc_model/input.blood:FormulaText.same_storage` caught by ported upstream test `dc_hsa5_7__sparse_shared_members_retain_one_source`. Critic-approved [`docs/design/calc_doc-audit.md`](design/calc_doc-audit.md) and [`docs/design/calc_doc-map.md`](design/calc_doc-map.md).

### Verbatim `./tools/parity-gate --milestone c2-2` Totals (`12/12 PASS`, `63.54s`)

```text
=== BloodCell Parity Gate --milestone c2-2 ===
  [PASS] blood check                    ok: check [0.03s]
  [PASS] blood lint                     ok (0 warnings/errors; 7 advice) [3.76s]
  [PASS] blood test (c2-2, --release)   ok passed=257/257 (failed=0 skipped=0 refused=0) [50.92s]
  [PASS] calc_ovba_api (VM)             ok passed=3/3 (VM pure) [1.45s]
  [PASS] calc_doc (VM pure)             ok passed=7/7 (VM pure) [5.70s]
  [PASS] calcvba-bridge cargo test      ok 3/3 Rust C-ABI tests passed [0.41s]
  [PASS] xml-diff                       118/118 (0d, xml=78 rels=29 ui=5 probes=6) [0.04s]
  [PASS] doc-model-diff                 8/8 (0d, batches=4 nf=55 probes=3) [0.03s]
  [PASS] ovba-diff                      41/41 (0d, Rust==Blood SHA-256) [0.03s]
  [PASS] doc-open-diff                  115/115 (0d, 109+6p open=109 load=108) [0.69s]
  [PASS] c2-planted-faults (neg)        driver=4/4 + file-level=4/4 caught (sha256, status, count, drop) [0.02s]
  [PASS] libdnacalc.a purity            dag=clean archive=regular libdnacalc.a bridge_syms=0 [0.41s]
RESULT: PASS (12/12 checks, BLOOD_NO_VERDICT_CACHE=1, 63.54s)
```

| Check / Corpus | Mode / Scope | Result |
|---|---|---|
| Canonical C2-2 Gate (`./tools/parity-gate --milestone c2-2`) | Uncached (`BLOOD_NO_VERDICT_CACHE=1`) | `12 / 12 PASS` (`63.54s`, `257/257` C2-2 release tests, `0` lint warnings/errors, `libdnacalc.a` `bridge_syms=0`) |
| `doc-open-diff` (`pkg/calc_doc` vs Rust `calc-doc`) | Live `$DNACALC_ROOT` OOXML fixtures + encrypted password probes | `115 / 115` (`0d`, `109` `.xlsx`/`.xlsm`/`.xlam` + `6` password probes, `open=109`, `load=108`; byte-identical JSONL SHA-256 `ed173af1...`) |
| `pkg/calc_doc` unit & integration suites | `--release` & `--engine vm` (`caps: []`, `blood lint pkg/calc_doc`) | `146 / 146` native release (`72` unit incl. `4` FIPS-197/SP-800-38A AES + `74` integration) + `7 / 7` VM pure (`0` failed/skipped/refused, `0` lint findings) |
| `tools/parity_driver` live CFB encrypted & driver tests | `--release` (wired with `calc_vba_bridge.Live`) | `32 / 32` native release PASS (incl. live OLE2 CFB encrypted-fixture decrypt & wrong/missing password checks) |
| Adversarial Differential Probes (`challenger_c2_2_ooxml_diff` & `challenger_c2_2_security_crypto`) | Live Rust vs BloodCell `compare-doc` + OpenSSL (`cryptography`) | `7,134 / 7,134` novel `$DNACALC_ROOT` workbooks `0d` (`213.95 MiB`, `9,739` sheets, `680,847` cells, `7,834 ms` vs Rust `13,793 ms` — **1.76× faster than Rust**, byte-identical SHA-256 `6598ba02...`) + `25 / 25` rich synthetic OOXML `0d` + `70 / 70` hostile ZIP/OPC/XML/MS-OFFCRYPTO `0d` + `300 / 300` randomized OpenSSL AES-128/192/256 ECB/CBC vectors `0d` |
| Zero-Regression Campaign 1 Checks | `--suite ffi`, `--quick-status --milestone chunk5`, `calc_doc_model`+`calc_engine` | `--suite ffi` `5 / 5 PASS` (`51/51 dna_* + 5/5 rt`, `0` leaks, `10/10 C11` incl. `unload.c`); `--quick-status --milestone chunk5` `14 / 14 PASS` (`5.84s`, `ffi-build: fresh`); `calc_doc_model` + `calc_engine` `366 / 366 PASS` (`0` regressions from `input.blood` fix) |
| Harness Self-Test, Quick Status & Stop Hook | `--self-test`, `--suite c2-all`, `--quick-status --milestone c2-2`, clean-env `parity-stop-hook.sh` | `--self-test` `15 / 15 PASS` (`58.31s`), `--suite c2-all` `8 / 8 PASS` (`1.28s`), `--quick-status --milestone c2-2` `7 / 7 PASS` (`0.90s`, `572` chars), clean-env `parity-stop-hook.sh` `EXIT=0` (`1.05s`, empty stdout) |
| Independent Forensic Audit (`auditor_c2_2_forensic`) | Anti-hardcoding, `caps: []`/zero-FFI/unsafe, `gen_calc_doc_assets.py` reproducibility, 4 fresh runtime-nonce `.xlsx` probes (`0d`), `libdnacalc.a` purity | **CLEAN** (`0` integrity violations, `libdnacalc.a` `bridge_syms=0`, `DNACALC_DIRTY=0`) |

## Campaign 2 — Chunk C2-3 Parity Verification (`calc_doc` Preserving OOXML Writer, VBA Write & Session Codec)

Verified uncached (`BLOOD_NO_VERDICT_CACHE=1`) on Blood `v0.0.27` against pinned read-only `DnaCalc` commit `df26904663ca356d8e2217c9f84227b7cc408e0c` (`DNACALC_DIRTY=0`). Implemented the complete pure-Blood preserving OOXML writer, VBA authoring writer, and session codec in `pkg/calc_doc` (`caps: []`, `155` `.blood` files, zero `ffi`/`unsafe`/`std.Unsafe`/`libm`, abstract `service calc_ovba_api.OvbaBridge`): two-pass dual-`span_crc` atomic ZIP preservation & ZIP32 bounds, canonical XML splicing & nested `<extLst>` safety (`save_array_metadata.blood`), checked DrawingML/VML anchor relocation (`save_structural.blood`), full ECMA-376 element schema ordering across sheets, drawings, charts, pivots, controls, tables, filters, conditional formats, validations, views, slicers, sparklines, themes, properties, custom XML, and `save_file_form`/`save_deleted_sheets`/`save_template_merge`, `vba_write.blood` (`VBA_MAX_MODULES=1024`, Win-1252/NUL/forbidden-`Attribute` guards, `compress_vba_stream` round-trip verification), and `session.blood`/`session_look.blood` routing cleanly through `open` → `load` → `prepare_edit` → `prepare_save` → `write`. Updated `pkg/calc_doc_model/root.blood` to allocate globally unique workbook lineages via `std.sync.next_unique_id()` (`SaveRefusal.ForeignModel`). Critic-approved [`docs/design/calc_doc-audit.md`](design/calc_doc-audit.md) and [`docs/design/calc_doc-map.md`](design/calc_doc-map.md).

### Verbatim `./tools/parity-gate --milestone c2-3` Totals (`13/13 PASS`, `362.85s`)

```text
=== BloodCell Parity Gate --milestone c2-3 ===
  [PASS] blood check                    ok: check [0.02s]
  [PASS] blood lint                     ok (0 warnings/errors; 7 advice) [4.22s]
  [PASS] blood test (c2-3, --release)   ok passed=434/434 (failed=0 skipped=0 refused=0) [264.28s]
  [PASS] calc_ovba_api (VM)             ok passed=3/3 (VM pure) [1.04s]
  [PASS] calc_doc (VM pure)             ok passed=7/7 (VM pure) [4.60s]
  [PASS] calcvba-bridge cargo test      ok 3/3 Rust C-ABI tests passed [0.28s]
  [PASS] xml-diff                       118/118 (0d, xml=78 rels=29 ui=5 probes=6) [0.05s]
  [PASS] doc-model-diff                 8/8 (0d, batches=4 nf=55 probes=3) [0.03s]
  [PASS] ovba-diff                      41/41 (0d, Rust==Blood SHA-256) [0.02s]
  [PASS] doc-open-diff                  115/115 (0d, 109+6p open=109 load=108) [0.65s]
  [PASS] doc-roundtrip-diff             108/108 (0d, ok=107) [0.86s]
  [PASS] c2-planted-faults (neg)        driver=4/4 + file-level=4/4 caught (sha256, status, count, drop) [0.02s]
  [PASS] libdnacalc.a purity            dag=clean archive=regular libdnacalc.a bridge_syms=0 [86.71s]
RESULT: PASS (13/13 checks, BLOOD_NO_VERDICT_CACHE=1, 362.85s)
```

| Check / Corpus | Mode / Scope | Result |
|---|---|---|
| Canonical C2-3 Gate (`./tools/parity-gate --milestone c2-3`) | Uncached (`BLOOD_NO_VERDICT_CACHE=1`, `reviewer_c2_3_gate` APPROVE) | `13 / 13 PASS` (`362.85s`, `434/434` C2-3 `--release` tests, `3/3` `calc_ovba_api` VM + `7/7` `calc_doc` VM pure, `0` lint warnings/errors, `libdnacalc.a` `bridge_syms=0`) |
| `doc-roundtrip-diff` (`pkg/calc_doc` vs Rust `calc-doc`) | Live `$DNACALC_ROOT` `.xlsx`/`.xlsm` fixtures (open → save → reopen → load → SHA-256) | `108 / 108` (`0d`, `ok=107`, byte-identical JSONL SHA-256 `b809734e...`; `0.7396s` vs Rust `0.8259s` — **10.5% faster**) |
| `pkg/calc_doc` & `tools/parity_driver` C2-3 Suites | `--release` & `--engine vm` (`caps: []`, `reviewer_c2_3_code` APPROVE) | `313 / 313` `pkg/calc_doc` native release + `7 / 7` VM pure + `42 / 42` `tools/parity_driver` (incl. `10` live `OvbaBridge` VBA/encrypted save tests); `177` new C2-3 tests / `1,503` asserts (`0` trivial asserts, `0` lint findings in `pkg/calc_doc` & `tools/parity_driver`) |
| Adversarial Round-Trip Stress (`challenger_c2_3_roundtrip_diff`) | Official `108` + `758` unseen real Excel workbooks + `48` crafted adversarial + planted faults | **`914 / 914` `doc-roundtrip` `0d`** (`758` unseen workbooks `3.0243s` vs Rust `3.9689s` — **23.8% faster than Rust**, byte-identical SHA-256 `4afbc636...`) + `48 / 48` crafted `doc-open` `0d` + `4/4` built-in & `8/8` file-level + `1/1` empty-stream negative probes caught |
| Adversarial Schema & Authoring Audit (`challenger_c2_3_authoring_schema`) | ECMA-376 schema order, file-form, nested `<extLst>`, checked anchors, `vba_write`, `session` | `50 / 50` adversarial `doc-open` `0d` + `43 / 43` adversarial `doc-roundtrip` `0d` + `108 / 108` upstream `doc-roundtrip` `0d` + all `177` C2-3 tests / `1,503` asserts audited (`0` stubs/skips) |
| Suite, Quick Status & Stop Hook | `--suite c2-all`, `--quick-status --milestone c2-3`, clean-env `parity-stop-hook.sh` | `--suite c2-all` `8 / 8 PASS` (`1.84s`), `--quick-status --milestone c2-3` `8 / 8 PASS` (`1.69s`, `632` chars), clean-env `parity-stop-hook.sh` `EXIT=0` (`1.99s`, empty stdout) |
| Independent Forensic Audit (`auditor_c2_3_forensic`) | Unanimous 5/5 Verification Wave: anti-hardcoding, binary freshness, `caps: []`/zero-FFI/unsafe, `6/6` cryptographic runtime-nonce `.xlsx`/`.xlsm` `doc-roundtrip` + `doc-open` (`0d`), `libdnacalc.a` purity | **CLEAN** (`0` integrity violations, `6/6` runtime-nonce `0d`, `libdnacalc.a` `bridge_syms=0`, `DNACALC_DIRTY=0`) |

## Work Area 1b — Full-Stack Rust Resynchronization (`df269046` → `a9b172f4`)

Resynchronized the entire implemented Campaign 1 + Campaign 2 (C2-0..C2-3) BloodCell stack on **Blood `v0.0.30`** across **`+1,042` upstream commits** (`df26904663ca356d8e2217c9f84227b7cc408e0c` → `a9b172f498785559a47d425cad347145cf8f7a57`, `DNACALC_DIRTY=0`) plus bumped `tools/bridges/calcvba-bridge` and `tools/parity-driver-rust` to `DnaCalc/CalcVBA` @ `8f658e997e963073a7bb6821623e1382539bc5af` (`0` deltas in `crates/calcvba-ovba`), per Critic-approved [`docs/design/rust-sync-df269046-to-a9b172f4.md`](design/rust-sync-df269046-to-a9b172f4.md) (**116 / 116** Must-Port items across Waves S1a, S1b, and S2, strictly preserving all **6 / 6** Excel-exact fixes in [`docs/deviations/EXCEL_VS_RUST.md`](deviations/EXCEL_VS_RUST.md) whose upstream line citations were re-verified LIVE at `a9b172f4`):

| Wave | Scope & Items | Key Synced Invariants & Consolidated Pre-Gate Results |
|---|---|---|
| **Wave S1a** | `calc_value` (**V1**), `calc_soft87` (**N1–N2**), `calc_syntax` (**S1**), `calc_doc_model` (**M1–M11**), `calc_func` (**C1–C29 + C-CP**), `calcvba-bridge` (**B1**), `parity-driver-rust` (**H1**) | `ErrorWithReason` (`V1`), `float_status` + `excel_last_sum` (`N1–N2`), `begins_grouping` (`S1`), `Serial`/`SortedKey`/`LeftOutOfSubtotals`/`label_field_*`/`Shape.text_link_now`/`ViewPart` (`M1–M11`), `CellReader.{read_unfiled, holds_a_cell}`, `HostFacts.{calculated_each_time, rows_were_hidden}`, `CallPurpose`, UTF-16 `FILTERXML`, `REGEX*` `ErrorWithReason`, `COUNTBLANK`/`SORTBY`/`SUMIF`/`GROUPBY`/`PIVOTBY`/`FORECAST.ETS*`/`CONVERT`/`XIRR`/`bond_*` (`C1–C29 + C-CP`). |
| **Wave S1b** | `calc_fml` (**F1–F16 + F-UFE**) | `SheetRead.{read_unfiled, holds_a_cell}`, `FmlBridgeControl.take_each_time`, `UserFunctionEffects.{purpose, watching, asked, withholding}`, `FormulaInstance.surely_reads`, `Instruction.{ImplicitOffset, WholeReference, KeepReferences}`, `with_lambda_intersections`/`without_lambda_intersections`, array near-zero, `refuses_a_blank_value`, `toolpak_error`, scalar `IF`/`IFERROR` blank preservation, preserving Deviation `#1` (`ref_transform.blood:3424-3445` & `L3508`). |
| **Wave S2** | `calc_engine` (**E1–E22**), `calc_ffi` (**FFI1–FFI13**), `calc_doc` (**D1–D15**), `tools/parity-gate` (**H2**), `tools/parity_driver` (`C5`/`F5`) | Placement settling, iterative seek-before-sweep (`Sought`/`surely_wait`/O(1) `caller_is_sought` & `waits_source`, 20k-row `a_circle_only_by_names_is_calculated_in_its_order`), `wait_cycle` hold, `came_before_spill`, `range_trials`, `read_unfiled` (`read_past`), `supersede_recalc_scoped` staged reuse (`only_inputs` + `rounded_before`), preserving Deviations `#2–#6`; **52nd** portable native C ABI symbol `dna_convert`, `int32_t` `dna_engine_free`/`dna_workbook_close`, `DNA_DATE`, `D1#`, multi-cell `dna_enter`; VML caption whitespace, chart `followed_edits`/`text_link_now`, rich `SortedKey`/`taken_in`, unreferenced `<si>` blanking, formula `vm` preservation (`D16` XLSB deferred to C2-4). |
| **Consolidated Pre-Gate Verification** | Fresh `parity-driver-rust@a9b172f4`, `parity_driver`, `libdnacalc.{so,a}`, `dnacalc_blood.h`, `dnacalc`, `calcvba-bridge@8f658e99` | `--suite c2-all`: **`8/8 PASS`** (`ovba 41/41 0d`, `xml 118/118 0d`, `doc-model 8/8 0d`, `doc-open 115/115 0d`, `doc-roundtrip 108/108 0d ok=107`); `--suite ffi`: **`5/5 PASS`** (`52/52 dna_* + 5/5 dnacalc_rt_*`, `0` leaks, `10/10` C11, branding PASS); Campaign 1 suites: `witnesses 41,030/41,030 0d`, `func-captures 87,819/87,819 0d`, `fml-captures 323/323 0d`, `fml-diff 276/276 0d`, `engine-captures 1,719/1,719 0d`, `engine-dag-fuzz 1,000/1,000 (24,154/24,154) 0d` *(full uncached `--milestone chunk5`, `--milestone c2-3`, `--self-test` owned by Phase C Gate Reviewer)*. |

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
