# `calc_vba_bridge` (`pkg/calc_ovba_api` + `pkg/calc_vba_bridge` + `tools/bridges/calcvba-bridge` + C2 Harness) — Rust ↔ BloodCell Sync Map

- **Status:** Implemented (C2-0) & Verified Synced at `a9b172f4` (`CalcVBA@8f658e99`, Work Area 1b **B1**)
- **Synced Rust Baseline (`$DNACALC_ROOT`, strictly read-only):** `DnaCalc/DnaCalc` @ `a9b172f498785559a47d425cad347145cf8f7a57` (`master`, synced from `df269046`)
- **Pinned External Rust Crate (`CalcVBA`):** `https://github.com/DnaCalc/CalcVBA.git` @ `8f658e997e963073a7bb6821623e1382539bc5af` (`calcvba-ovba` `0.1.2`, bumped from `7b168006`; `0` deltas in `crates/calcvba-ovba` verified via `git diff --stat`)
- **Blood Toolchain:** `v0.0.30`
- **Oracle Root Env Var:** `$DNACALC_ROOT` (default `../DnaCalc`; strictly read-only, never vendored)
- **Companion Pre-Code Audit:** [`docs/design/calc_vba_bridge-audit.md`](calc_vba_bridge-audit.md)
- **Diff Commands for Future Syncs:**
  ```bash
  git -C "$DNACALC_ROOT" log a9b172f498785559a47d425cad347145cf8f7a57..HEAD -- \
    crates/calc-doc/src/vba_write.rs \
    crates/calc-doc/src/xls/cfb.rs \
    crates/calc-doc/src/xls/cfb_write.rs \
    crates/calc-doc/Cargo.toml \
    crates/calc-doc/tests/vba_writer.rs
  ```
  *(Also inspect `git -C "$DNACALC_ROOT" diff a9b172f498785559a47d425cad347145cf8f7a57..HEAD -- Cargo.lock` for any bump of the pinned `calcvba-ovba` revision.)*

---

## 1. Complete Rust → BloodCell File & Module Mapping

### 1.1 `$DNACALC_ROOT/crates/calc-doc` OVBA & CFB Surfaces

| # | Upstream Rust File (`$DNACALC_ROOT`) | LOC | BloodCell Destination | Disposition & Structural Notes |
|---:|---|---:|---|---|
| 1 | `crates/calc-doc/Cargo.toml` (`:25` `calcvba-ovba` git pin) | 1 | `tools/bridges/calcvba-bridge/Cargo.toml` | Pins exact `git = "https://github.com/DnaCalc/CalcVBA.git", rev = "8f658e997e963073a7bb6821623e1382539bc5af"` (`staticlib`, `panic = "abort"`, Cargo target dir `target/rust-bridges/`, `Cargo.lock` watched in `ensure_calcvba_bridge` **H2**). |
| 2 | `crates/calc-doc/src/vba_write.rs` (`:5,56-80`: `SourceModule`, `SourceModuleKind`, `From<WriteError>`, `write_vba_project`, `compress_vba_stream`) | 236 *(~30 bridge)* | `pkg/calc_ovba_api/{types.blood, service.blood}` + `pkg/calc_vba_bridge/live.blood` *(workbook wrapper `source_vba_package*` / `document_project` / `SessionVba` lands in C2-3 `pkg/calc_doc/vba_write.blood`)* | Core OVBA project write & `compress_vba_stream` round-trip guard exposed via pure `service OvbaBridge` in C2-0; high-level `.xlsm` blank-package wrappers consume `OvbaBridge` purely in C2-3. |
| 3 | `crates/calc-doc/src/xls/cfb.rs` | 4 | `pkg/calc_ovba_api/{types.blood, service.blood}` | Thin re-export of `Compound`, `EntryKind`, `SIGNATURE`, `is_compound` absorbed into `calc_ovba_api` (**B3-3**). |
| 4 | `crates/calc-doc/src/xls/cfb_write.rs` | 3 | `pkg/calc_ovba_api/{types.blood, service.blood}` | Thin re-export of `Node`, `write` absorbed into `calc_ovba_api` (**B3-3**). |
| 5 | `crates/calc-doc/src/encryption.rs` (`:194-206`, `:460-465` CFB open/read/write call sites) | *(CFB sites)* | `pkg/calc_doc/encryption.blood` *(C2-2)* calling `calc_ovba_api.OvbaBridge` | Uses `cfb_read_streams` (or `cfb_read_stream`) for `EncryptionInfo`/`EncryptedPackage` and `cfb_write` for `\x06DataSpaces` + encrypted streams. |
| 6 | `crates/calc-doc/src/xls/mod.rs` (`:87,130-151,295,799-801`) & `xls/raw.rs` (`:191`) | *(CFB sites)* | `pkg/calc_doc/xls/{mod,raw}.blood` *(C2-4)* calling `calc_ovba_api.{is_compound, OvbaBridge}` | Uses pure `is_compound`, `cfb_read_streams` (`\x05SummaryInformation`, `\x05DocumentSummaryInformation`, `Workbook`/`Book`, `_SX_DB_CUR/{id:04X}`), `cfb_extract_storage("_VBA_PROJECT_CUR")`, and `cfb_write`. |

