# Rust-to-BloodCell Sync Map: `pkg/calc_syntax`

- **BloodCell Package:** `pkg/calc_syntax` (`namespace calc_syntax`, `caps: []`, `deps: [calc_value]`, `test_deps: [verify]`, pure WASM32-clean, zero `unsafe`)
- **Synced Rust `DnaCalc` Commit:** `a9b172f498785559a47d425cad347145cf8f7a57` (`master`, `2027-01-02`; Work Area 1b Wave S1a **S1** `begins_grouping` in `parser.blood`; `0` deltas in `crates/calc-syntax`)
- **Blood Toolchain:** `v0.0.30`
- **Status:** Approved, Implemented (Chunk 1), & Verified Synced at `a9b172f4`.
- **Sync Command for Future Updates:**
  ```bash
  git -C "$DNACALC_ROOT" log a9b172f498785559a47d425cad347145cf8f7a57..HEAD -- \
    crates/calc-syntax/ \
    crates/calc-fml/src/syntax/ \
    crates/calc-func/src/ported/address_name_classes.rs \
    crates/calc-func/src/ported/address.rs
  ```

---

## 1. File-to-File Mapping

`pkg/calc_syntax` imports `calc_value.WorksheetErrorCode`, `calc_value.is_combining_mark`, `calc_value.MAX_ROWS`, and `calc_value.MAX_COLUMNS` directly from `pkg/calc_value`, and co-locates `name_classes.blood` and `a1_column` so there is zero dependency cycle with `pkg/calc_func`.

| Rust `DnaCalc` File | BloodCell `pkg/calc_syntax` File | Notes / Structural Differences |
|---|---|---|
| `crates/calc-syntax/Cargo.toml` | `pkg/calc_syntax/package.blood` | `caps: []`, `deps: [Dep { name: "calc_value", caps: [] }]`, `test_deps: [Dep { name: "verify", source: .Blood }]`. |
| `crates/calc-syntax/src/lib.rs` | `pkg/calc_syntax/dialect.blood` | `FormulaForm`, `TemplatePlacement`, `SemanticTemplateKey` (`normalized_ir: str`). |
| `crates/calc-syntax/src/view_id.rs` | `pkg/calc_syntax/view_id.blood` | `Uuid128 { hi: u64, lo: u64 }`, `AnchorId`, `DocId`, `NoteId`, `InvalidId`, UUID parse & `8-4-4-4-12` format (no `u128` in Blood `0.0.25`). |
| `crates/calc-func/src/ported/address_name_classes.rs` + `address.rs:17-39, 104-110` | `pkg/calc_syntax/name_classes.blood` | Extracted pure Excel build 20430/CV2 `NAME_START` (437 ranges) & `NAME_CONTINUE` (416 ranges) + `address_name_character` + `name_character` so `calc_syntax` needs no dep on `calc_func` (re-used by `calc_func` & `calc_fml` later). |
| `crates/calc-fml/src/syntax/token.rs` | `pkg/calc_syntax/token.blood` | `TextSpan` (`u64` UTF-16 units), `TokenKind` (33 variants), `Trivia`, `Token`, `ERROR_LITERALS` (14 entries), `SyntaxDiagnosticKind` (2 variants), `SyntaxDiagnostic`. |
| `crates/calc-fml/src/syntax/lexer.rs` | `pkg/calc_syntax/lexer.blood` | `lex(input: str) -> Vec<Token>`, `lex_chars(chars: [u32]) -> Vec<RawToken>`, `quoted_text_is_closed`, `consume_quoted`, `consume_number_literal`, `consume_error_literal`, `consume_balanced_bracket_group`, `is_bracket_escape`. Calls `calc_value.is_combining_mark` & `name_classes.name_character`. |
| `crates/calc-fml/src/syntax/tree.rs` | `pkg/calc_syntax/tree.blood` | `SyntaxKind` (23 variants), flat arena-indexed `SyntaxTree` (`SyntaxNodeId`, `TokenId`, `SyntaxElement`, `SyntaxNodeData`), lossless `source_text()`, `node_text()`, `tokens()`, `tree_eq()`, plus canonical `shape()` / `expr_shape()` / `node_shape()` helpers. |
| *(BloodCell unparser/formatter)* | `pkg/calc_syntax/unparser.blood` | Lossless `unparse(tree)` and canonical round-trip `format_formula(tree)` (strips superfluous `leading_trivia`, preserves CST `IntersectionExpr` `Whitespace` tokens verbatim, guards all lexer/parser token-boundary merges). |
| `crates/calc-fml/src/syntax/parser.rs` (lines 1–1110+) + `reference/notation.rs:298-302` (`a1_column`) | `pkg/calc_syntax/parser.blood` | `MAX_FUNCTION_NESTING = 64`, `parse_formula(source: str) -> SyntaxTree`, iterative `Rule`/`Step`/`Resume` engine using `SyntaxNodeId` handles, `a1_column` (checked against `calc_value.MAX_COLUMNS = 16_384`) / `column_or_row` / `whole_range` / `at_column_before_sheet`, and **S1** (`f02c1a17e`) `begins_grouping` preventing grouped `=(Sheet1:Sheet3!A1)` from parsing as `SheetSpan3DReferenceExpr`. |
| `crates/calc-fml/src/syntax/mod.rs` | *(namespace `calc_syntax`)* | Blood namespaces share all files in `pkg/calc_syntax/` without a `mod.rs` re-export shim. |
| `crates/calc-fml/src/syntax/parser.rs` (`#[cfg(test)] mod tests`, lines 1111–1839), `crates/calc-fml/tests/acceptance.rs` (`cfml_m1_1__*`, `dc_2mlz__maximum_length`), `view_id` contract tests, & BloodCell `verify` fuzz/regression tests | `pkg/calc_syntax/calc_syntax_tests.blood` | Consolidated single test batch (replacing separate `parser_tests`/`acceptance_tests`/`fuzz_tests`/`view_id_tests` files): 1-to-1 port of all unit & acceptance tests, `pkg/verify` (`verify.compare`, `verify.property`, `std.Tape`) round-trip fuzzing, Rust differential tests, and unparser token-boundary regressions. |

