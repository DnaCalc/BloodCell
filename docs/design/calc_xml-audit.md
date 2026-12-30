# `calc_xml` (`pkg/calc_xml`) — Pre-Code Complication Audit

- **Status:** Implemented (C2-1) — Critic-Approved & Verified (Campaign 2, Chunk C2-1)
- **Synced Rust Baseline (`$DNACALC_ROOT`, strictly read-only):** `DnaCalc/DnaCalc` @ `df26904663ca356d8e2217c9f84227b7cc408e0c` (`master`, pinned for Chunks C2-0..C2-4; never modified)
- **Upstream Rust Crate:** `$DNACALC_ROOT/crates/calc-xml/` (`6` files, `2,348` LOC, `10` unit tests + `10+` hostile/lazy acceptance cases in `crates/calc-doc/tests/acceptance.rs:5434-5635`; sole external dep `quick-xml = "=0.37.5"`)
- **Blood Toolchain:** `v0.0.27` (`#b574eb11`, store vintage `#b6a0044a`; verified against `/home/antigravity/.blood/toolchains/v0.0.27/share/skill/{std.sig,pkg.sig,SKILL.md,references/{language,traps}.md}` and `/home/antigravity/ref-blood/pkg/xml/`)
- **BloodCell Deliverables Scoped by This Audit (Chunk C2-1):**
  1. **`pkg/calc_xml/`:** Pure Blood package (`caps: []`, `test_caps: []`, zero `ffi`, zero `unsafe`, zero `std.Unsafe`, zero workspace deps; sole dep `Dep { name: "xml", source: .Blood, caps: [] }`) implementing the bounded pull XML reader (`xml.blood`), mutable DOM for `CustomXMLPart` (`tree.blood`), RibbonX grammar (`ribbon.blood`), `RefCell`-free `LiveRibbon` (`live_ribbon.blood`), and full unit + hostile/lazy test suite (`xml_tests.blood`).
  2. **`tools/parity_driver/xml_dump.blood` (C2-1 harness wire-up):** Replaces the C2-0 exit-`2` `xml-dump` stub with live `pkg/calc_xml` execution producing canonical JSONL bit-identical to `tools/parity-driver-rust/src/c2_xml.rs` across all `118` rows (`78` `.xml` + `29` `.rels` + `5` `office_ui/*.{officeUI,exportedUI}` + `6` synthetic probes).

---

## 1. Zero-FFI Purity & Dependency Locking

### 1.1 Exact `pkg/calc_xml/package.blood`

```blood
Package {
    name: "calc_xml"
    src: "."
    caps: []
    test_caps: []
    deps: [
        Dep { name: "xml", source: .Blood, caps: [] }
    ]
}
```

Verified purity invariants:
- **`caps: []` and `test_caps: []`:** Zero host I/O, zero network, zero filesystem, zero env, zero clock/random.
- **Zero `ffi`, zero `allow_ffi`, zero `unsafe`, zero `std.Unsafe`:** Upstream `pkg/xml` (`/home/antigravity/ref-blood/pkg/xml/package.blood`) declares `Package { name: "xml", src: ".", caps: [] }` with zero `ffi` and zero external dependencies.
- **Zero workspace dependencies:** Matches `$DNACALC_ROOT/crates/calc-xml/Cargo.toml`, keeping `pkg/calc_xml` at the base of the Campaign 2 DAG (consumed by `pkg/calc_doc` in C2-2..C2-4 and future `calc_com_host`/`calc_host`/`calc_xll_values` in Campaigns 3–5).

### 1.2 Offline `package.lock` Resolution for `source: .Blood` (`pkg/xml`)

Verified read-only against `BloodCell/package.lock` and `/home/antigravity/.cache/blood/v1/pkgs/`:
1. `BloodCell/package.lock` currently locks `verify` at:
   - `url: "https://github.com/anomalyco/blood.git"`
   - `ref: "refs/tags/v0.0.27"`
   - `commit: "635fdfc3b31d20361847ba01d5da6d3fd8193937"`
   - `path: "pkg/verify"`
   - `test_only: true`
2. The local bare git mirror at `/home/antigravity/.cache/blood/v1/pkgs/git/a948e0a4bcb56f2d5d34c30dcbf9486f04fd9b066d1fc6bfe72ab50f6a1551a6.git` **already contains** `refs/tags/v0.0.27` (`635fdfc3b31d20361847ba01d5da6d3fd8193937`) and tree `refs/tags/v0.0.27:pkg/xml` (`README.md`, `entities.blood`, `package.blood`, `scanner.blood`, `scanner/`, `types.blood`, `xml_tests.blood`).
3. Therefore, once `"pkg/calc_xml"` is added to `workspace.blood` in Phase B, running `blood pkg lock --offline` (or `blood pkg lock`) deterministically adds the `LockedDep { name: "xml", ..., ref: "refs/tags/v0.0.27", commit: "635fdfc3b31d20361847ba01d5da6d3fd8193937", path: "pkg/xml", test_only: false }` entry to `package.lock` and unpacks `pkg/xml` into `~/.cache/blood/v1/pkgs/<blake3>/` with **zero network access required**.

---

## 2. Empirical Fixture & Scanner Compatibility Audit (`pkg/xml` vs `quick-xml = "=0.37.5"`)

Before classifying buckets, we audited two critical differences between Blood's `pkg/xml.Scanner` (`ref-blood/pkg/xml/`) and Rust's `quick-xml = "=0.37.5"` (`/opt/cargo/registry/src/.../quick-xml-0.37.5/`):

### 2.1 `pkg/xml` `Fault.InvalidChar` Strictness Audit (All 112 Standalone + 1,416 Zipped XML Parts)

`pkg/xml.Scanner` enforces XML 1.0 §2.2 `Char` (`0x09 | 0x0A | 0x0D | 0x20..=0xD7FF | 0xE000..=0xFFFD | 0x10000..=0x10FFFF`) on raw bytes in text, comments, PIs, declarations, and attribute values (`types.blood:183-188`, `slow.blood:126, 138, 633`), failing `Error.Malformed { at, fault: Fault.InvalidChar }` on raw C0 control bytes (other than `\t`, `\n`, `\r`) and `U+FFFE`/`U+FFFF`. By contrast, `quick-xml = "=0.37.5"` only checks UTF-8 validity and does not reject raw C0 controls in text/comments.

Read-only Python scan across **all `$DNACALC_ROOT/crates/calc-doc/tests/fixtures/`** (`df269046`):

| Corpus Scanned (Read-Only) | Files / Parts | Raw C0 Controls (non-`\t\n\r`) | `U+FFFE`/`U+FFFF` | Non-UTF-8 | Uppercase `&#X` | Non-XML-1.0 Numeric Refs | Multi-Colon Tags |
|---|---:|---:|---:|---:|---:|---:|---:|
| Standalone `xml-dump` fixtures (`78` `.xml` + `29` `.rels` + `5` `office_ui/*.{officeUI,exportedUI}`) | `112` | **`0`** | **`0`** | **`0`** | **`0`** | **`0`** | **`0`** |
| XML/RELS/VML parts inside all `109` OOXML ZIP fixtures (`.xlsx`/`.xlsm`/`.xltx`/`.xltm`/`.xlam`) | `1,416` | **`0`** | **`0`** | **`0`** | **`0`** | **`0`** | **`0`** |

