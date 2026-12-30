# E2E Differential Parity Suite Readiness Signal (`TEST_READY.md`)

**Status:** READY (Campaign 1 Complete + Campaign 2 Chunk C2-0 Differential Harness Verified)
**Edition:** `DNA Calc — BloodCell Edition` (Blood `0.0.27`)
**Pinned Rust `DnaCalc` Commit:** `df26904663ca356d8e2217c9f84227b7cc408e0c` (strictly read-only throughout C2-0..C2-4)
**Pinned `CalcVBA` Bridge Commit:** `7b168006edfd7f666313d02928dfe567da9fc30f` (`calcvba-ovba` `0.1.2`)
**Active Milestone (`.parity-milestone`):** `chunk5` *(held at `chunk5` until C2-0 Verification Wave completes)*
**Architecture Reference:** [`TEST_INFRA.md`](TEST_INFRA.md)

---

## Exact Commands to Run

```bash
export PATH="/home/antigravity/.blood/bin:$PATH"
export BLOOD_NO_VERDICT_CACHE=1

# Campaign 2 Chunk C2-0 full exit gate (bridge + workspace + 41-row OVBA diff + 120-workbook baseline + faults + purity)
./tools/parity-gate --milestone c2-0

# Full Campaign 1 + Campaign 2 self-test (15/15 checks)
./tools/parity-gate --self-test

# Fast Stop-hook gates (< 10s target, 25s hard limit in .agents/hooks.json, < 1,500 chars)
./tools/parity-gate --quick-status --milestone c2-0
./tools/parity-gate --quick-status --milestone chunk5
bash ./tools/parity-stop-hook.sh

# Individual Campaign 1 & Campaign 2 suites (uncached)
./tools/parity-gate --suite <ovba|xml|doc-model|doc-open|doc-save|doc-binary|c2-all>
./tools/parity-gate --suite <x87|x87-hw|arm|intel|syntax|sweep|witnesses|fml-captures|engine-captures|func-captures|ffi|all>
```

---

## Campaign 2 Baseline Summary (`$DNACALC_ROOT` @ `df269046`)

| Suite | Subcommand | Denominator / Coverage | Verification |
|---|---|---|---|
| `ovba` (Live C2-0 Diff) | `ovba-check` | `41` deterministic cases (`write_project`, `compress`/`decompress` edge lengths + `rw14`, nested CFB, `dc-pun36` & hostile CFB, `agile.xlsx`, `FormsWorkbook.xls`) | `41/41` **0 diffs** (Rust `calcvba-ovba` == BloodCell `pkg/calc_vba_bridge` SHA-256) |
| `xml` (C2-1 Target) | `xml-dump` | `78` `.xml` + `29` `.rels` + `5` `office_ui/*.{officeUI,exportedUI}` + `6` hostile DTD/entity/limit/RibbonX probes = `118` rows | `118/118` Rust baseline self-checked via `compare-doc` |
| `doc-model` (C2-1 Target) | `doc-model-batch` | `4` golden batch JSONs (`{cells,axes,sheets,skin_layout}_v1.json`) + `55` rows `number-formats-by-number.tsv` + `3` dup-key/version refusal probes = `8` rows | `8/8` Rust baseline (byte-exact round-trip) self-checked via `compare-doc` |
| `doc-open` (C2-2/C2-4 Target) | `doc-open` | ALL `120` workbook fixtures (`89` `.xlsx`, `19` `.xlsm`, `9` `.xlsb`, `2` `.xls`, `1` `.xlam`) + `6` encrypted password negative probes = `126` rows (`120` open_ok, `119` load_ok) | `126/126` Rust baseline self-checked via `compare-doc` |
| `doc-save` (C2-3 Target) | `doc-roundtrip` | `117` `.xlsx`/`.xlsm`/`.xlsb` fixtures (`116` ok) | `117/117` Rust baseline self-checked via `compare-doc` |
| `doc-binary` (C2-4 Target) | `doc-open --formats xlsb,xls` | `11` binary workbooks (`9` `.xlsb` + `2` `.xls`, `11/11` open & load ok) | `11/11` Rust baseline self-checked via `compare-doc` |
| Planted Faults (neg) | `verify-doc-fault-detection` + `compare-doc` | `4` in-driver + `4` file-level mutations (`sha256` 1-char flip, `status`/`open_status` swap, `count`/`sheet_count` off-by-1, dropped row) | `driver=4/4 + file-level=4/4` caught (all exit non-zero) |
| `libdnacalc.a` Purity | manifest DAG + `nm` | `pkg/calc_ffi` transitive deps + `target/blood/libdnacalc.a` symbol table + regular-file check on `pkg/calc_vba_bridge/vendor/lib/libcalcvba_bridge.a` | `0` bridge deps, `0` `bc_ovba_`/`bc_cfb_`/`calcvba` symbols |

---

## Campaign 1 Oracle Corpus Summary (131,925 Total Denominator, 0 Unexpected Failures/Mismatches)

| Corpus | Mode | Passed / Matched | Pinned / Agreed / Deferred | Mismatched / Failed | Denominator |
|---|---|---:|---|---:|---:|
| `x87_excel_ground_truth.tsv` | `Processor::Amd` | 252 | 0 | 0 | 252 |
| `tools/arm-batch/questions.tsv` | `Processor::Amd` | 224 | 0 | 0 | 224 |
| `tools/intel-batch/questions.tsv` | `Amd` + `Intel` | 558 AMD / 558 Intel | 0 | 0 | 558 |
| `calc-func/tests/witnesses/*.json` (288) | `Processor::Amd` | 41,017 (`41,030` w/ pins) | 13 pinned `WEEKNUM` (`fault:NotImplemented`) | 0 | 41,030 |
| `calc-func/tests/captures/` (85 `.xlsx` + 5 `fn4`) | `Processor::Amd` | 82,865 (`75,845` xlsx + `7,020` fn4) | 31 `agreed_rejection`, 260 `not_modeled`, 4,663 `missing_fixture` | 0 | 87,819 |
| `calc-fml/tests/captures/` (3) | `Processor::Amd` | 323 | 0 | 0 | 323 |
| `calc-engine/tests/captures/` (7) | `Processor::Amd` | 1,719 | 0 | 0 | 1,719 |

---

## Stop Hook Timing & Fail-Closed Confirmation

- **`./tools/parity-gate --quick-status --milestone c2-0`:** `~0.12s` wall time (`4/4 PASS`, exit `0`, `338` chars — well within `< 10s` target and `1,500`-char Stop hook window).
- **`./tools/parity-gate --quick-status --milestone chunk5`:** `~4.4s` wall time (`14/14 PASS`, exit `0`, zero Campaign 1 regression).
- **Unimplemented Campaign 2 milestone guard (`--quick-status --milestone c2-1`):** Exits `1` immediately listing missing packages (`calc_xml`, `calc_doc_model`).
- **Read-only oracle integrity:** `git -C /home/antigravity/DnaCalc/DnaCalc status --short` empty; `HEAD == df26904663ca356d8e2217c9f84227b7cc408e0c`.
