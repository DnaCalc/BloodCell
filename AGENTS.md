# Working on BloodCell (DNA Calc — BloodCell Edition)

**DNA Calc — BloodCell Edition** is a clean-sheet, MIT-licensed, long-term
parallel implementation of **DNA Calc** written in **Blood (`v0.0.27`)**,
maintained alongside the Rust `DnaCalc` codebase.
All user-facing UI, CLI (`--version`/`--about`), splash, About, and installer
surfaces must follow [`docs/specs/EDITION_BRANDING.md`](docs/specs/EDITION_BRANDING.md)
(one-word `BloodCell Edition`, Strand palette with Amber `#FFB301` highlight/bleed,
never red).
All development, verification, caching/locking, and Rust-sync workflows must
follow [`docs/PROCESS.md`](docs/PROCESS.md) and [`docs/ROADMAP.md`](docs/ROADMAP.md).

## 1. Truth Hierarchy & Ongoing Rust Synchronization (Non-Negotiable)

1. **Excel for Windows is the ultimate ground truth** — exact IEEE-754
   `f64::to_bits()` 0-ULP equality, `-0.0` preservation, error codes and
   precedence, coercions, dynamic-array spill geometry, and recalculation /
   volatility / cycle semantics.
2. **Compiled Rust `DnaCalc` (`$DNACALC_ROOT`, defaulting to `../DnaCalc`) is
   our live code-transparent stand-in oracle** alongside the shared Excel
   ground-truth datasets on disk:
   - `crates/calc-func/src/ported/excel_numeric/x87_excel_ground_truth.tsv` (252 rows)
   - `tools/arm-batch/questions.tsv` (224 rows)
   - `tools/intel-batch/questions.tsv` (558 rows; AMD & Intel modes)
   - `crates/calc-func/tests/witnesses/*.json` (**41,030 bit-exact rows** across 288 functions)
   - `crates/calc-func/tests/captures/` (**87,819 captured formulas**; 14,553 across 25 catalogue sections)
   - `crates/calc-fml/tests/captures/` (**323**), `calc-engine/tests/captures/` (**1,719**), `calc-host/tests/captures/` (**378**)
3. **Built for long-term parallel maintenance (not a one-time port):**
   - Track the synced Rust `DnaCalc` commit SHA and per-package status in
     [`docs/RUST_SYNC.md`](docs/RUST_SYNC.md) so future syncs diff cleanly via
     `git log <synced-sha>..HEAD`.
   - Keep BloodCell package boundaries aligned with Rust `DnaCalc` crates and
     maintain a short `docs/design/<pkg>-map.md` per package mapping Rust
     modules/tests to BloodCell equivalents.
   - Read witnesses, captures, and `function-sweep.tsv` directly from
     `$DNACALC_ROOT` (never vendor stale copies).
4. **Conflict rule:** Where Excel captures and Rust agree, BloodCell MUST match
   both bit-for-bit (`0 ULP`). If an Excel capture proves Rust itself has a bug,
   BloodCell matches **Excel** and records a minimal reproducer in
   `docs/deviations/EXCEL_VS_RUST.md` so it can be fixed upstream in Rust too.
   Never diverge silently.

## 2. Honesty & Anti-Facade Rules

- **Pass** = matched oracle bit-for-bit (`0 ULP`). **Fail** = mismatched +
  refused + missing, counted over ALL cases (never over "attempted" cases only).
- **Zero facades / zero shortcuts:** Never ship textbook IEEE-754 approximations
  where Excel/Rust has a float80/cancellation kernel. Never weaken assertions,
  add ULP tolerances, hardcode witness outputs, or skip a chunk gate.
- **No cached verdicts on gates:** Always run verification gates with
  `BLOOD_NO_VERDICT_CACHE=1`.
- **Stage gating:** Do not move to Chunk N+1 while Chunk N has ANY failing
  parity case unless explicitly approved by the owner with a logged deviation.
- **Repo boundary:** Never modify `$DNACALC_ROOT` from BloodCell sessions.

## 3. Mandatory Pre-Code Complication Audit

Before writing Blood code for any subsystem, write `docs/design/<pkg>-audit.md`
(and `docs/design/<pkg>-map.md`) classifying every non-trivial mechanism in the
current Rust crate into:

