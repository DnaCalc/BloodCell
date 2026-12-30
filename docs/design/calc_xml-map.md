# `calc_xml` (`pkg/calc_xml`) — Rust ↔ BloodCell Sync Map

- **Status:** Implemented (C2-1) — Critic-Approved & Verified (Campaign 2, Chunk C2-1)
- **Synced Rust Baseline (`$DNACALC_ROOT`, strictly read-only):** `DnaCalc/DnaCalc` @ `df26904663ca356d8e2217c9f84227b7cc408e0c` (`master`, pinned for Chunks C2-0..C2-4; never modified)
- **Blood Toolchain:** `v0.0.27` (`#b574eb11`, store vintage `#b6a0044a`)
- **First-Party Blood Dependency:** `Dep { name: "xml", source: .Blood, caps: [] }` (`refs/tags/v0.0.27`, commit `635fdfc3b31d20361847ba01d5da6d3fd8193937`, `path: "pkg/xml"`)
- **Oracle Root Env Var:** `$DNACALC_ROOT` (default `../DnaCalc`; strictly read-only, never vendored)
- **Companion Pre-Code Audit:** [`docs/design/calc_xml-audit.md`](calc_xml-audit.md)
- **Diff Command for Future Syncs:**
  ```bash
  git -C "$DNACALC_ROOT" log df26904663ca356d8e2217c9f84227b7cc408e0c..HEAD -- \
    crates/calc-xml/ \
    crates/calc-doc/tests/acceptance.rs
  ```

---

## 1. File-by-File Mapping (`crates/calc-xml/` → `pkg/calc_xml/`)

| # | Upstream Rust File (`$DNACALC_ROOT/crates/calc-xml/`) | LOC | Tests | BloodCell Destination (`pkg/calc_xml/`) | Role & Structural Notes |
|---:|---|---:|---:|---|---|
| 1 | `Cargo.toml` | 20 | 0 | `pkg/calc_xml/package.blood` | `Package { name: "calc_xml", src: ".", caps: [], test_caps: [], deps: [Dep { name: "xml", source: .Blood, caps: [] }] }`. Zero FFI, zero workspace deps; replaces `quick-xml = "=0.37.5"` (**B2-1**) and drops `wasm-bindgen-test` (**B3-5**). |
| 2 | `src/lib.rs` | 17 | 0 | *(flat `namespace calc_xml` across all files)* | Flat namespace exports every public symbol directly under `calc_xml.*` without a Rust re-export facade (**B3-1**). |
| 3 | `src/xml.rs` | 1,048 | 5 | `pkg/calc_xml/xml.blood` | Bounded pull XML reader (`XmlLimits`, `XmlError`, `XmlStr`, `XmlName`, `XmlAttribute`, `XmlElement`, `XmlEvent`, `XmlPart`, `XmlReader`) layered over `pkg/xml.Scanner` with strict entity/char-ref decoding, BOM/UTF-16/`<?xml encoding>`, complete & unterminated `<!DOCTYPE` refusal, CRLF-before-unescape, first-colon QName splitting, XML Namespaces 1.0 stack, legacy `<xml ...><br>` tolerance, and `skip_element()` parity (`dc-pun36`). |
| 4 | `src/tree.rs` | 516 | 2 | `pkg/calc_xml/tree.blood` | Mutable DOM for VBA `CustomXMLPart` (`dc-3zb90`): `DOCUMENT`, `XmlNodeKind`, `XmlNode`, `XmlTree`, `is_xml_name`, cycle/depth-256/dup-attr/single-root guards, `bind()` `ns0..` auto-prefixing, and exact `tree.rs:416` serializer escaping (no `&apos;`). |
| 5 | `src/ribbon.rs` | 298 | 0 | `pkg/calc_xml/ribbon.blood` | Office 2006/2009 RibbonX grammar: `RibbonKind` (25 variants), `RibbonElement`, `RibbonDocument`, `accepts`, `shown_as`, `parse_menu`, `parse_saved_toolbar`. |
| 6 | `src/live_ribbon.rs` | 455 | 3 | `pkg/calc_xml/live_ribbon.blood` | `RefCell`-free stateful ribbon projection: `RIBBON_FILLS`, `RibbonQuestion`, `RibbonAnswer`, `RibbonInput`, `RibbonArgument`, `RibbonCall`, `trait AskRibbon`, `LiveRibbon` (`new`, `definition`, `revision`, `invalidate`, `opens`, `snapshot`, `used`). |
| 7 | Inline `#[cfg(test)] mod tests` (`xml.rs`, `tree.rs`, `live_ribbon.rs`) + `crates/calc-doc/tests/acceptance.rs:5434-5635` | *(10 + 13 cases)* | 23+ | `pkg/calc_xml/xml_tests.blood` | All `10` `calc-xml` unit tests + all `10` hostile/lazy XML acceptance cases (plus UTF-16, mismatched end tag, positive control, and sticky error repetition) + targeted entity/char-ref/namespace/BOM/DTD edge tests. |
| 8 | `tools/parity-driver-rust/src/c2_xml.rs` | 226 | — | `tools/parity_driver/xml_dump.blood` + `tools/parity_driver/{package.blood,main.blood}` | Live BloodCell `xml-dump` subcommand replacing the C2-0 exit-`2` stub; diffs `118/118` rows (`0` diffs) against Rust oracle. |

