# Excel vs. Rust `DnaCalc` Deviations Log

Per [`AGENTS.md`](../../AGENTS.md) §1 Rule 4 (*Conflict rule*): where Excel captures and Rust `DnaCalc` agree, BloodCell matches both bit-for-bit (`0 ULP`). Where Excel ground truth proves an upstream bug in Rust `DnaCalc`, BloodCell matches **Excel** and records a minimal reproducer here so it can be fixed upstream in Rust as well.

---

## 1. `calc-fml`: `convert_notation` (`R1C1 -> A1`) fails to convert R1C1 trim-ranges with relative offsets

- **Discovered:** 2026-12-27 (Chunk 3 `calc_fml`, `calc_fml.vdiff_a1_r1c1_roundtrip` via `pkg/verify` `verify.compare` automatic shrink in 102 replays, replay token `bt1_23_vdiff_a1_r1c1_roundtrip_12195008740892188865_0_1_0_2_0_1_z10`).
- **Synced Rust SHA:** `a9b172f498785559a47d425cad347145cf8f7a57` *(originally discovered at `77ec2d12`; re-verified LIVE & unfixed at `a9b172f4`)*
- **Upstream Rust Location:** `crates/calc-fml/src/reference/transform.rs:1735-1742` *(shifted from `1508-1515` at `77ec2d12`)*
- **BloodCell Location:** `pkg/calc_fml/ref_transform.blood:3424-3445` & `L3508` (`split_range_ends` at `L842`)

### Minimal Reproducer

- **Anchor cell:** `B1` (`row = 1, col = 2`)
- **Input formula (A1):** `ROWS($A1.:A1)`
- **Step 1 (`A1 -> R1C1`):**
  `convert_notation("ROWS($A1.:A1)", B1, ReferenceNotation::A1, ReferenceNotation::R1C1, &catalog)`
  -> `Some("ROWS(RC1.:RC[-1])")` (matches Excel)
- **Step 2 (`R1C1 -> A1`):**
  `convert_notation("ROWS(RC1.:RC[-1])", B1, ReferenceNotation::R1C1, ReferenceNotation::A1, &catalog)`
  - **Excel / BloodCell:** `Some("ROWS($A1.:A1)")` (exact round-trip, preserving trim operator `.:` / `:.` / `.:.`)
  - **Upstream Rust `DnaCalc`:** `Some("ROWS(RC1.:RC[-1])")` (left unconverted as R1C1)

### Root Cause in Upstream Rust

In `crates/calc-fml/src/reference/transform.rs:1735-1742`:

```rust
if super::structured::is_selector(selector)
    && !(from == ReferenceNotation::R1C1
        && selector
            .split(':')
            .all(|end| notation::r1c1(end.trim()).is_some()))
{
    continue;
}
```

Because `RC1.:RC[-1]` contains brackets `[-1]`, `super::structured::is_selector("RC1.:RC[-1]")` returns `true`. Splitting `selector` with `.split(':')` instead of `split_range(selector)` leaves the trim dot attached to the endpoint (`"RC1."` for `.:` / `.:.`, or `".RC[-1]"` for `:.` / `.:.`). `notation::r1c1("RC1.")` then returns `None`, causing the site to be skipped instead of converted back to A1 (even though lines 1520, 1545, and 1555 immediately below already use `split_range(selector)` and `range_operator(selector)` to preserve trim operators).

### Upstream Rust Fix

Replace `selector.split(':')` on line 1511 with `split_range(selector).into_iter()` (and strip any second-end sheet qualifier via `split_qualifier(end.trim()).1` when checking `notation::r1c1`).

---

## 2. `calc-engine`: `keep()` leaks suspended `EvalContinuation` in `work.local.activation` / `work.suspended` across spill rewaves (`next_wave`)

- **Discovered:** 2026-12-28 (Chunk 4 `calc_engine`, `challenger_chunk4_diff_fuzz` adversarial chaos scenario `adv_f12_chs_0083`).
- **Synced Rust SHA:** `a9b172f498785559a47d425cad347145cf8f7a57` *(originally discovered at `77ec2d12`; re-verified LIVE & unfixed at `a9b172f4`)*
- **Upstream Rust Location:** `crates/calc-engine/src/recalc.rs:7950-8024` (`keep()`) & `crates/calc-engine/src/recalc.rs:7846-7937` (`next_wave()`) *(shifted from `7348` & `7245` at `77ec2d12`)*
- **BloodCell Location:** `pkg/calc_engine/recalc.blood` (`keep_circular()` & `next_wave()`)

### Minimal Reproducer A (3 cells, `adv_f12_chs_0083`, `iteration = false`)