### 1.2 Upstream `calcvba-ovba` Crate (`DnaCalc/CalcVBA.git` @ `7b168006`)

| # | `calcvba-ovba` Source File | LOC | Bridged in C2-0? | BloodCell / Bridge Mapping |
|---:|---|---:|---|---|
| 1 | `crates/calcvba-ovba/src/lib.rs` | 23 | Yes | Re-exported through `tools/bridges/calcvba-bridge/src/lib.rs` (10 C-ABI symbols) and `pkg/calc_ovba_api` + `pkg/calc_vba_bridge`. |
| 2 | `crates/calcvba-ovba/src/write.rs` | 284 | **Yes (full)** | `bc_ovba_write_project` ↔ `OvbaBridge.write_project` (`OvbaSourceModule`, `OvbaModuleKind`, `OvbaWriteError`). |
| 3 | `crates/calcvba-ovba/src/compress.rs` | 270 | **Yes (`compress`, `decompress`)** | `bc_ovba_compress` / `bc_ovba_decompress` ↔ `OvbaBridge.{compress, decompress}` + pure `calc_ovba_api.compress_vba_stream`. (`decompress_source` unused by `calc-doc`, **B3-4**.) |
| 4 | `crates/calcvba-ovba/src/cfb.rs` | 521 | **Yes (`SIGNATURE`, `is_compound`, `open`, `entries`, `find`, `read`, `read_entry`, `extract_storage`)** | Pure `CFB_SIGNATURE`/`is_compound` in `pkg/calc_ovba_api`; `bc_cfb_{entries, read_stream, read_streams, extract_storage}` ↔ `OvbaBridge.cfb_*`. (`edit_storage` unused by `calc-doc`, **B3-4**.) |
| 5 | `crates/calcvba-ovba/src/cfb_write.rs` | 517 | **Yes (`Node`, `write`)** | `bc_cfb_write` ↔ `OvbaBridge.cfb_write`. (`Storage` editor unused by `calc-doc`, **B3-4**.) |
| 6 | `crates/calcvba-ovba/src/directory.rs` | 604 | Indirect (via `write_project`) | `directory::write` invoked inside `calcvba_ovba::write_project`; `directory::Error` formatted into `OvbaWriteError.Codec { detail }` (**B3-2**). |
| 7 | `crates/calcvba-ovba/src/project.rs` | 523 | **No (Campaign 3+)** | `read_project` / `Project` is consumed by `calc-vba` / `calcvba-office`, never by `calc-doc` (**B3-4**). |

### 1.3 New BloodCell Package & Bridge Layout (Chunk C2-0)