---

## 2. Complete Symbol-by-Symbol Mapping

### 2.1 `src/xml.rs` → `pkg/calc_xml/xml.blood`

| Rust Symbol (`calc_xml::*`) | BloodCell Symbol (`calc_xml.*`) | Notes & Exact Behavioral Contract |
|---|---|---|
| `XmlLimits { max_depth: u32, max_attributes: u32 }` (`Default`: `256`, `128`) | `@derive(Copy, Eq, Show) pub struct XmlLimits { pub max_depth: u32 = 256, pub max_attributes: u32 = 128 }` + `XmlLimits.default()` | Document element is depth `1`; `xmlns`/`xmlns:*` count toward `max_attributes`. |
| `XmlError::{DocumentTypeDeclaration, UndefinedEntity { name }, DepthLimit { limit }, AttributeLimit { limit }, UnboundPrefix { prefix }, UnsupportedEncoding { encoding }, Malformed { position, detail }}` | `@derive(Eq, Show) pub enum XmlError { DocumentTypeDeclaration, UndefinedEntity { name: str }, DepthLimit { limit: u32 }, AttributeLimit { limit: u32 }, UnboundPrefix { prefix: str }, UnsupportedEncoding { encoding: str }, Malformed { position: u64, detail: str } }` | `XmlError.display(e: XmlError) -> str` reproduces Rust `fmt::Display` (`xml.rs:74-96`) verbatim — including Rust `{:?}` (`Debug`) string quoting on `UnboundPrefix` (`xml.rs:86`) and `UnsupportedEncoding` (`xml.rs:89`) (`"..."` with `\"`/`\\`/`\n`/`\r`/`\t`/control escaping, NOT raw unquoted strings). |
| `XmlStr(Cow<'static, str>)` (`as_str`, `COMMON_NAMESPACES`, `common_local`) | `@derive(Eq, Ord, Hash, Show) pub struct XmlStr { priv text: str }` + `XmlStr.{from_str, as_str(s: XmlStr) -> view str from { s }, eq_str, namespace, local}` | Static `.rodata` match on all `7` `COMMON_NAMESPACES` + inline 23-byte SSO for all `43` `common_local` SpreadsheetML names and short names (**B2-2**). |
| `XmlName { namespace: Option<XmlStr>, local: XmlStr }` + `is(&self, ns, local)` | `@derive(Eq, Show) pub struct XmlName { pub namespace: Option<XmlStr>, pub local: XmlStr }` + `XmlName.is(n, ns: str, local: str) -> bool` | `namespace_str(n: XmlName) -> Option<view str> from { n }` convenience helper for `RibbonDocument` / `xml-dump`. |
| `XmlAttribute { name: XmlName, value: String }` | `@derive(Eq, Show) pub struct XmlAttribute { pub name: XmlName, pub value: str }` | Unescaped attribute value (no `\r`/`\n` normalization, matching `quick-xml`). |
| `XmlElement { name: XmlName, attributes: Vec<XmlAttribute> }` + `attribute(&self, local)` | `@derive(Eq, Show) pub struct XmlElement { pub name: XmlName, pub attributes: Vec<XmlAttribute> }` + `XmlElement.attribute(el: XmlElement, local: str) -> Option<view str> from { el }` | Returns value of first attribute with `namespace is .None && local == local`; explicit `from { el }` ties returned view to `el`, not `local`. |
| `XmlEvent::{Start(XmlElement), End(XmlName), Text(String)}` | `@derive(Eq, Show) pub enum XmlEvent { Start(XmlElement), End(XmlName), Text(str) }` | Comments and PIs skipped; CDATA emitted as `XmlEvent.Text` with CRLF→LF. |
| `XmlPart` (`from_bytes`, `new`, `name`, `bytes`, `with_bytes`, `reader`) | `pub struct XmlPart { priv name: str, priv bytes: Vec<u8>, priv limits: XmlLimits }` + `XmlPart.{from_bytes, new, name(p: XmlPart) -> view str from { p }, bytes(p: XmlPart) -> [u8] from { p }, with_bytes, reader}` | Explicit `from { p }` on `bytes` and `name`; `reader(p) -> XmlReader`. |
| `XmlReader<'a>` (`new`, `span`, `next_event`, `skip_element`) | `pub struct XmlReader { ... }` + `XmlReader.{new(bytes: [u8], limits: XmlLimits) -> XmlReader, span(r) -> (u64, u64), next_event(mut r) -> Option<XmlEvent> fails { XmlError }, skip_element(mut r) -> u64 fails { XmlError }}` | Owns `xml.Scanner`, `origin: u64`, `open_tags: Vec<(u64, u64)>` (pushed ONLY on `StartTag`, popped ONLY on `EndTag`, never `EmptyTag`), `ns_bindings`, `default_namespace`, `declaring`, `html_breaks: bool`, `pending_empty_end: Option<XmlName>`, `break_end: Option<XmlName>`, sticky `failure: Option<XmlError>`. Handles ASCII case-insensitive `<!DOCTYPE`, `root_closed → DepthLimit → AttributeLimit` precedence on `TooManyAttributes`, `BytesDecl::encoding()` `<?xml>` pseudo-attr contract, and inline `EmptyTag` validation inside `advance_skip()`. |