- `B1` (`R1C2`, `Dynamic`): `=IF(ISBLANK(C2),-0.0,IF(ISERROR(C2),0,ATAN2(-1,N(C2))))`
- `C1` (`R1C3`, `Dynamic`): `=_xlfn.SEQUENCE(2,1,1,1)` *(spills `C1:C2 = {1; 2}`)*
- `D3` (`R3C4`, `Legacy`): `=IF(N(B1)>0,B3,D3)`
- **Excel / BloodCell:** `B1 = ATAN2(-1, 2) = 2.0344439357957027` (`4000468a8ace4df6`), `D3 = 0.0` (`0000000000000000`, blank `B3` coerced to `0.0`; no circular reference once `C1` spills `C2 = 2`).
- **Upstream Rust `DnaCalc` (1st recalc):** `B1 = 2.0344439357957027`, **`D3 = ""`** (`{"t":"s","v":""}`).
- **Upstream Rust `DnaCalc` (2nd recalc, fresh `RecalcWork`):** `B1 = 2.0344439357957027`, **`D3 = 0.0`** (or `99.0` with `=IF(N(B1)>0,99,D3)`). Moving `SEQUENCE` from `C1` to `A1` (so `A1` spills before `B1` in Wave 0 without needing Wave 1) also yields `D3 = 0.0` in Rust.

### Minimal Reproducer B (4 cells, direct `ISBLANK` smoking gun, `iteration = false`)

- `B1` (`R1C2`, `Dynamic`): `=IF(ISBLANK(E6),-1,10)`
- `D3` (`R3C4`, `Legacy`): `=IF(B1>0,99,1000+E3)`
- `E3` (`R3C5`, `Legacy`): `=IF(ISBLANK(E6),D3,50)`
- `E5` (`R5C5`, `Dynamic`): `=_xlfn.SEQUENCE(2,1,1,1)` *(spills `E5:E6 = {1; 2}` after `B1`, `D3`, `E3` in Wave 0)*
- **Excel / BloodCell:** `B1 = 10.0`, `D3 = 99.0`, `E3 = 50.0` (since `E6 = 2`, `ISBLANK(E6)` is `FALSE`, so `E3` directly evaluates to `50.0` with no cycle).
- **Upstream Rust `DnaCalc` (1st recalc):** `B1 = 10.0`, **`D3 = ""`**, **`E3 = ""`** (even though `E3` directly tests `ISBLANK(E6)` and `E6 = 2`!).

### Root Cause in Upstream Rust

In `crates/calc-engine/src/recalc.rs:7348`, `keep(state, inputs, work, node)` stages the circular hold value (`""` / `file_cached`) **without** clearing `work.suspended.remove(&node)` or `work.local.activation` (unlike `exclude_range_target` at `L2906-2907` and concurrent callback wait at `L2742`, which both clear `work.local` / `work.suspended`).

On Reproducer A:
1. **Wave 0:** `B1` evaluates before `C1` spills (`B1 = -0.0`). `C1` spills `C1:C2` and queues `B1` in `work.rewave`. `D3` evaluates `=IF(N(B1)>0,B3,D3)`, enters the false branch `D3`, suspends `EvalContinuation` at `D3` (`work.local.activation = Some(activation)` at `L9582`), waits on self, and `keep(D3)` stages `""` — **leaving `D3`'s suspended Wave-0 `EvalContinuation` leaked in `work.local.activation`**.
2. **Wave 1 (`next_wave`, `roots = {B1}`, `order = [B1, D3]`):** `process(B1)` (`L2555-2565`) sees `work.local.activation.is_some() && current_node == Some(D3) != Some(B1)` and stashes `D3`'s stale Wave-0 activation into `work.suspended[D3]`. `B1` updates to `+2.0344`. Then `process(D3)` (`L2566-2568`) restores `work.suspended.remove(&D3)` and **resumes `D3`'s stale Wave-0 bytecode PC already inside the false branch `D3`**, completely skipping `IF(N(B1)>0, ...)` and re-triggering `keep(D3)` (`""`)!

On Reproducer B, both `D3` and `E3` leak their Wave-0 suspended continuations (parked inside `1000+E3` and `D3` respectively), so in Wave 1 `E3` resumes past `IF(ISBLANK(E6), ...)` and loops on `D3` instead of returning `50.0`.

### Upstream Rust Fix

1. In `keep()` (`crates/calc-engine/src/recalc.rs:7348`), discard any suspended activation for `node`:
   ```rust
   work.suspended.remove(&node);
   if work.local.current_node.get() == Some(node) {
       work.local.activation = None;
       work.local.placement = None;
   }
   ```
2. In `next_wave()` (`crates/calc-engine/src/recalc.rs:7300`), when re-scheduling `node` in `order`, remove `node` from `work.kept` (so a previously kept formula that resolves cleanly in a later spill wave is no longer treated as kept by downstream readers) and drop any stale `work.suspended.remove(&node)` / matching `work.local` continuation.

