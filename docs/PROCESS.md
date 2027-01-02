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
4. **Mandatory Post-Major-Area Introspection & Process/Performance Tweaking Round:**
   - After **every** major work area completes (e.g., full-stack Rust resync, Campaign 2 completion, Campaign 3 completion, etc.), perform a short data-backed introspection round: inspect agent/test logs, wall-clock bottlenecks, redundant test executions against unchanged code, and Blood/Rust compiler/tooling flags. Apply concrete throughput and performance tweaks with zero quality compromise, and record permanent lessons in this document before starting the next major work area.
5. **Post-Resync Performance Optimization (Optional, Strictly After Parity + Resync):**
   - Profile only after parity & resync are green, on an idle VM with `blood profile --against` (`ck=verified`) and `@budget(max_heap_allocs: 0)`.

---

## 3. Bounded Verification & Anti-Loop Guardrails

Campaign 1 Chunk 4 and Campaign 2 Chunks C2-0..C2-3 proved that unbounded adversarial escalation, mid-chunk test churn, and redundant serial verification waves burn substantial time without adding signal. The following guardrails are permanent:

1. **Bulk-Edit-First, Test-After Discipline (Do Not Waste Time Testing Mid-Chunk):**
   - While authoring bulk feature code or applying bulk Rust-sync edits across waves, **do NOT run full or unrelated test suites mid-chunk** unless the specific test area is directly affected by an uncertain design question.
   - Keep `blood check --all-errors` (fast incremental typechecking) and `blood lint pkg/<active>` clean during bulk authoring; **defer consolidated test-and-fix execution until the bulk changes for the chunk/sync are in place**.
2. **Programmatic First-Pass Critic Audits (0 Forward Cross-Wave Edges):**
   - Before parallel implementation workers start coding any multi-wave package, run a programmatic cross-wave symbol dependency check confirming **`0` forward cross-wave symbol edges** (every wave compiles cleanly on its own) and pin inter-worker contracts up front in `docs/design/<pkg>-audit.md` and `docs/design/<pkg>-map.md`.
3. **Max 2 Adversarial Discovery Iterations per Chunk:**
   - **Iteration 1:** Execute Phase C verification in **one parallel Wave C1** — Gate Reviewer (sole serialized `blood test` owner running the single authoritative uncached `--milestone` gate), read-only Code Reviewer (`--read-only-store`), and read-only Challengers (probing pre-built `target/blood/parity_driver` and `target/rust-oracle/release/parity-driver-rust` without touching `.blood-cache`) — followed by the **Non-Skippable Forensic Auditor**.
   - **Iteration 2+ (Frozen Corpus):** Freeze the challenger test corpus after Iteration 1. Do NOT invent brand-new chaos suites mid-landing; only re-run the frozen corpus plus targeted regression tests for confirmed failures.
   - Any non-blocking observation or speculative stress idea discovered on Iteration 2+ is logged as a follow-up item rather than blocking the chunk gate.
4. **Single Authoritative Uncached Gate per Wave & Scoped Regression Skipping:**
   - Run the heavy uncached `--milestone` gate **ONCE per verification wave** via the Gate Reviewer (`BLOOD_NO_VERDICT_CACHE=1`).
   - **Skip redundant out-of-scope regressions:** Skip Campaign 1 (`--milestone chunk5` / `--suite ffi`) and `--self-test` re-runs whenever `git diff --name-only` proves zero touched files in those scopes (Campaign 1 crates or `parity-gate --self-test` paths).
   - **Lean Phase D commit:** After bumping `.parity-milestone` on a green gate, Phase D runs ONLY `tools/parity-stop-hook.sh` (fast `--quick-status` `< 10s`, `< 1,500` chars) before committing and pushing — never repeating the full uncached `--milestone` run that the Gate Reviewer just proved.
   - Code Reviewers, Challengers, and Forensic Auditors inspect the verbatim gate output and run **targeted/novel probes** (`blood check --read-only-store`, `blood lint`, targeted `blood test -k ...`, novel differential/hostile cases) instead of repeating identical full-workspace builds back-to-back.