### 2.2 `src/tree.rs` → `pkg/calc_xml/tree.blood`

| Rust Symbol (`calc_xml::*`) | BloodCell Symbol (`calc_xml.*`) | Notes & Exact Behavioral Contract |
|---|---|---|
| `pub const DOCUMENT: u32 = 0` | `pub const DOCUMENT: u32 = 0u32` | Root document node ID. |
| `XmlNodeKind::{Element=1, Attribute=2, Text=3, CData=4, ProcessingInstruction=7, Comment=8, Document=9}` | `@derive(Copy, Eq, Show) pub enum XmlNodeKind { Element, Attribute, Text, CData, ProcessingInstruction, Comment, Document }` + `XmlNodeKind.code(k) -> u32` | `code()` returns exact `MsoCustomXMLNodeType` numeric values (`1, 2, 3, 4, 7, 8, 9`). |
| `XmlNode` (`new`, fields `kind`, `prefix`, `name`, `namespace`, `value`, `parent`, `children`, `attributes`, priv `declared`) | `pub struct XmlNode { pub kind: XmlNodeKind, pub prefix: str, pub name: str, pub namespace: str, pub value: str, pub parent: Option<u32>, pub children: Vec<u32>, pub attributes: Vec<u32>, priv declared: Vec<(str, str)> }` + `XmlNode.new` | Exact field names and visibility. |
| `XmlTree` (`default`, `parse`, `load`, `fragment`, `add`, `node`, `has`, `is_in`, `make_text`, `root`, `namespace_of`, `text`, `set_text`, `take_out`, `insert`, `xml`) | `pub struct XmlTree { priv nodes: Vec<XmlNode> }` + `XmlTree.{new, parse, load, fragment, add, node(t: XmlTree, id: u32) -> view XmlNode from { t }, has, is_in, make_text, root, namespace_of, text, set_text, take_out, insert, xml}` | `parse`/`load`/`fragment` return `... fails { XmlError }`; `read_checked` strips leading 3-byte UTF-8 BOM (`rest = bytes[origin..]`), skips `TokenKind.Pi` when `qualified == b"xml"`, splits QNames on FIRST `':'`, unescapes BOTH `xmlns` and normal attrs via `unescape_strict`, unescapes `Text` first then replaces ONLY `"\r\n"` → `"\n"` (preserving lone `'\r'`), preserves `CData` verbatim, and clears `prefix` in `bind()` via `= ""` (never `str.clear()`). `xml(t, id)` uses exact `tree.rs:416, 444, 449-451` escaping (no `&apos;`, PI always `<?{name} {value}?>`). |
| `is_xml_name(&str) -> bool` | `pub fn is_xml_name(name: str) -> bool` | Uses `std.text.is_alphabetic` and `std.text.is_alphanumeric` (matching Rust `char::is_alphabetic` / `is_numeric` + `'_'`, `'-'`, `'.'`, `'\u{b7}'`). |