- **Additional manifestations (2026-12-29, Chunk 4 Iterations 7 & 9):**
  - Volatile spill sizing rewaves (`s9d_0295_min`, 1-cell `q4_c5_self_loop`: `=IF(RAND()>0.5,_xlfn.SEQUENCE(2,1),C5)`, and 1-step `iter8_bug2c` at `Sheet1!A3`, `random_seed = 6, tick = 1`: `=IF(RAND()>0.5,_xlfn.SEQUENCE(1,2),A3)`, where exact `RandomStream` draws `pass=0: 0.8460 > 0.5`, `pass=1: 0.4476 <= 0.5`, `pass=2: 0.9346 > 0.5`, `pass=3: 0.9411 > 0.5` prove Excel / BloodCell `{1.0, 2.0}` while Rust returns stale `""` on `s0` and flips to `{1.0, 2.0}` on `s1`).
  - Minimal 2-cell zero-`RAND()` reproducer `killer_2cell_stale_activation_norand` (`A1 = =IF(ISBLANK(B2),A1,10)`, `B1 = =_xlfn.SEQUENCE(2,1)`, where Rust returns stale `A1 = ""` on cold `s0` and flips to Excel-exact `10.0` on zero-edit `s1`, while BloodCell returns `10.0` on `s0`).
  - Certificate-repair ordering artifact `iter8_bug1` (`s10b_0109` / minimal non-volatile 4-cell `sg1_s0_s1_novol`: `A1==COUNTBLANK(A3:B4)`, `A2==IF(ISBLANK(A4),88,A1)`, `A3:B4==IF(ISBLANK(C3),99,A3+1)`, `C3==IF(ISBLANK(B2),1,A2+1)`): Rust only emits `"a blank beside an unmodelled spill producer"` on `C3` because `keep(A3)` leaks `A3`'s Wave-0 continuation past `ISBLANK(C3)` into Wave 1 while `A3` precedes `C3` in `work.order`; moving `C3` before `A3` (`testA`), moving `A3` after `C3` (`testC`), or replacing `C3`'s unreached false branch `A2+1` with `99` (`sg5`) causes unmodified Rust itself to flip to `"dependency or occupancy certificates that did not stabilize within the bounded recalculation"` (`dc-hsa5`), matching BloodCell.

---

## 3. `calc-engine`: `read_occupied` calls `read_spill_anchor` without flushing `BATCH = 256` buffer, leaking `spill_anchor_read` past early short-circuit errors

- **Discovered:** 2026-12-28 (Chunk 4 `calc_engine`, `challenger_chunk4_diff_fuzz_v3` `chaos2_0139`/`chaos2_0231` & `challenger_chunk4_mutation_scale_v3` Finding 3B).
- **Synced Rust SHA:** `a9b172f498785559a47d425cad347145cf8f7a57` *(originally discovered at `77ec2d12`; re-verified LIVE & unfixed at `a9b172f4`)*
- **Upstream Rust Location:** `crates/calc-engine/src/read.rs:2084` (`BATCH`), `2115` (`formula_lookup`), `2124-2127` (`read_spill_anchor`) *(shifted from `1818, 1849, 1858-1868` at `77ec2d12`)*
- **BloodCell Location:** `pkg/calc_engine/read.blood` (`live_read_area_runs` + deferred `pending_spill_anchor` in `live_read_area_prefix` / `live_commit_area_stop`)

### Minimal Reproducer A (2 cells, `no_gap_C3_D3`, `iteration = false`)

- Step 1 (initial load + recalc): `C3` (`R3C3`) = `#N/A`
- Step 2 (manual entry `set` + recalc): `D3` (`R3C4`, `Dynamic`) = `=IFERROR(SUM(A1:E4),-8)`
- **Excel / BloodCell:** `D3 = -8.0` (`c020000000000000`) — `SUM(A1:E4)` short-circuits immediately on `C3 = #N/A` before ever reaching self-anchor `D3`, so `IFERROR` returns `-8.0` with no circular hold.
- **Upstream Rust `DnaCalc`:** `D3 = 0.0` (`0000000000000000`, circular hold) — yet putting a single blank cell between `#N/A` and `D3` (`B3 = #N/A`, `C3` blank) makes Rust return `-8.0`!

### Minimal Reproducer B (2 cells, `chaos2_0231_min`, `iteration = false`)

- Initial load: `C1` (`R1C3`) = `FALSE`
- Step 1 (`set` + recalc): `D1` (`R1C4`, `Dynamic`) = `=IFERROR(GCD(C1:D3),-4)`
- **Excel / BloodCell:** `D1 = -4.0` (`c010000000000000`, `GCD` errors on boolean `C1` before reaching self-anchor `D1`).
- **Upstream Rust `DnaCalc`:** `D1 = 0.0` (`0000000000000000`, circular hold).

### Irrefutable `BATCH = 256` Cliff Proof (`batch_probe_n001..n257`)

With `A1 = #N/A`, `1.0` in all intervening columns `2..N`, and manual entry (`set`) at column `N+1`: `=IFERROR(SUM(A1:<col(N+1)>1), -8)`:
- `n = 1, 2, 31, 32, 63, 64, 65, 127, 128, 129, 255` (`A1=#N/A` + `< 255` ones -> fewer than `BATCH = 256` cells buffered):
  - **Upstream Rust `DnaCalc`:** `0.0` (`0000000000000000`)
  - **BloodCell:** `-8.0` (`c020000000000000`)