1. **Bucket 1 — Essential Excel Invariant:** Must be preserved 100% intact (e.g.,
   x87 rounding chains, `FPREM1`, `Attempt::Waits` cold `INDIRECT` ordering,
   `no_longer_read` static+dynamic overlap pruning, spill rewave, dynamic cycle
   hold).
2. **Bucket 2 — Real Invariant, Upgradeable in Blood:** Preserve the exact
   observable invariant, replacing Rust's mechanism with a cleaner, faster
   Blood-native design.
3. **Bucket 3 — Accidental Rust / Borrow-Checker Ceremony:** Rust-specific
   plumbing or historical adapter glue — simplify only with proof that no Excel
   corner case depends on it, and record the mapping in `<pkg>-map.md` so future
   Rust commits remain straightforward to translate.

## 4. Idiomatic Blood `v0.0.27` Architecture & Verification

Read Blood's own `skills/blood/SKILL.md`, `docs/guide/{effects,testing,perf}.md`,
[`docs/BLOOD_TOOLCHAIN_NOTES.md`](docs/BLOOD_TOOLCHAIN_NOTES.md), and
[`docs/PROCESS.md`](docs/PROCESS.md) before coding.

- **Compile-time Services & Effects (`service`, `layer`, `needs`, `provide`, `fails`):**
  - Model cell storage, runtime read-footprint interception (`TraceReads` wrapping
    layer), optional `RecalcTrace` (`Null` vs. `Capture`), deterministic
    `Clock`/`Random`, and isolated external Rust bridges (`OvbaBridge`,
    `VbaOfficeBridge`, `FormsBridge`) as services — zero vtable overhead, no
    `RefCell`/trait plumbing.
  - Use typed `fails { EvalWait }` to park cold `INDIRECT`/`OFFSET` evaluations
    cleanly across arbitrary call depth without wrapping all functions in custom
    result enums.
- **Memory & Data-Oriented Layout:**
  - Use `provide { std.mem.Arena }` for per-cell/per-wave evaluation scratch.
  - Use `std.SlotMap`, `@derive(std.SoA)`, `std.Worklist`, and leveled spatial
    block indices for `calc_engine`. Zero `unsafe` in `.blood` (keep C/FFI shims
    minimal and isolated to hardware x87 or external Rust bridges via `Ffi.archives`).
- **Cross-Platform Portability (Linux / macOS / Windows):**
  - Resolve `$DNACALC_ROOT` and fixture paths via env/CLI (never hard-code Linux
    home paths).
  - Gate hardware x87 execution/tests (`calc_x87_hw`) to `x86_64`; `aarch64`
    (Apple Silicon / ARM64) runs on `calc_soft87`.
- **Blood-Native Verification (`pkg/verify` + `std.Tape`):**
  - Use `verify.compare` and `(seed: u64, mut t: std.Tape)` (`blood test --fuzz --replay`)
    to shrink differential Rust-vs-BloodCell mismatches to minimal repros.
  - Use **`pkg/verify` finite-state model checking (`Model<S, A>`, `conform`)**
    to exhaustively prove `calc_engine`'s incremental dynamic graph matches a
    naive fixpoint oracle over all reachable edit/recalc/cycle/spill/`INDIRECT`
    sequences, plus **`verify.breaks`** mutation tests proving the model catches
    graph bugs.
  - Verify parallel wave recalc under `provide { std.tasks.Tasks.Deterministic }`
    before running on `PoolTasks`.
- **Performance (ONLY after 100% parity is green):**
  - Enforce `@budget(max_heap_allocs: 0)` on steady-state hot-path test wrappers.
  - Run `blood profile --against "<rust-cmd>"` (interleaved, stdout-checksummed)
    and `blood bench --save` so speedups are proven on bit-exact workloads.

## 5. Chunked Execution, Bounded Verification & Clean Checkpointing

- Work in well-bounded milestone chunks with clean commits and pushed
  checkpoints at every passing exit gate, following the bounded verification,
  fast inner-loop vs. strict gate loop, and campaign sync rhythm defined in
  [`docs/PROCESS.md`](docs/PROCESS.md).
- Report verbatim `./tools/parity-gate` totals at every checkpoint. Never rush
  or cut corners to beat a clock.
