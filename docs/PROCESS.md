# BloodCell Development, Verification & Synchronization Process

This document captures the permanent engineering, verification, tooling, and Rust-synchronization process for **DNA Calc — BloodCell Edition** (`DnaCalc/BloodCell`), incorporating every empirical lesson from Campaign 1 (Chunks 0–5 + Deliverables 1–3).

All contributors and autonomous agents working on BloodCell MUST follow this process alongside [`AGENTS.md`](../AGENTS.md) and [`docs/ROADMAP.md`](ROADMAP.md).

---

## 1. Non-Negotiable Quality Bar (Zero Compromise)

Throughput improvements NEVER relax correctness:

1. **Bit-exact Excel parity (`0 ULP`):** Exact IEEE-754 `f64::to_bits()`, `-0.0`, error codes/precedence, coercions, dynamic-array spills, document round-trip fidelity, and recalculation semantics.
2. **Uncached gates (`BLOOD_NO_VERDICT_CACHE=1`):** Every milestone exit gate, verification wave, and Stop Hook runs with `BLOOD_NO_VERDICT_CACHE=1`.
3. **Zero facades / zero `unsafe` in `.blood`:** Pure core packages (`calc_value`, `calc_soft87`, `calc_syntax`, `calc_func`, `calc_fml`, `calc_engine`, `calc_xml`, `calc_doc_model`, `calc_doc`, `calc_host`) keep explicit `caps: []` and zero `ffi`. Isolated C/Rust bridges sit behind narrow Blood `service` boundaries.
4. **Read-only `$DNACALC_ROOT`:** Never modify `$DNACALC_ROOT` (fast-forward pulls only at scheduled sync points). Keep all Cargo build artifacts under `BloodCell/target/`. Never stage `.agents/teamwork/` or `target/`.
5. **Conflict rule:** Where Excel captures prove an upstream Rust bug, BloodCell matches **Excel** and records a minimal reproducer in [`docs/deviations/EXCEL_VS_RUST.md`](deviations/EXCEL_VS_RUST.md).

---

## 2. Campaign & Rust-Synchronization Rhythm

Each campaign follows a clean four-phase sync rhythm so upstream churn never destabilizes in-flight work while long-term parity stays tight:

1. **Campaign Start — Pull & Low-Ceremony Back-Patch:**
   - Fast-forward read-only `$DNACALC_ROOT` to current `origin/master` and record that commit SHA as the **pinned Campaign N oracle SHA**.
   - Diff `git -C "$DNACALC_ROOT" log <prev-synced-sha>..<pinned-sha>` across already-implemented BloodCell crates.
   - Apply upstream deltas via a **low-ceremony sync pass** (direct targeted port + package-scoped tests + single parity-gate pass; no multi-agent ceremony unless a large architectural delta warrants an audit), update [`docs/RUST_SYNC.md`](RUST_SYNC.md), and push a clean sync checkpoint.
2. **Campaign Execution — Pinned Oracle SHA (`CN-0` → `CN-k`):**
   - Keep `$DNACALC_ROOT` strictly pinned at that SHA for the entire campaign.
   - Chunk `CN-0` always lands the differential parity harness extension (Rust oracle driver + Blood driver + package-scoped `parity-gate` mode) and any isolated bridge crate **before** porting feature code.
   - Before writing code for any new package, write `docs/design/<pkg>-audit.md` (Bucket 1 / 2 / 3) and `docs/design/<pkg>-map.md`.
   - Commit and push cleanly at every chunk exit gate.
3. **Campaign End — Full-Stack Resync:**
   - Once all Campaign N chunks are green and pushed, fast-forward `$DNACALC_ROOT` to current `origin/master` and resync the **complete** BloodCell stack (Campaign 1..N) to that latest commit, updating [`docs/RUST_SYNC.md`](RUST_SYNC.md) and `<pkg>-map.md`.
4. **Post-Resync Optimization (Optional, Strictly After Parity + Resync):**
   - Profile only after parity & resync are green, on an idle VM with `blood profile --against` (`ck=verified`) and `@budget(max_heap_allocs: 0)`.

---

## 3. Bounded Verification & Anti-Loop Guardrails

Campaign 1 Chunk 4 proved that unbounded adversarial escalation can burn 9+ iterations without adding proportional signal. The following guardrails are permanent:

1. **Max 2 Adversarial Discovery Iterations per Chunk:**
   - **Iteration 1:** Independent Code Reviewer, Challenger (adversarial fixtures/fuzz/edge cases), and Gate Runner execute in parallel where read-only, with a single serialized build/test owner.
   - **Iteration 2+ (Frozen Corpus):** Freeze the challenger test corpus after Iteration 1. Do NOT invent brand-new chaos suites mid-landing; only re-run the frozen corpus plus targeted regression tests for confirmed failures.
   - Any non-blocking observation or speculative stress idea discovered on Iteration 2+ is logged as a follow-up item rather than blocking the chunk gate.
2. **No Redundant Full-Suite Sweeps Across Verifiers:**
   - Run the heavy full-suite `--milestone` gate **once per verification wave** on an idle VM (with `BLOOD_NO_VERDICT_CACHE=1`).
   - Code Reviewers, Challengers, and Forensic Auditors inspect the verbatim gate output and run **targeted/novel probes** (`blood check`, `blood lint`, targeted `blood test -k ...`, novel C11/differential cases) instead of repeating identical 12-minute full-workspace builds 3× back-to-back.
