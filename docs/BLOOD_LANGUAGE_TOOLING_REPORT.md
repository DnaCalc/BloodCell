# Blood `v0.0.25` Language, Compiler, Runtime & Tooling Field Report

**Addressed To:** The Blood Language, Compiler, Runtime, Stdlib & Tooling Team (`anomalyco/blood`)  
**From:** DNA Calc — BloodCell Edition (`DnaCalc/BloodCell`, MIT)  
**Toolchain Evaluated:** `blood 0.0.25 (store vintage #e480e909)` on `x86_64` Linux (Ubuntu 24.04, `Intel Xeon Platinum 8581C @ 2.10GHz`, 4 vCPUs, KVM)  
**Comparison Oracle:** Rust `DnaCalc` (`rustc 1.100.0 (0ef1bc386 2026-11-09)`, Campaign 1 baseline `77ec2d12ff`, resynced in Deliverables 2 & 2b to `487f6c21b10b0bd94f058cc0533047cc2b9bef87`, strictly read-only, `DNACALC_DIRTY=0`)  
**Campaign Scope:** Campaign 1 Complete (Chunks 0–5: `cad54b3` → `dbd4625`) + Deliverables 2 & 2b (`+936`-commit resync to `487f6c21`) + Deliverable 3 (`04b485a`, Post-Parity Performance & Hygiene Optimization Pass) — **Independent Victory Audit: `VICTORY CONFIRMED`**  
**Report Date:** 2026-12-29 (Finalized 2026-12-30 post-Victory Audit)  
**Report Status:** Final Campaign 1 Report + Post-Campaign-1 Resync, Optimization, LOC & Campaign 2–5 Readiness Addendum (see §5 and [`docs/benchmarks/post-campaign1-opt-profile.md`](benchmarks/post-campaign1-opt-profile.md))

---

## Executive Summary & Campaign 1 Verified Scale

To evaluate **Blood `v0.0.25`** on a demanding, non-trivial systems codebase where bit-level correctness cannot be approximated, we built **DNA Calc — BloodCell Edition** as a clean-sheet parallel implementation of the complete **DNA Calc core calculation stack** — spanning IEEE-754 / x87 float80 numerics, formula lexing/parsing/unparsing, 549 Excel worksheet function declarations (including a pure-Blood PCRE2 regex VM and XML/XPath 1.0 engine), a bytecode formula evaluator with dynamic reference tracing, a full incremental + runtime-discovered dynamic DAG recalculation engine with parallel waves, and a three-layer portable C11 ABI (`libdnacalc.so`, `libdnacalc.a`, `dnacalc` CLI).

Across Campaign 1 (Chunks 0–5), Blood `v0.0.25` compiled, formally verified, and shipped:

- **Codebase Scale:** **`263` `.blood` files** (`254` source modules + `9` `package.blood` manifests) totaling **`270,346` lines of Blood** (`270,207` source-only LOC) across **`9` workspace packages**.
- **Memory & Capability Safety:** **`0` `unsafe` keywords** in `.blood` (Blood has no `unsafe` keyword), **`0` `std.Unsafe` references** outside `pkg/calc_ffi`, **`6/6` pure core calculation crates** declaring `caps: []` with zero `ffi` (WASM32-clean), and only **`2` isolated production C shims** totaling **`1,141` LOC** (`pkg/calc_x87_hw/c/x87_hw.c` `669` LOC for `x86_64` x87 silicon instructions; `pkg/calc_ffi/c/fpu_guard.c` `472` LOC for C ABI FPU control-word preservation, atomic handle headers, and OS thread yield).
- **100.0% 0-ULP Bit-Exact Parity Gate:** `BLOOD_NO_VERDICT_CACHE=1 ./tools/parity-gate --milestone chunk5` passed **`23 / 23` checks** (`569.17s`), covering:
  - **`751` Blood tests:** `746 / 746` native `--release` PASS + `5 / 5` `--engine vm` PASS (1:1 match with the 5 native VM-refused deterministic/tape tests), `0` `blood check` errors, `0` `blood lint` errors/warnings (`163` advice).
  - **`131,925` AMD Excel oracle rows (`0` diffs vs Rust):** `252/252` `x87_excel_ground_truth.tsv`, `224/224` `arm-batch`, `558/558` `intel-batch` (both AMD & Intel modes vs Rust), `41,017 + 13 pin / 41,030` function witnesses (`288` files), `82,865 + 31 rej + 260 nm + 4,663 mf / 87,819` function captures (`90` files), `323/323` formula captures (`3` files), and `1,719/1,719` engine captures (`7` files), plus `2,058/2,058` syntax-diff, `276/276` fml-diff, `532/532` `function-sweep.tsv` + `549/549` decls.
  - **Engine & Formal Verification:** `8/8` `ENGINE_INVARIANTS.md` S1–S8 scenarios, `1,000/1,000` synthetic DAGs (`24,154/24,154` probes, `serial == parallel == Rust`, `0` diffs), `pkg/verify` exhaustive `Model<S, A>` `conform` **`.Proved` (833 states / 1,617 edges)** + `5/5` `verify.breaks` engine mutants caught, `3/3` `@budget(max_heap_allocs: 0)` steady-state hot-path probes, and `20/20` negative planted-fault probes caught (`drv=4/4 x87=4/4 wit=2/2 fml=2/2 eng=2/2 ffi=6/6`).
  - **Portable Native C11 ABI & CLI Branding:** **`51/51` `dna_*` exports** (`14` L1 + `17` L2 + `20` L3) + **`5/5` `dnacalc_rt_*`** symbols on BOTH `libdnacalc.so` (`26 MiB`) and `libdnacalc.a` (`59 MiB`) with **`0` leaked internal symbols**; `9/9` strict `-std=c11 -Wall -Wextra -Werror -pedantic -pthread` C11 runs passing (`test_abi_full` `356/356`, `dnacalc_rt_last_trap_code() == 0`, byte-exact `mortgage.c`/`explain.c`/`loan_in_memory.c`); `dnacalc` CLI (`519 KiB`) passing piped + 5 PTY branding modes; independent Forensic Auditor verdict **`CLEAN`**.
- **Real Upstream Bugs Found in Rust `DnaCalc`:** BloodCell's differential & formal verification (`pkg/verify` + `std.Tape` + adversarial fuzzing) uncovered and proved **`6` confirmed upstream bugs** in Rust `DnaCalc` @ `77ec2d12` (documented with minimal reproducers and line-exact root causes in [`docs/deviations/EXCEL_VS_RUST.md`](deviations/EXCEL_VS_RUST.md), Entries `#1`–`#6`).

### Per-Package Campaign 1 Workspace Ledger (`HEAD` = `dbd4625`)

| Package | `.blood` Files (src) | Total LOC (src-only) | `caps` | `unsafe` in `.blood` | `.clone()` | `.get_view()` | `@overflow(wrap)` | C Files (LOC) | Role |
|---|---:|---:|---|---:|---:|---:|---:|---|---|
| `pkg/calc_value` | 10 (9) | 4,310 (4,303) | `[]` | 0 | 50 | 1 | 1 | 0 | Value model, 14 errors, Unicode folding, generational IDs |
| `pkg/calc_soft87` | 31 (30) | 13,508 (13,498) | `[]` | 0 | 1 | 0 | 0 | 0 | Software float80 (`Ext80`), AMD/Intel models, 21 kernels |
| `pkg/calc_x87_hw` | 4 (3) | 1,165 (1,146) | `[]` | 0 | 0 | 0 | 1 | 1 prod (`669`) | Isolated `extern service X87Shim` + `c/x87_hw.c` (`x86_64` asm) |
| `pkg/calc_syntax` | 10 (9) | 5,069 (5,056) | `[]` | 0 | 13 | 0 | 1 | 0 | Lexer, iterative arena parser, lossless unparser |
| `pkg/calc_func` | 109 (108) | 100,554 (100,539) | `[]` | 0 | 873 | 12 | 11 | 0 | 549 decls / 36 families, pure-Blood PCRE2 VM & XML/XPath 1.0 |
| `pkg/calc_fml` | 34 (33) | 49,856 (49,840) | `[]` | 0 | 828 | 40 | 5 | 0 | Reference binder/transformer, compiler, stack VM, `SheetRead`/`EvalWait` |
| `pkg/calc_engine` | 31 (30) | 59,357 (59,340) | `[]` | 0 | 658 | 168 | 10 | 0 | Incremental + dynamic DAG engine, `SlotMap`+`SoA`, parallel waves |
| `pkg/calc_ffi` | 17 (16) | 13,626 (13,601) | `[.Clock, .Env, .Stdio, .Tty, .Scheduler]` | 0 *(`std.Unsafe` confined here)* | 130 | 7 | 0 | 1 prod (`472`) + 3 test (`1,883`) | Cumulative L1+L2+L3 C ABI (`51` `dna_*` exports), `dnacalc` CLI |
| `tools/parity_driver` | 17 (16) | 22,901 (22,884) | `[.Env, .Fs, .Stdio, .Scheduler]` | 0 | 364 | 83 | 4 | 0 | Native CLI parity runner, fuzzer, B1–B3 benchmark harness |
| **Total (9 packages)** | **263 (254)** | **270,346 (270,207)** | — | **0** | **2,917** | **311** | **33** | **2 prod (`1,141`) + 3 test (`1,883`)** | **100% zero-`unsafe` Blood; `751` tests (`746` release + `5` VM)** |

**Bottom Line for the Blood Team:** Blood `v0.0.25` already delivers **12 genuine, load-bearing architectural and verification advantages over Rust** on a 270k-LOC production-complexity codebase. At the same time, pushing the compiler, runtime, stdlib, verifier, test runner, and C ABI exporter across all 5 chunks uncovered **34 concrete bugs, silent traps, and ergonomic/tooling sharp edges** (`L1`–`L8`, `R1`–`R5`, `T1`–`T7`, `C1`–`C5`, `F1`–`F9`), including a BIR lowering bug in `std.hot.try_box_lease` (`F1`), a silent return-register-zeroing trap on non-`Option` `Ptr.null()` (`F2`), a critical missing `defer`/trap-unwind guard at `@export` boundaries (`F6`), a `.get()`/`.lookup()` deep-cloning performance cliff (`R1`, driving `1.06M` allocs in B1), and multi-agent `.blood-cache` / orphaned `cohort.bin` test-runner issues (`C2`, `C3`).

