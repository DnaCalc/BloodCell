# E2E Differential Parity Suite Readiness Signal (`TEST_READY.md`)

**Status:** READY (Chunk 0 Exit Gate Verified)
**Edition:** `DNA Calc — BloodCell Edition` (Blood `0.0.25`)
**Synced Rust `DnaCalc` Commit:** `77ec2d12ff138f566a396ca492e795b833f336f1` (`2026-12-27T11:19:13Z`, strictly read-only)
**Active Milestone (`.parity-milestone`):** `chunk0`
**Architecture Reference:** [`TEST_INFRA.md`](TEST_INFRA.md)

---

## Exact Commands to Run

```bash
export PATH="$HOME/.blood/bin:$PATH"
export BLOOD_NO_VERDICT_CACHE=1

# Full Chunk 0 self-test (Blood workspace + all 5 oracle corpora + export-model + planted faults)
./tools/parity-gate --self-test

# Re-record verified Rust-vs-Excel baseline into docs/RUST_SYNC.md
./tools/parity-gate --record-baseline

# Fast Stop-hook gate (< 2s real; 25s hard limit in .agents/hooks.json)
./tools/parity-gate --quick-status --milestone current
bash ./tools/parity-stop-hook.sh

# Individual suites (uncached)
./tools/parity-gate --suite <x87|arm|intel|witnesses|fml-captures|engine-captures|func-captures|all>
```

---

## Verbatim `--self-test` Baseline Output (12/12 PASS, `BLOOD_NO_VERDICT_CACHE=1`)

```text
=== BloodCell Parity Gate --self-test ===
  [PASS] blood check                    ok: check [0.01s]
  [PASS] blood lint                     ok: 0 lint findings [0.11s]
  [PASS] blood test                     ok listed=0 picked=13 executed=13 passed=13 failed=0 skipped=0 refused=0 [0.73s]
  [PASS] x87 (AMD)                      252/252 (EXP=139/139, LN=113/113, failed=0) + blood cmp 252/252 [0.01s]
  [PASS] arm-batch (AMD)                224/224 (failed=0, answers-amd=224/224) + blood cmp 224/224 [0.03s]
  [PASS] intel-batch (AMD+Intel)        AMD=558/558 (lb=222/222, ord=336/336); Intel=557/558 (row 87 EXP) + blood cmp AMD 558/558 [0.26s]
  [PASS] witnesses (288 files)          excel=41017/41030 +pinned=13(WEEKNUM) unexp=0 + blood cmp(allow=0,strict=fail/13) [1.05s]
  [PASS] captures[fml]                  323/323 (mm=0) + blood cmp 323/323 [0.03s]
  [PASS] captures[engine]               1719/1719 (mm=0) + blood cmp 1719/1719 [0.12s]
  [PASS] captures[func]                 denom=87819 matched=82865 mm=0 agreed_rej=31 nm=260 mf=4663 (85 xlsx: 75876/75876; 5 fn4: 7020+260+4663) [17.82s]
  [PASS] export-model -> validate-model 3/3 snapshots valid (hjd, dc_51ka, dc_10y_iteration) [0.03s]
  [PASS] planted faults (neg)           driver=4/4 + file-level=4/4 caught (1-ULP, -0.0, err-swap, missing-row) [0.03s]
RESULT: PASS (12/12 checks, BLOOD_NO_VERDICT_CACHE=1, 20.38s)
```

### Oracle Corpus Summary (131,925 Total Denominator, 0 Unexpected Failures/Mismatches)

| Corpus | Mode | Passed / Matched | Pinned / Agreed / Deferred | Mismatched / Failed | Denominator |
|---|---|---:|---|---:|---:|
| `x87_excel_ground_truth.tsv` | `Processor::Amd` | 252 | 0 | 0 | 252 |
| `tools/arm-batch/questions.tsv` | `Processor::Amd` | 224 | 0 | 0 | 224 |
| `tools/intel-batch/questions.tsv` | `Amd` (+ `Intel`) | 558 AMD (`557` Intel vs silicon) | Row `87` `EXP` upstream Intel diff (558 emitted) | 0 (AMD) | 558 |
| `calc-func/tests/witnesses/*.json` (288) | `Processor::Amd` | 41,017 (`41,030` w/ pins) | 13 pinned `WEEKNUM` (`fault:NotImplemented`) | 0 | 41,030 |
| `calc-func/tests/captures/` (85 `.xlsx` + 5 `fn4`) | `Processor::Amd` | 82,865 (`75,845` xlsx + `7,020` fn4) | 31 `agreed_rejection`, 260 `not_modeled`, 4,663 `missing_fixture` | 0 | 87,819 |
| `calc-fml/tests/captures/` (3) | `Processor::Amd` | 323 | 0 | 0 | 323 |
| `calc-engine/tests/captures/` (7) | `Processor::Amd` | 1,719 | 0 | 0 | 1,719 |

---

## Stop Hook Timing & Fail-Closed Confirmation

- **`./tools/parity-gate --quick-status --milestone current` (`chunk0`):** `1.10s` wall time (`8/8 PASS`, exit `0`, entire summary `810` chars — well within the trailing 1,500-char Stop hook window).
- **`bash ./tools/parity-stop-hook.sh`:** `< 1.5s` wall time (exit `0`, well inside the `25s` timeout in `.agents/hooks.json`).
- **Unimplemented milestone guard (`--quick-status --milestone chunk1`):** Exits `1` immediately (`0.00s`) listing missing Chunk 1 packages (`calc_value`, `calc_soft87`, `calc_x87_hw`, `calc_syntax`).
- **Read-only oracle integrity:** `git -C ../DnaCalc status --short` clean; `../DnaCalc/target` absent.