3. **One-Shot Independent Victory Audit (No Auto-Remediation):**
   - At campaign completion, run the zero-shared-context Independent Victory Audit **once** and report the verbatim verdict and any findings directly to the owner without launching an automatic remediation loop.

---

## 4. Fast Inner Loop vs. Strict Gate Loop

| Phase | Blood Command Pattern | Verdict Cache | Scope | Typical Wall Time |
|---|---|---|---|---|
| **Worker Inner Loop** (active coding & fix iterations) | `blood check --all-errors` → `blood test pkg/<active> --dev --failed -x` → package-scoped `./tools/parity-gate --suite <active>` | **Allowed** (skips unchanged tests automatically) | Active package only | `0.1s – 15s` |
| **Chunk Exit Gate** (`CN-0`..`CN-k`) | `BLOOD_NO_VERDICT_CACHE=1 ./tools/parity-gate --milestone c<N>-<k>` (package-scoped `--release` + paired `--engine vm` + differential suites + `blood lint`) | **Disabled** (`BLOOD_NO_VERDICT_CACHE=1`) | Campaign N packages + affected downstream | `30s – 3 min` |
| **Campaign Sign-Off / Resync Gate** | `BLOOD_NO_VERDICT_CACHE=1 ./tools/parity-gate --milestone <full>` (`--all-reaching --release` + `--engine vm` + `--self-test` + Stop Hook) | **Disabled** (`BLOOD_NO_VERDICT_CACHE=1`) | Entire workspace | `~10–15 min` |

---

## 5. Toolchain, Caching & Process Hygiene Settings

### Blood (`v0.0.27+`)
- **Pinned workspace toolchain:** `workspace.blood` tracks `toolchain: "0.0.27"` (benefiting from `Ffi.archives` `#12066`, 2-/4-shard `Release` tiers `#12107`, bulk-copy constant `Vec` literals `#12030`, and `blood-lint.json` `#11570`).
- **Lint configuration:** Repo root [`blood-lint.json`](../blood-lint.json) configures `{"blood_repo": false, "lexicon": false}` so Blood-internal naming rules do not trigger on Excel/Rust-mirrored public APIs while all correctness/clone/capability lints remain active.
- **Compiler & Linker Tuning:**
  - Install **`lld`** (`ld.lld`) on Linux hosts so `--lto thin` is available for release binaries (`parity_driver`, `libdnacalc.so`, `dnacalc`) and benchmarks.
  - Prefer `BLOOD_TEST_CC=libllvm` when faster on the host (verified empirically via `BLOOD_TEST_PROFILE=1` and `--slowest 10`).
  - Read-only inspectors/reviewers pass `--read-only-store` when running `blood check`/`blood lint`/`blood map` so they never contend on `.blood-cache`.
- **Cache Lock Serialization & Orphan Prevention:**
  - Never run two `blood build` / `blood test` processes concurrently on the same workspace (`.blood-cache` contention).
  - [`tools/parity-gate`](../tools/parity-gate) serializes Blood build/test phases with `flock` (`BLOODCELL_BUILD_LOCK`, default `/tmp/bloodcell-build.lock`) and executes long test suites inside a clean process group with `EXIT`/`INT`/`TERM` trap cleanup so timed-out runs never leave orphan `cohort.bin` zombies behind.

### Rust Oracle & Bridge Crates (`tools/parity-driver-rust`, `tools/bridges/*`)
- **Fast Linking & Shared Caching (Auto-Detected in `tools/parity-gate`):**
  - When `mold` + `clang` are installed on `x86_64` Linux, `tools/parity-gate` automatically sets `CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=clang` and `-C link-arg=-fuse-ld=mold` (2–5× faster linking on multi-crate `calc-doc`/`calc-host` binaries than default linkers), falling back cleanly on macOS/Windows or minimal Linux hosts.
  - When `sccache` is installed, `tools/parity-gate` automatically sets `RUSTC_WRAPPER=sccache` so shared crates (`calc-value`, `calc-func`, `serde`, `encoding_rs`, `calcvba-*`) compile once and are reused across `parity-driver-rust` and Rust bridge `staticlib` crates.
- **Lean Oracle Release Profile:** `tools/parity-driver-rust/Cargo.toml` sets `[profile.release]` with `debug = 0` and `codegen-units = 16` for fast oracle rebuilds with zero behavioral impact.

### Pre-Code Isolation Rule for External Rust Bridges (`CalcVBA`, `CalcForms`)
- Until Campaign 5 implements native Blood replacements, `DnaCalc/CalcVBA` (`calcvba-ovba`, `calcvba-office`) and `DnaCalc/CalcForms` (`calcforms-designer`, `calcforms-formfile`) live strictly behind narrow Blood `service` traits (`OvbaBridge`, `VbaOfficeBridge`, `FormsBridge`).
- Bridge crates (`tools/bridges/*`) compile to per-target native static archives pinned via Blood `v0.0.27`'s `Ffi.archives` inside dedicated bridge packages (`pkg/calc_vba_bridge`, `pkg/calc_forms_bridge`), keeping `pkg/calc_doc` and `pkg/calc_host` 100% pure Blood (`caps: []`, zero `ffi`).