| File Path | Role & Capabilities |
|---|---|
| `tools/bridges/calcvba-bridge/Cargo.toml` | Rust `staticlib` (`calcvba_bridge`, `edition = "2024"`, `panic = "abort"`, `lto = "thin"`, `codegen-units = 1`, `calcvba-ovba` pinned @ `7b168006`, target dir `target/rust-bridges/`). |
| `tools/bridges/calcvba-bridge/src/lib.rs` | 10 `#[unsafe(no_mangle)] pub unsafe extern "C" fn` symbols (`bc_ovba_buf_free`, `bc_ovba_buf_copy`, + 8 ops), fixed-width `u64` `BcOvbaBuf` (`ptr`, `len`, `cap`) with explicit `usize::try_from`/`u64::try_from` conversions, `u32::try_from` wire-length checks, safe `(ptr, len)` & wire framing decoders with depth/allocation guards, plus Rust unit tests covering NULL/0-len/corrupt-wire/hostile inputs. |
| `pkg/calc_ovba_api/package.blood` | `caps: []`, `test_caps: []`, `deps: []`, **zero `ffi`**. |
| `pkg/calc_ovba_api/types.blood` | `CFB_SIGNATURE`, `is_compound`, `OvbaModuleKind`, `OvbaSourceModule`, `OvbaWriteError`, `OvbaDecompressError`, `CfbEntryKind`, `CfbEntry`, `CfbNode`, `CfbError`, `CfbStreamResult`. |
| `pkg/calc_ovba_api/service.blood` | `pub shareable service OvbaBridge`, pure `compress_vba_stream`, `pub layer Null: OvbaBridge`, `pub layer Mock(...): OvbaBridge` *(retained `Mock` state must be `Shareable` — e.g. owned immutable `Vec`/`Map`/`str` or `std.sync.Mutex<...>` — because `OvbaBridge` is `shareable`)*. |
| `pkg/calc_ovba_api/ovba_api_tests.blood` | Pure unit tests (`caps: []`) for `CFB_SIGNATURE`, `is_compound`, `Null` layer, `Mock` layer, and `compress_vba_stream` logic. |
| `pkg/calc_vba_bridge/package.blood` | `caps: []`, `test_caps: [.Env, .Fs]`, `deps: [calc_ovba_api]`, `ffi: Ffi { symbols: ["bc_ovba_*", "bc_cfb_*"], common: Link { lib_dirs: ["vendor/lib"], libs: ["calcvba_bridge"] } }`. |
| `pkg/calc_vba_bridge/raw_ffi.blood` | `@repr(C) @derive(Copy) struct BcOvbaBuf { ptr: u64, len: u64, cap: u64 }` (`FlatClass.BitExact`), `pub shareable extern service CalcvbaRaw` (all 10 symbols including `buf_copy` and `u64` `buf_free`), `free_buf`, zero-`std.Unsafe` `copy_buf_to_vec(buf: BcOvbaBuf) -> Option<Vec<u8>> needs { CalcvbaRaw }` (zero `unsafe` keyword AND zero `std.Unsafe`). |
| `pkg/calc_vba_bridge/wire.blood` | Pure Blood little-endian binary wire encoders/decoders (`encode_modules`, `decode_entries`, `encode_paths`, `decode_stream_results`, `encode_cfb_nodes` with `MAX_WIRE_DEPTH = 128` and explicit `<= 0xFFFF_FFFFu64` wire-length checks). |
| `pkg/calc_vba_bridge/live.blood` | `pub layer Live: calc_ovba_api.OvbaBridge needs { CalcvbaRaw }` with post-call `defer free_buf(...)` on every C-allocated buffer and complete status / `STATUS_BAD_INPUT = 5` / `buf_copy != 0` / wire-error → Blood error mapping. |
| `pkg/calc_vba_bridge/bridge_tests.blood` | Comprehensive round-trip, edge-length compression (`rw14`), hostile-CFB (`dc-pun36`, looping DIFAT/FAT/mini-FAT, `depth > 64`, aliased-chain bomb), large DIFAT write, and live `$DNACALC_ROOT` fixture (`agile.xlsx`, `FormsWorkbook.xls`) tests. |
| `pkg/calc_vba_bridge/vendor/lib/` *(gitignored)* | Staging directory for atomically copied `libcalcvba_bridge.a` (regular file, never symlink; excluded in `.gitignore`). |

---

## 2. Complete Type, Enum, Error & Function Mapping Table

