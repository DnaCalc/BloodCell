# DNA Calc — BloodCell Edition: Differential E2E Test Infrastructure (`TEST_INFRA.md`)

This document specifies the opaque-box, fail-closed end-to-end differential parity
harness used to verify **DNA Calc — BloodCell Edition** (`Blood 0.0.25`) bit-for-bit
against **Excel for Windows** and the compiled **Rust `DnaCalc`** reference oracle.

---

## 1. Truth Hierarchy & Read-Only Oracle Contract

1. **Excel for Windows (Ultimate Ground Truth):** Exact IEEE-754 `f64::to_bits()`
   0-ULP equality, `-0.0` (`0x8000000000000000`) preservation, canonical error codes
   and precedence, coercions, dynamic-array spill geometry, and recalculation /
   volatility / cycle semantics.
2. **Compiled Rust `DnaCalc` (`$DNACALC_ROOT`, Strictly Read-Only):** Live
   executable stand-in oracle linked via a wrapper manifest in
   `target/rust-oracle-manifest/` and built strictly into `target/rust-oracle/`.
   - **Default path resolution:** `--dnacalc-root <PATH>` > `$DNACALC_ROOT` >
     `<repo_root>/../DnaCalc` (cross-platform; zero hardcoded home paths).
   - **Zero-write guarantee:** Neither `./tools/parity-gate` nor
     `parity-driver-rust` ever writes to or runs `cargo` inside `$DNACALC_ROOT`.
3. **BloodCell Edition (System Under Test):** Compiled Blood `0.0.25` packages
   and differential driver (`target/blood/parity_driver`), always executed with
   `BLOOD_NO_VERDICT_CACHE=1`.
4. **Conflict Rule:** Where Excel and Rust agree, BloodCell MUST match both
   `0 ULP`. If an Excel ground-truth capture proves an upstream Rust bug,
   BloodCell matches **Excel** and records a minimal reproducer in
   `docs/deviations/EXCEL_VS_RUST.md`.
5. **Fail-Closed Denominator Accounting:** Every case in every corpus counts in
   the denominator. Missing rows, extra rows, duplicate IDs, malformed JSONL
   lines, empty streams, and unpinned `Fault` values ALL exit non-zero (`1`).

---

## 2. Host CPU Vendor & Numeric Mode Rule

Excel ground-truth witnesses and captures were recorded on **`AuthenticAMD`**
hardware (Ryzen 7 4800H), whereas Linux CI/dev VMs may run on **`GenuineIntel`**
silicon (e.g., Intel Xeon 8581C). Because four x87 transcendental instructions
(`F2XM1`, `FYL2X`, `FPATAN`, `FPTAN`) differ by 1 ULP between AMD and Intel
microarchitectures:

- All AMD-Excel ground-truth runs (`x87`, `arm-batch`, `witnesses`, `captures`,
  and the AMD pass of `intel-batch`) MUST explicitly select **`Processor::Amd`**
  (`NumericMode::Model(ProcessorModel::Amd)`).
- `intel-batch` explicitly runs **both** `Processor::Amd` (558/558 exact vs.
  AMD Excel) and `Processor::Intel` (`557/558` vs. Intel silicon — single
  documented upstream diff on row `87` `=EXP(B1)`:
  `dna_calc_on_intel=3fe9beba0a17700f` vs. `soft_intel=3fe9beba0a17700e`; all
  558 canonical rows are emitted for BloodCell-vs-Rust comparison in both modes).

---

## 3. The Five Shared Excel/Rust Oracle Corpora (131,925 Rows/Formulas)

All datasets are read directly from `$DNACALC_ROOT` (never vendored):

