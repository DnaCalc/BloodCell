# Post-Campaign-1 Optimization Benchmark Report (`blood profile --against` & `blood bench`)

**Edition:** DNA Calc — BloodCell Edition (`pkg/calc_func`, `pkg/calc_fml`, `pkg/calc_engine`, `pkg/calc_ffi`, Blood `0.0.25`)  
**Oracle:** Compiled Rust `DnaCalc` (`$DNACALC_ROOT` @ `487f6c21b10b0bd94f058cc0533047cc2b9bef87`, strictly read-only, `DNACALC_DIRTY=0`)  
**Measurement Point:** Post-Deliverable-3 Optimization Pass (Waves D3-1 + D3-2 on top of Deliverable 2 + 2b `+936`-commit Rust resync @ `487f6c21`)  
**Baselines Compared:**
- **`chunk4`** (`.blood/bench/chunk4.jsonl` & [`docs/benchmarks/chunk4-engine-profile.md`](chunk4-engine-profile.md)): Campaign 1 Chunk 4 engine @ `77ec2d12ff138f566a396ca492e795b833f336f1`
- **`pre_d3`** (`.blood/bench/pre_d3.jsonl`): Resynced BloodCell @ `f6a1bf21` / Rust `487f6c21` prior to Deliverable 3 optimizations
- **`post_d3`** (`.blood/bench/post_d3.jsonl`): Post-optimization BloodCell (Waves D3-1 + D3-2) vs. Rust `487f6c21`

**Preconditions Verified Before Profiling:**
- **Idle VM:** `0` concurrent `blood`/`parity`/`cohort` processes; `uptime` 1-minute load `0.26` (`blood profile` recorded `load 0.27/4 < 2.00` across all 3 duels).
- **Oracle & Binary Freshness:** `DNACALC_HEAD=487f6c21b10b0bd94f058cc0533047cc2b9bef87`, `DNACALC_DIRTY=0`; all 5 Blood release artifacts (`parity_driver`, `libdnacalc.so`, `dnacalc_blood.h`, `libdnacalc.a`, `dnacalc`) freshly built (`0` `.blood`/`.c` sources newer than `target/blood/parity_driver`).
- **100.0% 0-ULP Parity Gate (`BLOOD_NO_VERDICT_CACHE=1`):** All `14` parity-gate suites (`19/19` checks, `0` diffs vs Rust `487f6c21`), `pkg/calc_engine` `318/318` native release + `3/3` VM tests (`plain_numbers_tests` 20,800 formula pairs direct vs `INDIRECT`, `verify_model_tests` 833-state `.Proved` + `5/5` mutants), `6/6` `@budget(max_heap_allocs: 0)` probes, `0` `unsafe` in `.blood`, `6/6` pure core packages declaring `caps: []`.
- **Stdout Checksum Integrity:** Every interleaved `blood profile --against` ABBA pair ran **WITHOUT `--no-checksum`** and verified byte-for-byte stdout equality (**`ck=verified` on all 18/18 ABBA pairs**).

---

## 1. Hardware & Toolchain Metadata

| Field | Observed Value |
|---|---|
| Host OS / Kernel | `Linux devbox 6.18.65 #1-DevBox SMP PREEMPT_DYNAMIC @1795419406 x86_64 GNU/Linux` |
| CPU | `INTEL(R) XEON(R) PLATINUM 8581C CPU @ 2.10GHz` (`4` vCPUs, `4` cores, `1` thread/core, KVM) |
| Blood Toolchain | `blood 0.0.25 (store vintage #e480e909)` |
| Rust Toolchain | `rustc 1.100.0 (0ef1bc386 2026-11-09)` |
| BloodCell Binary | `target/blood/parity_driver` (`blood build parity_driver.main --release`, `28.2 MiB` stripped, `25.3 MiB` text) |
| Rust Oracle Binary | `target/rust-oracle/release/parity-driver-rust` (`cargo build --release`, `36.1 MiB` stripped, `47 MiB` on disk) |
| Upstream Oracle | `$DNACALC_ROOT` @ `487f6c21b10b0bd94f058cc0533047cc2b9bef87` (`DNACALC_DIRTY=0`) |
| Numeric Mode | `Processor::Amd` (`NumericMode::Model(ProcessorModel::Amd)`), `DateSystem::System1900`, `compat=2`, `FormulaForm::Dynamic` |
| Verification Mode | `BLOOD_NO_VERDICT_CACHE=1`, `6` measured interleaved ABBA runs + `1` warmup, stdout checksum enforced (`ck=verified`) |

---

## 2. Deterministic FNV-1a 64-Bit Checksums (Byte-Identical BloodCell ↔ Rust `487f6c21`)

Both `target/blood/parity_driver` and `target/rust-oracle/release/parity-driver-rust` emit identical stdout with zero wall-clock output:

```text
B1 cold=99cb6d3ac5e99785 root=62617658a5401bf1 leaf=521048589c4ab547 unrelated=521048589c4ab547 cells=10000
B2 cold=778190c87bbd7ccd warm=e663f7bd04230ba5 unrelated=e663f7bd04230ba5 cells=500
B3 cold=a6e87baa22e6604e edit_a1=1e54d4784009e659 edit_a1000=e92a657dcfe5a429 cells=1000
```

- **B1** (`10,000`-cell static DAG: 2,000-row chain + 4 fan-out columns `B..E`; `cold`, root `A1=2`, leaf `E2000`, unrelated `Z1=42`): stdout checksum `0xc89653303187a080` (**`ck=verified`**, 6/6 ABBA pairs)
- **B2** (`500` `INDIRECT`s over `E->D->A` chains; `cold`, warm batch `E1..E500`, unrelated `Z1=99`): stdout checksum `0x2e446867786e62fd` (**`ck=verified`**, 6/6 ABBA pairs)
- **B3** (`1,000` running totals `=SUM($A$1:A_i)`; `cold`, `A1=10`, `A1000=2000`): stdout checksum `0x67261d3e22ae3ce7` (**`ck=verified`**, 6/6 ABBA pairs)

---

## 3. Head-to-Head Summary: Pre-D3 vs. Post-D3 vs. Rust `487f6c21` (`blood profile --against`, Idle VM)

All runs executed sequentially on an idle VM (`6× ABBA + 1 warmup`, `ck=verified` on all 18 ABBA pairs; `Pre-D3` load `0.13–0.19/4`, `Post-D3` load `0.27/4`):

| Workload | Pre-D3 BloodCell | Post-D3 BloodCell | Speedup (`Pre → Post`) | Rust `487f6c21` | Wall Ratio (`rival/blood`, 95% CI) | BloodCell RSS (`Pre → Post` vs Rust) | BloodCell Allocs (`Pre → Post`) | BloodCell Buf-Copies (`Pre → Post`) | Chunk 4 Ref (`77ec2d12`) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---|
| **B1** (`10,000` static cells) | `396.74 ms` | **`235.82 ms`** | **`1.68×`** (`-40.6%`) | `86.37 ms` | `0.22x` → **`0.36x`** `[0.32..0.38]` | `91.6` → **`85.4 MiB`** (`-6.2 MiB`; Rust `31.7 MiB`) | `1.19M` → **`423.1K`** (**`-64.4%`**) | `663.6K` → **`288.0K`** (**`-56.6%`**) | `347.60 ms` (`1.06M` / `563.6K`) |
| **B2** (`500` `INDIRECT`s) | `76.72 ms` | **`57.11 ms`** | **`1.34×`** (`-25.6%`) | `26.50 ms` | `0.36x` → **`0.46x`** `[0.44..0.50]` | `29.6` → **`28.4 MiB`** (`-1.2 MiB`; Rust `17.3 MiB`) | `272.1K` → **`180.3K`** (**`-33.7%`**) | `135.3K` → **`87.5K`** (**`-35.3%`**) | `71.86 ms` (`262.5K` / `129.3K`) |
| **B3** (`1,000` running totals) | `220.28 ms` | **`112.69 ms`** | **`1.95×`** (`-48.8%`) | `67.77 ms` | `0.30x` → **`0.60x`** `[0.57..0.68]` | `22.7` → **`23.3 MiB`** (`+0.6 MiB`; Rust `15.2 MiB`) | `178.8K` → **`96.1K`** (**`-46.3%`**) | `62.3K` → **`50.0K`** (**`-19.7%`**) | `251.23 ms` (`180.8K` / `52.3K`) |

*Binary size note:* Stripped `target/blood/parity_driver` is `28.2 MiB` (`25.3 MiB` text) vs. Rust's `36.1 MiB` (`bin ratio 1.28x`, BloodCell remains `22%` smaller than Rust).

### 3.1 Per-Phase Breakdown (`--timing` on stderr)