| Rust (`calcvba-ovba` / `calc-doc`) | BloodCell (`pkg/calc_ovba_api` / `pkg/calc_vba_bridge`) | C-ABI Symbol & Notes |
|---|---|---|
| `calcvba_ovba::SourceModuleKind::{Standard, Class, Workbook, Worksheet}` | `calc_ovba_api.OvbaModuleKind.{Standard, Class, Workbook, Worksheet}` | Wire `u8`: `0=Standard, 1=Class, 2=Workbook, 3=Worksheet` |
| `calcvba_ovba::SourceModule<'a> { name, kind, source }` | `calc_ovba_api.OvbaSourceModule { name: str, kind: OvbaModuleKind, source: str }` | Length-prefixed UTF-8 frame in `bc_ovba_write_project` |
| `calcvba_ovba::WriteError::ModuleName(String)` | `calc_ovba_api.OvbaWriteError.ModuleName { name: str }` | Status `1`, `err` = UTF-8 module name |
| `calcvba_ovba::WriteError::Source(String)` | `calc_ovba_api.OvbaWriteError.Source { name: str }` | Status `2`, `err` = UTF-8 module name |
| `calcvba_ovba::WriteError::Limit(&'static str)` | `calc_ovba_api.OvbaWriteError.Limit { what: str }` | Status `3`, `err` = `"module count"` / `"module bytes"` / `"project bytes"` |
| `calcvba_ovba::WriteError::Directory(directory::Error)` | `calc_ovba_api.OvbaWriteError.Codec { detail: str }` | Status `4`, `err` = `error.to_string()` (also maps `STATUS_BAD_INPUT = 5`, `buf_copy != 0`, and wire errors) |
| `calcvba_ovba::write_project(&[SourceModule]) -> Result<Vec<u8>, WriteError>` | `OvbaBridge.write_project(modules: [OvbaSourceModule]) -> Vec<u8> fails { OvbaWriteError }` | `bc_ovba_write_project` |
| `calcvba_ovba::compress::DecompressError::Invalid(&'static str)` | `calc_ovba_api.OvbaDecompressError.Invalid { what: str }` | Status `1`, `err` = exact 8 `what` strings (`"signature"`, ...); also maps `STATUS_BAD_INPUT = 5` / `buf_copy != 0` |
| `calcvba_ovba::compress::DecompressError::Limit` | `calc_ovba_api.OvbaDecompressError.Limit` | Status `2` |
| `calcvba_ovba::compress::compress(&[u8]) -> Vec<u8>` | `OvbaBridge.compress(input: [u8]) -> Vec<u8>` | `bc_ovba_compress` (no `err` buffer; returns `Vec.new()` on unreachable `5`/`buf_copy != 0`) |
| `calcvba_ovba::compress::decompress(&[u8], usize) -> Result<Vec<u8>, DecompressError>` | `OvbaBridge.decompress(input: [u8], limit: u64) -> Vec<u8> fails { OvbaDecompressError }` | `bc_ovba_decompress` (`usize::try_from(limit).unwrap_or(usize::MAX)`) |
| `calc_doc::vba_write::compress_vba_stream(&[u8]) -> Option<Vec<u8>>` | `calc_ovba_api.compress_vba_stream(input: [u8]) -> Option<Vec<u8>> needs { OvbaBridge }` | Pure Blood composition (`compress` + `decompress(packed, input.len)`) |
| `calcvba_ovba::cfb::SIGNATURE` (`[u8; 8]`) | `calc_ovba_api.CFB_SIGNATURE` (`[u8; 8]`) | Pure constant `[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]` |
| `calcvba_ovba::cfb::is_compound(&[u8]) -> bool` | `calc_ovba_api.is_compound(bytes: [u8]) -> bool` | Pure Blood 8-byte prefix check (zero FFI) |
| `calcvba_ovba::cfb::CfbError(pub String)` | `calc_ovba_api.CfbError { detail: str }` | Exact inner `e.0` UTF-8 string (also maps `STATUS_BAD_INPUT = 5`, `buf_copy != 0`, and wire errors) |
| `calcvba_ovba::cfb::EntryKind::{Storage, Stream, Root}` | `calc_ovba_api.CfbEntryKind.{Storage, Stream, Root}` | Wire `u8`: `1=Storage, 2=Stream, 3=Root` |
| `calcvba_ovba::cfb::Entry { path, kind, start, size }` | `calc_ovba_api.CfbEntry { path: str, kind: CfbEntryKind, start: u32, size: u64 }` | Framed in `bc_cfb_entries` |
| `Compound::open(data)?.entries()` | `OvbaBridge.cfb_entries(data: [u8]) -> Vec<CfbEntry> fails { CfbError }` | `bc_cfb_entries` (lazy — never reads stream payloads!) |
| `Compound::open(data)?.read(path)` (covers `find` + `read_entry`) | `OvbaBridge.cfb_read_stream(data: [u8], path: str) -> Option<Vec<u8>> fails { CfbError }` | `bc_cfb_read_stream` (`0`=Some, `1`=None, `2`=CfbError) |
| *(Batch multi-stream read on single `Compound::open`)* | `OvbaBridge.cfb_read_streams(data: [u8], paths: [str]) -> Vec<CfbStreamResult> fails { CfbError }` | `bc_cfb_read_streams` (`CfbStreamResult.{Missing, Data, Err}`) |
| `Compound::open(data)?.extract_storage(path)` | `OvbaBridge.cfb_extract_storage(data: [u8], path: str) -> Option<Vec<u8>> fails { CfbError }` | `bc_cfb_extract_storage` (`0`=Some, `1`=None, `2`=CfbError) |
| `calcvba_ovba::cfb_write::Node::{Storage(Vec<(String, Node)>), Stream(Vec<u8>)}` | `calc_ovba_api.CfbNode.{Storage { name: str, children: Vec<CfbNode> }, Stream { name: str, data: Vec<u8> }}` | Recursive LE wire tree in `bc_cfb_write` (`1`=Storage, `2`=Stream) |
| `calcvba_ovba::cfb_write::write(Vec<(String, Node)>) -> Option<Vec<u8>>` | `OvbaBridge.cfb_write(root: [CfbNode]) -> Option<Vec<u8>>` | `bc_cfb_write` (`0`=Some, `1`=None; also `.None` on depth `> 128`, length overflow, `5`, or `buf_copy != 0`) |
| *(Rust `Vec<u8>` buffer copy into Blood slice)* | `CalcvbaRaw.buf_copy(ptr, len, cap, mut dst)` via `copy_buf_to_vec` | `bc_ovba_buf_copy` (`0`=Ok, `5`=BadInput; zero `std.Unsafe`) |
| *(Rust `Vec<u8>` buffer deallocation)* | `CalcvbaRaw.buf_free(ptr, len, cap)` via post-call `defer free_buf(...)` | `bc_ovba_buf_free` (no-op on `ptr == 0` or `cap == 0`; `defer` MUST follow FFI call) |

