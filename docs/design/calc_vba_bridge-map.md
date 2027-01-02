# `calc_vba_bridge` (`pkg/calc_ovba_api` + Pure-Blood `pkg/calc_vba_bridge` over `DnaCalc/BloodBasic` `pkg/vba_ovba`) — Rust ↔ BloodCell Sync Map

- **Status:** Swapped to 100% Pure-Blood `DnaCalc/BloodBasic` `pkg/vba_ovba` (`430d04ec`) — Rust `tools/bridges/calcvba-bridge` RETIRED (`2027-01-02`)
- **Synced Rust Oracle (`$DNACALC_ROOT`, strictly read-only):** `DnaCalc/DnaCalc` @ `a9b172f498785559a47d425cad347145cf8f7a57` (`master`, `CalcVBA` @ `8f658e997e963073a7bb6821623e1382539bc5af` kept in `tools/parity-driver-rust` as live differential oracle)
- **Pinned Pure-Blood Dependency (`DnaCalc/BloodBasic`):** `https://github.com/DnaCalc/BloodBasic.git` @ `430d04ec23ff8ab17f77b4fa347167ad4b6ff247` (`path: "pkg/vba_ovba"`, locked in `package.lock`, `caps: []`, zero FFI, zero `std.Unsafe`, `wasm32`-clean)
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

### 1.3 Pure-Blood Package Layout (Post-`vba_ovba` Swap)

| File Path | Role & Capabilities |
|---|---|
| `pkg/calc_ovba_api/package.blood` | `caps: []`, `test_caps: []`, `deps: []`, **zero `ffi`** (unchanged). |
| `pkg/calc_ovba_api/types.blood` | `CFB_SIGNATURE`, `is_compound`, `OvbaModuleKind`, `OvbaSourceModule`, `OvbaWriteError`, `OvbaDecompressError`, `CfbEntryKind`, `CfbEntry`, `CfbNode`, `CfbError`, `CfbStreamResult`. |
| `pkg/calc_ovba_api/service.blood` | `pub shareable service OvbaBridge`, pure `compress_vba_stream`, `pub layer Null: OvbaBridge`, `pub layer Mock(...): OvbaBridge`. |
| `pkg/calc_ovba_api/ovba_api_tests.blood` | Pure unit tests (`caps: []`) for `CFB_SIGNATURE`, `is_compound`, `Null` layer, `Mock` layer, and `compress_vba_stream`. |
| `pkg/calc_vba_bridge/package.blood` | `caps: []`, `test_caps: [.Env, .Fs]`, `deps: [calc_ovba_api, vba_ovba (.Git @ 430d04ec, path: "pkg/vba_ovba", caps: [])]`, **zero `ffi`**. |
| `pkg/calc_vba_bridge/live.blood` | ~140-line 100% pure-Blood adapter exposing stateless `pub layer Live: calc_ovba_api.OvbaBridge` (NO `needs` clause!) over `vba_ovba.*` with `MAX_CFB_WRITE_DEPTH = 128u64` in recursive `convert_cfb_nodes` (zero `ffi`, zero `unsafe`, zero `std.Unsafe`, `wasm32`-clean). |
| `pkg/calc_vba_bridge/bridge_tests.blood` | Comprehensive round-trip, edge-length compression (`rw14`), hostile-CFB (`dc-pun36`, looping DIFAT/FAT/mini-FAT, `depth > 64`, depth `> 128` `cfb_write` refusal, aliased-chain bomb), large DIFAT write, live `$DNACALC_ROOT` fixture (`agile.xlsx`, `FormsWorkbook.xls`), and fast VM-pure 8-method smoke test (`pure vba_ovba smoke covers all 8 OvbaBridge methods`). |
| *(Retired & Deleted)* | `tools/bridges/calcvba-bridge/`, `pkg/calc_vba_bridge/raw_ffi.blood`, `pkg/calc_vba_bridge/wire.blood`, `pkg/calc_vba_bridge/vendor/` (`libcalcvba_bridge.a`). |

---

## 2. Complete Type, Enum, Error & 8-Method Pure-Blood Mapping Table

