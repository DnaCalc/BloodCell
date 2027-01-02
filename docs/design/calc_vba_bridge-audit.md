# `calc_vba_bridge` (`pkg/calc_ovba_api` + `pkg/calc_vba_bridge` + `tools/bridges/calcvba-bridge` + C2 Harness) — Pre-Code Complication Audit

- **Status:** Swapped to Pure-Blood `DnaCalc/BloodBasic` `pkg/vba_ovba` (`430d04ec23ff8ab17f77b4fa347167ad4b6ff247`) — Rust `tools/bridges/calcvba-bridge` RETIRED (`2027-01-02`, Blood `v0.0.30`)
- **Synced Rust Oracle (`$DNACALC_ROOT`, strictly read-only):** `DnaCalc/DnaCalc` @ `a9b172f498785559a47d425cad347145cf8f7a57` (`master`, `calcvba-ovba` `0.1.2` @ `8f658e99` retained in `tools/parity-driver-rust` as live differential oracle)
- **Pure-Blood Companion (`DnaCalc/BloodBasic`):** `https://github.com/DnaCalc/BloodBasic.git` @ `430d04ec23ff8ab17f77b4fa347167ad4b6ff247` (`pkg/vba_ovba`, `caps: []`, `test_caps: []`, `deps: []`, zero FFI, zero `std.Unsafe`, `wasm32`-clean)
- **Blood Toolchain:** `v0.0.30`
- **Current BloodCell Deliverables (Post-Swap):**
  1. **`pkg/calc_ovba_api/`:** Unchanged pure Blood service contract (`caps: []`, `test_caps: []`, zero `ffi`, zero deps) defining `CFB_SIGNATURE`, `is_compound`, all POD types/errors, stateless `pub shareable service OvbaBridge`, and pure `Null` & `Mock` layers.
  2. **`pkg/calc_vba_bridge/`:** 100% pure-Blood adapter package (`caps: []`, `test_caps: [.Env, .Fs]`, `deps: [calc_ovba_api, vba_ovba (.Git @ 430d04ec)]`, **zero `ffi`**, **zero `unsafe`**, **zero `std.Unsafe`**) exporting stateless `pub layer Live: calc_ovba_api.OvbaBridge` (no `needs` clause!).
  3. **Retired Artifacts:** Deleted `tools/bridges/calcvba-bridge/`, `pkg/calc_vba_bridge/raw_ffi.blood`, `pkg/calc_vba_bridge/wire.blood`, and `pkg/calc_vba_bridge/vendor/`. Removed `allow_ffi: true` from `tools/parity_driver/package.blood`'s `calc_vba_bridge` dependency.
  4. **Campaign 2 Differential Parity Harness:** `tools/parity-gate` verifies `pkg/calc_vba_bridge` in the Blood VM (`calc_vba_bridge (VM)`), checks `ovba-diff` (`41/41`, `0d` vs Rust `calcvba-ovba@8f658e99`), `doc-open-diff` (`115/115`, `0d`), `doc-roundtrip-diff` (`108/108`, `0d`), and `libdnacalc.a purity` (asserting `pkg/calc_vba_bridge` has no `ffi:` block, no `vendor/`, no `tools/bridges/calcvba-bridge/`, and `0` `bc_ovba_|bc_cfb_|calcvba` symbols in `libdnacalc.a` and `parity_driver`).

---

## 1. Executive Summary & Architectural Contract

Campaign 2 implements BloodCell's full document codec stack (`pkg/calc_xml`, `pkg/calc_doc_model`, `pkg/calc_doc`) cleanly in pure Blood (`caps: []`, zero `ffi`, zero `unsafe`). In upstream Rust `DnaCalc`, `calc-doc` delegates MS-OVBA project authoring/compression and MS-CFB (OLE2 Compound File Binary) reading/writing to a single external crate, **`calcvba-ovba`** (`DnaCalc/CalcVBA.git` @ `7b168006`), which is `#![forbid(unsafe_code)]`, host-neutral (zero filesystem/thread/process access), and depends only on `codepage` (`0.1.3`) and `encoding_rs` (`0.8.42`).

Until Campaign 5 replaces `CalcVBA` with a native Blood implementation, Chunk C2-0 isolates `calcvba-ovba` strictly behind a two-package Blood service split:

```
pkg/calc_doc (C2-2..C2-4: caps: [], zero ffi, zero allow_ffi)
    └── deps: [calc_ovba_api]   (pure Blood service contract + POD types + Null/Mock)

tools/parity_driver & integration tests (binary/test roots ONLY)
    ├── deps: [calc_ovba_api]
    └── deps: [calc_vba_bridge (allow_ffi: true)]
                  └── ffi: Link { lib_dirs: ["vendor/lib"], libs: ["calcvba_bridge"] }
                             ▲ atomic file copy (never symlink; gitignored)
                       target/rust-bridges/release/libcalcvba_bridge.a
                             ▲ cargo build --release (tools/bridges/calcvba-bridge)
                       calcvba-ovba @ 7b168006 (read-only /opt/cargo cache)
```

This separation guarantees four non-negotiable properties:
1. **`pkg/calc_doc` stays 100% pure Blood** (`caps: []`, zero `ffi`, zero `allow_ffi: true`).
2. **Campaign 1's `libdnacalc.a` (`pkg/calc_ffi --emit staticlib`) stays 100% pure and unaffected** — `pkg/calc_ffi` does not transitively reach `pkg/calc_vba_bridge`, so Blood `v0.0.27`'s staticlib refusal on external `-l`/`-L` flags never triggers.
3. **100% bit-exact MS-OVBA & MS-CFB parity from Day 1** — including hostile-CFB security invariants (`dc-pun36` lazy stream reads, DIFAT/FAT/mini-FAT cycle defense, `MAX_DEPTH=64`, aliased-chain extraction limits) — verified differentially against `$DNACALC_ROOT`'s Rust `calc-doc` in Chunk C2-0.
4. **Zero-ripple Campaign 5 retirement** — swapping in pure-Blood `CalcVBA` replaces `provide { calc_vba_bridge.CalcvbaRaw, calc_vba_bridge.Live }` with `provide { calc_vba.Native }` at binary/test roots with zero edits to `pkg/calc_doc`.

---

## 2. Line-by-Line Audit of Upstream `calcvba-ovba` 5-Operation Surface

Verified directly by `rg` across `$DNACALC_ROOT/crates/calc-{xml,doc-model,doc}/src/` (`calc-xml` and `calc-doc-model` have **0** `calcvba-ovba` call sites) and line-by-line inspection of `/opt/cargo/git/checkouts/calcvba-348068a480d10b0f/7b16800/crates/calcvba-ovba/src/`:

### Operation 1 — `write_project` (`calcvba-ovba/src/write.rs:9-284`, `calc-doc/src/vba_write.rs:5,56-71`)
- **Types:**
  - `SourceModuleKind`: `Standard`, `Class`, `Workbook`, `Worksheet` (`write.rs:18-27`).
  - `SourceModule<'a>`: `{ name: &'a str, kind: SourceModuleKind, source: &'a str }` (`write.rs:31-38`).
  - `WriteError`: `ModuleName(String)`, `Source(String)`, `Directory(directory::Error)`, `Limit(&'static str)` (`write.rs:43-52`).
- **Limits (`write.rs:11-13`):**
  - `MAX_MODULES = 1024` → `WriteError::Limit("module count")` (`write.rs:75-77`).
  - `MAX_MODULE_BYTES = 4 * 1024 * 1024` (4 MiB) → checked both on input `module.source.len()` (`write.rs:118-120`) and post-attribute/CRLF Win-1252 `encoded.len()` (`write.rs:166-168`) → `WriteError::Limit("module bytes")`.
  - `MAX_PROJECT_BYTES = 8 * 1024 * 1024` (8 MiB) → checked cumulatively on encoded module byte sums (`write.rs:94-97`) and on the final CFB blob length (`write.rs:113-114`) → `WriteError::Limit("project bytes")`.
- **Module Name Validation (`write.rs:78,84-92`):**
  - Reserved case-insensitive set pre-seeded with `"dir"` and `"_vba_project"`.
  - Must be `1..=31` bytes, first byte ASCII alphabetic (`is_ascii_alphabetic()`), remaining bytes ASCII alphanumeric or `'_'`, and case-insensitively unique (`to_ascii_lowercase()`).
  - Failure returns `WriteError::ModuleName(module.name.to_owned())`.