---

## 3. Complete Upstream Test → BloodCell Verification Mapping

| Upstream Test Suite / Case | Location | Exact Coverage | BloodCell Verification Target |
|---|---|---|---|
| `source_project_round_trips_standard_and_class_modules` | `crates/calc-doc/tests/vba_writer.rs:13-49` | Standard + Class (with `'€'` Win-1252 & 500-line padding), byte determinism, CFB structure & decompressed `Attribute VB_Name` / CRLF streams | `pkg/calc_vba_bridge/bridge_tests.blood` + `ovba-diff` (`tools/parity-gate --milestone c2-0`) |
| `source_project_refuses_invalid_identities_and_unencodable_source` | `crates/calc-doc/tests/vba_writer.rs:53-95` | Case-insensitive dup `"Module1"`/`"module1"`, reserved `"dir"`/`"_VBA_PROJECT"`, invalid `"A/B"`/`"1Module"`/`>31` chars → `ModuleName`; `'雪'` non-Win-1252 & `"  attribute VB_Name = ..."` → `Source` | `pkg/calc_vba_bridge/bridge_tests.blood` |
| `compressed_streams_decompress_to_exactly_their_input` (`rw14 finding 6`) | `crates/calc-doc/tests/vba_writer.rs:203-224` | 18 edge lengths (`0, 1, 7, 8, 9, 3600, 3641, 3642, 3700, 3900, 4000, 4050, 4095, 4096, 4097, 8192, 8200, 12000`) × 3 patterns + incompressible short final chunk → `compress_vba_stream` returns `.None` | `pkg/calc_vba_bridge/bridge_tests.blood` + `ovba-diff` |
| `writing_back_refuses_a_stream_chain_outside_the_mini_fat` (`dc-pun36`) | `crates/calc-doc/tests/vba_writer.rs:232-274` | Corrupt `__SRP_0` mini-sector start to `1078` past mini-FAT: `cfb_entries` & intact stream reads succeed; `cfb_read_stream("VBA/__SRP_0")` returns `CfbError` containing `"mini sector chain"`; `cfb_read_streams` isolates per-stream `Err` | `pkg/calc_vba_bridge/bridge_tests.blood` |
| `calcvba-ovba/src/compress.rs` (`mod tests`, 4 tests) | `calcvba-ovba/src/compress.rs:215-270` | Published MS-OVBA literal/copy examples, chunk boundaries (`0, 1, 15, 16, 17, 255, 256, 257, 4095, 4096, 4097, 20000`), all 8 `DecompressError.Invalid(what)` cases & `Limit`, raw `0x3FFF` zero-padding | `pkg/calc_vba_bridge/bridge_tests.blood` |
| `calcvba-ovba/src/cfb_write.rs` (`mod tests`, 2 tests) | `calcvba-ovba/src/cfb_write.rs:490-517` | 32-unit name refusal vs 31-unit acceptance; DIFAT chaining on `4096` / `7.2 MiB` / `16 MiB` streams + mini stream coexistence | `pkg/calc_vba_bridge/bridge_tests.blood` |
| `calcvba-ovba/tests/it/review_cfb_bugs.rs` (`dc-a7niy`, 2 tests) | `calcvba-ovba/tests/it/review_cfb_bugs.rs:25-70` | Looping DIFAT 1 MiB file rejected rapidly with `"DIFAT"`; incompressible 4000-byte module source written and read back | `pkg/calc_vba_bridge/bridge_tests.blood` |
| `calcvba-ovba/tests/it/hostile.rs` (CFB subset) | `calcvba-ovba/tests/it/hostile.rs:85-360,634-660` | Looping FAT/directory chain, storage nesting depth `> 64`, aliased-chain extraction exceeding file size, duplicate/forbidden sibling names in `cfb_write`, random bytes behind `SIGNATURE` | `pkg/calc_vba_bridge/bridge_tests.blood` + `tools/bridges/calcvba-bridge/src/lib.rs` unit tests |
| `calcvba-ovba/tests/it/ovba.rs` (`extracted_storage_retains_its_class_id_and_state_bits`) | `calcvba-ovba/tests/it/ovba.rs:82-113` | `extract_storage` preserves CLSID + state bits and zeroes root-promoted timestamps (`bytes[20..36]`) | `pkg/calc_vba_bridge/bridge_tests.blood` |
| `crates/calc-doc/tests/encrypted_packages.rs` (CFB fixture layer) | `$DNACALC_ROOT/crates/calc-doc/tests/fixtures/encrypted/{agile,standard-128,standard-256,velvet}.xlsx` | Live CFB open, `entries()`, `EncryptionInfo` & `EncryptedPackage` stream reads (`ovba-diff` SHA-256 match vs Rust) | `pkg/calc_vba_bridge/bridge_tests.blood` + `tools/parity-gate --milestone c2-0` |
| `crates/calc-doc/tests/dc_4j0e_xls.rs` (CFB fixture layer) | `$DNACALC_ROOT/crates/calc-doc/tests/fixtures/dc_4j0e/{FormsWorkbook,legacy-form-buttons}.xls` | Live CFB open, `Workbook` & `\x05SummaryInformation` reads, `_VBA_PROJECT_CUR` `extract_storage` (`ovba-diff` SHA-256 match vs Rust) | `pkg/calc_vba_bridge/bridge_tests.blood` + `tools/parity-gate --milestone c2-0` |
| *(Pure API & wire-safety tests)* | — | `CFB_SIGNATURE`, `is_compound`, `Null`/`Mock` layers, C-ABI NULL/0-len/corrupt-wire/invalid-UTF-8/depth-128 refusal (`STATUS_BAD_INPUT = 5`) | `pkg/calc_ovba_api/ovba_api_tests.blood` + `tools/bridges/calcvba-bridge/src/lib.rs` (`cargo test`) |

