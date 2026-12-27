# Baseline Review (`2026-12-25`) & Mac PRs `#1`–`#5` Requirements Checklist

Authority: `DnaCalc/docs/reviews/2026-12-25-baseline-review/pass4-executive-synthesis.md`
and merged Mac PRs `#1`–`#5` in `DnaCalc/DnaCalc` (`250d7156`). All items begin
**OPEN (`[ ]`)** until verified by live tests in BloodCell.

## Campaign 1 (Core Stack)

- [ ] **PR-4A (x87 hw):** `fnclex` before `fldcw` restoring caller CW; `fptan` C2=1 (`|x| >= 2^63`) guard.
- [ ] **PR-4A (engine convergence):** Reject `NaN`/`Inf`/errors in iterative convergence checks.
- [ ] **PR-4A (syntax):** Enforce `MAX_FUNCTION_NESTING = 64` including chained `InvokeExpr`.
- [ ] **PR-4A (`FILTERXML`):** Non-ASCII quote / XXE hardening.
- [ ] **C-18 (`=A:XFD` OOM):** Check `GENERATED_CELL_LIMIT` before spill/area materialization; clip whole-row/col refs sparsely.
- [ ] **C-19 (`DataTable`/`ArrayFormula` OOM):** Bound data-table recursion depth and `u64` cell counts pre-allocation.
- [ ] **C-20 (`MAP`/`REDUCE`/`SCAN`/`PIVOTBY`):** Compute all grid cell counts in `u64` (no `usize` wrap on `wasm32`).
- [ ] **C-08 / C-09 / C-10 (C ABI):** Exact `#[repr(C)]` `dna_table` layout, `checked_mul` on `rows*cols`, NULL pointer guards, `owner_thread` check, zero unwind across FFI.
- [ ] **Mac PR #1 (`70a61a8d`):** `tan.rs` exact bits; `dyld` and `/tmp`→`/private/tmp` canonical path normalization.
- [ ] **Mac PR #4 (`5dca69e1`):** Fuzzer repeated-question uniqueness within 1 ms.
- [ ] **Cross-platform portability (Linux/macOS/Windows):** Zero hard-coded Linux home paths for `DnaCalc`/fixtures (env/CLI configurable); hardware x87 tests gated to `x86_64` while `calc_soft87` runs cleanly on Apple Silicon (`aarch64`).

## Campaign 2 (Docs, Host, VBA, Forms, Add-ins, UI)

- [ ] **C-01 / C-02:** Uniform `MacroSecurity` + MOTW across all macro extensions (incl. `.xlam`).
- [ ] **C-03 / C-13 / C-14:** Surrogate RPC allowlist, XLL `InPlace` refusal, bounded `post_macro12`/RTD queues.
- [ ] **C-04 / C-05 / C-06 / C-07:** URL allowlist, bounded server threads, `0o700` debug dir + CSPRNG token + constant-time compare, FSO symlink/relative path sandbox.
- [ ] **C-11 / C-12 / C-15 / C-16 / C-17:** Safe COM/Form handles; sandboxed QuickJS-NG (`JS_SetMemoryLimit`, `JS_SetMaxStackSize`, monotonic interrupt handler).
- [ ] **C-21..C-35 / PR-4B / PR-5A:** Pure-Blood VBA VM3 cooperative parking (no fibers), owned W^X JIT arena (`munmap`), **both `x86_64` and `aarch64` (Apple Silicon) JIT backends** with VBA error semantics (div-by-zero raises error 11, never `0`; integer overflow raises error 6, never silent wrap), lock-free COM dispatch, `calc_doc` `spinCount <= 1_000_000` / ZIP64 / `<xdr:row>` bounds / CFB FAT cycle check, `FormScene` cycle/depth cap.
- [ ] **Mac PR #2, #3, #5:** `Cmd`/`Option` skin shortcuts, File menu, multi-window offset, `Info.plist` + `.dmg` packaging, POSIX scripts.
