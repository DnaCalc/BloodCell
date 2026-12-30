# DNA Calc — BloodCell Edition: Multi-Campaign Roadmap & Campaign 2 Dependency Audit

**Edition:** `DNA Calc — BloodCell Edition` (`DnaCalc/BloodCell`, MIT, Blood `v0.0.27`)  
**Synced Rust Oracle (`$DNACALC_ROOT`, strictly read-only):** `DnaCalc/DnaCalc` @ `df26904663ca356d8e2217c9f84227b7cc408e0c` *(Pinned Campaign 2 Start SHA)*  
**Last Updated:** 2026-12-30

---

## 1. Five-Campaign Master Roadmap

Per owner direction (`2026-12-30`), **Skin, Rendering & Apps** is sequenced **ahead of** **VBA, Forms & Add-ins** so a complete, usable, branded **DNA Calc — BloodCell Edition** application ships earlier, while upstream Rust **`CalcVBA`** and **`CalcForms`** are isolated behind narrow Blood `service` / C-ABI bridge layers until Campaign 5 replaces them natively.

| Campaign | Scope & BloodCell Packages | Rust `DnaCalc` Equivalents (`487f6c21`) | Approx. Rust LOC | Status |
|---|---|---|---:|---|
| **Campaign 1 — Core Calculation Stack** | `calc_value`, `calc_soft87`, `calc_x87_hw`, `calc_syntax`, `calc_func`, `calc_fml`, `calc_engine`, `calc_ffi` | `calc-value`, `calc-syntax`, `calc-func`, `calc-fml`, `calc-engine`, `calc-ffi-{functions,formulas}`, `calc-formula-{kernel,host}` (FFI subset), `calc-hosting-ffi` (L3 calc) | ~329.7k | **DONE & VICTORY-AUDITED** (`04b485a` / `2e4744a`, `23/23` parity-gate, `818/818` tests, `0 ULP`) |
| **Campaign 2 — Document Codec** | `calc_xml`, `calc_catalogue` *(shared/exported)*, `calc_doc_model`, `calc_doc`, plus isolated `calc_vba_bridge` (Rust `calcvba-ovba` C-ABI shim) | `calc-xml`, `calc-catalogue`, `calc-doc-model`, `calc-doc` | ~172k *(420 test files)* | **NEXT (Dependency Audit Complete)** |
| **Campaign 3 — Workbook Host** | `calc_host`, `calc_object_model`, `calc_formula_host`, `calc_formula_kernel`, `calc_session_types`, `calc_clock`, `calc_uncertain`, `calc_hosting_ffi` (full L3), plus isolated `calc_forms_bridge` & `calcvba-office` bridge | `calc-host`, `calc-object-model`, `calc-formula-host`, `calc-session-types`, `calc-clock`, `calc-uncertain`, `calc-hosting-ffi` | ~300k *(4,060+ test files)* | Planned |
| **Campaign 4 — Skin, Rendering & Apps** *(swapped ahead of VBA/Add-ins)* | `calc_skin`, `calc_skin_host`, `calc_chart_render`, `calc_grid_draw`, `calc_page_export`, branded CLI/TUI/Desktop/Web apps (`docs/specs/EDITION_BRANDING.md`), packaging & installers | `calc-skin`, `calc-skin-host`, `calc-chart-render`, `calc-grid-draw`, `calc-page-export`, `apps/*` | ~88k+ apps | Planned |
| **Campaign 5 — VBA, Forms & Add-ins** *(last; retires Rust bridges)* | Native Blood replacements for `CalcVBA` (`ovba`, `office`, VM/compiler) & `CalcForms` (`designer`, `formfile`), `calc_vba`, `calc_host_vba`, `calc_vba_debug`, `calc_xll_*`, `calc_com_host`, `calc_js_host`, `calc_office_js`, `calc_addin_host` | `calc-vba*`, `calc-host-vba`, `calc-xll-*`, `calc-com-host`, `calc-js-host`, `calc-office-js`, `calc-addin-host`, external `DnaCalc/CalcVBA` & `DnaCalc/CalcForms` | ~95k + external repos | Planned |

---

## 2. Isolation Strategy for Upstream Rust `CalcVBA` & `CalcForms` (Campaigns 2–4 → Retired in Campaign 5)

Both external sibling repositories are **public GitHub repositories** verified reachable from this environment and pinned in `$DNACALC_ROOT/Cargo.lock`:

- **`DnaCalc/CalcVBA`** — pinned at `7b168006edfd7f666313d02928dfe567da9fc30f` (public, `git ls-remote` verified).
- **`DnaCalc/CalcForms`** — pinned at `65a32c42e52819890f8fdc04eb489ac0c6c83e75` (public, `git ls-remote` verified).

### Exact Audited Call-Site Surface (Remarkably Narrow)

1. **In Campaign 2 (`calc-doc` → `calcvba-ovba`) — only 3 files:**
   - `crates/calc-doc/src/vba_write.rs`: `calcvba_ovba::{SourceModule, SourceModuleKind, WriteError, write_project}` and `calcvba_ovba::compress::{compress, decompress}`.
   - `crates/calc-doc/src/xls/cfb.rs`: `calcvba_ovba::cfb::{Compound, EntryKind, SIGNATURE, is_compound}` (OLE2 Compound File reader).
   - `crates/calc-doc/src/xls/cfb_write.rs`: `calcvba_ovba::cfb_write::{Node, write}` (OLE2 Compound File writer).
2. **In Campaign 3 (`calc-host` → `calcvba-office` + `calcforms-{designer,formfile}`) — only 3 files:**
   - `crates/calc-host/src/automation/macro_code.rs`: `calcvba_office::{Module, ModuleKind, Project, Reference, ReferenceKind, ReadLimits, Error::Locked, Project::read_bin_for_execution}` and `calcforms_formfile::FormFile` / `calcforms_designer::blank`.
   - `crates/calc-host/src/automation/macro_editor.rs`: `calcvba_office::ModuleKind`.
   - `crates/calc-host/src/automation/form_design.rs`: `calcforms_formfile::{ControlKind, Folder, FormFile, Node, Tab}` and `calcforms_designer::{apply, control, form, blank}`.

### Zero-Ripple Blood `service` / `layer` Architecture