- **Source Validation & Normalization (`write.rs:117-170`):**
  - Normalizes `\r\n` and `\r` to `\n`, then re-emits `\r\n`.
  - Rejects embedded NUL (`'\0'`).
  - Rejects any line whose first ASCII-whitespace token equals `"Attribute"` (case-insensitive) **unless** the second token splits on `'.'` with the right-hand side starting with `"VB_"` (case-insensitive, e.g. member `Attribute Value.VB_UserMemId = 0` is allowed; module-level `Attribute VB_Name = ...` is rejected).
  - Prepends `Attribute VB_Name = "<name>"\r\n`, plus `VB_Base` GUID + 6 standard attributes (`VB_GlobalNameSpace`, `VB_Creatable`, `VB_PredeclaredId`, `VB_Exposed`, `VB_TemplateDerived`, `VB_Customizable`) for `Class` (`FCFB3D2A-...`, `document="False"`), `Workbook` (`00020819-...`, `document="True"`), and `Worksheet` (`00020820-...`, `document="True"`).
  - Encodes strictly via `encoding_rs::WINDOWS_1252.encode`; any unencodable scalar (e.g. `'雪'`) returns `WriteError::Source(module.name.to_owned())`.
- **Deterministic Project Output (`write.rs:9-10,79-82,172-284`):**
  - Fixed `PROJECT_NAME = "VBAProject"`, `PROJECT_ID = "{CB4A6FD3-4DB2-4698-915C-D69261AB7550}"`, `codepage = 1252`, `sys_kind = 3`, `compat_version = Some(6)`, `lcid = lcid_invoke = 0x0409`, two registered references (`stdole`, `Office`), `PROJECT` property encoding with deterministic `seed = 0, version = 2` (`CMG`, `DPB`, `GC`), `PROJECTwm` ANSI+UTF-16LE name map, `VBA/_VBA_PROJECT` 7-byte header `[0xcc, 0x61, 0xff, 0xff, 0, 1, 0]`, `VBA/dir` (compressed), and `VBA/<module>` (compressed) packed into a v3 CFB. Identical inputs always produce byte-identical output.

### Operation 2 — `compress` & `decompress` (`calcvba-ovba/src/compress.rs:10-212`, `calc-doc/src/vba_write.rs:75-80`)
- **`compress(input: &[u8]) -> Vec<u8>` (`compress.rs:142-159`):**
  - Always begins with MS-OVBA signature byte `0x01` (so `compress(&[]) == vec![1]`).
  - Processes input in 4096-byte chunks; copy tokens never cross chunk boundaries (`CANDIDATES = 128` lookback, `offset_bits` in `4..=12`, minimum match length `3`).
  - If compressed chunk payload `<= 4096` bytes: writes 2-byte LE header `0xB000 | (packed.len() - 1)` + `packed`.
  - Otherwise (incompressible chunk): writes raw chunk header `0x3FFF` (4096 bytes) + raw bytes + zero-padding to 4096 bytes (MS-OVBA 2.4.1.3.10).
- **`decompress(input: &[u8], limit: usize) -> Result<Vec<u8>, DecompressError>` (`compress.rs:29-107`):**
  - `DecompressError::{Invalid(&'static str), Limit}` (`compress.rs:10-15`).
  - Exact `Invalid(what)` strings (all 8):
    1. `"signature"` — empty or `input[0] != 1` (`:32`)
    2. `"chunk header"` — fewer than 2 bytes at chunk start (`:37`)
    3. `"chunk signature"` — `(header & 0x7000) != 0x3000` (`:40`)
    4. `"chunk size"` — `at + (header & 0xfff) + 3 > input.len()` (`:45`)
    5. `"raw chunk size"` — raw chunk `(header & 0x8000) == 0` has `end - at != 4096` (`:50`)
    6. `"expanded chunk size"` — literal byte would push chunk output past 4096 (`:75`)
    7. `"copy token"` — fewer than 2 bytes remain for a flagged copy token (`:81`)
    8. `"copy distance or expanded chunk size"` — `distance > size || size + length > 4096` (`:90`)
  - Exact `Limit` enforcement: checks `output.len() + 4096 > limit` (raw chunk, `:52-58`), `output.len() == limit` (literal, `:71-73`), and `output.len() + length > limit` (copy token, `:92-98`).
- **`calc-doc` incompressible final chunk detection (`vba_write.rs:75-80`, `tests/vba_writer.rs:199-224`, `rw14 finding 6`):**
  - `compress_vba_stream(input)` calls `compress(input)` and then `decompress(&compressed, input.len())`. When a final chunk of `3642..=4095` bytes is incompressible, `compress` emits a 4096-byte zero-padded raw chunk whose `decompress` expands to `> input.len()`, returning `Err(Limit)` so `compress_vba_stream` returns `None` instead of silently appending trailing NULs.
  - Critical edge-length sweep: `0, 1, 7, 8, 9, 15, 16, 17, 255, 256, 257, 3600, 3641, 3642, 3700, 3900, 4000, 4050, 4095, 4096, 4097, 8192, 8200, 12000`.

### Operation 3 — `Compound` Read & Storage Extraction (`calcvba-ovba/src/cfb.rs:10-521`)
- **`SIGNATURE` & `is_compound` (`cfb.rs:10,95-97`):** `[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]`; pure 8-byte prefix check (replicated directly in pure `pkg/calc_ovba_api` with zero FFI call!).
- **`Compound::open(bytes)` (`cfb.rs:100-292`):**
  - Parses header (`>= 512` bytes), FAT sectors (109 inline + DIFAT chain), directory stream (`128`-byte entries), iterative red-black sibling walk (guarded by `seen: Vec<bool>` and `MAX_DEPTH = 64`), sorts non-root entries lexicographically by `path`, parses mini-FAT (`mini_fat_start <= MAX_REGULAR`) and mini-stream (`root.start <= MAX_REGULAR`, truncated to `root.size`).
  - **NEVER reads any child stream payload during `open()`** (essential `dc-pun36` invariant).
- **`entries()` (`cfb.rs:368-370`):** Returns `&self.entries[1..]` (every `Storage` and `Stream`, excluding `Root`, sorted by `path`, `/`-separated with no leading `/`).
- **`find(path)` / `read(path)` / `read_entry(entry)` (`cfb.rs:500-520`):**
  - Case-insensitive lookup (`same_path`: ASCII fast-path, else per-`/`-segment UTF-16 code-unit length AND `to_uppercase()` equality, `cfb.rs:78-92`).
  - Dispatches to `mini_chain` when `entry.size < mini_cutoff` else regular FAT `chain` (truncating to `entry.size`; tolerant of short last sector / stream size past end-of-chain).
  - Call sites in `$DNACALC_ROOT`:
    - `encryption.rs:194-206`: `open`, `find("EncryptionInfo")`, `find("EncryptedPackage")`, `read(...)` (propagating `e.0` into `DecryptError::Unsupported`).
    - `xls/mod.rs:130-151,295`: `open`, `read("\u{5}SummaryInformation")`, `read("\u{5}DocumentSummaryInformation")`, `find("Workbook"|"Book")`, `read(name)`, `read("_SX_DB_CUR/{id:04X}")`.
    - `tests/vba_writer.rs:242-246`: `open`, `entries()`, `read_entry(entry)`.
- **`extract_storage(path)` (`cfb.rs:374-497`, `xls/mod.rs:799-801`):**
  - Empty `path` returns `Ok(None)` (`:375-377`).
  - Finds matching `Storage` via `same_path`; returns `Ok(None)` if absent.
  - Collects all descendant storages & streams under `prefix = "{storage.path.to_ascii_uppercase()}/"`.
  - Reads every descendant stream and checks cumulative byte count `total <= self.data.len()`, returning `CfbError("the streams of the storage hold more bytes than the file")` if aliased/overlapping chains would expand beyond the container size (`:466-471`).
  - Preserves 36-byte directory metadata (`0x50..0x74`: CLSID `[0..16]`, state bits `[16..20]`, timestamps `[20..36]`) for all descendant entries AND promotes the extracted storage's metadata to root while zeroing bytes `20..36` (`:475-487`).
  - Re-encodes as MS-CFB version 3 (`V3_SECTOR_SIZE = 512`, `:491-495`).

### Operation 4 — `cfb_write::write` (`calcvba-ovba/src/cfb_write.rs:12-15,174-487`)
- **Input:** `Vec<(String, Node)>` where `Node::Storage(Vec<(String, Node)>) | Node::Stream(Vec<u8>)`.
- **Call sites in `$DNACALC_ROOT`:**
  - `encryption.rs:460-464`: nested storage `\x06DataSpaces` (containing `Version`, `DataSpaceMap`, `DataSpaceInfo/StrongEncryptionDataSpace`, `TransformInfo/StrongEncryptionTransform/\x06Primary`) + `EncryptionInfo` + `EncryptedPackage`.
  - `xls/raw.rs:191`: single-stream `Workbook` wrapper.
  - `xls/pivot_cache.rs`, `xls/pivot_view.rs`, `tests/vba_writer.rs`: multi-stream & nested storage trees (`_SX_DB_CUR/*`, `VBA/*`).