- All `10` `calc-xml` unit tests and all `10+` `acceptance.rs:5434-5635` XML tests were also inspected: **none** expect raw C0 control bytes or `U+FFFE`/`U+FFFF` to be accepted (invalid UTF-8 `\xFF` cases in `xml.rs:1004-1008` expect `XmlError.Malformed`, which `pkg/xml.Scanner` produces via `Fault.InvalidUtf8`).
- Conclusion: **`pkg/xml.Scanner` is 100% compatible with the entire `$DNACALC_ROOT` XML fixture corpus and OOXML spec** (OOXML encodes control characters in text as `_x0001_`, never raw C0 bytes).

### 2.2 QName Colon-Splitting Difference (First Colon vs Last Colon)

Verified directly in source:
- `quick-xml-0.37.5/src/name.rs:133-138, 177-179`: `QName::decompose()` uses `memchr(b':', self.0)` — splitting on the **FIRST** `':'` (`tree.rs:85-87` also uses `name.split_once(':')`).
- `ref-blood/pkg/xml/types.blood:436-445`: `split_name` scans backward from `end`, splitting on the **LAST** `':'`.
- **Actionable invariant:** `pkg/calc_xml` MUST split qualified names (`Token.qualified(buf)` and `Attribute.qualified(buf)`) on the **FIRST** `':'` via its own 5-line helper `split_first_colon(bytes: [u8])`, NOT `Token.prefix`/`Token.local` or `Attribute.prefix`/`Attribute.local`, so even pathological multi-colon names (`a:b:c` or `xmlns:a:b`) decompose identically to Rust `quick-xml` and `tree.rs:86`.

---

## 3. Mandatory Complication Audit — Bucket 1 / Bucket 2 / Bucket 3 Classification (`AGENTS.md` §3)

### 3.1 Bucket 1 — Essential Excel / Security Invariants (MUST Preserve 100% Intact)