| Rust Oracle (`calcvba-ovba@8f658e99`) | BloodCell API (`pkg/calc_ovba_api`) | Pure-Blood Adapter (`pkg/calc_vba_bridge/live.blood` → `vba_ovba@430d04ec`) |
|---|---|---|
| `calcvba_ovba::SourceModuleKind::{Standard, Class, Workbook, Worksheet}` | `calc_ovba_api.OvbaModuleKind.{Standard, Class, Workbook, Worksheet}` | `convert_module_kind` → `vba_ovba.SourceModuleKind.{Standard, Class, Workbook, Worksheet}` |
| `calcvba_ovba::SourceModule<'a> { name, kind, source }` | `calc_ovba_api.OvbaSourceModule { name, kind, source }` | Mapped to `vba_ovba.SourceModule` |
| `calcvba_ovba::WriteError::{ModuleName, Source, Limit, Directory}` | `calc_ovba_api.OvbaWriteError.{ModuleName, Source, Limit, Codec}` | `vba_ovba.WriteError.Directory { error }` → `OvbaWriteError.Codec { detail: vba_ovba.dir_error_display(error) }` |
| `calcvba_ovba::write_project` | `OvbaBridge.write_project(modules)` | `vba_ovba.write_project(conv.view_of())` |
| `calcvba_ovba::compress::compress` | `OvbaBridge.compress(input)` | Direct passthrough `vba_ovba.compress(input)` |
| `calcvba_ovba::compress::decompress` | `OvbaBridge.decompress(input, limit)` | `vba_ovba.decompress(input, limit)` (`DecompressError.{Invalid { what }, Limit}` mapped 1-to-1) |
| `calc_doc::vba_write::compress_vba_stream` | `calc_ovba_api.compress_vba_stream(input)` | Pure composition (`compress` + `decompress(packed, input.len)`) |
| `calcvba_ovba::cfb::{SIGNATURE, is_compound}` | `calc_ovba_api.{CFB_SIGNATURE, is_compound}` | Pure Blood 8-byte prefix check |
| `calcvba_ovba::cfb::{CfbError, EntryKind, Entry}` | `calc_ovba_api.{CfbError, CfbEntryKind, CfbEntry}` | 1-to-1 mapping over `vba_ovba.{CfbError, EntryKind, Entry}` |
| `Compound::open(data)?.entries()` | `OvbaBridge.cfb_entries(data)` | `vba_ovba.compound_open(data)` → `vba_ovba.compound_entries(c)` (lazy; never reads streams) |
| `Compound::open(data)?.read(path)` | `OvbaBridge.cfb_read_stream(data, path)` | `vba_ovba.compound_open(data)` → `vba_ovba.compound_read(c, path)` |
| *(Batch multi-stream read on single `Compound::open`)* | `OvbaBridge.cfb_read_streams(data, paths)` | Single `vba_ovba.compound_open(data)` → loop `try vba_ovba.compound_read(c, paths[i])` (`dc-pun36` per-path isolation) |
| `Compound::open(data)?.extract_storage(path)` | `OvbaBridge.cfb_extract_storage(data, path)` | `vba_ovba.compound_open(data)` → `vba_ovba.compound_extract_storage(c, path)` |
| `calcvba_ovba::cfb_write::{Node, write}` | `OvbaBridge.cfb_write(root)` | Recursive `convert_cfb_nodes(root, 0u64)` enforcing `MAX_CFB_WRITE_DEPTH = 128u64` (`.None` if `depth > 128u64`) → `vba_ovba.cfb_write(move conv)` |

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
| Direct `calcvba-ovba` dep inside `crates/calc-doc/Cargo.toml` | Two-package pure-Blood split: `pkg/calc_ovba_api` (`caps: []`, zero deps) + `pkg/calc_vba_bridge` (`caps: []`, zero `ffi`, `.Git` dep on `DnaCalc/BloodBasic` `pkg/vba_ovba@430d04ec`) | Keeps `pkg/calc_doc` decoupled for `Null`/`Mock` testing while delivering a 100% pure-Blood, `wasm32`-clean live `OvbaBridge` with zero FFI and zero `allow_ffi: true`. |
| Lifetime-bound `Compound<'a>` handle | Stateless `shareable service OvbaBridge` (`cfb_entries`, `cfb_read_stream`, `cfb_read_streams`, `cfb_extract_storage`) | Preserves `dc-pun36` lazy stream reads; `cfb_read_streams` opens `vba_ovba.Compound` once and reads N streams with per-path error isolation. |
| `WriteError::Directory(directory::Error)` | Flattened `OvbaWriteError.Codec { detail: str }` via `vba_ovba.dir_error_display(error)` | Matches `calc-doc/src/vba_write.rs:62` (`other => VbaWriteError::Codec(other.to_string())`) verbatim. |
| Unbounded recursive `cfb_write::write` | `convert_cfb_nodes` enforces `MAX_CFB_WRITE_DEPTH = 128u64` (`.None` if `depth > 128u64`) | Protects `wasm32`'s 1 MiB shadow stack while allowing depth `65..128` hostile-CFB reader tests (`CFB_MAX_DEPTH = 64`). |

---

## 6. Future Sync & Completed Rust Bridge Retirement

### 6.1 Ongoing Upstream Sync (`a9b172f4` / `BloodBasic@430d04ec` → Future Commits)
1. Check upstream `DnaCalc/DnaCalc` diffs on `crates/calc-doc/src/{vba_write.rs,xls/cfb*.rs}` and `Cargo.lock` for any `CalcVBA` `calcvba-ovba` bump, and check `DnaCalc/BloodBasic` `pkg/vba_ovba` for matching updates.
2. When advancing `DnaCalc/BloodBasic` `pkg/vba_ovba`, update `rev` in `pkg/calc_vba_bridge/package.blood`, run `blood pkg lock`, and verify `ovba-diff`, `doc-open-diff`, `doc-roundtrip-diff`, and `calc_vba_bridge (VM)` return `0` diffs against `tools/parity-driver-rust`.

### 6.2 Rust `calcvba-bridge` Retirement (COMPLETED `2027-01-02`)
The temporary Rust `calcvba-ovba` staticlib bridge has been completely retired:
- Deleted `tools/bridges/calcvba-bridge/`, `pkg/calc_vba_bridge/{raw_ffi.blood,wire.blood}`, and `pkg/calc_vba_bridge/vendor/`.
- Removed `ffi:` from `pkg/calc_vba_bridge/package.blood`, removed `allow_ffi: true` from `tools/parity_driver/package.blood`, removed `CalcvbaRaw` from all `provide` blocks, and replaced `ensure_calcvba_bridge()`/`run_c2_bridge_cargo_tests()` in `tools/parity-gate` with `run_c2_vba_bridge_vm_tests()` and pure-Blood / `parity_driver` symbol purity checks.
- Zero edits were required in `pkg/calc_ovba_api` or `pkg/calc_doc`; `calc_doc` + `calc_vba_bridge.Live` now compiles cleanly to `--target wasm32-wasip1`.

