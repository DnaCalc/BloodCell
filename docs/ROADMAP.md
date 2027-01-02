# DNA Calc — BloodCell Edition: Multi-Campaign Roadmap & Campaign 2 Dependency Audit

**Edition:** `DNA Calc — BloodCell Edition` (`DnaCalc/BloodCell`, MIT, Blood `v0.0.30`)  
**Synced Rust Oracle (`$DNACALC_ROOT`, strictly read-only):** `DnaCalc/DnaCalc` @ `a9b172f498785559a47d425cad347145cf8f7a57` *(Work Area 1b Full-Stack Resync; `CalcVBA` @ `8f658e997e963073a7bb6821623e1382539bc5af`, `CalcForms` @ `1a38c09ebfa8c53434222df1e7d23f168768550f`)*  
**Pure-Blood VBA Companion (`../BloodBasic`, strictly read-only):** `DnaCalc/BloodBasic` @ `430d04ec23ff8ab17f77b4fa347167ad4b6ff247` (`pkg/vba_ovba` 52/52 SHA-256 parity vs. `calcvba-ovba@8f658e9`)  
**Last Updated:** 2027-01-02

---

## 1. Five-Campaign Master Roadmap

Per owner direction (`2026-12-30`, updated `2027-01-02T11:30Z`), **Skin, Rendering & Apps** is sequenced **ahead of** **VBA, Forms & Add-ins** so a complete, usable, branded **DNA Calc — BloodCell Edition** application ships earlier. For VBA, BloodCell will **integrate `DnaCalc/BloodBasic`** (already delivering pure-Blood `pkg/vba_ovba` @ `430d04e` for immediate Campaign 2 integration to replace `libcalcvba_bridge.a` on `calc_doc`'s default path and unblock `wasm32`, and integrating `vba_manifest` + `vba_office` + `vba_automation` in Campaign 5 as they land upstream) rather than re-implementing `CalcVBA` from scratch inside BloodCell. Upstream Rust `calcvba-office` and `CalcForms` remain isolated behind narrow Blood `service` / C-ABI bridge layers until Campaign 5 retires them.

| Campaign | Scope & BloodCell Packages | Rust `DnaCalc` Equivalents (`a9b172f4`) | Approx. Rust LOC | Status |
|---|---|---|---:|---|
| **Campaign 1 — Core Calculation Stack** | `calc_value`, `calc_soft87`, `calc_x87_hw`, `calc_syntax`, `calc_func`, `calc_fml`, `calc_engine`, `calc_ffi` | `calc-value`, `calc-syntax`, `calc-func`, `calc-fml`, `calc-engine`, `calc-ffi-{functions,formulas}`, `calc-formula-{kernel,host}` (FFI subset), `calc-hosting-ffi` (L3 calc) | ~329.7k | **DONE & RESYNCED (`a9b172f4`)** (`f91fd46`, `23/23` `--milestone chunk5` uncached `0 ULP`, `1,264/1,264` rel + `3/3` VM tests, `52/52 dna_*`) |
| **Campaign 2 — Document Codec** | `calc_xml`, `calc_catalogue` *(shared/exported)*, `calc_doc_model`, `calc_doc`, `calc_ovba_api`, `calc_vba_bridge` *(pure Blood over `DnaCalc/BloodBasic` `pkg/vba_ovba@430d04e`, `caps: []`, `0` FFI)* | `calc-xml`, `calc-catalogue`, `calc-doc-model`, `calc-doc` | ~172k *(420 test files)* | **C2-0..C2-3 + Pure-Blood `vba_ovba` Swap DONE (`a9b172f4`)** (`caps: []`, `0` FFI, `wasm32`-clean; **C2-4 `xlsb/`/`xls/` next**) |
| **Campaign 3 — Workbook Host** | `calc_host`, `calc_object_model`, `calc_formula_host`, `calc_formula_kernel`, `calc_session_types`, `calc_clock`, `calc_uncertain`, `calc_solver`, `calc_xll_values`, `calc_hosting_ffi` (full L3), plus isolated `calc_vba_office_{api,bridge}` & `calc_forms_{api,bridge}` | `calc-host`, `calc-object-model`, `calc-formula-host`, `calc-session-types`, `calc-clock`, `calc-uncertain`, `calc-solver`, `calc-xll-values`, `calc-hosting-ffi` | ~300k *(4,060+ test files)* | **Phase B1 MERGED (`c89ce61`, `84/84` uncached — 9 pkgs + 2 isolated bridges) / Phase B2 ACTIVE** (`calc_host`, `calc_formula_host`, full L3 `calc_hosting_ffi`) |
| **Campaign 4 — Skin, Rendering & Apps** *(swapped ahead of VBA/Add-ins)* | `calc_session_types`, `calc_glyphs`, `calc_skin`, `calc_formula_kernel`, `calc_grid_draw`, `calc_identity`, `dna_strand`, `dna_skin_runtime`, `dna_terminal`, `calc_media_render`, `calc_chart_render`, `calc_page_export`, `calc_skin_host`, branded CLI/TUI/Desktop/Web apps (`docs/specs/EDITION_BRANDING.md`), packaging & installers | `calc-skin`, `calc-skin-host`, `calc-chart-render`, `calc-grid-draw`, `calc-page-export`, `apps/*` | ~88k+ apps | **Phase C1 MERGED (`4fa6057`, `123/123` uncached — 5 pure pkgs) / Phase C2a ACTIVE** (`calc_identity`, `dna_strand`, `dna_skin_runtime`, `dna_terminal`, `calc_media_render` → charts/export/apps) |
| **Campaign 5 — VBA, Forms & Add-ins** *(last; retires remaining Rust bridges)* | Integrates **`DnaCalc/BloodBasic`** (`pkg/vba_ovba` already integrated in Campaign 2; `vba_manifest` + `vba_office` + `vba_automation` as they land upstream — not re-implemented from scratch inside BloodCell), native Blood `CalcForms` (`designer`, `formfile`), `calc_vba`, `calc_host_vba`, `calc_vba_debug`, `calc_xll_*`, `calc_com_host`, `calc_js_host`, `calc_office_js`, `calc_addin_host` | `calc-vba*`, `calc-host-vba`, `calc-xll-*`, `calc-com-host`, `calc-js-host`, `calc-office-js`, `calc-addin-host`, external `DnaCalc/CalcVBA` (via `DnaCalc/BloodBasic`) & `DnaCalc/CalcForms` | ~95k + external repos | **Planned (HOLD until Campaigns 2–4 complete & owner confirms)** |

---

## 2. Isolation Strategy & `DnaCalc/BloodBasic` Integration (Campaigns 2–4 → Campaign 5)

External sibling repositories verified reachable and tracked read-only:

- **`DnaCalc/BloodBasic`** — pure-Blood VBA companion repo (pinned at `430d04ec23ff8ab17f77b4fa347167ad4b6ff247`, read-only sibling `../BloodBasic`). Already delivers pure-Blood **`pkg/vba_ovba`** (`caps: []`, `test_caps: []`, `deps: []`, zero FFI, zero `std.Unsafe`, verified **52/52 byte-for-byte SHA-256 parity** against Rust `calcvba-ovba@8f658e9`, `wasm32`-clean), covering 100% of `calc_ovba_api.OvbaBridge`.
  - **Campaign 2 integration (DONE):** Replaced `libcalcvba_bridge.a` (`tools/bridges/calcvba-bridge` retired) with pure-Blood `pkg/calc_vba_bridge` backed by pinned `DnaCalc/BloodBasic` `pkg/vba_ovba@430d04ec` — removing FFI from `calc_doc`'s default path and unblocking pure-Blood `wasm32` builds!
  - **Campaign 5 integration (not a rewrite):** Campaign 5 will integrate `DnaCalc/BloodBasic`'s **`vba_manifest`**, **`vba_office`**, and **`vba_automation`** packages as they land upstream rather than re-implementing `CalcVBA` from scratch inside BloodCell.
- **`DnaCalc/CalcVBA`** (Rust reference/bridge) — pinned at `8f658e997e963073a7bb6821623e1382539bc5af` in `$DNACALC_ROOT/Cargo.lock` (temporarily backing `pkg/calc_vba_office_bridge` in Campaign 3 until Campaign 5 swaps in `DnaCalc/BloodBasic` `vba_office`).
- **`DnaCalc/CalcForms`** (Rust bridge) — pinned at `1a38c09ebfa8c53434222df1e7d23f168768550f` in `$DNACALC_ROOT/Cargo.lock` (isolated behind `pkg/calc_forms_api` + `pkg/calc_forms_bridge` until Campaign 5 replaces it natively).

### Exact Audited Call-Site Surface (Remarkably Narrow)

1. **In Campaign 2 (`calc-doc` → `calcvba-ovba`, swapping immediately to pure-Blood `DnaCalc/BloodBasic` `pkg/vba_ovba`) — only 3 files:**
   - `crates/calc-doc/src/vba_write.rs`: `calcvba_ovba::{SourceModule, SourceModuleKind, WriteError, write_project}` and `calcvba_ovba::compress::{compress, decompress}`.
   - `crates/calc-doc/src/xls/cfb.rs`: `calcvba_ovba::cfb::{Compound, EntryKind, SIGNATURE, is_compound}` (OLE2 Compound File reader).
   - `crates/calc-doc/src/xls/cfb_write.rs`: `calcvba_ovba::cfb_write::{Node, write}` (OLE2 Compound File writer).
2. **In Campaign 3 (`calc-host` → `calcvba-office` + `calcforms-{designer,formfile}`) — only 3 files:**
   - `crates/calc-host/src/automation/macro_code.rs`: `calcvba_office::{Module, ModuleKind, Project, Reference, ReferenceKind, ReadLimits, Error::Locked, Project::read_bin_for_execution}` and `calcforms_formfile::FormFile` / `calcforms_designer::blank`.
   - `crates/calc-host/src/automation/macro_editor.rs`: `calcvba_office::ModuleKind`.
   - `crates/calc-host/src/automation/form_design.rs`: `calcforms_formfile::{ControlKind, Folder, FormFile, Node, Tab}` and `calcforms_designer::{apply, control, form, blank}`.

### Zero-Ripple Blood `service` / `layer` Architecture

- **Pure core packages stay `caps: []` with zero `ffi`:** `pkg/calc_doc` depends only on `pkg/calc_ovba_api`'s narrow Blood `service OvbaBridge`, and `pkg/calc_host` depends only on `pkg/calc_vba_office_api` (`service VbaOfficeBridge`) and `pkg/calc_forms_api` (`service FormsBridge`). No Rust types, pointers, or `ffi` leak into `calc_doc`, `calc_host`, or Campaign 4 UI packages.
- **Proven zero-ripple swapability (`BloodBasic` `vba_ovba`):** Keeping `calc_doc` behind `service OvbaBridge` enables dropping in a ~60-line pure-Blood adapter backed by `DnaCalc/BloodBasic` `pkg/vba_ovba` with zero changes to `calc_doc`'s core logic — immediately removing `libcalcvba_bridge.a` / `allow_ffi: true` from `calc_doc`'s default path and unblocking `wasm32`.
- **Isolated temporary Rust `staticlib` C-ABI shims (`pkg/calc_vba_office_bridge` / `pkg/calc_forms_bridge`):** Thin symbol-localized Rust `staticlib` crates (`tools/bridges/{calcvba-office-bridge,calcforms-bridge}`, compiled into `target/rust-bridges/` and staged into gitignored `vendor/lib/`) expose flat C-ABI symbols linked via Blood `Ffi` until Campaign 5 integrates `DnaCalc/BloodBasic` (`vba_office`) and native Blood `CalcForms`.
- **Staticlib Packaging Hygiene (`BLOOD_LANGUAGE_TOOLING_REPORT.md` `F7`/`F10`):** Keeping `calc_doc` and `calc_host` strictly behind abstract `service` interfaces ensures:
  - Pure-Blood `calc_doc` / `calc_host` unit tests run with pure-Blood or deterministic in-memory layers and remain `wasm32`-clean;
  - `calc_doc`'s default path transitions immediately to pure-Blood `DnaCalc/BloodBasic` `pkg/vba_ovba` (zero FFI);
  - Campaign 1's pure `libdnacalc.a` (`--emit staticlib`) remains unpolluted (`bridge_syms=0`) throughout Campaigns 2–4 while Campaign 3 bridges stay isolated until Campaign 5 retires them.

---

## 3. Campaign 2 Dependency Audit (Verified Live Against Blood `v0.0.25–v0.0.30`)

Every external dependency of Rust `calc-xml`, `calc-catalogue`, `calc-doc-model`, and `calc-doc` was audited directly against Blood's `{std.sig,pkg.sig}` and `$DNACALC_ROOT/crates/*/Cargo.toml`:

| Rust Dependency | Used By | Blood Built-In / Companion Status | Verdict & Implementation Plan |
|---|---|---|---|
| **`miniz_oxide`** (output-bounded DEFLATE + zlib) | `calc-doc` (`zip/mod.rs`, `save/mod.rs`, `xls/drawing.rs`) | **BUILT-IN (`std.compress.deflate` + `std.crc32_ieee_update` + `pkg/zip`):** Exposes `inflate_raw`, `inflate_zlib`, `inflate_into_exact`, `deflate_level`, `deflate_zlib_level`, `adler32`, `Options { max_out, max_blocks }` with reusable `InflateScratch` / `CompressScratch`. | **GREEN — Pure Blood (`caps: []`, 0 shims).** Ported `calc-doc`'s exact OPC ZIP container (`src/zip/mod.rs`, irregular-archive flags, exact stored-range CRC preservation) directly over `std.compress.deflate` + `std.crc32_ieee_update`. |
| **`quick-xml`** (bounded streaming XML, DTD-rejecting) | `calc-xml`, `calc-doc` | **BUILT-IN (`pkg/xml`, `caps: []`):** Bounded incremental `xml.Scanner` (`max_token_bytes`, `max_attributes`, `max_buffer_bytes`, `reject_duplicate_attrs`), zero external entity loading, emits `TokenKind.Declaration` for `<!DOCTYPE ...>` (rejected before root element), plus `xml.{decode, escape_text, escape_attr}`. | **GREEN — Pure Blood (`caps: []`, 0 shims).** Wrapped `pkg/xml` in `pkg/calc_xml` (`xml-diff` `118/118`, `0` diffs). |
| **`sha2`** (`Sha256`, `Sha384`, `Sha512`) + **`Sha1`** + **`Md5`** | `calc-doc` (`encryption.rs`, `password.rs`, `save/view_part.rs`, `xls/crypto.rs`) | **BUILT-IN (`std.crypto`):** `Sha1`, `Sha256`, `Sha384`, `Sha512`, `md5`, and `HmacSha{1,256,384,512}` are all built into `std.crypto`. | **GREEN — Pure Blood (`caps: []`, 0 shims).** Removes `libm::sin` (used only in Rust `xls/crypto.rs` to generate the MD5 sine table). |
| **`aes`** (AES-128/192/256 ECB & CBC for MS-OFFCRYPTO) | `calc-doc` (`encryption.rs`) | **PARTIAL GAP:** `std.crypto` exposes `AesGcmKey` (AES-128/256 GCM only), not raw AES-128/192/256 block encrypt/decrypt (`ECB`/`CBC`). | **DONE — Pure Blood (`caps: []`, 0 shims):** Implemented standard FIPS-197 AES-128/192/256 block cipher + CBC inside `pkg/calc_doc` (verified against NIST FIPS-197 test vectors and `calc-doc` encrypted fixtures). |
| **`serde` + `serde_json`** (duplicate-key-rejecting batch JSON) | `calc-doc-model` | **BUILT-IN (`std.json`):** Provides both typed `std.Json` codecs and low-level streaming `std.json.{Cursor, Pull, Field}` tokens. | **GREEN — Pure Blood (`caps: []`, 0 shims).** Uses `std.json.Cursor` / `Pull` to preserve `calc-doc-model`'s strict duplicate-key refusal semantics (`doc-model-diff` `8/8`, `0` diffs). |
| **`encoding_rs`** (BIFF5/7/8 CJK codepages 932/936/949/950) | `calc-doc` (`xls/codepage.rs:109-112` only) | **NOT IN STD/PKG.** Only 4 legacy CJK decoders (`SHIFT_JIS`, `GBK`, `EUC_KR`, `BIG5`) are called; single-byte Windows/Mac codepages (`1250–1258`, `10000`) already live as inline 128-entry tables in `codepage.rs`. | **PURE-BLOOD WHATWG TABLES (C2-4, `caps: []`):** Port the 4 WHATWG CJK decoder tables (strictly matching `encoding_rs::decode_without_bom_handling_and_without_replacement` and `codepage.rs`'s safe lead-byte guards) as compact static `u16` tables so `calc_doc` stays 100% `caps: []` and `wasm32`-clean. |
| **`calcvba-ovba`** (`DnaCalc/CalcVBA` @ `8f658e99`) | `calc-doc` (`vba_write.rs`, `xls/cfb.rs`, `xls/cfb_write.rs`) | **PURE-BLOOD COMPANION INTEGRATED (`DnaCalc/BloodBasic` @ `430d04e` `pkg/vba_ovba`):** `caps: []`, `deps: []`, 0 FFI, 52/52 byte-for-byte SHA-256 parity vs. `calcvba-ovba@8f658e9`, `wasm32`-clean. | **DONE — Pure-Blood `BloodBasic` `pkg/vba_ovba`:** `pkg/calc_vba_bridge` (`caps: []`, zero FFI) delegates directly to `vba_ovba@430d04ec`; Rust `tools/bridges/calcvba-bridge` (`libcalcvba_bridge.a`) retired. |

---

## 4. Campaign 2 Chunk Plan (`calc_xml` + `calc_doc_model` + `calc_doc`)

Each chunk follows the mandatory **Pre-Code Complication Audit (`docs/design/<pkg>-audit.md` + `<pkg>-map.md`)** and `docs/PROCESS.md` guardrails:

- **Chunk C2-0 — Differential Harness Extension & Isolated `calcvba-ovba` Bridge (DONE, resynced `a9b172f4`):**
  - Extended `tools/parity-gate` with package-scoped `--milestone c2-*` modes, `tools/bridges/calcvba-bridge` (`CalcVBA@8f658e99`), `pkg/calc_ovba_api` (`service OvbaBridge`), and `pkg/calc_vba_bridge`.
  - Extended `tools/parity-driver-rust` and `tools/parity_driver` over read-only `$DNACALC_ROOT/crates/calc-doc/tests/fixtures/`.
- **Chunk C2-1 — `pkg/calc_xml` & `pkg/calc_doc_model` *(+ `calc_catalogue` alignment)* (DONE, resynced `a9b172f4`):**
  - Bounded XML reader + RibbonX grammar over Blood `pkg/xml` (`xml-diff` `118/118`, `0` diffs).
  - Complete engine-neutral authored workbook model + duplicate-key-rejecting operation batch JSON codec (`doc-model-diff` `8/8`, `0` diffs).
- **Chunk C2-2 — `pkg/calc_doc` Container, Crypto, Policy & OOXML Loader (`zip/`, `opc`, `encryption`, `password`, `load/`, root modules) (DONE, resynced `a9b172f4`):**
  - Output-bounded OPC ZIP over `std.compress.deflate` + `std.crc32_ieee_update`, pure-Blood FIPS-197 AES-128/192/256 + `std.crypto` hashes, `hostile_zip.rs` & `encrypted_packages.rs` parity, and full `.xlsx`/`.xlsm` loader (`doc-open-diff` `115/115`, `0` diffs).
- **Chunk C2-3 — `pkg/calc_doc` Preserving OOXML Writer (`save/`) (DONE, resynced `a9b172f4`):**
  - Full preserving `.xlsx`/`.xlsm` writer, template merge, structural diffs, drawings/charts/pivots/controls/styles/tables/views/slicers/sparklines (`doc-roundtrip-diff` `108/108`, `0` diffs, `ok=107`).
- **Pure-Blood `BloodBasic` `pkg/vba_ovba` Swap (DONE):**
  - Swapped `pkg/calc_vba_bridge` (`OvbaBridge.Live`) from `libcalcvba_bridge.a` to pinned `DnaCalc/BloodBasic` `pkg/vba_ovba` (`430d04ec`, `caps: []`, `0` FFI), retired `tools/bridges/calcvba-bridge/`, and proved `calc_doc` + `calc_vba_bridge.Live` compiles to `wasm32-wasip1`.
- **Chunk C2-4 — `pkg/calc_doc` Binary Formats (`xlsb/` BIFF12 & `xls/` BIFF5/7/8) (NEXT):**
  - Full `.xlsb` reader/writer (`dc_5sr_xlsb.rs`) and `.xls` reader (`dc_4j0e_xls*.rs`, `hostile_biff.rs`) using `service OvbaBridge` (OLE2 CFB) + pure-Blood WHATWG CJK tables + end-of-Campaign-2 resync and one-shot Campaign 2 Victory Audit.

---

## 5. Permanent Process Guardrails (Carried Forward & Hardened in Introspection Round #1)

1. **Max 2 adversarial discovery iterations per chunk:** Freeze the challenger corpus on Iteration 2+ (no brand-new chaos suites mid-landing; only targeted regression tests for confirmed failures).
2. **Bulk-Edit-First, Test-After & fast package-scoped inner loop:** Workers iterate with `blood check pkg/<active> --all-errors` and `blood lint pkg/<active>` during bulk authoring, then consolidated `--dev` tests, reserving `--release` + `BLOOD_NO_VERDICT_CACHE=1` for converged verification gates.
3. **Serialized heavy builds/tests via `flock -o /tmp/bloodcell-build.lock`:** Never run two heavy `blood build --release` / `blood test` / `cargo build --release` / `./tools/parity-gate` jobs concurrently across worktrees. Always use `flock -o /tmp/bloodcell-build.lock bash -c '...'` (exporting `BLOODCELL_BUILD_LOCK_HELD=1` when wrapping `./tools/parity-gate`), and always set `BLOOD_NO_VERDICT_CACHE=1` on gates (see [`docs/PROCESS.md`](PROCESS.md) §5–§6).
4. **Strict repo boundary:** Never modify `$DNACALC_ROOT` or `../BloodBasic`; keep Cargo artifacts in `BloodCell/target/`; never stage `.agents/teamwork/`, `.teamwork/`, `target/`, or `__pycache__/`.