| ID | Mechanism | Authoritative Rust Source Citation | Exact Non-Negotiable BloodCell Behavior |
|---|---|---|---|
| **B1-1** | **Complete AND unterminated `<!DOCTYPE` refusal → `XmlError.DocumentTypeDeclaration` (ASCII case-insensitive)** | `xml.rs:476-478, 565, 692`; `acceptance.rs:5437-5490`; `quick-xml-0.37.5/src/reader/{mod.rs:1035,state.rs:147-161}` | Refuse BOTH complete `<!DOCTYPE ...>` AND unterminated/truncated/malformed `<!DOCTYPE ...` anywhere in the part (ASCII case-insensitively, matching `quick-xml` `BangType::new(b'D' | b'd')` + `uncased_starts_with(buf, b"!DOCTYPE")`) before any entity can be observed:<br>1. When `Scanner.next()` returns `TokenKind.Declaration`: match `token.qualified(buf)` against `b"DOCTYPE"` via `std.bytes.eq_ignore_ascii_case`. If matched: if the declaration body after `DOCTYPE` is empty or all XML whitespace (e.g. bare `<!DOCTYPE>`), `fail XmlError.Malformed` (matching `MissingDoctypeName` in `state.rs:148-160`); otherwise `fail XmlError.DocumentTypeDeclaration`. Any other `<!...>` declaration → `fail XmlError.Malformed`.<br>2. When `Scanner.next()` fails (`xml.Error.Truncated`, `TooLarge`, or `Malformed`): save `tok_start = scanner.offset()` BEFORE calling `scanner.next()` (note `scanner.blood:257-341` never advances `pos` on error, so `tok_start` always points to the `<` of the failing token in `rest`). If `rest[tok_start..]` starts with ASCII case-insensitive `"<!DOCTYPE"` (`std.bytes.eq_ignore_ascii_case`) immediately followed by EOF, XML whitespace (`0x09, 0x0A, 0x0D, 0x20`), or `'['` (preventing false hits on `<!DOCTYPEfoo>` while catching every real complete/unterminated lowercase or mixed-case DTD) → `fail XmlError.DocumentTypeDeclaration`! (Catches `acceptance.rs:5486` `<?xml version="1.0"?><!DOCTYPE workbook [<!ENTITY xxe SYSTEM "http://example.invalid/xxe">` even when `slow.blood:644` returns `Error.Truncated { at }` or a nested error inside the DTD.) |
| **B1-2** | **Strict entity & character reference decoding (NEVER `pkg/xml.decode`!)** | `xml.rs:479-481, 606-608, 628-638, 739-741, 766-776`; `tree.rs:80-83`; `acceptance.rs:5492-5506`; `quick-xml-0.37.5/src/escape.rs:260-315, 1823-1846` | **`pkg/xml.decode` / `decode_into` / `Attribute.value` MUST NOT BE CALLED** because `pkg/xml/entities.blood:41-43, 116-118` leaves unknown entities and malformed refs verbatim.<br>Implement strict non-recursive `unescape_strict(raw: str, pos: u64) -> str fails { XmlError }` and zero-alloc `validate_entities_strict(raw: [u8], pos: u64, normalize_cr: bool) fails { XmlError }`:<br>• Fast path: if no `'&'` byte in input, succeed without scanning entities.<br>• At each `'&'`: scan to the next `'&'` or `';'`. If EOF or another `'&'` is hit before `';'` → `XmlError.Malformed { position: pos, detail: "unterminated entity reference" }`.<br>• If payload `pat` starts with `'#'`:<br>  - If `pat[1..]` starts with lowercase `'x'` (uppercase `'X'` is rejected per XML 1.0 `[66]` & `quick-xml`), parse hex digits `[0-9a-fA-F]+` (non-empty, no `'+'`/`'-'`) using checked `u32` multiply-add (`checked_mul(16)` / `checked_add`) with **NO digit-count cap** (so leading zeros like `&#x0000000041;` succeed identically to Rust `u32::from_str_radix` at `escape.rs:1844`, while true `u32` overflow fails `XmlError.Malformed`).<br>  - Else parse decimal digits `[0-9]+` (non-empty, no `'+'`/`'-'`) using checked `u32` multiply-add (`checked_mul(10)` / `checked_add`) with **NO digit-count cap** (so leading zeros like `&#0000000065;` match Rust `u32::from_str_radix`).<br>  - Validate scalar range matching `quick-xml` `escape.rs:1829-1835`: `code != 0 && (code <= 0xD7FF || (code >= 0xE000 && code <= 0x10FFFF))` (rejects `0x0`, UTF-16 surrogates `0xD800..=0xDFFF`, and `> 0x10FFFF` with `XmlError.Malformed`).<br>  - Emit UTF-8 bytes via `std.bytes.encode_utf8_at`.<br>• Else (named entity): expand ONLY the 5 predefined XML entities (`amp` → `&`, `lt` → `<`, `gt` → `>`, `quot` → `"`, `apos` → `'`). Any other name (including empty `&;`) → `XmlError.UndefinedEntity { name }` where in `validate_entities_strict`, when `normalize_cr` is `true` (text tokens during `skip_element()`) and `pat` contains `'\r'`, normalize `\r\n` and lone `\r` → `'\n'` on the error `name` (cold error path only, zero alloc on happy path) so `skip_element()` matches `next_event()` (`xml.rs:769-770`, `dc-pun36`) identically. |
| **B1-3** | **BOM, UTF-16, & `<?xml encoding="...">` validation** | `xml.rs:340, 403-431, 562-564, 676-691, 923-933`; `acceptance.rs:5534-5593`; `quick-xml-0.37.5/src/events/mod.rs:1281-1286` | In `XmlReader.new(bytes, limits)`:<br>1. `origin = if bytes.starts_with([0xEF, 0xBB, 0xBF]) { 3 } else { 0 }`; `rest = bytes[origin..]`.<br>2. Sticky initial `failure`:<br>   • `bytes` starts with `[0xFF, 0xFE]` or `[0xFE, 0xFF]` → `XmlError.UnsupportedEncoding { encoding: "UTF-16" }`.<br>   • Else if `rest` starts with `[0xEF, 0xBB, 0xBF]` → `XmlError.Malformed { position: 3, detail: "a second byte order mark" }`.<br>3. When `Scanner.next()` yields `TokenKind.Pi` with `token.qualified(buf) == b"xml"`:<br>   • Permitted ONLY when `!self.started` (the very first token in `rest` — even leading whitespace or a comment sets `started = true`, matching `xml.rs:676-682`). Otherwise `fail XmlError.Malformed { position, detail: "an XML declaration after the document start" }` (and always refused inside `skip_element()`, `xml.rs:562-564`).<br>   • Match `BytesDecl::encoding()` (`events/mod.rs:1281-1286`, calling `try_get_attribute("encoding")` with `with_checks(false)`): scan pseudo-attributes in `token.content(buf)` supporting `"` and `'` quotes and optional XML whitespace around `=`, inspecting ONLY the **first** `encoding` attribute and failing `XmlError.Malformed` on bad attribute syntax encountered before/at `encoding`. Accept `<?xml?>` and `<?xml encoding="utf-8"?>` without requiring `version` or restricting pseudo-attribute names to `{version, encoding, standalone}`.<br>   • If `encoding` is present and `!std.text.eq_ignore_ascii_case(enc, "utf-8")` → `fail XmlError.UnsupportedEncoding { encoding: enc }`. |
| **B1-4** | **Exact byte `span()` accounting & empty-element `<a/>` expansion** | `xml.rs:345-357, 465-472, 662-665, 818-868` | • Every event span is `(origin + token.start, origin + token.end)` and every error position is `origin + err_offset` (so preserving writers slice original part bytes directly even after a UTF-8 BOM: `xml.rs:864` `(25, 42)`).<br>• **`open_tags` invariant:** `TokenKind.EmptyTag` **NEVER pushes `open_tags`** — ONLY `TokenKind.StartTag` (excluding HTML `<br>`) pushes `open_tags`, and ONLY `TokenKind.EndTag` pops `open_tags`.<br>• `TokenKind.EmptyTag` (`<a/>`) in `advance()`: emits `XmlEvent.Start(el)` with full tag span `(origin + token.start, origin + token.end)`, increments `depth` and pushes namespace scope, does NOT push `open_tags`, and queues `pending_empty_end = .Some(name)`.<br>• Next `next_event()` pops `pending_empty_end`, sets `span = (span.1, span.1)` (zero-length span), pops namespace scope and `depth` (setting `root_closed = true` if `depth == 0`), and returns `XmlEvent.End(name)`.<br>• Calling `skip_element()` immediately after `Start` of `<a/>` consumes `pending_empty_end`, pops scope & `depth` (setting `root_closed = true` if `depth == 0`), sets `span = (span.1, span.1)`, and returns `self.span.1` (matching `quick-xml`'s `expand_empty_elements = true` queue!).<br>• **`TokenKind.EmptyTag` inside `advance_skip()` (e.g. `<r><b/></r>`):** handle inline — check `root_closed` and `depth + 1 > max_depth`, increment `depth` & push namespace scope, validate element name + attributes + strict entities, then immediately pop namespace scope & `depth`; **NEVER** queue `pending_empty_end`, **NEVER** push `open_tags`, and leave `skip_depth` unchanged as the skip loop continues. |
| **B1-5** | **XML 1.0 §2.11 CRLF/CR → LF normalization BEFORE entity unescaping** | `xml.rs:627-639, 760-793`; `dc-5sr` | • In `Text`: normalize raw `\r\n` → `\n` and lone `\r` → `\n` **BEFORE** calling `unescape_strict`, so literal CRLF/CR becomes `\n` while `&#13;` / `&#xD;` survives as `\r`.<br>• In `CData`: refuse if `depth == 0` (`"a CDATA section outside the document element"`), normalize raw `\r\n` and `\r` → `\n` (no entity unescaping), emit `XmlEvent.Text`.<br>• In attribute values: do **NOT** normalize `\r`/`\n`/`\t` (matches `quick-xml` `Attribute::unescape_value`, `attributes.rs:79-91` & `xml.rs:739-742`). |
| **B1-6** | **Limits, single root, structural well-formedness, comments, dup attrs, sticky failure** | `xml.rs:19-33, 417, 522-546, 566-656, 693-807`; `acceptance.rs:5508-5571, 5594-5635` | • `XmlLimits { max_depth: 256, max_attributes: 128 }` (root at depth 1; **`xmlns` and `xmlns:*` count toward `max_attributes`** per `acceptance.rs:5517`).<br>• **Precedence on `xml.Error.TooManyAttributes`:** Check `if self.root_closed` → `XmlError.Malformed { position, detail: "a second document element" }` **FIRST** (`xml.rs:694`), then `if self.depth >= self.limits.max_depth` → `XmlError.DepthLimit { limit: self.limits.max_depth }` (`xml.rs:703`), then `XmlError.AttributeLimit { limit: self.limits.max_attributes }` (`xml.rs:725`).<br>• Single root element (`root_closed` rejects second root; EOF with `!root_closed` fails `"the part has no document element"` at depth 0 or `"the part ends inside an element"` at depth > 0).<br>• Non-whitespace text outside root (`depth == 0`, checked after strict entity unescaping so `&bogus;` outside root fails `UndefinedEntity`, using Unicode `std.text.is_whitespace` matching Rust `str::trim().is_empty()`) fails `"text outside the document element"`.<br>• Exact start/end qualified tag matching via zero-alloc `open_tags: Vec<(u64, u64)>` (byte spans into `rest`, pushed only on `StartTag`, popped only on `EndTag`).<br>• Duplicate qualified attribute rejection (`Options.reject_duplicate_attrs = true`).<br>• `--` inside comment rejection (`pkg/xml` `Fault.InvalidComment` → `XmlError.Malformed`).<br>• **Sticky failure:** Once `self.failure` is `.Some(err)`, every subsequent `next_event()` or `skip_element()` immediately fails with `err.clone()`. |
| **B1-7** | **Legacy drawing `<xml ...>` HTML `<br>` unclosed-tag tolerance** | `xml.rs:373-375, 415, 450-463, 570-572, 697-701, 959-976, 1016-1019` | • Trigger `has_html_breaks(rest)`: `rest` trimmed of leading ASCII whitespace (`0x09, 0x0A, 0x0C, 0x0D, 0x20`) starts with `b"<xml "` AND contains `b"<br>"` anywhere.<br>• When enabled and `TokenKind.StartTag` has `qualified == b"br"`, `token.end - token.start == 4` (literally `<br>`), and `rest[token.end..]` does **NOT** start with `b"</br>"`:<br>  - Do NOT push `open_tags` and do NOT increment `depth`.<br>  - In `advance()`: resolve `name` with current default namespace, queue `break_end = .Some(name.clone())`, emit `Start(XmlElement { name, attributes: [] })`; next `next_event()` yields `End(name)` with zero-length span `(span.1, span.1)`.<br>  - In `advance_skip()`: ignore and `continue` (or if `skip_element()` is called right after `Start(br)`, consume `break_end`, set `span = (span.1, span.1)`, and return `span.1`). |
| **B1-8** | **`skip_element()` full validation parity with `next_event()` (`dc-pun36`)** | `xml.rs:537-659, 978-1046` | Skipping an element MUST validate identically to `next_event()` — sticky failure, `pending_empty_end`/`break_end`, EOF, `<?xml`, `<!DOCTYPE`, second root, HTML `<br>`, nested `TokenKind.EmptyTag` handled inline (check `root_closed` and `depth + 1 > max_depth`, push ns scope, validate name/attrs/entities, pop ns scope & `depth`, never queue `pending_empty_end` or push `open_tags`, leave `skip_depth` unchanged), `DepthLimit`, `AttributeLimit`, duplicate attributes, `--` in comments, UTF-8, namespace declarations & reserved prefixes, `UnboundPrefix` on elements & attributes, strict entity/char-ref validation on attributes & text (normalizing `\r\n`/`\r` → `\n` on `UndefinedEntity.name` for text tokens on the cold error path), CDATA outside root, and exact tag matching — returning `self.span.1` (inclusive of `origin`) without allocating attribute `Vec`s or decoded text `str`s. |
| **B1-9** | **XML Namespaces 1.0 resolution & reserved-prefix rules** | `xml.rs:390-400, 501-518, 580-609, 708-745, 876-918`; `quick-xml-0.37.5/src/name.rs:474-677` | • Prebound at depth 0: `"xml"` → `"http://www.w3.org/XML/1998/namespace"`, `"xmlns"` → `"http://www.w3.org/2000/xmlns/"`.<br>• On `StartTag` / `EmptyTag`, process `xmlns` / `xmlns:*` declarations first (splitting on **FIRST** `':'`):<br>  - `xmlns="..."`: binds default namespace (`""` undeclares default namespace).<br>  - `xmlns:xml="..."`: MUST equal `"http://www.w3.org/XML/1998/namespace"`, else `XmlError.Malformed`.<br>  - `xmlns:xmlns="..."`: ALWAYS `XmlError.Malformed`.<br>  - `xmlns:p="..."` where URI is XML or XMLNS reserved URI: ALWAYS `XmlError.Malformed`.<br>  - `xmlns:p=""`: unbinds `p` so `p:x` fails `XmlError.UnboundPrefix { prefix: "p" }`.<br>• Element QName without prefix uses cached `default_namespace`; with prefix looks up `ns_bindings` in reverse (else `UnboundPrefix`).<br>• **Attributes NEVER inherit default namespace** (`prefix == ""` → `namespace = .None`; prefixed attrs resolve in `ns_bindings`, else `UnboundPrefix`).<br>• End-tag QName is resolved **BEFORE** popping scope at `self.depth`. |
| **B1-10** | **`XmlTree` DOM (`CustomXMLPart`, `dc-3zb90`)** | `tree.rs:1-516` | • `DOCUMENT: u32 = 0`; `XmlNodeKind` numeric codes (`MsoCustomXMLNodeType`): `Element=1, Attribute=2, Text=3, CData=4, ProcessingInstruction=7, Comment=8, Document=9`.<br>• Stable node IDs (never compacted on `take_out`/`load`/`set_text`; rolled back via `truncate(before)` only on parse failure).<br>• **Exact `XmlTree.read_checked` parity with `tree.rs:140-205`:**<br>  1. **UTF-8 BOM strip:** Strip leading `[0xEF, 0xBB, 0xBF]` (`rest = bytes[origin..]`) before pushing to `pkg/xml.Scanner` (`quick_xml::Reader` strips BOM automatically whereas `pkg/xml.Scanner` emits `U+FEFF` as a `Text` token).<br>  2. **Text vs. CDATA unescape & line-ending order (`tree.rs:186, 192`):** In `Text`, unescape FIRST (`unescape_strict`) and THEN replace ONLY `"\r\n"` → `"\n"` (preserving lone `'\r'`, unlike `XmlReader`); drop text when `open` is empty or decoded value is empty (preserving whitespace-only text inside elements). In `CData`, preserve raw bytes verbatim (NO `\r\n` or `\r` replacement).<br>  3. **`<?xml ...?>`, first-colon split, `xmlns` unescaping, and PI format (`tree.rs:86, 161, 195-199, 444`):** Skip `TokenKind.Pi` when `qualified == b"xml"` (`Event::Decl(_) => continue`); preserve non-`xml` PIs (`target`, `body.trim_start()`) and comments; split element/attribute QNames on the **FIRST** `':'` (`split_first_colon`, never `pkg/xml`'s last-colon `prefix`/`local`); unescape **BOTH** `xmlns`/`xmlns:*` declarations and normal attribute values via `unescape_strict`.<br>  4. **Purity in `bind()` (`tree.rs:383`):** Clear prefix via `t.nodes[idx].prefix = ""` (NEVER `str.clear()`, which taints `Pure` tests to `HostEffectful` per `traps.md:234`).<br>• `insert(parent, id, before)`: rejects unknown IDs, already-parented nodes, non-`Element|Document` parent, `Document` child, self/ancestor cycle, total depth `> 256` (`levels(id) + ancestor_elements > 256`), duplicate `(name, namespace)` attribute, second root element or `Text`/`CData` under `DOCUMENT`, missing `before` child.<br>• `bind(id)`: preserves existing matching prefix, binds empty element namespace with `xmlns=""`, reuses ancestor non-shadowed prefix (non-empty for attributes), else auto-declares `""` for elements or smallest free `ns0`, `ns1`, ... for attributes.<br>• `is_xml_name(name)`: first char `std.text.is_alphabetic(c) || c == '_'`; all chars `std.text.is_alphanumeric(c) || c == '_' || c == '-' || c == '.' || c == '\u{b7}'`.<br>• **Exact `tree.rs:416, 444, 449-451` serializer escaping:** text escapes `& < > \r` (`&amp; &lt; &gt; &#13;`); double-quoted attributes additionally escape `" \t \n` (`&quot; &#9; &#10;`) — **NO `&apos;`!** (Do NOT call `pkg/xml.escape_attr`!) CDATA splits `]]>` into `]]]]><![CDATA[>`; PI ALWAYS writes `<?{name} {value}?>` (always including the single space even when `value` is empty, per `tree.rs:444`). |
| **B1-11** | **`RibbonDocument` / `RibbonElement` / `RibbonKind` (Office 2006/2009 RibbonX)** | `ribbon.rs:1-298`; `c2_xml.rs:78-114` | • Exact namespaces `RIBBON_2006` (`.../2006/01/customui`) and `RIBBON_2009` (`.../2009/07/customui`).<br>• All **25** `RibbonKind` variants with an explicit **`pub fn RibbonKind.debug_name(k: RibbonKind) -> str`** returning exact bare PascalCase names (`"CustomUi"`, `"Ribbon"`, `"QuickAccessToolbar"`, `"SharedControls"`, `"DocumentControls"`, `"Tabs"`, `"Tab"`, `"Group"`, `"Button"`, `"ToggleButton"`, `"CheckBox"`, `"Menu"`, `"DynamicMenu"`, `"SplitButton"`, `"ComboBox"`, `"DropDown"`, `"EditBox"`, `"Item"`, `"Separator"`, `"Box"`, `"Backstage"`, `"ContextMenus"`, `"ContextMenu"`, `"ContextualTabs"`, `"TabSet"`) matching Rust `format!("{:?}", elem.kind)` in `c2_xml.rs:81` — **do NOT use `@derive(Show)`** for `xml_dump.blood` because Blood `v0.0.27` derived `Show` emits `"RibbonKind.CustomUi"` (with the type prefix)!<br>• Exact `RibbonKind.parse` (24 tags including `officeMenu`→`Menu`, `menuSeparator`→`Separator`, `layoutContainer`→`Box`), `shown_as` (`gallery`→`DropDown`, `labelControl`→`Button`, `buttonGroup`/`dialogBoxLauncher`→`Box`), and `accepts(parent, child)` matrix (`ribbon.rs:95-126`).<br>• Keeps only namespace-unqualified attributes; skips unaccepted / wrong-namespace child subtrees via `reader.skip_element()`; **`RibbonDocument.parse_part` (`ribbon.rs:236`) reads a trailing `reader.next_event()` after `read_children`, whereas `RibbonElement.parse_menu` (`ribbon.rs:152-165`) does NOT**; exact `id` priority (`id` > `idQ` > `idMso`), `is_saved_toolbar_button`, `is_table_tab_set` (`TabSet` && `idMso == "TabSetTableToolsExcel"`), `parse_menu`, `parse_saved_toolbar`, and exact error strings (`ribbon.rs:157, 161, 229, 233, 294`). |
| **B1-12** | **`LiveRibbon` callback projection & invalidation state machine** | `live_ribbon.rs:1-455` | • `RIBBON_FILLS = "fillsOnOpen"`; all **15** `GETTERS` in exact order (`live_ribbon.rs:58-74`).<br>• `set` overlay runs BEFORE `GETTERS` so invalidated getters override stale user edits while non-getter controls keep user edits.<br>• `getImage`/`loadImage`: `"data:"` prefix → `"image"`, else `"imageMso"`; `getImage` error is ignored without disabling control; other getter errors push `"$id $getter: $error"` and set `enabled="false"`.<br>• **`loadImage` placement (`live_ribbon.rs:206-217`):** runs **outside** `if let Some(id)` (so controls without an `id` still invoke `loadImage`) and **before** `if is_off(element, "visible") { return }`; fetched at most once per image name (cached in `pictures`, `Err` cached as `.None`).<br>• **`items` vs. `content` empty-attr guard (`live_ribbon.rs:243, 266`):** `items` checks `getItemCount` with `.is_none()` (so `getItemCount=""` does NOT short-circuit and yields `Err("getItemCount must return an integer from 0 to 1000")`), whereas `content` checks `getContent` with `is_none_or(is_empty)` (so `getContent=""` returns `Ok(())`).<br>• `getItemCount` capped at `0..=1000`; `getItemID`/`getItemLabel` indexed `0..count` (empty ID falls back to `"$index"`), prepending items ahead of non-`Item` children.<br>• `DynamicMenu` lazy `getContent`: unopened sets `fillsOnOpen="true"`; opened queries `getContent` and parses via `RibbonElement.parse_menu` (which does NOT read a trailing event after `read_children`, unlike `RibbonDocument.parse_part`); **self-invalidating callback during `snapshot()`** (`live_ribbon.rs:274-284, 405-427`) re-caches that content for the open menu, re-marks `opened`, adds to `again`, and sets `invalidateContentOnDrop="true"`.<br>• `is_off(el, "visible")` stops child recursion; `used()` checks `available` (`TabSet` requires `is_table_tab_set && in_table`), updates cached `answers` (removing `getSelectedItemID` when `selectedItemIndex` changes), updates `set`, bumps `revision`, and synthesizes `RibbonCall`. |
| **B1-13** | **Exact `XmlError` display strings & `xml-dump` JSONL digest parity** | `xml.rs:74-96`; `tools/parity-driver-rust/src/c2_xml.rs:13-225` | `XmlError.display()` matches Rust `Display` verbatim (used by `RibbonDocument` error messages hashed by `c2_xml.rs:109`). In particular, `UnboundPrefix` (`the namespace prefix {prefix:?} is not declared`, `xml.rs:86`) and `UnsupportedEncoding` (`the encoding {encoding:?}, where UTF-8 is required`, `xml.rs:89`) MUST format the string with Rust `{:?}` (`Debug`) quoting (`"..."` with `\"`, `\\`, `\n`, `\r`, `\t`, and `\u{...}` control escaping — NOT raw unquoted `$prefix` / `$encoding`). `xml-dump` emits identical SHA-256 digests, event counts, status tags, and row IDs across all `118` rows (`112` fixtures + `6` probes). |

---

### 3.2 Bucket 2 — Real Invariants, Upgradeable in Blood `v0.0.27`

| ID | Rust Mechanism | Blood `v0.0.27` Native Upgrade | Exact Verified Signatures & Rationale |
|---|---|---|---|
| **B2-1** | `quick-xml = "=0.37.5"` (`NsReader`) | **Blood first-party `pkg/xml.Scanner` (`Dep { name: "xml", source: .Blood, caps: [] }`)** | Zero-copy SIMD-accelerated pure-Blood scanner (`caps: []`, zero FFI). Configure with:<br>`xml.Options { max_token_bytes: rest.len + 1, max_attributes: limits.max_attributes.to_u64(), max_buffer_bytes: 0, reject_duplicate_attrs: true }`<br>Feed once via `scanner.push(rest)` + `scanner.finish()`, then pull with `scanner.next()`.<br>**Exact `xml.Error` → `XmlError` mapping:**<br>• Before calling `scanner.next()`, record `let tok_start: u64 = scanner.offset()`.<br>• If `rest[tok_start..]` starts with ASCII case-insensitive `"<!DOCTYPE"` (`std.bytes.eq_ignore_ascii_case`) immediately followed by EOF, XML whitespace (`0x09, 0x0A, 0x0D, 0x20`), or `'['` on **any** error (`Truncated`, `TooLarge`, `Malformed`) → `XmlError.DocumentTypeDeclaration`.<br>• `xml.Error.TooManyAttributes { at, .. }` → `if self.root_closed { XmlError.Malformed { position: self.origin + at, detail: "a second document element" } } else if self.depth >= self.limits.max_depth { XmlError.DepthLimit { limit: self.limits.max_depth } } else { XmlError.AttributeLimit { limit: self.limits.max_attributes } }` (preserving exact `xml.rs:694 → 703 → 725` precedence).<br>• `xml.Error.Malformed { at, fault }` → `XmlError.Malformed { position: self.origin + at, detail: fault_detail(fault) }`.<br>• `xml.Error.Truncated { at }` → `XmlError.Malformed { position: self.origin + at, detail: "unexpected end of XML input" }`.<br>• `xml.Error.TooLarge { at, .. }` / `WrongState { at }` → `XmlError.Malformed { position: self.origin + at, detail: "XML scanner error" }` (unreachable in normal flow because `max_token_bytes = rest.len + 1` and sticky `self.failure` prevents re-calling poisoned scanner). |
| **B2-2** | `XmlStr(Cow<'static, str>)` (`xml.rs:104-239`) | **`@derive(Eq, Ord, Hash, Show) pub struct XmlStr { priv text: str }` leveraging Blood's 23-byte inline SSO + static `.rodata` `str` literals** | Verified in `ref-blood/std/text.blood:42, 49, 56` and `language.md:113`: Blood `str` is 24 bytes with inline SSO up to 23 bytes and zero-alloc static literals.<br>• All `7` `COMMON_NAMESPACES` (55–66 bytes) match against `const COMMON_NAMESPACES: [str; 7]` and return static `.rodata` `str` literals — **0 heap allocations** on creation and `.clone()`.<br>• All `43` `common_local` SpreadsheetML names (max 17 bytes) AND any other short tag/attr name `<= 23` bytes stay inline in SSO — **0 heap allocations** (strictly fewer allocations than Rust's `Cow<'static, str>`, which heap-allocates every name outside the 43-entry table).<br>• Methods: `XmlStr.from_str(s: str) -> XmlStr`, `XmlStr.as_str(s: XmlStr) -> view str from { s }`, `XmlStr.eq_str(s: XmlStr, other: str) -> bool`, `XmlStr.namespace(bytes: [u8], pos: u64) -> XmlStr fails { XmlError }`, `XmlStr.local(bytes: [u8], pos: u64) -> XmlStr fails { XmlError }`. |
| **B2-3** | `LiveRibbon` using 5 `RefCell`s + `Cell<u64>` (`live_ribbon.rs:79-91`) | **`RefCell`-free, `Shared`-free `mut LiveRibbon` + monomorphized `pub trait AskRibbon` (receiving `mut ribbon: LiveRibbon`)** | See **Section 4** below for complete verified Blood `v0.0.27` signatures and proof of re-entrant `invalidate()` safety with zero `RefCell`, zero `Shared`, zero linearity leaks, and zero runtime borrow panics. |
| **B2-4** | `open_tags: Vec<Vec<u8>>` heap-cloned per start tag (`xml.rs:366, 455`) | **`open_tags: Vec<(u64, u64)>` byte-span stack into `rest` (`XmlReader` owns `bytes: Vec<u8>`)** | Every open element's qualified name already lives contiguously inside `scanner.buffer()[name_start..name_end]` (never compacted because `push` is called only once!). Storing `(name_start, name_end)` pairs costs **0 heap allocations per element** and compares `buf[s..e]` against `end_token.qualified(buf)` via `std.bytes.eq`. Pushed **ONLY** on `TokenKind.StartTag` (never on `TokenKind.EmptyTag` or HTML `<br>`) and popped **ONLY** on `TokenKind.EndTag`. |
| **B2-5** | `XmlReader<'a>` borrowing `&'a [u8]` + lifetime plumbing (`xml.rs:343`) | **Value-typed `XmlReader` holding `xml.Scanner` (zero lifetime parameters; single `push(rest)` copy)** | Blood `v0.0.27` has no struct lifetime parameters (`language.md:110-152`); `xml.Scanner` already owns its internal `std.bytes.Bytes` buffer fed once via `scanner.push(rest)` + `scanner.finish()`, so `XmlReader` is a clean non-linear value struct (`Discard`) with `XmlPart.reader(p: XmlPart) -> XmlReader` and `XmlReader.new(bytes: [u8], limits: XmlLimits) -> XmlReader`. |
| **B2-6** | `XmlTree` dual parser setup (`XmlPart.reader()` + raw `quick_xml::Reader`, `tree.rs:121-205`) | **Unified `pkg/xml.Scanner` DOM pass after `XmlReader` validation** | Keeps Rust's exact atomic two-step contract (validate with `XmlReader` first so bad XML never mutates `self.nodes`, rolling back `truncate(before)` on any error) while building DOM nodes from `pkg/xml.Scanner` with all 4 `tree.rs:140-205` parity rules enforced: strip leading UTF-8 BOM (`rest = bytes[origin..]`), skip `TokenKind.Pi` when `qualified == b"xml"`, split QNames on FIRST `':'` (`split_first_colon`) and unescape BOTH `xmlns` and normal attrs via `unescape_strict`, unescape `Text` first then replace ONLY `"\r\n"` → `"\n"` (preserving lone `'\r'`), preserve `CData` verbatim, and clear `prefix` via `t.nodes[idx].prefix = ""` (no `str.clear()`). |

---

### 3.3 Bucket 3 — Accidental Rust / Borrow-Checker Ceremony (Simplified with Proof)

| ID | Rust Ceremony | Source Citation | Proof No Excel Corner Case Depends on It |
|---|---|---|---|
| **B3-1** | `src/lib.rs` re-export facade (`pub use live_ribbon::...`) | `crates/calc-xml/src/lib.rs:1-17` | Blood uses flat `namespace calc_xml` across all files in `pkg/calc_xml/`. Every public symbol (`RIBBON_FILLS`, `AskRibbon`, `LiveRibbon`, `RibbonAnswer`, `RibbonArgument`, `RibbonCall`, `RibbonInput`, `RibbonQuestion`, `RibbonDocument`, `RibbonElement`, `RibbonKind`, `DOCUMENT`, `XmlNode`, `XmlNodeKind`, `XmlTree`, `is_xml_name`, `XmlAttribute`, `XmlElement`, `XmlError`, `XmlEvent`, `XmlLimits`, `XmlName`, `XmlPart`, `XmlReader`, `XmlStr`) resolves directly under `calc_xml.*`. |
| **B3-2** | `quick-xml` `expand_empty_elements` / `check_end_names` config toggle dance for `html_breaks` | `xml.rs:414-416, 450-463, 646-648, 794-796` | `quick-xml` forced toggling `config.check_end_names = html_breaks.is_none()` and maintaining a separate `html_breaks: Option<Vec<Vec<u8>>>` stack only because `quick-xml` normally owned the tag stack. Because `pkg/xml.Scanner` leaves tag matching to the consumer, `calc_xml.XmlReader` uses ONE unified `open_tags: Vec<(u64, u64)>` stack for ALL parts and simply sets `html_breaks: bool = has_html_breaks(rest)`. The unreachable `Event::Empty(_)` error arm disappears cleanly. |
| **B3-3** | `XmlStr` `Deref<Target=str>`, `PartialEq<str>`, `PartialEq<&str>`, `From<XmlStr> for String`, `From<&str>` trait boilerplate | `xml.rs:135-177` | Rust trait coercions for `&str`/`String` interop. Blood has no `Deref` coercion; explicit `.as_str(s: XmlStr) -> view str from { s }` and `.eq_str(s: XmlStr, other: str) -> bool` plus `@derive(Eq, Ord, Hash, Show)` give complete, zero-ambiguity ergonomics. |
| **B3-4** | `RibbonElement::children_of(&self, kind) -> impl Iterator<Item = &RibbonElement>` | `ribbon.rs:201-204` | Rust RPIT borrowing iterator; Blood `v0.0.27` has no `impl Iterator` return types (`traps.md:261`). Replace with zero-clone `RibbonElement.nth_child_of(el: RibbonElement, kind: RibbonKind, index: u64) -> Option<view RibbonElement> from { el }` and `RibbonElement.for_each_child_of(el, kind, f: RibbonElement -> () fails E) fails E` (covering the sole call site `live_ribbon.rs:302` `children_of(Item).nth(index)` with zero allocation). |
| **B3-5** | `#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]` test macros & `Cargo.toml` wasm dev-dep | `Cargo.toml:18-19`; `xml.rs:840`; `tree.rs:458`; `live_ribbon.rs:355` | Rust wasm-bindgen test runner ceremony; Blood `test "..."` blocks run natively and under `--engine vm` without target attributes. |

---

## 4. `RefCell`-Free `LiveRibbon` Architecture (Blood `v0.0.27` Verified Signatures)

### 4.1 Why Rust Needed `RefCell` (and Why Blood Does Not)

In `$DNACALC_ROOT/crates/calc-xml/src/live_ribbon.rs:79-91`, `LiveRibbon` wraps 5 collections in `RefCell` (`answers`, `pictures`, `set`, `opened`, `again`) and `revision` in `Cell<u64>` for **one single reason**:
- During `ribbon.snapshot(&mut ask)` (`live_ribbon.rs:169`), an add-in callback (such as Microsoft's Data Streamer `getContent`, tested verbatim at `live_ribbon.rs:405-427`) can synchronously invoke `ribbon.invalidate(Some("devices"))` **before returning its answer**!
- Crucially, `live_ribbon.rs` **NEVER holds any borrow into `LiveRibbon` across an `ask(...)` invocation**:
  - `snapshot()` clones `self.definition` first (`:170`) and extracts `loader` as an owned `Option<String>` (`:172`).
  - `project()` mutates only the local cloned `document` and local `errors` (`:177-223`).
  - `answer()` drops `self.answers.borrow()` before calling `ask(...)`, captures `let revision = self.revision.get()` (a `u64` copy), calls `ask(...)`, and afterward checks `if self.revision.get() == revision` before inserting into `self.answers` (`:226-240`).
  - `content()` calls `answer()`, then inspects `!self.answers.contains_key(...)` to detect whether `ask` invalidated `id` mid-call, re-caches that content for the currently open menu, and marks `again` (`:265-289`).

Why a Blood `service` / `layer` is **NOT** the right fit for `AskRibbon`:
- Per Blood `v0.0.27` `references/language.md:287`, stateful `layer`s forbid capturing `mut` borrows (`layer_captures_borrow`), so test/host callbacks mutating local state (`asked: Vec<str>`, `pictures: u64`, COM host objects) would be forced into `linear` `std.sync.Shared<Mutex<T>>` with manual `defer` releases!

Instead, because `snapshot` holds **zero** borrows into `LiveRibbon` across any callback, passing `mut ribbon: LiveRibbon` directly into a monomorphized **`pub trait AskRibbon`** (exact same zero-overhead trait pattern proven in `pkg/calc_func/call.blood:9` `pub trait PreparedArguments`) eliminates ALL `RefCell`s, ALL `Shared`/`Mutex` handles, ALL linearity leaks, and ALL runtime borrow panics!

### 4.2 Verified Blood `v0.0.27` Signatures (`pkg/calc_xml/live_ribbon.blood`)

```blood
namespace calc_xml

/// On a dynamic menu of `LiveRibbon.snapshot`: the add-in fills it when it opens, which it hasn't yet.
pub const RIBBON_FILLS: str = "fillsOnOpen"

/// A question to one of the add-in's callbacks.
@derive(Eq, Show)
pub struct RibbonQuestion {
    pub id: str
    pub tag: str
    pub getter: str
    pub callback: str
    pub index: Option<u64>
    pub image: Option<str>
}

/// What the add-in answered, as the text of an attribute. `.Ok(.None)` leaves the control as its XML says.
@derive(Eq, Show)
pub enum RibbonAnswer {
    Ok(Option<str>)
    Err(str)
}

/// How a person used a control.
@derive(Eq, Show)
pub enum RibbonInput {
    Click
    Toggle(bool)
    Text(str)
    Select(u64)
}

/// What a callback gets after the control.
@derive(Eq, Show)
pub enum RibbonArgument {
    Bool(bool)
    Text(str)
    Number(u64)
}

/// The call that a person's use of a control makes.
@derive(Eq, Show)
pub struct RibbonCall {
    pub callback: str
    pub arguments: Vec<RibbonArgument>
}

/// Carries a question to the add-in / host. Receives `mut ribbon: LiveRibbon` directly so
/// a callback can synchronously invoke `ribbon.invalidate(...)` mid-`snapshot()` with
/// compile-time exclusive borrow safety (zero `RefCell`, zero `Shared`, zero runtime panics).
pub trait AskRibbon {
    fn ask(mut a: Self, mut ribbon: LiveRibbon, question: RibbonQuestion) -> RibbonAnswer
}

@derive(Eq, Hash)
priv struct RibbonAnswerKey {
    id: str
    getter: str
    index: Option<u64>
}

/// The ribbon of one loaded add-in (plain value struct: `Discard`, zero `RefCell`, zero `Shared`).
pub struct LiveRibbon {
    priv definition: RibbonDocument
    priv answers: Map<RibbonAnswerKey, RibbonAnswer>
    priv pictures: Map<str, Option<str>>
    priv set: Map<str, (str, str)>
    priv opened: Set<str>
    priv again: Set<str>
    priv revision: u64
}

pub fn LiveRibbon.new(move definition: RibbonDocument) -> LiveRibbon
pub fn LiveRibbon.definition(r: LiveRibbon) -> view RibbonDocument from { r }
pub fn LiveRibbon.revision(r: LiveRibbon) -> u64
pub fn LiveRibbon.invalidate(mut r: LiveRibbon, id: Option<str>)
pub fn LiveRibbon.opens(mut r: LiveRibbon, shown: RibbonDocument, menu: str) -> bool
pub fn LiveRibbon.snapshot<A: AskRibbon>(mut r: LiveRibbon, mut asker: A) -> (RibbonDocument, Vec<str>)
pub fn LiveRibbon.used(
    mut r: LiveRibbon,
    shown: RibbonDocument,
    id: str,
    move input: RibbonInput,
    in_table: bool,
) -> Result<RibbonCall, str>
```

### 4.3 Walkthrough of Re-Entrant Self-Invalidation (`live_ribbon.rs:405-427`)

```blood
priv struct SelfInvalidatingAsker {
    pub asked: u64
}

impl AskRibbon for SelfInvalidatingAsker {
    fn ask(mut a: SelfInvalidatingAsker, mut ribbon: LiveRibbon, _q: RibbonQuestion) -> RibbonAnswer {
        a.asked += 1
        ribbon.invalidate(.Some("devices"))
        let xml = "<menu xmlns=\"http://schemas.microsoft.com/office/2006/01/customui\"><button id=\"d\" label=\"COM${a.asked}\"/></menu>"
        .Ok(.Some(xml))
    }
}
```

Trace inside `LiveRibbon.content` during `ribbon.snapshot(mut asker)`:
1. Before calling `answer(...)`, `id = "devices"` is in `r.opened` (added by `ribbon.opens(shown, "devices")`).
2. `answer(...)` checks `r.answers.get_view(key)` → `.None`, captures `let rev: u64 = r.revision`, and invokes `A.ask(mut asker, mut r, question)` (static trait method call syntax in Blood `v0.0.27`, matching `pkg/calc_func/call.blood:45` `P.argument(mut source, index)`).
3. Inside `A.ask`, `ribbon.invalidate(.Some("devices"))` increments `r.revision` (`wrapping_add(1)`) and removes `"devices"` from `r.answers`, `r.opened`, and `r.again` — **100% legal because `answer` holds zero active borrows into `r`!**
4. Back in `answer`, `r.revision != rev`, so `answer` does **NOT** insert into `r.answers`, returning `content = .Ok(.Some(xml))`.
5. Back in `content`, `!r.answers.contains(key)` is `true`:
   - `r.answers.insert(key, content.clone())` preserves the open menu's content for subsequent `snapshot()` calls.
   - `if r.opened.insert(id.clone())` returns `true` (because `invalidate` removed `"devices"` from `r.opened`!), so `r.again.insert(id.clone())` marks `"devices"` as self-invalidating.
   - `if r.again.contains(id)` sets `invalidateContentOnDrop="true"` on the element in the returned snapshot.
6. Subsequent `snapshot()` calls reuse the cached `COM1` menu (`asked == 1`) until the next `ribbon.opens(shown, "devices")` sees `invalidateContentOnDrop="true"`, clears `getContent` from `r.answers`, and prompts `COM2`!

Every single invariant of `live_ribbon.rs` — including `a_menu_whose_add_in_invalidates_it_while_it_answers_keeps_that_content_until_it_opens_again` — is preserved 100% with **zero `RefCell`, zero `Shared`, zero `unsafe`, and zero dynamic dispatch**.

---

## 5. Verification Plan & Risk Checklist for Phase B Implementation

1. **Entity & Character Reference Edge Cases:**
   - Verify `&#65;`, `&#x41;`, `&#0000000065;`, `&#x0000000041;` (leading zeros with no digit-count cap), `&#x1F600;`, `&#13;` (survives `\r\n` normalization!), `&#xD;` all decode identically to Rust.
   - Verify `&#0;`, `&#x0;`, `&#xD800;`, `&#xDFFF;`, `&#x110000;`, `&#999999999999;`, `&#+1;`, `&#-1;`, `&#X41;` (uppercase `X`), `&#;`, `&#x;`, `&amp`, `&a&b;` all fail `XmlError.Malformed`.
   - Verify `&xxe;`, `&unknownEntity;`, `&;` all fail `XmlError.UndefinedEntity { name }`, and `<a>&foo\r\nbar;</a>` yields `UndefinedEntity { name: "foo\nbar" }` identically in both `next_event()` and `skip_element()`.
   - Verify non-recursive expansion: `&amp;lt;` → `"&lt;"`.
2. **DTD / `<!DOCTYPE` & Limit-Precedence Edge Cases:**
   - Complete internal subset (`<!DOCTYPE a [<!ENTITY x "y">]><a>&x;</a>`), billion-laughs DTD, external entity DTD, bare `<!DOCTYPE a><a/>`, lowercase/mixed-case `<!doctype a><a/>` and unterminated `<!doctype a`, **unterminated** `<!DOCTYPE workbook [<!ENTITY xxe SYSTEM "http://example.invalid/xxe">`, DTD inside element (`<r><!DOCTYPE x></r>`), and DTD after `skip_element()` ALL fail `XmlError.DocumentTypeDeclaration`; bare `<!DOCTYPE>` (whitespace-only body) fails `XmlError.Malformed`.
   - `<a/><b k0="0" ... k129="129"/>` checks `root_closed` FIRST (`Malformed("a second document element")`), before `DepthLimit` and `AttributeLimit`.
3. **BOM / Encoding / `<?xml` Edge Cases:**
   - Single UTF-8 BOM shifts `span()` by `+3` (`(25, 42)` in `spans` test) and is stripped in `XmlTree.read_checked`.
   - Second UTF-8 BOM fails `Malformed { position: 3, detail: "a second byte order mark" }`.
   - UTF-16 LE (`FF FE`) and BE (`FE FF`) fail `UnsupportedEncoding { encoding: "UTF-16" }`.
   - `<?xml?>`, `<?xml version="1.0" encoding="utf-8"?>` / `"UTF-8"` / `'UtF-8'`, and `<?xml encoding="utf-8"?>` accepted; `"ISO-8859-1"` fails `UnsupportedEncoding { encoding: "ISO-8859-1" }` (with Rust `{:?}` quoting in `XmlError.display()`); `<?xml ...?>` after whitespace, comment, or start tag fails `Malformed`.
4. **Empty Elements & `skip_element()` Parity (`dc-pun36`):**
   - Calling `skip_element()` right after `Start` of `<a/>` or `<br>` (in HTML-break mode) succeeds and leaves `depth` / `ns_bindings` / `open_tags` / `span` identical to `next_event()`.
   - Nested empty elements `<r><b/></r>` inside `advance_skip()` validate inline (depth, attrs, entities, namespaces) without pushing `open_tags`, queuing `pending_empty_end`, or altering `skip_depth`.
   - All `28` cases in `dc_pun36_skipping_an_element_refuses_what_reading_it_refuses` (`xml.rs:992-1046`) produce identical `Result<u64, XmlError>` between `read_through` and `skip_through`.
5. **Differential `xml-dump` Parity (`118/118`, `0` Diffs):**
   - `tools/parity_driver xml-dump --dnacalc-root "$DNACALC_ROOT"` matches `tools/parity-driver-rust xml-dump` across all `118` rows (`78` `.xml` + `29` `.rels` + `5` `office_ui` + `6` probes) via `parity_driver compare-doc` with `BLOOD_NO_VERDICT_CACHE=1`.
6. **Pure-Code Hygiene:**
   - `blood check --all-errors` and `blood lint` return `0` errors and `0` warnings.
   - Both `--release` native tests AND `--engine vm` tests pass 100% on `pkg/calc_xml` (`caps: []`, `test_caps: []`).
   - Do NOT call `std.text.clear()` anywhere in `pkg/calc_xml` (`traps.md:234` — taints `Pure` tests to `HostEffectful`; use `std.bytes.Bytes.clear()` or fresh `""`).
