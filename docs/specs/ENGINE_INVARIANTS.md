# `calc_engine` Required Invariants & Acceptance Spec (Chunk 4)

Distilled from `DnaCalc/crates/calc-engine` (`CONTRACT.md`, `state.rs`,
`graph.rs`, `recalc.rs`, and `docs/architecture/RECALC_CONTRACT.md`).

## Core Behavioral Invariants

1. **Strict Split Between `placed` (Static AST) and `dynamic` (Runtime-Discovered) Edges**
   - `placed`: extracted statically from formula AST (`A1`, `A1:B10`).
   - `dynamic`: recorded during evaluation by intercepting every cell/area read
     (`INDIRECT`, `OFFSET`, `A1#` spill extents, `INDEX` ref targets) and
     subtracting `placed`.
   - **Epoch fast-path:** If `new_dynamic == old_dynamic`, return without
     mutating the reverse index or invalidating `index_epoch` / cached topo order.
   - **Overlap-preserving pruning (`no_longer_read`):** When dynamic targets
     change (e.g., `D1: 1 -> 2` in `=A1 + INDIRECT("A"&D1)`), remove only edges
     in `old_dynamic` present in **neither** `placed` **nor** `new_dynamic`.
     Static `A1` must survive when `INDIRECT` switches away from `A1` to `A2`.
2. **Cold Runtime-Dependency Parking (`Attempt::Waits` / Blood `fails { EvalWait }`)**
   - If a formula dynamically reads a formula cell `T` that is still pending in
     the current recalc pass, **abort and park** the reader waiting on `T`,
     evaluate `T` first, then retry the reader once `T` commits.
   - Commit `dynamic` edges on completion so follow-up passes schedule `T`
     **before** the reader (`waits = 0`).
   - *Excel volatility nuance:* `INDIRECT` and `OFFSET` are volatile and MUST
     re-evaluate on unrelated edits; follow-up optimization eliminates cold
     `Wait`/retry overhead (`waits: N -> 0`), keeps the order/readers cache warm
     when targets are unchanged, prunes abandoned targets, and dirties
     downstream readers. Non-volatile dynamic deps (`A1#`) skip unrelated edits
     completely (`0` stages).
3. **Dynamic Cycle Detection & Stable Hold**
   - Mutual dynamic cycles (`A1 = INDIRECT("B1")+1`, `B1 = INDIRECT("A1")+1`)
     must be detected via the active wait chain and held stably under Excel
     circular-reference semantics (never silently advancing across recalcs).
4. **Volatile Dirty Closure Propagation**
   - Every volatile cell queued at recalc start must expand its **full
     downstream dependent closure** (`C1 = B1+1` where `B1 = INDIRECT("A1")`).
5. **Spill Footprint Rewave Loop (`before != after`)**
   - When an array formula's spill area changes, collect readers of
     `before ∪ after` and queue them into a bounded **rewave** queue
     (`MAX_WAVES = 32`) inside the same recalc — never leaving spurious entries
     in the next-recalc `dirty` set.
6. **Sub-Linear Spatial Range Indexing**
   - Avoid flat `O(N)` `Vec<RangeDep>` scans (which turn `SUM($A$1:A_i)` into
     `O(N^2)`). Use a leveled spatial block index (or `Rect::line` /
     `larger_group` equivalent) so point edits touch only intersecting owners.
7. **Parallel Wave Safety**
   - Parallel workers must NEVER read `Empty` for dynamic targets outside static
     `placed` edges. `parallel == serial == Rust` bit-for-bit on every DAG.

## Acceptance Scenarios (S1–S8)

| ID | Scenario | Required Behavior (Verified Against Rust `calc-engine`) |
|---|---|---|
| **S1** | Static chain `A1=10→20`, `B1==A1*2`, `C1==B1+5` | R1 `B1=20, C1=25`; R2 `B1=40, C1=45`; `0` waits, `2` stages; `dirty=[]` |
| **S2** | `A1=10→99`, `B1==INDIRECT("A"&"1")`, `C1==B1+1` | After `A1=99`: `stale=[B1, C1]`, R2 `B1=99, C1=100` |
| **S3** | `E1=4→6`, `D1==E1+1`, `A1==D1*2`, `B1==INDIRECT("A"&"1")` | R1 cold: `waits=1`, `B1=10`; R2 warm (`E1=6`): **`waits=0`**, `B1=14` |
| **S4** | Target switch `D1=1→2`, `B1==INDIRECT("A"&D1)`, then `A1=999` | R2 prunes `A1→B1`, adds `A2→B1`; `A1=999` → `stale=[]`; `B1=200` |
| **S5** | Static+dynamic overlap `=A1+INDIRECT("A"&D1)` (`D1: 1→2`, `A1=50`) | Static `A1` preserved after switch; `A1=50` dirties `B1`; `B1=70` |
| **S6** | Dynamic cycle `A1==INDIRECT("B1")+1`, `B1==INDIRECT("A1")+1` | Cycle detected on R1 (`waits=1`, `Cycle([A1,B1])`); stably held R1 & R2 |
| **S7** | Spill `A1==IF(D1=3,{1;2;3},{1;2;3;4;5})`, `B1==SUM(A1#)`, `Z99=1` | R1 `B1=6`, R2 (`D1=5`) `B1=15`, `dirty=[]`; `Z99=1` → **`0` stages** |
| **S8** | Parallel Wave 0 containing `C6==INDIRECT("A"&"1")` | Parallel matches serial bit-for-bit (`C6=42`, never `Empty`) |

## Scale Benchmarks (B1–B3 — Compare Head-to-Head via `blood profile --against`)

- **B1:** 10,000-cell static DAG (2,000-row chain + 4 fan-out columns): graph build, cold recalc, root edit (`A1`), leaf edit (`E2000`), unrelated edit (`Z1`).
- **B2:** 500 `INDIRECT`s pointing at `E→D→A` chains: cold (`500` waits, `500/500`), warm (`0` waits, `500/500`), unrelated edit (`500` volatile stages).
- **B3:** 1,000 running totals `=SUM($A$1:A_i)`: setup, cold recalc, edit `A1` (all 1,000), edit `A1000` (1 formula).
