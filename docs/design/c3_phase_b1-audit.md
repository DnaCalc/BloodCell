# Campaign 3 Host Core — Phase B1 Pre-Code Complication Audit (`c3_phase_b1`)

- **Status:** Patched for Critic B1 Re-Review — All 6 Blockers Addressed (Track B, Phase B1)
- **Synced Rust Baseline (`$DNACALC_ROOT`, strictly read-only):** `DnaCalc/DnaCalc` @ `a9b172f498785559a47d425cad347145cf8f7a57` (`DNACALC_DIRTY=0`, never modified)
- **BloodCell Base Worktree (`BloodCell-wt-c3`, branch `campaign3/host-core`):** `68322b5644a58fb1d3e5a0166610d6c1763cb5b9`
- **Pinned External Rust Crates (Isolated Bridges Only):**
  - `calcvba-office` `0.1.2`: `https://github.com/DnaCalc/CalcVBA.git` @ `8f658e997e963073a7bb6821623e1382539bc5af` (`default-features = false`)
  - `calcforms-designer` `0.0.0` & `calcforms-formfile` `0.0.0`: `https://github.com/DnaCalc/CalcForms.git` @ `1a38c09ebfa8c53434222df1e7d23f168768550f`
- **Blood Toolchain:** `blood 0.0.30 (#b47e811c, store vintage #0a10e4f8)` (all stdlib/package signatures verified verbatim against `/home/antigravity/.blood/toolchains/v0.0.30/share/skill/{std.sig,pkg.sig}`)
- **Companion Sync Map:** [`docs/design/c3_phase_b1-map.md`](c3_phase_b1-map.md)

---

## 1. Executive Summary & Exact Phase B1 Inventory

Phase B1 builds the **zero-overlap foundation** for Campaign 3 (`pkg/calc_host`) in `/home/antigravity/DnaCalc/BloodCell-wt-c3`, touching **ZERO** files owned by Track A (Campaign 1+2 resync / C2-4) or Track C (`calc_session_types`, `calc_skin`, `calc_formula_kernel`, `calc_glyphs`, `calc_grid_draw`).

Phase B1 delivers **7 upstream targets** mapped onto **9 BloodCell workspace packages** (`7` strictly pure `caps: []` packages + `2` isolated FFI bridge packages) plus **2 standalone Rust `staticlib` bridge crates**:

| # | Phase B1 Target | Upstream Source (`$DNACALC_ROOT` @ `a9b172f4` or External Git Pin) | Upstream Files & Exact LOC | Upstream Tests | BloodCell Deliverables |
|---:|---|---|---|---|---|
| 1 | **`calcvba-office` bridge** | `DnaCalc/CalcVBA.git` @ `8f658e997e963073a7bb6821623e1382539bc5af` (`calcvba-office 0.1.2`, `default-features = false`; used by `calc-host/src/automation/{macro_code,macro_editor}.rs`, 1,969 L) | 5 `.rs` in `calcvba-office` (`lib`, `directory`, `storage`, `compression`, `folder`) | Bridge C-ABI unit + round-trip + hostile tests | `tools/bridges/calcvba-office-bridge` + `pkg/calc_vba_office_api` (`caps: []`) + `pkg/calc_vba_office_bridge` |
| 2 | **`calcforms` bridge** | `DnaCalc/CalcForms.git` @ `1a38c09ebfa8c53434222df1e7d23f168768550f` (`calcforms-designer 0.0.0`, `calcforms-formfile 0.0.0`; used by `calc-host/src/automation/{form_design,macro_code}.rs`) | `calcforms-designer` + `calcforms-formfile` crates | Bridge C-ABI unit + designer/round-trip + hostile tests | `tools/bridges/calcforms-bridge` + `pkg/calc_forms_api` (`caps: []`) + `pkg/calc_forms_bridge` |
| 3 | **`pkg/calc_clock`** | `crates/calc-clock` | **2** `src/*.rs` (**344** LOC) | **5** unit tests (`lib.rs`: 2, `server.rs`: 3) | `pkg/calc_clock` (`caps: []`, `deps: []`, zero `ffi`) |
| 4 | **`pkg/calc_uncertain`** | `crates/calc-uncertain` | **1** `src/*.rs` (**271** LOC) | **6** unit tests (incl. 4 bit-exact `f64::to_bits()` witnesses) | `pkg/calc_uncertain` (`caps: []`, `deps: []`, zero `ffi`, zero `libm`) |
| 5 | **`pkg/calc_solver`** | `crates/calc-solver` | **2** `src/*.rs` (356 LOC) + **1** `tests/*.rs` (318 LOC) = **674** LOC | **8** integration tests (incl. 3,000 random LP/MILP, 2,400×100 transport, 30-var subset-sum) | `pkg/calc_solver` (`caps: []`, `deps: []`, zero `ffi`, zero `libm`) |
| 6 | **`pkg/calc_xll_values`** | `crates/calc-xll-values` | **12** `src/*.rs` (**2,055** LOC) | **11** unit tests | `pkg/calc_xll_values` (`caps: []`, zero `ffi`, 3 zero-overlap `68322b5` adapters) |
| 7 | **`pkg/calc_object_model`** | `crates/calc-object-model` *(excludes non-Rust `cpp/` & `dotnet/` COM interop)* | **17** `src/**/*.rs` (6,802 LOC) + `build.rs` (10 LOC) = **18** crate `.rs` (6,812 LOC) + **3** `tests/*.rs` (1,146 LOC) = **7,948** LOC excl. `build.rs` (**7,958** incl. `build.rs`) + **9** `descriptor/*.json` (`4,557,889 B` raw / `201,020 B` deflate-9) + `data/command-bars.tsv` (`84,638 B` raw / `17,370 B` deflate-9) | **34** tests verified on disk (**9** unit + **6** `tests/descriptor.rs` + **19** `tests/profiles.rs`)\* | `pkg/calc_object_model` (`caps: []`, zero `ffi`, chunked raw-deflate bundles + live `$DNACALC_ROOT` anti-drift test) |

