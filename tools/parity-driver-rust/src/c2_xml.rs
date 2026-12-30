//! Campaign 2 `xml-dump` oracle subcommand over `calc_xml::{XmlReader, XmlPart, RibbonDocument}`.
//!
//! Runs over ALL `.xml` (78), `.rels` (29), and `office_ui/*.{officeUI,exportedUI}` (5) fixture
//! files in `$DNACALC_ROOT/crates/calc-doc/tests/fixtures/`, plus synthetic hostile DTD/entity/
//! limit and RibbonX probes, emitting canonical deterministic JSONL.

use crate::c2_common::{DocCheckRow, Sha256, collect_files_sorted, sha256_hex, write_jsonl_rows};
use crate::wire::write_summary_json;
use calc_xml::{RibbonDocument, RibbonElement, XmlError, XmlEvent, XmlPart};
use serde_json::json;
use std::path::Path;

fn xml_error_tag(err: &XmlError) -> &'static str {
    match err {
        XmlError::DocumentTypeDeclaration => "err:DocumentTypeDeclaration",
        XmlError::UndefinedEntity { .. } => "err:UndefinedEntity",
        XmlError::DepthLimit { .. } => "err:DepthLimit",
        XmlError::AttributeLimit { .. } => "err:AttributeLimit",
        XmlError::UnboundPrefix { .. } => "err:UnboundPrefix",
        XmlError::UnsupportedEncoding { .. } => "err:UnsupportedEncoding",
        XmlError::Malformed { .. } => "err:Malformed",
    }
}

fn hash_xml_part(id: &str, name: &str, bytes: Vec<u8>) -> DocCheckRow {
    let part = XmlPart::from_bytes(name, bytes);
    let mut reader = part.reader();
    let mut hasher = Sha256::new();
    let mut count = 0u64;
    loop {
        match reader.next_event() {
            Ok(Some(XmlEvent::Start(el))) => {
                count += 1;
                hasher.update(b"S");
                hasher.update_str(el.name.namespace.as_deref().unwrap_or(""));
                hasher.update_str(&el.name.local);
                hasher.update_u64_le(el.attributes.len() as u64);
                for attr in &el.attributes {
                    hasher.update_str(attr.name.namespace.as_deref().unwrap_or(""));
                    hasher.update_str(&attr.name.local);
                    hasher.update_str(&attr.value);
                }
            }
            Ok(Some(XmlEvent::End(name))) => {
                count += 1;
                hasher.update(b"E");
                hasher.update_str(name.namespace.as_deref().unwrap_or(""));
                hasher.update_str(&name.local);
            }
            Ok(Some(XmlEvent::Text(text))) => {
                count += 1;
                hasher.update(b"T");
                hasher.update_str(&text);
            }
            Ok(None) => {
                return DocCheckRow {
                    id: id.to_owned(),
                    status: "ok".to_owned(),
                    sha256: hasher.finish_hex(),
                    count,
                    detail: String::new(),
                };
            }
            Err(err) => {
                let tag = xml_error_tag(&err);
                return DocCheckRow {
                    id: id.to_owned(),
                    status: tag.to_owned(),
                    sha256: sha256_hex(tag.as_bytes()),
                    count,
                    detail: tag.to_owned(),
                };
            }
        }
    }
}

fn hash_ribbon_elem(elem: &RibbonElement, hasher: &mut Sha256, count: &mut u64) {
    *count += 1;
    hasher.update(b"R");
    hasher.update_str(&format!("{:?}", elem.kind));
    hasher.update_str(elem.id().unwrap_or(""));
    hasher.update_str(elem.attribute("label").unwrap_or(""));
    hasher.update_str(elem.attribute("onAction").unwrap_or(""));
    hasher.update_u64_le(elem.children.len() as u64);
    for child in &elem.children {
        hash_ribbon_elem(child, hasher, count);
    }
}