- `n = 256` (`A1=#N/A` + `255` ones = `256 == BATCH`, triggering `flush(batch, sink)` before self-anchor `IW1`) & `n = 257`:
  - **Upstream Rust `DnaCalc`:** flips to **`-8.0`** (`c020000000000000`), matching BloodCell (`-8.0`)!

Because an internal `const BATCH: usize = 256` chunk size cannot be part of Excel's semantics, this proves the `0.0` result at `n <= 255` is an upstream Rust batch-buffer lookahead bug rather than intended Excel behavior.

### Root Cause in Upstream Rust

In `crates/calc-engine/src/read.rs:1818, 1858-1868`:

```rust
const BATCH: usize = 256;
// ...
Err(Unread::Waits(node)) if self.read_spill_anchor(node, at) => {
    batch.push(CalcValue::number(0.0));
    ControlFlow::Continue(())
}
Err(unread) => match flush(batch, sink) {
    ControlFlow::Continue(()) => {
        self.unread(at, unread);
        sink(CellRun::Missing(1))
    }
    stop => stop,
},
```

Unlike `Ok(None)` (`L1854`) and `Err(unread)` (`L1862`), which flush `batch` to `sink` before recording side effects, `L1858` invokes `self.read_spill_anchor(node, at)` **inside the match guard before flushing `batch`**. Whenever fewer than `BATCH = 256` contiguous occupied cells separate an earlier short-circuiting error (or boolean/text error in `GCD`/`MINVERSE`/etc.) from the formula's own manually-entered Dynamic anchor, `self.read_spill_anchor(node, at)` mutates `self.spill_anchor_read.set(true)` before `sink` has seen the error in `batch`. `finalize_placement` then observes `spill_anchor_read == true` on the scalar `IFERROR` result and forces a spurious `0.0` circular hold.

### Upstream Rust Fix

Check the pure read-only predicate before flushing `batch`, then flush `batch` BEFORE mutating `self.spill_anchor_read` (1-line structural fix in `crates/calc-engine/src/read.rs:1858`):

```rust
Err(Unread::Waits(node)) if self.can_read_spill_anchor(node, at) => match flush(batch, sink) {
    ControlFlow::Continue(()) => {
        let _ = self.read_spill_anchor(node, at);
        batch.push(CalcValue::number(0.0));
        ControlFlow::Continue(())
    }
    stop => stop,
},
```

### Extension — `read_occupied` `formula_lookup` `iterative_reads` `BATCH = 256` Leak (`crates/calc-engine/src/read.rs:1849`)

- **Discovered:** 2026-12-29 (Chunk 4 Iteration 4, `challenger_chunk4_diff_fuzz_v5` `proof_iter_batch_256`).
- **Upstream Rust Location:** `crates/calc-engine/src/read.rs:2084, 2115` (`WorkbookReader::read_occupied` -> `self.formula_lookup(at)`) *(shifted from `1818, 1849` at `77ec2d12`)*
- **BloodCell Location:** `pkg/calc_engine/read.blood` (`ActiveAreaPrefix` + `live_trim_area_prefix`)

#### Minimal Reproducer (`proof_iter_batch_256`, `iteration = true, max_iterations = 1, max_change = 0.5`)

- `A1` = `#N/A`, columns `2..N` = `1.0`, column `N+1` = cyclic `=<col(N+1)>1`, `B4` = `=B4+C4`, `C4` = `=IFERROR(SUM(A1:<col(N+1)>1),-1)`.
- **`n = 1, 2, 128, 255`** (fewer than `BATCH = 256` contiguous occupied cells before cyclic column `N+1`):
  - **Upstream Rust `DnaCalc`:** `B4 = 0.0` (`0000000000000000`) *(while `C4 = -1.0` in both engines for all `n`)*
  - **Excel / BloodCell:** `B4 = -1.0` (`bff0000000000000`)
- **`n = 256, 257`** (`batch.len() >= BATCH` flushes `A1 = #N/A` to `sink` before `formula_lookup` reaches column `N+1`):
  - **Upstream Rust `DnaCalc`:** `B4` flips to **`-1.0`** (`bff0000000000000`), matching BloodCell!

#### Root Cause & Fix Extension

At `crates/calc-engine/src/read.rs:1849`, `self.formula_lookup(at)` mutates `self.iterative_reads` (causing the reader to join the iterative sweep with initial `0.0` instead of short-circuiting cleanly on `A1 = #N/A`) **before** `batch` (`BATCH = 256`) has been flushed to `sink`. Flushing `batch` prior to side-effecting iterative-read recording (or trimming/deferring `iterative_reads` until `sink` consumes the cell, as BloodCell does in `live_trim_area_prefix`) eliminates the `BATCH = 256` discontinuity.