### 2.3 `src/ribbon.rs` → `pkg/calc_xml/ribbon.blood`

| Rust Symbol (`calc_xml::*`) | BloodCell Symbol (`calc_xml.*`) | Notes & Exact Behavioral Contract |
|---|---|---|
| `RibbonKind` (25 variants) + `parse(&str) -> Option<Self>` | `@derive(Copy, Eq, Show) pub enum RibbonKind { CustomUi, Ribbon, QuickAccessToolbar, SharedControls, DocumentControls, Tabs, Tab, Group, Button, ToggleButton, CheckBox, Menu, DynamicMenu, SplitButton, ComboBox, DropDown, EditBox, Item, Separator, Box, Backstage, ContextMenus, ContextMenu, ContextualTabs, TabSet }` + `RibbonKind.parse` + `RibbonKind.debug_name(k: RibbonKind) -> str` | `RibbonKind.debug_name(k)` returns exact bare PascalCase names (`"CustomUi"`, `"Ribbon"`, `"QuickAccessToolbar"`, ..., `"TabSet"`) matching Rust `format!("{:?}", elem.kind)` in `c2_xml.rs:81` (Blood `v0.0.27` `@derive(Show)` emits `"RibbonKind.CustomUi"` and MUST NOT be used for `xml_dump.blood`). |
| `RibbonElement` (`kind`, `children`, `item`, `parse_menu`, `attribute`, `set_attribute`, `id`, `is_saved_toolbar_button`, `is_table_tab_set`, `children_of`) | `@derive(Eq, Show) pub struct RibbonElement { pub kind: RibbonKind, priv attributes: Vec<(str, str)>, priv saved_toolbar: bool, pub children: Vec<RibbonElement> }` + `RibbonElement.{item, parse_menu, attribute(el: RibbonElement, name: str) -> Option<view str> from { el }, set_attribute, id(el: RibbonElement) -> Option<view str> from { el }, is_saved_toolbar_button, is_table_tab_set, nth_child_of(el: RibbonElement, kind: RibbonKind, index: u64) -> Option<view RibbonElement> from { el }, for_each_child_of}` | `parse_menu(xml: str) -> Result<RibbonElement, str>` (does NOT call a trailing `reader.next_event()` after `read_children`, unlike `RibbonDocument.parse_part` at `ribbon.rs:236`); explicit `from { el }` on `attribute`/`id`/`nth_child_of`; `nth_child_of` / `for_each_child_of` replace RPIT `children_of` (**B3-4**). |
| `RibbonDocument { root }` (`parse`, `parse_saved_toolbar`) | `@derive(Eq, Show) pub struct RibbonDocument { pub root: RibbonElement }` + `RibbonDocument.{parse, parse_saved_toolbar}` | Returns `Result<RibbonDocument, str>` with exact `ribbon.rs` error messages (`parse_part` reads trailing `reader.next_event()` after `read_children`). |

### 2.4 `src/live_ribbon.rs` → `pkg/calc_xml/live_ribbon.blood`