fn hash_ribbon_part(id: &str, name: &str, bytes: Vec<u8>) -> DocCheckRow {
    let part = XmlPart::from_bytes(name, bytes);
    match RibbonDocument::parse(&part) {
        Ok(doc) => {
            let mut hasher = Sha256::new();
            let mut count = 0u64;
            hash_ribbon_elem(&doc.root, &mut hasher, &mut count);
            DocCheckRow {
                id: id.to_owned(),
                status: "ok".to_owned(),
                sha256: hasher.finish_hex(),
                count,
                detail: String::new(),
            }
        }
        Err(msg) => DocCheckRow {
            id: id.to_owned(),
            status: "err:Ribbon".to_owned(),
            sha256: sha256_hex(msg.as_bytes()),
            count: 0,
            detail: msg,
        },
    }
}

pub fn run(
    dnacalc_root: &Path,
    out: Option<&Path>,
    summary_json: Option<&Path>,
) -> Result<bool, String> {
    let fixtures_dir = dnacalc_root.join("crates/calc-doc/tests/fixtures");
    if !fixtures_dir.is_dir() {
        return Err(format!(
            "missing calc-doc fixtures dir: {}",
            fixtures_dir.display()
        ));
    }

    let all_files = collect_files_sorted(&fixtures_dir)?;
    let mut rows: Vec<DocCheckRow> = Vec::new();
    let mut xml_count = 0u64;
    let mut rels_count = 0u64;
    let mut ui_count = 0u64;
    let mut ok_count = 0u64;

    for (rel, path) in all_files {
        let lower = rel.to_ascii_lowercase();
        let is_xml = lower.ends_with(".xml");
        let is_rels = lower.ends_with(".rels");
        let is_ui = rel.starts_with("office_ui/")
            && (lower.ends_with(".officeui") || lower.ends_with(".exportedui"));
        if !(is_xml || is_rels || is_ui) {
            continue;
        }
        if is_xml {
            xml_count += 1;
        } else if is_rels {
            rels_count += 1;
        } else if is_ui {
            ui_count += 1;
        }

        let bytes = std::fs::read(&path)
            .map_err(|e| format!("read {}: {e}", path.display()))?;
        let row = hash_xml_part(&format!("xml:{rel}"), &rel, bytes);
        if row.status == "ok" {
            ok_count += 1;
        }
        rows.push(row);
    }

    // Synthetic hostile DTD / entity / depth / attribute limit / RibbonX probes
    rows.push(hash_xml_part(
        "xml:probe:dtd_internal",
        "probe_dtd.xml",
        b"<!DOCTYPE a [<!ENTITY x \"y\">]><a>&x;</a>".to_vec(),
    ));
    rows.push(hash_xml_part(
        "xml:probe:dtd_unterminated",
        "probe_dtd_unterm.xml",
        b"<!DOCTYPE a><a/>".to_vec(),
    ));
    rows.push(hash_xml_part(
        "xml:probe:undef_entity",
        "probe_entity.xml",
        b"<a>&unknownEntity;</a>".to_vec(),
    ));
    {
        let mut deep = String::new();
        for _ in 0..257 {
            deep.push_str("<a>");
        }
        for _ in 0..257 {
            deep.push_str("</a>");
        }
        rows.push(hash_xml_part(
            "xml:probe:depth_limit",
            "probe_depth.xml",
            deep.into_bytes(),
        ));
    }
    {
        let mut many_attrs = String::from("<a");
        for i in 0..129 {
            many_attrs.push_str(&format!(" k{i}=\"v\""));
        }
        many_attrs.push_str("/>");
        rows.push(hash_xml_part(
            "xml:probe:attr_limit",
            "probe_attrs.xml",
            many_attrs.into_bytes(),
        ));
    }
    rows.push(hash_ribbon_part(
        "xml:probe:ribbon_2009",
        "customUI14.xml",
        br#"<customUI xmlns="http://schemas.microsoft.com/office/2009/07/customui" onLoad="OnLoad"><ribbon><tabs><tab id="t1" label="Tools"><group id="g1" label="Run"><button id="b1" label="Go" onAction="DoGo"/></group></tab></tabs></ribbon></customUI>"#.to_vec(),
    ));

    write_jsonl_rows(out, &rows)?;
    write_summary_json(
        summary_json,
        &json!({
            "suite": "xml-dump",
            "total": rows.len(),
            "xml_files": xml_count,
            "rels_files": rels_count,
            "office_ui_files": ui_count,
            "fixture_ok": ok_count,
            "probes": 6,
            "ok": true,
        }),
    )?;
    Ok(true)
}