5. **Warm Wave Barrier Holder (Zero Cold Barrier Spawns):**
   - Within each implementation wave, designate **one warm worker** to hold open before writing its final `handoff.md` and run `blood check` + `blood lint` (and `--dev` tests ONLY once bulk edits for the chunk/sync are complete, or on directly affected tests) once all peer workers finish their source-only writes — avoiding cold-spawning a fresh barrier subagent while still **never reusing any subagent after it delivers its final handoff**.
6. **One-Shot Independent Victory Audit (No Auto-Remediation):**
   - At campaign completion, run the zero-shared-context Independent Victory Audit **once** and report the verbatim verdict and any findings directly to the owner without launching an automatic remediation loop.

---

## 4. Fast Inner Loop vs. Strict Gate Loop

| Phase | Blood Command Pattern | Verdict Cache | Scope | Typical Wall Time |
|---|---|---|---|---|
| **Bulk Authoring / Bulk Sync Waves** (writing code across modules before chunk completion) | `blood check pkg/<active> --all-errors` → `blood lint pkg/<active>` *(skip test execution mid-wave unless a specific test area is directly affected)* | **Allowed (ON)** | Active package closure only (`v0.0.29+` scoped store heads) | `0.1s – 3s` |
| **Post-Bulk Consolidated Test & Fix Pass** (once bulk changes for the chunk/sync are in place) | `blood test pkg/<active> --dev --failed -x` → package-scoped `./tools/parity-gate --suite <active>` / `--quick-status` | **Allowed (ON)** — skips unchanged tests automatically; `--release` + `BLOOD_NO_VERDICT_CACHE=1` reserved for the final Exit Gate | Affected package(s) only | `5s – 30s` |
| **Chunk Exit Gate** (`CN-0`..`CN-k`, run ONCE via Phase C Gate Reviewer) | `BLOOD_NO_VERDICT_CACHE=1 ./tools/parity-gate --milestone c<N>-<k>` (package-scoped `--release` + paired `--engine vm` + differential suites + `blood lint`) | **Disabled** (`BLOOD_NO_VERDICT_CACHE=1`) | Campaign N packages + affected downstream (skip untouched Campaign 1 / `--self-test` if `git diff --name-only` proves 0 touched files in scope) | `30s – 3 min` |
| **Phase D Commit Hook** (after bumping `.parity-milestone`) | `./tools/parity-stop-hook.sh` (`--quick-status --milestone current`) | **Disabled** (`BLOOD_NO_VERDICT_CACHE=1`) | Fast differential Stop-hook sanity check | `< 10s` (`< 1,500` chars) |
| **Campaign Sign-Off / Full-Stack Resync Gate** | `BLOOD_NO_VERDICT_CACHE=1 ./tools/parity-gate --milestone <full>` (`--all-reaching --release` + `--engine vm` + `--self-test` + Stop Hook) | **Disabled** (`BLOOD_NO_VERDICT_CACHE=1`) | Entire workspace | `~3–10 min` |

---

## 5. Toolchain, Caching & Process Hygiene Settings

### Blood (`v0.0.30+`)
- **Pinned workspace toolchain:** `workspace.blood` tracks `toolchain: "0.0.30"` (benefiting from `v0.0.27`'s 2-/4-shard `Release` tiers `#12107`, bulk-copy constant `Vec` literals `#12030`, `blood-lint.json` `#11570`, `v0.0.28`'s fast test selection `#12427` & single-block `provide { std.Unsafe, ... }` `#12323`, `v0.0.29`'s per-package scoped `blood check`/`test`/`build` store heads `#13072`/`#13233`/`#13370` & `Ffi.links` `#12371`, and `v0.0.30`'s layout-consistent staged builds).
- **Lint configuration:** Repo root [`blood-lint.json`](../blood-lint.json) configures `{"blood_repo": false, "lexicon": false}` so Blood-internal naming rules do not trigger on Excel/Rust-mirrored public APIs while all correctness/clone/capability lints remain active.
- **Compiler & Linker Tuning:**
  - Install **`lld`** (`ld.lld`) on Linux hosts so `--lto thin` is available for release binaries (`parity_driver`, `libdnacalc.so`, `dnacalc`) and benchmarks.
  - Prefer `BLOOD_TEST_CC=libllvm` when faster on the host (verified empirically via `BLOOD_TEST_PROFILE=1` and `--slowest 10`).
  - Read-only inspectors/reviewers pass `--read-only-store` when running `blood check`/`blood lint`/`blood map` so they run safely in parallel with the single Wave C1 Gate Reviewer without contending on `.blood-cache`.