| Rust Symbol (`calc_xml::*`) | BloodCell Symbol (`calc_xml.*`) | Notes & Exact Behavioral Contract |
|---|---|---|
| `RIBBON_FILLS` (`live_ribbon::FILLS`) | `pub const RIBBON_FILLS: str = "fillsOnOpen"` | Exact attribute name set on unopened dynamic menus. |
| `RibbonQuestion<'a>` | `@derive(Eq, Show) pub struct RibbonQuestion { pub id: str, pub tag: str, pub getter: str, pub callback: str, pub index: Option<u64>, pub image: Option<str> }` | Owned SSO strings (zero lifetime params). |
| `type RibbonAnswer = Result<Option<String>, String>` | `@derive(Eq, Show) pub enum RibbonAnswer { Ok(Option<str>), Err(str) }` | Named enum (Blood has no type aliases) with identical `.Ok(.Some(v))` / `.Ok(.None)` / `.Err(e)` ergonomics. |
| `type AskRibbon<'a> = dyn FnMut(RibbonQuestion<'_>) -> RibbonAnswer + 'a` | `pub trait AskRibbon { fn ask(mut a: Self, mut ribbon: LiveRibbon, question: RibbonQuestion) -> RibbonAnswer }` | Zero-`RefCell`, zero-`Shared`, zero-vtable monomorphized trait receiving `mut ribbon: LiveRibbon` for safe re-entrant `invalidate()` (**B2-3**); generic callers invoke via static trait syntax `A.ask(mut asker, mut r, question)`. |
| `RibbonInput::{Click, Toggle(bool), Text(String), Select(usize)}` | `@derive(Eq, Show) pub enum RibbonInput { Click, Toggle(bool), Text(str), Select(u64) }` | Exact 4 variants. |
| `RibbonArgument::{Bool(bool), Text(String), Number(usize)}` | `@derive(Eq, Show) pub enum RibbonArgument { Bool(bool), Text(str), Number(u64) }` | Exact 3 variants. |
| `RibbonCall { callback: String, arguments: Vec<RibbonArgument> }` | `@derive(Eq, Show) pub struct RibbonCall { pub callback: str, pub arguments: Vec<RibbonArgument> }` | Exact fields. |
| `LiveRibbon` (`new`, `definition`, `revision`, `invalidate`, `opens`, `snapshot`, `used`) | `pub struct LiveRibbon { ... }` + `LiveRibbon.{new, definition(r: LiveRibbon) -> view RibbonDocument from { r }, revision, invalidate, opens, snapshot, used}` | `invalidate`, `opens`, `snapshot`, `used` take `mut r: LiveRibbon` — zero `RefCell`/`Cell` interior mutability; `loadImage` runs outside `if let Some(id)` and before `is_off("visible")`; `items` checks `getItemCount` via `.is_none()` whereas `content` checks `getContent` via `is_none_or(is_empty)`. |

---

## 3. Complete Upstream Test → BloodCell Verification Inventory

### 3.1 All 10 Unit Tests in `$DNACALC_ROOT/crates/calc-xml/`