---

## 2. TokenKind Mapping (All 33 Variants)

Exact variant-for-variant mapping from `crates/calc-fml/src/syntax/token.rs:38-105` to `calc_syntax.TokenKind`:

| # | Rust `TokenKind` | BloodCell `TokenKind` | Lexeme / Meaning |
|---|---|---|---|
| 0 | `Equals` | `.Equals` | `=` |
| 1 | `NotEqual` | `.NotEqual` | `<>` |
| 2 | `Less` | `.Less` | `<` |
| 3 | `LessEqual` | `.LessEqual` | `<=` |
| 4 | `Greater` | `.Greater` | `>` |
| 5 | `GreaterEqual` | `.GreaterEqual` | `>=` |
| 6 | `Number` | `.Number` | Numeric literal (incl. decimal & optional signed exponent) |
| 7 | `Identifier` | `.Identifier` | Unquoted name / cell / structured ref `Table[Col]` / R1C1 `R[-1]C[2]` |
| 8 | `ErrorLiteral` | `.ErrorLiteral` | One of 14 `#...` worksheet errors (case-insensitive) |
| 9 | `QuotedIdentifier` | `.QuotedIdentifier` | `'...'` (with `''` escapes; runs to EOF if unterminated) |
| 10 | `BracketedQualifier` | `.BracketedQualifier` | `[...]` + trailing `is_identifier_continue` (`[@Col]`, `[Book.xlsx]Sheet1`) |
| 11 | `StringLiteral` | `.StringLiteral` | `"..."` (with `""` escapes; runs to EOF if unterminated) |
| 12 | `LParen` | `.LParen` | `(` |
| 13 | `RParen` | `.RParen` | `)` |
| 14 | `Comma` | `.Comma` | `,` |
| 15 | `Colon` | `.Colon` | `:` |
| 16 | `Ampersand` | `.Ampersand` | `&` |
| 17 | `Plus` | `.Plus` | `+` |
| 18 | `Minus` | `.Minus` | `-` |
| 19 | `Percent` | `.Percent` | `%` |
| 20 | `Caret` | `.Caret` | `^` |
| 21 | `Star` | `.Star` | `*` |
| 22 | `Slash` | `.Slash` | `/` |
| 23 | `Dot` | `.Dot` | `.` (outside numbers/identifiers; used in trim ranges & unsupported selectors) |
| 24 | `At` | `.At` | `@` |
| 25 | `Hash` | `.Hash` | `#` (when not starting one of the 14 error literals) |
| 26 | `Bang` | `.Bang` | `!` |
| 27 | `LBrace` | `.LBrace` | `{` |
| 28 | `RBrace` | `.RBrace` | `}` |
| 29 | `Semicolon` | `.Semicolon` | `;` |
| 30 | `Whitespace` | `.Whitespace` | Run of ASCII whitespace (`\t`, `\n`, `\x0C`, `\r`, `' '`) |
| 31 | `Unknown` | `.Unknown` | Single unrecognized Unicode scalar |
| 32 | `Eof` | `.Eof` | Zero-width end-of-input marker |