| # | Corpus | Path in `$DNACALC_ROOT` | Mode | Denominator | Rust-vs-Excel Baseline (`77ec2d12ff`) |
|---|---|---|---|---:|---|
| 1A | x87 Transcendental Ground Truth | `crates/calc-func/src/ported/excel_numeric/x87_excel_ground_truth.tsv` | `Processor::Amd` | 252 | `252/252` (`EXP` `139/139`, `LN` `113/113`, `0` failed) |
| 1B-arm | ARM Portability Batch | `tools/arm-batch/questions.tsv` (`answers-amd.tsv`) | `Processor::Amd` | 224 | `224/224` (`0` failed; `answers-amd` `224/224`) |
| 1B-intel | Intel/AMD Vendor Diff Batch | `tools/intel-batch/questions.tsv` (`answers-amd.tsv`) | `Amd` + `Intel` | 558 | AMD `558/558` (`last-bit` `222/222`, `ordinary` `336/336`); Intel `557/558` (row `87` `EXP`; all `558` rows emitted) |
| 2 | Function Witness Suite | `crates/calc-func/tests/witnesses/*.json` (288 files) | `Processor::Amd` | 41,030 | `41,017` Excel-matched + `13` pinned `WEEKNUM` (`fault:NotImplemented`) = `41,030/41,030`, `0` unexpected fails |
| 3 | Function Capture Suite | `crates/calc-func/tests/captures/` (90 files) | `Processor::Amd` | 87,819 | `82,865` matched + `31` `agreed_rejection` + `260` `not_modeled` + `4,663` `missing_fixture`, **`0` mismatched** |
| 4 | Formula Capture Suite | `crates/calc-fml/tests/captures/` (3 files) | `Processor::Amd` | 323 | `323/323` (`0` mismatched) |
| 5 | Engine Capture Suite | `crates/calc-engine/tests/captures/` (7 files) | `Processor::Amd` | 1,719 | `1,719/1,719` (`0` mismatched) |

### Corpus Breakdown & Upstream Nuances

- **`calc-func` Captures (`87,819` denominator = 85 `.xlsx`-backed + 5 `fn4_questions` synthetic):**
  - **85 `.xlsx`-backed captures (`75,876` formulas):** `75,845` matched + `31`
    `agreed_rejection` (`dcztvv_r23`: 1, `fn2_questions`: 7, `hjd`: 5,
    `jnt_aggregate_arrays`: 18) = **`75,876 / 75,876` (100.0%, `0` mismatched,
    `0` `not_modeled`)**. Per-section captures (`catalogue/oracle.xlsx` 25
    sections, `jnt/oracle.xlsx` 12 sections) are grouped by
    `(fixture_path, excel_version, locale, clock, file, application)` so each
    workbook opens and recalculates once per environment group.
  - **5 `fn4_questions` synthetic captures (`11,943` formulas, no `.xlsx` on disk):**
    `7,020` matched (`0` mismatched) + `260` `not_modeled` (`20` `WEEKNUM` sheets
    × 13 cells in `functions-fn4-date-domain.capture.json`) + `4,663`
    `missing_fixture` (`259` sheets referencing unrecorded `A1`/`B1`/`A1:A4`/
    `B1:B4` constants). Synthetic sheets are saved to in-memory `.xlsx` and
    reopened at `revision == 0` so `calc_verdict::judge` validates cleanly.
  - **Per-capture `ExcelVersion`:** 96 of the 100 `.capture.json` files were
    captured on Excel build `16.0.20527.*` (`ExcelVersion(2610)`), prior to build
    `20729`'s `FIELDVALUE` error-propagation change (`ExcelVersion(2612)`). Both
    `captures` and `export-model` preserve per-capture `excel_version` /
    `excel_build`.
- **Witness Pinned & Duplicate-ID Handling:**
  - The 13 pinned `WEEKNUM` witness diffs are read directly from the
    authoritative `"calc_func"` field in `$DNACALC_ROOT/crates/calc-func/tests/witnesses/*.json`
    (never copied from actual output). `--self-test` verifies BOTH:
    1. `parity_driver compare-paired --allow-pinned` exits `0` (`41,017` passed +
       `13` `pinned_matched` = `41,030`, `failed=0`).
    2. `parity_driver compare-paired` **without** `--allow-pinned` exits
       **non-zero** (`passed=41,017`, `failed=13`), proving the strict comparator
       rejects `Fault` rows.
  - Upstream `IMCONJUGATE.json`, `IMPRODUCT.json`, and `IMSUM.json` each contain
    two distinct test inputs (`0x0010000000000000` and `0x0010000000000001`)
    sharing the same `id` string (`complex-format-<FN>-normal-limit-pos0`).
    Deterministic occurrence-index disambiguation (`#<k>` for `k >= 1`) preserves
    all `41,030` rows with `duplicate_ids=0` and zero dropped cases.