---

## 4. Campaign 2 Differential Parity Harness Mapping (Chunk C2-0)

| Harness Component | File(s) Modified / Added | Exact C2-0 Responsibility & Subcommands |
|---|---|---|
| **Workspace & Ignore Hygiene** | `workspace.blood`, `.gitignore` | Add `"pkg/calc_ovba_api"` and `"pkg/calc_vba_bridge"` to `workspace.blood` members; add `pkg/calc_vba_bridge/vendor/lib/` to `.gitignore`. |
| **Rust Oracle Driver** (`tools/parity-driver-rust/`) | `Cargo.toml` (+ `calc-xml = { path = "../../../DnaCalc/crates/calc-xml" }` and `calcvba-ovba = { git = "https://github.com/DnaCalc/CalcVBA.git", rev = "7b168006edfd7f666313d02928dfe567da9fc30f" }`), `src/main.rs`, `src/c2_ovba.rs`, `src/c2_xml.rs`, `src/c2_doc_model.rs`, `src/c2_doc.rs` | Adds 5 Campaign 2 subcommands reading strictly from read-only `$DNACALC_ROOT` *(direct `calcvba-ovba` dep is required because `calc-doc` keeps `xls::{cfb, cfb_write}` `pub(crate)` and does not re-export `compress`/`decompress`; exact `.git` suffix matches `Cargo.lock` for offline `/opt/cargo` reuse)*:<br>• `ovba-check --dnacalc-root <P> --out <JSONL>` (C2-0 live diff target: `write_project`, `compress`/`decompress`, `cfb_write`, `Compound` entries/reads/`extract_storage` over live `.xls` & encrypted `.xlsx` fixtures)<br>• `xml-dump --dnacalc-root <P> --out <JSONL>` (C2-0 Rust baseline over `78` `.xml` + `29` `.rels` [`20` `*.xml.rels` + `9` `_rels/.rels`] + `5` `office_ui/` `.officeUI`/`.exportedUI` files [`+ 1 README.md` = `6` files in `office_ui/`] + hostile DTD/entity cases)<br>• `doc-model-batch --dnacalc-root <P> --out <JSONL>` (C2-0 Rust baseline over `4` golden batch JSONs + `number-formats-by-number.tsv` + dup-key probes)<br>• `doc-open --dnacalc-root <P> [--formats ...] --out <JSONL>` (C2-0 Rust baseline over all `120` workbook fixtures + encrypted password/negative probes)<br>• `doc-roundtrip --dnacalc-root <P> --out <JSONL>` (C2-0 Rust baseline for C2-3 save/round-trip). |
| **BloodCell Driver** (`tools/parity_driver/`) | `package.blood` (+ `calc_ovba_api`, `calc_vba_bridge { allow_ffi: true }`), `main.blood`, `ovba_check.blood`, `compare_doc.blood`, `parity_driver_tests.blood` | • `ovba-check` (live in C2-0, wired via `provide { calc_vba_bridge.CalcvbaRaw, calc_vba_bridge.Live }`, emitting identical canonical JSONL to Rust)<br>• `compare-doc --expected <P> --actual <P> [--max-diffs N]` (strict fail-closed JSONL comparator rejecting value/digest/status/count mismatches, missing/extra/duplicate IDs, malformed JSON, empty files)<br>• `verify-doc-fault-detection --baseline <P>` (4 planted-fault negative checks: digest 1-char flip, `ok`→`err` status swap, count off-by-1, dropped row)<br>• Clean exit-`2` stubs for `xml-dump` (C2-1), `doc-model-batch` (C2-1), `doc-open` (C2-2/C2-4), `doc-roundtrip` (C2-3). |
| **Parity Gate Orchestrator** (`tools/parity-gate`) | `tools/parity-gate` | • `ensure_calcvba_bridge(env, force_rebuild)`: builds `tools/bridges/calcvba-bridge` (`--release --target-dir target/rust-bridges`), atomically copies `libcalcvba_bridge.a` into `pkg/calc_vba_bridge/vendor/lib/` only when SHA-256 changes; runs BEFORE any `blood check`/`blood test`/`blood build`.<br>• Extends `MILESTONE_PACKAGES` with `c2-0` (`["calc_ovba_api", "calc_vba_bridge"]`) through `c2-4` (full Campaign 1 + Campaign 2).<br>• Package-scoped `blood test` for `c2-0..c2-3`; `--all-reaching --release` + paired `--engine vm` for `c2-4` and `all`.<br>• New `--suite`: `ovba`, `xml`, `doc-model`, `doc-open`, `doc-save`, `doc-binary`, `c2-all`.<br>• `--milestone c2-0` exit gate: `ensure_calcvba_bridge`, `blood check` + `blood lint` (`0` findings), `cargo test` on `calcvba-bridge`, `blood test pkg/calc_ovba_api pkg/calc_vba_bridge tools/parity_driver --release`, `ovba-diff` (`0` diffs), `c2-rust-baseline` (`120` workbooks + XML + model batch), `c2-planted-faults (neg)` (4/4 caught + file mutation), `libdnacalc.a` purity check.<br>• `--quick-status --milestone c2-0..c2-4`: `< 25s` (target `< 10s`), summary in trailing `1,500` chars. |