*(Note: Keep variant ordinal order 0..=32 identical to Rust! `calc-fml/src/reference/template.rs:130` encodes `b'A' + kind as u8`, so matching exact ordinal indices ensures Chunk 3 template keys are byte-for-byte identical too!)*

---

## 3. SyntaxKind Mapping (All 23 Variants)

Exact variant-for-variant mapping from `crates/calc-fml/src/syntax/tree.rs:16-76` to `calc_syntax.SyntaxKind`:

| # | Rust `SyntaxKind` | BloodCell `SyntaxKind` | Acceptance `kind_name` | Children Layout |
|---|---|---|---|---|
| 0 | `FormulaRoot` | `.FormulaRoot` | `"Root"` | `[opt Token(=), Node(expr), trailing unexpected Tokens..., Token(Eof)]` |
| 1 | `NumberLiteralExpr` | `.NumberLiteralExpr` | `"Num"` | `[Token(Number)]` |
| 2 | `StringLiteralExpr` | `.StringLiteralExpr` | `"Str"` | `[Token(StringLiteral)]` |
| 3 | `ErrorLiteralExpr` | `.ErrorLiteralExpr` | `"Err"` | `[Token(ErrorLiteral)]` |
| 4 | `ArrayLiteralExpr` | `.ArrayLiteralExpr` | `"Array"` | `[Token({), (Node(elem), Token(,|;))*, Token(})]` |
| 5 | `IdentifierExpr` | `.IdentifierExpr` | `"Id"` | `[Token(Identifier \| BracketedQualifier)]` |
| 6 | `QuotedIdentifierExpr` | `.QuotedIdentifierExpr` | `"QuotedId"` | `[Token(QuotedIdentifier)]` |
| 7 | `QualifiedReferenceExpr` | `.QualifiedReferenceExpr` | `"Qualified"` | `[Token(name), Token(!), Node(target)]` OR `[Token(#REF!), Node(target)]` |
| 8 | `SheetSpan3DReferenceExpr` | `.SheetSpan3DReferenceExpr` | `"SheetSpan"` | `[Token(first), Token(:), Token(last), Token(!), Node(target)]` |
| 9 | `CallExpr` | `.CallExpr` | `"Call"` | `[Token(Identifier), Node(ArgumentList)]` |
| 10 | `InvokeExpr` | `.InvokeExpr` | `"Invoke"` | `[Node(callee), Node(ArgumentList)]` |
| 11 | `ArgumentList` | `.ArgumentList` | `"Args"` | `[Token((), (Node(arg \| OmittedArgExpr), Token(,))*, Token())] ` |
| 12 | `BinaryExpr` | `.BinaryExpr` | `"Binary"` | `[Node(left), Token(op), Node(right)]` |
| 13 | `PrefixExpr` | `.PrefixExpr` | `"Prefix"` | `[Token(+ \| - \| @), Node(operand)]` |
| 14 | `PostfixExpr` | `.PostfixExpr` | `"Postfix"` | `[Node(operand), Token(% \| #)]` |
| 15 | `GroupingExpr` | `.GroupingExpr` | `"Group"` | `[Token((), Node(expr), Token())]` |
| 16 | `RangeExpr` | `.RangeExpr` | `"Range"` | `[Node(left), Token(:), Node(right)]` |
| 17 | `TrimRangeExpr` | `.TrimRangeExpr` | `"TrimRange"` | `[Node(left), Token(.\|:){2..=3}, Node(right)]` |
| 18 | `IntersectionExpr` | `.IntersectionExpr` | `"Intersect"` | `[Node(left), Token(Whitespace)+, Node(right)]` |
| 19 | `UnionExpr` | `.UnionExpr` | `"Union"` | `[Node(left), Token(,), Node(right)]` |
| 20 | `OmittedArgExpr` | `.OmittedArgExpr` | `"Omitted"` | `[]` (empty node at `insertion_point()`) |
| 21 | `MissingExpr` | `.MissingExpr` | `"Missing"` | `[]` (at EOF) OR `[Token(unexpected)]` |
| 22 | `UnsupportedExpr` | `.UnsupportedExpr` | `"Unsupported"` | `[opt Node(before), Token(selector)+, opt Node(after)]` |