---

## Section 1 — Where Blood `v0.0.25` Shone (12 Genuine Wins Over Rust)

1. **Compile-Time Effects, Forwarding Wrapping Layers & Typed `fails { EvalWait }` (Chunks 2–4):**
   - In Rust `DnaCalc`, optional tracing and dynamic read interception rely on `#[cfg(feature = "schedule-trace")]` thread-local `RefCell`s, `&mut dyn ReadObserver` vtables, `Box<dyn UserFunction>`, custom `Attempt<T>` result-enum plumbing, and `Engine.parts: RefCell<Vec<Rc<dyn Part>>>` + `Any` downcasting across 3 separate Cargo FFI crates.
   - In BloodCell, `service RecalcTrace default RecalcTrace.Null`, `service SheetRead`, forwarding wrapping layers (`SheetRead.TraceReads` / `TraceWith` using `..`), `calc_fml.UserFunctionHost`, and typed `fails { EvalWait }` replaced all vtable and `Attempt<T>` plumbing with monomorphized, zero-overhead compile-time wiring — letting cold `INDIRECT`/`OFFSET` suspension propagate cleanly across arbitrary evaluator call depth (`pkg/calc_fml`, `pkg/calc_engine`, `docs/design/calc_ffi-audit.md` §2.3 B3-2/B3-3).

2. **Compile-Time Capability Purity (`caps: []`) & Strictly Confined `std.Unsafe` (Chunks 1–5):**
   - All **6 pure core crates** (`calc_value`, `calc_soft87`, `calc_syntax`, `calc_func`, `calc_fml`, `calc_engine`) enforce `caps: []` with zero `ffi`, making it a **compile error** for any core calculation code to touch the filesystem, clock, RNG, environment, or raw pointers — while `test_caps: [.Env, .Fs, .Stdio, .Scheduler]` (fixed by `#8143` in `0.0.25`) grants test-only capabilities without widening production manifests.
   - Because Blood replaces Rust's pervasive `unsafe` keyword with a capability-gated `std.Unsafe` service permitted **only** inside packages declaring `ffi: Ffi { ... }`, raw C pointer access is auditable at the package-manifest boundary (`0` `std.Unsafe` outside `pkg/calc_ffi`; `0` `unsafe` keywords anywhere across 270k LOC; hardware x87 silicon isolated to `pkg/calc_x87_hw/shim.blood` via `extern service X87Shim` with zero `std.Unsafe`).

3. **`linear struct` Replacing Runtime `Drop` Guards (Chunk 4):**
   - `pub linear struct PreparedEngineChange` (`pkg/calc_engine/edit.blood:81`) enforces at compile time that every staged engine edit is explicitly consumed by either `commit_edit(mut state, move prepared)` or `abort_edit(mut state, move prepared)`. Missing a cleanup path on an early return is a compile error rather than a silent `NodeId` leak, with zero runtime destructor overhead.

4. **Built-In Formal Verification (`pkg/verify` + `std.Tape`) — Found 6 Confirmed Upstream Rust Bugs (Chunks 3–4):**
   - `verify.compare` + `std.Tape` in `pkg/calc_fml/verify_diff_tests.blood` automatically discovered and shrunk (in `102` replays, `bt1_23_vdiff_a1_r1c1_roundtrip_12195008740892188865_0_1_0_2_0_1_z10`) a real upstream bug in Rust `DnaCalc` (`crates/calc-fml/src/reference/transform.rs:1508-1515`: `R1C1 -> A1` notation conversion skips trim-ranges with relative offsets like `ROWS($A1.:A1)` at `B1`, logged as Entry `#1` in [`docs/deviations/EXCEL_VS_RUST.md`](deviations/EXCEL_VS_RUST.md)). Across Chunks 3–4, BloodCell's verification stack surfaced **6 confirmed upstream Rust bugs** (`EXCEL_VS_RUST.md` Entries `#1`–`#6`, all verified line-for-line against `$DNACALC_ROOT` @ `77ec2d12`).
   - Exhaustive finite-state model checking (`verify.Model<S, A>` + `Spec.try_explore` + `Spec.conform`) in `pkg/calc_engine/verify_model_tests.blood` **exhaustively `.Proved` 833 states / 1,617 edges** of `calc_engine`'s incremental dynamic graph against an independent naive fixpoint oracle (`oracle_eval_fixpoint`), and `verify.breaks` + `verify.assert_all_break` proved **5/5 planted engine mutants** (`.MissingColdWait`, `.SkipSpillRewave`, `.SkipVolatileClosure`, `.SkipNoLongerRead`, `.StaleDynamicNotPruned`) are caught as `.ConformDrift`.

5. **Deterministic Fiber VM Before OS Threads (`Tasks.Deterministic` → `PoolTasks`, Chunk 4):**
   - Parallel wave scheduling declares `needs { std.tasks.Tasks }` (keeping `pkg/calc_engine` at `caps: []`), proves deterministic interleavings first on preemptive VM fibers under `provide { std.tasks.Tasks.Deterministic }` (`blood test --engine vm`, `3/3` `calc_engine_det_*` PASS), and then runs on OS threads via `provide { std.tasks.PoolTasks }` at binary/test roots.
   - Result: **`1,000 / 1,000` synthetic DAGs (`24,154 / 24,154` probes) achieved `serial == parallel == Rust` (`0` diffs)** on the very first run, and `par_mm == 0` held across >290,000 adversarial probes (`t4 == t8`).

6. **Built-In Performance & Allocation Tooling (`@budget`, `blood bench --save`, `blood profile --against`, Chunk 4):**
   - `@budget(max_heap_allocs: 0)` (`pkg/calc_engine/bench_b1_b3.blood:324, 347, 357`) statically enforces zero heap allocations on `3/3` warmed engine hot-path test wrappers.
   - Interleaved ABBA `blood profile --against "<rust-cmd>"` enforces byte-for-byte stdout checksum equality (`ck=verified` on all 18 ABBA pairs in [`docs/benchmarks/chunk4-engine-profile.md`](benchmarks/chunk4-engine-profile.md)) while directly reporting heap allocations and buffer copies (`1.06M` allocs / `563.6K` buf-copies on B1) without external benchmarking scripts.
   - `blood bench pkg/calc_engine --save chunk4` persisted `.blood/bench/chunk4.jsonl` for single-command `--compare chunk4` regression tracking.

7. **Instant Front-End Typechecking & Compact Native Binaries (Chunks 0–5):**
   - `blood check` finishes in **`0.01s` incremental** and **`<1s` cold** across **270,346 LOC** (benefiting directly from `#8148` and `#8367` in `0.0.25`); `blood lint` checks the entire 9-package workspace in **`2.42s`**.
   - Stripped `target/blood/parity_driver` is **`24.3 MiB`** (`21.5 MiB` text) vs Rust's **`35.4 MiB`** (`1.46×` smaller) while containing the full 549-function bank, regex VM, XML/XPath engine, evaluator, and incremental DAG engine; the standalone branded `target/blood/dnacalc` CLI is **`519 KiB`**.

8. **Generation+BLAKE3-Tagged Opaque Handle Store (`std.hot`, Chunk 5):**
   - Built-in process-wide `std.hot` (`65,536` slots via 4 MiB `mmap` on native; `(image_tag28 << 36) | (slot_gen20 << 16) | slot16` + 128-bit BLAKE3 `BoxKey<T>`) allowed `pkg/calc_ffi` to expose opaque `dna_engine*`, `dna_formula*`, `dna_workbook*`, and `dna_call_context*` handles to C with **zero UB on bogus (`0xDEADBEEF`/`0x1`/`~0ULL`), freed, double-freed, cascade-freed, or type-confused handles** — without ever dereferencing untrusted C pointers.

9. **Null-Safe C ABI Boundary Types (`Option<std.ffi.{Ptr, MutPtr, CStr, CFn}>`) & Layout Assertions (Chunk 5):**
   - Typing nullable C pointer and callback parameters/returns as `Option<...>` maps C `NULL` cleanly to `.None` with zero traps (`dnacalc_rt_last_trap_code() == 0` across all `356/356` C11 tests in `test_abi_full.c` and >1M adversarial C calls).
   - `--emit-header` automatically generates both C11 `_Static_assert` and C++11 `static_assert` size & alignment checks for every `@repr(C)` struct and `@repr(C, union)` (`target/blood/dnacalc_blood.h:32-130`), enabling compile-time C layout parity checks (`test_layout_assert.c`).

10. **Clean Dual `cdylib` + `staticlib` + `c_sources` Bundling & Symbol Isolation via `--rt-prefix` (Chunk 5):**
    - Blood `0.0.25` built the entire 8-crate calculation stack — bundling both `pkg/calc_x87_hw/c/x87_hw.c` and `pkg/calc_ffi/c/fpu_guard.c` — into **`libdnacalc.so` (`26 MiB`)**, **`libdnacalc.a` (`59 MiB`)**, AND standalone CLI **`dnacalc` (`519 KiB`)** from the **same** package (`entry: "calc_ffi.main"`).
    - Passing `--rt-prefix dnacalc_rt` produced **EXACTLY `51` `dna_*` + `5` `dnacalc_rt_*` (`56` total, `0` leaked symbols)** on BOTH `nm -D target/blood/libdnacalc.so` and `nm -g target/blood/libdnacalc.a` — cleanly hiding every internal `calc_x87_*`, `bc_fpu_*`, `bc_hdr_*`, `blood_*`, and `main` symbol inside `prelink.o`.

11. **Zero-FFI Cross-Platform OS Thread ID (`std.perf.thread_id()`, Chunk 5):**
    - `std.perf.thread_id() -> u64 = @intrinsic("current_tid")` (`std.sig:3931`, zero `needs`, zero `caps`, zero FFI) provided stable, distinct creator vs. foreign OS thread IDs across `pthread_create` threads for exact `DNA_WRONG_THREAD (4)` enforcement.

12. **Portable Wall Clock + Timezone (`std.sys.Clock.Live`) & Testable Stdio/Env Layers (Chunk 5):**
    - `std.sys.Clock.wall()` + `std.sys.Clock.zone_offset(t)` (`std.sig:5152-5155`, verified equal to `std.time.local(t)` in `pkg/calc_ffi/ffi_l1_tests.blood`) eliminated Rust's `#[cfg(unix)] libc::localtime_r` + Windows `GetSystemTimeAsFileTime` platform glue.
    - `std.sys.Stdio.is_tty` + `Stdio.Capture` + `SimEnvStore` enabled deterministic unit tests across all 5 CLI color/no-color branding modes alongside real POSIX `pty` subprocess verification.