| Workload | Phase | Pre-D3 BloodCell | Post-D3 BloodCell | Speedup (`Pre → Post`) | Rust `487f6c21` | Post-D3 Gap (`Blood / Rust`) | Primary Attribution |
|---|---|---:|---:|---:|---:|---:|---|
| **B1** | `cold` (build + 9,999 formulas) | `226 ms` | **`143 ms`** | **`1.58×`** | `44.21 ms` | `3.23×` (was `5.18×`) | P2+P8 `over_ordinary_numbers` + P9 `CellReads` + empty-spill fast path |
| **B1** | `root` (`A1=2.0`, 9,999 dirty) | `140 ms` | **`55 ms`** | **`2.55×`** | `24.47 ms` | `2.25×` (was `6.18×`) | P2+P8+P9 (`-99.35%` allocs, `-99.999%` buf-copies in `blood bench`) |
| **B1** | `leaf` (`E2000`, 1 dirty) | `2 ms` | **`1 ms`** | **`2.00×`** | `0.51 ms` | `1.96×` (`338 µs` bench) | `ModelRoot.apply_in_place` + zero-alloc `hash_op_batch` |
| **B1** | `unrelated` (`Z1=42.0`, 0 dirty) | `1 ms` | **`0 ms`** (`<1 ms`) | **`>10×`** | `0.07 ms` | `<1 ms` | `ModelRoot.apply_in_place` (zero full-workbook clone) |
| **B1** | `total` (incl. setup/apply) | `395 ms` | **`222 ms`** | **`1.78×`** | `73.09 ms` | `3.04×` (was `5.60×`) | End-to-end B1 workload |
| **B2** | `cold` (500 cold `INDIRECT` waits) | `36 ms` | `37 ms` | `0.97×` | `12.67 ms` | `2.92×` | Cold parse/bind + 500 `EvalWait` suspends |
| **B2** | `warm` (500 `E` edits, 0 waits) | `18 ms` | **`13 ms`** | **`1.38×`** | `5.34 ms` | `2.43×` (was `3.19×`) | Borrowed `instance` + `EvalScratch.arena` reuse + P8 on `D_r`/`A_r` |
| **B2** | `unrelated` (`Z1=99.0`, 500 volatile) | `6 ms` | `9 ms` | `0.67×` | `1.82 ms` | `4.95×` | Single-shot timer variance (`blood bench` warm median `5.80 ms` vs `7.00 ms`) |
| **B2** | `total` | `63 ms` | `65 ms` | — | `20.28 ms` | — | *(Single-run stderr snapshot; 6× ABBA median improved `76.72 → 57.11 ms`, `1.34×`)* |
| **B3** | `cold` (1,000 `SUM($A$1:A_i)`) | `114 ms` | **`53 ms`** | **`2.15×`** | `26.52 ms` | `2.00×` (was `3.49×`) | `SheetCells.for_each_view_in` + `CellSumDirect.Live` |
| **B3** | `edit_a1` (1,000 formulas dirty) | `109 ms` | **`45 ms`** | **`2.42×`** | `24.16 ms` | `1.86×` (was `3.35×`) | Eliminated `419.6 MB → 6.33 MB` (`-98.49%`) per-iter heap churn |
| **B3** | `edit_a1000` (1 formula dirty) | `0 ms` (`<1 ms`) | **`0 ms`** (`<1 ms`) | — | `0.21 ms` | **`0.61×` (`127 µs` bench)** | `ModelRoot.apply_in_place` + O(1) spatial lookup (faster than Rust's `210 µs`) |
| **B3** | `total` | `226 ms` | **`100 ms`** | **`2.26×`** | `51.33 ms` | `1.95×` (was `3.42×`) | End-to-end B3 workload |

---

## 4. `blood bench pkg/calc_engine` Exact Progression (`chunk4` → `pre_d3` → `post_d3`)

Extracted directly from `.blood/bench/{chunk4,pre_d3,post_d3}.jsonl` (latest saved snapshot in each file; `-O3`, idle VM, `BLOOD_NO_VERDICT_CACHE=1`):

| Benchmark | Metric | `chunk4` (`77ec2d12`) | `pre_d3` (`487f6c21`) | `post_d3` (Optimized) | Delta (`pre_d3 → post_d3`) | Delta (`chunk4 → post_d3`) |
|---|---|---:|---:|---:|---:|---:|
| **`bench_b1_static_10k_leaf_edit`** | `median_ns/iter` | `963,008 ns` | `1,097,536 ns` | **`338,348 ns`** | **`3.24×` faster** (`-69.2%`) | **`2.85×` faster** (`-64.9%`) |
| *(1-cell edit on 10,000-cell sheet)* | `allocs/iter` | `10,941` | `10,944` | **`195`** | **`-98.22%`** (`56.1×` fewer) | **`-98.22%`** |
| | `buffer_copies/iter` | `10,728` | `10,733` | **`34`** | **`-99.68%`** (`315.7×` fewer) | **`-99.68%`** |
| | `heap_bytes/iter` | `2.70 MB` | `2.94 MB` | **`1.08 MB`** | **`-63.44%`** (`2.7×` less) | **`-60.15%`** |
| | `peak_rss` | `96.6 MiB` | `97.7 MiB` | **`85.7 MiB`** | **`-12.0 MiB`** | **`-10.9 MiB`** |
| **`bench_b1_static_10k_root_edit`** | `median_ns/iter` | `115.01 ms` | `138.84 ms` | **`53.42 ms`** | **`2.60×` faster** (`-61.5%`) | **`2.15×` faster** (`-53.6%`) |
| *(9,999 formulas recalculated)* | `allocs/iter` | `309,247` | `379,205` | **`2,451`** | **`-99.35%`** (**`154.7×` fewer**) | **`-99.21%`** |
| | `buffer_copies/iter` | `130,669` | `180,664` | **`2`** | **`-99.999%`** (**`90,332×` fewer**) | **`-99.998%`** |
| | `heap_bytes/iter` | `94.95 MB` | `118.17 MB` | **`21.36 MB`** | **`-81.92%`** (`5.5×` less) | **`-77.50%`** |
| | `peak_rss` | `97.4 MiB` | `98.2 MiB` | **`85.9 MiB`** | **`-12.3 MiB`** | **`-11.5 MiB`** |
| **`bench_b2_indirect_500_warm`** | `median_ns/iter` | `6.45 ms` | `7.00 ms` | **`5.80 ms`** | **`1.21×` faster** (`-17.2%`) | **`1.11×` faster** (`-10.2%`) |
| *(500 warm `INDIRECT`s, 0 waits)* | `allocs/iter` | `32,798` | `35,852` | **`26,628`** | **`-25.73%`** | **`-18.81%`** |
| | `buffer_copies/iter` | `17,671` | `19,681` | **`13,500`** | **`-31.41%`** | **`-23.60%`** |
| | `heap_bytes/iter` | `7.25 MB` | `8.02 MB` | **`5.76 MB`** | **`-28.18%`** | **`-20.58%`** |
| | `peak_rss` | `21.9 MiB` | `22.7 MiB` | **`22.6 MiB`** | `-0.1 MiB` | `+0.7 MiB` |
| **`bench_b3_running_total_1000_a1`** | `median_ns/iter` | `90.78 ms` | `99.66 ms` | **`52.37 ms`** | **`1.90×` faster** (`-47.5%`) | **`1.73×` faster** (`-42.3%`) |
| *(1,000 `SUM($A$1:A_i)`, 500,500 reads)* | `allocs/iter` | `68,344` | `67,316` | **`25,988`** | **`-61.39%`** (`2.6×` fewer) | **`-61.97%`** |
| | `buffer_copies/iter` | `12,150` | `17,150` | **`11,002`** | **`-35.85%`** | **`-9.45%`** |
| | `heap_bytes/iter` | `547.46 MB` | `419.59 MB` | **`6.33 MB`** | **`-98.49%`** (**`66.3×` less**) | **`-98.84%`** (**`86.5×` less**) |
| | `peak_rss` | `17.6 MiB` | `17.5 MiB` | **`17.3 MiB`** | `-0.2 MiB` | `-0.3 MiB` |
| **`bench_b3_running_total_1000_a1000`** | `median_ns/iter` | `352,223 ns` | `307,907 ns` | **`127,253 ns`** | **`2.42×` faster** (`-58.7%`) | **`2.77×` faster** (`-63.9%`) |
| *(1-cell tail edit on 1,000 running sums)* | `allocs/iter` | `1,403` | `1,391` | **`177`** | **`-87.28%`** (`7.9×` fewer) | **`-87.38%`** |
| | `buffer_copies/iter` | `1,161` | `1,166` | **`13`** | **`-98.89%`** (`89.7×` fewer) | **`-98.88%`** |
| | `heap_bytes/iter` | `1.30 MB` | `1.15 MB` | **`122.9 KB`** | **`-89.29%`** (`9.3×` less) | **`-90.52%`** |
| | `peak_rss` | `16.5 MiB` | `16.5 MiB` | **`17.3 MiB`** | `+0.8 MiB` | `+0.8 MiB` |

**Comparison & Checksum Transparency Notes:**
- **Zero Regression Alerts:** Both `blood bench pkg/calc_engine --compare pre_d3` and `--compare chunk4` emitted **`0` `ALERT: BENCH_REGRESSION`** lines (all 6 `pre_d3` regression alerts vs. `chunk4` are completely eliminated and flipped into large wins!).
- **Exact Checksum Preservation on `ips=1` Benchmarks:** `bench_b1_static_10k_root_edit` (`ck=14773260332147146752`), `bench_b2_indirect_500_warm` (`ck=994152025555992576`), and `bench_b3_running_total_1000_a1` (`ck=15367527572183187456`) matched their `chunk4` and `pre_d3` checksums identically.
- **`ips` Auto-Scaling on Sub-Millisecond Benchmarks:** Because `bench_b1_static_10k_leaf_edit` sped up `3.24×` (`ips` auto-scaled `8 → 16`) and `bench_b3_running_total_1000_a1000` sped up `2.77×` (`ips` auto-scaled `16 → 32 → 64`), `blood bench --compare` emitted `CHECKSUM_MISMATCH` solely because those two benchmark harnesses sum `acc` over `ips * batches` iterations. Bit-exact output equivalence for B1, B2, and B3 is independently proved by `ck=verified` across all 18 ABBA pairs in `blood profile --against` (§2 & §3).

---

## 5. `@budget(max_heap_allocs: 0)` Steady-State Hot-Path Probes (`6/6 PASS`)

Verified uncached via `BLOOD_NO_VERDICT_CACHE=1 blood test pkg/calc_engine -k "budget:" --release --timeout 240` (`6/6 PASS`; `-k budget` `9/9 PASS`):

| # | Probe (`pkg/calc_engine/bench_b1_b3.blood`) | Budget | Origin | Verified Invariant |
|---|---|---|---|---|
| 1 | `budget_probe_noop_recalc_and_lookup` (L325) | `max_heap_allocs: 0` | Chunk 4 | Steady-state no-op recalc check (`needs_recalc`, `pending.is_empty`, `result`) on warmed 100-cell DAG |
| 2 | `budget_probe_set_dynamic_epoch_fastpath` (L348) | `max_heap_allocs: 0` | Chunk 4 | `ReverseIndex.set_dynamic` unchanged-epoch fast-path |
| 3 | `budget_probe_anchor_and_spill_queries` (L358) | `max_heap_allocs: 0` | Chunk 4 | `AnchorIndex` and `SpillIndex` point queries |
| 4 | `budget_probe_over_ordinary_numbers_eval` (L457) | `max_heap_allocs: 0` | **Deliverable 3** | Warmed `FormulaInstance.over_ordinary_numbers` evaluation (`=A1+1`, `=A1*2`) allocates `0` heap bytes |
| 5 | `budget_probe_model_root_set_existing_cell_in_place` (L502) | `max_heap_allocs: 0` | **Deliverable 3** | `ModelRoot.apply_in_place` updating an existing numeric cell allocates `0` heap bytes |
| 6 | `budget_probe_node_meta_soa_scan` (L525) | `max_heap_allocs: 0` | **Deliverable 3** | Scanning `NodeMeta.SoA` columns via `state.meta.get_view(i)` over 100 warmed nodes allocates `0` heap bytes |

---

## 6. `blood lint` Workspace Hygiene Reduction (`165 → 8` Advice, `95.2%` Reduction)

Verified across all 9 workspace packages (`272` `.blood` files, `283,639` LOC; `0` errors, `0` warnings):

| Lint Rule | Pre-D3 (`f6a1bf21`) | Post-D3 | Delta | Disposition |
|---|---:|---:|---:|---|
| `lint[needless_clone]` | `103` | **`0`** | `-103` (`-100%`) | All 13 production + 90 test needless clones removed |
| `lint[unused_needs]` | `27` | **`0`** | `-27` (`-100%`) | All 27 dead effect rows trimmed (incl. 16 on `user_call_slice`) |
| `lint[unmarked_copy]` | `10` | **`0`** | `-10` (`-100%`) | Added `@derive(Copy)` to all 10 small all-Copy types |
| `lint[large_copy_struct]` | `7` | **`0`** | `-7` (`-100%`) | Removed `Copy` from all 7 >64B structs (`SpanSummary`, `SpanVersions`, `ActiveName`, `FreshnessClaim`, `SpillWork`, `SpillChange`, `ReadNums`) |
| `lint[bool_param_flag]` | `12` | **`6`** | `-6` (`-50%`) | Internal helpers privatized/typed; 6 Rust-mirrored public APIs retained (below) |
| `lint[unused_fails]` | `2` | **`0`** | `-2` (`-100%`) | Dead `fails { EvalWait }` removed from `user_call_slice` & `called_slice` |
| `lint[while_push_grow]` | `1` | **`0`** | `-1` (`-100%`) | Added `reserve` in `tools/parity_driver/engine_captures.blood` |
| `lint[lex_make_constructor]` | `1` | **`0`** | `-1` (`-100%`) | Renamed `EvalRun.make_eval_env` → `new_eval_env` |
| `lint[lex_of_prefix]` | `1` | **`1`** | `0` | `Results.of_cloned` renamed (`cloned_of`); 1 new Rust-mirrored `FunctionCallTarget.of_ordinary_numbers` added (below) |
| `lint[swappable_str_params]` | `1` | **`1`** | `0` | Rust-mirrored `NumericTargetId.new` retained (below) |
| **Total Advice (`0` err, `0` warn)** | **`165`** | **`8`** | **`-157` (`-95.2%`)** | **100% of actionable advice resolved; only 8 API-constrained items remain** |

### Exact Inventory of the Remaining 8 API-Constrained Advice Items

| # | File & Line | Rule | Symbol | Why Retained (API-Constrained) |
|---|---|---|---|---|
| 1 | `pkg/calc_engine/model_types.blood:826` | `bool_param_flag` | `calc_engine.DataTable.with_deleted` | Public API mirroring Rust `calc_doc_model::DataTable::with_deleted(row_deleted, col_deleted)` used across tests & sync maps |
| 2 | `pkg/calc_engine/structural.blood:1055` | `bool_param_flag` | `calc_engine.shift_formula_supported` | Public API mirroring Rust `calc_engine::shift_formula_supported` |
| 3 | `pkg/calc_engine/structural.blood:1071` | `bool_param_flag` | `calc_engine.shift_formula` | Public API mirroring Rust `calc_engine::shift_formula` |
| 4 | `pkg/calc_fml/compile.blood:262` | `bool_param_flag` | `calc_fml.compile_cached` | Public cross-crate formula compiler entry point called by `calc_engine` & `calc_ffi` |
| 5 | `pkg/calc_fml/ref_transform.blood:3314` | `bool_param_flag` | `calc_fml.shift_formula_supported` | Public cross-crate API mirrored from Rust `calc-fml` |
| 6 | `pkg/calc_func/catalogue_types.blood:331` | `bool_param_flag` | `calc_func.EntryTraits.lifts_admitted_array` | Public cross-crate predicate mirroring Rust `EntryTraits::lifts_admitted_array` |
| 7 | `pkg/calc_func/call.blood:685` | `lex_of_prefix` | `calc_func.FunctionCallTarget.of_ordinary_numbers` | Public P2 fast-path method mirroring exact upstream Rust `FunctionCallTarget::of_ordinary_numbers` name |
| 8 | `pkg/calc_value/numeric.blood:14` | `swappable_str_params` | `calc_value.NumericTargetId.new` | Public constructor mirroring exact upstream Rust `NumericTargetId::new(4 str params)` |

---

## 7. Optimization Attribution Summary (Waves D3-1 & D3-2)

All optimizations strictly preserved `caps: []` on all 6 pure core crates, `0` `unsafe` in `.blood`, `0` production system `libm` calls, and all `6/6` Excel-exact fixes in [`docs/deviations/EXCEL_VS_RUST.md`](../deviations/EXCEL_VS_RUST.md):

1. **Wave D3-1 (`pkg/calc_func/` + `pkg/calc_fml/`):**
   - **Eliminated per-cell `FormulaInstance` cloning & `CursorArena` reallocations (`pkg/calc_fml/{run,plan}.blood`):** Borrowed `instance` across `evaluate`, `evaluate_streaming_ready_or_suspend`, and `evaluate_slice` (cloning only on the rare `.Suspended` cold-wait branch) and moved `CursorArena` into reusable `EvalScratch.arena` — erasing the `+5.0` buffer-copies/cell Deliverable 2 regression.
   - **Harvested P2 (`pkg/calc_func/`) + P4 (`plainly_apart`) + P8 (`pkg/calc_fml/numbers.blood`):** Implemented zero-allocation ordinary-number evaluation (`[f64; 8]` stack operand array) under `calc_soft87.Fpu` with both non-negotiable guardrails enforced (`!std.f64.is_subnormal(condition)` on `IF` and `self.name_bindings.is_empty()` on `CompiledPlan.is_over_numbers()`).
   - **Added `CellSumDirect` service (`pkg/calc_func/{services,fam_aggregate}.blood`) & family allocation hygiene:** Replaced per-cell `entries[k].value.clone()` in `agg_sum` with `view CalcValue` inspection + defaulted `CellSumDirect` fast-path hook, and pre-sized hot `Vec`s across `fam_{grouping,arrays,lookup,aggregate}.blood`.
   - **Wave D3-1 lint hygiene:** Cut `pkg/calc_func` (`22 → 2`) and `pkg/calc_fml` (`102 → 2`) advice items.
2. **Wave D3-2 (`pkg/calc_engine/` + `pkg/calc_ffi/workbook.blood` + `tools/parity_driver/`):**
   - **Atomic `ModelRoot.apply_in_place` + zero-alloc `hash_op_batch` (`pkg/calc_engine/model_root.blood`):** Eliminated full-workbook `BTreeMap`/`FormulaText` cloning on owned-root edits (driving `bench_b1_static_10k_leaf_edit` **`3.24×`** faster with **`-98.2%` allocs / `-99.7%` buf-copies**, and `bench_b3_running_total_1000_a1000` **`2.42×`** faster with **`-87.3%` allocs / `-98.9%` buf-copies**).
   - **Wired P8 + P9 (`try_over_ordinary_numbers`, inline 3-cell `CellReads`, empty-spill `stage_result` fast path in `recalc.blood` & `recalc_parallel.blood`):** Admitted both `ArrayRole.Cell` and non-spilling dynamic `ArrayRole.Spill` scalars under exact guardrails, bypassing `EvalRun`, `ReadEffects`, `ReadTraceLog`, 7 per-cell `Mutex`es, and `ReadSpan` `Vec` allocations — cutting `bench_b1_static_10k_root_edit` **`2.60×`** faster (`138.8 → 53.4 ms`) with **`-99.35%` allocs (`379,205 → 2,451`)** and **`-99.999%` buffer copies (`180,664 → 2`)**, plus `-12.3 MiB` RSS!
   - **Zero-copy streaming `SheetCells.for_each_view_in`, `live_read_area_runs`/`prefix_inner`, and `CellSumDirect.Live` (`pkg/calc_engine/{model_root,read}.blood`):** Eliminated B3's 4-stage intermediate `Vec` cloning while preserving Deviations `#3` and `#4` and exact left-to-right `excel_x87_add` 0-ULP summation — slashing `bench_b3_running_total_1000_a1` heap churn from **`419.6 MB/iter` → `6.33 MB/iter` (`-98.49%`, `66.3×` less)** and cutting end-to-end B3 wall time **`1.95×`** (`220.28 → 112.69 ms`, **`0.60x`** vs Rust `487f6c21`!).
   - **General-path cuts + P12 (`pkg/calc_engine/{recalc,data_table}.blood`):** Deferred `build_live_read_context` and `own_row_references()`, added inline dedup in `dynamic_prerequisites`, and coalesced contiguous unmodified full rows in `WhatIfReader.read_area` (P12).
   - **Wave D3-2 verification & hygiene:** Added `plain_numbers_tests.blood` (`20,800` formula pairs), 3 new `@budget(max_heap_allocs: 0)` probes (`6/6 PASS`), and cut remaining workspace `blood lint` advice down to `8` API-constrained items (`165 → 8`).

---

## 8. Verbatim Command Outputs

### 8.1 Idle-VM `blood profile --against` Outputs (`load 0.27/4`, `ck=verified`)

#### Workload B1 (`10,000`-cell static DAG)
```text
profile target/blood/parity_driver  cpu=intel-f6m207-kvm  mode=bin  def=164cc0db  std=none (ok)  ck=0xc89653303187a080
run (med of 6 +1w): wall 235.82ms  rss 85.4MiB  text 25.3MiB  stripped 28.2MiB  load 0.27/4
pmu: insns n/a  cycles n/a  ipc n/a  br-miss n/a  l1d n/a  dtlb n/a  llc n/a
stalls & mem: fe n/a  be n/a  stlf n/a  allocs 423.1K  buf-copies 288.0K  regime=UNKNOWN

FINDINGS: 0 (0 objects clean)
DUEL (--against target/rust-oracle/release/parity-driver-rust bench-engine --workload b1, 6x ABBA, wins 0-6, ck=verified): SLOWER (wall-only (no PMU insns)) 0.36x [0.32..0.38] (rival/blood, 95% CI)
  blood: 235.82ms  insns n/a  cyc n/a  ipc n/a  br n/a  l1d n/a  rss 85.4MiB  bin 28.2MiB
  rival: 86.37ms  insns n/a  cyc n/a  ipc n/a  br n/a  l1d n/a  rss 31.7MiB  bin 36.1MiB
  ratio (rival/blood): wall 0.36x  insns n/a  cyc n/a  rss 0.37x  bin 1.28x  load 0.27/4
```

#### Workload B2 (`500` `INDIRECT`s)
```text
profile target/blood/parity_driver  cpu=intel-f6m207-kvm  mode=bin  def=164cc0db  std=none (ok)  ck=0x2e446867786e62fd
run (med of 6 +1w): wall 57.11ms  rss 28.4MiB  text 25.3MiB  stripped 28.2MiB  load 0.27/4
pmu: insns n/a  cycles n/a  ipc n/a  br-miss n/a  l1d n/a  dtlb n/a  llc n/a
stalls & mem: fe n/a  be n/a  stlf n/a  allocs 180.3K  buf-copies 87.5K  regime=UNKNOWN

FINDINGS: 0 (0 objects clean)
DUEL (--against target/rust-oracle/release/parity-driver-rust bench-engine --workload b2, 6x ABBA, wins 0-6, ck=verified): SLOWER (wall-only (no PMU insns)) 0.46x [0.44..0.50] (rival/blood, 95% CI)
  blood: 57.11ms  insns n/a  cyc n/a  ipc n/a  br n/a  l1d n/a  rss 28.4MiB  bin 28.2MiB
  rival: 26.50ms  insns n/a  cyc n/a  ipc n/a  br n/a  l1d n/a  rss 17.3MiB  bin 36.1MiB
  ratio (rival/blood): wall 0.46x  insns n/a  cyc n/a  rss 0.61x  bin 1.28x  load 0.27/4
```

#### Workload B3 (`1,000` running totals `=SUM($A$1:A_i)`)
```text
profile target/blood/parity_driver  cpu=intel-f6m207-kvm  mode=bin  def=164cc0db  std=none (ok)  ck=0x67261d3e22ae3ce7
run (med of 6 +1w): wall 112.69ms  rss 23.3MiB  text 25.3MiB  stripped 28.2MiB  load 0.27/4
pmu: insns n/a  cycles n/a  ipc n/a  br-miss n/a  l1d n/a  dtlb n/a  llc n/a
stalls & mem: fe n/a  be n/a  stlf n/a  allocs 96.1K  buf-copies 50.0K  regime=UNKNOWN

FINDINGS: 0 (0 objects clean)
DUEL (--against target/rust-oracle/release/parity-driver-rust bench-engine --workload b3, 6x ABBA, wins 0-6, ck=verified): SLOWER (wall-only (no PMU insns)) 0.60x [0.57..0.68] (rival/blood, 95% CI)
  blood: 112.69ms  insns n/a  cyc n/a  ipc n/a  br n/a  l1d n/a  rss 23.3MiB  bin 28.2MiB
  rival: 67.77ms  insns n/a  cyc n/a  ipc n/a  br n/a  l1d n/a  rss 15.2MiB  bin 36.1MiB
  ratio (rival/blood): wall 0.60x  insns n/a  cyc n/a  rss 0.65x  bin 1.28x  load 0.27/4
```

### 8.2 Verbatim `--timing` Breakdown

```text
--- BloodCell b1 ---
timing B1: cold=143ms root=55ms leaf=1ms unrelated=0ms total=222ms
B1 cold=99cb6d3ac5e99785 root=62617658a5401bf1 leaf=521048589c4ab547 unrelated=521048589c4ab547 cells=10000
--- Rust b1 ---
B1 cold=99cb6d3ac5e99785 root=62617658a5401bf1 leaf=521048589c4ab547 unrelated=521048589c4ab547 cells=10000
timing B1: cold=44.21ms root=24.47ms leaf=0.51ms unrelated=0.07ms total=73.09ms
--- BloodCell b2 ---
B2 cold=778190c87bbd7ccd warm=e663f7bd04230ba5 unrelated=e663f7bd04230ba5 cells=500
timing B2: cold=37ms warm=13ms unrelated=9ms total=65ms
--- Rust b2 ---
B2 cold=778190c87bbd7ccd warm=e663f7bd04230ba5 unrelated=e663f7bd04230ba5 cells=500
timing B2: cold=12.67ms warm=5.34ms unrelated=1.82ms total=20.28ms
--- BloodCell b3 ---
B3 cold=a6e87baa22e6604e edit_a1=1e54d4784009e659 edit_a1000=e92a657dcfe5a429 cells=1000
timing B3: cold=53ms edit_a1=45ms edit_a1000=0ms total=100ms
--- Rust b3 ---
B3 cold=a6e87baa22e6604e edit_a1=1e54d4784009e659 edit_a1000=e92a657dcfe5a429 cells=1000
timing B3: cold=26.52ms edit_a1=24.16ms edit_a1000=0.21ms total=51.33ms
```

### 8.3 Verbatim `blood bench pkg/calc_engine` (`--save post_d3`, `--compare pre_d3`, `--compare chunk4`)

```text
================ BLOOD BENCH --save post_d3 ================
name                                           median ns/iter  p95 ns/iter  peak RSS
------------------------------------------------------------------------------------
calc_engine.bench_b1_static_10k_leaf_edit              338348       440688  85.7 MiB
calc_engine.bench_b1_static_10k_root_edit            53415119     58227641  85.9 MiB
calc_engine.bench_b2_indirect_500_warm                5796419      7057185  22.6 MiB
calc_engine.bench_b3_running_total_1000_a1           52369777     52706057  17.3 MiB
calc_engine.bench_b3_running_total_1000_a1000          127253       139401  17.3 MiB
bench: 5 benchmarks (-O3)
saved baseline: .blood/bench/post_d3.jsonl

================ BLOOD BENCH --compare pre_d3 ================
name                                           median ns/iter  p95 ns/iter  peak RSS
------------------------------------------------------------------------------------
calc_engine.bench_b1_static_10k_leaf_edit              327094       359349  85.7 MiB
calc_engine.bench_b1_static_10k_root_edit            52091854     55792661  86.1 MiB
calc_engine.bench_b2_indirect_500_warm                6931001      7766598  22.9 MiB
calc_engine.bench_b3_running_total_1000_a1           47266430     52633664  17.3 MiB
calc_engine.bench_b3_running_total_1000_a1000          103091       111715  17.4 MiB
bench: 5 benchmarks (-O3)
CHECKSUM_MISMATCH calc_engine.bench_b1_static_10k_leaf_edit baseline expected=3232768694824206336 got=11126558494814109696
CHECKSUM_MISMATCH calc_engine.bench_b3_running_total_1000_a1000 baseline expected=10037598536532492288 got=6005119747375497216

================ BLOOD BENCH --compare chunk4 ================
name                                           median ns/iter  p95 ns/iter  peak RSS
------------------------------------------------------------------------------------
calc_engine.bench_b1_static_10k_leaf_edit              315295       350185  86.3 MiB
calc_engine.bench_b1_static_10k_root_edit            53524991     57941312  86.2 MiB
calc_engine.bench_b2_indirect_500_warm                6555309      6923656  22.4 MiB
calc_engine.bench_b3_running_total_1000_a1           52653439     54150979  17.8 MiB
calc_engine.bench_b3_running_total_1000_a1000          109173       116592  17.2 MiB
bench: 5 benchmarks (-O3)
CHECKSUM_MISMATCH calc_engine.bench_b1_static_10k_leaf_edit baseline expected=3232768694824206336 got=11126558494814109696
CHECKSUM_MISMATCH calc_engine.bench_b3_running_total_1000_a1000 baseline expected=2671748590468071424 got=6005119747375497216
```

### 8.4 Verbatim `blood lint` & `@budget` Verification

```text
$ BLOOD_NO_VERDICT_CACHE=1 blood lint 2>&1 | grep -oE '(error|warning|advice) lint\[[^]]+\]' | sort | uniq -c | sort -rn
      6 advice lint[bool_param_flag]
      1 advice lint[swappable_str_params]
      1 advice lint[lex_of_prefix]

$ BLOOD_NO_VERDICT_CACHE=1 blood test pkg/calc_engine -k "budget:" --release --timeout 240
ok listed=0 picked=6 executed=6 passed=6 failed=0 skipped=0 refused=0
```