---

## 4. Diagnostic, API & Entry-Point Mapping

| Rust API | BloodCell `calc_syntax` API | Exact Semantics |
|---|---|---|
| `SyntaxDiagnosticKind::{Message, UnsupportedSyntax}` | `SyntaxDiagnosticKind { Message, UnsupportedSyntax }` | Exact 2 variants |
| `SyntaxDiagnostic { message, span, kind }` | `SyntaxDiagnostic { message: str, span: TextSpan, kind: SyntaxDiagnosticKind }` | Exact diagnostic message strings (matching Rust verbatim) |
| `lex(input: &str) -> Vec<Token>` | `pub fn lex(input: str) -> Vec<Token>` | Ends with `TokenKind.Eof` at `(utf16_len, 0)` |
| `lex_chars(chars: &[char]) -> Vec<(TokenKind, usize, usize)>` | `pub fn lex_chars(chars: [u32]) -> Vec<RawToken>` | Shared core loop (used by `template_key` in Chunk 3!) |
| `parse_formula(source: &str) -> SyntaxTree` | `pub fn parse_formula(source: str) -> SyntaxTree` | Always returns lossless `SyntaxTree` + `diagnostics` |
| `SyntaxTree::root(&self) -> &SyntaxNode` | `tree.root_id() -> SyntaxNodeId` + `tree.node_view(id)` | Flat arena root node access |
| `SyntaxTree::expression(&self) -> Option<&SyntaxNode>` | `tree.expression_id() -> Option<SyntaxNodeId>` | First child node of `FormulaRoot` |
| `SyntaxTree::diagnostics(&self) -> &[SyntaxDiagnostic]` | `tree.diagnostics_view() -> [SyntaxDiagnostic]` | All lex/parse diagnostics in emission order |
| `SyntaxTree::tokens(&self) -> Vec<&Token>` | `tree.token_ids() -> Vec<TokenId>` / `tree.token_view(id)` | Iterative pre-order leaf token listing |
| `SyntaxTree::source_text(&self) -> String` | `tree.source_text() -> str` / `unparse(tree)` | Lossless unparser (all trivia + tokens, exact round-trip) |
| `SyntaxNode::text(&self) -> String` | `tree.node_text(id: SyntaxNodeId) -> str` | Node text (leading trivia of first token omitted) |
| `Token::error_code(&self) -> Option<WorksheetErrorCode>` | `token.error_code() -> Option<calc_value.WorksheetErrorCode>` | Case-insensitive lookup in 14 `ERROR_LITERALS` |
| `Token::full_span(&self) -> TextSpan` | `token.full_span() -> TextSpan` | Includes `leading_trivia[0].span.start` |
| `calc_func::name_character(ch, initial)` | `calc_syntax.name_character(ch: u32, initial: bool) -> bool` | Excel build 20430/CV2 UTF-16 name classes |
| `reference::notation::a1_column(text)` | `calc_syntax.a1_column(text: str) -> bool` | ASCII letters `1..=16_384` (`calc_value.MAX_COLUMNS`), no `$` |
| `AnchorId`/`DocId`/`NoteId` (`FromStr`, `Display`) | `AnchorId.parse(s)` / `id.to_uuid_str()` (same for `DocId`, `NoteId`) | 128-bit nonzero UUID `8-4-4-4-12` lowercase hex |
| *(New in BloodCell)* `shape(tree, id) -> str` | `SyntaxTree.node_shape(tree, id)` / `SyntaxTree.shape(tree)` / `SyntaxTree.expr_shape(tree)` / `format_formula(tree)` | Canonical S-expression matching Rust `parser.rs:1499` / `acceptance.rs:379` for differential comparison + canonical round-trip formatter |

---

## 5. Unit & Acceptance Test Mapping