- **Cache Lock Serialization & Orphan Prevention (`flock -o` Standard Across All Worktrees):**
  - **Unlocked parallel work:** Source-file authoring, Pre-Code Audits, Critic reviews, scoped `blood check pkg/<active> --all-errors`, `blood lint pkg/<active>`, and read-only `--read-only-store` inspections run concurrently across worktrees (each worktree owns an isolated `.blood-cache/` and `target/`). Never run two `blood build` / `blood test` processes concurrently on the same workspace (parallel workers perform source-only edits while the designated warm barrier holder runs the wave's check/barrier; in Phase C Wave C1, only the Gate Reviewer runs `blood test`).
  - **Mandatory `flock -o` serialization for ALL heavy builds, tests, and wrapped gates across ALL worktrees:** Every heavy `blood build --release`, `blood test`, `cargo build --release`, `cargo test`, and wrapped `./tools/parity-gate` invocation in any worktree MUST hold `/tmp/bloodcell-build.lock` using **`flock -o`** (`--close`, which closes the lock FD before exec'ing the child):
    ```bash
    # Heavy Blood or Cargo build/test in any worktree:
    flock -o /tmp/bloodcell-build.lock bash -c 'export PATH="/home/antigravity/.blood/bin:$PATH" && blood test pkg/<active> --release'
    flock -o /tmp/bloodcell-build.lock bash -c 'RUSTC_WRAPPER=sccache cargo build --release'

    # Wrapped ./tools/parity-gate (export BLOODCELL_BUILD_LOCK_HELD=1 to prevent nested flock deadlock):
    flock -o /tmp/bloodcell-build.lock bash -c 'export PATH="/home/antigravity/.blood/bin:$PATH" BLOOD_NO_VERDICT_CACHE=1 BLOODCELL_BUILD_LOCK_HELD=1 && ./tools/parity-gate --milestone <ms>'
    ```
  - **Why `-o` + `FD_CLOEXEC` + `BLOODCELL_BUILD_LOCK_HELD=1` are mandatory:**
    1. Plain `flock /tmp/bloodcell-build.lock ...` (without `-o`) leaves the lock FD open across `exec()`, allowing background child daemons such as `sccache` to inherit `/tmp/bloodcell-build.lock` and hold the global build lock indefinitely after the command exits. Always pass **`flock -o`**.
    2. [`tools/parity-gate`](../tools/parity-gate) opens `BLOODCELL_BUILD_LOCK` (default `/tmp/bloodcell-build.lock`) with `O_CLOEXEC` + `fcntl.FD_CLOEXEC` inside `_blood_build_lock()` so child processes and background daemons spawned by `parity-gate` never inherit the lock FD, and executes long test suites inside a clean process group with Linux `PR_SET_PDEATHSIG` + `EXIT`/`INT`/`TERM` trap cleanup so timed-out runs never leave orphan `cohort.bin` zombies behind.
    3. When `./tools/parity-gate` is invoked unwrapped (default), `_blood_build_lock()` acquires `fcntl.flock(fd, LOCK_EX)` unconditionally around `blood build`/`blood test`. When wrapped inside an outer `flock -o /tmp/bloodcell-build.lock`, callers MUST export **`BLOODCELL_BUILD_LOCK_HELD=1`** so `_blood_build_lock()` yields cleanly instead of self-deadlocking on a re-entrant `flock(LOCK_EX)` against its own parent `flock`.

### Rust Oracle & Bridge Crates (`tools/parity-driver-rust`, `tools/bridges/*`)
- **Fast Linking & Shared Caching (Auto-Detected in `tools/parity-gate`):**
  - When `mold` + `clang` are installed on `x86_64` Linux, `tools/parity-gate` automatically sets `CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=clang` and `-C link-arg=-fuse-ld=mold` (2–5× faster linking on multi-crate `calc-doc`/`calc-host` binaries than default linkers), falling back cleanly on macOS/Windows or minimal Linux hosts.
  - When `sccache` is installed, `tools/parity-gate` automatically sets `RUSTC_WRAPPER=sccache` so shared crates (`calc-value`, `calc-func`, `serde`, `encoding_rs`, `calcvba-*`) compile once and are reused across `parity-driver-rust` and Rust bridge `staticlib` crates.
- **Lean Oracle Release Profile:** `tools/parity-driver-rust/Cargo.toml` sets `[profile.release]` with `debug = 0` and `codegen-units = 16` for fast oracle rebuilds with zero behavioral impact.

### Pre-Code Isolation Rule for External Rust Bridges (`CalcVBA`, `CalcForms`)
- Until pure-Blood replacements integrate cleanly (starting with `DnaCalc/BloodBasic`'s `pkg/vba_ovba` replacing `calcvba-ovba` in Campaign 2, and `vba_manifest`/`vba_office`/`vba_automation` + native `CalcForms` in Campaign 5), external Rust bridges (`calcvba-ovba`, `calcvba-office`, `calcforms-designer`, `calcforms-formfile`) live strictly behind narrow Blood `service` traits (`OvbaBridge`, `VbaOfficeBridge`, `FormsBridge`) in pure `caps: []` API packages (`pkg/calc_ovba_api`, `pkg/calc_vba_office_api`, `pkg/calc_forms_api`).
- Bridge crates (`tools/bridges/*`) compile to per-target native static archives linked inside dedicated bridge packages (`pkg/calc_vba_bridge`, `pkg/calc_vba_office_bridge`, `pkg/calc_forms_bridge`), keeping `pkg/calc_doc` and `pkg/calc_host` 100% pure Blood (`caps: []`, zero `ffi`).

---

## 6. Introspection Round #1 Findings (Run 6 + WA1b + 3-Worktree Merge Cascade)

Completed `2027-01-02` following Work Area 1b (Full-Stack Rust Resync `df269046 → a9b172f4`) and the 3-worktree serialized merge cascade on `main` (`Blood v0.0.30`):

1. **Disjoint 3-Worktree Package Ownership Achieved `0` Code Glue Edits:**
   - Merging WA1b (`f91fd46`, `51/51` uncached checks PASS in `633.48s`: `23/23` `chunk5` + `13/13` `c2-3` + `15/15` `--self-test`, `0` diffs) + Track B Campaign 3 Phase B1 (`c89ce61`, `84/84` uncached `--release` PASS, 9 packages + 2 symbol-localized Rust bridges) + Track C Campaign 4 Phase C1 (`4fa6057`, `123/123` uncached `--release` PASS, 5 pure packages) across **28 Blood `v0.0.30` workspace packages** required **`0` code glue edits** (only a trivial additive `workspace.blood` merge resolution).
2. **Unlocked Parallel Authoring + Scoped Check/Lint + Serialized `flock -o` Heavy Builds Prevented OOM & Cache Thrash:**
   - Running concurrent source-only authoring and fast scoped `blood check` / `blood lint` across all 3 worktrees while serializing heavy `blood build --release` / `blood test` / `cargo build --release` / `./tools/parity-gate` jobs behind `/tmp/bloodcell-build.lock` kept the 4-vCPU / 15 GiB RAM host completely free of OOM kills and `.blood-cache` lock thrash.
3. **Permanent Lock Hygiene Fix (`flock -o` + `FD_CLOEXEC` + `BLOODCELL_BUILD_LOCK_HELD=1`):**
   - Run 6 Track B caught that plain `flock /tmp/bloodcell-build.lock ...` allowed the background `sccache` daemon to inherit the lock FD and hold `/tmp/bloodcell-build.lock` indefinitely; `reviewer_wa1_gate_r7` subsequently caught a deterministic self-deadlock when wrapping `./tools/parity-gate` in `flock -o /tmp/bloodcell-build.lock` because `_blood_build_lock()` re-opened and re-locked the same path.
   - Standardizing `flock -o /tmp/bloodcell-build.lock bash -c '...'` everywhere, setting `O_CLOEXEC` + `fcntl.FD_CLOEXEC` inside `tools/parity-gate` `_blood_build_lock()`, and adding the explicit `BLOODCELL_BUILD_LOCK_HELD=1` outer-lock re-entrancy guard (while leaving default unwrapped locking unconditional) permanently eliminates both `sccache` lock leaks and nested-`flock` self-deadlocks.