- **Pure core packages stay `caps: []` with zero `ffi`:** `pkg/calc_doc` declares a narrow Blood `service OvbaBridge` (and in Campaign 3, `pkg/calc_host` declares `service VbaOfficeBridge` and `service FormsBridge`). No Rust types, pointers, or `ffi` leak into `calc_doc`, `calc_host`, or Campaign 4 UI packages.
- **Isolated Rust `staticlib` C-ABI shim (`pkg/calc_vba_bridge` / `pkg/calc_forms_bridge`):** A thin Rust `staticlib` crate (`tools/bridges/calcvba-bridge/`, compiled into `target/rust-bridges/` and staged into the bridge package's in-package `vendor/lib/`) exposes flat C-ABI functions (`bc_ovba_*`, `bc_cfb_*`) linked via Blood `Ffi.common: Link { lib_dirs: ["vendor/lib"], libs: ["calcvba_bridge"], ld_flags: ["-Lvendor/lib"] }`.
- **Staticlib Packaging Constraint (`BLOOD_LANGUAGE_TOOLING_REPORT.md` `F7`/`F10`):** Blood `v0.0.25`'s `--emit staticlib` rejects `allow_ffi: true` dependencies with external `libs`/`ld_flags`, whereas native binaries (`dnacalc`, `parity_driver`, `blood test`) and `--emit cdylib` (`libdnacalc.so`) fully support `Ffi.common.libs` + `-Lvendor/lib`. Keeping `calc_doc` and `calc_host` strictly behind abstract `service` interfaces ensures:
  - Pure-Blood `calc_doc` / `calc_host` unit tests can run with deterministic mock/in-memory layers and remain WASM32-clean;
  - Integration tests, `parity_driver`, `dnacalc` CLI, and `libdnacalc.so` (`--emit cdylib`) wire the live Rust `calcvba_bridge` layer;
  - Campaign 1's pure `libdnacalc.a` (`--emit staticlib`) remains unpolluted until Campaign 5 swaps in native pure-Blood `CalcVBA` / `CalcForms` layers.

---

## 3. Campaign 2 Dependency Audit (Verified Live Against Blood `v0.0.25`)

Every external dependency of Rust `calc-xml`, `calc-catalogue`, `calc-doc-model`, and `calc-doc` was audited directly against `/home/antigravity/.blood/toolchains/v0.0.25/share/skill/{std.sig,pkg.sig}` and `$DNACALC_ROOT/crates/*/Cargo.toml`:

| Rust Dependency | Used By | Blood `v0.0.25` Built-In Status | Verdict & Implementation Plan |
|---|---|---|---|
| **`miniz_oxide`** (output-bounded DEFLATE + zlib) | `calc-doc` (`zip/mod.rs`, `save/mod.rs`, `xls/drawing.rs`) | **BUILT-IN (`std.compress.deflate` + `std.crc32_ieee_update` + `pkg/zip`):** Exposes `inflate_raw`, `inflate_zlib`, `inflate_into_exact`, `deflate_level`, `deflate_zlib_level`, `adler32`, `Options { max_out, max_blocks }` with reusable `InflateScratch` / `CompressScratch`. | **GREEN — Pure Blood (`caps: []`, 0 shims).** Port `calc-doc`'s exact OPC ZIP container (`src/zip/mod.rs`, irregular-archive flags, exact stored-range CRC preservation) directly over `std.compress.deflate` + `std.crc32_ieee_update`. |
| **`quick-xml`** (bounded streaming XML, DTD-rejecting) | `calc-xml`, `calc-doc` | **BUILT-IN (`pkg/xml`, `caps: []`):** Bounded incremental `xml.Scanner` (`max_token_bytes`, `max_attributes`, `max_buffer_bytes`, `reject_duplicate_attrs`), zero external entity loading, emits `TokenKind.Declaration` for `<!DOCTYPE ...>` (rejected before root element), plus `xml.{decode, escape_text, escape_attr}`. | **GREEN — Pure Blood (`caps: []`, 0 shims).** Wrap `pkg/xml` in `pkg/calc_xml`, auditing exact CRLF normalization, UTF-8 BOM, and namespace/attribute edge cases against `calc-xml/src/xml.rs` during the C2-1 Complication Audit. |
| **`sha2`** (`Sha256`, `Sha384`, `Sha512`) + **`Sha1`** + **`Md5`** | `calc-doc` (`encryption.rs`, `password.rs`, `save/view_part.rs`, `xls/crypto.rs`) | **BUILT-IN (`std.crypto`):** `Sha1`, `Sha256`, `Sha384`, `Sha512`, `md5`, and `HmacSha{1,256,384,512}` are all built into `std.crypto`. | **GREEN — Pure Blood (`caps: []`, 0 shims).** Also removes `libm::sin` (used only in Rust `xls/crypto.rs` to generate the MD5 sine table). |
| **`aes`** (AES-128/192/256 ECB & CBC for MS-OFFCRYPTO) | `calc-doc` (`encryption.rs`) | **PARTIAL GAP:** `std.crypto` exposes `AesGcmKey` (AES-128/256 GCM only), not raw AES-128/192/256 block encrypt/decrypt (`ECB`/`CBC`). | **EASY PURE-BLOOD (~200 LOC, `caps: []`, 0 shims):** Implement standard FIPS-197 AES-128/192/256 block cipher + CBC inside `pkg/calc_doc` (verified against NIST FIPS-197 test vectors and `calc-doc` encrypted fixtures). |
| **`serde` + `serde_json`** (duplicate-key-rejecting batch JSON) | `calc-doc-model` | **BUILT-IN (`std.json`):** Provides both typed `std.Json` codecs and low-level streaming `std.json.{Cursor, Pull, Field}` tokens. | **GREEN — Pure Blood (`caps: []`, 0 shims).** Use `std.json.Cursor` / `Pull` to preserve `calc-doc-model`'s strict duplicate-key refusal semantics. |
| **`encoding_rs`** (BIFF5/7/8 CJK codepages 932/936/949/950) | `calc-doc` (`xls/codepage.rs:109-112` only) | **NOT IN STD/PKG.** Only 4 legacy CJK decoders (`SHIFT_JIS`, `GBK`, `EUC_KR`, `BIG5`) are called; single-byte Windows/Mac codepages (`1250–1258`, `10000`) already live as inline 128-entry tables in `codepage.rs`. | **PURE-BLOOD WHATWG TABLES (Recommended, `caps: []`):** Port the 4 WHATWG CJK decoder tables (strictly matching `encoding_rs::decode_without_bom_handling_and_without_replacement` and `codepage.rs`'s safe lead-byte guards) as compact static `u16` tables so `calc_doc` stays 100% `caps: []` and WASM32-clean. |
| **`calcvba-ovba`** (`DnaCalc/CalcVBA` @ `7b168006`) | `calc-doc` (`vba_write.rs`, `xls/cfb.rs`, `xls/cfb_write.rs`) | External Rust crate (public GitHub repo, pinned in `Cargo.lock`). | **ISOLATED RUST BRIDGE (Until Campaign 5):** Behind Blood `service OvbaBridge` (`calc_doc` keeps `caps: []`); backed by `pkg/calc_vba_bridge` Rust `staticlib` C-ABI shim. |

---

## 4. Campaign 2 Chunk Plan (`calc_xml` + `calc_doc_model` + `calc_doc`)

Each chunk follows the mandatory **Pre-Code Complication Audit (`docs/design/<pkg>-audit.md` + `<pkg>-map.md`)** and Campaign 1's hardened process guardrails:

- **Chunk C2-0 — Differential Harness Extension & Isolated `calcvba-ovba` Bridge:**
  - Extend `tools/parity-gate` with package-scoped `--milestone c2-*` modes (fast package inner loops so Campaign 2 doesn't pay a full Campaign 1 rebuild on every edit).
  - Build `tools/bridges/calcvba-bridge` (Rust `staticlib` pinned to `CalcVBA@7b168006`) + `pkg/calc_vba_bridge` (`service OvbaBridge` + C-ABI layer + round-trip & hostile-CFB tests).
  - Extend `tools/parity-driver-rust` and `tools/parity_driver` to compare `calc-xml`, `calc-doc-model`, and `calc-doc` fixture open/load/save outputs against read-only `$DNACALC_ROOT/crates/calc-doc/tests/fixtures/`.
- **Chunk C2-1 — `pkg/calc_xml` & `pkg/calc_doc_model` *(+ `calc_catalogue` alignment)*:**
  - Bounded XML reader + RibbonX grammar over Blood `pkg/xml`.
  - Complete engine-neutral authored workbook model + duplicate-key-rejecting operation batch JSON codec over `std.json.Cursor`/`Pull`.
- **Chunk C2-2 — `pkg/calc_doc` Container, Crypto, Policy & OOXML Loader (`zip/`, `opc`, `encryption`, `password`, `load/`, root modules):**
  - Output-bounded OPC ZIP over `std.compress.deflate` + `std.crc32_ieee_update`, pure-Blood FIPS-197 AES-128/192/256 + `std.crypto` hashes, `hostile_zip.rs` & `encrypted_packages.rs` parity, and full `.xlsx`/`.xlsm` loader (`load/`).
- **Chunk C2-3 — `pkg/calc_doc` Preserving OOXML Writer (`save/`):**
  - Full preserving `.xlsx`/`.xlsm` writer, template merge, structural diffs, drawings/charts/pivots/controls/styles/tables/views/slicers/sparklines, verified against Rust `calc-doc` `acceptance.rs` & `d1_*` suites.
- **Chunk C2-4 — `pkg/calc_doc` Binary Formats (`xlsb/` BIFF12 & `xls/` BIFF5/7/8):**
  - Full `.xlsb` reader/writer (`dc_5sr_xlsb.rs`) and `.xls` reader (`dc_4j0e_xls*.rs`, `hostile_biff.rs`) using `service OvbaBridge` (OLE2 CFB) + pure-Blood WHATWG CJK tables + final Campaign 2 `docs/RUST_SYNC.md` checkpoint.

---

## 5. Permanent Process Guardrails (Carried Forward From Campaign 1)

1. **Max 2 adversarial discovery iterations per chunk:** Freeze the challenger corpus on Iteration 2+ (no brand-new chaos suites mid-landing; only targeted regression tests for confirmed failures).
2. **Fast package-scoped inner loop:** Workers iterate with `blood check`, `blood test pkg/<active> --release`, and package-scoped parity suites (`seconds`), reserving full `--all-reaching` sweeps for converged verification gates.
3. **Serialized `blood build` / `blood test` ownership:** Never run two `blood test` / `blood build` commands concurrently (prevents `.blood-cache` contention on 4-vCPU VMs); always set `BLOOD_NO_VERDICT_CACHE=1` on gates.
4. **Strict repo boundary:** Never modify `$DNACALC_ROOT`; keep Cargo artifacts in `BloodCell/target/`; never stage `.agents/teamwork/` or `target/`.