---

## Section 2 — Language, Compiler, Runtime, Tooling & FFI Bugs / Rough Edges (`L1`–`L8`, `R1`–`R5`, `T1`–`T7`, `C1`–`C5`, `F1`–`F9`)

Every finding below was directly encountered and verified during Campaign 1 (Chunks 0–5), preserving **100% of Chunk 0–3 observations** alongside final Chunk 4 and Chunk 5 empirical findings.

### 2.1 Language, Compiler & Type-System Limitations (`L1`–`L8`)

| ID | Issue | Where Hit (Verified) | Reproducer / Observed Error, Root Cause & BloodCell Workaround |
|---|---|---|---|
| **L1** | **`[lower] rejected provider_cycle` on recursive service-wrapping calls** | `pkg/calc_fml/run_bridges.blood` | **Behavior:** A recursive evaluator function that re-wraps an outer service inside a delegating `provide` fails lowering with `[lower] rejected provider_cycle`. **Root cause:** Static monomorphized layer resolution forbids recursive provider-graph cycles even when state is bounded. **Workaround:** Hoist all 4 bridge layers (`FmlHostFacts`, `FmlWeekState`, `FmlCellReader`, `FmlReferenceText`) once at top-level `evaluate_slice_inner` backed by `EvalBridgeState` + `FmlBridgeControl`. |
| **L2** | **`[contract] unsupported_type` on recursive structs** | `pkg/calc_fml/run.blood` | **Behavior:** Direct recursive structs and ergonomic heap-boxed recursive VM frames fail compilation with `[contract] unsupported_type`. **Root cause:** Value-type layout contract forbids recursive struct definitions without explicit arena indirection. **Workaround:** Flatten VM execution frames into an index-addressed `std.Portable` `CursorArena` (`Vec<ExecFrame>`). *(Improves stack safety, but adds index-management boilerplate when porting recursive AST/frame types.)* |
| **L3** | **Stateful wrapping layers cannot capture `mut` borrows (`layer_captures_borrow`) + non-reentrant `Mutex` trap** | `pkg/calc_fml/sheet_read.blood`, `pkg/calc_fml/run_bridges.blood`, `pkg/calc_engine/contract.blood` | **Behavior:** Wrapping layers (`SheetRead.TraceReads`, `RecalcTrace.Capture`, `FmlCallables`) cannot capture a `&mut` borrow (`layer_captures_borrow`), forcing `std.sync.Shared<std.sync.Mutex<T>>` (`13` sites) + companion `Control` services (`ReadTraceControl`, `RecalcTraceControl`). Worse, re-entrant higher-order functions (`MAP` → `LAMBDA` → `REDUCE`) deadlock if the `Mutex` stays held across nested evaluation. **Workaround:** Move state out via `Mutex<Option<EvalRun>>` + `std.mem.take`, unlock before recursing, and restore on every return/error path. |
| **L4** | **Empty effect row `from {}` on `std.tasks` and `pkg/verify` closures** | `pkg/calc_engine/recalc_parallel.blood:246, 806`, `pkg/calc_fml/verify_diff_tests.blood` | **Behavior:** `std.tasks.par_map_dynamic`, `par_for_chunks_mut`, and `verify.compare` require `from {}` closures (zero `needs`). **Root cause:** Closure effect rows cannot inherit read-only/stateless services from the enclosing scope. **Workaround:** Every parallel worker and verification closure manually re-`provide`s pure stateless services (`SoftAmdFpu`, `RecalcTrace.Null`, `Arena`, `SharedCollation`, etc.). |
| **L5** | **No built-in `SlotMap` ↔ `@derive(std.SoA)` coupling (and `BTreeMap` lacks `get_mut`/`update`)** | `pkg/calc_engine/state.blood`, `pkg/calc_engine/graph.blood` | **Behavior:** `std.SlotMap.remove(key)` swap-removes dense storage independently of parallel `@derive(std.SoA)` arrays. Separately, `std.BTreeMap` in `0.0.25` lacks in-place `get_mut`/`update`. **Workaround:** Capture `idx = nodes.index_of(key)` *before* `nodes.remove(key)`, manually call `meta.swap_remove(idx)` in lockstep, and guard with runtime `verify_soa_lockstep()`; in `graph.blood`, perform `remove` → mutate → `insert` on `BTreeMap`. |
| **L6** | **Reserved structural `.clone()` (`rejected reserved_copy`) & linear `Shared<Mutex<T>>`** | `pkg/calc_fml/callable.blood` | **Behavior:** Custom `.clone()` hooks are rejected (`rejected reserved_copy`), and `Shared<Mutex<T>>` is linear, complicating handle-table copy and epoch semantics. **Workaround:** `CallableTable.replace` explicitly rotates `identity = std.sync.next_unique_id()` instead of relying on custom clone hooks. |
| **L7** | **No compile-time `@target(arch: ...)` attribute** | `pkg/calc_x87_hw/layers.blood`, `pkg/calc_x87_hw/c/x87_hw.c`, `pkg/calc_ffi/c/fpu_guard.c` | **Behavior:** `@target(os: ...)` is OS-only (`linux`/`macos`/`windows`/`wasm`; colon syntax `:` not `=`), with no CPU architecture predicate. **Workaround:** Split architecture gating (`x86_64` vs `aarch64`) across runtime `std.os.host_arch_raw() is .Some(.X86_64)` in Blood and `#if defined(__x86_64__) \|\| defined(_M_X64)` in C. |
| **L8** | **`if`/`while` struct & variant literal syntax ambiguity** | `pkg/calc_engine/acceptance_tests.blood:3079` | **Behavior:** `if receipt.outcome == .Superseded { by: new_id } {` fails to parse because `{` opens the `if` block body rather than a struct/variant payload. **Workaround:** Parenthesize variant payloads in conditions: `if receipt.command == old_id && receipt.outcome == (.Superseded { by: new_id }) {`. *(Diagnostic message is clear, but frequently trips authors.)* |

### 2.2 Runtime Traps & Stdlib Sharp Edges (`R1`–`R5`)

| ID | Issue | Where Hit (Verified) | Reproducer / Observed Behavior, Root Cause & Workaround |
|---|---|---|---|
| **R1** | **Silent deep-cloning on `Vec.get(i)` / `Map.get(k)` / `Map.lookup(k)`** | Workspace-wide (**`2,917`** `.clone()` vs **`311`** `.get_view()` calls) | **Behavior:** Unlike Rust (where `.get()` returns `Option<&T>`), Blood's `Vec.get`, `Map.get`, and `Map.lookup` return owned values by **silently deep-cloning** heap structures (`Vec`, `Map`, `str`, `CalcValue`). Combined with habitual `.clone()`, this was the #1 driver of B1's **`1.06M` heap allocations / `563.6K` buffer copies** (`347.60 ms` vs Rust `125.30 ms`; see §2.3 reconciliation). **Workaround:** Audit hot paths to use `.get_view()`, `.update()`, and `SoA.view_of()` (scheduled for Deliverable 3). |
| **R2** | **UTF-8 runtime traps (`str.push_byte` & raw `str[a..b]` `utf8_boundary`, `trap=10`)** | `pkg/calc_func/catalogue_file_tables.blood:920-926` (Chunk 2); **`pkg/calc_ffi/direct.blood:825-845` (Chunk 5 — see F6!)** | **Behavior:** `str.push_byte(b)` traps on any byte `>= 0x80`. Raw byte slicing `name[0u64..6u64]` or `s[i..(i+1)]` traps with `blood trap: utf8_boundary` (`code=10`) whenever an index lands inside a multi-byte UTF-8 scalar (`"12345é"`, `"123😀"`, `"café"`). Caught in Chunk 2 Challenger fuzzing AND again in Chunk 5 C ABI code review (`F6`). **Workaround:** Always use `std.text.starts_with`, `is_char_boundary`, `std.text.decode_char` + `std.text.push_scalar`, or slice `[u8]` instead of `str`. |
| **R3** | **Default integer overflow traps** | `calc_soft87`, `calc_func` (`RAND`, `LCM`), `calc_engine` FNV-1a (`33` `@overflow(wrap)` annotations) | **Behavior:** Every `+`, `-`, `*`, unary `-`, and shift traps on overflow by default (including unsigned underflow like `count - 1u32` at `count == 0`). **Assessment:** Net positive for catching real logic bugs early, but requires disciplined `@overflow(wrap)`, `wrapping_*`, `checked_*`, and `std.u64.Wide` when porting hashes, PRNGs, and index arithmetic. |
| **R4** | **Narrow `caps` vs `provide { std.sys.Host }` footgun & default-open `caps`** | `tools/parity_driver/main.blood`, `docs/BLOOD_TOOLCHAIN_NOTES.md:12, 20` | **Behavior:** `std.sys.Host` bundles `.Net`, `.Process`, `.Clock`, `.Random`, `.Tty`, etc., causing compilation failure inside narrow-cap packages (`caps: [.Env, .Fs, .Stdio]`). Conversely, **omitting** `caps` in `package.blood` silently grants **all** host capabilities (default-open rather than default-closed). **Workaround:** Explicitly declare `caps: []` on every pure package and provide individual narrow layers (`std.sys.Env.Live`, `Fs.Live`, `Stdio.Live`) in binaries. |
| **R5** | **Stdlib naming surprises & `anomalyco/blood` `HEAD` (`~/ref-blood`) drift** | `docs/BLOOD_TOOLCHAIN_NOTES.md:5-14` | **Behavior:** `Fs.read` (not `read_bytes`), `Stdio.write_err_bytes` (not `write_err`), `std.os.args()[0]` is the **first user argument** (not `argv[0]`), `std.sys.IoKind.NotPermitted` added in `0.0.24`. Meanwhile, `anomalyco/blood` `HEAD` (`~/ref-blood`) drifted ahead of released `v0.0.25` (`std.bytes.Writer` removed; `Task.is_finished`/`Barrier` added post-`0.0.25`). **Workaround:** Treat installed `~/.blood/toolchains/v0.0.25/share/skill/{std,pkg}.sig` and `blood guide` as the sole API authority. |

### 2.3 Tooling, CLI, Lint, Profiling & Concurrency Findings (`T1`–`T7`, `C1`–`C5`)