| Rust Test (`file:line`) | BloodCell Test File | Cases Covered |
|---|---|---|
| `parser.rs:1133` `root_kinds_and_diagnostic_counts` | `calc_syntax_tests.blood` | 56 formulas (Unicode, `_xlfn.`/`_xlpm.`/`_xlop.`/`_xlws.`, surrogate `😀`, `¬`, `#REF!` intersections, 3D spans, bracketed workbooks, spaced colons) |
| `parser.rs:1235` `space_before_call_is_an_intersection_without_the_catalogue` | `calc_syntax_tests.blood` | `=SUM (A1)` -> `IntersectionExpr`, 0 diags |
| `parser.rs:1244` `whitespace_around_a_range_colon_is_a_range_without_a_diagnostic` | `calc_syntax_tests.blood` | 9 spaced-colon formulas -> `RangeExpr`, 0 diags, no `IntersectionExpr` |
| `parser.rs:1268` `intersections_chain_inside_an_argument_list` | `calc_syntax_tests.blood` | `=SUM(A1:C3 B1:B5 A2:C2)` left-nested `IntersectionExpr` |
| `parser.rs:1283` `non_ascii_names_lex_as_one_identifier_each` | `calc_syntax_tests.blood` | 9 Unicode scripts + combining marks + `a\b`, `a?b` |
| `parser.rs:1335` `sheet_spans_claim_their_colon_only_before_a_bang` | `calc_syntax_tests.blood` | 3D spans, `='My Sheet':Sheet3!A1`, negative `=Sheet1:'Q2 Data'!A1` |
| `parser.rs:1408` `token_kinds_and_unbalanced_nesting` | `calc_syntax_tests.blood` | `_xlfn.*` tokens, 16-deep unbalanced parens, Unicode quotes/brackets |
| `parser.rs:1528` `trim_references_parse_as_trim_ranges` | `calc_syntax_tests.blood` | 7 trim forms + 3 non-trim dotted/decimal controls + `=SUM(A1 :.B10)` recorded limit |
| `parser.rs:1610` `qualified_range_ends_are_two_qualified_references` | `calc_syntax_tests.blood` | 6 qualified-end ranges incl. `Sheet1!E:E:Sheet1!E:E` & `E:E:Sheet1!E:E` |
| `parser.rs:1652` `deleted_sheet_ref_qualifies_a_reference` | `calc_syntax_tests.blood` | 8 `#REF!` forms + `#DIV/0!A1` negative control |
| `parser.rs:1729` `whitespace_is_the_leading_trivia_of_the_next_token` | `calc_syntax_tests.blood` | `=SUM( A1 ) ` exact trivia attachment incl. `Eof` |
| `parser.rs:1755` `editor_inputs_reprint_and_keep_their_tokens` | `calc_syntax_tests.blood` | 20 incomplete/editor inputs, leading trivia, trailing tokens, multi-space intersections |
| `acceptance.rs:543` `cfml_m1_1__lossless_roundtrip` | `calc_syntax_tests.blood` | `WELL_FORMED` (32), `INCOMPLETE` (14), `TRIM_REFERENCES` (3), UTF-16 tiling invariant, emoji offsets, all 14 error literals (upper+lower), full token/syntax kind coverage |
| `acceptance.rs:796` `cfml_m1_1__tree_syntax_rejected` | `calc_syntax_tests.blood` | `TREE_SYNTAX` (12) + `EXCEL_NEIGHBOURS` (7) |
| `acceptance.rs:2930` `dc_2mlz__maximum_length` (syntax subset) | `calc_syntax_tests.blood` | 11 max-length 8,192-char deep formulas (depth up to 8,191) + 64 vs 65 nested `IF`s + 64 vs 65 `InvokeExpr`s |
| `crates/calc-skin/tests/contract.rs:47` (`view_id` UUID round-trip) | `calc_syntax_tests.blood` | `AnchorId`/`DocId`/`NoteId` parse/format, nonzero check, malformed rejection |
| *(New)* Differential, Round-Trip Fuzz & Unparser Regressions | `calc_syntax_tests.blood` + `parity-driver-rust parse` | `pkg/verify` `verify.compare` & `(seed, mut t: std.Tape)` round-trip + Rust differential fuzzing (0 diffs) + `format_formula` trailing-dot / intersection-whitespace / token-boundary regression suites |
