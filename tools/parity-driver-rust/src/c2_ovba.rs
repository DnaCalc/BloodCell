//! Campaign 2 C2-0 differential oracle for `calcvba-ovba`:
//! exercises `write_project`, `compress`/`decompress`, `cfb_write`, `Compound`, hostile-CFB probes,
//! and live read-only `$DNACALC_ROOT` fixtures, emitting canonical JSONL identical to BloodCell's
//! `tools/parity_driver/ovba_check.blood`.

use crate::c2_common::{DocCheckRow, sha256_hex, write_jsonl_rows};
use crate::wire::write_summary_json;
use calcvba_ovba::cfb::{Compound, EntryKind, SIGNATURE};
use calcvba_ovba::cfb_write::{self, Node};
use calcvba_ovba::compress::{DecompressError, compress, decompress};
use calcvba_ovba::{SourceModule, SourceModuleKind, WriteError, write_project};
use serde_json::json;
use std::path::Path;

const CFB_END: u32 = 0xFFFF_FFFE;
const CFB_FREE: u32 = 0xFFFF_FFFF;
const CFB_FAT_MARK: u32 = 0xFFFF_FFFD;

fn canonical_entries_digest(compound: &Compound<'_>) -> (u64, String) {
    let entries = compound.entries();
    let mut text = String::new();
    for e in entries {
        let kind = match e.kind {
            EntryKind::Storage => "Storage",
            EntryKind::Stream => "Stream",
            EntryKind::Root => "Root",
            _ => "Other",
        };
        text.push_str(&format!("{kind}:{}:{}:{}\n", e.start, e.size, e.path));
    }
    (entries.len() as u64, sha256_hex(text.as_bytes()))
}

fn make_row(id: &str, status: &str, sha256: String, count: u64, detail: &str) -> DocCheckRow {
    DocCheckRow {
        id: id.to_owned(),
        status: status.to_owned(),
        sha256,
        count,
        detail: detail.to_owned(),
    }
}

