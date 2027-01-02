# Project: DNA Calc — BloodCell Edition (Campaign 1 Done; Campaign 2 Active)

**Edition:** `DNA Calc — BloodCell Edition` (MIT, Blood `0.0.27`)
**Synced Rust Oracle (`$DNACALC_ROOT`, strictly read-only):** `/home/antigravity/DnaCalc/DnaCalc`
- Synced HEAD SHA: `df26904663ca356d8e2217c9f84227b7cc408e0c` (`master`, `2026-12-30`; `+15` commits from `487f6c21` with `0` `.rs` deltas in Campaign 1 crates / `+951` total from `77ec2d12`)
- **Rule:** NEVER modify `$DNACALC_ROOT` and NEVER run `cargo` inside `$DNACALC_ROOT` (keep all Cargo build artifacts in `BloodCell/target/rust-oracle/`).
**Toolchain:** Blood `0.0.27` (`/home/antigravity/.blood/bin/blood`; prepend `export PATH="/home/antigravity/.blood/bin:$PATH"` in all shells/scripts).
- Authoritative `0.0.27` API reference: `/home/antigravity/.blood/toolchains/v0.0.27/share/skill/{std.sig,pkg.sig}` and `blood guide <topic>`.
**Host CPU & Vendor Rule:** This VM is `GenuineIntel` (Xeon 8581C) while Excel captures/witnesses were recorded on `AuthenticAMD` (Ryzen 7 4800H). Because 4 x87 instructions (`F2XM1`, `FYL2X`, `FPATAN`, `FPTAN`) differ by 1 ULP between AMD and Intel, all AMD-Excel ground-truth runs MUST explicitly select `Processor::Amd`, while `intel-batch` explicitly verifies BOTH `Processor::Amd` and `Processor::Intel`.

---

## Architecture

### Core Calculation Stack & Rust Crate Mapping
```
calc_value ──┬──▶ calc_soft87 ──┬──▶ calc_func (incl. catalogue + pure-Blood PCRE2 regex)
             │    calc_x87_hw ──┘           │
             │                              ▼
             ├──▶ calc_syntax ─────────▶ calc_fml (services: SheetRead, TraceReads, fails { EvalWait })
             │                              │
             └─────────────────────────▶ calc_engine (incremental + dynamic DAG, SlotMap, @derive(SoA), Worklist)
                                            │
                                            ▼
                                         calc_ffi (Layers 1, 2, 3 C ABI + --version/--about CLI branding)
```

