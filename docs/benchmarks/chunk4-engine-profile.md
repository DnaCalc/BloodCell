# Chunk 4 Head-to-Head Engine Benchmark Report (`blood profile --against` & `blood bench`)

**Edition:** DNA Calc — BloodCell Edition (`pkg/calc_engine`, Blood `0.0.25`)  
**Oracle:** Compiled Rust `DnaCalc` (`$DNACALC_ROOT` @ `77ec2d12ff138f566a396ca492e795b833f336f1`, strictly read-only)  
**Measurement Point:** Post-Wave-B3/B4 final Chunk 4 engine (after all 20/20 engine-review/kept-results/lookup-index/acceptance/verify-model fixes, `EngineCollation`/`SharedCollation`, and full `259/259` `pkg/calc_engine` test pass)  
**Precondition Verified Before Profiling:**
- `calc-engine` Excel captures: **`1,719/1,719` (`mm=0`, vs Rust `0` diffs)**
- `ENGINE_INVARIANTS.md` S1–S8: **`8/8` PASS**
- `1,000`-DAG differential fuzz (`--mode both`): **`1,000/1,000` DAGs, `24,154/24,154` probes (`serial == parallel == Rust`, `0` diffs)**
- `pkg/calc_engine` unit, acceptance, `pkg/verify` finite-state `conform`/`breaks`, and VM fiber tests: **`259/259` PASS** (`256/256` native `--release` + `3/3` `--engine vm`)
- Every interleaved `blood profile --against` ABBA pair ran **WITHOUT `--no-checksum`** on an idle VM (`load 1.22–1.23/4 < 2.00`) and verified byte-for-byte stdout equality (`ck=verified` on all 18 ABBA pairs).

---

## 1. Hardware & Toolchain Metadata

| Field | Observed Value |
|---|---|
| Host OS / Kernel | `Linux devbox 6.18.65 #1-DevBox SMP PREEMPT_DYNAMIC @1795419406 x86_64 GNU/Linux` |
| CPU | `INTEL(R) XEON(R) PLATINUM 8581C CPU @ 2.10GHz` (`4` vCPUs, `4` cores, `1` thread/core, KVM) |
| Blood Toolchain | `blood 0.0.25 (store vintage #e480e909)` |
| Rust Toolchain | `rustc 1.100.0 (0ef1bc386 2026-11-09)` |
| BloodCell Binary | `target/blood/parity_driver` (`blood build parity_driver.main --release`, `24.3 MiB` stripped, `21.5 MiB` text) |
| Rust Oracle Binary | `target/rust-oracle/release/parity-driver-rust` (`cargo build --release`, `35.4 MiB`) |
| Numeric Mode | `Processor::Amd` (`NumericMode::Model(ProcessorModel::Amd)`), `DateSystem::System1900`, `compat=2`, `FormulaForm::Dynamic` |
| Verification Mode | `BLOOD_NO_VERDICT_CACHE=1`, `6` measured interleaved ABBA runs + `1` warmup, stdout checksum enforced (`ck=verified`) |

---

## 2. Deterministic FNV-1a 64-Bit Checksums (Byte-Identical BloodCell ↔ Rust)

Both binaries emit identical stdout with zero wall-clock output:

```text
B1 cold=99cb6d3ac5e99785 root=62617658a5401bf1 leaf=521048589c4ab547 unrelated=521048589c4ab547 cells=10000
B2 cold=778190c87bbd7ccd warm=e663f7bd04230ba5 unrelated=e663f7bd04230ba5 cells=500
B3 cold=a6e87baa22e6604e edit_a1=1e54d4784009e659 edit_a1000=e92a657dcfe5a429 cells=1000
```

- **B1** (`10,000`-cell static DAG: 2,000-row chain + 4 fan-out columns `B..E`; `cold`, root `A1=2`, leaf `E2000`, unrelated `Z1=42`): stdout checksum `0xc89653303187a080` (`ck=verified`)
- **B2** (`500` `INDIRECT`s over `E->D->A` chains; `cold`, warm batch `E1..E500`, unrelated `Z1=99`): stdout checksum `0x2e446867786e62fd` (`ck=verified`)
- **B3** (`1,000` running totals `=SUM($A$1:A_i)`; `cold`, `A1=10`, `A1000=2000`): stdout checksum `0x67261d3e22ae3ce7` (`ck=verified`)