---

## 4. Canonical Wire JSONL Schema & `ModelRoot` Export Protocol

### Canonical `WireVal` Encoding (Shared by Rust & BloodCell Drivers)

| Type | Canonical Wire JSON | Rules |
|---|---|---|
| Number | `{"t":"n","bits":"<16-lower-hex>"}` | Exact IEEE-754 `f64::to_bits()`, strict 16 lowercase hex chars; distinguishes `-0.0` (`8000000000000000`) from `+0.0` (`0000000000000000`) |
| Bool | `{"t":"b","v":true\|false}` | Exact logical value |
| Text | `{"t":"s","v":"..."}` | Optional `"u16":[...]` array included ONLY when unpaired UTF-16 surrogates exist |
| Empty | `{"t":"e"}` | Blank cell |
| Error | `{"t":"err","code":"#DIV/0!"}` | Exact canonical Excel error spelling (`#NULL!`, `#DIV/0!`, `#VALUE!`, `#REF!`, `#NAME?`, `#NUM!`, `#N/A`, `#BUSY!`, `#GETTING_DATA`, `#SPILL!`, `#CALC!`, `#FIELD!`, `#BLOCKED!`, `#CONNECT!`) |
| Array | `{"t":"arr","r":<rows>,"c":<cols>,"cells":[...]}` | Row-major; `r * c == len(cells)` checked against overflow |
| Fault | `{"t":"fault","kind":"..."}` | Always fails strict comparison unless explicitly matched via `--allow-pinned` / `--allow-fault-match` |

### Row Schemas
- **Single-value (`EvalRow`):** `{"id":"...","value":<WireVal>,"trace":{...}?}`
- **Paired (`WireRecord` / `PairedRow`):**
  `{"id":"...","suite":"...","expected":<WireVal>,"actual":<WireVal>,"status":"pass"|"fail"|"pinned_diff"|"missing_fixture","detail":"...","pinned":<WireVal>?,"expected_trace":{...}?,"actual_trace":{...}?}`

### `ModelRoot` Snapshot Export Protocol (`export-model` -> `validate-model`)
Because Campaign 1 implements the core calculation stack without `calc-doc`
(`.xlsx` OOXML parsing), `parity-driver-rust export-model` exports any
`.capture.json` workbook (or entire crate) to a self-contained JSONL `ModelRoot`
snapshot containing typed records:
- `workbook` (`recalc_context`, `clock_bits`, `excel_version`, `excel_build`,
  `date_system`, `calc_mode`, `iterative_calc`, `precision_as_displayed`, locale)
- `sheet`, `cell` (literal `WireVal` or formula `{"t":"f", ...}`), `array`,
  `data_table`, `defined_name`, `table`, `hidden_row`, `unloaded_cell`,
  `external_book`, and `target` (cell address + expected Excel observation).

`target/blood/parity_driver validate-model <path.jsonl>` strictly validates the
exported schema. `--self-test` round-trips 3 representative captures across all
3 crates (`calc-func/hjd`, `calc-fml/dc_51ka`, `calc-engine/dc_10y_iteration`).

---

## 5. Planted Fault Negative Checks (Anti-Facade Proof)

Every `--self-test` run proves the comparator cannot silently pass broken code
via **both** an in-driver probe suite AND **4 independent file-level negative
checks** against `target/blood/parity_driver compare --expected <exp> --actual <mut>`:

1. **1-ULP LSB Flip:** Flip bit 0 (`bits ^ 1`) on row 1 of real `x87` output ->
   MUST exit non-zero (`failed >= 1`).
