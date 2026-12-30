# Project: DNA Calc — BloodCell Edition (Campaign 1: Core Calculation Stack)

**Edition:** `DNA Calc — BloodCell Edition` (MIT, Blood `0.0.25`)
**Synced Rust Oracle (`$DNACALC_ROOT`, strictly read-only):** `/home/antigravity/DnaCalc/DnaCalc`
- Synced HEAD SHA: `487f6c21b10b0bd94f058cc0533047cc2b9bef87` (`master`, `2026-12-29T23:42:59+02:00`; synced `+936` commits from `77ec2d12ff138f566a396ca492e795b833f336f1`)
- **Rule:** NEVER modify `$DNACALC_ROOT` and NEVER run `cargo` inside `$DNACALC_ROOT` (keep all Cargo build artifacts in `BloodCell/target/rust-oracle/`).
**Toolchain:** Blood `0.0.25` (`/home/antigravity/.blood/bin/blood`; prepend `export PATH="/home/antigravity/.blood/bin:$PATH"` in all shells/scripts).
- Authoritative `0.0.25` API reference: `/home/antigravity/.blood/toolchains/v0.0.25/share/skill/{std.sig,pkg.sig}` and `blood guide <topic>` (note `/home/antigravity/ref-blood` HEAD `3c23e0e` is post-`0.0.25`).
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