| # | Rust Test Function | Upstream File & Lines | Exact Invariants Verified | BloodCell Target (`pkg/calc_xml/xml_tests.blood`) |
|---:|---|---|---|---|
| 1 | `spans` | `src/xml.rs:841-868` | Exact byte `span()` on `<?xml?>`, comments, start/empty/end/text, empty-element zero-length `End` span, and `+3` offset after UTF-8 BOM (`(25, 42)`). | `test "xml spans and UTF-8 BOM byte offset accounting"` |
| 2 | `dc_dxm__default_namespaces_follow_their_scope` | `src/xml.rs:876-918` | Default namespace caching across nested redeclaration (`urn:two`), undeclaration (`xmlns=""`), prefixed binding (`xmlns:x="urn:three"`), and scope exit. | `test "dc-dxm default namespaces follow their scope"` |
| 3 | `second_byte_order_mark` | `src/xml.rs:923-933` | Double leading UTF-8 BOM refused with `Malformed { position: 3, detail: "a second byte order mark" }`. | `test "second UTF-8 byte order mark is refused at byte 3"` |
| 4 | `a_legacy_drawing_breaks_lines_as_html_does` | `src/xml.rs:959-976` | `<xml xmlns:v="urn:v">...<br>...</xml>` synthesizes `+br <br>|-br ` and leaves enclosing tags balanced. | `test "legacy drawing breaks lines with HTML br"` |
| 5 | `dc_pun36_skipping_an_element_refuses_what_reading_it_refuses` | `src/xml.rs:992-1046` | All `28` cases (`limits = { max_depth: 8, max_attributes: 8 }`): `skip_through` == `read_through` (exact `Ok(end)` or exact `Err(XmlError)`) covering entities, `\r` + `&bogus;`, invalid UTF-8 `\xFF`, CDATA, unbound prefixes, mismatched tags, HTML `<br>`/`<br/>`/`<br></br>`, `<r><!DOCTYPE x></r>`, `<r><?xml ...?></r>`, `--` in comment, duplicate attrs, unquoted attr, depth limit, attr limit. | `test "dc-pun36 skip_element matches next_event across all 28 cases"` |
| 6 | `a_document_is_read_and_written_as_it_was` | `src/tree.rs:459-474` | Exact round-trip serialization of `<a/>`, namespaces/attrs/comments/PI/CDATA, `xml:space="preserve"` whitespace preservation, `\r\n`→`\n` + `text(root)`, and 7 invalid-input refusals (`""`, `"text"`, `"<a>"`, `"<a></b>"`, `"<p:a/>"`, `"<!DOCTYPE a><a/>"`, `"<a>&other;</a>"`). | `test "xml tree round trips valid documents and refuses invalid ones"` |
| 7 | `new_nodes_get_the_prefix_of_their_namespace` | `src/tree.rs:478-514` | `add` + `insert` + `bind` (`p:c`, `d xmlns="urn:d"`, `e="1"`, `ns0:f="2"`), cycle refusal (`inner`→`outer`, `outer`→`outer`), missing ID refusal (`9_999`), depth-256 cap (`255` placed under `outer`), duplicate attr refusal, second root refusal, `take_out` + `is_in`, `load` detaching old root. | `test "xml tree insert guards and auto namespace prefix binding"` |
| 8 | `a_menu_of_the_cell_is_filled_by_its_add_in_and_asked_again_when_it_opens` | `src/live_ribbon.rs:356-401` | Lazy `DynamicMenu` filling on `opens()`, `invalidateContentOnDrop="true"` vs one-shot `fixed`, `used()` `Click` & `Toggle(true)` state retention, `invalidate(Some("go"))`, `invalidate(None)` re-asking `getPressed`. | `test "live ribbon dynamic menu fills on open and respects invalidation"` |
| 9 | `a_menu_whose_add_in_invalidates_it_while_it_answers_keeps_that_content_until_it_opens_again` | `src/live_ribbon.rs:405-427` | Re-entrant `ribbon.invalidate(.Some("devices"))` inside `AskRibbon.ask` during `snapshot()` preserves `COM1` across repeated snapshots, asks `COM2` on next `opens()`, and empties on later external `invalidate`. | `test "live ribbon self-invalidating callback keeps content until next open"` |
| 10 | `a_failed_answer_switches_its_control_off_and_a_picture_is_asked_for_once` | `src/live_ribbon.rs:431-453` | Failed `getLabel` disables control (`used` returns `Err`) and records `"b getLabel: no such procedure"`, `loadImage` called once for two controls sharing `image="cat"`, `DropDown` `getItemCount`/`getItemLabel` + `Select(1)` synthesis. | `test "live ribbon failed callback disables control and caches loadImage once"` |

### 3.2 All Hostile & Lazy XML Acceptance Tests (`$DNACALC_ROOT/crates/calc-doc/tests/acceptance.rs:5434-5635`)