2. **`-0.0` Sign Drop:** Mutate `8000000000000000` -> `0000000000000000` ->
   MUST exit non-zero (`failed >= 1`).
3. **Error-Code Swap:** Mutate `#DIV/0!` -> `#NUM!` ->
   MUST exit non-zero (`failed >= 1`).
4. **Missing/Omitted Row:** Drop 1 row from the real 252-row `x87` actual stream
   -> MUST exit non-zero (`missing >= 1`).

If ANY planted fault exits `0`, `--self-test` fails immediately (exit `1`).

---

## 6. CLI Reference & Stop Hook Contract

### `./tools/parity-gate`
Automatically prepends `~/.blood/bin`, `/home/antigravity/.blood/bin` (if
present), `/opt/cargo/bin` (if present), and `~/.cargo/bin` (if present) to
`PATH`, always exports `BLOOD_NO_VERDICT_CACHE=1`, and incrementally builds
`target/rust-oracle/release/parity-driver-rust` and `target/blood/parity_driver`
only when sources/manifests are newer than the compiled binaries.

```bash
# Full Chunk 0 self-test (Blood workspace + all 5 corpora + export-model + planted faults)
./tools/parity-gate --self-test

# Record verified Rust-vs-Excel baseline SHA, date, and verbatim counts into docs/RUST_SYNC.md
./tools/parity-gate --record-baseline

# Fast (<10s, hard limit <25s) milestone status check used by the Stop hook
./tools/parity-gate --quick-status --milestone current
./tools/parity-gate --quick-status --milestone chunk0

# Run a full milestone gate or individual oracle suite uncached
./tools/parity-gate --milestone chunk0
./tools/parity-gate --suite <x87|arm|intel|witnesses|func-captures|fml-captures|engine-captures|ffi|all>

# Override DnaCalc checkout path or force driver rebuild
./tools/parity-gate --dnacalc-root /path/to/DnaCalc --rebuild --self-test
```

### Direct Driver CLIs
- **Rust Oracle (`target/rust-oracle/release/parity-driver-rust`):**
  `x87`, `arm-batch`, `intel-batch [--processor amd|intel|both]`,
  `witnesses [--file NAME] [--limit N]`,
  `captures --crate func|fml|engine|all [--filter SUBSTR]`,
  `export-model --capture PATH [--out PATH] | --crate ... [--out-dir DIR]`.
  Common flags: `--dnacalc-root PATH`, `--emit-jsonl PATH|-`, `--summary-json PATH`.
- **BloodCell Driver (`target/blood/parity_driver`):**
  `version`, `compare --expected P --actual P [--max-diffs N] [--allow-fault-match]`,
  `compare-paired P [--allow-pinned] [--allow-fault-match] [--max-diffs N]`,
  `verify-fault-detection --baseline P`, `validate-model P`.
  (Chunk 1–4 evaluation subcommands `x87`, `arm-batch`, `intel-batch`,
  `witnesses`, `captures` exit `2` in Chunk 0 until those packages land.)

### Stop Hook Contract (`tools/parity-stop-hook.sh` & `.agents/hooks.json`)
- Configured in `.agents/hooks.json` with a **25-second timeout**.
- Sets `BLOOD_NO_VERDICT_CACHE=1` and runs
  `./tools/parity-gate --quick-status --milestone "${BLOODCELL_ACTIVE_MILESTONE:-current}"`.
- `current` reads `.parity-milestone` at the repo root (default `chunk0`),
  tracking the highest completed milestone so read-only Explorers/Critics on
  Chunk N+1 are never blocked while any regression in completed milestones
  blocks immediately.
- On non-zero exit, the hook emits a JSON `{"decision":"block","reason":...}`
  containing the **last 1,500 characters** of `--quick-status` output; therefore
  `./tools/parity-gate --quick-status` keeps its entire summary table and
  failure lines strictly inside the trailing 1,500 characters.
- Escape hatch for intentional checkpoints: `touch .parity-pause-ok` (remove
  before resuming normal work).