| BloodCell Package | Rust `DnaCalc` Equivalent(s) | Capabilities | Key Architecture & Blood `0.0.25` Idioms |
|---|---|---|---|
| `pkg/calc_value` | `crates/calc-value` | `caps: []` | `CalcValue`, `CoreValue`, `CalcArray`, `ExcelText`, `WorksheetErrorCode`, `CellKey`/`GridArea` (`MAX_ROWS=1_048_576`, `MAX_COLUMNS=16_384`), generational IDs, `NumericMode`/`Processor`, Unicode case-folding & combining marks. |
| `pkg/calc_soft87` | `crates/calc-func/src/ported/excel_numeric/` (soft87, chains, crt_libm, crt_pow, gammaln, round15, tables) + `float_status.rs` | `caps: []` | Pure-Blood 80-bit extended-precision arithmetic (`std.u64.Wide`, `mul_wide`, `div_rem_wide`, `add_carry`, `sub_borrow`, `@overflow(wrap)`, `std.f64.{to_bits,from_bits}`) with exact AMD and Intel vendor transcendental models (`F2XM1`, `FYL2X`, `FPATAN`, `FPTAN`). Portable identically across `x86_64` and `aarch64`. |
| `pkg/calc_x87_hw` | `crates/calc-func/src/ported/excel_numeric/x87.rs` | `caps: []` + `ffi` (`c/x87_hw.c`) | Minimal isolated C shim (`c/x87_hw.c`, `#if defined(__x86_64__) \|\| defined(_M_X64)`) + Blood `extern service X87Shim` with **zero `unsafe`** in `.blood`. Saves/restores x87 control word (`CW_CORE = 0x133F`) + `fnclex`. Runtime/test gated via `std.os.host_arch_raw() is .Some(.X86_64)`. |
| `pkg/calc_syntax` | `crates/calc-syntax` + `crates/calc-fml/src/syntax/` | `caps: []` | Dialect/template keys (`FormulaForm`, `TemplatePlacement`, `SemanticTemplateKey`) + full Excel formula lexer, token stream, AST, parser, unparser/formatter (`u64` area math, parser depth/token limits). |
| `pkg/calc_func` | `crates/calc-catalogue` + `crates/calc-func` (36 families, 532 `function-sweep.tsv` + 16 `unheld.rs`) | `caps: []` | Full worksheet function bank (math/trig, stats/dist/ETS, financial/bonds, dates, text/format/collation, pure-Blood PCRE2 VM matching `ported/regex/` Excel quirks, lookup/ref/array/dynamic, engineering/Bessel/complex, logical/info/database/cube/unheld). Zero FFI/caps -> WASM32-clean. |
| `pkg/calc_fml` | `crates/calc-fml` (reference binding, compile, VM evaluator, legacy, array_form, callable, assist, rtd) + `crates/calc-macro-security` | `caps: []` | Reference vs. value evaluation, `@` implicit intersection, array lifting/broadcasting, `LET`/`LAMBDA`/HOFs, short-circuit control flow, `INDIRECT`/`OFFSET`/`INDEX`/`A1#` via Blood `service SheetRead`, forwarding wrapping layer `SheetRead.TraceReads` (`Shared<Mutex<...>>` + Control service + `..`), and `fails { EvalWait }`. |
| `pkg/calc_engine` | `crates/calc-engine` + calculation-relevant subset of `crates/calc-doc-model` | `caps: []` (`test_deps: [verify]`) | Full incremental + runtime-discovered DAG satisfying `docs/specs/ENGINE_INVARIANTS.md` (Invariants #1–#7, S1–S8, B1–B3, iterative Gauss-Seidel convergence, `MAX_WAVES=32`, `MAX_SIZING_EVALUATIONS=8`, `CLOSURE_EDGE_LIMIT`, `FILL_LIMIT`, `MAX_BLOCKS`, `MOST_CELLS`, `SHARED_CELLS`). Uses `provide { std.mem.Arena }`, `std.SlotMap`, `@derive(std.SoA)`, `std.Worklist`, leveled spatial block index, `RecalcTrace` (`Null`/`Capture`), `Tasks.Deterministic` -> `PoolTasks`, and `pkg/verify` finite-state `Model<S, A>` + `conform` + `verify.breaks`. |
| `pkg/calc_ffi` | `crates/calc-ffi-functions` (L1), `crates/calc-ffi-formulas` + `calc-formula-{kernel,host}` (L2), `crates/calc-hosting-ffi` (L3 in-memory calc subset) + CLI `--version`/`--about` | `ffi` (`@export`) | Layered C ABI (`dnacalc_functions.h`, `dnacalc_formulas.h`, `dnacalc.h`), UTF-16 `dna_char`, creator-thread affinity (`DNA_WRONG_THREAD`), versioned `dna_settings`, Layer 3 `.xlsx`/VBA/COM returning `DNA_NOT_MODELLED` in Campaign 1, plus `DNA Calc — BloodCell Edition` `--version`/`--about` CLI branding (Amber `#FFB301` on color TTY, plain when piped/`NO_COLOR`, British `Licence: MIT`). Built via `blood build calc_ffi --release --emit cdylib --emit-header ...`. |

### Differential Parity Harness Architecture (Chunk 0)
- **`./tools/parity-gate`**: Executable orchestrator script prepending `/home/antigravity/.blood/bin` to `$PATH`, always exporting `BLOOD_NO_VERDICT_CACHE=1`, resolving `$DNACALC_ROOT` (default `../DnaCalc`, override `--dnacalc-root <path>`).
- **`tools/parity-driver-rust/`**: Compiled Rust reference driver linking `$DNACALC_ROOT` crates, compiled strictly into `BloodCell/target/rust-oracle/` (`--release`, zero writes in `$DNACALC_ROOT`). Dual role:
  1. Live Rust oracle evaluator across all 5 corpora (running under `Processor::Amd` for AMD Excel truth, and both `Processor::Amd` & `Processor::Intel` on `intel-batch`).
  2. Canonical `ModelRoot` JSONL exporter for the 95 `.xlsx`-backed `.capture.json` files (plus the 5 self-contained `fn4_questions` captures) so BloodCell executes all 87,819 `calc-func` + 323 `calc-fml` + 1,719 `calc-engine` captures without needing `calc-doc` in Campaign 1.
- **`tools/parity_driver/`**: Compiled BloodCell differential driver consuming exact inputs / exported `ModelRoot` JSONL and emitting identical canonical JSONL (exact `u64` IEEE-754 hex bits, `-0.0`, error codes, strings, bools, array shapes, engine traces).
- **Stop Hook Contract (`tools/parity-stop-hook.sh`, 25s timeout):** `./tools/parity-gate --quick-status --milestone <ms>` MUST complete in `< 25s` (target `< 10s`) with `BLOOD_NO_VERDICT_CACHE=1` and place the concise pass/fail summary in the **last 1,500 characters** of output. Default `--milestone current` reads `.parity-milestone` (tracks highest completed chunk, starting at `chunk0` once Chunk 0 passes) so read-only Explorers/Critics during Chunk N+1 are not deadlocked while any regression in completed chunks blocks immediately.

---

## Code Layout

```
/home/antigravity/DnaCalc/BloodCell/
├── workspace.blood                  # Blood 0.0.25 workspace manifest (toolchain: "0.0.25", members, grants)
├── PROJECT.md                       # Living Campaign 1 master plan (this file)
├── TEST_INFRA.md                    # E2E differential oracle & test architecture (created in Chunk 0)
├── TEST_READY.md                    # E2E test suite readiness signal (published when Chunk 0 passes)
├── .parity-milestone                # Active completed milestone for --quick-status --milestone current
├── docs/
│   ├── RUST_SYNC.md                 # Living synced Rust SHA, date, and per-package parity table
│   ├── BLOOD_TOOLCHAIN_NOTES.md     # Blood 0.0.25 toolchain notes & gotchas
│   ├── BLOOD_LANGUAGE_TOOLING_REPORT.md # Finalized Blood v0.0.25 field report (Deliverable 1)
│   ├── specs/
│   │   ├── ENGINE_INVARIANTS.md     # S1–S8, B1–B3, 7 core engine invariants
│   │   └── EDITION_BRANDING.md      # BloodCell Edition naming, Strand + Amber #FFB301 palette, CLI format
│   ├── design/                      # Mandatory Pre-Code Complication Audits & Sync Maps
│   │   ├── calc_value-audit.md & calc_value-map.md
│   │   ├── calc_numeric-audit.md & calc_numeric-map.md
│   │   ├── calc_syntax-audit.md & calc_syntax-map.md
│   │   ├── calc_func-audit.md & calc_func-map.md
│   │   ├── calc_fml-audit.md & calc_fml-map.md
│   │   ├── calc_engine-audit.md & calc_engine-map.md
│   │   └── calc_ffi-audit.md & calc_ffi-map.md
│   └── deviations/
│       └── EXCEL_VS_RUST.md         # Logged minimal reproducers if Excel proves an upstream Rust bug
├── pkg/
│   ├── calc_value/                  # package.blood (caps: []), *.blood, *_tests.blood
│   ├── calc_soft87/                 # package.blood (caps: []), *.blood, *_tests.blood
│   ├── calc_x87_hw/                 # package.blood (caps: [], ffi c/x87_hw.c), c/x87_hw.c, *.blood
│   ├── calc_syntax/                 # package.blood (caps: []), *.blood, *_tests.blood
│   ├── calc_func/                   # package.blood (caps: []), families + catalogue + regex, *_tests.blood
│   ├── calc_fml/                    # package.blood (caps: []), reference/compile/eval/callable/assist
│   ├── calc_engine/                 # package.blood (caps: [], test_deps: [verify]), DAG/recalc/spill/model
│   └── calc_ffi/                    # package.blood (@export), Layers 1–3 C ABI + CLI --version/--about
├── tools/
│   ├── parity-stop-hook.sh          # Existing Antigravity Stop hook (25s timeout)
│   ├── parity-gate                  # Executable differential parity gate CLI (Chunk 0)
│   ├── parity-driver-rust/          # Compiled Rust oracle & .xlsx -> ModelRoot exporter (builds to target/rust-oracle/)
│   └── parity_driver/               # BloodCell compiled differential driver (workspace member)
└── target/                          # Gitignored build artifacts (rust-oracle/, blood binaries)
```

**Git Checkpoint Hygiene (CRITICAL):** `.gitignore` does NOT ignore `.agents/teamwork/`. NEVER run `git add -A` or `git add .` — always stage explicit deliverable paths (`workspace.blood`, `pkg/`, `tools/`, `docs/`, `PROJECT.md`, `TEST_INFRA.md`, `TEST_READY.md`, `.parity-milestone`, etc.) and verify `git status --short` shows zero `.agents/teamwork/` files staged before committing/pushing.

---

## Feature Inventory

Every feature discovered in Surveys 1, 2, and 3 is assigned a Campaign 1 milestone (0 unassigned):

| # | Feature | Description | Milestone | Source |
|---|---------|-------------|-----------|--------|
| 1 | Differential Parity Harness (`tools/parity-gate`) | `--self-test` (incl. planted 1-ULP & behavioral fault negative checks), `--record-baseline`, `--quick-status --milestone <ms>` (<25s, tail 1,500-char summary), `--dnacalc-root`/`$DNACALC_ROOT`, `BLOOD_NO_VERDICT_CACHE=1` | Chunk 0 | Survey 1, 2, 3 |
| 2 | Rust Reference Driver & `.xlsx` ModelRoot Exporter | Compiled Rust binary in `target/rust-oracle/` linking `$DNACALC_ROOT` read-only, running `Processor::Amd` (and `Intel` on `intel-batch`), exporting canonical `ModelRoot` JSONL for all 95 `.xlsx` + 5 self-contained captures | Chunk 0 | Survey 2 |
| 3 | BloodCell Workspace & Sync Baseline | `workspace.blood` (`toolchain: "0.0.25"`), `tools/parity_driver` skeleton, populated `docs/RUST_SYNC.md` (`77ec2d12ff`), `TEST_INFRA.md` & `TEST_READY.md`, `docs/BLOOD_TOOLCHAIN_NOTES.md` `0.0.25` update | Chunk 0 | Survey 1, 2, 3 |
| 4 | Core Value & Coordinate Model (`calc_value`) | `CalcValue`, `CoreValue`, `CalcArray`, `ExcelText`, `WorksheetErrorCode`, `CellKey`/`GridArea` (`1_048_576 × 16_384`), generational IDs, `NumericMode`/`Processor`, Unicode case-folding & combining marks | Chunk 1 | Survey 2 |
| 5 | Software 80-bit Extended Numerics (`calc_soft87`) | Pure-Blood float80 arithmetic (`std.u64.Wide`, `mul_wide`, `div_rem_wide`), Excel EXP/LN/LOG10/POWER chains, `crt_libm`, `crt_pow`, `gammaln`, `round15`, `float_status`, exact AMD & Intel vendor transcendental models (`F2XM1`, `FYL2X`, `FPATAN`, `FPTAN`) | Chunk 1 | Survey 1, 2, 3 |
| 6 | Hardware x87 Shim & Portability (`calc_x87_hw`) | Isolated `c/x87_hw.c` (`#if defined(__x86_64__) \|\| defined(_M_X64)`), CW save/restore (`0x133F`) + `fnclex`, Blood `extern service` (zero `unsafe`), `std.os.host_arch_raw()` `x86_64`/`aarch64` gating | Chunk 1 | Survey 1, 2, 3 |
| 7 | Formula Dialect, Lexer, Parser & Unparser (`calc_syntax`) | `FormulaForm`/`TemplatePlacement`/`SemanticTemplateKey` + complete Excel formula lexer, parser, AST, formatter (`u64` area math, parser limits), round-trip fuzzing (`0` diffs) | Chunk 1 | Survey 1, 2 |
| 8 | Numeric Oracle Gate (252 + 224 + 558) | 252/252 `x87_excel_ground_truth.tsv`, 224/224 `arm-batch/questions.tsv`, 558/558 `intel-batch/questions.tsv` (both AMD & Intel modes) 0-ULP match | Chunk 1 | Survey 1, 2 |
| 9 | Function Catalogue & Inventory Parity | `calc-catalogue` metadata (`FunctionId`, arity, param classes, lifting, `_xlfn.` prefixes) + exact implemented/deferred parity with live `function-sweep.tsv` (532 rows: 522 ticked, 4 repair, 6 deferred) & `unheld.rs` (16 entries) | Chunk 2 | Survey 1, 2 |
| 10 | Math, Trig, Rounding, Engineering & Complex Families | `arithmetic`, `math`, `rounding`, `rounding_more`, `engineering` (incl. Bessel & complex), `random`, `euro_tools` | Chunk 2 | Survey 2 |
| 11 | Statistics, Distributions, Regression, Matrices & ETS Families | `statistics` (incl. `ets.rs`, `c_sort.rs`), `distributions`, `aggregate`, `subtotal` | Chunk 2 | Survey 2 |
| 12 | Financial, Bonds, Dates & Lookup/Array/Dynamic Families | `financial`, `bonds`, `dates`, `lookup` (incl. `index.rs`), `offset`, `arrays`, `conditional`, `grouping`, `group_pivot`, `lambda_helpers` | Chunk 2 | Survey 2 |
| 13 | Text, Format, Collation, Pure-Blood PCRE2 Regex & Logical/Info/DB/Cube/Unheld Families | `text`, `text_functions`, `text_format`, `reference_text`, `wildcard`, pure-Blood PCRE2 VM (`ported/regex/` w/ UCD 16.0.0 + Excel quirks, `caps: []`), `comparison` (Windows/Root/Hangul collation), `logical`, `logical_more`, `error_fallback`, `information`, `database`, `cube_functions`, `host_facts`, `fetching`, `importing`, `unheld` | Chunk 2 | Survey 2, 3 |
| 14 | Function Bank Oracle Gate (41,030 Witnesses + 87,819 Captures) | 41,030/41,030 (100.0%, 0 ULP) on `witnesses/*.json` + 100.0% match vs. Rust on all 87,819 `calc-func/tests/captures/` (+ `docs/deviations/EXCEL_VS_RUST.md` if Excel proves any upstream Rust bug) | Chunk 2 | Survey 1, 2 |
| 15 | Formula Reference Binding & Evaluator (`calc_fml`) | Reference vs. value eval, structured refs, `@` implicit intersection, array lifting/broadcasting, `LET`/`LAMBDA`/HOFs, short-circuit control flow, `INDIRECT`/`OFFSET`/`INDEX`/`A1#` via Blood `SheetRead`, `TraceReads` wrapping layer, `fails { EvalWait }`, `assist` & `rtd` | Chunk 3 | Survey 1, 2, 3 |
| 16 | Formula Evaluator Oracle Gate (323 Captures + Fuzz) | 100.0% match vs. Rust on all 323 `calc-fml/tests/captures/`, ported `acceptance.rs` & `numbers_at_the_edges.rs`, `verify.compare` differential fuzzing | Chunk 3 | Survey 1, 2, 3 |
| 17 | Incremental + Runtime-Discovered DAG Engine (`calc_engine`) | Calculation-relevant `ModelRoot`/`OpBatch`, strict `placed`/`dynamic` edge split + epoch fast-path + `no_longer_read` overlap pruning, cold `EvalWait` parking, dynamic cycle stable hold, volatile dirty closure, spill rewave (`MAX_WAVES=32`, `MAX_SIZING_EVALUATIONS=8`), leveled spatial block index, Gauss-Seidel iterative convergence, safety bounds, `Arena`/`SlotMap`/`@derive(SoA)`/`Worklist`, `RecalcTrace` (`Null`/`Capture`), parallel waves (`Tasks.Deterministic` -> `PoolTasks`) | Chunk 4 | Survey 1, 2, 3 |
| 18 | Engine Verification, Model Checking & Benchmarks | 100.0% on 1,719 `calc-engine` captures, ported `acceptance`/`engine_review`/`kept_results`/`lookup_index`/`near_reads` & S1–S8, `pkg/verify` `Model<S, A>` `conform` + `verify.breaks`, 1,000-DAG differential fuzz (`serial == parallel == Rust`), `@budget(max_heap_allocs: 0)` hot-path wrappers, `blood profile --against` on B1/B2/B3 | Chunk 4 | Survey 1, 2, 3 |
| 19 | Layered C ABI (`calc_ffi` Layers 1, 2, 3) | `@export` C ABI matching `dnacalc_functions.h` (14 fns), `dnacalc_formulas.h` (17 fns), `dnacalc.h` (in-memory calc fns; `.xlsx`/VBA/COM returning `DNA_NOT_MODELLED`), UTF-16 `dna_char`, creator-thread affinity, versioned `dna_settings`, `0` C-boundary discrepancies vs. Rust | Chunk 5 | Survey 1, 2, 3 |
| 20 | Edition Branding, CLI Metadata & Final Sync Audit | Exact `--version` & `--about` (`DNA Calc — BloodCell Edition`, British `Licence: MIT`, ANSI Amber `#FFB301` on color TTY when `NO_COLOR` unset, plain otherwise), updated `docs/RUST_SYNC.md`, verbatim `parity-gate` + `blood profile --against` evidence report, `blood check && blood lint` green | Chunk 5 | Survey 1, 2, 3 |

---

## Milestones

Strict stage-gating: Chunk N+1 MUST NOT start until Chunk N passes 100% of its hard exit gate with `BLOOD_NO_VERDICT_CACHE=1`, passes Forensic Audit (binary veto), and is committed & pushed cleanly to `DnaCalc/BloodCell`.

| # | Name | Scope | Dependencies | Target Window | Status | Sub-Orch / Conv ID |
|---|------|-------|-------------|---------------|--------|--------------------|
| 0 | Chunk 0 — Parity Harness & Rust Sync Baseline | `workspace.blood`, `./tools/parity-gate`, `tools/parity-driver-rust/`, `tools/parity_driver/`, `docs/RUST_SYNC.md` baseline, `TEST_INFRA.md`, `TEST_READY.md` | Survey (done) | ~1.5–2h | DONE (`cad54b3`, 12/12 `--self-test` in 20.26s) | `sub_orch_chunk0` (`5794a7f4740a25c6ea94070409c58a9e`) |
| 1 | Chunk 1 — Core Values, Numerics & Syntax | `calc_value`, `calc_soft87`, `calc_x87_hw`, `calc_syntax` + Critic-approved audits/maps + 252/224/558 numeric gate + parser round-trip fuzz | Chunk 0 (done) | ~2–3h | DONE (`9626787`, 10/10 `--milestone chunk1` in 5.42s, 122/122 tests) | `sub_orch_chunk1` (`6101a9c7da215ab3e0745bf252db7f8e`) |
| 2 | Chunk 2 — Worksheet Function Bank (`calc_func`) | `calc_func` (532 functions / 36 families + pure-Blood PCRE2 regex, 3–4 parallel workers in 2–3 waves) + Critic-approved audit/map + 41,030 witnesses + 87,819 captures + sweep parity | Chunk 1 (done) | ~4–6h | DONE (`c5372e5`, 13/13 `--milestone chunk2` in 31.93s, 179/179 tests, 41,030 + 87,819 0 diffs) | `sub_orch_chunk2` (`60b75eb97ab9d9f37ae90b4f77b94880`) |
| 3 | Chunk 3 — Formula Evaluator (`calc_fml`) | `calc_fml` (`SheetRead`, `TraceReads`, `fails { EvalWait }`, `@`, lifting, `LET`/`LAMBDA`/HOFs) + Critic-approved audit/map + 323 captures + `acceptance` + `numbers_at_the_edges` + `verify.compare` fuzz | Chunk 2 (done) | ~2–3h | DONE (`aea8814`, 15/15 `--milestone chunk3`, 429/429 tests, 323/323 captures 0 diffs) | `sub_orch_chunk3` (`6bda22b8ce1f96b661ec81c74b659d23`) |
| 4 | Chunk 4 — Incremental Engine (`calc_engine`) | `calc_engine` (Invariants #1–#7, S1–S8, B1–B3, iterative convergence, safety bounds) + Critic-approved audit/map + 1,719 captures + `conform`/`breaks` + 1,000-DAG fuzz + `blood profile --against` | Chunk 3 (done) | ~3–4h | DONE (`13b1350`, 19/19 `--milestone chunk4`, 716/716 native + 5/5 VM tests, 1,719/1,719 captures 0 diffs, 8/8 S1–S8, 1,000/1,000 DAG fuzz 24,154/24,154 probes 0 diffs, `conform` `.Proved` + 5/5 `verify.breaks`, 3/3 `@budget`, B1–B3 exact FNV-1a parity) | `sub_orch_chunk4` (`5a1b64dcf5c3a192efdee60030a6d961`) |
| 5 | Chunk 5 — Layered C ABI & Sync Audit (`calc_ffi`) | `calc_ffi` (Layers 1–3 C ABI + `--version`/`--about` Amber branding) + Critic-approved audit/map + 0 C-boundary diffs + final `docs/RUST_SYNC.md` + verbatim evidence report | Chunk 4 (done) | ~1.5–2h | DONE (`dbd4625`, 23/23 `--milestone chunk5` in 569.17s, 746/746 native + 5/5 VM tests across all 9 workspace packages, 51/51 `dna_*` + 5/5 `dnacalc_rt_*` 0 leaks on `.so` & `.a`, 9/9 C11 `.so` & `.a` incl. `test_abi_full` 356/356 `trap=0` & byte-exact `mortgage.c`/`explain.c`/`loan_in_memory.c`, CLI `--version`/`--about` Amber `#FFB301`/`214` piped+5 PTY `0` red, `ffi=6/6` planted faults, Forensic Auditor CLEAN, 100% Campaign 1 sync audit @ `77ec2d12ff`) | `orchestrator_3` (`dd611284c87b02a0a970edfa157f8fc7`) |
| 6 | Post-Chunk-5 Deliverable 1 — Blood `v0.0.25` Language & Tooling Report | Fold Chunk 4 final + Chunk 5 (`pkg/calc_ffi`, `@export`, `--emit`, C ABI traps) findings & workspace metrics into interim report -> commit & push `docs/BLOOD_LANGUAGE_TOOLING_REPORT.md` | Chunk 5 (done) | ~0.5h | DONE (`docs/BLOOD_LANGUAGE_TOOLING_REPORT.md` finalized & published covering 12 Blood wins, all 34 verified findings `L1`–`L8`/`R1`–`R5`/`T1`–`T7`/`C1`–`C5`/`F1`–`F9`, idle-VM B1–B3 reconciliation, P0/P1/P2 Blood team recommendations, and Deliverable 3 hotspot + 163-advice baseline) | `worker_d1_blood_report` (`cde83c936123725ef891d84472278f32`) |
| 7 | Post-Chunk-5 Deliverable 2 — Rust-Version Resynchronization Pass (`77ec2d12` -> `278a68fb`, 900 commits) | Read-only fast-forward `$DNACALC_ROOT` -> scoped sync audit (`docs/design/rust-sync-77ec2d12-to-278a68fb.md`) + Critic approval -> apply Campaign 1 crate/dataset deltas across `calc_value`..`calc_ffi`, update maps & `docs/RUST_SYNC.md` (`278a68fb`) -> 5-agent Verification Wave + Idle-VM Auditor -> commit & push | Deliverable 1 | ~2–4h | DONE (`8bb3317`, 5/5 unanimous gate: `23/23` `--milestone chunk5` in `665.08s`, `789/789` native + `5/5` VM tests, `558/558` Intel silicon `0d`, `1,000/1,000` DAG fuzz `24,154/24,154` `0d`, `10/10` C11 incl. verbatim `unload.c`, `51/51 dna_* + 5/5 rt` `0` leaks, `0` unsafe/libm, `6/6` Deviations intact, `12/12` `--self-test`, Stop Hook `4.90s`, Forensic Auditor `CLEAN`, `DNACALC_DIRTY=0`) | `orchestrator_4` (`d5cadcb3e137f04754d7b348c1cdf6ac`) |
| 7b | Post-Chunk-5 Deliverable 2b — Catch-Up Sync Check (`278a68fb` -> `487f6c21`, +36 commits) | Read-only fast-forward `$DNACALC_ROOT` to `487f6c21` -> scoped Campaign 1 diff (`16` Must-Port items) + Critic approval -> sync `calc_func`/`calc_fml`/`calc_engine` + update `docs/RUST_SYNC.md` & `14` design docs -> 5-agent Verification Wave + Idle-VM Auditor -> commit & push | Deliverable 2 | ~0.5–1h | DONE (`f6a1bf2`, 5/5 unanimous gate: `23/23` `--milestone chunk5` in `899.02s`, `804/804` native + `5/5` VM tests, `558/558` Intel silicon `0d`, `1,000/1,000` DAG fuzz `24,154/24,154` `0d`, `700/700` adversarial differential probes `0d`/`par_mm=0`, `10/10` C11 incl. verbatim `unload.c`, `51/51 dna_* + 5/5 rt` `0` leaks, `0` unsafe/libm, `6/6` Deviations intact, `12/12` `--self-test`, Stop Hook `4.98s`, Forensic Auditor `CLEAN`, `DNACALC_DIRTY=0`) | `orchestrator_4` (`d5cadcb3e137f04754d7b348c1cdf6ac`) |
| 8 | Post-Chunk-5 Deliverable 3 — Post-Parity Performance & Hygiene Optimization Pass | Target B1–B3 alloc/clone hotspots (`calc_engine`, `calc_fml/run.blood`, `calc_func`, upstream perf families `P1–P12`, actionable `blood lint` advice) on latest synced `487f6c21`; verify 100.0% 0-ULP `--milestone chunk5` + idle-VM `ck=verified` `blood profile --against` B1–B3 vs latest Rust `487f6c21` + `blood bench --compare` + `@budget(max_heap_allocs: 0)` -> `docs/benchmarks/post-campaign1-opt-profile.md` & update `docs/BLOOD_LANGUAGE_TOOLING_REPORT.md` | Deliverable 2b | ~1.5–2h | DONE (5/5 unanimous gate: `23/23` `--milestone chunk5` in `766.07s`, `813/813` native + `5/5` VM tests, `6/6` `@budget(max_heap_allocs: 0)` PASS, `blood lint` `165→8` advice [`-95.2%`], idle-VM `ck=verified` B1 `1.68×` [`-64.4%` allocs]/B2 `1.34×`/B3 `1.95×` [`0.60x` Rust, `-98.5%` heap], `post_d3` bench `0` regressions, `558/558` Intel silicon `0d`, `1,000/1,000` DAG fuzz `0d`, `10/10` C11 incl. `unload.c`, `51/51 dna_* + 5/5 rt` `0` leaks, `0` unsafe/libm, `6/6` Deviations intact, `12/12` `--self-test`, Stop Hook `4.85s`, Forensic Auditor `CLEAN`, `DNACALC_DIRTY=0`) | `orchestrator_4` (`d5cadcb3e137f04754d7b348c1cdf6ac`) |

---

## Interface Contracts

### `tools/parity-gate` ↔ Drivers & Stop Hook
- CLI flags:
  - `--dnacalc-root <PATH>` (default `$DNACALC_ROOT` or `../DnaCalc`)
  - `--self-test` (Rust-vs-Excel baseline verification + planted 1-ULP fault negative check + planted behavioral/missing-row fault negative check)
  - `--record-baseline` (writes synced SHA, date, and verbatim baseline counts into `docs/RUST_SYNC.md`)
  - `--quick-status --milestone <ms>` (`< 25s` total with `BLOOD_NO_VERDICT_CACHE=1`; summary table + failures in last 1,500 chars)
  - `--milestone <chunk0|chunk1|chunk2|chunk3|chunk4|chunk5|all|current>` and `--suite <x87|arm|intel|witnesses|func-captures|fml-captures|engine-captures|ffi|all>`
- Canonical Value JSONL Wire Encoding (shared by Rust and BloodCell drivers):
  - Number: `{"t":"n","bits":"<16-lower-hex>"}` (exact IEEE-754 `f64::to_bits()`, preserving `-0.0` `8000000000000000`)
  - Bool: `{"t":"b","v":true|false}`
  - Text: `{"t":"s","v":"..."}`
  - Empty: `{"t":"e"}`
  - Error: `{"t":"err","code":"#DIV/0!"|...}` (exact canonical Excel error code)
  - Array: `{"t":"arr","r":<rows>,"c":<cols>,"cells":[...]}` (row-major)
  - Fault (unimplemented/refused): `{"t":"fault","kind":"..."}` (always counts as Fail unless explicitly matched on tracked deviation)

### `calc_value` ↔ `calc_soft87` / `calc_x87_hw` ↔ `calc_func`
- `Processor`: `.Default | .This | .Amd | .Intel`
- `calc_soft87`: pure `caps: []` 80-bit extended operations + AMD/Intel vendor transcendental models; 0-ULP bit-identical on `x86_64` and `aarch64`.
- `calc_x87_hw`: `extern service X87Shim`, runtime availability via `std.os.host_arch_raw() is .Some(.X86_64)` + `X87Shim.is_available() == 1`.

### `calc_syntax` ↔ `calc_fml` ↔ `calc_engine`
- `calc_fml` reads workbook state strictly through Blood services:
  - `service SheetRead { fn get_cell(addr: CellAddr) -> CellVal fails { EvalWait } ... }`
  - Wrapping layer `SheetRead.TraceReads: SheetRead, ReadTraceControl needs { SheetRead }` (using `Shared<Mutex<...>>` + `..` forwarding) records runtime dynamic reads without `mut`-borrow layer capture.
  - Cold dynamic dependencies fail with `EvalWait { target }` across arbitrary call depth; `calc_engine` catches at cell boundary, parks reader, schedules `target`, and commits `dynamic` edges on completion.
- `calc_engine` exposes optional `service RecalcTrace default RecalcTrace.Null` (zero-cost `Null` vs `Capture` for S1–S8 / trace tests) and `needs { std.tasks.Tasks }` for parallel wave evaluation (`Tasks.Deterministic` in VM tests; `PoolTasks` only at `main`/`test` roots).

### `calc_ffi` ↔ C Callers
- Re-exports Layers 1 (`dnacalc_functions.h`), 2 (`dnacalc_formulas.h`), and 3 (`dnacalc.h`) with exact struct layouts (`dna_value`, `dna_table`, versioned `dna_settings`), UTF-16 `dna_char`, creator-thread affinity (`DNA_WRONG_THREAD = 4`), `Option<std.ffi.Ptr/MutPtr/CStr>` nullable pointer safety, and CLI `--version`/`--about` per `docs/specs/EDITION_BRANDING.md` §3.4.

---

# Campaign 2: Document Codec + Full-Stack Rust Resync

**Pinned Campaign 2 Rust Oracle SHA (`$DNACALC_ROOT`, strictly read-only throughout C2-0..C2-4):** `df26904663ca356d8e2217c9f84227b7cc408e0c`
**External Bridge Pin:** `DnaCalc/CalcVBA.git` @ `7b168006edfd7f666313d02928dfe567da9fc30f` (cached locally in `/opt/cargo/git/checkouts/calcvba-348068a480d10b0f/7b16800`)
**Toolchain:** Blood `v0.0.27` (`export PATH="/home/antigravity/.blood/bin:$PATH"`)

## Campaign 2 Architecture & Dependency DAG

```
calc_value ──┬──▶ calc_syntax ──▶ calc_doc_model (caps: [], full model + std.json Pull batch codec)
             │                          │
             │                          ├──▶ calc_engine (rewired in C2-1b onto calc_doc_model)
             │                          │
             ├──▶ calc_func (keeps calc_catalogue; 0 Campaign 1 churn) ──▶ calc_fml
             │                                                                │
calc_xml (caps: [], over pkg/xml) ───────────────────────────────────────────▶│
calc_ovba_api (caps: [], zero ffi: service OvbaBridge + Null/Mock) ──────────▶▼
                                                                           calc_doc (caps: [], zero ffi, zero unsafe)
                                                                              ▲
calc_vba_bridge (ffi: Link vendor/lib/libcalcvba_bridge.a → layer Live) ──────┘ (wired ONLY at binary/test roots)
```

### Key Campaign 2 Architectural Decisions (Phase 0 Survey Verified)
1. **Isolated `calcvba-ovba` Bridge (`pkg/calc_ovba_api` + `pkg/calc_vba_bridge` + `tools/bridges/calcvba-bridge`):**
   - Blood `v0.0.27`'s `Ffi.archives` strictly requires remote `https://` `.tar.gz`/`.zip` URLs (blocked offline). Therefore, our locally compiled Rust `staticlib` (`tools/bridges/calcvba-bridge`, `panic = "abort"`, Cargo artifacts in `BloodCell/target/rust-bridges/`) is staged via atomic file copy (never symlink) into `pkg/calc_vba_bridge/vendor/lib/libcalcvba_bridge.a` (gitignored) and linked via `Ffi.common: Link { lib_dirs: ["vendor/lib"], libs: ["calcvba_bridge"] }`.
   - Splitting pure `pkg/calc_ovba_api` (`caps: []`, zero `ffi`) from `pkg/calc_vba_bridge` (`ffi: Ffi { ... }`) ensures `pkg/calc_doc` has zero `ffi` and zero `allow_ffi: true` edges, keeps Campaign 1's pure `--emit staticlib` `libdnacalc.a` 100% untouched, and lets Campaign 5 swap in native Blood `CalcVBA` via one `provide` line.
2. **`pkg/calc_xml` (`caps: []`, `Dep { name: "xml", source: .Blood }`):** Wraps Blood's SIMD `pkg/xml.Scanner` with strict entity decoding (`UndefinedEntity`/`Malformed`), complete & unterminated `<!DOCTYPE` refusal, BOM/UTF-16/`<?xml encoding>` checks, CRLF-before-unescape normalization, namespace/depth/tag stack, legacy drawing `<br>` tolerance, `skip_element()` validation parity, `XmlTree`, `RibbonDocument`, and `RefCell`-free `LiveRibbon`.
3. **`pkg/calc_doc_model` (`caps: []`) BELOW `pkg/calc_engine` and `pkg/calc_doc`:** Built standalone in C2-1a (value semantics + `Option<Box<T>>` instead of linear `Shared`, `CellPage` 256×16 with `get_view()`, `std.json.Pull.with_surrogates(bytes, .Reject)` duplicate-key-rejecting batch codec), then rewired into `pkg/calc_engine` + 4 external files in C2-1b with zero Campaign 1 `--milestone chunk5` or `@budget` regression.
4. **Keep `calc_catalogue` inside `pkg/calc_func`:** Zero Campaign 1 churn (`calc-doc` uses only 7 symbols, 100% already exported by `pkg/calc_func`, and `calc-doc` already depends on `calc-fml` → `calc-func`).
5. **`pkg/calc_doc` (`caps: []`, zero `ffi`, zero `unsafe`):** Built over `std.compress.deflate.inflate_consumed` (exact trailing-byte refusal + `size_hint = min(raw.len() * 2, declared)`), `std.hash.crc32`/`std.crc32_ieee_update`, `std.crypto.{Sha1, Sha256, Sha384, Sha512, md5, HmacSha512}`, pure-Blood FIPS-197 AES-128/192/256 ECB/CBC (~220 LOC), 4 decode-only WHATWG CJK tables (`102.9` KiB), and `service OvbaBridge`. Hoists `zip_write`, `xml_text`, 16-bit XOR `password_verifier`, and 3 small predicates into C2-2 Wave 1 to break Rust's intra-crate circularity cleanly across C2-2 → C2-3 → C2-4.

## Campaign 2 Code Layout Additions

```
/home/antigravity/DnaCalc/BloodCell/
├── tools/
│   ├── bridges/calcvba-bridge/      # Rust staticlib (calcvba-ovba @ 7b168006, target-dir: target/rust-bridges/)
│   ├── parity-driver-rust/          # Extended with calc-xml + ovba-check/xml-dump/doc-model-batch/doc-open/doc-roundtrip
│   ├── parity_driver/               # Extended with C2 differential drivers + compare-doc + verify-doc-fault-detection
│   └── parity-gate                  # Extended with ensure_calcvba_bridge + --milestone c2-0..c2-4 + --suite ovba|xml|doc-*
├── pkg/
│   ├── calc_ovba_api/               # caps: [], zero ffi: shareable service OvbaBridge + POD types + Null/Mock layers
│   ├── calc_vba_bridge/             # ffi: Link vendor/lib/libcalcvba_bridge.a → pub layer Live for OvbaBridge
│   ├── calc_xml/                    # caps: [], deps: [xml (.Blood)]: XmlReader, XmlTree, RibbonDocument, LiveRibbon
│   ├── calc_doc_model/              # caps: [], deps: [calc_value, calc_syntax]: full authored model + wire JSON v1
│   └── calc_doc/                    # caps: [], zero ffi, zero unsafe: zip/opc/crypto/load (C2-2), save/vba/session (C2-3), xlsb/xls (C2-4)
└── docs/design/
    ├── calc_vba_bridge-{audit,map}.md
    ├── calc_xml-{audit,map}.md
    ├── calc_doc_model-{audit,map}.md
    ├── calc_doc-{audit,map}.md      # Covers C2-2/C2-3/C2-4 (or per-chunk addendum sections)
    └── rust-sync-df269046-to-<HEAD>.md
```

## Campaign 2 Feature Inventory (0 Unassigned)

| # | Feature | Description | Milestone | Source |
|---|---------|-------------|-----------|--------|
| C2-F1 | Pure `OvbaBridge` Service Contract (`pkg/calc_ovba_api`) | Stateless `shareable service OvbaBridge` (`write_project`, `compress`, `decompress`, `cfb_entries`, `cfb_read_stream`, `cfb_read_streams`, `cfb_extract_storage`, `cfb_write`), `CFB_SIGNATURE`/`is_compound`, POD types, `Null`/`Mock` layers (`caps: []`, zero `ffi`) | C2-0 | Survey 1 |
| C2-F2 | Isolated `calcvba-ovba` Rust Bridge (`tools/bridges/calcvba-bridge` + `pkg/calc_vba_bridge`) | Rust `staticlib` pinned to `DnaCalc/CalcVBA.git@7b168006`, 9 C-ABI symbols (`bc_ovba_*`, `bc_cfb_*`), atomic staging into `vendor/lib/libcalcvba_bridge.a`, `pub layer Live`, round-trip + hostile-CFB (`dc-pun36`) tests, `libdnacalc.a` purity check | C2-0 | Survey 1 |
| C2-F3 | Campaign 2 Differential Parity Harness (`tools/parity-{driver-rust,driver,gate}`) | `ensure_calcvba_bridge()`, package-scoped `--milestone c2-0..c2-4`, `--suite ovba\|xml\|doc-model\|doc-open\|doc-save\|doc-binary\|c2-all`, Rust oracle baseline across `378` fixtures (`120` workbooks), `compare-doc` + planted-fault negative checks, `<25s` `--quick-status` | C2-0 | Survey 1 |
| C2-F4 | Bounded DTD-Rejecting XML Reader & DOM (`pkg/calc_xml`) | `XmlReader`/`XmlPart`/`XmlLimits`/`XmlError` over `pkg/xml.Scanner` (complete + unterminated `<!DOCTYPE`, strict 5+numeric entities, BOM/UTF-16/`<?xml encoding>`, CRLF-before-unescape, namespaces, depth/attr limits, `<xml><br>` tolerance, `skip_element` parity), `XmlTree` DOM | C2-1 | Survey 2 |
| C2-F5 | RibbonX Grammar & `LiveRibbon` (`pkg/calc_xml`) | `RibbonDocument`/`RibbonElement`/`RibbonKind` (2006/2009 namespaces, 25 variants, `shown_as`), `LiveRibbon` stateful callback cache (`15` getters, `FILLS`, `getItemCount<=1000`, self-invalidating dynamic menus) without `RefCell` | C2-1 | Survey 2 |
| C2-F6 | Engine-Neutral Authored Workbook Model (`pkg/calc_doc_model`) | All `34` Rust model modules: `ModelRoot`, `CellPage` (256×16 + `get_view()`), `Definitions`, `NameTable`, `StyleTable`/`StyleRuns` (`builtin_number_format` 55 rows), `AxisLayouts`, `AutoFilter`, `Chart`, `Drawing`, `PresetGeometry` (186 shapes), `PivotState`/`pivot_groups`, `SkinLayout`, `ViewPart`, `Review`, `PageSetup`, `HeaderPicture`, `Sparkline`, `Scenario`, `TableNames`, full `WorkbookOp`/`StructuralChange` | C2-1 | Survey 2 |
| C2-F7 | Duplicate-Key-Rejecting Batch JSON Wire Codec v1 (`pkg/calc_doc_model`) | `encode_batch`/`decode_batch` over `std.json.Pull.with_surrogates(bytes, .Reject)`: 4 capabilities (`cells`, `axes`, `sheets`, `skin_layout`), 16 ops, exact `format`/`version` precedence, `DuplicateField` refusal, hex `f64`/UTF-16/UUID encoding | C2-1 | Survey 2 |
| C2-F8 | Zero-Regression `calc_engine` Rewire & `calc_catalogue` Alignment | Migrate `pkg/calc_engine` (+ `calc_ffi/workbook.blood`, `parity_driver/engine_*.blood`) onto `pkg/calc_doc_model` in C2-1b; keep authoritative `calc_catalogue` in `pkg/calc_func` (`7/7` symbols ready); prove `--milestone chunk5` + `@budget` 100% green | C2-1 | Survey 2 |
| C2-F9 | Output-Bounded OPC ZIP & Container Security (`pkg/calc_doc` `zip/`, `opc`, `policy`) | EOCD/ZIP64/data descriptors, central-dir pre-checks, per-entry + aggregate expansion caps (`p2-02`), `inflate_consumed` (`BytesAfterFinalBlock`) + `size_hint` bomb cap, `span_crc`, `UnsafeName`, `[Content_Types].xml`/`.rels`, irregular-archive auto-rebuild + hoisted `zip_write` & `xml_text` | C2-2 | Survey 3 |
| C2-F10 | MS-OFFCRYPTO Encryption, Passwords & Format Normalization (`pkg/calc_doc`) | Pure-Blood FIPS-197 AES-128/192/256 ECB/CBC + `std.crypto` hashes, `VelvetSweatshop`, Standard (Excel 2007) & Agile (Excel 2010+, `MAX_SPIN=10M`) open + HMAC-SHA-512 deterministic re-encrypt, `PasswordHash` (ECMA-376 + 16-bit XOR), Strict→Transitional (`strict.rs`), `mc:AlternateContent`, `usual_form.rs`, `blank.rs` | C2-2 | Survey 3 |
| C2-F11 | Package Extras & Auxiliary Parsers (`pkg/calc_doc`) | Embedded cell/table/pivot style TSVs, `look`, `rich_text`, `custom_xml`, `custom_views`, `queries`, `vba`, `ribbon`, `office_ui`, `mashup` + Power Query M parser, `formula_sources`, `edit` (`prepare_*_edit`) | C2-2 | Survey 3 |
| C2-F12 | Full OOXML `.xlsx`/`.xlsm` Loader (`pkg/calc_doc` `load/`) | All `35` loader modules: sparse sheet/cell/shared-formula/array/ISO-date load, `LoadRepair` & Excel reader tolerance (`-0.0`/subnormals→`+0.0`, dangling `rId`, dup `sheetId`), styles/theme (`office_formats.xml`), rules/validations/filters/geometry/print, tables/pivots/data_model/review/properties/slicers/manifest, drawings/charts/`cx:chartSpace` | C2-2 | Survey 3 |
| C2-F13 | Preserving OOXML Writer Core & Feature Parts (`pkg/calc_doc` `save/`) | Byte-preserving untouched copy w/ pre-write `span_crc` atomic refusal, streaming `<sheetData>` rewrite, shared-strings append, canonical XML splice, file-form prefixes (`_xlfn.`/`_xlws.`/`_xlpm.`/`_xleta.`), `array_metadata`, styles/rules/bars/filters/tables/pivots/review/manifest/view_part/controls/shapes (ECMA-376 schema order), encrypted re-save | C2-3 | Survey 3 |
| C2-F14 | Chart Save, Structural Edits, Template Merge, VBA Write & Session (`pkg/calc_doc`) | `save/chart/*` (17 files: classic & modern `cx:` charts, stored drawing edits), `structural.rs` (row/col/sheet edits across all parts), `template_merge.rs` + `template_styles.rs`, `vba_write.rs` (via `service OvbaBridge`), `session.rs` + `session_look.rs` | C2-3 | Survey 3 |
| C2-F15 | `.xlsb` BIFF12 Reader & Preserving Writer (`pkg/calc_doc` `xlsb/`) | All `14` `xlsb/` + `12` `xlsb/back/` files: variable-length BIFF12 records, workbook/sheets/macro sheets/styles/parts/filters/protection/ACL, `Rgce`/`Rgcb` RPN formula decoder & encoder (`Ftab`/`Cetab`), preserving binary write-back (`dc-snz.14`) with reconvert-and-compare self-check | C2-4 | Survey 3 |
| C2-F16 | Legacy `.xls` BIFF3/4/5/7/8 Reader & CJK Codepages (`pkg/calc_doc` `xls/`) | All `22` `xls/` files: OLE2 CFB via `service OvbaBridge`, raw BIFF3/4 & BIFF5/7, FILEPASS XOR/RC4/MD5/CryptoAPI-SHA-1 (`std.crypto`), SBCS + pure-Blood WHATWG CJK tables (`CP932`/`936`/`949`/`950`, `102.9` KiB), workbook/sheets/formulas/styles/features/rules/scenarios/properties/drawings/charts/pivots, hostile BIFF bounds | C2-4 | Survey 3 |
| C2-F17 | Full-Stack Rust Resync (`df269046` → Latest `DnaCalc` `origin/master`) | Fast-forward `$DNACALC_ROOT` strictly AFTER C2-4 pushes green; diff & resync ALL Campaign 1 + Campaign 2 crates, update `docs/RUST_SYNC.md` & `docs/design/*-map.md`, pass full uncached workspace gate (`BLOOD_NO_VERDICT_CACHE=1`), commit & push | C2-Resync | Request |
| C2-F18 | One-Shot Independent Victory Audit | Zero-shared-context independent verification across Campaign 1 + Campaign 2 (`BLOOD_NO_VERDICT_CACHE=1`); report verbatim verdict & findings to Sentinel with NO automatic remediation loop | Victory Audit | Request |

## Campaign 2 Milestones (Strictly Stage-Gated)

| # | Name | Scope | Dependencies | Status | Sub-Orch / Conv ID |
|---|------|-------|-------------|--------|--------------------|
| C2-P0 | Phase 0 — Campaign 2 Survey & Architecture | 3 parallel Explorers (`bridge_harness`, `xml_model`, `calc_doc`), Blood `0.0.27` API audit, `PROJECT.md` Campaign 2 plan | Campaign 1 (done @ `4466922`) | DONE | `orchestrator_5` |
| C2-0 | Chunk C2-0 — Differential Parity Harness & `calcvba-ovba` Bridge | `docs/design/calc_vba_bridge-{audit,map}.md` (Critic-approved), `tools/bridges/calcvba-bridge` (`CalcVBA@7b168006`), `pkg/calc_ovba_api`, `pkg/calc_vba_bridge`, `parity-driver-rust`/`parity_driver`/`parity-gate` (`--milestone c2-0..c2-4`), `--self-test` + hostile-CFB + planted-fault checks, commit & push | C2-P0 (done) | DONE (`eb2f424`, unanimous 5/5 Iter 1: `9/9` `--milestone c2-0` in `30.37s`, `15/15` `--self-test`, `38/38` release + `3/3` VM tests, `41/41` `ovba-diff` `0d`, `0` `unsafe`/`std.Unsafe`, `libdnacalc.a` `0` bridge syms, Stop Hook `0.262s`, Forensic Auditor `CLEAN`) | `sub_orch_c2_0` (`c620f9b78011e8a66a9849680c557833`) |
| C2-1 | Chunk C2-1 — `pkg/calc_xml`, `pkg/calc_doc_model` & `calc_engine` Rewire | Critic-approved `calc_xml-{audit,map}.md` & `calc_doc_model-{audit,map}.md`, `pkg/calc_xml` over `pkg/xml`, `pkg/calc_doc_model` over `std.json.Pull` (C2-1a), zero-regression `calc_engine` rewire (C2-1b), 100% parity + `--milestone c2-1` + `--milestone chunk5` green, commit & push | C2-0 (done) | DONE (`03cd13e`, unanimous 5/5 Iter 2 frozen-corpus: `10/10` `--milestone c2-1` in `43.78s` [`109/109` rel, `25/25` `calc_xml` VM, `44/44` `calc_doc_model` VM, `118/118` `xml-diff` `0d`, `8/8` `doc-model-diff` `0d`], `23/23` `--milestone chunk5` in `305.53s` [`900/900` rel, `6/6` `@budget`], `15/15` `--self-test`, Stop Hook `0.359s`, Forensic Auditor `CLEAN`) | `sub_orch_c2_1` (`60519372a7470954a4b1844a2b3d9fa2`) |
| C2-2 | Chunk C2-2 — `pkg/calc_doc` Container, Crypto, Policy & OOXML Loader | Critic-approved `calc_doc-{audit,map}.md`, Waves 2.1–2.3 (`zip/`, `opc`, `aes`, `encryption`, `password`, normalization, extras, 35 `load/` files, hoisted `zip_write`/`xml_text`), 100% diff parity on all `.xlsx`/`.xlsm` fixtures + hostile/encrypted/tolerance/strict suites, commit & push | C2-1 (done) | DONE (`595a27c`, unanimous 5/5: `12/12` `--milestone c2-2` in `63.54s`, `257/257` rel [`146/146` `pkg/calc_doc` + `7/7` VM, `0` lint], `115/115` `doc-open-diff` `0d`, `7,274/7,274` novel OOXML workbooks `0d` [BloodCell `1.76×` faster than Rust!], `70/70` hostile/MS-OFFCRYPTO + `300/300` OpenSSL AES `0d`, `15/15` `--self-test`, `14/14` `--quick-status chunk5`, Stop Hook `1.051s`, Forensic Auditor `CLEAN`) | `sub_orch_c2_2` (`0540a760129a0e02d393c8de947479a8`) |
| C2-3 | Chunk C2-3 — `pkg/calc_doc` Preserving OOXML Writer (`save/`) | Critic-approved C2-3 addendum/audit, Waves 3.1–3.3 (`save/` 51 files + `save/chart/` 16 files + `vba_write` + `session` + `LoadedWorkbook::check_*`), 100% parity on `acceptance`/`d1_*`/`drawing_*`/`preserved_sheets`/`session_file`/`vba_writer` + round-trip diff (`0` diffs), `docs/PROCESS.md` refinements, commit & push | C2-2 (done) | DONE (`ae55539`, unanimous 5/5 Iter 1: `13/13` `--milestone c2-3` in `362.85s` [`434/434` rel, `313/313` `pkg/calc_doc` + `7/7` VM, `0` lint, `108/108` `doc-roundtrip-diff` `0d`, `115/115` `doc-open-diff` `0d`], `914/914` differential `doc-roundtrip` `0d` [`758` unseen real Excel workbooks `23.8%` faster than Rust!], `50/50`+`43/43` adversarial schema/authoring `0d`, `libdnacalc.a` `0` bridge syms, Stop Hook `1.987s`, Forensic Auditor `CLEAN`) | `sub_orch_c2_3` (`032920d3c0613135d33169428e954d17`) |
| C2-4 | Chunk C2-4 — `pkg/calc_doc` Binary Formats (`xlsb/` & `xls/`) | Critic-approved C2-4 addendum/audit, Waves 4.1–4.3 (`xlsb/` 26 files incl. preserving write-back `dc-snz.14` + `xls/` 22 files + pure-Blood WHATWG CJK tables), 100% diff parity across all `120` `.xlsx`/`.xlsm`/`.xlsb`/`.xls`/`.xlam` fixtures + full workspace `--milestone c2-4` + Campaign 1 regression check + `docs/RUST_SYNC.md` at `df269046`, commit & push | C2-3 (done) | PAUSED (Hard Stop @ 2026-12-30T21:09Z — Next Resume Point) | — |
| C2-R | Campaign 2 End — Full-Stack Rust Resync (`df269046` → `origin/master`) | Fast-forward read-only `$DNACALC_ROOT` to latest `origin/master`, scoped audit (`docs/design/rust-sync-df269046-to-<HEAD>.md`) + Critic sign-off, sync ALL Campaign 1 + Campaign 2 crate deltas, update `docs/RUST_SYNC.md` & `docs/design/*-map.md`, full uncached workspace gate, commit & push | C2-4 | PLANNED | — |
| C2-VA | One-Shot Independent Victory Audit | Zero-shared-context independent audit across Campaign 1 + Campaign 2; verbatim verdict & findings reported directly to Sentinel (NO automatic remediation round) | C2-R | PLANNED | — |

## Campaign 2 Interface Contracts

### `pkg/calc_ovba_api` ↔ `pkg/calc_doc` / `pkg/calc_vba_bridge`
- `pub shareable service OvbaBridge` (`caps: []`, zero `ffi`):
  - `fn write_project(modules: [OvbaSourceModule]) -> Vec<u8> fails { OvbaWriteError }`
  - `fn compress(input: [u8]) -> Vec<u8>`
  - `fn decompress(input: [u8], limit: u64) -> Vec<u8> fails { OvbaDecompressError }`
  - `fn cfb_entries(data: [u8]) -> Vec<CfbEntry> fails { CfbError }`
  - `fn cfb_read_stream(data: [u8], path: str) -> Option<Vec<u8>> fails { CfbError }`
  - `fn cfb_read_streams(data: [u8], paths: [str]) -> Vec<CfbStreamResult> fails { CfbError }`
  - `fn cfb_extract_storage(data: [u8], path: str) -> Option<Vec<u8>> fails { CfbError }`
  - `fn cfb_write(root: [CfbNode]) -> Option<Vec<u8>>`
- `pkg/calc_vba_bridge` provides pure-Blood `pub layer Live: calc_ovba_api.OvbaBridge` (`caps: []`, zero `ffi`, zero `unsafe`, zero `std.Unsafe`, `wasm32`-clean) backed by pinned `DnaCalc/BloodBasic` `pkg/vba_ovba@430d04ec` (retiring the temporary C2-0 Rust `tools/bridges/calcvba-bridge/` / `libcalcvba_bridge.a` bridge).

### `tools/parity-gate` Campaign 2 Extension
- `--milestone c2-0|c2-1|c2-2|c2-3|c2-4` (package-scoped `blood test` for `c2-0..c2-3`; full workspace + Campaign 1 regression + VM tests for `c2-4` and `all`).
- `--suite ovba|xml|doc-model|doc-open|doc-save|doc-binary|c2-all`.
- Strict fail-closed JSONL comparator (`compare-doc`) + 4 planted-fault negative checks (`verify-doc-fault-detection`).
- `--quick-status --milestone c2-*`: completes in `< 25s` (target `< 10s`), concise summary in trailing `1,500` chars.


---

# Active Campaign Continuation (`2027-01-02`, Blood `v0.0.30`, Oracle `a9b172f4`)

**Blood Toolchain:** `blood 0.0.30 (#b47e811c, store vintage #0a10e4f8)` at `/home/antigravity/.blood/bin/blood` (`origin/main` upgraded at `68322b5`).
**Pinned Read-Only Rust Oracle (`$DNACALC_ROOT` through Work Area 1 & Work Area 2 C2-4):** `a9b172f498785559a47d425cad347145cf8f7a57` (`+1,042` commits from `df269046`; `DNACALC_DIRTY=0`).
**Pure-Blood OVBA Dependency:** `DnaCalc/BloodBasic.git` @ `430d04ec23ff8ab17f77b4fa347167ad4b6ff247` (`pkg/vba_ovba`, `caps: []`, zero FFI, `wasm32`-clean; retired temporary Rust `tools/bridges/calcvba-bridge/`).

## Work Area 1–3+ Master Milestones

| # | Name | Scope | Dependencies | Status | Sub-Orch / Conv ID |
|---|---|---|---|---|---|
| WA1-S | Work Area 1a — Full-Stack Resync Survey (`df269046` → `a9b172f4`) | 3 parallel Explorers (`calc_core`, `engine_ffi`, `doc_bridge`): `145` production `.rs` files mapped (`V1`, `N1–N2`, `S1`, `C1–C29`, `F1–F16`, `M1–M11`, `E1–E22`, `FFI1–FFI13` incl. 52nd C ABI symbol `dna_convert` & `int32_t` free/close, `D1–D15`, `B1`, `H1–H3`); Deviations `#1–#6` verified live; `0` dataset/fixture churn; `0` forward cross-wave edges with `calc_doc_model` in Wave S1 | `68322b5` (done) | DONE | `orchestrator_6` |
| WA1 | Work Area 1b — Full-Stack Rust Resync (`df269046` → `a9b172f4`) | Critic-approved `docs/design/rust-sync-df269046-to-a9b172f4.md` → Bulk-Edit-First Waves S1a/S1b/S2 → Consolidated Test & Fix on `v0.0.30` → Single parallel Phase C verification (`BLOOD_NO_VERDICT_CACHE=1` `--milestone chunk5` + `--milestone c2-3`) + Forensic Auditor → update `docs/RUST_SYNC.md`, `docs/deviations/EXCEL_VS_RUST.md`, `docs/design/*-map.md` → commit & push | WA1-S (done) | DONE (`f91fd46`, `51/51` uncached PASS) | `sub_orch_wa1_resync` |
| WA1-I | Introspection & Process/Performance Tweaking Round #1 | Data-backed analysis of WA1 timings, bottlenecks, redundant executions, `flock -o` + `FD_CLOEXEC` + `BLOODCELL_BUILD_LOCK_HELD=1` → update `docs/PROCESS.md` & `docs/ROADMAP.md` → commit & push | WA1, WT2-B1, WT3-C1 | DONE (`a871747`) | `orchestrator_7` |
| WA1-OVBA | Pure-Blood `DnaCalc/BloodBasic` `pkg/vba_ovba` (`430d04ec`) Swap | Replace temporary Rust `tools/bridges/calcvba-bridge` (`libcalcvba_bridge.a`) with 100% pure-Blood `pkg/calc_vba_bridge` over pinned `DnaCalc/BloodBasic` `pkg/vba_ovba@430d04ec` (`caps: []`, zero FFI, zero `allow_ffi: true`, `wasm32`-clean) | WA1-I (done) | DONE (unanimous 4/4 Phase C: `--milestone c2-3` `13/13` PASS, `--self-test` `15/15` PASS, `pkg/calc_vba_bridge` VM `1/1`, `wasm32-wasip1` `4.4M` MVP binary, Challenger `485` probes `0` blocking diffs, Forensic Auditor `AUDIT PASS`) | `sub_orch_wt1_vba_ovba_r7` |
| WA2-C2-4 | Work Area 2a — Campaign 2 Chunk C2-4 (`xlsb/` BIFF12 & `xls/` BIFF5/7/8) | Pinned at `a9b172f4`: Critic-approved C2-4 audit/map addendum (`48` files + `D16` + pure-Blood WHATWG CJK tables, `caps: []`, OLE2 CFB via pure-Blood `service OvbaBridge`) → Bulk-Edit-First waves → `126`-row `doc-open` & `117`-row `doc-roundtrip` + ported C2-4 suites → Phase C + Forensic Auditor → commit & push `c2-4` | WA1-OVBA | PLANNED | — |
| WA2-R | Work Area 2b — End-of-Campaign-2 Resync | Fast-forward `$DNACALC_ROOT` if advanced past `a9b172f4`, sync any new Campaign 1+2 deltas, full uncached workspace gate, commit & push | WA2-C2-4 | PLANNED | — |
| WA2-VA | Work Area 2c — One-Shot Independent Victory Audit (Campaign 2) | Notify Sentinel to dispatch `teamwork_preview_victory_auditor` once (NO auto-remediation loop) | WA2-R | PLANNED | — |
| WA2-I | Introspection & Process/Performance Tweaking Round #2 | Analyze WA2 timings/bottlenecks, apply tweaks, update `docs/PROCESS.md` → commit & push | WA2-VA | PLANNED | — |
| WT2-B1 | Track B (`BloodCell-wt-c3`, `campaign3/host-core`) — Campaign 3 Phase B1 | Disjoint bridges (`calcvba-office-bridge`, `calcforms-bridge` + pure `*_api`/`*_bridge` pkgs) & pure leaf crates (`calc_clock`, `calc_uncertain`, `calc_solver`, `calc_xll_values`, `calc_object_model`) → Critic Audit → Bulk-Edit-First → Phase C + Forensic Auditor → commit on `campaign3/host-core` → serialized merge to `main` | `68322b5` (done) | BRANCH_READY (`77d3b6a9`, 78f/+41,880L, `89/89` uncached rel+bridge + `34/34` VM, `0` lint, live 3-way co-link PASS, Auditor `CLEAN`; queued for serialized merge to `main` after WA1 pushes) | `sub_orch_wt2_c3` (retired) |
| WT3-C1 | Track C (`BloodCell-wt-c4`, `campaign4/skin-render`) — Campaign 4 Phase C1 (Unblocks C3 & C4!) | Disjoint pure crates (`calc_session_types`, `calc_skin`, `calc_formula_kernel`, `calc_glyphs`, `calc_grid_draw`) → Critic Audit → Bulk-Edit-First → Phase C + Forensic Auditor → commit on `campaign4/skin-render` → serialized merge to `main` (unblocks Track B `calc_host`!) | `68322b5` (done) | BRANCH_READY (`ffa9d968`, 102f/+60,593L, `123/123` uncached `--release` + `117/117` VM, `0` lint, Auditor `PASS`; queued for serialized merge to `main` after WA1 pushes) | `sub_orch_wt3_c4` (retired) |
| WT3-C2a | Track C (`BloodCell-wt-c4`, `campaign4/skin-render`) — Campaign 4 Phase C2a (Zero-`calc_host` Track) | 5 pure-Blood pkgs (`calc_identity`, `dna_strand`, `dna_skin_runtime`, `dna_terminal`, `calc_media_render`, ~30.9k LOC) on top of `ffa9d968` → Critic Audit → Bulk-Edit-First → Phase C + Forensic Auditor → commit on `campaign4/skin-render` | WT3-C1 (`ffa9d968`) | IN_PROGRESS | `sub_orch_wt3_c4_2a` |
| WA3+ | Work Area 3 & 4 — Campaign 3 Phase B2 (`C3-0`..`C3-11`: `calc_host`, `calc_formula_host`, full L3 `calc_hosting_ffi`) + Campaign 4 Phase C2b–C2d (`calc_chart_render`, `calc_skin_host`, `calc_page_export`, branded `apps/dnacalc`) — **HARD HOLD BEFORE CAMPAIGN 5** | Rebase worktrees onto `main` after WA1 + WT2-B1 + WT3-C1 merge; build C3 differential harness (`C3-0`) & launch parallel `calc_host` + `calc_chart_render`/`calc_skin_host`/apps waves; STOP before Campaign 5 for mandatory Victory Audit | WA1, WT2-B1, WT3-C1 | PLANNED | — |