---

## 3. Summary Table (`blood profile --against`, 6x ABBA + 1 Warmup, Idle VM)

| Workload | Stdout Checksum | BloodCell Median Wall | Rust Median Wall | Wall Ratio (`rival/blood`) | BloodCell RSS | Rust RSS | BloodCell Allocs / Buf-Copies | Binary Size (Blood / Rust) |
|---|---|---:|---:|---:|---:|---:|---:|---|
| **B1** (10,000 static cells) | `0xc89653303187a080` (`verified`) | `347.60 ms` | `125.30 ms` | `0.36x` (`[0.34..0.39]`) | `90.8 MiB` | `35.9 MiB` | `1.06M` / `563.6K` | `24.3 MiB` / `35.4 MiB` |
| **B2** (500 `INDIRECT`s) | `0x2e446867786e62fd` (`verified`) | `71.86 ms` | `29.13 ms` | `0.40x` (`[0.36..0.46]`) | `28.6 MiB` | `16.6 MiB` | `262.5K` / `129.3K` | `24.3 MiB` / `35.4 MiB` |
| **B3** (1,000 running totals) | `0x67261d3e22ae3ce7` (`verified`) | `251.23 ms` | `66.55 ms` | `0.27x` (`[0.26..0.28]`) | `22.2 MiB` | `13.8 MiB` | `180.8K` / `52.3K` | `24.3 MiB` / `35.4 MiB` |

### Per-Phase Breakdown (`--timing` on stderr)

| Workload | Phase | BloodCell (`parity_driver`) | Rust (`parity-driver-rust`) | Observation |
|---|---|---:|---:|---|
| **B1** | `cold` (graph build + 9,999 formulas) | `215 ms` | `70.15 ms` | Full parse/bind/eval |
| **B1** | `root` (`A1=2.0`, 9,999 dirty) | `132 ms` | `44.12 ms` | Re-eval full chain |
| **B1** | `leaf` (`E2000` only, 1 dirty) | `2 ms` | `0.81 ms` | Incremental 1-cell recalc (**107x** faster than cold) |
| **B1** | `unrelated` (`Z1=42.0`, 0 dirty) | `1 ms` | `0.22 ms` | Zero-stage no-op recalc |
| **B2** | `cold` (500 cold `INDIRECT` waits) | `34 ms` | `18.37 ms` | Cold `EvalWait` parking & commit |
| **B2** | `warm` (500 `E` edits, 0 waits) | `17 ms` | `8.11 ms` | **2.00x faster** than cold (`waits: 500 -> 0`) |
| **B2** | `unrelated` (`Z1=99.0`, 500 volatile) | `6 ms` | `2.55 ms` | Warm epoch preserved (`index_epoch` unchanged) |
| **B3** | `cold` (1,000 running `SUM($A$1:A_i)`) | `126 ms` | `33.46 ms` | Sub-linear spatial index + `RunningSum` |
| **B3** | `edit_a1` (all 1,000 formulas dirty) | `128 ms` | `32.05 ms` | Linear O(N) closure via `Rect::line()`/`larger_group()` |
| **B3** | `edit_a1000` (1 formula `B1000` dirty) | `0 ms` (`<1 ms`) | `0.30 ms` | O(1) spatial block lookup (`352 µs` in `blood bench`) |

---

## 4. Verbatim `blood bench pkg/calc_engine --save chunk4` Baseline

Command:
```bash
export PATH="/home/antigravity/.blood/bin:$PATH"
export BLOOD_NO_VERDICT_CACHE=1
blood bench pkg/calc_engine --save chunk4
```