| ID | Area | Observed Issue & Verified Evidence | Workaround Used |
|---|---|---|---|
| **T1** | **Silent `*_tests.blood` exclusion breaks `blood build` after `blood check` passes** | Naming a production hypothesis-testing module `pkg/calc_func/dist_tests.blood` (`T.TEST`, `F.TEST`, `Z.TEST`, `CONFIDENCE.T`) passed `blood check` and `blood test`, failing only at `blood build parity_driver.main` because `*_tests.blood` is excluded from non-test compilation batches. | Renamed to `pkg/calc_func/dist_hypothesis.blood`. |
| **T2** | **Default verdict cache + 500-test reaching cap + 30s default timeout** | `blood test` caches verdicts unless `BLOOD_NO_VERDICT_CACHE=1`, defaults to a 30s per-test timeout, and silently caps reaching tests at 500 unless `--all-reaching` is passed (our suite has `751` tests). Any of these defaults can silently skip or mask CI regressions if omitted. | Hardcoded `BLOOD_NO_VERDICT_CACHE=1 blood test --all-reaching --release --timeout 120` in `tools/parity-gate`. |
| **T3** | **Workspace loading granularity & missing `--manifest-path`** | (a) `blood check pkg/<name>` from workspace root exits 2 (`error: no matching definitions`) until registered in `workspace.blood`; there is no `--manifest-path`. (b) A syntax error in one sibling test file (`pkg/calc_engine/acceptance_tests.blood`) aborts workspace-wide `blood check`/`lint`/`test` even for unrelated packages during parallel edits. | Register new packages in `workspace.blood` first; serialize workspace-wide checks across workers. |
| **T4** | **`lint[silent_catch]` & `lint[empty_catch_swallow]` verbosity** | Banning `_ => ...` in `catch` forced enumerating 6–11 error variants verbatim whenever collapsing a single typed domain error enum to Excel `#REF!` or rollback — e.g. all 11 `ApplyError` variants in `pkg/calc_engine/verify_model_tests.blood:84-94` (`StaleBase`..`SheetIdExhausted`). | Enumerate every variant explicitly. |
| **T5** | **Dual replay-token UX (`blood test --replay` vs `TrialOptions.replay`)** | Runner-rooted `(seed: u64, mut t: std.Tape)` tests emit `bt1_` tokens replayed via `blood test --replay <TOKEN>`, whereas in-process `verify.compare` tests emit `replay token: bt1_...` that `blood test --replay` cannot replay directly — authors must paste the token into `TrialOptions.replay`. | Paste `verify.compare` tokens into `TrialOptions.replay` manually. |
| **T6** | **`blood profile --against` in KVM VMs & `--lto thin` `ld.lld` dependency** | Without PMU hardware counters in KVM and when host load `> 2.00`, `blood profile --against` classifies 0–6 ABBA sweeps with tight 95% CIs (`[0.27..0.38]`) as `NOISE / INCONCLUSIVE` with no `--max-load` override. Separately, `--lto thin` requires external `ld.lld` (not bundled with the toolchain). | Run `blood profile --against` strictly on an idle VM (`load < 2.00`; reconciled below). |
| **T7** | **Installer `$PATH` & `--emit staticlib` external `libs`/`ld_flags` rejection** | (a) `install.sh` installs `blood` to `~/.blood/bin` without adding it to non-interactive shell `$PATH` (so hooks/CI fail unless prepended). (b) `--emit staticlib` rejects any `allow_ffi: true` dependency specifying external `libs`/`ld_flags` (directly rewarding our pure-Blood PCRE2 VM and self-contained `c/x87_hw.c` + `c/fpu_guard.c`). | Prepend `/home/antigravity/.blood/bin` in scripts/hooks; keep all `c_sources` free of external `libs`/`ld_flags`. |
| **C1** | **Chunk 4: `blood test --engine vm` vs `--release` 1:1 pairing & full-suite wall time** | `Tasks.Deterministic` and `std.Tape` tests (`5` tests total: 3 `calc_engine_det_*`, `callable_ids_cannot_cross_thread_owners`, `vdiff_tape_expression_invariants`) are **refused** under native `--release` (`use --engine vm`), while `PoolTasks` tests cannot run under `--engine vm`. Uncached full workspace testing requires 2 passes (`310.97s` native release for `746` tests + `225.09s` `--engine vm` for `5` tests = **`536.06s`**, ~94% of `--milestone chunk5`'s `569.17s` total; `--list` alone costs `~53s`). | `tools/parity-gate` runs 1 native `--release` pass, dynamically verifies every `refused` line matches `_VM_REFUSED_RE`, and runs 1 paired `--engine vm -k ...` pass verifying exact 1:1 count match (avoiding `--list`). |
| **C2** | **Chunk 4: `.blood-cache` lock contention across concurrent agents** | Running two `blood test` or `blood build` processes concurrently across parallel agents contends on `.blood-cache`, causing severe stalls and timeouts on a 4-vCPU VM. | Strict serialized `blood test`/`blood build` ownership (1 agent builds/tests at a time; Challengers run pre-built binaries/C harnesses read-only). |
| **C3** | **Chunk 4: Orphaned `blood test` & `cohort.bin` child processes on timeout** | When a parent shell command times out (`timeout` / SIGTERM), `blood test` can leave orphaned `blood` and `cohort.bin` test-runner child processes alive consuming massive RAM — directly observed during Chunk 4 (`worker_b4_finish`: an orphaned `blood test pkg/calc_engine --release --timeout 120` holding **`11.4 GB` RSS** alongside 4 stray `cohort.bin` children). | Explicit process-group cleanup (`pkill` + `ps aux` verification) before idle-VM verification and benchmarking. |
| **C4** | **Chunk 4/5: LLVM `--release` build/link wall times on large multi-crate graphs** | While `blood check` is `0.01s`, LLVM `--release` compilation/linking of the 270k-LOC graph is heavy: `cdylib` (`libdnacalc.so`, `26 MiB`) took **`1m47.9s` cold / `59.8s` incremental**; `staticlib` (`libdnacalc.a`, `59 MiB`) took **`1m0.9s` cold / `18.75s` incremental**; uncached `blood test --all-reaching --release` took **`310.97s`**. | Workers use a fast inner loop (`blood check` + package-scoped `blood test pkg/<active> --release` + `--quick-status` in `4.8–7.8s`), reserving full `--milestone` sweeps for converged verification waves. |
| **C5** | **Chunk 4/5: `PoolTasks` `par_map_dynamic` / `fork` `Shareable` service constraint** | Under `PoolTasks`, any service/layer captured across `fork` or `par_map_dynamic` must be `shareable` (`Shared<Mutex<T>>` / `Atomic` / stateless). In `pkg/calc_engine/recalc_parallel.blood:770-837`, `Lines` and `CollationTable` had to be moved into `Shared<Mutex<...>>` and restored after `par_map_dynamic`. In `pkg/calc_ffi/ffi_l2_tests.blood:1115-1148`, `calc_x87_hw.X87Shim` is non-`shareable`, blocking `PoolTasks` `fork` unit tests from invoking `dna_formula_value_impl` / `dna_get_impl` directly. | Mark thread-safe C-shim `extern service`s `pub shareable extern service` (`CAlloc`, `FpuGuard`, `HdrShim`, `DnaFuncCb`), and exercise full cross-thread FFI paths via native C11 `pthread_create` harnesses. |

#### Profiling Baseline Reconciliation (Mid-Chunk-4 Interim vs. Final Idle-VM `docs/benchmarks/chunk4-engine-profile.md`)

An earlier mid-Chunk-4 interim snapshot taken under background load (`load > 2.00`, before Wave B3/B4 completion) cited `B1 = 386 ms` / `89.4 MiB` / `1.01M` allocs / `563.6K` buf-copies and an `18.2 MiB` stripped `parity_driver`. The authoritative **final idle-VM Chunk 4 baseline** (`load 1.22–1.23/4 < 2.00`, 6× ABBA + 1 warmup, **byte-for-byte stdout checksum `ck=verified` on all 18 ABBA pairs**, full [`docs/benchmarks/chunk4-engine-profile.md`](benchmarks/chunk4-engine-profile.md)) is:

| Workload | Stdout Checksum (`ck=verified`) | BloodCell Median Wall | Rust Median Wall | Ratio (`rival/blood`, 95% CI) | BloodCell / Rust RSS | BloodCell Allocs / Buf-Copies | Stripped Binary (Blood / Rust) |
|---|---|---:|---:|---:|---:|---:|---|
| **B1** (`10,000` static cells) | `0xc89653303187a080` | **`347.60 ms`** | `125.30 ms` | `0.36x` (`[0.34..0.39]`) | `90.8 MiB` / `35.9 MiB` | **`1.06M` / `563.6K`** | `24.3 MiB` / `35.4 MiB` (`1.46×` smaller) |
| **B2** (`500` `INDIRECT`s) | `0x2e446867786e62fd` | **`71.86 ms`** | `29.13 ms` | `0.40x` (`[0.36..0.46]`) | `28.6 MiB` / `16.6 MiB` | **`262.5K` / `129.3K`** | `24.3 MiB` / `35.4 MiB` |
| **B3** (`1,000` running totals) | `0x67261d3e22ae3ce7` | **`251.23 ms`** | `66.55 ms` | `0.27x` (`[0.26..0.28]`) | `22.2 MiB` / `13.8 MiB` | **`180.8K` / `52.3K`** | `24.3 MiB` / `35.4 MiB` |

Algorithmic incremental scaling is already confirmed (`B1` leaf edit `215 ms` cold → `2 ms` / `963 µs` in `blood bench`, `>100×`; `B2` warm `INDIRECT` `34 ms` → `17 ms` with `500 → 0` waits; `B3` `edit_a1000` `126 ms` → `<1 ms` / `352 µs` in `blood bench`, `258×`). The `2.5–3.7×` full-chain gap is directly explained by the `1.06M` allocs / `563.6K` buf-copies caused by **R1** (`.get()`/`.lookup()` + `.clone()`), targeted in Deliverable 3 (§4).

### 2.4 Chunk 5 C ABI & FFI Bugs and Quirks (`F1`–`F9`, All Empirically Verified Live)

| ID | Bug / Quirk | Exact Reproducer / Location | Observed Failure / Behavior & Root Cause | Verified BloodCell Workaround |
|---|---|---|---|---|
| **F1** | **COMPILER BUG: `std.hot.try_box_lease` BIR `BorrowedDef` lowering failure on non-`Copy` payloads** | `std.hot.try_box_lease<EngineBox>(raw, ENG_KEY)` when `EngineBox` owns `calc_engine.ModelRoot` + `EngineState` (`std.sig:1839`; verified in Chunk 5 FFI probe) | Fails compilation with `[lower] unsupported ownership: BIR ownership rule BorrowedDef: borrowed register defined by a non-borrowing op`. Blocks the primary ergonomic `std.hot` lease API on real non-`Copy` owned handles. | Use the two-step **`std.hot.try_box_ticket` + `std.hot.box_open` + `box_restore`/`box_retire`** API (`0` occurrences of `try_box_lease` across `pkg/calc_ffi`). |
| **F2** | **SILENT TRAP FOOTGUN: Non-`Option` `@export -> std.ffi.Ptr<T>` traps on `Ptr.null()`** | `@export fn f() -> std.ffi.Ptr<u16> { std.ffi.Ptr.null<u16>() }` | Triggers **`trap: assertion_failed` (`code=9`)** at wrapper exit! Because the `@export` trap firewall zeroes the C return register on trap, any C caller that does not poll `<prefix>_last_trap_code()` silently receives `NULL` while thread-local trap state is poisoned. | Declare every nullable C pointer return as **`-> Option<std.ffi.Ptr<T>>`** or **`-> Option<std.ffi.MutPtr<T>>`** (emits `const T *` / `T *`, returns `NULL` for `.None` with `last_trap_code == 0`, as on `dna_last_error`). |
| **F3** | **Nested `provide { std.Unsafe }` required for `@indirect` callbacks + lexical `provide` dispatch** | `pkg/calc_ffi/exports_l2.blood` (`provide { std.Unsafe, DnaFuncCb } { ... }`) | Combining `std.Unsafe` and an `@indirect` callback service in one `provide` block is rejected (`cannot provide ... without std.Unsafe in scope ... wrap it in an outer provide { std.Unsafe }`). Separately, lexical `provide` binding requires 3-way `if/else` dispatch for `SoftIntelFpu`/`HardFpu`/`SoftAmdFpu` at every evaluation entry point. | Nest `provide { std.Unsafe, ... } { provide { DnaFuncCb } { provide { CDefinedUserFunctionHost } { ... } } }`. |
| **F4** | **`--emit-header` struct prefixing, `#define` vs `enum` collision, `@export(abi="C")` rejection, AND `Option<MutPtr<CSize>>` rejection** | `target/blood/dnacalc_blood.h:25-130, 158`; `pkg/calc_ffi/exports_l1.blood:139, 153` | (a) `@export(abi = "C")` rejected (`@export symbol name must be a string literal`). (b) `--emit-header` prefixes every struct/union as `<pkg>_<Type>` (`calc_ffi_DnaValue`, never `dna_value`) and emits `#define` for `@export const` (which collides with C `enum` constants in official headers). (c) **`Option<std.ffi.MutPtr<std.ffi.CSize>>` is REJECTED in `@export`** (`parameter does not cross to C`), forcing `Option<std.ffi.MutPtr<u64>>` (emits `uint64_t *length` instead of `size_t *length` at `dnacalc_blood.h:158`). | Do NOT `@export` C enum constants (`0` `DNA_*` macros in `dnacalc_blood.h`); C consumers include official `dnacalc*.h` while `pkg/calc_ffi/tests_c/test_layout_assert.c` checks `_Static_assert` offset/size/align parity against `dnacalc_blood.h`; use `Option<std.ffi.MutPtr<u64>>` (ABI-identical to `size_t *` on 64-bit LP64/LLP64, though not 32-bit portable). |
| **F5** | **Untyped `blood_cfn_t` fallback in `--emit-header` for `CFn` containing `Option<MutPtr<()>>`** | `target/blood/dnacalc_blood.h:27, 140, 168` (`dna_define`, `dna_read_files_with`) | `Option<std.ffi.CFn<fn(i32) -> i32>>` emits strongly typed `typedef int32_t (*blood_cfn_i32_to_i32)(int32_t);`, whereas `dna_define`'s `CFn` containing `Option<std.ffi.MutPtr<()>>` falls back to untyped `typedef void (*blood_cfn_t)(void);` (`extern int32_t dna_define(..., blood_cfn_t function, void *user);`). | Binary calling convention is identical on `x86_64`/`aarch64`; C callers include official `dnacalc_formulas.h` for strongly typed `dna_function`. |
| **F6** | **CRITICAL ARCHITECTURAL GAP: Runtime traps inside `@export` unwind past manual cleanup guards (No `defer` / RAII)** | `pkg/calc_ffi/direct.blood:825-845` (pre-fix `debug_quote_str` sliced `s[i..(i+1)]`) | Passing non-ASCII error input (`dna_call(eng, u"café")`, `dna_parameters(eng, u"😀")`, `dna_get(book, u"é!A1")`) triggered **`trap=10` (`utf8_boundary`)**. The `@export` trap firewall caught the trap and returned **`0` (`DNA_OK`!)** to C while **unwinding right past** `FpuGuard.restore`, `HdrShim.engine_leave`, `HdrShim.workbook_set_calculating(..., 0)`, and `std.hot.box_restore` — permanently bricking the engine (`"the engine is calculating"`), bricking the workbook (`"the workbook is calculating"`), and leaking hostile `x86_64` FPU control-word state into the C host! | Fixed `debug_quote_str` to iterate Unicode scalars via `std.text.decode_char` + `std.text.push_scalar` (zero byte slicing, `trap=0`). Demonstrates why Blood FFI urgently needs `defer` or trap-safe cleanup guards at `@export` boundaries. |
| **F7** | **`--emit staticlib` target limits & `libs`/`ld_flags` rejection** | `compiler/drive/build/targets.blood:336-354` | `--emit staticlib` supports Linux ELF (`x86_64`/`aarch64`, glibc/musl) and Apple `arm64` ONLY — **not Windows (`windows-x64`) or `wasm32`** (`--emit-header` is also refused on `wasm32`), and refuses any `allow_ffi: true` dep declaring external `libs`/`ld_flags`. | Ship `--emit cdylib` on Windows/WASM; keep `calc_x87_hw` and `calc_ffi` C shims free of external `libs`/`ld_flags`. |
| **F8** | **Workspace ancestor rule for `.Path` deps** | Root `workspace.blood` | A standalone package outside a workspace cannot depend on a workspace member via `.Path` (`declare both packages in a workspace at their common ancestor`). | Keep FFI and tool packages inside the root `workspace.blood` (`9` members). |
| **F9** | **`std.hot` lacks shared-read / blocking claim AND `std` lacks OS thread `yield_now()`** | `std.sig:1837-1839, 6430, 6448`; `pkg/calc_ffi/c/fpu_guard.c:170-176` | `std.hot.try_box_ticket` is exclusively non-blocking (`BoxClaim.{Invalid, Busy, Claimed}`), even for reading immutable `Copy` slot structs (`EngineSlot`/`FormulaSlot`/`WorkbookSlot`), and `std` has no OS thread yield primitive outside `std.tasks.Tasks` (`fiber_yield` is VM/fiber only). Under 7-vs-1 `pthread` hammering, a 64-spin `.Busy` give-up caused **`10,434/12,000` (87%) spurious owner failures**, and 0-retry `.Busy` on `dna_engine_free` leaked **`43–102/200` (21–51%)** engines! | Added `bc_hdr_yield()` (`sched_yield()` / `SwitchToThread()`) in `pkg/calc_ffi/c/fpu_guard.c:170-176` + 32-spin+yield `claim_*_slot_ticket` loops + holding `EngineSlot` open during atomic `BcEngineHeader` reads — reducing contention errors and leaks to **`0` across `679,427` `.so` / `638,307` `.a` foreign ops and `200/200` free trials**. |

---

## Section 3 — Prioritized Actionable Recommendations for the Blood Team

### P0 — Bugs, Silent Traps & CI Correctness Hazards

| # | Proposal | Findings | Concrete Payoff |
|---|---|---|---|
| **P0-1** | **Fix BIR `BorrowedDef` lowering bug in `std.hot.try_box_lease<T>` for non-`Copy` payloads** | **F1** | Unblocks the primary ergonomic `std.hot` lease API on real owned handles (`ModelRoot`/`EngineState`) without forcing manual `try_box_ticket` + `box_open` + `box_restore`. |
| **P0-2** | **Reject (or warn/forbid) returning `Ptr.null()` from non-`Option` `@export -> std.ffi.Ptr<T>` (and make `@export` trap return sentinels configurable)** | **F2, F6** | Eliminates the silent `code=9` trap that zeroes the C return register (masquerading as valid `NULL` or `DNA_OK = 0` while poisoning thread trap state). |
| **P0-3** | **Allow `Option<std.ffi.{Ptr, MutPtr}<std.ffi.CSize>>` (plus `CSsize`/`CLong`) in `@export` signatures** | **F4** | Emits portable `size_t *` instead of `uint64_t *` in `--emit-header` — essential for 32-bit targets and strict C11 header drop-in compatibility. |
| **P0-4** | **Warn in `blood check` when non-test code references symbols from `*_tests.blood` / `*_spec.blood`** | **T1** | Eliminates the `dist_tests.blood` failure mode where `blood check` and `blood test` pass and `blood build` fails later. |
| **P0-5** | **Add `--no-cache` CLI flag (and `workspace.blood` option) for `blood test`, warn prominently when the 500-test cap truncates, and terminate child `cohort.bin` process groups cleanly on parent timeout/SIGTERM** | **T2, C3** | Prevents silent stale CI verdicts, silently omitted tests beyond 500, and orphaned `11.4 GB` RSS `blood test` / `cohort.bin` zombies. |
| **P0-6** | **Add `blood lint` diagnostics for (a) unguarded `str[a..b]` byte slicing / non-ASCII `str.push_byte` risk and (b) `.get()`/`.lookup()` deep-cloning heap collections (`Vec`/`Map`/`str`)** | **R1, R2, F6** | Statically flags both the #1 runtime trap class (`utf8_boundary` `trap=10`) and the #1 performance cliff (`1.06M` allocs in B1). |

### P1 — Ergonomics, Trap-Safe RAII, Concurrency & C ABI Interop

| # | Proposal | Findings | Concrete Payoff |
|---|---|---|---|
| **P1-1** | **Add `defer` or trap-safe scoped cleanup guards (especially at `@export` FFI boundaries)** | **F6** | Guarantees FPU restore (`fldenv`/`ldmxcsr`), atomic depth decrements, and `std.hot.box_restore` execute even if an inner bug traps — preventing permanent handle bricking and host FPU state corruption. |
| **P1-2** | **Add `std.hot.box_read_copy` / blocking `box_ticket` wait and `std.sync.yield_now()` for OS threads** | **F9** | Eliminates custom C `sched_yield`/`SwitchToThread` shims and `.Busy` contention hazards when multiple OS threads inspect opaque FFI handles. |
| **P1-3** | **Support scoped `mut` / re-entrant single-threaded wrapping-layer state, pure/read-only `needs` inheritance in `from {}` closures (`std.tasks`, `pkg/verify`), and single-block `provide { std.Unsafe, @indirect Cb }`** | **L3, L4, F3, C5** | Eliminates `Shared<Mutex<Option<T>>>` move-out deadlock workarounds, repetitive inner `provide` boilerplate in parallel/verify closures, and redundant nested `provide` blocks. |
| **P1-4** | **Enhance `--emit-header`: optional unprefixed C type names (`@repr(C, name = "dna_value")`), strongly typed `CFn` typedefs when signature contains `Option<MutPtr<()>>`, and optional C `enum` emission for `@export const`** | **F4, F5** | Makes `--emit-header` directly usable as a drop-in C11 header for pre-existing ABIs without `<pkg>_` renaming, `#define` collisions, or `blood_cfn_t` erasure. |
| **P1-5** | **Add compile-time `@target(arch: "x86_64" \| "aarch64" \| "wasm32")`, `std.SlotMapSoA<T>`, `BTreeMap.update`/`get_mut`, and typed wildcard `catch { err: ErrorType => ... }` for `lint[silent_catch]`** | **L5, L7, T4** | Unifies CPU architecture gating inside Blood (important for Campaign 2+ ARM64/x86-64 VBA JIT), eliminates manual `SlotMap`+`SoA` lockstep bookkeeping, and removes 11-arm exhaustive `catch` boilerplate. |

### P2 — Build Speed, Multi-Agent Tooling & Target Reach

| # | Proposal | Findings | Concrete Payoff |
|---|---|---|---|
| **P2-1** | **Optimize LLVM `--release` incremental codegen/link times & add finer-grained `.blood-cache` locking with lock-wait diagnostics** | **C2, C4** | Cuts `1m47.9s` cold `cdylib` / `310.97s` native + `225.09s` VM uncached test sweeps and prevents silent multi-agent `.blood-cache` lock stalls. |
| **P2-2** | **Add single-command `blood test --with-vm` (auto-running VM-refused tests on `--engine vm`), unify `blood test --replay` for in-process `verify.compare` tokens, isolate unrelated sibling test parse errors in `blood check <pkg>`, and add `--manifest-path`** | **T3, T5, C1** | Eliminates custom `_VM_REFUSED_RE` two-pass CI harness parsers, enables one-command fuzz failure replay, and unblocks parallel multi-file editing. |
| **P2-3** | **Extend `--emit staticlib` to Windows (`windows-x64`), add `--max-load <N>` / wall-CI verdict mode in `blood profile --against` for PMU-less VMs, and tag `docs/guide` per toolchain release** | **T6, F7, R5** | Completes Windows static library delivery, makes cloud-VM benchmark verdicts unambiguous, and eliminates `anomalyco/blood` `HEAD` vs installed release drift. |

---

## Section 4 — Handoff Baseline for BloodCell Deliverable 3 (Post-Parity Optimization & Hygiene Pass)

> **Execution Ordering Note (`ORIGINAL_REQUEST.md`):** Post-Chunk-5 Deliverable 2 (**Rust-Version Resynchronization Pass**, advancing `$DNACALC_ROOT` from `77ec2d12` to latest `origin/master`) runs **before** Deliverable 3 (**Performance & Hygiene Optimization Pass**) so that we optimize the latest synced BloodCell codebase and benchmark it head-to-head against the latest Rust `DnaCalc`. After Deliverable 3 completes, its before/after deltas and Deliverable 2's resync-workflow lessons will be appended to this report.

### 4.1 Locked Pre-Optimization Benchmark Baseline (Campaign 1 @ `77ec2d12`)

- **Saved `blood bench` baseline:** `.blood/bench/chunk4.jsonl` (recorded by `blood bench pkg/calc_engine --save chunk4`, `-O3`):
  - `calc_engine.bench_b1_static_10k_leaf_edit`: **`963,008 ns/iter`** (`p95 1,030,385 ns`, `96.6 MiB` RSS)
  - `calc_engine.bench_b1_static_10k_root_edit`: **`115,006,751 ns/iter`** (`p95 127,675,060 ns`, `97.4 MiB` RSS)
  - `calc_engine.bench_b2_indirect_500_warm`: **`6,454,536 ns/iter`** (`p95 6,773,854 ns`, `21.9 MiB` RSS)
  - `calc_engine.bench_b3_running_total_1000_a1`: **`90,781,876 ns/iter`** (`p95 108,931,149 ns`, `17.6 MiB` RSS)
  - `calc_engine.bench_b3_running_total_1000_a1000`: **`352,223 ns/iter`** (`p95 359,461 ns`, `16.5 MiB` RSS)
- **Idle-VM `blood profile --against` baseline (`docs/benchmarks/chunk4-engine-profile.md`):**
  - **B1:** `347.60 ms` vs `125.30 ms` (`0.36x`), **`1.06M` allocs / `563.6K` buf-copies**, `90.8 MiB` RSS (`ck=verified`).
  - **B2:** `71.86 ms` vs `29.13 ms` (`0.40x`), **`262.5K` allocs / `129.3K` buf-copies**, `28.6 MiB` RSS (`ck=verified`).
  - **B3:** `251.23 ms` vs `66.55 ms` (`0.27x`), **`180.8K` allocs / `52.3K` buf-copies**, `22.2 MiB` RSS (`ck=verified`).

### 4.2 Verified Static Cloning & Lookup Hotspots (`HEAD` = `dbd4625`)

| Hotspot File | `.clone()` | `.get()` / `.lookup()` (cloning) | `.get_view()` (borrowing) | Primary Blood-Native Optimization Target |
|---|---:|---:|---:|---|
| `pkg/calc_engine/recalc.blood` | 71 | 26 | 18 | Switch hot lookups to `.get_view()` / `.update()`; reuse wave scratch buffers via `provide { std.mem.Arena }` / `clear()`. |
| `pkg/calc_engine/read.blood` | 68 | 18 | 21 | Borrow cached `CalcValue` / `CellInput` views during `SheetRead.Live` cell/area reads. |
| `pkg/calc_engine/model_root.blood` | 60 | 18 | 8 | Avoid full-map clones in `ModelRoot.apply`; borrow sheet tables via `.get_view()` and pre-size batch vectors. |
| `pkg/calc_engine/state.blood` | 53 | 16 | 21 | Read hot `NodeMeta.SoA` columns directly via `view_of()` instead of reconstructing whole `FormulaNode`s. |
| `pkg/calc_fml/run.blood` | 97 | 8 | 0 | **#1 single-file clone hotspot** (`97` `.clone()`, `0` `.get_view()`): reuse `EvalRun` operand/frame buffers across cell evaluations inside a recalc wave and eliminate per-instruction clones. |
| `pkg/calc_func/fam_grouping.blood` | 85 | 0 | 0 | Pre-size output `Vec`s (`with_capacity`) and move instead of clone on grouping/sorting. |
| `pkg/calc_func/fam_arrays.blood` | 74 | 1 | 0 | Pre-size dynamic-array builders and avoid per-cell cloning on shape transforms. |
| `pkg/calc_func/fam_aggregate.blood` | 58 | 0 | 0 | Eliminate intermediate value clones in aggregate loops. |
| `pkg/calc_func/fam_lookup.blood` | 57 | 0 | 0 | Borrow lookup slices/views and pre-size match buffers. |
| *(Subtotal across `fam_{grouping,arrays,aggregate,lookup}`)* | *(274)* | *(1)* | *(0)* | — |

### 4.3 Verified `blood lint` Advice Ledger (`0` Errors, `0` Warnings, `163` Advice)

Measured directly via `blood lint` across all 9 workspace packages (`270,346` LOC, `2.42s`):

| Count | Lint Rule | Deliverable 3 Action |
|---:|---|---|
| **103** | `advice lint[needless_clone]` | Direct zero-risk allocation cuts across engine, evaluator, and function families. |
| **26** | `advice lint[unused_needs]` | Trim dead effect rows to tighten signatures and reduce monomorphization bloat. |
| **11** | `advice lint[bool_param_flag]` | Replace ambiguous boolean flags with typed 2-variant enums where non-breaking. |
| **10** | `advice lint[unmarked_copy]` | Add `@derive(Copy)` to small value structs so passes avoid redundant `.clone()`. |
| **7** | `advice lint[large_copy_struct]` | Remove `Copy` from oversized structs to eliminate silent memcpy inflation. |
| **2** | `advice lint[unused_fails]` | Remove dead `fails` clauses from infallible helpers. |
| **1** | `advice lint[while_push_grow]` | Pre-allocate loop output `Vec` (`with_capacity`). |
| **1** | `advice lint[swappable_str_params]` | Disambiguate adjacent `str` parameters. |
| **1** | `advice lint[lex_of_prefix]` | Align constructor naming convention. |
| **1** | `advice lint[lex_make_constructor]` | Align constructor naming convention. |
| **163** | **Total (`0` errors, `0` warnings)** | **Gate:** `BLOOD_NO_VERDICT_CACHE=1 ./tools/parity-gate --milestone chunk5` must remain **100.0% 0-ULP PASS** + idle-VM `ck=verified` `blood profile --against` + `blood bench --compare` + `@budget(max_heap_allocs: 0)`. |

---

## Section 5 — Post-Campaign-1 Addendum (2026-12-30): Rust Resync (Deliverables 2 & 2b) & Optimization Pass (Deliverable 3)

Following Campaign 1 (`dbd4625`), we executed the two post-Chunk-5 follow-up phases against live upstream `DnaCalc/DnaCalc` `master` while holding **100.0% 0-ULP parity**, **`0` `unsafe` in `.blood`**, **`0` `std.Unsafe` outside `pkg/calc_ffi`**, and **`6/6` pure core packages at `caps: []`** (workspace scale now **`272` `.blood` files / `283,639` LOC**).

### 5.1 Deliverables 2 & 2b — `+936`-Commit Resync (`77ec2d12` → `487f6c21`) & FFI Tooling Lessons

- **Full Core Resync (`+936` Upstream Commits, `DNACALC_DIRTY=0`):** Synced all 8 Campaign 1 packages across `+900` commits (`77ec2d12` → `278a68fb`, 51/51 Must-Port items in `docs/design/rust-sync-77ec2d12-to-278a68fb.md`) plus `+36` catch-up commits (`278a68fb` → `487f6c21`, 16/16 Must-Port items in `docs/design/rust-sync-278a68fb-to-487f6c21.md`), strictly preserving all `6/6` Excel-exact fixes in [`docs/deviations/EXCEL_VS_RUST.md`](deviations/EXCEL_VS_RUST.md).
- **`558/558` Intel Silicon Closure & Zero System `libm`:** Upgraded the Intel x87 float80 model (closing row `87` `EXP` `0x3fe9beba0a17700f` to **`558 / 558` vs. both Rust and live Intel silicon, `0` diffs**), updated Apple Silicon `DNA_PROCESSOR_DEFAULT` → `DNA_PROCESSOR_INTEL`, and eliminated all remaining production `std.f64.{sin,cos,tan,exp,ln,log,pow,min,max,clamp}` calls across `calc_value`/`calc_soft87`/`calc_func` (`0` system `libm` dependencies).
- **New FFI Tooling Finding (`F10`) — `ld_flags` `-Wl,-z,nodelete` Preflight Rejection & `bc_pin_dso_nodelete` Workaround for `unload.c`:**
  - *Observed constraint:* Upstream `calc-hosting-ffi/tests/unload.c` exercises `dlopen`/`dlclose` survival on `libdnacalc.so` (which Rust handles via `-Wl,-z,nodelete`). In Blood `v0.0.25`, adding `ld_flags: ["-Wl,-z,nodelete"]` to `pkg/calc_ffi/package.blood` is **rejected at preflight** by `--emit staticlib` (`T7`/`F7`), breaking dual `cdylib`+`staticlib` emission from one package.
  - *Verified workaround:* Added a zero-export `static void __attribute__((constructor)) bc_pin_dso_nodelete(void)` in `pkg/calc_ffi/c/fpu_guard.c` (`#define _GNU_SOURCE` at line 1 + `<dlfcn.h>` guarded to `__APPLE__` or Linux `__GLIBC__ >= 2.34` where `dladdr`/`dlopen` reside in `libc` with zero `-ldl` dependency) that pins the DSO via `dlopen(info.dli_fname, RTLD_LAZY | RTLD_NOLOAD | RTLD_NODELETE)`. Result: verbatim upstream `unload.c` passes (`ended\n`, `EXIT=0`, `10/10 C11 PASS`) while preserving `0` external `libs`/`ld_flags` and **`51/51 dna_* + 5/5 dnacalc_rt_*` (`0` leaks)** on BOTH `libdnacalc.so` and `libdnacalc.a`.
  - *Recommendation (`P1-6`):* Support target-scoped `cdylib_ld_flags` (ignored by `--emit staticlib`) or a native `@cdylib(nodelete: true)` manifest flag so DSO lifecycle flags do not break dual `cdylib`/`staticlib` packages.

### 5.2 Deliverable 3 — Post-Parity Performance & Hygiene Optimization Pass (vs. Rust `487f6c21`)

Targeting the exact bottlenecks identified in §2.2 (**R1**) and §4 (`ModelRoot.apply_in_place` + zero-alloc `hash_op_batch`, borrowed `FormulaInstance` + `EvalScratch.arena` reuse, P2/P4/P8 zero-allocation `over_ordinary_numbers`, P9 inline 3-cell `CellReads` + empty-spill fast path, zero-copy streaming `SheetCells.for_each_view_in` + `CellSumDirect.Live`, and P12 `WhatIfReader` row coalescing), all 14 parity-gate suites (`19/19` checks, `0` diffs), `318/318` native + `3/3` VM `calc_engine` tests, and `20,800` `plain_numbers_tests` pairs remained **100.0% 0-ULP PASS**. Full report: [`docs/benchmarks/post-campaign1-opt-profile.md`](benchmarks/post-campaign1-opt-profile.md).

#### Idle-VM Head-to-Head Results (`blood profile --against`, 6× ABBA + 1 Warmup, `load 0.27/4`, `ck=verified` on all 18/18 ABBA pairs)

| Workload | Pre-D3 BloodCell | Post-D3 BloodCell | Speedup (`Pre → Post`) | Rust `487f6c21` | Wall Ratio (`rival/blood`, 95% CI) | Allocs (`Pre → Post`) | Buf-Copies (`Pre → Post`) | BloodCell RSS (`Pre → Post`) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| **B1** (`10,000` static cells) | `396.74 ms` | **`235.82 ms`** | **`1.68×`** (`-40.6%`) | `86.37 ms` | `0.22x` → **`0.36x`** `[0.32..0.38]` | `1.19M` → **`423.1K`** (**`-64.4%`**) | `663.6K` → **`288.0K`** (**`-56.6%`**) | `91.6` → **`85.4 MiB`** (`-6.2 MiB`) |
| **B2** (`500` `INDIRECT`s) | `76.72 ms` | **`57.11 ms`** | **`1.34×`** (`-25.6%`) | `26.50 ms` | `0.36x` → **`0.46x`** `[0.44..0.50]` | `272.1K` → **`180.3K`** (**`-33.7%`**) | `135.3K` → **`87.5K`** (**`-35.3%`**) | `29.6` → **`28.4 MiB`** (`-1.2 MiB`) |
| **B3** (`1,000` running totals) | `220.28 ms` | **`112.69 ms`** | **`1.95×`** (`-48.8%`) | `67.77 ms` | `0.30x` → **`0.60x`** `[0.57..0.68]` | `178.8K` → **`96.1K`** (**`-46.3%`**) | `62.3K` → **`50.0K`** (**`-19.7%`**) | `22.7` → `23.3 MiB` (`+0.6 MiB`) |

#### `blood bench pkg/calc_engine` Microbenchmark Deltas (`pre_d3` → `post_d3`, `--compare pre_d3` & `--compare chunk4`: `0` `BENCH_REGRESSION` alerts)

| Benchmark | `pre_d3` Median | `post_d3` Median | Speedup | Allocs/iter (`pre → post`) | Buf-Copies/iter (`pre → post`) | Heap Bytes/iter (`pre → post`) |
|---|---:|---:|---:|---:|---:|---:|
| `bench_b1_static_10k_leaf_edit` | `1,098 µs` | **`338 µs`** | **`3.24×`** | `10,944` → **`195`** (`-98.2%`) | `10,733` → **`34`** (`-99.7%`) | `2.94 MB` → **`1.08 MB`** (`-63.4%`) |
| `bench_b1_static_10k_root_edit` | `138.84 ms` | **`53.42 ms`** | **`2.60×`** | `379,205` → **`2,451`** (**`-99.35%`**) | `180,664` → **`2`** (**`-99.999%`**) | `118.17 MB` → **`21.36 MB`** (`-81.9%`) |
| `bench_b2_indirect_500_warm` | `7.00 ms` | **`5.80 ms`** | **`1.21×`** | `35,852` → **`26,628`** (`-25.7%`) | `19,681` → **`13,500`** (`-31.4%`) | `8.02 MB` → **`5.76 MB`** (`-28.2%`) |
| `bench_b3_running_total_1000_a1` | `99.66 ms` | **`52.37 ms`** | **`1.90×`** | `67,316` → **`25,988`** (`-61.4%`) | `17,150` → **`11,002`** (`-35.8%`) | `419.59 MB` → **`6.33 MB`** (**`-98.49%`**, `66.3×` less) |
| `bench_b3_running_total_1000_a1000` | `308 µs` | **`127 µs`** | **`2.42×`** | `1,391` → **`177`** (`-87.3%`) | `1,166` → **`13`** (`-98.9%`) | `1.15 MB` → **`122.9 KB`** (`-89.3%`) |

- **`@budget(max_heap_allocs: 0)` Probes (`6/6 PASS`):** Doubled steady-state zero-allocation probes from `3/3` to **`6/6 PASS`** (`BLOOD_NO_VERDICT_CACHE=1 blood test pkg/calc_engine -k "budget:" --release`), statically enforcing `0` heap allocations on `over_ordinary_numbers_eval`, `ModelRoot.apply_in_place` existing numeric cell updates, and `NodeMeta.SoA` scans via `state.meta.get_view(i)`.
- **`blood lint` Hygiene (`165 → 8` Advice, `95.2%` Reduction):** Resolved **100% of actionable advice** across all 9 packages (`0` errors, `0` warnings): `needless_clone` (`103 → 0`), `unused_needs` (`27 → 0`), `unmarked_copy` (`10 → 0`), `large_copy_struct` (`7 → 0`), `unused_fails` (`2 → 0`), `while_push_grow` (`1 → 0`), `lex_make_constructor` (`1 → 0`), and `bool_param_flag` (`12 → 6`). Only `8` Rust-mirrored public API items remain (`6` `bool_param_flag`, `1` `swappable_str_params`, `1` `lex_of_prefix`).
- **New Bench Tooling Note (`T8` — `blood bench --compare` `ips` Auto-Scaling vs. `CHECKSUM_MISMATCH`):** When a benchmark accelerates `2–3×` and `blood bench` auto-doubles `ips` (`8 → 16` on `leaf_edit`, `16 → 32 → 64` on `a1000`), benchmarks that accumulate `acc` over `b.step()` emit `CHECKSUM_MISMATCH` against the slower baseline despite identical per-step results (confirmed `ck=verified` in `blood profile --against`). Pinning `ips` to the baseline's `ips` during `--compare` (or hashing a single step) would eliminate false checksum warnings on major speedups.

### 5.3 Independent Victory Audit (`04b485a`), Final Blood-vs-Rust LOC & Campaign 2–5 Toolchain Priorities

After Deliverable 3 landed on `origin/main` (`04b485ad813b8d5ded1184d2ce93c4e0b66cc523`), a zero-shared-context **Independent Victory Auditor** re-verified the entire Campaign 1 + Post-Chunk-5 stack from scratch and returned **`VERDICT: VICTORY CONFIRMED`**:

- **Independent Gate & Integrity Verification (`PASS`):**
  - `BLOOD_NO_VERDICT_CACHE=1 ./tools/parity-gate --milestone chunk5`: **`23 / 23 PASS`** (`751.53s`, `exit 0`), **`818 / 818` tests** (`813` native `--release` + `5` `--engine vm`, `0` failed, `0` skipped), `0` diffs across all 5 Excel/Rust oracle corpora (`252/252` x87, `252/252` x87-hw, `224/224` arm-batch, `558/558` intel AMD, `558/558` intel silicon, `41,030` witnesses, `87,819` func captures, `323` fml captures, `1,719` engine captures, `1,000/1,000` DAG fuzz / `24,154` probes `serial == parallel == Rust`), `20/20` planted faults caught, `51/51 dna_* + 5/5 dnacalc_rt_*` (`0` leaked symbols on `.so` and `.a`), `10/10` C11 tests incl. verbatim `mortgage.c`/`explain.c`/`loan_in_memory.c`/`unload.c`.
  - `--self-test` **`12 / 12 PASS`** (`76.33s`), clean-env `parity-stop-hook.sh` `EXIT=0`, `blood check` PASS, `blood lint` `0` errors / `0` warnings / `8` API-constrained advice, `@budget(max_heap_allocs: 0)` **`6 / 6 PASS`**, and novel-input C11 `.so`/`.a` & `eval-fml` probes matching Rust `487f6c21` bit-for-bit (`DNACALC_DIRTY=0`).
  - Independent `6× ABBA` idle-VM `blood profile --against` (`ck=verified`, `load 0.23–0.29/4`): **B1 `229.90 ms`** (`0.41x` Rust, `423.1K` allocs), **B2 `57.56 ms`** (`0.47x` Rust, `180.3K` allocs), **B3 `113.31 ms`** (`0.60x` Rust, `96.1K` allocs).

#### Final BloodCell (`04b485a`) vs. Rust `DnaCalc` (`487f6c21`) LOC Comparison

Across the 8 core calculation packages (excluding JSON/TSV fixture data), BloodCell finished **`~11.5%` smaller in production code** (`209,381` vs. `~236,554` LOC) and **`~20%` smaller overall** (`264,045` vs. `~329,721` LOC, noting Rust `src/` includes inline `#[cfg(test)]` modules while Blood isolates tests into `*_tests.blood`):

| Subsystem | BloodCell Packages | Blood Prod | Blood Tests | Blood Total | Rust Equivalent Crates | Rust `src/` | Rust `tests/` | Rust Total |
|---|---|---:|---:|---:|---|---:|---:|---:|
| **Values** | `calc_value` | 2,967 | 1,565 | **4,532** | `calc-value` | 3,948 | 0 | **3,948** |
| **Functions + x87/Soft87** | `calc_func` + `calc_soft87` + `calc_x87_hw` *(+712 C)* | 111,041 | 6,576 | **118,329** | `calc-func` *(incl. soft87/x87)* | 143,769 | 66,276 | **210,045** |
| **Syntax + Formula Eval** | `calc_syntax` + `calc_fml` | 39,322 | 18,661 | **57,983** | `calc-syntax` + `calc-fml` | 37,095 | 13,904 | **50,999** |
| **Incremental Engine** | `calc_engine` | 45,992 | 20,954 | **66,946** | `calc-engine` | 43,584 | 12,371 | **55,955** |
| **Layered C ABI + CLI** | `calc_ffi` *(+2,455 C/H)* | 10,059 | 3,741 | **16,255** | `calc-ffi-{functions,formulas}` + `calc-hosting-ffi` + `calc-formula-kernel` + FFI subset of `calc-formula-host` | ~8,158 | ~308+ | **~8,466** |
| **Total Core Packages** | **8 packages** | **209,381** | **51,497** | **264,045** | **Campaign 1 crates** | **~236,554** | **~92,859+** | **~329,721** |
| *(Differential Harness)* | `tools/parity_driver` | *22,914* | — | ***283,792 Blood repo-wide*** | `tools/parity-driver-rust` *(BloodCell harness)* | *7,705* | — | — |

- **`calc_func`** was `~23%` leaner in production Blood even with pure-Blood PCRE2 + UCD 16.0.0 + XML/XPath 1.0, helped by flat package namespaces and shared external witness/capture oracles.
- **`calc_fml` & `calc_engine`** were `+6%` to `+20%` larger in Blood primarily due to Blood-side formal verification (`pkg/verify` 833-state `conform` model, `verify.breaks` mutants, `@budget` harnesses, `Tasks.Deterministic` VM tests) plus `L3`/`L5` boilerplate (`Shared<Mutex<Option<T>>>` move-out guards and manual `SlotMap`+`SoA` lockstep).

#### Additional Final-Audit Tooling Findings (`T9`–`T10`) & Campaign 2–5 Priorities

- **`T9` — No Compile-Time Build/Env Metadata Injection (`option_env!` / `build.rs` equivalent):** Flagged during the Victory Audit: `pkg/calc_ffi/branding.blood:17` had to retain a static `BUILD_COMMIT` string because Blood `0.0.25` has no compile-time `@env("...")` or build-metadata constant injection for `--version`/`--about` stamps. *(Recommendation **`P2-4`**: add opt-in compile-time build metadata / `@env` constants declared in `package.blood`.)*
- **`T10` — Runtime `fmod@GLIBC_2.38` Import in `libdnacalc.so`:** Dynamic symbol inspection (`nm -D -u target/blood/libdnacalc.so`) shows `0` transcendental `libm` imports, with only `fmod@GLIBC_2.38` pulled in by Blood's standard runtime (despite `0` `fmod` calls in BloodCell production sources). Documented so hermetic numeric library authors can distinguish runtime symbols from user imports.
- **Highest-Leverage Blood Toolchain Priorities for Campaigns 2–5 (`calc_doc` → `calc_host` → Skin/Apps → VBA/Forms/Add-ins):**
  1. **Compile-Time & Full-Suite Scaling (`P2-1`, `P2-2`):** At `284k` Blood LOC, an uncached `--milestone chunk5` run takes **`~12.5 min`**, dominated by LLVM `--release` codegen/linking and two-pass native+VM testing. Campaign 2 (`calc_doc`, `~172k` Rust LOC) and Campaign 3 (`calc_host`, `~300k` Rust LOC) will roughly triple workspace LOC — faster incremental LLVM caching, parallel-safe `.blood-cache` locking, and single-command `blood test --with-vm` will be the single biggest productivity multiplier.
  2. **First-Party `pkg/zip` & `pkg/xml` Security Bounds for Campaign 2 (`calc_doc`):** OOXML `.xlsx`/`.xlsm` ingestion requires output-bounded DEFLATE decompression (zip-bomb defense) and DTD-rejecting streaming XML parsing; first-class support in Blood's `pkg/zip` and `pkg/xml` avoids custom C shims.
  3. **Temporary Rust Static-Archive Bridges for `CalcVBA` / `CalcForms` (`F7`, `F10`):** Our Campaigns 2–5 plan isolates upstream Rust `CalcVBA` (`calcvba-ovba`, `calcvba-office`) and `CalcForms` (`calcforms-designer`, `calcforms-formfile`) behind narrow Blood `service`/`layer` C-ABI boundaries until Campaign 5 swaps them for native Blood implementations. Supporting optional static-archive linking (or `cdylib`-only external `libs`/`ld_flags`) without breaking dual `cdylib`+`staticlib` packages will make incremental hybrid migrations much cleaner.

---

## Appendix — Independent Verification & Scope Caveats

### Verification Commands (Reproducible From `/home/antigravity/DnaCalc/BloodCell`)

```bash
export PATH="/home/antigravity/.blood/bin:$PATH"
export BLOOD_NO_VERDICT_CACHE=1

# 1. Toolchain & repository baseline
blood --version          # blood 0.0.25 (store vintage #e480e909)
rustc --version          # rustc 1.100.0 (0ef1bc386 2026-11-09)
git -C "${DNACALC_ROOT:-../DnaCalc}" rev-parse HEAD  # 487f6c21b10b0bd94f058cc0533047cc2b9bef87

# 2. Exact post-D3 lint breakdown (0 errors, 0 warnings, 8 API-constrained advice)
blood lint 2>&1 | grep -oE '(error|warning|advice) lint\[[^]]+\]' | sort | uniq -c | sort -rn

# 3. Verify 6/6 @budget(max_heap_allocs: 0) probes & blood bench comparison
blood test pkg/calc_engine -k "budget:" --release --timeout 240
blood bench pkg/calc_engine --compare pre_d3

# 4. Idle-VM head-to-head profile (ck=verified, no --no-checksum)
for w in b1 b2 b3; do
  blood profile --bin target/blood/parity_driver \
    --against "target/rust-oracle/release/parity-driver-rust bench-engine --workload $w" \
    --runs 6 --warmup 1 -- bench-engine --workload "$w"
done

# 5. Inspect --emit-header findings (F4/F5) & full uncached parity gate
rg -n 'calc_ffi_DnaValue|blood_cfn_t|dna_from_utf8|dna_define' target/blood/dnacalc_blood.h
./tools/parity-gate --milestone chunk5
```

### Scope Caveats

1. **Host Architecture:** All live executions ran on `x86_64` Linux (Ubuntu 24.04, `Intel Xeon Platinum 8581C`, KVM without PMU hardware counters). Windows (`_WIN32` `SwitchToThread()`, `--emit cdylib`) and `aarch64` (`calc_soft87`, Apple Silicon `DNA_PROCESSOR_INTEL` default, non-x86 `fpu_guard.c` no-op) portability constraints (`L7`, `F7`, `F9`, `F10`) were verified via compiler target rules (`targets.blood:336-354`) and source inspection rather than native execution on those hosts.
2. **Document History:** Sections 1–4 preserve the verified Campaign 1 baseline synced to Rust `DnaCalc` @ `77ec2d12ff` intact. Section 5 records the completed post-Campaign-1 Deliverables 2 & 2b (`+936`-commit resync to `487f6c21`) and Deliverable 3 optimization & hygiene pass (detailed verbatim in [`docs/benchmarks/post-campaign1-opt-profile.md`](benchmarks/post-campaign1-opt-profile.md)).