---

## 4. `calc-engine`: Eager `WorkbookReader::overlays()` Wait & Side-Effect Leak Before Row-Major Scanning

- **Discovered:** 2026-12-29 (Chunk 4 Iteration 4, independently proved by `challenger_chunk4_mutation_scale_v5`, `challenger_chunk4_diff_fuzz_v5`, and `reviewer_chunk4_code_quality_v5`).
- **Synced Rust SHA:** `a9b172f498785559a47d425cad347145cf8f7a57` *(originally discovered at `77ec2d12`; re-verified LIVE & unfixed at `a9b172f4`)*
- **Upstream Rust Location:** `crates/calc-engine/src/read.rs:3033` (`read_area`), `read.rs:2434-2523` (`overlays`, `2515` `self.overlay(at)`) *(shifted from `2711`, `2195, 2237` at `77ec2d12`)*
- **BloodCell Location:** `pkg/calc_engine/read.blood` (read-only `live_overlay_candidates_in`, lazy row-major `emit_gap_runs`, `live_trim_area_prefix`)

### Minimal Reproducers

#### Reproducer 4A — 3-Cell `SUM` Incremental Staleness (`bug4A_SUM_incr` vs. `bug4A_SUM_cold`)

- Cells: `B1` (`R1C2`) = `#DIV/0!`, `A2` (`R2C1`, `Dynamic`) = `=_xlfn.SEQUENCE(1,3)+D1` *(spills `A2:C2`, covering `B2`)*, `D1` (`R1C4`, `Dynamic`) = `=SUM(B1:B5)`.
- Steps:
  1. `s0` (initial recalc): **Rust** & **BloodCell** both give `D1 = #DIV/0!`, `A2 = #DIV/0!`, `B2 = #DIV/0!`.
  2. `s2` (edit `B1 = #NAME?`, recalc):
     - **Excel / BloodCell:** `D1 = #NAME?`, `A2 = #NAME?`, `B2 = #NAME?`.
     - **Upstream Rust (incremental):** frozen stale at **`D1 = #DIV/0!`, `A2 = #DIV/0!`, `B2 = #DIV/0!`**!
  3. `s4` (edit `B1 = #VALUE!`, recalc):
     - **Excel / BloodCell:** `D1 = #VALUE!`, `A2 = #VALUE!`, `B2 = #VALUE!`.
     - **Upstream Rust (incremental):** STILL frozen stale at **`D1 = #DIV/0!`, `A2 = #DIV/0!`, `B2 = #DIV/0!`**!
  4. **Fresh cold recalc (`bug4A_SUM_cold`, `B1 = #VALUE!`):** **Rust itself** returns `D1 = #VALUE!`, `A2 = #VALUE!`, `B2 = #VALUE!`, directly proving incremental Rust violates `Incremental == Cold`.

#### Reproducer 4B — 4-Cell Pure-Numeric `XLOOKUP` (`bug4B_XLOOKUP_incr` vs. `bug4B_XLOOKUP_cold`, zero errors)

- Cells: `B1 = "k"`, `C1 = 10`, `A2` (`Dynamic`) = `=_xlfn.SEQUENCE(1,3)+D1`, `D1` (`Dynamic`) = `=_xlfn.XLOOKUP("k",B1:B5,C1:C5,"nf",0,1)`.
- Steps:
  1. `s0` (`C1 = 10`): **Rust** & **BloodCell** both give `D1 = 10.0`, `A2 = 11.0`, `B2 = 12.0`.
  2. `s2` (`C1 = 99`) & `s4` (`C1 = 250`):
     - **Excel / BloodCell:** `D1 = 99.0` (`A2 = 100.0, B2 = 101.0`), then `D1 = 250.0` (`A2 = 251.0, B2 = 252.0`).
     - **Upstream Rust (incremental):** permanently frozen at **`D1 = 10.0`, `A2 = 11.0`, `B2 = 12.0`**!
  3. **Fresh cold recalc (`bug4B_XLOOKUP_cold`, `C1 = 250`):** **Rust itself** returns `D1 = 250.0`, `A2 = 251.0`, `B2 = 252.0`.

#### Reproducer 4C — 3-Cell Pure-Numeric `MATCH` (`bug4C_MATCH_incr` vs. `bug4C_MATCH_cold`, zero errors)

- Cells: `B2 = "k"`, `A3` (`Dynamic`) = `=_xlfn.SEQUENCE(1,3)+D1`, `D1` (`Dynamic`) = `=MATCH("k",B1:B5,0)`.
- Steps:
  1. `s0`: **Rust** & **BloodCell** both give `D1 = 2.0`, `A3 = 3.0`, `B3 = 4.0`.
  2. `s2` (edit `B1 = "k"`, recalc):
     - **Excel / BloodCell:** `D1 = 1.0`, `A3 = 2.0`, `B3 = 3.0`.
     - **Upstream Rust (incremental):** frozen stale at **`D1 = 2.0`, `A3 = 3.0`, `B3 = 4.0`**!
  3. **Fresh cold recalc (`bug4C_MATCH_cold`, `B1 = "k", B2 = "k"`):** **Rust itself** returns `D1 = 1.0`, `A3 = 2.0`, `B3 = 3.0`. *(Same staleness confirmed on `VLOOKUP("k", B1:C5, 2, FALSE)`.)*