Verbatim output (saved to `.blood/bench/chunk4.jsonl` for post-Campaign-1 `--compare chunk4`):
```text
name                                           median ns/iter  p95 ns/iter  peak RSS
------------------------------------------------------------------------------------
calc_engine.bench_b1_static_10k_leaf_edit              963008      1030385  96.6 MiB
calc_engine.bench_b1_static_10k_root_edit           115006751    127675060  97.4 MiB
calc_engine.bench_b2_indirect_500_warm                6454536      6773854  21.9 MiB
calc_engine.bench_b3_running_total_1000_a1           90781876    108931149  17.6 MiB
calc_engine.bench_b3_running_total_1000_a1000          352223       359461  16.5 MiB
bench: 5 benchmarks (-O3)
saved baseline: .blood/bench/chunk4.jsonl
```

---

## 5. Verbatim `blood profile --against` Outputs

### 5.1 Workload B1 (`10,000`-cell static DAG)

Command:
```bash
export PATH="/home/antigravity/.blood/bin:$PATH"
export BLOOD_NO_VERDICT_CACHE=1
blood profile --bin target/blood/parity_driver \
  --against "target/rust-oracle/release/parity-driver-rust bench-engine --workload b1" \
  --runs 6 --warmup 1 -- bench-engine --workload b1
```

Verbatim output:
```text
profile target/blood/parity_driver  cpu=intel-f6m207-kvm  mode=bin  def=df4686fc  std=none (ok)  ck=0xc89653303187a080
run (med of 6 +1w): wall 347.60ms  rss 90.8MiB  text 21.5MiB  stripped 24.3MiB  load 1.23/4
pmu: insns n/a  cycles n/a  ipc n/a  br-miss n/a  l1d n/a  dtlb n/a  llc n/a
stalls & mem: fe n/a  be n/a  stlf n/a  allocs 1.06M  buf-copies 563.6K  regime=UNKNOWN

FINDINGS: 0 (0 objects clean)
DUEL (--against target/rust-oracle/release/parity-driver-rust bench-engine --workload b1, 6x ABBA, wins 0-6, ck=verified): SLOWER (wall-only (no PMU insns)) 0.36x [0.34..0.39] (rival/blood, 95% CI)
  blood: 347.60ms  insns n/a  cyc n/a  ipc n/a  br n/a  l1d n/a  rss 90.8MiB  bin 24.3MiB
  rival: 125.30ms  insns n/a  cyc n/a  ipc n/a  br n/a  l1d n/a  rss 35.9MiB  bin 35.4MiB
  ratio (rival/blood): wall 0.36x  insns n/a  cyc n/a  rss 0.40x  bin 1.46x  load 1.23/4
```

### 5.2 Workload B2 (`500` `INDIRECT`s over `E->D->A` chains)

Command:
```bash
export PATH="/home/antigravity/.blood/bin:$PATH"
export BLOOD_NO_VERDICT_CACHE=1
blood profile --bin target/blood/parity_driver \
  --against "target/rust-oracle/release/parity-driver-rust bench-engine --workload b2" \
  --runs 6 --warmup 1 -- bench-engine --workload b2
```

Verbatim output:
```text
profile target/blood/parity_driver  cpu=intel-f6m207-kvm  mode=bin  def=df4686fc  std=none (ok)  ck=0x2e446867786e62fd
run (med of 6 +1w): wall 71.86ms  rss 28.6MiB  text 21.5MiB  stripped 24.3MiB  load 1.23/4
pmu: insns n/a  cycles n/a  ipc n/a  br-miss n/a  l1d n/a  dtlb n/a  llc n/a
stalls & mem: fe n/a  be n/a  stlf n/a  allocs 262.5K  buf-copies 129.3K  regime=UNKNOWN

FINDINGS: 0 (0 objects clean)
DUEL (--against target/rust-oracle/release/parity-driver-rust bench-engine --workload b2, 6x ABBA, wins 0-6, ck=verified): SLOWER (wall-only (no PMU insns)) 0.40x [0.36..0.46] (rival/blood, 95% CI)
  blood: 71.86ms  insns n/a  cyc n/a  ipc n/a  br n/a  l1d n/a  rss 28.6MiB  bin 24.3MiB
  rival: 29.13ms  insns n/a  cyc n/a  ipc n/a  br n/a  l1d n/a  rss 16.6MiB  bin 35.4MiB
  ratio (rival/blood): wall 0.40x  insns n/a  cyc n/a  rss 0.58x  bin 1.46x  load 1.23/4
```