- **Validation & Determinism (`cfb_write.rs:174-487`):**
  - `names_fit` (`:274-289`): every entry name must have `1..=31` UTF-16 code units, contain none of `'/'`, `'\\'`, `':'`, `'!'`, `'\0'`, and be unique among siblings under `to_uppercase()`. Violating any rule returns `None`.
  - Sorts siblings by MS-CFB order: UTF-16 upper-case length first, then UTF-16 upper-case lexicographical order (`compare`, `:174-180`), and constructs a balanced red-black tree with deepest incomplete level red (`:221-246`).
  - Streams with `1..4096` bytes go in the 64B mini-stream; empty (`0` B) streams have `start = END (0xFFFF_FFFE)`; streams `>= 4096` bytes go in regular 512B sectors.
  - Jointly sizes FAT and DIFAT sectors past the 109 inline header entries via fixed-point iteration (`:338-351`); returns `None` on overflow or `total_sectors >= DIFAT_MARK (0xFFFF_FFFC)` (`:352-357`).

### Operation 5 — Hostile-CFB Security Invariants (`cfb.rs`, `tests/vba_writer.rs:226-274`, `calcvba-ovba/tests/it/{hostile,review_cfb_bugs}.rs`)
Every hostile-input defense verified in `calcvba-ovba` must pass cleanly through our bridge without panic, abort, unbounded memory growth, or error loss:
1. **`dc-pun36` lazy stream reading:** Opening a CFB with a corrupted `__SRP_0` stream whose start mini-sector (`1078`) lies past the mini-FAT MUST succeed in `cfb_entries` and MUST succeed when reading intact streams (e.g., `PROJECT`, `VBA/dir`, `VBA/Module1`), while `cfb_read_stream(..., "VBA/__SRP_0")` returns `CfbError` containing `"mini sector chain"` (`tests/vba_writer.rs:232-274`).
2. **Version & shift allow-list:** Only `(major=3, shift=9)` (v3 masks directory stream sizes to 32 bits `&= 0xFFFF_FFFF`) and `(major=4, shift=12)`, with `mini_shift == 6` (`cfb.rs:107-114,209-211`).
3. **DIFAT loop & quadratic FAT defense (`dc-a7niy` / `review_cfb_bugs.rs:26-41`):** Caps DIFAT walk at `difat_count.min(sector_count + 1)` and rejects `fat_sectors.len() > sector_count` (`cfb.rs:142,158-160`).
4. **FAT & mini-FAT loop / out-of-bounds / marker collision defense (`hostile.rs:85-128`):** Rejects looping chains without allocating a multiple of the file size, rejects out-of-bounds sectors/FAT entries, and rejects chains entering `FAT_SECTOR (0xFFFF_FFFD)` or `DIFAT_SECTOR (0xFFFF_FFFC)` (`cfb.rs:301-328,339-362`).
5. **Storage nesting depth cap (`hostile.rs:183-211`):** Rejects storages nested past `MAX_DEPTH = 64` (`cfb.rs:16,260-262`).
6. **Directory graph cycle & empty/rootless defense:** `seen` bitmap prevents infinite sibling/child traversal; `count == 0` and `raw[0].kind != 5` rejected (`cfb.rs:185-187,223-225,233-244`).
7. **Aliased-chain extraction bomb defense (`hostile.rs:308-360`):** `extract_storage` refuses storages whose summed stream sizes exceed `self.data.len()` (`cfb.rs:466-471`).
8. **Panic-free on arbitrary bytes (`hostile.rs:248-305`):** Mutated projects and random bytes behind `SIGNATURE` never panic (critical since `calcvba-bridge` compiles with `panic = "abort"`!).

---

## 3. Mandatory Complication Audit — Bucket 1 / Bucket 2 / Bucket 3 Classification (`AGENTS.md` §3)

### 3.1 Bucket 1 — Essential Excel / MS-OVBA / MS-CFB Invariants (MUST Preserve 100% Intact)

| ID | Mechanism | Authoritative Source Citation | Non-Negotiable C-ABI & Blood Fidelity Requirement |
|---|---|---|---|
| **B1-1** | **Deterministic `write_project` byte stream & validation** | `calcvba-ovba/src/write.rs:11-170,172-284`; `calc-doc/src/vba_write.rs:56-71`; `tests/vba_writer.rs:13-95` | Bit-identical `vbaProject.bin` bytes vs Rust `calc-doc`; preserve exact `WriteError` discriminant split (`ModuleName`, `Source`, `Limit`, `Codec`) and exact payload strings (module name, `"module count"` / `"module bytes"` / `"project bytes"`, directory `Display` text). |
| **B1-2** | **MS-OVBA 2.4.1 `compress` / `decompress` & `rw14 finding 6`** | `calcvba-ovba/src/compress.rs:10-212`; `calc-doc/src/vba_write.rs:75-80`; `tests/vba_writer.rs:199-224` | Bit-identical compressed bytes (including `compress(&[]) == [1]` and `0x3FFF` zero-padded raw chunks) and exact `DecompressError.{Invalid { what }, Limit}` with all 8 `Invalid(what)` strings preserved verbatim across C-ABI. |
| **B1-3** | **`SIGNATURE` & `is_compound`** | `calcvba-ovba/src/cfb.rs:10,95-97`; `calc-doc/src/xls/mod.rs:87` | Exact 8-byte signature `[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]`, pure `is_compound(bytes)` in `pkg/calc_ovba_api` (no FFI hop). |
| **B1-4** | **Lazy `Compound::open` (`dc-pun36`)** | `calcvba-ovba/src/cfb.rs:100-292,368-370,500-520`; `tests/vba_writer.rs:226-274` | `cfb_entries` MUST ONLY call `Compound::open` + serialize `entries()` (NEVER reading stream payloads). `cfb_read_stream` reads ONLY the requested path; `cfb_read_streams` isolates per-stream errors into `CfbStreamResult.Err` without failing sibling streams. |
| **B1-5** | **Entry ordering, kinds & v3 32-bit size masking** | `calcvba-ovba/src/cfb.rs:208-211,268-275,368-370` | `cfb_entries` returns non-root entries in exact Rust lexicographical `path` order with exact `kind` (`Storage`, `Stream`, `Root`), `start: u32`, and `size: u64` (v3 masked to low 32 bits). |
| **B1-6** | **Case-insensitive UTF-16 path lookup (`same_path`)** | `calcvba-ovba/src/cfb.rs:78-92,398,500-504` | Preserve control-character stream names (`"\x05SummaryInformation"`, `"\x05DocumentSummaryInformation"`, `"\x06DataSpaces"`, `"\x06Primary"`) and non-ASCII UTF-8 paths verbatim as explicit `(ptr, len)` byte slices (NEVER NUL-terminated C strings!). |
| **B1-7** | **`extract_storage` metadata, v3 re-encoding & aliased-chain cap** | `calcvba-ovba/src/cfb.rs:374-497`; `calc-doc/src/xls/mod.rs:799-801`; `calcvba-ovba/tests/it/ovba.rs:82-113`, `hostile.rs:308-360` | Empty `path` → `Ok(None)`; absent storage → `Ok(None)`; exact 36-byte metadata preservation (root promotion zeroes `20..36`); v3 512B re-encoding; aliased-chain total `> data.len()` → `CfbError`. |
| **B1-8** | **Nested `cfb_write` tree, MS-CFB sorting & validation** | `calcvba-ovba/src/cfb_write.rs:174-487`; `calc-doc/src/encryption.rs:460-465`; `xls/raw.rs:191`; `hostile.rs:634-660` | Supports arbitrary nested `Storage`/`Stream` trees (`\x06DataSpaces/...`, `VBA/...`, `_SX_DB_CUR/...`), exact bit-identical v3 bytes, DIFAT chaining past 109 FAT sectors (`cfb_write.rs:503-516`), and returns `None` on invalid names (`0` or `>31` UTF-16 units, `/ \ : ! \0`, case-insensitive duplicate siblings) or sector-ID overflow. |
| **B1-9** | **Hostile-CFB error text preservation** | `calcvba-ovba/src/cfb.rs:20,101-114,144-168,186,224,261,305-327,348-361,470`; `calc-doc/src/encryption.rs:203`; `xls/mod.rs:130,150,801` | Exact `CfbError(String)` inner string `e.0` (NOT `Display`-prefixed `"compound file: ..."`, matching `encryption.rs:203` & `xls/mod.rs:130,150,801`) returned verbatim in Blood `CfbError { detail: str }`. |
| **B1-10** | **Panic-free / UB-free C-ABI boundary** | `calcvba-ovba/src/lib.rs:11`; `calcvba-ovba/tests/it/hostile.rs:248-305` | `calcvba-bridge` uses `panic = "abort"`; C-ABI shims MUST validate every pointer, length (`len == 0` safe even if `ptr == NULL`!), `len <= isize::MAX`, UTF-8 validity, wire framing bounds, and tree recursion depth before calling `calcvba-ovba`, returning status `5` (`BAD_INPUT`) on any framing violation — zero UB, zero aborts. |

---

### 3.2 Bucket 2 — Real Invariants, Upgradeable in Blood `v0.0.27`