#### Reproducer 4D — Cold Legacy-Array False Cycle Past Early Error (`overlay_after_err_legacy_array`)

- Cells: `B1 = #DIV/0!`, `E1` (`Dynamic`) = `=IFERROR(SUM(B1:B5),-7)`, `A3:C3` (`Legacy` array formula) = `={1,2,3}+E1`.
- **Excel / BloodCell:** `SUM(B1:B5)` short-circuits on `B1 = #DIV/0!` before `B3` -> `E1 = -7.0`, `A3:C3 = {-6.0, -5.0, -4.0}` (no cycle).
- **Upstream Rust:** `overlays(B1:B5)` eagerly calls `self.overlay(B3)` (`read.rs:2237`) -> `NodeStanding::Pending` (`read.rs:2136`) -> `self.wait(B3, A3)` BEFORE `read_occupied` reads `B1 = #DIV/0!`, synthesizing a false circular dependency `E1 <-> A3:C3` (`E1 = ""`, `A3 = NotModeled(dc-y2o)`, `B3 = Empty`, `C3 = Empty`). Replacing the range argument with separate cell arguments (`SUM(B1:B5)` -> `SUM(B1,B2,B3)`) makes Rust match BloodCell bit-for-bit.

### Root Cause in Upstream Rust

1. `WorkbookReader::read_area` (`crates/calc-engine/src/read.rs:2711`) eagerly calls `let overlays = self.overlays(area);` BEFORE `self.read_occupied(...)` (`read.rs:2717`) has scanned cell `0` or emitted any run to `sink`.
2. Inside `WorkbookReader::overlays` (`read.rs:2195-2243`), Rust collects every overlay candidate in `area` — including prior-revision published spills in `view.state.spills.meeting(area)` (`L2195`), CSE `ArrayFormula` children (`L2203`), and `DataTable` cells (`L2207`) — and **eagerly invokes `self.overlay(at)` at `read.rs:2237` for every candidate**.
3. `WorkbookReader::overlay(at)` immediately mutates `WorkbookReader`'s side-effect state:
   - `read.rs:2096, 2117-2120`: pending prior-revision spill producer -> `self.wait(at, node)` (`self.uncomputed = Some((at, node))`)
   - `read.rs:2136`: pending CSE array anchor -> `self.wait(at, node)`
   - `read.rs:2082`: pending `DataTable` cell -> `self.formula_value(at)` -> wait / kept / iterative side effects
   - Also leaks `self.kept_read` / `self.prior_blank_read` / `self.iterative_reads` / `self.external` / `self.denial` from unread suffix cells.
4. When `SUM`, `XLOOKUP`, `MATCH`, `VLOOKUP`, etc. subsequently short-circuit on an earlier cell (`B1`), `self.uncomputed` has already been poisoned by the trailing overlay (`B2` or `B3`), discarding the clean result, turning a non-cyclic downstream spill into a spurious circular dependency (`D1 <-> A2`), and calling `keep(D1)` — **permanently freezing `D1` and `A2` at stale prior-revision values across all subsequent edits**.

### Upstream Rust Fix