---

## 5. Intentional Blood-Native Structural Differences

| Upstream Rust Pattern | BloodCell Equivalent | Rationale & Future Diff Translation Rule |
|---|---|---|
| Direct `calcvba-ovba` dep inside `crates/calc-doc/Cargo.toml` | Two-package split: pure `pkg/calc_ovba_api` (`caps: []`, zero `ffi`) + isolated `pkg/calc_vba_bridge` (`ffi: Link`) | Keeps `pkg/calc_doc` 100% pure Blood (`caps: []`, zero `allow_ffi: true`) and keeps `pkg/calc_ffi` (`libdnacalc.a`) free of external library flags. Any new `calcvba-ovba` call site added in `calc-doc` first gets an abstract method on `calc_ovba_api.OvbaBridge`, then a C-ABI symbol in `tools/bridges/calcvba-bridge` + `pkg/calc_vba_bridge`. |
| Lifetime-bound `Compound<'a>` handle | Stateless `shareable service OvbaBridge` (`cfb_entries`, `cfb_read_stream`, `cfb_read_streams`, `cfb_extract_storage`) | Avoids self-referential C handles and leaks; preserves `dc-pun36` lazy stream reads; batches multi-stream `.xls` reads via `cfb_read_streams`. |
| `WriteError::Directory(directory::Error)` | Flattened `OvbaWriteError.Codec { detail: str }` | Matches `calc-doc/src/vba_write.rs:62` (`other => VbaWriteError::Codec(other.to_string())`) verbatim with zero loss of diagnostic text. |
| `Ffi.archives` (`docs/PROCESS.md` aspirational note) | `Ffi.common: Link { lib_dirs: ["vendor/lib"], libs: ["calcvba_bridge"] }` + atomic file copy | Blood `v0.0.27`'s `Ffi.archives` strictly requires remote `https://` `.tar.gz`/`.zip` URLs and fails offline; `Link` + atomic staging works 100% offline. If a future Blood version adds local-path `Ffi.archives`, only `pkg/calc_vba_bridge/package.blood` and `ensure_calcvba_bridge()` need updating. |