| # | Acceptance Case | Upstream Lines | Expected `XmlError` / Outcome | BloodCell Target (`pkg/calc_xml/xml_tests.blood`) |
|---:|---|---|---|---|
| 1 | `[Content_Types].xml` external entity XXE (`<!DOCTYPE Types [<!ENTITY xxe SYSTEM "file:///etc/passwd">]>`) | `5437-5453` | `XmlError.DocumentTypeDeclaration` | `test "hostile acceptance: XXE and billion laughs DOCTYPE refused"` |
| 2 | `_rels/.rels` billion-laughs (`<!DOCTYPE lolz [<!ENTITY lol0..lol9>]>`) | `5454-5474` | `XmlError.DocumentTypeDeclaration` | `test "hostile acceptance: XXE and billion laughs DOCTYPE refused"` |
| 3 | External entity in workbook (`<!DOCTYPE workbook [...]><workbook>&xxe;</workbook>`) | `5477-5483` | `XmlError.DocumentTypeDeclaration` (+ sticky repeat) | `test "hostile acceptance: lazy cases and sticky refusal repetition"` |
| 4 | **Unterminated `<!DOCTYPE`** (`<?xml version="1.0"?><!DOCTYPE workbook [<!ENTITY xxe SYSTEM "...">`) | `5485-5490` | `XmlError.DocumentTypeDeclaration` (+ sticky repeat) | `test "hostile acceptance: lazy cases and sticky refusal repetition"` |
| 5 | Undeclared entity in text (`<workbook>&xxe;</workbook>`) | `5492-5498` | `XmlError.UndefinedEntity { name: "xxe" }` (+ sticky repeat) | `test "hostile acceptance: lazy cases and sticky refusal repetition"` |
| 6 | Undeclared entity in attribute (`<workbook a="&xxe;"/>`) | `5500-5506` | `XmlError.UndefinedEntity { name: "xxe" }` (+ sticky repeat) | `test "hostile acceptance: lazy cases and sticky refusal repetition"` |
| 7 | 5 nested elements under `max_depth: 4` | `5508-5515` | `XmlError.DepthLimit { limit: 4 }` (+ sticky repeat) | `test "hostile acceptance: lazy cases and sticky refusal repetition"` |
| 8 | 4 attributes (`xmlns` + 3 attrs) under `max_attributes: 3` | `5517-5524` | `XmlError.AttributeLimit { limit: 3 }` (+ sticky repeat) | `test "hostile acceptance: lazy cases and sticky refusal repetition"` |
| 9 | Undeclared prefix (`<x:workbook/>`) | `5526-5532` | `XmlError.UnboundPrefix { prefix: "x" }` (+ sticky repeat) | `test "hostile acceptance: lazy cases and sticky refusal repetition"` |
| 10 | Declared Latin-1 encoding (`<?xml version="1.0" encoding="ISO-8859-1"?>`) | `5534-5542` | `XmlError.UnsupportedEncoding { encoding: "ISO-8859-1" }` (+ sticky repeat) | `test "hostile acceptance: lazy cases and sticky refusal repetition"` |
| 11 | UTF-16 LE BOM (`0xFF 0xFE`) + UTF-16 BE BOM (`0xFE 0xFF`) | `5574-5593` | `XmlError.UnsupportedEncoding { encoding: "UTF-16" }` | `test "hostile acceptance: UTF-16, mismatched end tag, and positive control"` |
| 12 | Mismatched end tag (`<workbook ...></sheets>`) | `5594-5608` | `Start` then `XmlError.Malformed` | `test "hostile acceptance: UTF-16, mismatched end tag, and positive control"` |
| 13 | Positive control within limits (`max_depth: 4`, `max_attributes: 3`, `a="&amp;&#65;"`) | `5610-5635` | Succeeds with `a == "&A"` | `test "hostile acceptance: UTF-16, mismatched end tag, and positive control"` |

### 3.3 Differential `xml-dump` Parity Contract (`118` Rows, `0` Diffs)

Matches `$BLOODCELL/tools/parity-driver-rust/src/c2_xml.rs` line-for-line:

- **Input Corpus (read-only from `$DNACALC_ROOT/crates/calc-doc/tests/fixtures/`, sorted by POSIX relative path):**
  - `78` `.xml` files
  - `29` `.rels` files (`20` `*.xml.rels` + `9` `_rels/.rels`)
  - `5` `office_ui/*.{officeUI,exportedUI}` files
  - `6` synthetic probes (`xml:probe:dtd_internal`, `xml:probe:dtd_unterminated`, `xml:probe:undef_entity`, `xml:probe:depth_limit`, `xml:probe:attr_limit`, `xml:probe:ribbon_2009`)
  - **Total: `118` canonical JSONL rows** (`DocCheckRow { id, status, sha256, count, detail }`).