Split `WorkbookReader::overlays(area)` into a read-only candidate index (`BTreeMap<u64, CellKey>` mapping row-major cell offset -> candidate `CellKey` without calling `self.overlay(at)`) and evaluate `self.overlay(at)` lazily in row-major order inside `gap(...)` only when `read_occupied` actually reaches that cell offset after `flush(batch, sink)` returns `ControlFlow::Continue(())` (matching BloodCell's `live_overlay_candidates_in` + lazy row-major `emit_gap_runs`).

---

## 5. `calc-engine`: `Observed::read_cell` & `Observed::read_area_by` omit terminal `CellRead::Missing` from `value_reads`, leaving downstream readers stale after spill repair

- **Discovered:** 2026-12-29 (Chunk 4 Iteration 7, `challenger_chunk4_diff_fuzz_v7` `s9e_0093`/`0211`/`0289`/`0291` & `explorer_chunk4_iter7_read_stamp`).
- **Synced Rust SHA:** `a9b172f498785559a47d425cad347145cf8f7a57` *(originally discovered at `77ec2d12`; re-verified LIVE & unfixed at `a9b172f4`)*
- **Upstream Rust Location:** `crates/calc-engine/src/recalc.rs:8978-8982` (`Observed::read_cell`) *(shifted from `8225` at `77ec2d12`; new `read_unfiled` at `recalc.rs:8994` intentionally omits `value_reads` and is kept separate from `read_cell`)*
- **BloodCell Location:** `pkg/calc_engine/read.blood` (`live_read_cell`, `live_read_area`, `live_commit_area_stop` recording terminal non-pending `MissingInput(at)` in `eff.stamp_areas` -> `ReadSpan`)

### Minimal Reproducers

#### Reproducer 5A — 3-Cell `rust_bug_missing_read_3cell` (cold recalc, `iteration = false`)

- `D1` (`R1C4`, `Dynamic`): `=INDIRECT("E1")+1`
- `E1` (`R1C5`, `Dynamic`): `=IF(ISBLANK(INDIRECT("F2")),INFO("directory"),INDIRECT("F2")+10)`
- `F1` (`R1C6`, `Dynamic`): `=_xlfn.SEQUENCE(2,1)` *(spills `F1:F2 = {1; 2}`)*
- **Excel / BloodCell (`s0`):** `F1:F2` spills `{1; 2}` -> Wave 1 repairs `E1 = 12.0` -> Wave 2 repairs `D1` via `ReadSpan(E1:E1)` to **`13.0`** (`402a000000000000`).
- **Upstream Rust `DnaCalc` (`s0`):** `E1 = 12.0`, yet **`D1 = NotModeled(MissingInput { cell: E1 })`** (stale!). On a zero-edit 2nd recalc (`s1`), Rust flips to **`D1 = 13.0`**.

#### Reproducer 5B — 4-Cell `s9e_0093` (cold recalc, `iteration = false`)

- `A1` (`R1C1`, `Legacy`): `=IF(ISBLANK(INDIRECT("AA2")),CELL("filename",A1),1+40)`
- `A2` (`R2C1`, `Legacy`): `=A1+10`
- `T1` (`R1C20`, `Legacy`): `=IF(ISBLANK(INDIRECT("A2")),20,INDIRECT("A2")+1)`
- `AA1` (`R1C27`, `Dynamic`): `=_xlfn.SEQUENCE(2,1)` *(spills `AA1:AA2 = {1; 2}`)*
- **Excel / BloodCell (`s0`):** `A1 = 41.0`, `A2 = 51.0`, **`T1 = 52.0`** (`404a000000000000`).
- **Upstream Rust `DnaCalc` (`s0`):** `A1 = 41.0`, `A2 = 51.0`, yet **`T1 = NotModeled(MissingInput { cell: A2 })`**! On a zero-edit 2nd recalc (`s1`), Rust flips to **`T1 = 52.0`**.

### Root Cause in Upstream Rust

In `crates/calc-engine/src/recalc.rs:8225`:

```rust
if !matches!(read, Ok(CellRead::Missing)) {
    self.value_reads.borrow_mut().push((request, GridArea::cell(at)));
}
```

When a formula dynamically reads an already-evaluated terminal `NotModeled` cell (`A2` or `E1`) in Wave 0 (`CellRead::Missing` with no pending `EvalWait`, denial, or `Kept`), Rust omits `GridArea::cell(at)` from `value_reads` -> `ResultStamp.reads.dependencies`. When a later spill wave repairs `A2` from `NotModeled` to `Calculated(51.0)` (and `T1`'s dynamic edge was not yet static/sufficient to force rewave), `queue_certificate_repairs` sees no `ReadSpan` covering `A2` on `T1`'s stamp and leaves `T1` frozen at stale `MissingInput(A2)` until a subsequent recalc.

### Upstream Rust Fix

Record `GridArea::cell(at)` in `self.value_reads` on terminal non-pending `Ok(CellRead::Missing)` (when `self.stopped.is_none()` and no `uncomputed`/`denial`/`kept` was recorded), while still omitting unread `Pending` tail cells.

---

## 6. `calc-engine`: `stage()` leaves stale pre-spill operands in `work.suspended` under iterative calculation (`shared.iterates.is_some()` suppresses `ResultStamp`)

- **Discovered:** 2026-12-29 (Chunk 4 Iteration 7, `challenger_chunk4_diff_fuzz_v7` `iter6_bug4_iter_dyn_reader_stale_5cell` / `s9b_0097` & `explorer_chunk4_iter7_iter_sched`).
- **Synced Rust SHA:** `a9b172f498785559a47d425cad347145cf8f7a57` *(originally discovered at `77ec2d12`; re-verified LIVE & unfixed at `a9b172f4`)*
- **Upstream Rust Location:** `crates/calc-engine/src/recalc.rs:8607-8609` (`stage()`), `recalc.rs:9569` (skipping `ResultStamp` when `shared.iterates.is_some()`) *(shifted from `7890-7892`, `8660` at `77ec2d12`)*
- **BloodCell Location:** `pkg/calc_engine/recalc.blood` (`stage_result()` dropping pure non-async `work.suspended.remove(r)` on `before != after` spill change)

### Minimal Reproducers

#### Reproducer 6A — 4-Cell Zero-Volatile Proof (`b4_rust_bug_proof_s0_s1`, `iteration = true, max_iterations = 1, max_change = 0.5`)

- `A1` (`R1C1`, `Dynamic`): `=COUNTBLANK(C2:D2)+B2`
- `C1` (`R1C3`, `Dynamic`): `=_xlfn.SEQUENCE(2,1)` *(spills `C1=1, C2=2`)*
- `B2` (`R2C2`, `Dynamic`): `=D3*0` *(always `0.0`)*
- `D3` (`R3C4`, `Dynamic`): `=IF(ISBLANK(D4),1,D3)` *(static self-cycle, `1.0`)*
- **Excel / BloodCell (`s0` & `s1`, both `recalc()` and finite-budget `step()`):** `C2 = 2.0` (non-blank), `D2` blank, `B2 = 0.0` => **`A1 = 1.0`** (`3ff0000000000000`) on BOTH `s0` and `s1`.
- **Upstream Rust `DnaCalc` (`s0`):** `C2 = 2.0`, yet **`A1 = 2.0`** (`4000000000000000` — impossible!). On a zero-edit 2nd recalc (`s1`), Rust flips to **`A1 = 1.0`**.

#### Reproducer 6B — Algebraic Identity Proof (`=B2+COUNTBLANK(C2:D2)` vs `=B2*1+COUNTBLANK(C2:D2)`)

Using the same 4 cells (`C1`, `B2`, `D3`) with `iteration = true, max_iterations = 1`:
- `A1 = =B2+COUNTBLANK(C2:D2)` (pushes `B2` as reference, evaluates `COUNTBLANK` before dereferencing `B2`):
  - **Upstream Rust `DnaCalc` (`s0`):** **`2.0`** (`4000000000000000`)
  - **Excel / BloodCell (`s0`):** **`1.0`** (`3ff0000000000000`)
- `A1 = =B2*1+COUNTBLANK(C2:D2)` (algebraically identical `B2*1 == B2 == 0.0`, dereferences `B2` in `*` before evaluating `COUNTBLANK`):
  - **Upstream Rust `DnaCalc` (`s0`):** flips to **`1.0`** (`3ff0000000000000`), matching Excel & BloodCell!

#### Reproducer 6C — 5-Cell `iter6_bug4_iter_dyn_reader_stale_5cell` (`s9b_0097`, `iteration = true, max_iterations = 1, max_change = 0.5`)

- `A1` (`Dynamic`): `=COUNTBLANK(C2:D2)+B2`
- `C1` (`Dynamic`): `=IFERROR(OFFSET(D1,0,0,2,1),-12)` *(spills `C1:C2 = {0; 0}`)*
- `B2` (`Dynamic`): `=D3+1`
- `C3` (`Dynamic`): `=IF(ISBLANK(INDIRECT("A1")),B1,INDIRECT("A1")+1)`
- `D3` (`Dynamic`): `=IF(ISBLANK(D4),_xlfn.SEQUENCE(2,1),D3)`
- **Excel / BloodCell (`s0`):** Wave 0 evaluates fresh `A1 = 1.0` -> `C3 = 2.0`, then Wave 1 updates `A1 = 2.0` (`C3` stays `2.0` on Wave 1; verified by replacing `B2 = =D3+10`, where Wave-1 `A1 = 11.0` in both engines while Rust still leaves `C3 = 3.0`, NOT `12.0`).
- **Upstream Rust `DnaCalc` (`s0`):** Wave 0 publishes buggy stale `A1 = 2.0` (from pre-spill `COUNTBLANK = 2.0` frozen in `work.suspended[A1]`) -> `C3 = 3.0` solely by coincidence of stale Wave-0 `A1 = 2.0`. On `s1`, both engines converge identically to `A1 = 3.0, B2 = 2.0, C3 = 4.0, D3 = 1.0`.

### Root Cause in Upstream Rust

1. `Activation::advance` (`crates/calc-fml/src/eval/run.rs:870-878`) suspends `A1` on `EvalWait(B2)` with pre-spill `COUNTBLANK(C2:D2) = 2.0` frozen on its operand stack, and `recalc.rs:9580-9586` stores it in `work.suspended[A1]`.
2. When `C1` subsequently spills `C1:C2` (`before != after`), `stage()` (`recalc.rs:7890-7892`) queues a reader `r` ONLY if `work.progress.is_evaluated(r) || !work.progress.is_scheduled(r)` — it never drops `work.suspended.remove(&r)` for parked readers.
3. Because `shared.iterates.is_some()` (`recalc.rs:8660`) suppresses `ResultStamp`, no certificate repair ever detects the stale pre-spill operand when `A1` resumes.

### Upstream Rust Fix

In `stage()` (`crates/calc-engine/src/recalc.rs:7890-7892`), when `before != after` and a pure non-async `reader` is currently suspended in `work.suspended` (or `work.local.current_node.get() == Some(reader)`), drop the stale suspended activation (`work.suspended.remove(&reader)`) so `reader` re-evaluates fresh against the updated spill when woken.

