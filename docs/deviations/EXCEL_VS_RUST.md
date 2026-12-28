# Excel vs. Rust `DnaCalc` Deviations Log

Per [`AGENTS.md`](../../AGENTS.md) §1 Rule 4 (*Conflict rule*): where Excel captures and Rust `DnaCalc` agree, BloodCell matches both bit-for-bit (`0 ULP`). Where Excel ground truth proves an upstream bug in Rust `DnaCalc`, BloodCell matches **Excel** and records a minimal reproducer here so it can be fixed upstream in Rust as well.

---

## 1. `calc-fml`: `convert_notation` (`R1C1 -> A1`) fails to convert R1C1 trim-ranges with relative offsets

- **Discovered:** 2026-12-27 (Chunk 3 `calc_fml`, `calc_fml.vdiff_a1_r1c1_roundtrip` via `pkg/verify` `verify.compare` automatic shrink in 102 replays, replay token `bt1_23_vdiff_a1_r1c1_roundtrip_12195008740892188865_0_1_0_2_0_1_z10`).
- **Synced Rust SHA:** `77ec2d12ff138f566a396ca492e795b833f336f1`
- **Upstream Rust Location:** `crates/calc-fml/src/reference/transform.rs:1508-1515`
- **BloodCell Location:** `pkg/calc_fml/ref_transform.blood:3044-3069`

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

In `crates/calc-fml/src/reference/transform.rs:1508-1515`:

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