fn write_project_row(id: &str, modules: &[SourceModule<'_>]) -> DocCheckRow {
    match write_project(modules) {
        Ok(bytes) => make_row(id, "ok", sha256_hex(&bytes), bytes.len() as u64, ""),
        Err(WriteError::ModuleName(name)) => make_row(
            id,
            "err:ModuleName",
            sha256_hex(name.as_bytes()),
            0,
            &name,
        ),
        Err(WriteError::Source(name)) => {
            make_row(id, "err:Source", sha256_hex(name.as_bytes()), 0, &name)
        }
        Err(WriteError::Limit(what)) => {
            make_row(id, "err:Limit", sha256_hex(what.as_bytes()), 0, what)
        }
        Err(other) => {
            let msg = other.to_string();
            make_row(id, "err:Codec", sha256_hex(msg.as_bytes()), 0, &msg)
        }
    }
}

fn make_pattern_bytes(len: usize) -> Vec<u8> {
    const PAT: &[u8; 8] = b"ABCD0123";
    (0..len).map(|i| PAT[i % 8]).collect()
}

fn make_lcg_bytes(len: usize) -> Vec<u8> {
    let mut state: u32 = 0x1234_5678;
    let mut out = Vec::with_capacity(len);
    for _ in 0..len {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        out.push((state >> 24) as u8);
    }
    out
}

fn put_u16_le(buf: &mut [u8], at: usize, v: u16) {
    buf[at..at + 2].copy_from_slice(&v.to_le_bytes());
}

fn put_u32_le(buf: &mut [u8], at: usize, v: u32) {
    buf[at..at + 4].copy_from_slice(&v.to_le_bytes());
}

fn make_v3_header(total_len: usize) -> Vec<u8> {
    let mut data = vec![0u8; total_len];
    data[..8].copy_from_slice(&SIGNATURE);
    put_u16_le(&mut data, 0x1A, 3);
    put_u16_le(&mut data, 0x1C, 0xFFFE);
    put_u16_le(&mut data, 0x1E, 9);
    put_u16_le(&mut data, 0x20, 6);
    put_u32_le(&mut data, 0x38, 4096);
    put_u32_le(&mut data, 0x3C, CFB_END);
    put_u32_le(&mut data, 0x44, CFB_END);
    for k in 0..109 {
        put_u32_le(&mut data, 0x4C + 4 * k, CFB_FREE);
    }
    data
}

fn patch_srp0_start_sector(cfb: &mut [u8], new_start: u32) -> Result<(), String> {
    let dir_sector = u32::from_le_bytes(cfb[0x30..0x34].try_into().unwrap()) as usize;
    let dir_off = (dir_sector + 1) * 512;
    let mut idx = 0usize;
    while dir_off + (idx + 1) * 128 <= cfb.len() {
        let base = dir_off + idx * 128;
        let name_len = u16::from_le_bytes(cfb[base + 0x40..base + 0x42].try_into().unwrap()) as usize;
        if name_len >= 2 && name_len <= 64 {
            let units: Vec<u16> = cfb[base..base + name_len - 2]
                .chunks_exact(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .collect();
            if String::from_utf16_lossy(&units) == "__SRP_0" {
                put_u32_le(cfb, base + 0x74, new_start);
                return Ok(());
            }
        }
        idx += 1;
    }
    Err("could not locate __SRP_0 directory entry to corrupt".to_owned())
}

pub fn run(
    dnacalc_root: &Path,
    out: Option<&Path>,
    summary_json: Option<&Path>,
) -> Result<bool, String> {
    let mut rows: Vec<DocCheckRow> = Vec::new();

    // ------------------------------------------------------------------------
    // A. write_project (8 rows)
    // ------------------------------------------------------------------------
    rows.push(write_project_row("ovba:write_project:empty", &[]));

    let multi_mods = [
        SourceModule {
            name: "ModMain",
            kind: SourceModuleKind::Standard,
            source: "Public Function DoubleIt(x As Double) As Double\n    DoubleIt = x * 2\nEnd Function\n",
        },
        SourceModule {
            name: "Widget",
            kind: SourceModuleKind::Class,
            source: "Option Explicit\nPublic Label As String\n' Euro: \u{20AC}\nAttribute Value.VB_UserMemId = 0\n",
        },
        SourceModule {
            name: "ThisWorkbook",
            kind: SourceModuleKind::Workbook,
            source: "Private Sub Workbook_Open()\nEnd Sub\n",
        },
        SourceModule {
            name: "Sheet1",
            kind: SourceModuleKind::Worksheet,
            source: "Private Sub Worksheet_Change(ByVal Target As Range)\nEnd Sub\n",
        },
    ];
    rows.push(write_project_row("ovba:write_project:multi_kind", &multi_mods));

    rows.push(write_project_row(
        "ovba:write_project:err_dup_name",
        &[
            SourceModule {
                name: "Module1",
                kind: SourceModuleKind::Standard,
                source: "Sub A()\nEnd Sub\n",
            },
            SourceModule {
                name: "module1",
                kind: SourceModuleKind::Standard,
                source: "Sub B()\nEnd Sub\n",
            },
        ],
    ));
    rows.push(write_project_row(
        "ovba:write_project:err_reserved_dir",
        &[SourceModule {
            name: "dir",
            kind: SourceModuleKind::Standard,
            source: "Sub A()\nEnd Sub\n",
        }],
    ));
    rows.push(write_project_row(
        "ovba:write_project:err_source_nul",
        &[SourceModule {
            name: "ModNul",
            kind: SourceModuleKind::Standard,
            source: "Sub A()\0End Sub\n",
        }],
    ));
    rows.push(write_project_row(
        "ovba:write_project:err_source_unicode",
        &[SourceModule {
            name: "ModUni",
            kind: SourceModuleKind::Standard,
            source: "Sub A()\n' \u{96EA}\nEnd Sub\n",
        }],
    ));
    rows.push(write_project_row(
        "ovba:write_project:err_source_attr",
        &[SourceModule {
            name: "ModAttr",
            kind: SourceModuleKind::Standard,
            source: "  Attribute VB_Name = \"Evil\"\n",
        }],
    ));

    let many_names: Vec<String> = (0..1025).map(|i| format!("M{i}")).collect();
    let many_mods: Vec<SourceModule<'_>> = many_names
        .iter()
        .map(|name| SourceModule {
            name: name.as_str(),
            kind: SourceModuleKind::Standard,
            source: "Sub X()\nEnd Sub\n",
        })
        .collect();
    rows.push(write_project_row(
        "ovba:write_project:err_limit_modules",
        &many_mods,
    ));

    // ------------------------------------------------------------------------
    // B. compress / decompress edge lengths + incompressible final chunk + errors (14 rows)
    // ------------------------------------------------------------------------
    for &len in &[0usize, 1, 7, 3641, 3642, 4095, 4096, 4097, 8192] {
        let raw = make_pattern_bytes(len);
        let packed = compress(&raw);
        let id = format!("ovba:compress_rt:{len}");
        match decompress(&packed, len) {
            Ok(roundtrip) if roundtrip == raw => {
                rows.push(make_row(
                    &id,
                    "ok",
                    sha256_hex(&packed),
                    packed.len() as u64,
                    &format!("in={len}"),
                ));
            }
            Ok(_) => {
                rows.push(make_row(
                    &id,
                    "err:Mismatch",
                    sha256_hex(&packed),
                    0,
                    "roundtrip_mismatch",
                ));
            }
            Err(DecompressError::Limit) => {
                rows.push(make_row(&id, "err:Limit", sha256_hex(b"Limit"), 0, "Limit"));
            }
            Err(DecompressError::Invalid(what)) => {
                rows.push(make_row(
                    &id,
                    "err:Invalid",
                    sha256_hex(what.as_bytes()),
                    0,
                    what,
                ));
            }
            Err(other) => {
                let s = other.to_string();
                rows.push(make_row(&id, "err:Other", sha256_hex(s.as_bytes()), 0, &s));
            }
        }
    }

    // Incompressible short final chunk (3900 random bytes -> raw 4096 chunk -> Limit on decompress)
    {
        let raw = make_lcg_bytes(3900);
        let packed = compress(&raw);
        let status = match decompress(&packed, 3900) {
            Err(DecompressError::Limit) => "err:Limit",
            Ok(_) => "ok_unexpected",
            Err(_) => "err:Other",
        };
        rows.push(make_row(
            "ovba:compress_incomp:3900",
            status,
            sha256_hex(&packed),
            packed.len() as u64,
            "incomp_final_chunk",
        ));
    }

    // Decompress error probes
    for (id, bytes, limit) in [
        ("ovba:decompress:err_sig", &[0x00u8][..], 64usize),
        ("ovba:decompress:err_hdr", &[0x01u8, 0x00][..], 64usize),
        ("ovba:decompress:err_chunk_sig", &[0x01u8, 0x00, 0x00][..], 64usize),
    ] {
        match decompress(bytes, limit) {
            Err(DecompressError::Invalid(what)) => {
                rows.push(make_row(
                    id,
                    "err:Invalid",
                    sha256_hex(what.as_bytes()),
                    0,
                    what,
                ));
            }
            Err(DecompressError::Limit) => {
                rows.push(make_row(id, "err:Limit", sha256_hex(b"Limit"), 0, "Limit"));
            }
            Ok(out_b) => {
                rows.push(make_row(id, "ok", sha256_hex(&out_b), out_b.len() as u64, ""));
            }
            Err(other) => {
                let s = other.to_string();
                rows.push(make_row(id, "err:Other", sha256_hex(s.as_bytes()), 0, &s));
            }
        }
    }
    {
        let packed = compress(b"hello world hello world");
        match decompress(&packed, 5) {
            Err(DecompressError::Limit) => {
                rows.push(make_row(
                    "ovba:decompress:err_limit",
                    "err:Limit",
                    sha256_hex(b"Limit"),
                    0,
                    "Limit",
                ));
            }
            other => {
                let s = format!("{other:?}");
                rows.push(make_row(
                    "ovba:decompress:err_limit",
                    "err:Unexpected",
                    sha256_hex(s.as_bytes()),
                    0,
                    &s,
                ));
            }
        }
    }

    // ------------------------------------------------------------------------
    // C. cfb_write -> entries -> read -> extract_storage (7 rows)
    // ------------------------------------------------------------------------
    let summary_bytes: Vec<u8> = (0..64).map(|i| i as u8).collect();
    let regular_bytes: Vec<u8> = (0..5000).map(|i| ((i * 31 + 7) & 0xFF) as u8).collect();
    let mini_bytes: Vec<u8> = (0..123).map(|i| ((i * 13 + 3) & 0xFF) as u8).collect();

    let nested_cfb = cfb_write::write(vec![
        (
            "\u{0005}SummaryInformation".to_owned(),
            Node::Stream(summary_bytes.clone()),
        ),
        (
            "\u{0006}DataSpaces".to_owned(),
            Node::Storage(vec![
                (
                    "Version".to_owned(),
                    Node::Stream(b"MS.DataSpace.Version\x01".to_vec()),
                ),
                (
                    "TransformInfo".to_owned(),
                    Node::Storage(vec![(
                        "StrongEncryptionTransform".to_owned(),
                        Node::Storage(vec![(
                            "\u{0006}Primary".to_owned(),
                            Node::Stream(b"PRIMARY-PAYLOAD-0123456789".to_vec()),
                        )]),
                    )]),
                ),
            ]),
        ),
        ("RegularStream".to_owned(), Node::Stream(regular_bytes)),
        ("MiniStream".to_owned(), Node::Stream(mini_bytes)),
        ("EmptyStream".to_owned(), Node::Stream(Vec::new())),
    ])
    .ok_or_else(|| "cfb_write returned None for valid nested tree".to_owned())?;

    rows.push(make_row(
        "ovba:cfb_write:nested",
        "ok",
        sha256_hex(&nested_cfb),
        nested_cfb.len() as u64,
        "",
    ));

    let compound = Compound::open(&nested_cfb)
        .map_err(|e| format!("Compound::open nested_cfb failed: {}", e.0))?;
    let (cnt, digest) = canonical_entries_digest(&compound);
    rows.push(make_row("ovba:cfb_entries:nested", "ok", digest, cnt, ""));

    let read_sum = compound
        .read("\u{0005}SummaryInformation")
        .map_err(|e| e.0)?
        .ok_or_else(|| "missing SummaryInformation".to_owned())?;
    rows.push(make_row(
        "ovba:cfb_read:summary",
        "ok",
        sha256_hex(&read_sum),
        read_sum.len() as u64,
        "",
    ));

    let read_reg = compound
        .read("REGULARSTREAM")
        .map_err(|e| e.0)?
        .ok_or_else(|| "missing REGULARSTREAM".to_owned())?;
    rows.push(make_row(
        "ovba:cfb_read:regular",
        "ok",
        sha256_hex(&read_reg),
        read_reg.len() as u64,
        "",
    ));

    let read_missing = compound.read("NoSuchStream").map_err(|e| e.0)?;
    if read_missing.is_none() {
        rows.push(make_row(
            "ovba:cfb_read:missing",
            "ok",
            sha256_hex(b"missing"),
            0,
            "missing",
        ));
    } else {
        rows.push(make_row(
            "ovba:cfb_read:missing",
            "err:UnexpectedSome",
            sha256_hex(b"unexpected"),
            0,
            "unexpected",
        ));
    }

    let extracted = compound
        .extract_storage("\u{0006}DataSpaces")
        .map_err(|e| e.0)?
        .ok_or_else(|| "extract_storage DataSpaces returned None".to_owned())?;
    rows.push(make_row(
        "ovba:cfb_extract:dataspaces",
        "ok",
        sha256_hex(&extracted),
        extracted.len() as u64,
        "",
    ));

    let invalid_dup = cfb_write::write(vec![
        ("Dup".to_owned(), Node::Stream(Vec::new())),
        ("dup".to_owned(), Node::Stream(Vec::new())),
    ]);
    if invalid_dup.is_none() {
        rows.push(make_row(
            "ovba:cfb_write:invalid_name",
            "err:None",
            sha256_hex(b"none"),
            0,
            "invalid_or_duplicate",
        ));
    } else {
        rows.push(make_row(
            "ovba:cfb_write:invalid_name",
            "ok_unexpected",
            sha256_hex(b"unexpected"),
            0,
            "unexpected",
        ));
    }

    // ------------------------------------------------------------------------
    // D. Hostile-CFB probes (6 rows)
    // ------------------------------------------------------------------------
    // 1. Truncated header
    {
        let mut trunc = vec![0u8; 100];
        trunc[..8].copy_from_slice(&SIGNATURE);
        match Compound::open(&trunc) {
            Err(e) => rows.push(make_row(
                "ovba:hostile:truncated_header",
                "err:CfbError",
                sha256_hex(e.0.as_bytes()),
                0,
                &e.0,
            )),
            Ok(_) => rows.push(make_row(
                "ovba:hostile:truncated_header",
                "ok_unexpected",
                sha256_hex(b"unexpected"),
                0,
                "",
            )),
        }
    }
    // 2. DIFAT loop
    {
        let mut data = make_v3_header(2048);
        put_u32_le(&mut data, 0x2C, 2); // fat_count = 2
        put_u32_le(&mut data, 0x44, 0); // difat_start = 0
        put_u32_le(&mut data, 0x48, 1); // difat_count = 1
        // Sector 0 at byte 512..1024: next DIFAT pointer at last u32 = 0 (self-loop)
        put_u32_le(&mut data, 512 + 508, 0);
        match Compound::open(&data) {
            Err(e) => rows.push(make_row(
                "ovba:hostile:difat_loop",
                "err:CfbError",
                sha256_hex(e.0.as_bytes()),
                0,
                &e.0,
            )),
            Ok(_) => rows.push(make_row(
                "ovba:hostile:difat_loop",
                "ok_unexpected",
                sha256_hex(b"unexpected"),
                0,
                "",
            )),
        }
    }
    // 3. FAT loop on directory chain
    {
        let mut data = make_v3_header(2048);
        put_u32_le(&mut data, 0x2C, 1); // fat_count = 1
        put_u32_le(&mut data, 0x30, 1); // dir_start = 1
        put_u32_le(&mut data, 0x4C, 0); // difat[0] = sector 0
        // Sector 0 (FAT): [FAT_MARK, 1 (self-loop), END]
        put_u32_le(&mut data, 512, CFB_FAT_MARK);
        put_u32_le(&mut data, 516, 1);
        put_u32_le(&mut data, 520, CFB_END);
        match Compound::open(&data) {
            Err(e) => rows.push(make_row(
                "ovba:hostile:fat_loop",
                "err:CfbError",
                sha256_hex(e.0.as_bytes()),
                0,
                &e.0,
            )),
            Ok(_) => rows.push(make_row(
                "ovba:hostile:fat_loop",
                "ok_unexpected",
                sha256_hex(b"unexpected"),
                0,
                "",
            )),
        }
    }
    // 4. dc-pun36: corrupted __SRP_0 mini-sector start (1078) leaves entries + intact Module1 healthy
    {
        let mut pun36 = cfb_write::write(vec![(
            "VBA".to_owned(),
            Node::Storage(vec![
                ("Module1".to_owned(), Node::Stream(b"ok-module-1".to_vec())),
                (
                    "__SRP_0".to_owned(),
                    Node::Stream(b"corrupt-me-12345".to_vec()),
                ),
            ]),
        )])
        .ok_or_else(|| "cfb_write failed for dc-pun36 setup".to_owned())?;
        patch_srp0_start_sector(&mut pun36, 1078)?;

        let c = Compound::open(&pun36)
            .map_err(|e| format!("dc-pun36 open unexpectedly failed: {}", e.0))?;
        let (cnt, digest) = canonical_entries_digest(&c);
        rows.push(make_row("ovba:hostile:dc_pun36_entries", "ok", digest, cnt, ""));

        let m1 = c
            .read("VBA/Module1")
            .map_err(|e| e.0)?
            .ok_or_else(|| "dc-pun36 missing VBA/Module1".to_owned())?;
        rows.push(make_row(
            "ovba:hostile:dc_pun36_intact",
            "ok",
            sha256_hex(&m1),
            m1.len() as u64,
            "",
        ));

        match c.read("VBA/__SRP_0") {
            Err(e) => rows.push(make_row(
                "ovba:hostile:dc_pun36_corrupt",
                "err:CfbError",
                sha256_hex(e.0.as_bytes()),
                0,
                &e.0,
            )),
            Ok(_) => rows.push(make_row(
                "ovba:hostile:dc_pun36_corrupt",
                "ok_unexpected",
                sha256_hex(b"unexpected"),
                0,
                "",
            )),
        }
    }

    // ------------------------------------------------------------------------
    // E. Live read-only fixtures from $DNACALC_ROOT (6 rows)
    // ------------------------------------------------------------------------
    let fixtures_dir = dnacalc_root.join("crates/calc-doc/tests/fixtures");

    let agile_path = fixtures_dir.join("encrypted/agile.xlsx");
    let agile_bytes = std::fs::read(&agile_path)
        .map_err(|e| format!("read {}: {e}", agile_path.display()))?;
    let agile_c = Compound::open(&agile_bytes)
        .map_err(|e| format!("open agile.xlsx CFB: {}", e.0))?;
    let (a_cnt, a_dig) = canonical_entries_digest(&agile_c);
    rows.push(make_row("ovba:fixture:agile_entries", "ok", a_dig, a_cnt, ""));

    let enc_info = agile_c
        .read("EncryptionInfo")
        .map_err(|e| e.0)?
        .ok_or_else(|| "agile.xlsx missing EncryptionInfo".to_owned())?;
    rows.push(make_row(
        "ovba:fixture:agile_enc_info",
        "ok",
        sha256_hex(&enc_info),
        enc_info.len() as u64,
        "",
    ));

    let enc_pkg = agile_c
        .read("EncryptedPackage")
        .map_err(|e| e.0)?
        .ok_or_else(|| "agile.xlsx missing EncryptedPackage".to_owned())?;
    rows.push(make_row(
        "ovba:fixture:agile_enc_pkg",
        "ok",
        sha256_hex(&enc_pkg),
        enc_pkg.len() as u64,
        "",
    ));

    let forms_path = fixtures_dir.join("dc_4j0e/FormsWorkbook.xls");
    let forms_bytes = std::fs::read(&forms_path)
        .map_err(|e| format!("read {}: {e}", forms_path.display()))?;
    let forms_c = Compound::open(&forms_bytes)
        .map_err(|e| format!("open FormsWorkbook.xls CFB: {}", e.0))?;
    let (f_cnt, f_dig) = canonical_entries_digest(&forms_c);
    rows.push(make_row(
        "ovba:fixture:forms_xls_entries",
        "ok",
        f_dig,
        f_cnt,
        "",
    ));

    let wb_stream = forms_c
        .read("Workbook")
        .map_err(|e| e.0)?
        .ok_or_else(|| "FormsWorkbook.xls missing Workbook".to_owned())?;
    rows.push(make_row(
        "ovba:fixture:forms_xls_workbook",
        "ok",
        sha256_hex(&wb_stream),
        wb_stream.len() as u64,
        "",
    ));

    let vba_cur = forms_c
        .extract_storage("_VBA_PROJECT_CUR")
        .map_err(|e| e.0)?
        .ok_or_else(|| "FormsWorkbook.xls missing _VBA_PROJECT_CUR".to_owned())?;
    rows.push(make_row(
        "ovba:fixture:forms_xls_vba_extract",
        "ok",
        sha256_hex(&vba_cur),
        vba_cur.len() as u64,
        "",
    ));

    write_jsonl_rows(out, &rows)?;
    write_summary_json(
        summary_json,
        &json!({
            "suite": "ovba-check",
            "total": rows.len(),
            "ok": true,
        }),
    )?;
    Ok(true)
}