> \* **Audit Precision Note on `calc-object-model` Test Count:** Direct inspection of `$DNACALC_ROOT/crates/calc-object-model` @ `a9b172f4` confirms **34** `#[cfg_attr(not(target_arch = "wasm32"), test)]` functions: `9` unit tests (`classes.rs`: 2, `command_bars.rs`: 5, `descriptor.rs`: 1, `file_dialog.rs`: 1) + `6` in `tests/descriptor.rs` + `19` in `tests/profiles.rs` (all 19 test names are enumerated 1:1 in [`c3_phase_b1-map.md`](c3_phase_b1-map.md); Explorer B2 numbered them #16–#34 = 19 items and mis-summed as 18/33). Phase B1 ports all **34/34** upstream tests plus live `$DNACALC_ROOT` anti-drift tests.

**Total Upstream Crate Scope Verified:** `64` upstream Rust tests (`5 + 6 + 8 + 11 + 34`) across `11,302` Rust LOC (incl. `build.rs`), plus full bridge coverage for `calcvba-office` and `calcforms-{designer,formfile}`.

---

## 2. Purity, Bridge Isolation & Build Hygiene Matrix

### 2.1 Package Purity & Capability Matrix (All 9 Phase B1 BloodCell Packages)

| # | BloodCell Package | `caps` | `test_caps` | `ffi` | `unsafe` in `.blood` | System `libm` | Dependencies (`caps: []`) |
|---:|---|---|---|---|---|---|---|
| 1 | `pkg/calc_vba_office_api` | `[]` | `[]` | **None** | **0** | **0** | `[]` |
| 2 | `pkg/calc_vba_office_bridge` | `[]` | `[.Env, .Fs]` | `Ffi.common: Link { lib_dirs: ["vendor/lib"], libs: ["calcvba_office_bridge"] }` | **0** | **0** | `[calc_vba_office_api]` |
| 3 | `pkg/calc_forms_api` | `[]` | `[]` | **None** | **0** | **0** | `[]` |
| 4 | `pkg/calc_forms_bridge` | `[]` | `[.Env, .Fs]` | `Ffi.common: Link { lib_dirs: ["vendor/lib"], libs: ["calcforms_bridge"] }` | **0** | **0** | `[calc_forms_api]` |
| 5 | `pkg/calc_clock` | `[]` | `[]` | **None** | **0** | **0** | `[]` |
| 6 | `pkg/calc_uncertain` | `[]` | `[]` | **None** | **0** | **0** | `[]` |
| 7 | `pkg/calc_solver` | `[]` | `[.Clock]` | **None** | **0** | **0** | `[]` (library strictly pure `caps: []` with `needs { std.sys.Clock }`; `test_caps: [.Clock]` allows upstream test #7 under `std.sys.Clock.Live` alongside deterministic tests under `std.sys.Clock.Test`) |
| 8 | `pkg/calc_xll_values` | `[]` | `[.Env, .Fs, .Stdio]` | **None** | **0** | **0** | `[calc_value, calc_soft87, calc_func, calc_fml, calc_xml]` |
| 9 | `pkg/calc_object_model` | `[]` | `[.Env, .Fs, .Stdio]` | **None** | **0** | **0** | `[calc_value, calc_soft87, calc_func, calc_fml]` |

### 2.2 Non-Negotiable Bridge & Build Rules (Proven on `pkg/calc_vba_bridge`)

1. **Law S1 (`extern service` Isolation):**
   - Library `layer`s in Blood cannot conjure an `extern service` internally.
   - Each bridge package exports `pub shareable extern service <Name>Raw` and `pub layer Live: <api>.<Service> needs { <Name>Raw }`.
   - Pure library consumers (`pkg/calc_host` in Phase B2) depend ONLY on `pkg/calc_vba_office_api` and `pkg/calc_forms_api` (`caps: []`, zero `ffi`, zero `allow_ffi: true`).
   - Only binary roots (`tools/parity_driver`) and bridge integration tests declare `allow_ffi: true` and `provide { <bridge>.<Name>Raw, <bridge>.Live }`.
   - **`pkg/calc_ffi` (`libdnacalc.a`) NEVER transitively reaches any bridge package**, keeping `--emit staticlib` 100% pure.
2. **`Ffi.common: Link` (NOT `Ffi.archives`):**
   - Blood `v0.0.30`'s `Ffi.archives` is exclusively for remote `https://` prebuilt `.tar.gz`/`.zip` URLs.
   - Workspace-built Rust `staticlib` crates MUST use `ffi: Ffi { symbols: ["..."], common: Link { lib_dirs: ["vendor/lib"], libs: ["<crate_lib_name>"] } }`. Note that root `.gitignore` **already ignores `*.a` (line 6)**, covering both `pkg/calc_vba_office_bridge/vendor/lib/libcalcvba_office_bridge.a` and `pkg/calc_forms_bridge/vendor/lib/libcalcforms_bridge.a` with **zero edits to root `.gitignore`** (keeping `workspace.blood` as the sole minimally touched shared file in `BloodCell-wt-c3`).
3. **Symbol-Localized Atomic Regular-File Staging via `stage.sh` (NEVER Symlinks — Multi-Bridge Co-Link Requirement `B1-CHAL-1`):**
   - Independent Rust `staticlib` crates export Rust `std`/`alloc`/`core` symbols globally (~1,093 in `calcvba-office-bridge`, ~1,572 in `calcforms-bridge`), which causes `ld.lld: error: duplicate symbol` whenever a single Blood binary (`tools/parity_driver` or Phase B2 `pkg/calc_host`) links more than one bridge.
   - Both bridges therefore ship reproducible executable staging scripts — `tools/bridges/calcvba-office-bridge/stage.sh` and `tools/bridges/calcforms-bridge/stage.sh` — which `tools/parity-gate` and Phase B2 MUST invoke to stage gitignored `vendor/lib/lib*.a` archives:
     - Builds the release `staticlib` (`cargo build --release --offline`, falling back online if uncached; `CARGO_TARGET_DIR=.../target/rust-bridges`; `RUSTC_WRAPPER=sccache` when installed; `mold` linker env vars stripped).
     - Localizes all non-ABI symbols in a temporary workdir (`Linux`: `ld -r --force-group-allocation --whole-archive "$RAW_ARCHIVE" --no-whole-archive -o combined.o && objcopy --remove-section=.llvm_addrsig --keep-global-symbols=exports.txt combined.o && ar rcs localized.a combined.o` — `--force-group-allocation` dissolves COMDAT groups so localized `DW.ref.rust_eh_personality` is never discarded during multi-bridge `ld.lld` linking, and `--remove-section=.llvm_addrsig` prevents `--icf=safe` warnings; `Darwin`: `ld -r -exported_symbols_list exports_darwin.txt -force_load "$RAW_ARCHIVE" -o combined.o && ar rcs localized.a combined.o`).
     - Fails closed via `nm -g --defined-only` (`nm -gU` on Darwin) unless the global defined symbol set equals the **exact** C-ABI surface:
       - `libcalcvba_office_bridge.a`: exact **5** symbols (`bc_vba_office_buf_free`, `bc_vba_office_buf_copy`, `bc_vba_office_read_bin`, `bc_vba_office_apply_ops`, `bc_vba_office_form_files`).
       - `libcalcforms_bridge.a`: exact **8** symbols (`bc_forms_buf_free`, `bc_forms_buf_copy`, `bc_forms_blank`, `bc_forms_open`, `bc_forms_apply`, `bc_forms_set_header`, `bc_forms_describe_form`, `bc_forms_describe_control`).
     - Atomically copies the verified localized archive to `pkg/<bridge>/vendor/lib/.lib<name>.a.tmp.<pid>` and `mv -f` onto `vendor/lib/lib<name>.a` ONLY when absent, symlink, or SHA-256 differs (NEVER symlinks).
4. **Cargo Build Hygiene (`tools/bridges/{calcvba-office-bridge,calcforms-bridge}`):**
   - Standalone `[workspace]` header in each `Cargo.toml`, `edition = "2024"`, `publish = false`, `[lib] crate-type = ["staticlib"]`, `[profile.release] opt-level = 3, lto = "thin", panic = "abort", codegen-units = 1`.
   - **Online First Cargo Fetch Required:** `/opt/cargo` currently caches `CalcVBA` @ `{5dc87d5, 7b16800, c95f5e9}` and `CalcForms` @ `{3c6bba2, 65a32c4, 9f39eb0}` — neither `8f658e99` nor `1a38c09e` is cached yet! The first `cargo fetch` / `cargo build --release` for each bridge MUST run **online** (without `--offline`) to populate `/opt/cargo` and commit `Cargo.lock`; subsequent runs work offline cleanly.
   - **Strip `mold` Linker Env Vars for `staticlib`:** Before invoking `cargo build --release` on any `staticlib` bridge, `unset CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS` (a `staticlib` does not invoke a linker). Retain `RUSTC_WRAPPER=sccache` (installed at `/usr/bin/sccache`).
   - **Cargo Target Directory:** Strictly `--target-dir /home/antigravity/DnaCalc/BloodCell-wt-c3/target/rust-bridges` (or `CARGO_TARGET_DIR=.../target/rust-bridges`) — NEVER inside `$DNACALC_ROOT`.
   - **Global Build/Test Lock:** Wrap every `cargo build --release`, `cargo test`, `blood test`, and `blood build --release` in `flock /tmp/bloodcell-build.lock bash -c '...'` so at most 1 heavy LLVM/Cargo job runs across all 3 worktrees on the 4-vCPU / 15 GiB VM.
5. **Zero-`unsafe` Blood C-ABI Memory Contract:**
   - Fixed-width `@repr(C) @derive(Copy) pub struct Bc<Name>Buf { pub ptr: u64, pub len: u64, pub cap: u64 }` matching Rust `#[repr(C)]`.
   - Rust validates every input slice (`len == 0` safe even if `ptr.is_null()`, `len <= isize::MAX as usize`), UTF-8, wire framing bounds, and `MAX_WIRE_DEPTH = 128` before touching upstream crates (mandatory under `panic = "abort"`).
   - Blood passes `[u8]` + `mut out: BcBuf, mut err: BcBuf`, registers `defer free_buf(out)` and `defer free_buf(err)` immediately after the FFI call, and copies via `buf_copy(ptr, len, cap, mut dst.view_of_mut())` — **0 `unsafe` keywords and 0 `std.Unsafe` calls in `.blood`**.

---

## 3. Base-Compatibility & Zero-Overlap Proof (`BloodCell-wt-c3` @ `68322b5`)

Verified directly against `/home/antigravity/DnaCalc/BloodCell-wt-c3` (`68322b5644a58fb1d3e5a0166610d6c1763cb5b9`):

1. **Zero Track C Dependencies:** None of the 7 targets depend on `calc_session_types`, `calc_skin`, `calc_formula_kernel`, `calc_glyphs`, or `calc_grid_draw`.
2. **Zero Track A File Modifications:** Phase B1 edits **ZERO** files in `pkg/calc_{value,soft87,x87_hw,syntax,func,fml,engine,ffi,ovba_api,vba_bridge,xml,doc_model,doc}`.
3. **`pkg/calc_object_model` Base Check — `0` Missing Symbols on `68322b5`:**
   - `calc_macro_security::MacroSecurity` → already at `pkg/calc_fml/macro_security.blood:34` (`0` upstream diff between `df269046` and `a9b172f4`).
   - `calc_func::StoredReference` (`::Inline`, `::Tracked`) → already at `pkg/calc_func/udf.blood:121-124`.
   - `calc_func::catalogue().resolve_surface` → already at `pkg/calc_func/entry.blood:119` (`catalogue_resolve_surface`).
   - `calc_func::invoke` / `EvalServices` / `FunctionFault` / `FunctionCallScratch` → already at `pkg/calc_func/call.blood:610` (`invoke_values`) and `pkg/calc_func/services.blood:478,595,706` (`EvalEnv`, `FunctionFault`, `FunctionCallScratch`).
   - All `calc_value` types (`ExcelText`, `CellKey`, `GridArea`, `ReferenceLike`, `SheetId`, `NameId`, `MAX_COLUMNS`, `ArrayShape`, `CalcArray`, `CalcValue`, `CoreValue`, `WorksheetErrorCode`, `NumericMode`, `IdAllocator`) → all present in `pkg/calc_value/`.
   - The `df269046..a9b172f4` diff in `calc-object-model` (`src/object.rs` +20/-11: `ObjectKey::Note`, `ReportItem::ListRow(String, StoredReference)`, `ReportItem::Scenario(u32)`) uses only `StoredReference`, already present in `68322b5`.
4. **`pkg/calc_xll_values` Base Check — 3 Local Zero-Overlap Adapters (Inside `pkg/calc_xll_values` Only):**

| # | Upstream Rust Item (`a9b172f4`) | State on `BloodCell-wt-c3` (`68322b5`) | Zero-Overlap Adapter Inside `pkg/calc_xll_values` | Behavior After Track A Merges WA1 |
|---:|---|---|---|---|
| 1 | `CallableDescriptor { ..., hidden: false }` (`registration.rs:47`) | `pkg/calc_fml/callable.blood:429-440` has 9 fields (no `hidden`) and derives `@derive(Eq, Default, Show)` | Construct `let d: calc_fml.CallableDescriptor = std.Default.default()` and assign all 9 existing fields (`d.name = ...` through `d.asynchronous = ...`) | **100% source-compatible automatically** (`hidden` defaults to `false` via `Default.default()`)! |
| 2 | `calc_func::read_number_text(units, &reading())` (`values.rs:264`) | `pkg/calc_func/value_text.blood:55,203` exports `ReadContext.new(profile, date_system, now)` and `value_text_read_entry(units: [u16], context: ReadContext) -> Result<(f64, EntryFormat), Unread> needs { calc_soft87.Fpu }` | Implement 10-line local helper `pub fn xll_read_number_text(units: [u16], env: calc_func.CalcEnvironment) -> Result<Option<f64>, ()> needs { calc_soft87.Fpu }` in `pkg/calc_xll_values/values.blood` matching `calc_func::read_number_text` 1:1 (`Unread.Rejected -> .Ok(.None)` → `Coerced.Failed(FAILED)`; `Unread.NotModelled \| profile == .None -> .Err(())` → `"dc-snz.2: xlCoerce text parsing is not modelled"` → `Coerced.NotModelled`) | Identical 3-way semantics; can optionally forward to `calc_func.read_number_text` post-merge or keep permanently |
| 3 | `Option<&mut dyn calc_func::UserFunctionContext>` (`information.rs:56,73`) | BloodCell `pkg/calc_func` uses compile-time services rather than `dyn UserFunctionContext` | Define `pub service MacroWorkbook default MacroWorkbook.Null`, `pub service MacroInfoContext default MacroInfoContext.Null`, and `pub service AddinNames default AddinNames.Null` directly inside `pkg/calc_xll_values/workbook.blood` | `pkg/calc_host` provides concrete Blood layers in Phase B2 (zero `pkg/calc_func` churn) |

---

## 4. Mandatory Pre-Code Complication Audits (Bucket 1 / 2 / 3 — All 7 Targets)

### Target 1 — `calcvba-office` Bridge (`tools/bridges/calcvba-office-bridge` + `pkg/calc_vba_office_api` + `pkg/calc_vba_office_bridge`)

- **Upstream Usage Verified:** `crates/calc-host/src/automation/macro_code.rs` (1,547 L) & `macro_editor.rs` (422 L); `CalcVBA@8f658e99` diff vs cached `7b16800` in `crates/calcvba-office/` touches ONLY `src/folder.rs` (+12/-5) and `tests/it/folders.rs` (+29/-0) — `lib.rs`, `directory.rs`, `storage.rs`, `compression.rs` are 100% identical; `default-features = false` excludes `zip`, `quick-xml`, and `calcvba-project`.
- **Stateless Replay Architecture (Handling Private Upstream Fields):**
  - `calcvba_office::Project` (`pub(crate) root`, `original`, `excel_host`; `Module.text_offset`) has private fields that external bridge code cannot construct directly.
  - Exposing **3 stateless methods** on `pub shareable service VbaOfficeBridge` (`read_bin`, `apply_ops(base_bin, ops, serialize)`, `form_files(base_bin, ops, form_name)`) avoids stateful C handles, global tables, and leaks:
    - `read_bin(bytes, limits, for_execution)` calls `Project::read_bin_for_execution` when `for_execution == true` else `Project::read_bin_with_limits` (preserving `Error::Locked` detection so `calc_host` falls back to `read_bin_for_execution` on signed workbooks!).
    - `apply_ops(base_bin, ops, serialize)` loads `base_bin` via `read_bin` (or `read_bin_for_execution` when `!serialize` on locked/signed inspection), replays the algebraic `VbaOfficeOp` list in order (`AddWorkbookDocument`, `AddWorksheetDocument`, `RemoveDocument`, `PutModule`, `SetModuleSource`, `RenameModule`, `RemoveModule`, `PutForm`, `SetProperties`, `AddReference`, `RemoveReference`), and calls `project.to_bin()` **only when `serialize == true`** (preserving read-only inspection on signed projects where `to_bin()` fails and preserving transactional rollback in `WorkbookAutomation::change`).
    - `form_files(base_bin, ops, form_name)` replays `ops` and calls `project.form_files(form_name)` returning `VbaFormFiles { frm: str, frx: Vec<u8> }`.
  - **5 C-ABI Symbols (`bc_vba_office_*`):** `bc_vba_office_buf_free`, `bc_vba_office_buf_copy`, `bc_vba_office_read_bin`, `bc_vba_office_apply_ops`, `bc_vba_office_form_files`. Status codes: `0=OK`, `1=Io`, `2=Invalid`, `3=Limit`, `4=Codepage`, `5=BAD_INPUT` (→ `Invalid`), `6=Encoding`, `7=NoProject`, `8=Locked`, `9=Unsupported`.
- **Complication Classification:**
  - **Bucket 1 (Essential Invariants):** Exact `ReadLimits` defaults (`256 MiB` workbook, `16 MiB` project, `2 MiB` directory, `1024` modules, `4 MiB` module, `16 MiB` total source); exact `VbaOfficeError` 8-variant split (especially `Locked` vs `NoProject` vs `Limit` vs `Codepage(u16)` vs `Encoding(u16)`); `SetModuleSource` case-insensitive module match (preserving `macro_code.rs:336` chart GUID `00020820-` → `00020821-`, `:671` imported source, `:982` `VB_Exposed` toggle); `VbaModule.code()` (strips `Attribute ` lines, joins with `"\r\n"`), `VbaModule.attribute(name)`, and `VbaModule.host_document_type()` (pure string check on `VB_Base` GUID) implemented purely in `pkg/calc_vba_office_api` with zero FFI hop; `ReferenceKind::{Registered, Project, Control}` with exact 16-byte GUID & cookie; `Module.text_offset` preserved for Campaign 5 `calc_vba`.
  - **Bucket 2 (Upgradeable in Blood):** Replace lifetime/mutable Rust `Project` handle with stateless `pub shareable service VbaOfficeBridge` + `VbaOfficeOp` replay + `Null`/`Mock` layers in pure `pkg/calc_vba_office_api` (`caps: []`, zero `ffi`).
  - **Bucket 3 (Accidental Rust Ceremony):** Rust `std::io::Error` boxing inside `Error::Io` flattened to `VbaOfficeError.Io { detail: str }`; `files` feature (`export_folder`/`from_folder` used only in non-wasm Campaign 5 `calc-vba`) excluded via `default-features = false`.

---

### Target 2 — `calcforms` Bridge (`tools/bridges/calcforms-bridge` + `pkg/calc_forms_api` + `pkg/calc_forms_bridge`)

- **Upstream Usage Verified:** `crates/calc-host/src/automation/{form_design.rs (961 L), macro_code.rs}`; `CalcForms@1a38c09e` diff vs cached `65a32c4` touches ONLY `Cargo.toml` (+1/-1 dev-dep rev bump) — all `.rs` files in `calcforms-designer` and `calcforms-formfile` are 100% identical.
- **Stateless `(frm, frx, project)` Architecture (Handling Private Upstream Fields):**
  - `calcforms_formfile::FormFile` (`source`, `original`, `Header.{lines,utf8}`, `Folder.clsid`, `FormData.{before,runs,count,after}`) has private fields.
  - Mirrors `calc-host`'s own persistence model (`FormFile::encode()` ↔ `FormFile::open(frm, frx, project)`), exposing **6 stateless methods** on `pub shareable service FormsBridge`:
    1. `blank(name, width, height) -> FormEncoded` (`calcforms_designer::blank` + `encode` + snapshot)
    2. `open(frm, frx, project) -> FormEncoded` (`FormFile::open` + `encode` + snapshot)
    3. `apply(frm, frx, project, command_json) -> FormEncoded` (`FormFile::open` + `calcforms_designer::apply` for all 11 ops `"add"`, `"delete"`, `"rename"`, `"move"`, `"resize"`, `"order"`, `"set"`, `"add_page"`, `"delete_page"`, `"move_page"`, `"set_page"` + `encode` + snapshot)
    4. `set_header(frm, frx, project, key, value) -> FormEncoded` (`FormFile::open` + `file.header.set` for `ClientLeft`/`ClientTop` + `encode` + snapshot)
    5. `describe_form(frm, frx, project) -> str` (`calcforms_designer::form(&file)` JSON string)
    6. `describe_control(frm, frx, project, node_id) -> Option<str>` (`calcforms_designer::control(node_by_id(&file.root, node_id))` JSON string, `.None` on status `2`)
  - **8 C-ABI Symbols (`bc_forms_*`):** `bc_forms_buf_free`, `bc_forms_buf_copy`, `bc_forms_blank`, `bc_forms_open`, `bc_forms_apply`, `bc_forms_set_header`, `bc_forms_describe_form`, `bc_forms_describe_control`. Status codes: `0=OK`, `1=FormsError`, `2=NotFound` (`describe_control` → `Option.None`), `5=BAD_INPUT`.
- **Complication Classification:**
  - **Bucket 1 (Essential Invariants):** Exact `(frm_text, frx)` binary round-trip fidelity (`.frm` UTF-8 text from `file.header.text()`, `.frx` binary from `file.encode()?.1`); all 15 `FormControlKind` variants (`Label`, `CommandButton`, `TextBox`, `CheckBox`, `OptionButton`, `ToggleButton`, `ListBox`, `ComboBox`, `Frame`, `MultiPage`, `TabStrip`, `ScrollBar`, `SpinButton`, `Image`, `RefEdit`) + pure Blood `class_name()`, `library()`, `is_check()`, `has_font()`; `FormFolderSnapshot` caching `folder.form.record.size(10)` (and preserving error string if malformed); `FormNodeSnapshot` caching `id`, `name`, `class_id`, `kind`, `nested`, `tab_items`/`tab_items_error`, `tabs`/`tabs_error`; `FormSnapshot` caching `header_name`, `client_left`, `client_top`; exact verbatim `FormsError { detail }` messages; wire `MAX_WIRE_DEPTH = 128` alongside `calcforms-formfile`'s own `MAX_DEPTH`.
  - **Bucket 2 (Upgradeable in Blood):** Stateless `pub shareable service FormsBridge` + `Null`/`Mock` layers in pure `pkg/calc_forms_api` (`caps: []`, zero `ffi`).
  - **Bucket 3 (Accidental Rust Ceremony):** `serde_json::Value` tree passing across FFI replaced by compact UTF-8 JSON strings (`command_json` in, `describe_form`/`describe_control` JSON out) decoded cleanly on the Blood side via `std.json.{Cursor, Pull}` when needed.

---

### Target 3 — `pkg/calc_clock` (`crates/calc-clock`: 2 src files, 344 LOC, 5 unit tests)

- **Complication Classification:**
  - **Bucket 1 (Essential Invariants):**
    - `PROG_ID = "DnaCalc.Clock"`.
    - `LAST_TICK: u64 = 1u64 << 53u64` (`9_007_199_254_740_992`, last exact consecutive `f64` integer), `LONGEST_DEBT = 1s`, `HANDOVER = 1s`.
    - **Case-sensitive** localized boolean tables: `RUNNING = ["TRUE", "1", "WAHR", "VRAI", "VERDADERO", "VERDADEIRO", "VERO", "WAAR"]` (8), `PAUSED = ["FALSE", "0", "FALSCH", "FAUX", "FALSO", "ONWAAR"]` (6).
    - `Controls.read(strings: [str])`: requires `len in 2..=6`, `strings[0]` non-empty, `strings[1] == "tick"` (exact lowercase); empty optional slots `""` take defaults (`"1"`, `"TRUE"`, `"0"`, `"0"`); rate replaces all `','` with `'.'`, parses `f64`, computes exact `period = try_from_secs_f64(1.0 / rate)` rejecting `<= 0`, `NaN`, `Inf`, overflow (`>= 2^64` s), or underflow to `0` ns; `steps`/`resets` parse unsigned `u64` strictly.
    - `Ticker.change`: reset change (`resets != controls.resets`) zeroes `tick` and `owed` (taking precedence over step); step advances `tick = min(tick + 1, LAST_TICK)` ONLY when `!self.controls.running && controls.steps > self.stepped` (high-water mark prevents Undo/Redo double-steps); running/period toggle zeroes `owed`; `stepped = max(stepped, controls.steps)`.
    - `Ticker.advance(elapsed, ready)`: stops when `!running || tick == LAST_TICK`; `owed = owed.saturating_add(elapsed)`; fires at most 1 tick when `ready && owed >= period` (`owed -= period`, `tick += 1`); caps `owed = min(owed, period.saturating_add(LONGEST_DEBT))`.
    - `Server`: `connect` (updates/creates model, sets `topic = Some(id), waiting = false, alone = 0`), `disconnect` (clears `ended`, `topics`, and model's active topic if matching), `advance` (evicts orphan models at `alone >= HANDOVER`; advances active models with `ready = !waiting`; marks replaced topics `ended = true` at `replaced >= HANDOVER` in `BTreeMap` key order), `refresh` (emits `(topic, Update.Tick { tick })` for waiting models in `BTreeMap` model-name order, then drains `ended` as `(topic, Update.Replaced)`).
  - **Bucket 2 (Upgradeable in Blood):**
    - Rust `std::time::Duration` stores `(secs: u64, nanos: u32)` (max ~584B years), whereas Blood `std.time.Duration` stores `ns: i64` (max ~292 years, overflows on `rate = 1e-12`). Define `@derive(Copy, Eq, Ord, Show) pub struct ClockDuration { pub secs: u64, pub nanos: u32 }` (with `ZERO`, `from_secs`, `from_millis`, `from_nanos`, `try_from_secs_f64`, `saturating_add`, `checked_sub`, `from_std`, `to_std`) for 100% range fidelity with zero `i64` overflow!
    - Use `std.BTreeMap<str, ClockModel>` and `std.BTreeMap<i32, ClockTopic>` directly for deterministic refresh ordering.
  - **Bucket 3 (Accidental Rust Ceremony):** `#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]` attributes removed (Blood packages with `caps: []` are natively portable).

---

### Target 4 — `pkg/calc_uncertain` (`crates/calc-uncertain`: 1 src file, 271 LOC, 6 unit tests)

- **Complication Classification:**
  - **Bucket 1 (Essential Invariants — 0-ULP Bit-Exact):**
    - Constants: `FUNCTION = "DNACALC.UNCERTAIN"`, `DESCRIPTION`, `ARGUMENTS` (exact 5 `(name, doc)` pairs: `"name"`, `"low"`, `"middle"`, `"high"`, `"run"`), `TENTH = 1.281_551_565_544_600_4`, `END = 2.0`, `DECK = 100u32`.
    - Exact deterministic RNG & LHS-100 stratification:
      - `seed(name)`: FNV-1a 64-bit (`offset = 0xcbf2_9ce4_8422_2325u64`, `prime = 0x0000_0100_0000_01b3u64`) over Unicode-trimmed, Unicode-lowercased scalar `u32` values hashed as 4 little-endian bytes, finalized with SplitMix64 (`^ (>> 30) * 0xbf58_476d_1ce4_e5b9`, `^ (>> 27) * 0x94d0_49bb_1331_11eb`, `^ (>> 31)`).
      - `key(i) = mixed(seed.wrapping_add((i.to_u64() + 1u64).wrapping_mul(0x9e37_79b9_7f4a_7c15u64)))`.
      - `share(name, index)`: `first = index - (index % 100u32)`; counts `at in 0u32..100u32` where `other = first + at` does not overflow `u32` (`at <= u32::MAX - first`) and `(key(other), other) < (key(index), index)`; `within = ((own_key & 0xffff_ffffu64).to_f64() + 0.5) / 4_294_967_296.0`; returns `(place.to_f64() + within) / 100.0`.
    - Exact Wichura AS 241 (`PPND16`) rational polynomial coefficients & evaluation order:
      - Central (`|share - 0.5| <= 0.425`): degree-7 / degree-7 Horner polynomial.
      - Tail (`|share - 0.5| > 0.425`): `tail = if off < 0.0 { share } else { 1.0 - share }`; `far = std.f64.sqrt(-fdlibm_log(tail)) - 1.6`; degree-7 / degree-7 Horner polynomial; negate if `off < 0.0`.
    - **Exact 40-line `fdlibm` `e_log` (`libm-0.2.16/src/math/log.rs:63-118`)** — 9 exact `std.f64.from_bits` hex constants (`LN2_HI = 0x3fe6_2e42_fee0_0000`, `LN2_LO = 0x3dea_39ef_3579_3c76`, `LG1 = 0x3fe5_5555_5555_5593`, `LG2 = 0x3fd9_9999_9997_fa04`, `LG3 = 0x3fd2_4924_9422_9359`, `LG4 = 0x3fcc_71c5_1d8e_78af`, `LG5 = 0x3fc7_4664_96cb_03de`, `LG6 = 0x3fc3_9a09_d078_c69f`, `LG7 = 0x3fc2_f112_df3e_5244`, `X1P54 = 0x4350_0000_0000_0000`) and **no FMA**, using explicit bitmasks (`(ui & 0x7fff_ffff_ffff_ffffu64) == 0u64`, `(ui & 0xffff_ffffu64) == 0u64`) and `@overflow(wrap)` where needed so Blood's checked shifts/adds never trap. Guarantees **0-ULP bit-for-bit equality** on all 4 upstream witnesses:
      - `DEMAND.value("Demand", 1).to_bits() == 4_666_918_990_144_735_148u64`
      - `DEMAND.value("Demand", 2).to_bits() == 4_669_305_354_785_590_710u64`
      - `DEMAND.value("Demand", 1_000).to_bits() == 4_666_650_194_261_807_982u64`
      - `DEMAND.value("Omzet é", 5).to_bits() == 4_668_329_133_180_056_220u64`
    - Range & `Call` coercion: `Range.new` requires `low <= middle && middle <= high && is_finite(low) && is_finite(high)`; sign-preserving clamp at `0.0`; `Given<E>` coercion (`Text`, `Number` matching Rust `f64::to_string()`, `Truth`, `Empty`, `Error(e)` → `Fault.Given`, `Other` → `Fault.Value`); `run` bounds `0.0 <= run && run <= 4_294_967_295.0` truncated to `u32`.
    - **Mandatory Blood `v0.0.30` Exactness Rules for `pkg/calc_uncertain` (Worker W1-B):**
      1. **`Given.Number` (`f64::to_string()`):** Use `std.text.push_f64_shortest_compact(mut s, x)` (`std.sig:6922`) — **NOT** `std.text.push_f64_shortest` (which emits `"5.0"` for `5.0`) — paired with a small pure plain-decimal exponent-expansion helper when `'e'`/`'E'` appears, so `Given.Number` matches Rust `f64::to_string()` bit-for-bit on all finite `f64` values (including `5.0 -> "5"`, `-0.0 -> "-0"`, `1e16 -> "10000000000000000"`, `1e-5 -> "0.00001"`).
      2. **`seed()` Unicode whitespace trimming:** Trim using `std.text.is_whitespace(c: std.text.Char)` (`std.sig:7078`) over `std.text.chars(...)` — **NOT** ASCII-only `std.text.trim` — matching Rust `str::trim()` on all Unicode `White_Space` (e.g., `U+00A0` NBSP, `U+3000`).
      3. **`seed()` Unicode lowercasing:** Lowercase using `std.text.lower_char(c: std.text.Char)` (`std.sig:7069`) with explicit 2-scalar expansion for `U+0130` (`'İ'` → `0x69u32`, `0x0307u32`, the sole multi-scalar lowercase expansion in Unicode `0..0x110000`) — **NOT** 1:1 `std.text.lower`.
  - **Bucket 2 (Upgradeable in Blood):** Replace external `libm = "0.2"` crate with pure-Blood `@intrinsic("f64_sqrt")` + embedded 40-line `fdlibm_log` (`caps: []`, `deps: []`, zero `ffi`, zero `libm`, zero `unsafe`).
  - **Bucket 3 (Accidental Rust Ceremony):** `wasm_bindgen_test` cfg attributes removed.

---

### Target 5 — `pkg/calc_solver` (`crates/calc-solver`: 2 src + 1 test file, 674 LOC, 8 integration tests)

- **Complication Classification:**
  - **Bucket 1 (Essential Invariants):**
    - Complete public data model: `Problem { variables, objective, constraints }`, `Aim.{Minimize, Maximize, Reach { goal }}`, `Variable { from, to, whole }`, `Constraint { left, is_rel, right }`, `Term.{Variable, Result, Number}`, `Relation.{AtMost, Equal, AtLeast}`, `Linear { by, constant }`, `Options { tolerance: 1e-6, time: Option<Duration>, branches: Option<u64> }`, `Outcome { end, best }`, `End.{Solved, Missed, Infeasible, Unbounded, NotLinear { result }, Limit, Stopped, Failed { detail }}`, `Best { at, results, misses }`.
    - Linearity check: iterates `model.linear()` in result index order; first `.None` immediately returns `Outcome { end: .NotLinear { result }, best: .None }`.
    - Normalization & bound folding:
      - `Aim.Reach { goal }` appends `Term.Result(result) == Term.Number(goal)` and sets `Minimize` with zero objective; `objective: .None` sets `Minimize` with zero objective.
      - Accumulates `left - right {<=, ==, >=} 0`, moves constants to RHS, drops zero coeffs.
      - Single-variable constraint `by == [(v, 1.0)]` folds directly into `limits[v]`.
      - Contradicted bounds `from > to`: if `from - to > tolerance * max(|to|, 1.0)` → `End.Infeasible`; else snap `from = to` (handles `x == 0.1 + 0.2` AND `x == 0.3`).
      - Constant-only constraint (`by.is_empty()`): checked directly against `tolerance * max(|right|, 1.0)` → `End.Infeasible` if violated.
      - Empty variable list (`variables.is_empty()`): if all constant constraints hold, evaluates `problem.tried([], model, tolerance)`.
    - **Two-pass scaled/unscaled confirmation:** If Pass 1 (Ruiz-equilibrated) returns `Infeasible` or `Unbounded`, re-run Pass 2 without scaling; same verdict → return it; Pass 2 finds solution → accept it; disagreement (`Infeasible` vs `Unbounded`) → `End.Failed { detail: "infeasible or unbounded" }`.
    - **Mandatory post-solve rounding, clamping & independent `Model.trial` verification:** Each variable rounded (if `whole`) and clamped to `[from, to]`, then verified via `problem.tried`: checks bounds (`max(from - at, at - to) <= tol * max(|at|, 1.0)` and `(!whole || fract(at) == 0.0)`), per-constraint `miss` (`INF` if either side `None`, else violation `<= tol * max(|right|, 1.0)`), and objective validity (`Reach` within tolerance; `Minimize`/`Maximize` `results[obj].is_some()`). If solver returned `Solved` and `!met`, downgrades to `End.Missed` while preserving `best: .Some(best)`!
    - **Turn-based stopping & resource limits:** `TURN = 100ms`; periodically polls `std.time.Timer.elapsed_ns()` against `options.time` (`End.Limit`) and `TURN` boundary against `model.goes_on()` (`End.Stopped`), and B&B nodes against `options.branches` (`End.Limit`), preserving any feasible incumbent in `best`.
  - **Bucket 2 (Upgradeable in Blood — Pure-Blood LP + MILP Engine, Zero `ffi`, Zero `libm`, Zero `unsafe`):**
    - Replace `microlp = "=0.9.0"` + `web-time` patch with a clean pure-Blood solver inside `pkg/calc_solver`:
      1. **Ruiz Equilibration (`simplex.blood`):** 8 passes of row/column `sqrt(max(|a_ij|))` scaling on Pass 1 (skipped on Pass 2 confirmation); eliminates the `1e12` condition number in `known_answers` and `1000×` scaling in the 3,000-model fuzz test.
      2. **Bounded-Variable Revised Primal Simplex (`simplex.blood`):** Sparse column storage (CSC) for `A` + dense `m × m` LU basis factorization with partial pivoting (refactorized every `50` pivots or residual `> 1e-7`, product-form eta updates between refactorizations). Native `[l_j, u_j]` variable bounds (`AtLower`, `AtUpper`, `FreeZero`) with single-step bound flips. Phase I piecewise-linear bound-infeasibility objective; Phase II optimality with **Harris two-pass ratio test** (`primal/dual tol = 1e-7`, `pivot tol = 1e-9`) and automatic **Bland's anti-cycling fallback** after `20` consecutive degenerate pivots. Solves `40×60` (`2,400` vars × `100` rows) in milliseconds!
      3. **Dual Simplex Warm-Start (`simplex.blood`):** Re-optimizes Branch-and-Bound child nodes from parent dual-feasible basis after tightening `x_j <= floor(v)` or `x_j >= ceil(v)`.
      4. **Branch-and-Bound MILP (`mip.blood`):** Pre-tightens integer bounds (`ceil(l - 1e-9)`, `floor(u + 1e-9)`); best-first / depth-first node selection; branches on most-fractional integer variable (`min |fract(x_j) - 0.5|`); prunes on `node_lb >= incumbent - 1e-7`; enforces `options.branches`, `options.time`, and `TURN = 100ms` `model.goes_on()` via `std.time.Timer` (`needs { std.sys.Clock }` — library strictly `caps: []`, `test_caps: [.Clock]` so tests run deterministic suites under `std.sys.Clock.Test` and upstream test #7 wall-clock stop/limit under `std.sys.Clock.Live`!).
    - `Model` trait modeled as a Blood trait `pub trait SolverModel` (with `fn trial`, `fn linear`, `fn goes_on`) so `calc_host`'s `OnFastCalc` and test models pass mutable state cleanly with zero vtable overhead.
  - **Bucket 3 (Accidental Rust Ceremony):** `AS_GOOD_AS_INFINITE = 2^52` `microlp` bound-overflow workaround eliminated (native bounded simplex handles arbitrary finite bounds like `1e16` directly); `crates/web-time` & `wasm_bindgen` `Date.now` shims eliminated via `std.sys.Clock`.

---

### Target 6 — `pkg/calc_xll_values` (`crates/calc-xll-values`: 12 src files, 2,055 LOC, 11 unit tests)

- **Complication Classification:**
  - **Bucket 1 (Essential Excel Invariants):**
    - All `numbers.rs` XLOPER12 type bitflags (`XL_NUM=1`..`XL_INT=2048`, `XL_BIG_DATA`, `XL_FREE=0x1000`, `DLL_FREE=0x4000`, `TYPE_MASK=0x0fff`), callback return codes (`SUCCESS=0`..`NOT_CLUSTER_SAFE=512`), flags (`XL_COMMAND=0x8000`..`XL_PROMPT=0x1000`), macro/info/special numbers (`XLF_REGISTER=149`..`XL_DNA_{OBJECT,PANE,RIBBON}`), `UNCALCED_RETURN`.
    - `commands.rs`: exact **403** sorted `(i32, str)` `xlc*` command table (`0..=808`) with binary search `command_name`.
    - `XllSignature.parse`: all 28 `XllType` variants, `%` wide suffix ONLY on `C/D/F/G/K/O`, trailing flags `!`/`#`/`$`/`&` (no repeats, no type after flags), max 255 args, `>` and `1..=9` forbidden as args, `X`/`O`/`O%` forbidden as return, async `X` requires single `X` + `>` return + no `&`, `#` and `$` mutually exclusive, `InPlace(1..=9)` must point to 1-based non-`X` pointer arg, `volatile |= macro_equivalent && any(allows_reference)`.
    - `whole_argument`: exact Excel 16.0.20729 half-rounding (`nearest(n) = if n < -0.5 { trunc(n - 0.5) } else { trunc(n + 0.5) }` → `0.5 -> 1`, `-0.5 -> 0`, `-0.6 -> -1`, `-1.5 -> -2`; `UShort` uses `abs(n)` so `-0.5 -> 1`; `Int|IntPointer` special lower half-step `(-2147483649.0, -2147483648.5] -> -2147483648.0`).
    - `coerce_mask` & `coerce`: exact priority `[XL_NUM, XL_STR, XL_BOOL, XL_INT, XL_MULTI, XL_ERR]`; error converts ONLY to `XL_MULTI` else `Coerced.Failed(error_operand_code)`; `XL_INT` never short-circuits on `Number`; `Text -> XL_NUM|XL_INT` via locale `xll_read_number_text -> Result<Option<f64>, ()>` (`value_text_read_entry`); `Number|Logical|Empty|Missing -> XL_STR` via `worksheet_value("CONCATENATE", [value])`; `dc-snz.2:` refusal propagation as `Coerced.NotModelled`.
    - `error_number` (`0, 7, 15, 23, 29, 36, 42, 43`), `normalize_return` (non-finite → `#NUM!`, `Missing|Empty` → `0.0`), `worksheet_name` (`614 -> "FILTER"`, `calc_func.binary_function`, binary search on 112-entry `LATER_WORKSHEET_FUNCTIONS` `485..=597` minus `524`), `rectangle` (0-based inclusive XLREF12 → 1-based `GridArea`), `sheet_by_name` (folded full match, else bare name in selected/sole book).
    - `RegistrationDocs` (PyXLL trailing `.#` trimming, async arg count adjustment, `arg1..N` defaults, `!0` strip on `http://`/`https://`/`file://`, `CallableParameter.with_dots`) and `function_info` (via `calc_xml.XmlReader` over `http://schemas.excel-dna.net/intellisense/1.0`, `function_info_rows` `"FunctionInfo"` header, `function_info_file`).
    - `INFORMATION` 25-entry table (`XLF_GET_WORKSPACE(2) -> "16.0"`, `XLF_GET_WORKSPACE(44)` N×3 array / `#N/A` without workbook); `leads_nowhere` & `is_address` exact Excel 16.0.20729 rules; `AddinRibbon` & `Toolbars` (bars `1` and `10`, `OWN` 19 built-in names, gap normalization + `GET.TOOLBAR(1)` gap-carry quirk, Office 2009 `customUI` XML escaping, revision counter, `VecDeque` event queue).
  - **Bucket 2 (Upgradeable in Blood):**
    - Replace `thread_local! READING` + `Drop` guard with compile-time `pub service XllReadingEnv default XllReadingEnv.Default` (deterministic, zero hidden TLS).
    - Replace `Option<&dyn MacroWorkbook>` + `Option<&mut dyn UserFunctionContext>` with compile-time `pub service MacroWorkbook default MacroWorkbook.Null`, `pub service MacroInfoContext default MacroInfoContext.Null`, and `pub service AddinNames default AddinNames.Null` (zero vtables, zero `RefCell`).
    - `SheetMap` backed by `Map<calc_value.SheetId, u64>` + `Vec<calc_value.SheetId>` (`O(1)` 1-based handle decode).
  - **Bucket 3 (Accidental Rust Ceremony):** `OwnNames<'a, S>` (`RefCell` interior-mutability adapter) replaced by `AddinNameMap` / `AddinNames` service; `struct Given<'a>` `PreparedArguments` boilerplate eliminated by calling `calc_func.invoke_values` directly.

---

### Target 7 — `pkg/calc_object_model` (`crates/calc-object-model`: 18 crate `.rs` + 3 test `.rs` + 9 JSON + 1 TSV, 34 tests)

- **Pure Static Asset Strategy (Zero Runtime `$DNACALC_ROOT` Dependency, `caps: []`):**
  - All 9 `descriptor/*.json` (`4,557,889 B` raw) compress via level-9 raw deflate to **`201,020 B` (`~196.3 KB`, ~22.7×)**; `data/command-bars.tsv` (`84,638 B` raw) compresses to **`17,370 B` (`~17.0 KB`, ~4.9×)**.
  - Mechanically generate two compact `.rodata` files from `$DNACALC_ROOT/crates/calc-object-model/` @ `a9b172f4`:
    - `pkg/calc_object_model/descriptor_bundle.blood`: raw-deflate byte chunks (`<= 16 KiB` each for fast Blood parsing/LLVM compile) + `pub fn descriptor_bundled_json_parts() -> ...` inflating via pure `std.compress.deflate.inflate_raw(chunk, max_out)` (`caps: []`).
    - `pkg/calc_object_model/command_bars_data.blood`: raw-deflate byte chunks (`~17.0 KB`) + `pub fn command_bars_bundled_tsv() -> str`.
  - Add a **live `$DNACALC_ROOT` byte-for-byte anti-drift test** in `descriptor_tests.blood` (`test_caps: [.Env, .Fs, .Stdio]`) that reads all 9 `descriptor/*.json` files and `data/command-bars.tsv` directly from `$DNACALC_ROOT` and asserts exact byte equality against the inflated bundles! Also read `$DNACALC_ROOT/docs/user/macros.md` (`guide_tests`) and `$DNACALC_ROOT/crates/calc-xll-reference/traces/2026-11-14-om-probes/trial-1/om-e11.tsv` (`relative_addresses_match_the_retained_excel_e11_trace`) directly from `$DNACALC_ROOT` (never vendoring traces!).
- **Complication Classification:**
  - **Bucket 1 (Essential Excel / COM Invariants):**
    - Exact 6-library descriptor load order (`Excel`, `Office`, `AddInDesignerObjects`, `Accessibility`, `MSForms`, `VBIDE`), first-wins `by_name`/`by_guid`/`by_library_name` precedence, base-interface inheritance stopping at `IDispatch`/`IUnknown`, `first_item` (`Watches = 0`, all others `1`), `direct_members` synthesis (slot 7+, `_Dummy*` skip, `lcid` before `Put`/`Putref` value, non-`VOID` return → `RHS` `[out, retval]`), strict `reach`/`needs` overlay validation (reject unknown members), `TypeRef.parse` & `underlying`, `Guid.parse`.
    - All 15 `AutoValue` variants, `scode = 0x800A_0000 | (n & 0xFFFF)`, CVErr `2000/2007/2015/2023/2029/2036/2042/2043`, `AutoArray` (`Vector` vs `Matrix` with arbitrary lower bounds, 1-row collapse in `function_result`), `Currency` `10_000.0` scaling, non-finite `R4`/`R8` rejection.
    - All **38** `ObjectKey` variants (incl. `a9b172f4` `Note { reference, serial }`), all **108** `ReportItem` variants (incl. `ListRow(str, StoredReference)`, `Scenario(u32)`), all **25** supporting key enums in `object.rs` (+ `RangeAxis` moved from `geometry.rs` = **26** supporting enums total), `ObjectKey.is_one_object` exact Excel 16.0.20625 table, `ReportItem.chart_part` (29 variants).
    - `Call.newest` underscore-prefix fallback (`_SaveAs` → `SaveAs`), `AutoError` 7 variants & exact `number`/`description` (`1004`, `0x80040201`, `70`, `0x80020005`, `0x8002000E`, `0x8002000B`), `Handlers` duplicate/typo startup failure contract, `coverage()` report.
    - All 14 `Capability` keys + `in_words()` + 4 `allowed_in_guarded()` (`UiDialog`, `UiFileDialog`, `Clipboard`, `Print`); all 31 `Need` keys + `native.code:dll`/`native.code:dylib` aliases; exact `31 × 7` `HostKind.provision` matrix; `check_availability` checked BEFORE policy and BEFORE `NotModelled`.
    - Portable Range geometry (`geometry.blood`): exact E6/E11/X19 A1/R1C1 formatting, `RelativeTo`, zero-offset omission, whole-sheet `$1:$1048576` vs `$A:$XFD` by `RangeAxis`, `address_default`, `union` (2..=30 refs, same-sheet 1004, duplicate drop, vertical same-width merge only), `integer` using `std.f64.round_ties_even` + `True -> -1` + `&H` hex, `item` 1-based Euclidean wrap, `offset`/`resize` multi-area `dc-1nbp.6` refusal, `count_value` widening past `i32::MAX`.
    - `ValuesOnly` & `WorksheetFunction`: all 420 `WorksheetFunction` members, `_` → `.` uppercase catalogue mapping, `Application.<name>` returning worksheet error vs `WorksheetFunction.<name>` raising 1004 (`"Unable to get the {name} property of the WorksheetFunction class"`), trailing `Missing` trim, `Book1` shell + `"needs a workbook: open in DNA Calc"`, `Creator == 0x5843454C`, `AutomationSecurity == 1`.
    - `xlDnaObject` (`addin_calls.blood` + `addin_events.blood`): exact wire verbs (`get`/`put`/`call`/`release`/`listen`/`event`/`cancel`/`describe`/`constant`/`message`/`runs`), `put` padding, zero-arg `Get` `dispid == 0` default-member forwarding, `Bool -> I4(-1/0)`, RLE letter packing (`1_048_576` / `32_767` caps), 5-interface `EVENTS` table, `*Calculate` dedup, synchronous `Before*` cancel propagation.
    - `CommandBars` (`command_bars.blood`): all 208 built-in bars + 3,142 controls, `Ribbon` (`token=2`, `control=4`, excluded from `BAR_LIST.children`), BFS `FindControl`/`FindControls`, `Popup` alias, `DESIGN_MODE=1605` global sync, `SelectedCellFilter` (`12232/12233/12234`), `Style` `0..=15`, `State` `-1/0/2`, `Priority` `0..=7`, `FaceId` `0..=0xffff`, `LONGEST_TEXT=255`, `plain_caption` `&` unescaping, `detach(workbook)`, `Combo` `Choices` 10 members.
  - **Bucket 2 (Upgradeable in Blood):**
    - Replace `static DESCRIPTOR: OnceLock<Descriptor>` with an explicit immutable `Descriptor` value built once (`Descriptor.load_bundled()`) and borrowed by view (`d: Descriptor`) — zero hidden globals, 100% `caps: []`.
    - **Break the Rust `model.rs -> command_bars.rs` cycle cleanly:** In Rust, `ObjectModel::command_bars(&self)` returns `Option<Rc<CommandBars>>` only because of `Rc<RefCell<CommandBars>>` interior mutability. In Blood, `CommandBars` is a standalone mutable value (`mut bars: CommandBars`) plus an optional `pub service CommandBarsAccess` in `command_bars.blood` — giving `model.blood` **ZERO** dependency on `command_bars.blood`!
    - Place `RangeAxis` in `object.blood` (Wave W1) so `object.blood` has zero dependency on `geometry.blood`.
    - Replace `RefCell`/`Cell`/`Rc`/`Weak` in `AddinObjects`, `AddinEvents`, `CommandBars`, `ClassTable`, `PolicyChecker` with explicit `mut` receivers and compile-time Blood `service`s (`ObjectModel`, `ApplicationHost`, `EventSource`, `SheetControlHost`, `AddinMessageHost`, `AddinCommandRunner`).
    - Replace `thread_local! AS_APPLICATION` in `worksheet_function.rs` with an explicit `through_application: bool` parameter.
    - `HostKind.local()` uses `std.os.target()` (`caps: []`, returns `std.os.Os.{Linux, MacOs, Windows, Wasm}`).
    - `Handlers` maps `(InterfaceId, i32, InvokeKind)` to a `u32` handler tag / typed dispatch table (avoiding closure/fn-pointer map overhead while preserving `implements`, `implemented`, `coverage`, and duplicate/typo checks 100%).
  - **Bucket 3 (Accidental Rust Ceremony):** `impl<T: ApplicationHost + ?Sized> ApplicationHost for Rc<T>` removed; `build.rs` duplicating `#[path = "src/descriptor.rs"]` replaced by `descriptor_tests.blood` bundle + live `$DNACALC_ROOT` sync test; `Rc::into_inner` refcount trick in `addin_events::let_go` replaced by explicit `u32` refcount in `HeldObject` table inside `AddinObjects`.

---

## 5. Pinned Cross-Package & Blood `v0.0.30` Signatures

### 5.1 Verified Blood `v0.0.30` Standard Library & First-Party Signatures (`std.sig` / `pkg.sig`)

| Need | Verified Exact Blood `v0.0.30` Signature (`std.sig` line) | Consumers |
|---|---|---|
| Float bitcasts & math | `std.f64.to_bits(x: f64) -> u64` (:3195), `std.f64.from_bits(x: u64) -> f64` (:3196), `std.f64.sqrt(x: f64) -> f64` (:3206), `std.f64.abs(x: f64) -> f64` (:3212), `std.f64.is_finite(x: f64) -> bool` (:2487), `std.f64.{min, max, clamp}` (:2494-2501), `std.f64.{trunc, fract, floor, ceil, round, round_ties_even}` (:2552-2557) | `calc_clock`, `calc_uncertain`, `calc_solver`, `calc_xll_values`, `calc_object_model` |
| Parsing & shortest float | `std.num.parse_f64(s: str) -> f64 fails { std.Malformed }` (:3851), `std.text.parse_u64(s: str) -> u64 fails { std.Malformed, std.Overflow }` (:6849), `std.text.push_f64_shortest_compact(mut s: str, x: f64)` (:6922, + pure plain-decimal exponent-expansion helper when `'e'`/`'E'` appears for Rust `f64::to_string()` parity — NOT `push_f64_shortest` :6921) | `calc_clock`, `calc_uncertain`, `calc_xll_values`, `calc_object_model` |
| Text & Unicode | `std.text.is_whitespace(c: std.text.Char) -> bool` (:7078, full Unicode `White_Space` for `calc_uncertain`), `std.text.lower_char(c: std.text.Char) -> std.text.Char` (:7069, + explicit `U+0130` → `[0x69u32, 0x0307u32]` for `calc_uncertain`), `std.text.trim(s: str) -> str` (:6836, ASCII-only), `std.text.lower(s: str) -> str` (:6905, 1:1 simple lowercase), `std.text.replace(s: str, from: str, to: str) -> str` (:6841), `std.text.eq_ignore_ascii_case(a: str, b: str) -> bool` (:6902), `std.text.{from_utf8, from_utf8_slice}` (:6889, :6844), `std.text.chars(s: view str) -> std.text.Chars` (:6977), `std.text.Builder` (:6852), `std.utf16.utf8_to_utf16(s: str) -> Vec<u16>` (:7148) | All pure packages & bridges |
| Ordered & queue containers | `std.BTreeMap<K, V>` (:452-461), `std.VecDeque<T>` (:7266-7279), `std.Box<T>` (:2581-2584) | `calc_clock`, `calc_xll_values`, `calc_object_model` |
| Time & Clock service | `std.sys.Clock` (`Live`, `Fixed`, `Test`, `TestControl`) (:5354-5363, :6728-6738), `std.time.{Duration, seconds, millis, nanos, Timer}` (:7003-7012) | `calc_clock` (`from_std`/`to_std`), `calc_solver` (`TURN`/`time`) |
| Compression & JSON | `std.compress.deflate.inflate_raw(input: [u8], max_out: u64) -> Vec<u8> fails { Error }` (:923), `std.json.{Cursor, Pull}` (:1950-1979) | `calc_object_model`, `calc_forms_api` |
| OS & wrapping math | `std.os.target() -> std.os.Os` (`Linux`, `MacOs`, `Windows`, `Wasm`) (:3255-3256), `std.u64.{wrapping_add, wrapping_sub, wrapping_mul}` (:2946-2962), `std.Default.default() -> Self` (:2885-2886) | `calc_object_model`, `calc_uncertain`, `calc_xll_values` |
| Wire bytes | `std.bytes.Bytes.{with_capacity, zeroed, push_byte, push_u16_le, push_u32_le, push_u64_le, push_bytes, into_vec}` (:487-557), `std.bytes.{load_u16_le, load_u32_le, load_u64_le}` (:586-594) | `calc_vba_office_bridge`, `calc_forms_bridge` |

### 5.2 Pinned Inter-Package & Cross-Wave Service Contracts

```blood
// pkg/calc_vba_office_api/service.blood (Wave W1-A)
pub shareable service VbaOfficeBridge {
    fn read_bin(bytes: [u8], limits: VbaReadLimits, for_execution: bool) -> VbaProjectSnapshot fails { VbaOfficeError }
    fn apply_ops(base_bin: [u8], ops: [VbaOfficeOp], serialize: bool) -> VbaApplyResult fails { VbaOfficeError }
    fn form_files(base_bin: [u8], ops: [VbaOfficeOp], form_name: str) -> VbaFormFiles fails { VbaOfficeError }
}

// pkg/calc_forms_api/service.blood (Wave W1-A)
pub shareable service FormsBridge {
    fn blank(name: str, width: f64, height: f64) -> FormEncoded fails { FormsError }
    fn open(frm: [u8], frx: [u8], project: bool) -> FormEncoded fails { FormsError }
    fn apply(frm: [u8], frx: [u8], project: bool, command_json: str) -> FormEncoded fails { FormsError }
    fn set_header(frm: [u8], frx: [u8], project: bool, key: str, value: str) -> FormEncoded fails { FormsError }
    fn describe_form(frm: [u8], frx: [u8], project: bool) -> str fails { FormsError }
    fn describe_control(frm: [u8], frx: [u8], project: bool, node_id: u32) -> Option<str> fails { FormsError }
}

// pkg/calc_solver/types.blood (Wave W1-B)
pub trait SolverModel {
    fn trial(mut self, at: [f64]) -> Vec<Option<f64>>
    fn linear(mut self) -> Vec<Option<Linear>>
    fn goes_on(mut self) -> bool
}
pub fn solve<M: SolverModel>(problem: Problem, mut model: M, options: Options) -> Outcome needs { std.sys.Clock }

// pkg/calc_xll_values/workbook.blood (Wave W2-A)
pub service XllReadingEnv default XllReadingEnv.Default {
    fn environment() -> calc_func.CalcEnvironment
}
pub service AddinNames default AddinNames.Null { ... }
pub service MacroWorkbook default MacroWorkbook.Null { ... }
pub service MacroInfoContext default MacroInfoContext.Null {
    fn information(function: i32, operands: [calc_value.CalcValue]) -> Result<calc_value.CalcValue, (i32, str)>
}

// pkg/calc_object_model/model.blood (Wave W1-C — 12 methods; command_bars() decoupled to CommandBarsAccess for ZERO dep on command_bars.blood!)
pub service ObjectModel {
    fn application() -> ObjectRef
    fn identity_space() -> u64
    fn get_dynamic_property(target: ObjectRef, name: str) -> Option<Result<AutoValue, AutoError>>
    fn own_members(target: ObjectRef) -> Vec<Member>
    fn invoke(target: ObjectRef, call: Call) -> Result<AutoValue, AutoError>
    fn invoke_with_observation(target: ObjectRef, call: Call) -> Result<(AutoValue, Option<u32>), AutoError>
    fn record_observation_tag(tag: u32)
    fn take_changed_arguments() -> Vec<(u64, AutoValue)>
    fn runs_written_code(workbook: ObjectRef) -> bool
    fn resume_events()
    fn released(target: ObjectRef)
    fn record_refusal(error: AutoError)
}
```

---

## 6. Wave W0 Scaffold + Two-Wave Parallel Execution Plan & Programmatic Dependency Proof (`docs/PROCESS.md` §3.2)

### 6.1 Strictly Disjoint Worker Ownership

| Wave | Worker | Owned Files / Packages (100% Disjoint) | Depends On | Bulk-Wave Checks (Unlocked) |
|---|---|---|---|---|
| **W0** | **W0** (`scaffold`, pre-W1) | Creates the 9 minimal `pkg/*/package.blood` manifests (plus minimal 1-line `.blood` stubs so `workspace.blood` checks cleanly) and adds the 9 new members to `workspace.blood` **BEFORE Wave W1 launches**. Root `.gitignore` already has `*.a` (line 6), so root `.gitignore` is **NOT modified** (`workspace.blood` is the sole minimally touched shared file). | Base `68322b5` only | `blood check pkg/<new> --all-errors` succeeds for all 9 registered members |
| **W1** | **W1-A** (`bridges`) | `tools/bridges/calcvba-office-bridge/*`, `pkg/calc_vba_office_api/*`, `pkg/calc_vba_office_bridge/*`, `tools/bridges/calcforms-bridge/*`, `pkg/calc_forms_api/*`, `pkg/calc_forms_bridge/*` | W0 scaffold (+ Base `68322b5`); 100% peer-disjoint | `blood check` + `blood lint` on `*_api` (and `*_bridge` after locked Rust staticlib staging) |
| **W1** | **W1-B** (`leaf_math`) | `pkg/calc_clock/*`, `pkg/calc_uncertain/*`, `pkg/calc_solver/*` | W0 scaffold (+ Base `68322b5`); 100% peer-disjoint | `blood check pkg/{calc_clock,calc_uncertain,calc_solver} --all-errors` + `blood lint` |
| **W1** | **W1-C** (`om_foundation`) | `pkg/calc_object_model/` Wave 1 foundation (14 implementation files + W0 `package.blood`): `descriptor_bundle.blood`, `command_bars_data.blood`, `descriptor.blood`, `object.blood`, `value.blood`, `file_dialog.blood`, `model.blood`, `events.blood`, `sheet_controls.blood`, `policy.blood`, `geometry.blood`, `classes.blood`, `profile.blood`, `worksheet_function.blood` | W0 scaffold (+ Base `68322b5`); 100% peer-disjoint | `blood check pkg/calc_object_model --all-errors` + `blood lint pkg/calc_object_model` |
| **W2** | **W2-A** (`xll_values` + **Warm Wave Barrier Holder**) | `pkg/calc_xll_values/*` (12 `.blood` files + W0 `package.blood`; zero shared-file edits). **Holds warm barrier** (`docs/PROCESS.md` §3.5) until W2-B finishes, then runs consolidated check/lint + locked bridge build + locked `blood test` across all 9 packages! | W0 scaffold (+ Base `68322b5`; peer-disjoint from W2-B!) | Unlocked `blood check`/`lint`; after W2-B completes, runs locked consolidated tests |
| **W2** | **W2-B** (`om_upper_and_tests`) | `pkg/calc_object_model/` Wave 2 upper + tests (6 files): `values_only.blood`, `command_bars.blood`, `addin_calls.blood`, `addin_events.blood`, `descriptor_tests.blood`, `object_model_tests.blood` | W1-C (`calc_object_model` foundation) + W0 scaffold + Base `68322b5` | `blood check pkg/calc_object_model --all-errors` + `blood lint pkg/calc_object_model` |

### 6.2 Programmatic Cross-Wave Symbol Dependency Verification (`0` Forward Edges)

Executed directly via Python against the pinned symbol graph of all 11 wave modules (`W0` scaffold + `W1-A/B/C` + `W2-A/B`, covering all 12 `ObjectModel` methods including `released` & `record_refusal`, `xll_read_number_text`, and all verified `v0.0.30` stdlib symbols `push_f64_shortest_compact`, `is_whitespace`, `lower_char`) AND verified live against `$DNACALC_ROOT/crates/calc-object-model/src/**/*.rs` imports (confirming the Bucket 2 elimination of Rust's `model.rs -> command_bars.rs` back-edge):

```text
commands.rs entries: 403 (range 0..=808)
object.rs: ObjectKey=38, ReportItem=108, supporting_enums=25 (total enums=27, +RangeAxis=26)
descriptor/*.json (9 files): raw=4557889 B, deflate9_raw=201020 B
command-bars.tsv: raw=84638 B, deflate9_raw=17370 B
Rust ObjectModel methods (13): ['application', 'identity_space', 'command_bars', 'get_dynamic_property', 'own_members', 'invoke', 'invoke_with_observation', 'record_observation_tag', 'take_changed_arguments', 'runs_written_code', 'resume_events', 'released', 'record_refusal']
Blood ObjectModel methods (12): ['application', 'identity_space', 'get_dynamic_property', 'own_members', 'invoke', 'invoke_with_observation', 'record_observation_tag', 'take_changed_arguments', 'runs_written_code', 'resume_events', 'released', 'record_refusal']
--- PROGRAMMATIC CROSS-WAVE CHECK ---
Modules checked: 11 (W0: 1, W1: 8, W2: 2)
Defined symbols: 154 (+ 42 base/stdlib symbols)
Duplicate symbol definitions: 0
Missing symbols: 0
Valid base/stdlib edges (W->base): 51
Valid backward/same-worker edges (incl. W0->W1/W2): 49
Forward cross-wave edges (W_i -> W_j, j > i): 0
Intra-wave cross-worker edges (W_i peer -> peer): 0
Live Rust calc-object-model W1->W2 back-edges (before Bucket 2 decoupling): [('model', 'values_only'), ('model', 'command_bars'), ('profile', 'values_only')]
VERDICT: PASS (0 forward cross-wave edges, 0 intra-wave cross-worker edges, 0 missing symbols)
```

---

## 7. Critic Sign-Off Checklist (First-Pass Verification)

- [x] Exact pinned SHAs: `$DNACALC_ROOT` = `a9b172f498785559a47d425cad347145cf8f7a57` (`DNACALC_DIRTY=0`), `BloodCell-wt-c3` = `68322b5644a58fb1d3e5a0166610d6c1763cb5b9`, `CalcVBA` = `8f658e997e963073a7bb6821623e1382539bc5af`, `CalcForms` = `1a38c09ebfa8c53434222df1e7d23f168768550f`, Blood = `v0.0.30`.
- [x] Exact on-disk file, LOC, asset-size, and test counts across all 7 targets (`64` upstream tests total, correcting `calc-object-model` from 33 to exact `34`).
- [x] Complete Bucket 1 / 2 / 3 audits for all 7 targets with zero dropped Excel invariants (`fdlibm` 40-line `e_log`, Ruiz-scaled Bounded-Variable Revised + Dual Simplex + Harris/Bland + Branch-and-Bound, stateless `VbaOfficeBridge`/`FormsBridge`, chunked raw-deflate + live `$DNACALC_ROOT` anti-drift check).
- [x] Complete Purity & Isolation Matrix (`7` pure `caps: []` zero-`ffi` zero-`unsafe` zero-`libm` packages + `2` Law S1 bridges with `Ffi.common: Link`, atomic staging, online first Cargo fetch, `mold` env stripping, `target/rust-bridges`, `flock /tmp/bloodcell-build.lock`).
- [x] Base-compatibility & zero-overlap proof on `68322b5` (`0` missing `calc_object_model` symbols; `3` local zero-overlap adapters in `pkg/calc_xll_values`; `0` Track A/C edits).
- [x] Programmatic cross-wave dependency check passing with **`0` forward cross-wave edges**, **`0` intra-wave cross-worker edges**, and **`0` missing symbols**.