---

## 6. Future Sync & Campaign 5 Retirement Procedure

### 6.1 Ongoing Rust Resync (`df269046` → Future `DnaCalc` Commits)
1. Run the diff command in the header:
   ```bash
   git -C "$DNACALC_ROOT" log df26904663ca356d8e2217c9f84227b7cc408e0c..HEAD -- \
     crates/calc-doc/src/vba_write.rs \
     crates/calc-doc/src/xls/cfb.rs \
     crates/calc-doc/src/xls/cfb_write.rs \
     crates/calc-doc/Cargo.toml \
     crates/calc-doc/tests/vba_writer.rs
   ```
2. Check whether `crates/calc-doc/Cargo.toml` or `Cargo.lock` bumped the `DnaCalc/CalcVBA.git` revision from `7b168006edfd7f666313d02928dfe567da9fc30f`.
3. If bumped:
   - Update `rev` in `tools/bridges/calcvba-bridge/Cargo.toml` to the exact new revision.
   - Audit any new `calcvba-ovba` methods or error variants called by `calc-doc`, updating `pkg/calc_ovba_api`, `tools/bridges/calcvba-bridge/src/lib.rs`, `pkg/calc_vba_bridge`, and this map.
   - Rebuild and re-run `BLOOD_NO_VERDICT_CACHE=1 ./tools/parity-gate --milestone c2-0` (or active milestone) to verify `0` diffs on `ovba-diff`.

### 6.2 Campaign 5 Zero-Ripple Bridge Retirement (`CalcVBA` → Native Blood)
When Campaign 5 implements MS-OVBA and MS-CFB natively in pure Blood (`pkg/calc_vba`, `caps: []`, zero `ffi`):
1. Implement `pub layer Native: calc_ovba_api.OvbaBridge` inside pure `pkg/calc_vba`.
2. Run a differential equivalence test comparing `provide { calc_vba.Native }` against `provide { calc_vba_bridge.CalcvbaRaw, calc_vba_bridge.Live }` across `ovba-check`, all `120` `calc-doc` fixtures, all `rw14` compression edge lengths, and all hostile-CFB (`dc-pun36`, `dc-a7niy`, `MAX_DEPTH=64`, aliased chains) cases — asserting **0 diffs**.
3. Swap `provide { calc_vba_bridge.CalcvbaRaw, calc_vba_bridge.Live }` → `provide { calc_vba.Native }` at binary/test roots (`tools/parity_driver`, integration tests, host CLI) — **zero edits required in `pkg/calc_doc`**.
4. Remove `pkg/calc_vba_bridge` from `workspace.blood`, delete `pkg/calc_vba_bridge/` and `tools/bridges/calcvba-bridge/`, remove `ensure_calcvba_bridge()` from `tools/parity-gate`, and keep `pkg/calc_ovba_api` (or fold its service into `pkg/calc_vba`).