| ID | Rust Mechanism | Blood `v0.0.27` Native Upgrade | Why Preserved, Safer & Empirically Verified |
|---|---|---|---|
| **B2-1** | Direct `calcvba-ovba` crate dependency in `calc-doc/Cargo.toml` | **Two-package split: pure `pkg/calc_ovba_api` (`caps: []`, zero `ffi`, zero deps) + isolated `pkg/calc_vba_bridge` (`caps: []`, `test_caps: [.Env, .Fs]`, `ffi: Ffi { ... }`)** | Blood `v0.0.27` (`share/guide/ffi.md:3`) requires `allow_ffi: true` on any `Dep` pointing to a package with an `ffi:` block. Keeping `pub shareable service OvbaBridge`, POD structs/enums, `CFB_SIGNATURE`/`is_compound`, and `Null`/`Mock` layers in `pkg/calc_ovba_api` lets `pkg/calc_doc` stay **100% pure Blood** (`caps: []`, zero `ffi`, zero `allow_ffi: true`). Under Blood `v0.0.27` Law S1, a library `layer` cannot internally conjure an `extern service`; therefore `pkg/calc_vba_bridge` exports `pub shareable extern service CalcvbaRaw` and `pub layer Live: calc_ovba_api.OvbaBridge needs { CalcvbaRaw }`, and binary/test roots (`tools/parity_driver`, integration tests) with `allow_ffi: true` wire `provide { calc_vba_bridge.CalcvbaRaw, calc_vba_bridge.Live }` (matching `pkg/calc_x87_hw`'s `X87Shim` + `HardFpu` pattern). |
| **B2-2** | `Ffi.archives` vs local static archive linking | **`Ffi.common: Link { lib_dirs: ["vendor/lib"], libs: ["calcvba_bridge"] }` + atomic regular-file staging (`cp` + `mv`) into gitignored `pkg/calc_vba_bridge/vendor/lib/libcalcvba_bridge.a`** | Verified directly in `share/guide/ffi.md:5` and `v0.0.27/blood` binary strings: `Ffi.archives` strictly requires remote `https://` `.tar.gz`/`.zip` URLs with 64-hex SHA-256 and fails under `--offline`/`--frozen`/`BLOOD_OFFLINE=1`. Meanwhile `Ffi.common: Link { lib_dirs: ["vendor/lib"], libs: ["calcvba_bridge"] }` works 100% offline across `blood test` and `blood build`, resolves `vendor/lib` relative to the package root (`native_link.blood:337-339`), and passes `-L<pkg>/vendor/lib -lcalcvba_bridge`. Because `pkg_link_nested_path` (`native_link.blood:292`) rejects symlinks escaping the package physical directory, `tools/parity-gate::ensure_calcvba_bridge()` MUST stage via atomic regular-file copy (only when SHA-256 changes, preserving Blood's incremental build cache), and `.gitignore` excludes `pkg/calc_vba_bridge/vendor/lib/`. |
| **B2-3** | Rust `calcvba-ovba` static archive build | **`tools/bridges/calcvba-bridge/` (`edition = "2024"`, `crate-type = ["staticlib"]`, `panic = "abort"`, `lto = "thin"`, `codegen-units = 1`, `target-dir: target/rust-bridges/`) pinning `git = "https://github.com/DnaCalc/CalcVBA.git", rev = "7b168006edfd7f666313d02928dfe567da9fc30f"`** | Keeping `.git` suffix on the URL matches `$DNACALC_ROOT/Cargo.lock:1636` verbatim so Cargo hits `/opt/cargo/git/checkouts/calcvba-348068a480d10b0f/7b16800` with zero network I/O. `panic = "abort"` eliminates `_Unwind_*`/`libgcc_s` unwind tables. All Cargo artifacts live strictly under `BloodCell/target/rust-bridges/` (zero writes to `$DNACALC_ROOT`). Reuses `RUSTC_WRAPPER=sccache` when installed. |
| **B2-4** | `Compound<'a>` repeated `open()` across multi-stream `.xls` reads | **Stateless `pub shareable service OvbaBridge` + batch `cfb_read_streams(data: [u8], paths: [str]) -> Vec<CfbStreamResult> fails { CfbError }`** | Eliminates lifetime-bound C handles, handle leaks, and self-referential `unsafe` Rust wrappers; makes `OvbaBridge` trivially `shareable` under `PoolTasks`; preserves `dc-pun36` lazy stream reads (`cfb_entries` never touches stream payloads); and lets `.xls` loading (`SummaryInformation`, `DocumentSummaryInformation`, `Workbook`/`Book`, `_SX_DB_CUR/*`) open the CFB once and fetch N streams in a single FFI crossing with per-stream isolation (`Missing` / `Data` / `Err`). |
| **B2-5** | Unsafe raw pointer handling at FFI boundary | **10 flat-buffer C-ABI symbols (`bc_ovba_buf_free`, `bc_ovba_buf_copy` + 8 ops) + fixed-width `u64` `BcOvbaBuf` (`FlatClass.BitExact`) + post-call `defer` buffer freeing + ZERO `std.Unsafe`** | Zero `unsafe` keyword AND zero `std.Unsafe` anywhere in `.blood` (`AGENTS.md` §4 & Blood `v0.0.27` Decision D4). Blood passes input byte slices as `[u8]` (`(const uint8_t*, size_t)` per `ffi.md:11`), receives Rust-allocated output/error descriptors in `@repr(C) @derive(Copy) struct BcOvbaBuf { ptr: u64, len: u64, cap: u64 }` (`FlatClass.BitExact`, permitted as `mut out: BcOvbaBuf` under `ForeignNeed.WritableRecord`), schedules `defer free_buf(out)` / `defer free_buf(err)` strictly **after** the FFI call, and copies bytes via `CalcvbaRaw.buf_copy(ptr, len, cap, mut dst)` (`bc_ovba_buf_copy`, single native `memcpy` into a safe Blood `mut dst: [u8]` slice). |
| **B2-6** | Campaign 1 `libdnacalc.a` staticlib link purity | **Strict DAG boundary: `pkg/calc_ffi` does NOT depend on `pkg/calc_vba_bridge`** | Blood `v0.0.27` enforces `static archive cannot embed a package's -l/-L/-framework/ld flags` on `--emit staticlib`. Because `pkg/calc_ffi` (Campaign 1) has zero dependency path to `pkg/calc_vba_bridge`, `libdnacalc.a` continues to build cleanly with zero external library flags. Verified by an explicit purity check in `tools/parity-gate --milestone c2-0`. |
| **B2-7** | Campaign 5 pure-Blood `CalcVBA` swap | **Zero-ripple service layer swap (`provide { calc_vba_bridge.CalcvbaRaw, calc_vba_bridge.Live }` → `provide { calc_vba.Native }`)** | Because `pkg/calc_doc` depends only on `calc_ovba_api.OvbaBridge`, Campaign 5 implements `pub layer Native: calc_ovba_api.OvbaBridge` in pure Blood, differentially proves `Native == Live` across all fixtures, swaps one `provide` clause at binary/test roots, and deletes `pkg/calc_vba_bridge` + `tools/bridges/calcvba-bridge` with zero diff in `pkg/calc_doc`. |
| **B2-8** | Campaign 2 differential parity harness | **Extended `tools/parity-driver-rust` (+ `calc-xml` + `calcvba-ovba`), `tools/parity_driver`, and `tools/parity-gate` (`--milestone c2-0..c2-4`, package-scoped tests, fail-closed `compare-doc`, 4 planted-fault checks)** | Mirrors Chunk 0's differential oracle architecture: `tools/parity-driver-rust/Cargo.toml` adds both `calc-xml` and direct `calcvba-ovba` (`rev = "7b168006..."`, because `calc-doc` keeps `xls::{cfb, cfb_write}` `pub(crate)` and does not re-export `compress`/`decompress`), reads all 378 fixtures (120 workbooks = 1.41 MiB) directly from read-only `$DNACALC_ROOT/crates/calc-doc/tests/fixtures/`, runs package-scoped `blood test` in C2-0..C2-3 (30s–3m target, `<10s` `--quick-status` Stop hook), and verifies Campaign 1 + Campaign 2 together in C2-4. |

---

### 3.3 Bucket 3 — Accidental Rust / Borrow-Checker Ceremony (Simplified with Proof)

| ID | Rust Ceremony | Source Citation | Proof Safe to Simplify |
|---|---|---|---|
| **B3-1** | `Compound<'a>` lifetime-bound struct borrowing `&'a [u8]` | `calcvba-ovba/src/cfb.rs:51-62` | Exists in Rust to avoid cloning the container buffer across multiple method calls on one open file. Across a C-ABI boundary, exposing a lifetime-bound handle would require either cloning the input into a heap `Box<OwnedCompound>` with self-referential `unsafe` or manual lifetime tokens vulnerable to use-after-free. Stateless operations (`cfb_entries`, `cfb_read_stream`, `cfb_read_streams`, `cfb_extract_storage`) preserve 100% of observable behavior (including `dc-pun36` lazy reads) while eliminating all handle lifecycle bugs and making `OvbaBridge` `shareable`. |
| **B3-2** | `WriteError::Directory(directory::Error)` nested error enum | `calcvba-ovba/src/write.rs:49`, `directory.rs:7-28`; `calc-doc/src/vba_write.rs:56-65` | `calc-doc/src/vba_write.rs:62` itself immediately flattens `WriteError::Directory(e)` via `other => VbaWriteError::Codec(other.to_string())` and never inspects `directory::Error` variants. Flattening across the C-ABI directly into `OvbaWriteError.Codec { detail: str }` (carrying `e.to_string()`) preserves 100% of `calc-doc`'s exact error messages without dragging 4 internal `directory::Error` variants across FFI. |
| **B3-3** | Thin re-export shim modules `xls/cfb.rs` (4 L) and `xls/cfb_write.rs` (3 L) | `$DNACALC_ROOT/crates/calc-doc/src/xls/{cfb.rs,cfb_write.rs}` | Pure Rust module re-exports (`pub(crate) use calcvba_ovba::...`). Absorbed directly into `pkg/calc_ovba_api` types and `service OvbaBridge`. |
| **B3-4** | Unused `calcvba-ovba` public APIs (`read_project`, `read_project_with_limits`, `directory::{read, write}`, `compress::decompress_source`, `Compound::edit_storage`, `cfb_write::Storage`) | `calcvba-ovba/src/{lib.rs,project.rs,directory.rs,compress.rs,cfb.rs,cfb_write.rs}` | Verified via `rg` across `$DNACALC_ROOT/crates/calc-{xml,doc-model,doc}/src/`: **0** call sites in Campaign 2 crates (`read_project` / `edit_storage` are only called by `calc-vba` / `calcvba-office` in Campaign 3+). Omitting them keeps the C2-0 C-ABI strictly minimal; if needed later in Campaign 3 (`VbaOfficeBridge`), they sit cleanly in a separate bridge or extension. |
| **B3-5** | `#[non_exhaustive]` attributes on `SourceModuleKind`, `WriteError`, `DecompressError`, `EntryKind` | `calcvba-ovba/src/{write.rs,compress.rs,cfb.rs}` | Rust semver crate-evolution marker; inside BloodCell's pinned workspace (`pkg/calc_ovba_api`), exhaustive Blood `match` over all live variants gives stronger compile-time safety. |

---

## 4. Concrete Wire Protocol Specification (All 10 C-ABI Symbols)

All multi-byte integers in binary wire buffers are **strictly little-endian** (`u32`, `u64`). All strings are **UTF-8 bytes** (explicitly length-prefixed; **NEVER** NUL-terminated — essential because CFB stream names include leading control bytes `\x05`, `\x06` and VBA source tests intentionally pass embedded `\0` to trigger `OvbaWriteError.Source`).

### 4.1 Shared Buffer Struct & Memory Ownership Contract

`BcOvbaBuf` uses three fixed-width `u64` fields on both sides so Blood `v0.0.27` classifies it as `FlatClass.BitExact` (rank 0), which is legal for in-place `mut out: BcOvbaBuf` / `mut err: BcOvbaBuf` parameters under `ForeignNeed.WritableRecord` (whereas embedding `std.ffi.MutPtr<u8>` classifies as `FlatClass.CPtrSafe` and is rejected for `mut` records) and avoids target-width `CSize` layout checks.

**Rust side (`tools/bridges/calcvba-bridge/src/lib.rs`, `edition = "2024"`):**
```rust
#[repr(C)]
pub struct BcOvbaBuf {
    pub ptr: u64,
    pub len: u64,
    pub cap: u64,
}
```
Rust performs explicit conversions: `*mut u8 -> u64` via `ptr as usize as u64`, `u64 -> *mut u8` via `usize::try_from(ptr)` → `addr as *mut u8`, and `usize <-> u64` via `u64::try_from` / `usize::try_from` (never unchecked `as` truncation).

**Blood side (`pkg/calc_vba_bridge/raw_ffi.blood`):**
```blood
@repr(C)
@derive(Copy)
pub struct BcOvbaBuf {
    pub ptr: u64
    pub len: u64
    pub cap: u64
}
```

**Ownership & Lifetime Invariants:**
1. **Initialization on entry:** Every Rust C-ABI function taking `out: *mut BcOvbaBuf` or `err: *mut BcOvbaBuf` MUST first verify the out-pointer itself is non-null (else return `STATUS_BAD_INPUT = 5`) and immediately zero-initialize `*out = BcOvbaBuf { ptr: 0, len: 0, cap: 0 }` (and `*err` if present) before doing any work.
2. **Rust allocation transfer (`vec_into_buf`):**
   - When returning a `Vec<u8>`, if `v.capacity() == 0` (e.g. empty output `Vec::new()`), write `{ ptr: 0, len: 0, cap: 0 }`.
   - Otherwise, verify `u64::try_from(v.len())` and `u64::try_from(v.capacity())` succeed, call `let mut v = std::mem::ManuallyDrop::new(v);`, and write `{ ptr: v.as_mut_ptr() as usize as u64, len: len_u64, cap: cap_u64 }`.
3. **Freeing (`bc_ovba_buf_free`):**
   - Signature: `#[unsafe(no_mangle)] pub unsafe extern "C" fn bc_ovba_buf_free(ptr: u64, len: u64, cap: u64)`
   - Blood declaration: `fn buf_free(ptr: u64, len: u64, cap: u64) = "bc_ovba_buf_free"`
   - If `ptr == 0 || cap == 0` (including `(0, 0, 0)`): **silent no-op**.
   - Otherwise: validates `len <= cap` and `usize::try_from` for all 3 fields (`ptr`, `len`, `cap`), and drops `unsafe { Vec::from_raw_parts(addr as *mut u8, len, cap) }`.
   - **CRITICAL post-call `defer` ordering:** Blood callers **MUST** attach `defer free_buf(out)` and `defer free_buf(err)` **strictly AFTER** `CalcvbaRaw.<op>(..., mut out, mut err)` returns — NEVER before! Because `BcOvbaBuf` is `@derive(Copy)`, placing `defer` before the call would capture the pre-call zeroed `{ 0, 0, 0 }` copy by value and leak the Rust-allocated `Vec<u8>`. Placing `defer` immediately after the call guarantees buffers are freed on success, typed `fails`, `buf_copy != 0`, and malformed-wire errors.
4. **Input slice safety (`slice_from_raw`):**
   - Blood passes `x: [u8]` to `extern service`, which lowers to `(const uint8_t* ptr, size_t len)` (`ffi.md:11`). For an empty Blood slice (`len == 0`), `ptr` may be `NULL` or a non-null dangling pointer.
   - Rust MUST handle `len == 0` by returning `Ok(&[])` **without calling `std::slice::from_raw_parts(ptr, 0)`** (avoiding Rust's non-null precondition UB!).
   - If `len > 0 && (ptr.is_null() || len > isize::MAX as usize)`, Rust immediately returns `STATUS_BAD_INPUT = 5`.
5. **Zero-`std.Unsafe` Blood copy-out (`bc_ovba_buf_copy`):**
   - Rust signature:
     ```rust
     #[unsafe(no_mangle)]
     pub unsafe extern "C" fn bc_ovba_buf_copy(
         ptr: u64,
         len: u64,
         cap: u64,
         dst_ptr: *mut u8,
         dst_len: usize,
     ) -> i32
     ```
   - Rust validation: if `len == 0 && dst_len == 0` → return `0`; else requires `ptr != 0`, `len <= cap`, `usize::try_from(len) == Ok(dst_len)`, `dst_len <= isize::MAX as usize`, `!dst_ptr.is_null()`, and `usize::try_from(ptr)` succeeds; copies `dst_len` bytes via `std::ptr::copy_nonoverlapping(addr as *const u8, dst_ptr, dst_len)` and returns `0` (else `STATUS_BAD_INPUT = 5`).
   - Blood declaration: `fn buf_copy(ptr: u64, len: u64, cap: u64, mut dst: [u8]) -> i32 = "bc_ovba_buf_copy"`
   - Blood helper inside `pkg/calc_vba_bridge/raw_ffi.blood`: `copy_buf_to_vec(buf: BcOvbaBuf) -> Option<Vec<u8>> needs { CalcvbaRaw }` — if `buf.len == 0u64`, returns `.Some(Vec.new())`; otherwise allocates a zero-filled `Vec<u8>` of length `buf.len`, calls `let rc = CalcvbaRaw.buf_copy(buf.ptr, buf.len, buf.cap, mut out.view_of_mut())` (exact safe `mut dst: [u8]` slice pattern proven in `pkg/calc_x87_hw/shim.blood`), and returns `.Some(out)` when `rc == 0` else `.None`. **Zero `std.Unsafe` and zero `unsafe` keyword anywhere in `.blood`**, plus a single native `memcpy` instead of a per-byte Blood loop on multi-MB CFB streams.

### 4.2 Exact 10-Symbol C-ABI Table, Status Codes & Error Mapping

All 10 symbols match `ffi.symbols: ["bc_ovba_*", "bc_cfb_*"]`:

| # | C Symbol | C Signature | Status Codes (`i32`) |
|---:|---|---|---|
| 1 | `bc_ovba_buf_free` | `void bc_ovba_buf_free(uint64_t ptr, uint64_t len, uint64_t cap)` | *(void; `ptr == 0` or `cap == 0` is no-op)* |
| 2 | `bc_ovba_buf_copy` | `int32_t bc_ovba_buf_copy(uint64_t ptr, uint64_t len, uint64_t cap, uint8_t *dst_ptr, size_t dst_len)` | `0`=Ok (copied `dst_len` bytes), `5`=BadInput |
| 3 | `bc_ovba_write_project` | `int32_t bc_ovba_write_project(const uint8_t *mods_ptr, size_t mods_len, BcOvbaBuf *out, BcOvbaBuf *err)` | `0`=Ok (`out`=CFB bytes), `1`=ModuleName (`err`=name), `2`=Source (`err`=name), `3`=Limit (`err`=limit label), `4`=Codec (`err`=directory Display), `5`=BadInput (`err`=detail) |
| 4 | `bc_ovba_compress` | `int32_t bc_ovba_compress(const uint8_t *in_ptr, size_t in_len, BcOvbaBuf *out)` | `0`=Ok (`out`=compressed bytes), `5`=BadInput *(note: takes no `err` buffer)* |
| 5 | `bc_ovba_decompress` | `int32_t bc_ovba_decompress(const uint8_t *in_ptr, size_t in_len, uint64_t limit, BcOvbaBuf *out, BcOvbaBuf *err)` | `0`=Ok (`out`=decompressed bytes), `1`=Invalid (`err`=exact `what` str), `2`=Limit, `5`=BadInput (`err`=detail) |
| 6 | `bc_cfb_entries` | `int32_t bc_cfb_entries(const uint8_t *data_ptr, size_t data_len, BcOvbaBuf *out, BcOvbaBuf *err)` | `0`=Ok (`out`=framed entries), `1`=CfbError (`err`=exact `e.0`), `5`=BadInput (`err`=detail) |
| 7 | `bc_cfb_read_stream` | `int32_t bc_cfb_read_stream(const uint8_t *data_ptr, size_t data_len, const uint8_t *path_ptr, size_t path_len, BcOvbaBuf *out, BcOvbaBuf *err)` | `0`=Some (`out`=stream bytes), `1`=None (missing stream), `2`=CfbError (`err`=exact `e.0`), `5`=BadInput (`err`=detail) |
| 8 | `bc_cfb_read_streams` | `int32_t bc_cfb_read_streams(const uint8_t *data_ptr, size_t data_len, const uint8_t *paths_ptr, size_t paths_len, BcOvbaBuf *out, BcOvbaBuf *err)` | `0`=Ok (`out`=framed per-path results), `2`=CfbError on `Compound::open` (`err`=exact `e.0`), `5`=BadInput (`err`=detail) |
| 9 | `bc_cfb_extract_storage` | `int32_t bc_cfb_extract_storage(const uint8_t *data_ptr, size_t data_len, const uint8_t *path_ptr, size_t path_len, BcOvbaBuf *out, BcOvbaBuf *err)` | `0`=Some (`out`=extracted v3 CFB), `1`=None (missing storage or empty path), `2`=CfbError (`err`=exact `e.0`), `5`=BadInput (`err`=detail) |
| 10 | `bc_cfb_write` | `int32_t bc_cfb_write(const uint8_t *tree_ptr, size_t tree_len, BcOvbaBuf *out, BcOvbaBuf *err)` | `0`=Ok (`out`=v3 CFB bytes), `1`=LimitOrInvalidName (`None` from `cfb_write::write`), `5`=BadInput (`err`=detail) |

*Note on `limit: u64` in `bc_ovba_decompress`:* Rust converts `usize::try_from(limit).unwrap_or(usize::MAX)` so 32-bit targets never truncate a large limit modulo `2^32`.

**Complete `Live` Error Mapping for `STATUS_BAD_INPUT = 5`, `buf_copy != 0`, Wire Encode/Decode Errors & Unexpected Status Codes:**

| `OvbaBridge` Operation | Mapping on `STATUS_BAD_INPUT = 5` / `buf_copy != 0` / Wire Error / Unknown Status |
|---|---|
| `write_project` | `fail OvbaWriteError.Codec { detail }` *(including `encode_modules` `> 0xFFFF_FFFFu64` length overflow)* |
| `decompress` | `fail OvbaDecompressError.Invalid { what: detail }` |
| `cfb_entries`, `cfb_read_stream`, `cfb_read_streams`, `cfb_extract_storage` | `fail CfbError { detail }` *(including `encode_paths` length overflow and `decode_entries`/`decode_stream_results` framing errors)* |
| `cfb_write` | Return `.None` *(including `encode_cfb_nodes` depth `> 128`, length `> 0xFFFF_FFFFu64` overflow, `STATUS_BAD_INPUT = 5`, or `buf_copy != 0`)* |
| `compress` | Return `Vec.new()` *(unreachable for valid Blood `[u8]`; note `bc_ovba_compress` does not take `err`)* |

### 4.3 Exact Binary Wire Framing Formats (Little-Endian)

Every framing encoder and decoder in both Rust (`calcvba-bridge`) and Blood (`calc_vba_bridge`) MUST enforce strict bounds:
- **No silent `u32` truncation on encode:** Rust encoders (`bc_cfb_entries`, `bc_cfb_read_streams`) MUST validate every count and byte length via `u32::try_from(len)` (returning `STATUS_BAD_INPUT = 5` on overflow — never `as u32`). Blood `wire.blood` encoders (`encode_modules`, `encode_paths`, `encode_cfb_nodes`) MUST check every count and byte length `<= 0xFFFF_FFFFu64` before casting to `u32` (never silent `.to_u32()` truncation), propagating failures per §4.2.
- **Strict fail-closed decode:** Every decoder MUST reject truncated frames, invalid tags, invalid UTF-8, AND trailing unconsumed bytes (`cursor != input.len()`) with `STATUS_BAD_INPUT = 5` (Rust) or the op-specific error in §4.2 (Blood).

1. **`bc_ovba_write_project` Input (`mods_ptr`, `mods_len`):**
   ```
   count: u32
   repeat count times:
     kind:     u8     // 0=Standard, 1=Class, 2=Workbook, 3=Worksheet (any other -> 5 BadInput)
     name_len: u32
     name:     [u8; name_len]  // valid UTF-8 (invalid UTF-8 -> 5 BadInput)
     src_len:  u32
     src:      [u8; src_len]   // valid UTF-8 (may contain '\0'; invalid UTF-8 -> 5 BadInput)
   ```
   - Empty module list (`count == 0`) is encoded as 4 zero bytes `[0, 0, 0, 0]` (valid: produces an empty `VBAProject` CFB matching `calcvba_ovba::write_project(&[])`).
   - Guard: `count > 1025` is NOT rejected at the wire decoder before `write_project` — instead, if `count > 1024`, let `write_project` return `WriteError::Limit("module count")` (status `3`), while capping pre-allocation via `Vec::with_capacity(count.min(2048))` so a hostile `count = 0xFFFF_FFFF` cannot OOM before failing EOF check!

2. **`bc_cfb_entries` Output (`out`):**
   ```
   count: u32
   repeat count times:
     kind:     u8     // 1=Storage, 2=Stream, 3=Root (matches MS-CFB kinds where Storage=1, Stream=2)
     start:    u32
     size:     u64
     path_len: u32
     path:     [u8; path_len]  // valid UTF-8
   ```
   - Note: `Compound::entries()` excludes root (`&self.entries[1..]`), so live outputs contain `1` (`Storage`) and `2` (`Stream`); tag `3` (`Root`) is included for completeness of `CfbEntryKind`.

3. **`bc_cfb_read_streams` Input (`paths_ptr`, `paths_len`) & Output (`out`):**
   - **Input:**
     ```
     count: u32
     repeat count times:
       path_len: u32
       path:     [u8; path_len]  // valid UTF-8
     ```
   - **Output (when `Compound::open(data)` succeeds, status `0`):**
     ```
     count: u32  // equals input count, in exact input order
     repeat count times:
       tag: u8   // 0=Missing (None), 1=Data (Ok(Some(bytes))), 2=Err (Err(CfbError))
       len: u32  // 0 if tag==0; byte length of stream if tag==1; byte length of UTF-8 e.0 if tag==2
       payload: [u8; len]
     ```
   - **Critical `dc-pun36` invariant:** If `Compound::open(data)` fails, returns status `2` with `err = e.0`. If `Compound::open(data)` succeeds, each path is read independently via `compound.read(path)` so a corrupted stream (`tag = 2`) NEVER prevents reading healthy streams in the same batch!

4. **`bc_cfb_write` Input (`tree_ptr`, `tree_len`):**
   ```
   node_list :=
     count: u32
     repeat count times:
       tag:      u8    // 1=Storage, 2=Stream (any other -> 5 BadInput)
       name_len: u32
       name:     [u8; name_len]  // valid UTF-8 (may contain '\0' etc. so names_fit returns None -> status 1!)
       if tag == 1 (Storage):
         children: node_list     // recursive; decoder enforces depth <= 128 -> else 5 BadInput
       if tag == 2 (Stream):
         data_len: u32
         data:     [u8; data_len]
   ```
   - **Pre-allocation guard:** Never pre-allocate `Vec::with_capacity(count)` directly from untrusted `count`; cap at `count.min(4096)` so truncated frames fail with `STATUS_BAD_INPUT = 5` without OOM.
   - **Depth guard:** Track recursion depth in both encoder and decoder (`MAX_WIRE_DEPTH = 128`); note `cfb_write::write` accepts up to whatever depth fits in memory, while `cfb::Compound::open` enforces `MAX_DEPTH = 64`, so a wire cap of `128` allows C2-0 hostile-CFB tests to construct a `depth = 65..70` nested CFB via `cfb_write` and assert `cfb_entries` rejects it with `"storages nest deeper than the reader follows"`!

### 4.4 Blood `extern service CalcvbaRaw` & `Live` Layer Wiring (`pkg/calc_vba_bridge/{raw_ffi,live}.blood`)

```blood
pub shareable extern service CalcvbaRaw {
    fn buf_free(ptr: u64, len: u64, cap: u64) = "bc_ovba_buf_free"
    fn buf_copy(ptr: u64, len: u64, cap: u64, mut dst: [u8]) -> i32 = "bc_ovba_buf_copy"
    fn write_project(mods: [u8], mut out: BcOvbaBuf, mut err: BcOvbaBuf) -> i32 = "bc_ovba_write_project"
    fn compress(input: [u8], mut out: BcOvbaBuf) -> i32 = "bc_ovba_compress"
    fn decompress(input: [u8], limit: u64, mut out: BcOvbaBuf, mut err: BcOvbaBuf) -> i32 = "bc_ovba_decompress"
    fn cfb_entries(data: [u8], mut out: BcOvbaBuf, mut err: BcOvbaBuf) -> i32 = "bc_cfb_entries"
    fn cfb_read_stream(data: [u8], path: [u8], mut out: BcOvbaBuf, mut err: BcOvbaBuf) -> i32 = "bc_cfb_read_stream"
    fn cfb_read_streams(data: [u8], paths: [u8], mut out: BcOvbaBuf, mut err: BcOvbaBuf) -> i32 = "bc_cfb_read_streams"
    fn cfb_extract_storage(data: [u8], path: [u8], mut out: BcOvbaBuf, mut err: BcOvbaBuf) -> i32 = "bc_cfb_extract_storage"
    fn cfb_write(tree: [u8], mut out: BcOvbaBuf, mut err: BcOvbaBuf) -> i32 = "bc_cfb_write"
}

pub layer Live: calc_ovba_api.OvbaBridge needs { CalcvbaRaw } {
    // ...
}
```
- **Root wiring (`tools/parity_driver/main.blood`, `pkg/calc_vba_bridge/bridge_tests.blood`, future `pkg/calc_doc` integration tests with `allow_ffi: true`):**
  ```blood
  provide { calc_vba_bridge.CalcvbaRaw, calc_vba_bridge.Live } {
      // ...
  }
  ```
- **Campaign 5 retirement:** replaces that single root clause with `provide { calc_vba.Native } { ... }`. Because `OvbaBridge` is `shareable`, marking `CalcvbaRaw` `pub shareable extern service` satisfies Blood `v0.0.27`'s rule that all services in a `shareable` layer's `needs` must also be `shareable`.

### 4.5 Pure Blood Service Contract (`pkg/calc_ovba_api`)

```blood
pub const CFB_SIGNATURE: [u8; 8] = [0xD0u8, 0xCFu8, 0x11u8, 0xE0u8, 0xA1u8, 0xB1u8, 0x1Au8, 0xE1u8]
pub fn is_compound(bytes: [u8]) -> bool

pub enum OvbaModuleKind { Standard, Class, Workbook, Worksheet }
pub struct OvbaSourceModule { pub name: str, pub kind: OvbaModuleKind, pub source: str }
pub enum OvbaWriteError {
    ModuleName { name: str }
    Source { name: str }
    Limit { what: str }
    Codec { detail: str }
}
pub enum OvbaDecompressError {
    Invalid { what: str }
    Limit
}
pub enum CfbEntryKind { Storage, Stream, Root }
pub struct CfbEntry { pub path: str, pub kind: CfbEntryKind, pub start: u32, pub size: u64 }
pub enum CfbNode {
    Storage { name: str, children: Vec<CfbNode> }
    Stream { name: str, data: Vec<u8> }
}
pub struct CfbError { pub detail: str }
pub enum CfbStreamResult {
    Missing
    Data { bytes: Vec<u8> }
    Err { error: CfbError }
}

pub shareable service OvbaBridge {
    fn write_project(modules: [OvbaSourceModule]) -> Vec<u8> fails { OvbaWriteError }
    fn compress(input: [u8]) -> Vec<u8>
    fn decompress(input: [u8], limit: u64) -> Vec<u8> fails { OvbaDecompressError }
    fn cfb_entries(data: [u8]) -> Vec<CfbEntry> fails { CfbError }
    fn cfb_read_stream(data: [u8], path: str) -> Option<Vec<u8>> fails { CfbError }
    fn cfb_read_streams(data: [u8], paths: [str]) -> Vec<CfbStreamResult> fails { CfbError }
    fn cfb_extract_storage(data: [u8], path: str) -> Option<Vec<u8>> fails { CfbError }
    fn cfb_write(root: [CfbNode]) -> Option<Vec<u8>>
}
```
- **Pure helper in `pkg/calc_ovba_api`:** `pub fn compress_vba_stream(input: [u8]) -> Option<Vec<u8>> needs { OvbaBridge }` implementing `vba_write.rs:75-80`'s `compress` + `decompress(&packed, input.len)` incompressible-short-chunk guard cleanly once for all callers.
- **Pure test layers in `pkg/calc_ovba_api`:** `pub layer Null: OvbaBridge` (deterministic stubs/failures for pure non-CFB unit tests) and `pub layer Mock(...): OvbaBridge` (in-memory canned responses for pure `calc_doc` unit tests without linking any C/Rust archive; note that because `OvbaBridge` is `shareable`, any retained state inside `Mock` MUST be `Shareable` — e.g. owned immutable `Vec`/`Map`/`str` or `std.sync.Mutex<...>`, no borrowed `view` slices).

---

## 5. Risk & Verification Matrix (Chunk C2-0 Exit Gate)

| Risk / Invariant | Concrete Failure Mode If Violated | Concrete C2-0 Test & Gate Verification |
|---|---|---|
| **B1-1** (`write_project`) | Non-deterministic bytes, wrong `WriteError` variant, Win-1252/NUL/`Attribute` bypass, wrong `MAX_*` limit | `pkg/calc_vba_bridge/bridge_tests.blood` (`Standard`/`Class`/`Workbook`/`Worksheet` round-trip, determinism, duplicate case-insensitive name, `"dir"`/`"_VBA_PROJECT"`/`"A/B"`/`"1Module"`/`32+` char name, `'雪'` non-Win-1252, embedded `'\0'`, forbidden `"  attribute VB_Name = ..."` vs allowed member `"Attribute Value.VB_UserMemId = 0"`, `1025` modules → `Limit("module count")`) + Rust-vs-Blood `ovba-diff` SHA-256 parity. |
| **B1-2** (`compress`/`decompress`) | `rw14 finding 6` trailing-NUL corruption on `3642..=4095` incompressible chunks; wrong `Invalid(what)` string | `pkg/calc_vba_bridge/bridge_tests.blood` sweeps all 18 `vba_writer.rs:213-215` lengths (`0..=12000`) × 3 patterns (LCG random, repeated `'x'`, half-repeat), checks `compress(&[]) == [1]`, checks `compress_vba_stream` returns `.None` on incompressible short final chunks, verifies all 8 `DecompressError.Invalid(what)` labels and `DecompressError.Limit` + `ovba-diff`. |
| **B1-3..B1-6** (CFB read, `dc-pun36`, `same_path`) | Eager stream read breaks `dc-pun36`; NUL/control byte path truncation (`\x05`/`\x06`); broken case-insensitive lookup | `pkg/calc_vba_bridge/bridge_tests.blood`: constructs `vba_writer.rs:232-274` `dc-pun36` blob (corrupted `__SRP_0` mini-sector `1078`), proves `cfb_entries` succeeds, `cfb_read_stream("VBA/Module1")` succeeds, `cfb_read_stream("VBA/__SRP_0")` fails with `"mini sector chain"`, `cfb_read_streams(["VBA/Module1", "VBA/__SRP_0", "NO_SUCH"])` returns `[Data, Err, Missing]`; tests `\x05SummaryInformation`, `\x06DataSpaces`, case-insensitive ASCII & non-ASCII paths; reads live `$DNACALC_ROOT/.../encrypted/agile.xlsx` & `dc_4j0e/FormsWorkbook.xls`. |
| **B1-7** (`extract_storage`) | Lost CLSID/state bits, timestamps not zeroed on root promotion, aliased-chain memory bomb | `pkg/calc_vba_bridge/bridge_tests.blood`: extracts `_VBA_PROJECT_CUR` from live `FormsWorkbook.xls` (bit-exact SHA-256 vs Rust in `ovba-diff`), tests empty path → `.None`, absent path → `.None`, and constructs aliased-chain storage exceeding file length asserting `CfbError` (`"more bytes than the file"`). |
| **B1-8** (`cfb_write`) | Invalid name accepted, nested storage dropped, DIFAT broken above 109 FAT sectors | `pkg/calc_vba_bridge/bridge_tests.blood`: nested `\x06DataSpaces` tree round-trip, invalid names (`""`, 32-char, `"a/b"`, `"a\\b"`, `"a:b"`, `"a!b"`, `"a\0b"`, case-insensitive duplicate siblings) → `.None`, and `7.2 MiB` large stream exercising DIFAT chaining (`cfb_write.rs:503-516`) + `ovba-diff`. |
| **B1-9..B1-10** (Hostile CFB + C-ABI safety) | Panic/abort in `calcvba-bridge`, OOM on looping DIFAT/FAT/mini-FAT, UB on `(NULL, 0)` slice, memory leak | `pkg/calc_vba_bridge/bridge_tests.blood`: truncated `<512B`, bad signature, unsupported `(major, shift)` & `mini_shift != 6`, looping DIFAT (`review_cfb_bugs.rs:7-41`), looping FAT/directory (`hostile.rs:85-128`), looping mini-FAT, FAT/DIFAT marker collision, `depth = 65` storage nesting (`MAX_DEPTH=64`), empty inputs (`&[]`, `""`), plus Rust unit tests in `tools/bridges/calcvba-bridge/src/lib.rs` directly testing NULL out-pointers, `(NULL, 0)`, `(NULL, 1)`, truncated/corrupt wire buffers, invalid UTF-8, and `depth > 128` wire trees (all returning status `5` cleanly with 0 aborts). |
| **B2-1 / B2-2 / B2-3** (Link & staging) | `Ffi.archives` offline failure, symlink escape rejection, Cargo network fetch, staticlib symbol collision or missing system libs | `tools/parity-gate::ensure_calcvba_bridge()` builds offline (`cargo build --release --manifest-path tools/bridges/calcvba-bridge/Cargo.toml --target-dir target/rust-bridges`), verifies `rustc --print native-static-libs` and `nm -g --defined-only` symbol hygiene, atomically copies regular file into `pkg/calc_vba_bridge/vendor/lib/libcalcvba_bridge.a` (gitignored), and runs `BLOOD_NO_VERDICT_CACHE=1 blood check && blood lint && blood test pkg/calc_ovba_api pkg/calc_vba_bridge tools/parity_driver --release`. |
| **B2-6** (`libdnacalc.a` purity) | `pkg/calc_ffi` accidentally gaining a dep on `pkg/calc_vba_bridge` and breaking `--emit staticlib` | Explicit `libdnacalc.a` purity check in `tools/parity-gate --milestone c2-0` asserting `pkg/calc_ffi/package.blood` (and its transitive deps) do not reach `pkg/calc_vba_bridge`. |
| **B2-8** (C2 Differential Harness) | Silent skips, weak JSONL comparator, Stop Hook >25s timeout | `tools/parity-gate --milestone c2-0`: `ovba-diff` (`0` diffs Rust vs Blood), `c2-rust-baseline` (`120` workbooks `doc-open`, `78+29+5` `xml-dump` [`78` `.xml` + `29` `.rels` (`20` `*.xml.rels` + `9` `_rels/.rels`) + `5` `office_ui/` `.officeUI`/`.exportedUI` files], `4` `doc-model-batch`), `c2-planted-faults (neg)` (`4/4` caught by `verify-doc-fault-detection` + file-level mutation), and `--quick-status --milestone c2-0` `< 25s` (target `< 10s`) with trailing `1,500`-char summary. |

---

## 6. Implementation Guardrails for Chunk C2-0 Workers

1. **Zero edits to `$DNACALC_ROOT` or `/opt/cargo`:** Keep Cargo target dir strictly at `target/rust-bridges/` (bridge) and `target/rust-oracle/` (`parity-driver-rust`).
2. **Exact `.git` suffix & full `parity-driver-rust` deps:** BOTH `tools/bridges/calcvba-bridge/Cargo.toml` AND `tools/parity-driver-rust/Cargo.toml` MUST pin `calcvba-ovba = { git = "https://github.com/DnaCalc/CalcVBA.git", rev = "7b168006edfd7f666313d02928dfe567da9fc30f" }` (so Cargo hits the local `/opt/cargo` cache offline and `src/c2_ovba.rs` can import `calcvba_ovba` directly despite `calc-doc`'s `pub(crate)` re-exports), and `tools/parity-driver-rust/Cargo.toml` MUST also add `calc-xml = { path = "../../../DnaCalc/crates/calc-xml" }`.
3. **Never symlink `libcalcvba_bridge.a`:** Always stage via atomic copy (`cp` to temp file in `pkg/calc_vba_bridge/vendor/lib/` + `os.replace`, only when SHA-256 differs) and add `pkg/calc_vba_bridge/vendor/lib/` to `.gitignore`.
4. **Zero `unsafe` keyword AND zero `std.Unsafe` in `.blood`; zero `ffi` in `pkg/calc_ovba_api`:** `pkg/calc_vba_bridge` copies Rust-allocated output/error buffers strictly via `CalcvbaRaw.buf_copy` (`bc_ovba_buf_copy`) into safe Blood `mut dst: [u8]` slices (no `std.Unsafe` anywhere in Campaign 2); `pkg/calc_ovba_api` must have `caps: []`, `test_caps: []`, `deps: []`, and zero `ffi` block.
5. **Preserve Campaign 1 `tools/parity_driver` & `tools/parity-gate` behavior:** Do not break any existing `--milestone chunk0..chunk5` or `--self-test` checks; keep `ensure_calcvba_bridge()` running before any Blood compile/test step once `pkg/calc_vba_bridge` is added to `workspace.blood`.
6. **Check `RUSTFLAGS` on staticlib builds:** Do not fail if `mold` flags are passed or skipped on `staticlib` (Rust archives don't invoke a linker; unset `-C link-arg=-fuse-ld=mold` for `calcvba-bridge` if `rustc` emits any warning, while keeping `RUSTC_WRAPPER=sccache`).

---

## 7. Pure-Blood `DnaCalc/BloodBasic` `pkg/vba_ovba` Swap Addendum (`2027-01-02`)

Sections 1–6 above preserve the historical Chunk C2-0 C-ABI bridge audit. On `2027-01-02`, the temporary Rust `calcvba-ovba` bridge (`tools/bridges/calcvba-bridge/`, `libcalcvba_bridge.a`, `raw_ffi.blood`, `wire.blood`) was completely retired and replaced in-place by a 100% pure-Blood adapter inside `pkg/calc_vba_bridge/live.blood` backed by pinned `DnaCalc/BloodBasic` `pkg/vba_ovba` (`rev: "430d04ec23ff8ab17f77b4fa347167ad4b6ff247"`, locked via `package.lock` with BLAKE3 hash):

- **Zero Ripple Confirmed:** `pkg/calc_ovba_api` (`0` edits) and `pkg/calc_doc` (`0` edits) remained untouched — proving the original Bucket 2 (`B2-1`/`B2-7`) service isolation design paid off cleanly.
- **Zero FFI & `wasm32`-Clean:** `pkg/calc_vba_bridge/package.blood` has `caps: []` and no `ffi:` block; `tools/parity_driver/package.blood` dropped `allow_ffi: true` on `calc_vba_bridge`; `pub layer Live: calc_ovba_api.OvbaBridge` has no `needs` clause and executes natively, in `--engine vm`, and on `--target wasm32-wasip1`.
- **Preserved Bucket 1 Invariants:**
  - All 8 `OvbaBridge` methods map 1-to-1 to `vba_ovba.*`, including `WriteError.Directory { error }` → `OvbaWriteError.Codec { detail: vba_ovba.dir_error_display(error) }` (**B1-1** / **B3-2**), exact 8 `DecompressError.Invalid { what }` labels (**B1-2**), `dc-pun36` lazy open & per-path isolation in `cfb_read_streams` (**B1-4**), and `extract_storage` metadata + aliased-chain cap (**B1-7**).
  - `convert_cfb_nodes` in `live.blood` enforces `MAX_CFB_WRITE_DEPTH = 128u64` (returning `.None` when `depth > 128u64`), preserving `bridge_tests.blood`'s depth-130 refusal test and guarding `wasm32`'s 1 MiB shadow stack (**B1-8** / **B1-10**).