### 5.3 Workload B3 (`1,000` running totals `=SUM($A$1:A_i)`)

Command:
```bash
export PATH="/home/antigravity/.blood/bin:$PATH"
export BLOOD_NO_VERDICT_CACHE=1
blood profile --bin target/blood/parity_driver \
  --against "target/rust-oracle/release/parity-driver-rust bench-engine --workload b3" \
  --runs 6 --warmup 1 -- bench-engine --workload b3
```

Verbatim output:
```text
profile target/blood/parity_driver  cpu=intel-f6m207-kvm  mode=bin  def=df4686fc  std=none (ok)  ck=0x67261d3e22ae3ce7
run (med of 6 +1w): wall 251.23ms  rss 22.2MiB  text 21.5MiB  stripped 24.3MiB  load 1.22/4
pmu: insns n/a  cycles n/a  ipc n/a  br-miss n/a  l1d n/a  dtlb n/a  llc n/a
stalls & mem: fe n/a  be n/a  stlf n/a  allocs 180.8K  buf-copies 52.3K  regime=UNKNOWN

FINDINGS: 0 (0 objects clean)
DUEL (--against target/rust-oracle/release/parity-driver-rust bench-engine --workload b3, 6x ABBA, wins 0-6, ck=verified): SLOWER (wall-only (no PMU insns)) 0.27x [0.26..0.28] (rival/blood, 95% CI)
  blood: 251.23ms  insns n/a  cyc n/a  ipc n/a  br n/a  l1d n/a  rss 22.2MiB  bin 24.3MiB
  rival: 66.55ms  insns n/a  cyc n/a  ipc n/a  br n/a  l1d n/a  rss 13.8MiB  bin 35.4MiB
  ratio (rival/blood): wall 0.27x  insns n/a  cyc n/a  rss 0.62x  bin 1.46x  load 1.22/4
```

---

## 6. Key Findings & Post-Campaign-1 Optimization Targets

1. **100% Bit-Exactness Confirmed:** Every single checksum across B1 (`10,000` cells), B2 (`500` `INDIRECT`s), and B3 (`1,000` running totals) matches Rust `DnaCalc` byte-for-byte (`ck=verified` on all 18 ABBA pairs).
2. **Algorithmic Scaling Verified:**
   - B1 leaf/unrelated edits drop from `215 ms` cold to `1–2 ms` (`963 µs` median in `blood bench`, >100x speedup on 10,000 cells).
   - B2 warm `INDIRECT` pass drops from `34 ms` cold (`500` waits) to `17 ms` warm (`0` waits; `6.45 ms` median in `blood bench`) and `6 ms` unrelated.
   - B3 `edit_a1000` drops from `126 ms` cold to `< 1 ms` (`352 µs` median in `blood bench` vs `90.8 ms` for `edit_a1`, **258x** speedup), confirming sub-linear spatial range indexing (`Rect::line()`/`larger_group()` + 8×8 leveled block index).
3. **Allocation Overhead (`1.06M` allocs / `563.6K` buf-copies in B1):** The ~2.5–3.7x wall gap vs. Rust on clean idle-VM runs (`load 1.22–1.23/4`, tight 95% CIs) comes primarily from per-cell `Vec`/struct cloning and map lookups in `pkg/calc_engine/{recalc,read,model_root,state}.blood` and `pkg/calc_fml/run.blood` during full-chain evaluation. With `.blood/bench/chunk4.jsonl` now saved as the locked Chunk 4 baseline, Post-Chunk-5 Deliverable 2 will target `.get_view()` / `.update()` / `NodeMeta.SoA.view_of()` and wave-reused scratch buffers, measuring exact before/after deltas via `blood bench --compare chunk4` and `blood profile --against`.