- **SHA-256 Digest Protocol (`c2_xml.rs:25-114`, `c2_common.rs:125-132`):**
  - `update_str(s)` feeds `s.len()` as 8-byte little-endian `u64` followed by `s`'s UTF-8 bytes.
  - `hash_xml_part`:
    - `Start(el)`: `count += 1`, `b"S"`, `ns ?? ""`, `local`, `attrs.len() as u64 LE`, then per attr: `ns ?? ""`, `local`, `value`.
    - `End(name)`: `count += 1`, `b"E"`, `ns ?? ""`, `local`.
    - `Text(text)`: `count += 1`, `b"T"`, `text`.
    - `Err(err)`: `status = tag`, `detail = tag`, `sha256 = sha256_hex(tag)`, `count = events_before_err`.
  - `hash_ribbon_part`:
    - `Ok(doc)`: recursive DFS over `doc.root`: `count += 1`, `b"R"`, `RibbonKind.debug_name(elem.kind)` (exact bare PascalCase name matching Rust `format!("{:?}", elem.kind)` in `c2_xml.rs:81`; NOT `@derive(Show)`), `id() ?? ""`, `attribute("label") ?? ""`, `attribute("onAction") ?? ""`, `children.len() as u64 LE`, recurse on children.
    - `Err(msg)`: `status = "err:Ribbon"`, `detail = msg`, `sha256 = sha256_hex(msg)`, `count = 0`.
- **Gate Command:** `BLOOD_NO_VERDICT_CACHE=1 ./tools/parity-gate --milestone c2-1` (compares Rust `xml-dump` vs BloodCell `xml-dump` via `parity_driver compare-doc`, requiring `118/118` exact match, `0` diffs, `0` lint findings, `--release` + `--engine vm` green).

---

## 4. Intentional Blood-Native Structural Differences & Future Sync Translation Rules

| Upstream Rust Pattern | BloodCell Equivalent | Rationale & Future Diff Translation Rule |
|---|---|---|
| `quick-xml = "=0.37.5"` (`NsReader`) | Blood first-party `pkg/xml.Scanner` (`source: .Blood`, `caps: []`) + `calc_xml` wrapper | Pure-Blood SIMD scanner with zero FFI. Any upstream `xml.rs` change to event filtering, limits, BOM, CRLF, `<br>`, or entity/namespace handling translates directly to `pkg/calc_xml/xml.blood` (keeping strict `unescape_strict` and first-colon QName splitting). |
| `XmlStr(Cow<'static, str>)` | `XmlStr { priv text: str }` (static literals + 23B SSO) | Eliminates `Cow`/`Deref` ceremony with strictly fewer heap allocations. Any new entry added to `COMMON_NAMESPACES` or `common_local` in Rust maps 1:1 to `xml.blood`. |
| `LiveRibbon` with 5 `RefCell`s + `Cell<u64>` + `AskRibbon<'a> = dyn FnMut` | Plain value `LiveRibbon` (`mut` methods) + `pub trait AskRibbon` taking `mut ribbon: LiveRibbon` | Eliminates `RefCell` panic hazards and `Shared` linearity; any new getter/invalidation/callback rule in `live_ribbon.rs` translates 1:1 into `pkg/calc_xml/live_ribbon.blood`. |
| `RibbonElement::children_of -> impl Iterator` | `nth_child_of` & `for_each_child_of` | Blood `v0.0.27` has no RPIT borrowing iterators; preserves zero-clone child filtering. |
| `src/lib.rs` re-export facade | Flat `namespace calc_xml` | Blood packages share one flat namespace across files; new public items in Rust `lib.rs` simply become `pub` items in their `.blood` file. |
| `namespace` field/method identifier | Raw identifier `r#namespace` (`XmlName.r#namespace`, `XmlNode.r#namespace`, `XmlStr.r#namespace`) | `namespace` is a reserved keyword in Blood `v0.0.27`; raw identifier `r#namespace` preserves 1:1 naming parity with Rust `calc-xml`. |
