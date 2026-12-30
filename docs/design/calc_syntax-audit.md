# Pre-Code Complication Audit: `pkg/calc_syntax`

- **Synced Rust `DnaCalc` Commit:** `487f6c21b10b0bd94f058cc0533047cc2b9bef87` (`master`, `2026-12-29T23:42:59+02:00`; `0` upstream commits across `crates/calc-syntax` & `crates/calc-fml/src/syntax/` since `77ec2d12` / `278a68fb`)
- **Blood Toolchain:** `v0.0.25` (verified against `/home/antigravity/.blood/toolchains/v0.0.25/share/skill/{std.sig,pkg.sig}`)
- **Target BloodCell Package:** `pkg/calc_syntax` (`caps: []`, pure WASM32-clean, zero `unsafe`, `deps: [calc_value]`, `test_deps: [verify]`)
- **Status:** Approved, Implemented (Chunk 1), & Verified Synced at `487f6c21` (`0` upstream deltas in `278a68fb..487f6c21`).
- **Audited Rust Sources:**
  - `$DNACALC_ROOT/crates/calc-syntax/src/{lib.rs,view_id.rs}`
  - `$DNACALC_ROOT/crates/calc-fml/CONTRACT.md`
  - `$DNACALC_ROOT/crates/calc-fml/src/syntax/{mod.rs,token.rs,lexer.rs,tree.rs,parser.rs}`
  - `$DNACALC_ROOT/crates/calc-func/src/ported/{address.rs,address_name_classes.rs}` (lexer dependency: `name_character`, `NAME_START`/`NAME_CONTINUE`)
  - `$DNACALC_ROOT/crates/calc-fml/src/reference/notation.rs` (parser dependency: `a1_column`, `MAX_ROWS`, `MAX_COLUMNS`)
  - `$DNACALC_ROOT/crates/calc-fml/tests/acceptance.rs` (`cfml_m1_1__lossless_roundtrip`, `cfml_m1_1__tree_syntax_rejected`, `dc_2mlz__maximum_length`)

---

## Executive Summary

`calc_syntax` combines Rust's small `calc-syntax` identity crate (dialect enums, `SemanticTemplateKey`, and 128-bit persisted view UUIDs) with `calc-fml/src/syntax/` (the complete lossless Excel formula lexer, concrete syntax tree, and iterative parser).

`pkg/calc_syntax` depends **only** on `pkg/calc_value` (importing `calc_value.WorksheetErrorCode`, `calc_value.is_combining_mark`, `calc_value.MAX_ROWS`, and `calc_value.MAX_COLUMNS`), with `caps: []` and `test_deps: [Dep { name: "verify", source: .Blood }]`. Two cross-crate dependency boundaries in Rust `DnaCalc` are explicitly resolved up front in BloodCell:
1. **`name_character` & `address_name_classes`:** In Rust, `calc-fml/src/syntax/lexer.rs:255,263` calls `calc_func::name_character(ch, initial)`, which reads 437 `NAME_START` and 416 `NAME_CONTINUE` UTF-16 BMP ranges in `crates/calc-func/src/ported/address_name_classes.rs`. Because BloodCell builds `calc_syntax` in Chunk 1 *before* `calc_func` (Chunk 2) and enforces an acyclic stack (`calc_value -> calc_syntax -> calc_func -> calc_fml`), `pkg/calc_syntax` MUST own `name_classes.blood` (`NAME_START`, `NAME_CONTINUE`, `address_name_character`, `name_character`) as the single source of truth; `calc_func` (`ADDRESS`) and `calc_fml` (`compile::declarable`) will import it directly in Chunks 2–3 with zero circularity.
2. **`a1_column` for whole-column/row range disambiguation:** In Rust, `calc-fml/src/syntax/parser.rs:173` calls `crate::reference::a1_column(name)` (checking 1–3 ASCII letters representing column `1..=16_384`, no `$`). `pkg/calc_syntax` co-locates this pure 10-line helper directly against `calc_value.MAX_COLUMNS` (`16_384`).

**Critical Stale-Doc-Comment Trap in Rust Upstream:**
`mod.rs:6-10`, `token.rs:255`, `tree.rs:70`, and `parser.rs:562-563` still contain outdated comments claiming trim references (`A1.:B10`, `A1:.B10`, `A1.:.B10`) emit `UnsupportedExpr` + `UnsupportedSyntax`. The **actual live code** (`parser.rs:565-577`, `364-370`, `1528-1604`, and `acceptance.rs:424-437, 601-610`) parses trim references into **`SyntaxKind::TrimRangeExpr`** with **zero diagnostics**. BloodCell MUST match the live code and tests, never the stale comments.

---

## Classification Matrix

Every non-trivial mechanism is classified into one of three buckets:
- **Bucket 1 — Essential Excel Invariant:** Observable syntax, tokenization, precedence, error-literal, limit, or lossless round-trip rule. Must be preserved 100% identically.
- **Bucket 2 — Real Invariant, Upgradeable in Blood:** Must preserve the exact observable invariant, using a cleaner/faster Blood `0.0.25`-native mechanism.
- **Bucket 3 — Accidental Rust Ceremony:** Rust-specific plumbing or borrow-checker boilerplate that can be eliminated with proof that no Excel behavior depends on it.

---

### Bucket 1 — Essential Excel Invariants (Preserve 100% Intact)

#### 1.1 Lossless Concrete Syntax Tree & UTF-16 Code-Unit Spans
- **Source:** `token.rs:1-33, 115-211`, `tree.rs:1-10, 187-315`, `acceptance.rs:289-375`.
- **Invariant:**
  - Every input character lands in **exactly one** token or trivia item. Concatenating every token's `leading_trivia` + `token.text()` in tree order (including the terminal `Eof` token whose leading trivia holds any trailing whitespace) reproduces the exact input string verbatim (`tree.source_text() == input`), even for malformed, incomplete, or empty inputs.
  - All `TextSpan { start, len }` offsets are measured in **UTF-16 code units** (NOT UTF-8 bytes, NOT Unicode scalar counts): BMP characters (`<= U+FFFF`) advance offset by `1`; non-BMP supplementary characters (`>= U+10000`, e.g., `U+1F600` emoji `😀`) advance offset by **`2`**. Verified by `acceptance.rs:638-665` (`="😀x"&売上&Größe`: `&` starts at UTF-16 offset `6`, `"😀x"` has span `(1, 5)`).
  - `Token.span` excludes leading trivia; `Token.full_span()` spans from first leading trivia start (if any) to `span.end()`.
  - `SyntaxNode.span` spans from first child's `.span().start` to last child's `.span().end()` (leading trivia of the node's first token excluded).
  - `SyntaxNode.text()` reprints the node's tokens with leading trivia for every token *except the first* (`tree.rs:243-254`).
  - `SyntaxTree.source_text()` reprints all tokens including leading trivia of the *first* token and the trailing `Eof` token (`tree.rs:305-314`).
  - Missing tokens (`Token::missing(kind, at)`) have `text == ""`, `len == 0`, `is_missing == true`, `leading_trivia == []`, placed at `insertion_point()` (the start of `pending_trivia[0]` if any, else `current().span().start`) so spans are monotonically non-decreasing across the entire tree (`parser.rs:959-966`, `acceptance.rs:299-345`).

#### 1.2 Exact Operator Precedence & Associativity (12 Tiers)
- **Source:** `parser.rs:5-7, 180-195, 249-295, 300-478, 483-676`.
- **Invariant (loosest to tightest):**

| Tier | Construct | Operators / Forms | Associativity | AST Node | Notes / Excel Traps |
|---|---|---|---|---|---|
| 0 (loosest) | Comparison | `=`, `<>`, `<`, `<=`, `>`, `>=` | Left | `BinaryExpr` | `binary_level = 0` |
| 1 | Concatenation | `&` | Left | `BinaryExpr` | `binary_level = 1` (`1&2=3` -> `(1&2)=3`) |
| 2 | Additive | `+`, `-` | Left | `BinaryExpr` | `binary_level = 2` |
| 3 | Multiplicative | `*`, `/` | Left | `BinaryExpr` | `binary_level = 3` |
| 4 | Exponentiation | `^` | **LEFT** | `BinaryExpr` | `binary_level = 4`! **CRITICAL:** `2^3^2` = `(2^3)^2` = `64`, NOT `2^(3^2)`! |
| 5 | Postfix percent | `%` (chained `1%%`) | Left (postfix loop) | `PostfixExpr` | **CRITICAL:** Binds *looser* than prefix `+`/`-` (`-2%` -> `(-2)%`, `parser.rs:463-478`), *tighter* than `^` (`50%^2` -> `(50%)^2`, `acceptance.rs:445`)! |
| 6 | Prefix sign | `+`, `-` (chained `--1`) | Right (prefix stack) | `PrefixExpr` | **CRITICAL:** Binds *tighter* than `^` (`-2^2` -> `(-2)^2` = `4`, `acceptance.rs:444`) and *looser* than reference ops (`-A1:B2` -> `-(A1:B2)`, `acceptance.rs:448`; `-A1,B2` -> `-(A1,B2)` when `allow_union_comma=true`). |
| 7 | Reference union | `,` (ONLY when `allow_union_comma == true`) | Left | `UnionExpr` | Active at formula root and inside `(...)`; **disabled** inside `ArgumentList` and `ArrayLiteralExpr`! |
| 8 | Reference intersection | ASCII whitespace between two reference-starting operands | Left | `IntersectionExpr` | Whitespace tokens are **direct children** of `IntersectionExpr`, NOT trivia (`parser.rs:505-525, 1054-1061`). |
| 9 | Reference range / trim | `:`, `.:`, `:.`, `.:.` | Left (with whole-col/row lookahead) | `RangeExpr` / `TrimRangeExpr` | Whitespace around `:` is accepted as a range without diagnostic (`A1 : A3`, `parser.rs:511-518, 1244-1263`), adopting whitespace as trivia. |
| 10 | Prefix implicit intersection | `@` (chained `@@A1`), plus `@` before `+`/`-` | Right | `PrefixExpr` | **CRITICAL (`SignedAt`, `parser.rs:537-548`):** `@-A2:A3` parses as `@(-(A2:A3))`, `@--A2:A3` as `@(-(-(A2:A3)))`, while `-@A2:A3` parses as `-(@(A2:A3))`! Measured Excel 16.0.20625! |
| 11 (tightest) | Postfix spill / invoke / member | `#`, `(args)`, `.sel` (unsupported) | Left (loop) | `PostfixExpr` / `InvokeExpr` / `UnsupportedExpr` | `@A1:A3#` -> `@(A1:(A3#))` (`acceptance.rs:490`); `LAMBDA(x,x+1)(2)` -> `InvokeExpr`. |
| 12 (atoms) | Primaries & sheet qualifiers | Literals, names, `'quoted'`, `[bracketed]`, `Sheet!`, `S1:S3!`, `#REF!`, `Name(args)`, `(expr)`, `{arr}` | Right (qualifiers wrap target) | Primary / `QualifiedReferenceExpr` / `SheetSpan3DReferenceExpr` / `CallExpr` / `GroupingExpr` / `ArrayLiteralExpr` | Qualifiers loop outermost-first (`qualify` reverses). |

#### 1.3 Lexer Quoting, Escaping, Numbers, Errors & Character Classes
- **Source:** `lexer.rs:41-299`, `token.rs:213-244`, `address.rs:17-39, 104-110`, `address_name_classes.rs:1-863`.
- **Invariants:**
  1. **ASCII whitespace ONLY (`lexer.rs:117-122`):** Exact 5 Rust `char::is_ascii_whitespace()` code points: `U+0009` (`\t`), `U+000A` (`\n`), `U+000C` (`\x0C`), `U+000D` (`\r`), `U+0020` (`' '`). Never `\x0B` (VT) or non-ASCII Unicode whitespace (`U+00A0`, etc.). Consecutive ASCII whitespace merges into one `TokenKind::Whitespace`.
  2. **14 Error Literals (`token.rs:228-243`, `lexer.rs:90-96, 196-208`):** Matched at `#` in **exact priority order**, ASCII case-insensitive (`eq_ignore_ascii_case`):
     `#GETTING_DATA`, `#BLOCKED!`, `#CONNECT!`, `#FIELD!`, `#SPILL!`, `#VALUE!`, `#DIV/0!`, `#NAME?`, `#CALC!`, `#BUSY!`, `#NULL!`, `#REF!`, `#NUM!`, `#N/A`.
     If none matches at `#`, emits `TokenKind::Hash` (length 1).
     - Note: Every one of the 14 `calc_value.WorksheetErrorCode` variants is lexed here (including dynamic/connected errors like `#SPILL!`, `#CALC!`; refusing entry of newer errors happens later in `calc_fml/src/eval/entry.rs`, NOT in `calc_syntax`!).
  3. **String literals (`"..."`) & quoted identifiers (`'...'`) (`lexer.rs:101-108, 161-194`):**
     - Doubled quote (`""` inside `"..."`, `''` inside `'...'`) is an escaped quote and stays inside the token.
     - Unterminated quoted text runs to EOF as a single `StringLiteral` / `QuotedIdentifier` token; `Parser::bump()` checks `quoted_text_is_closed` and emits `"unterminated string literal"` or `"unterminated quoted name"` spanning that token.
  4. **Balanced bracket groups & structured refs (`lexer.rs:109-116, 142-145, 266-298`):**
     - Inside `[...]`, `'` escapes ONLY the next `#`, `[`, `]`, `@`, or `'` (`is_bracket_escape`), advancing by 2 chars without altering nesting depth.
     - `[` increments depth; `]` decrements depth (`saturating_sub(1)`); stops when `depth == 0` (or EOF if unbalanced — lexer does not fail).
     - Leading `[` produces `TokenKind::BracketedQualifier` AND immediately absorbs trailing `is_identifier_continue` characters (`[Book.xlsx]Übersicht` -> single `BracketedQualifier`; `[@金額]` -> single `BracketedQualifier`).
     - Inside an `Identifier`, encountering `[` calls `consume_balanced_bracket_group` and continues the same `Identifier` loop (`Umsatz[Betrag]`, `Table[[#Headers],[Col]]`, `R[-2]C[1]` -> single `Identifier` token!). This makes the lexer seamlessly support both **structured table references** AND **R1C1 relative offsets** (`R[-2]C[1]`) without notation-specific lexer modes!
  5. **Numeric literals & trim-range disambiguation (`lexer.rs:80-88, 123-126, 214-248`):**
     - Starts with ASCII digit `0..=9`, OR with `.` followed by an ASCII digit **UNLESS** preceded immediately by `:` (`1:.3` must lex `.` as `TokenKind::Dot`, NEVER as `.3`!).
     - After integer digits, consumes `.` and fraction digits **ONLY IF** next char after `.` is NOT `:` (`1.:3` must lex `1` then `.` then `:` then `3`, NEVER `1.` as a number!).
     - Exponent: if `saw_digits` and `E`/`e`, optionally `+`/`-`, followed by **at least one ASCII digit**; otherwise rolls back `index = exponent_start` (so `1e` lexes as `Number("1")`, `Identifier("e")`).
  6. **Identifier character classes (`lexer.rs:127-149, 250-264`, `address.rs:17-39, 104-110`, `address_name_classes.rs`):**
     - `is_identifier_start(ch)`: `ch == '$' || name_character(ch, true)`.
     - `is_identifier_continue(ch)`: `ch == '$' || calc_value.is_combining_mark(ch) || name_character(ch, false)`.
     - `name_character(ch, initial)`: encodes `ch` to 1 or 2 UTF-16 code units; every unit must satisfy `address_name_character(unit, initial && idx == 0)`:
       - `< 128`: ASCII alpha, `_`, `\`; and if `!initial`: ASCII digit, `.`, `?`.
       - `128..256`: `0xA1 | 0xA4 | 0xA7 | 0xA8 | 0xAA | 0xAD | 0xAF..=0xBA | 0xBC..=0xFF` (includes `×`, `÷`, `¡`, `¤`, `°`, `¼`, letters; excludes `¬` `0xAC`, `¢`, `£`, `©`, `®`, `»`).
       - `0xD800..=0xDFFF` (UTF-16 surrogates, so non-BMP characters like `😀` `U+1F600` or CJK Ext B `𠀀` `U+20000` are valid identifiers!): `!initial || unit <= 0xDBFF`.
       - Otherwise binary search on `NAME_START` (437 ranges) / `NAME_CONTINUE` (416 ranges) from Excel build 20430/CV2.
     - **Identifier termination before `.` (`lexer.rs:133-137`):** Inside an identifier, if `chars[index] == '.'` and `chars[index + 1]` is one of `'@' | '*' | '[' | ':'`, break immediately so `.` is lexed as `TokenKind::Dot`! This keeps `Base.Value`, `_xlfn._xlws.FILTER`, `STDEV.P` as single `Identifier`s while splitting `A1.:B10`, `Base.@CHILDREN`, `Base.*`, `Base.[x]` cleanly.

#### 1.4 Whitespace Intersection & Spaced-Colon Recovery Rules
- **Source:** `parser.rs:502-525, 647-654, 993-1006, 1052-1061, 1235-1279, 1587-1604`.
- **Invariants:**
  - After a `Rule::Range` operand, `parse_intersection` greedily captures all contiguous `TokenKind::Whitespace` tokens:
    1. If next token is `TokenKind::Colon` (`A1 : A3`, `A1 :A3`, `SUM( a1 : a2 )`): adopts pre-colon whitespace AND post-colon whitespace as `pending_trivia` (NOT intersection!), builds a `RangeExpr` with **zero diagnostics**, and continues `parse_range_tail` then returns to `parse_intersection`!
       - **Recorded Edge Case (`parser.rs:1588-1603`):** `=SUM(A1 :.B10)` hits `self.at(TokenKind::Colon)` -> consumes `:`, adopts pre-colon space, then `Postfix` sees `.` which fails as `"unexpected token Dot"` (NOT `TrimRangeExpr`, NOT `UnsupportedSyntax`). Must preserve this exact behavior!
    2. Else if `starts_reference_expr()` is true — exact 9 token kinds: `Identifier`, `QuotedIdentifier`, `BracketedQualifier`, `Number`, `At`, `Dot`, `LParen`, `LBrace`, `ErrorLiteral`: builds `IntersectionExpr` with the whitespace tokens as direct `SyntaxChild::Token` children and parses right operand via `Rule::Range`.
       - Note: `=SUM (A1)` parses as `IntersectionExpr` (`SUM`, ` `, `(A1)`) with 0 diagnostics (`parser.rs:1235-1240`); rejecting `SUM (A1)` belongs to `calc_fml/src/eval/entry.rs`!
       - Note: `=A4:A9 #REF!` and `=#REF! #REF!` parse as `IntersectionExpr` because `ErrorLiteral` is in `starts_reference_expr()`!
    3. Else: rewinds `self.index = before_whitespace` so the outer caller consumes the whitespace as normal leading trivia.

#### 1.5 Whole-Column / Whole-Row Range Disambiguation, 3D Sheet Spans & `#REF!` Deleted-Sheet Qualifiers
- **Source:** `parser.rs:140-178, 352-363, 583-637, 761-828, 880-894, 984-991, 1075-1109, 1335-1401, 1610-1705`.
- **Invariants:**
  1. **3D Sheet Spans (`Sheet1:Sheet3!A1`, `'My Sheet':Sheet3!A1`):**
     - Only triggered when `!qualifier_target` (never after a preceding `!`), first token is `Identifier | QuotedIdentifier`, and `at_sheet_span_tail()` matches `[Colon, Identifier, Bang]` (skipping whitespace).
     - **Important asymmetry (`parser.rs:985, 1394-1400`):** Only an **unquoted** last sheet (`TokenKind::Identifier`) triggers `SheetSpan3DReferenceExpr`; `Sheet1:'Q2 Data'!A1` does NOT become a `SheetSpan3DReferenceExpr`!
     - Because `!qualifier_target` guards subsequent qualifiers, `Sheet1!A1:Sheet1!B2` parses as `RangeExpr(QualifiedReferenceExpr(Sheet1!A1), :, QualifiedReferenceExpr(Sheet1!B2))` (`parser.rs:1610-1646`).
  2. **Deleted-sheet `#REF!` qualifier (`parser.rs:778-794, 1652-1705`):**
     - When `TokenKind::ErrorLiteral` has `error_code() == Some(calc_value.WorksheetErrorCode.Ref)` (case-insensitive `#REF!` / `#ref!`) AND the immediately following token (no `skip_whitespace` before checking!) is `Identifier`, `Number`, or another `#REF!` `ErrorLiteral`: pushes `Qualifier::DeletedSheet(error)` and loops to parse the target operand!
     - The resulting `QualifiedReferenceExpr` has 2 children `[Token(#REF!), Node(target)]` (NO separate `Bang` token, because `#REF!` already contains `!`).
     - Any other error literal (`#DIV/0!A1`) stays `ErrorLiteralExpr(#DIV/0!)` and `A1` becomes an unexpected trailing token diagnostic.
  3. **Whole-column/row chained ranges (`dc-qm205`, `parser.rs:156-178, 352-363, 583-637, 1624-1631`):**
     - `E:E:Sheet1!E:E` must parse as `RangeExpr(RangeExpr(E, :, E), :, RangeExpr(Qualified(Sheet1!E), :, E))`!
     - Two lookahead rules achieve this:
       - `at_column_before_sheet()` (`parser.rs:583, 597-608`): after `left` is a column and `:`, if next token is an A1 column (`1..=16_384`, no `$`) followed by `: Identifier !`, claim just that column as the right end of `E:E` so the following `:Sheet1!E:E` is not mis-parsed as a sheet span `E:Sheet1!`.
       - `whole_range(node)` (`parser.rs:353, 612-637`): on `Resume::RangeRight`, if `left` was NOT a bare column/row, and `node` is a `QualifiedReferenceExpr | SheetSpan3DReferenceExpr` ending in a column/row, and `: <matching col/row>` immediately follows (with token at `index+2` NOT in `Bang | LParen | Dot | Hash`), greedily pair `node` with `: <last>` into a right-hand `RangeExpr` before building the outer `RangeExpr`.

#### 1.6 Trim Ranges (`TrimRangeExpr`) vs Unsupported Selectors (`UnsupportedExpr`)
- **Source:** `parser.rs:549-556, 565-577, 639-645, 670-759`, `acceptance.rs:424-437, 747-870`.
- **Invariants:**
  - `at_trim_range_operator()`: `(at(Dot) && next == Colon) || (at(Colon) && next == Dot)` with NO whitespace between `.` and `:`. Consumes optional `.`, `:`, optional `.` (producing 2 or 3 operator tokens: `[., :]`, `[:, .]`, or `[., :, .]`), skips whitespace, parses `Rule::Postfix`, wraps in `SyntaxKind::TrimRangeExpr` with **0 diagnostics**.
  - Leading `^` (`^`, `^^`, `^.Value`, `^^.Total*2`), leading `.` (`.Children`, `.@Kids`, `. @ Kids`), and postfix `.` when not `at_trim_range_operator()` (`Base.@CHILDREN`, `Base.*`, `(A1).Value`, `Base.[x]`) produce `SyntaxKind::UnsupportedExpr` + exactly ONE `SyntaxDiagnosticKind::UnsupportedSyntax` spanning the selector tokens (while keeping any preceding operand as a structured child node).

#### 1.7 Parser Limits & Deep-Nesting Guarantees
- **Source:** `parser.rs:26-31, 665-668, 815-818, 861-875`, `acceptance.rs:2848-3186`, `calc-value/src/grid.rs:10-13, 179-181`.
- **Invariants:**
  - **`MAX_FUNCTION_NESTING = 64`:** Both `CallExpr` (`SUM(...)`) and `InvokeExpr` (`(f)(...)`) increment `call_depth` on entry (`enter_call`) and decrement on exit. A diagnostic is emitted **only** when `call_depth == 65` (so 65+ nested calls produce ONE nesting diagnostic at the 65th callee's span, with exact message `"more than 64 nested levels of functions: this call is level 65, and Excel's documentation limits a formula to 64 nested levels of functions"`). Parentheses, binary operators, prefix/postfix chains, and array literals do NOT increment `call_depth`.
  - **Excel 8,192 UTF-16 char formulas (depth up to 8,191 nodes):** `=1+1+...+1` (depth 4,096), `=(((...1...)))` (depth 4,096), `=---...-1` (depth 8,191), `=@@@...A1` (depth 8,190), `=S!S!...A10` (depth 4,095), `={{{...1...}}}` (depth 4,096) MUST parse, clone, compare, print (`source_text()`), and drop with **zero native stack overflow** (tested on 256 KB / 1 MB stacks in `dc_2mlz__maximum_length`).
  - **Grid Bounds & `u64` Area Math:** `MAX_ROWS = 1_048_576`, `MAX_COLUMNS = 16_384` (from `calc_value`). Full-sheet cell count `1_048_576 * 16_384 = 17_179_869_184` (`2^34`) overflows `u32`; any coordinate/area math uses `u64` (column-number parsing in `a1_column` uses saturating `u64` arithmetic so arbitrarily long letter runs like `AAAAAAAAAAAAAAAAAAAA` never overflow/trap!).

#### 1.8 Error Recovery, Omitted Arguments, Array Literals & Exact Diagnostics
- **Source:** `parser.rs:208-228, 840-856, 897-953, 1008-1041`, `acceptance.rs:524-598, 624-637`.
- **Invariants:**
  - Leading `=` is optional (`SUM(A1,2.5E-3)` parses cleanly with 0 diagnostics).
  - Unexpected trailing tokens at root are bumped into `FormulaRoot` with diagnostic `"unexpected trailing token <Kind>"`.
  - Missing `(` / `)` / `{` / `}` inserts a `Token::missing(kind, insertion_point())` + diagnostic `"expected '('"` / `"expected ')'"` / `"expected '{'"` / `"expected '}'"` at zero-width span `(at, 0)`.
  - Empty expression at EOF inserts childless `MissingExpr` at `insertion_point()` + `"expected an expression"`.
  - Unexpected token in primary position bumps it into `MissingExpr([token])` + `"unexpected token <Kind>"`.
  - Argument lists: `IF(A1,,2)` -> `[Id(A1), ,, OmittedArgExpr, ,, Num(2)]`; `IF(A1,)` -> `[Id(A1), ,, OmittedArgExpr]`; `IF(A1,` (missing `)`) -> `[Id(A1), ,, MissingToken(')')]` (NO omitted arg when EOF follows `,`, verified by `acceptance.rs:525, 625-636`!).
  - Array literals: `{1,2;3,"x"}`, `{}` (empty allowed syntactically), `{1,2;` (missing `}`), `,` and `;` are separators (`allow_union_comma = false`).

#### 1.9 Neutral Formula Dialect & Persisted View IDs (`crates/calc-syntax`)
- **Source:** `crates/calc-syntax/src/{lib.rs,view_id.rs}`.
- **Invariants:**
  - `FormulaForm`: `Legacy | Dynamic`.
  - `TemplatePlacement`: `Cell | Name | Rule` (cell refs fail at grid edge; relative defined-name refs wrap; must never coalesce).
  - `SemanticTemplateKey { normalized_ir: str, placement: TemplatePlacement, evaluation: FormulaForm }`.
  - `AnchorId`, `DocId`, `NoteId`: nonzero 128-bit UUIDs formatted as lowercase `xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx` (`8-4-4-4-12` hex digits), rejecting all-zero UUID `00000000-0000-0000-0000-000000000000` or malformed strings with `InvalidId`.

---

### Bucket 2 — Real Invariants, Upgradeable in Blood `0.0.25`

| # | Rust Mechanism | Essential Invariant Preserved | Blood `0.0.25`-Native Upgrade |
|---|---|---|---|
| 2.1 | Recursive heap-owned tree `SyntaxNode { children: Vec<SyntaxChild> }` (`tree.rs:80-102`) with ~100 lines of manual iterative `Drop`, `Clone`, `PartialEq`, `collect_tokens` (`tree.rs:104-186, 257-267`) | Deep 8,191-node trees must never overflow native stack on drop, clone, equality, or traversal; lossless token order & UTF-16 spans identical. | **Flat arena-indexed CST (`SyntaxTree` owns `std.arena.Arena<SyntaxNodeId, SyntaxNodeData>` + `Vec<SyntaxToken>` + `Vec<SyntaxChild>` or per-node `Vec<SyntaxChild>` of copyable `SyntaxNodeId`/`TokenId` handles):** Zero recursive types, O(1) drop (just free flat vectors), trivial O(N) iterative/structural equality, better cache locality, zero stack growth at depth 8,191! |
| 2.2 | `lex` allocates `Vec<char>` + `Vec<usize>` + clones `String` per token, then `Parser::bump` clones every `Token` again (`lexer.rs:11-29`, `parser.rs:1011`) | Exact UTF-16 spans, exact `lex(input)` & `lex_chars(chars)` token boundaries, zero lost bytes. | Single-pass UTF-8 byte/char scanner tracking byte offsets + UTF-16 offset simultaneously; keep standalone `Token` owning `text: str` for `lex()` API simplicity while storing tokens in a flat `Vec<Token>` inside `SyntaxTree` moved directly by `TokenId` without cloning in `bump()`. |
| 2.3 | `Parser` explicit `Vec<Resume>` state machine (`parser.rs:51-421`) | Zero native stack growth for 8,192-char formulas; exact same grammar, precedence, and recovery order. | Keep the exact iterative `Rule`/`Step`/`Resume` state machine in Blood using lightweight `SyntaxNodeId` (`u32` `Copy` handles!) inside `Resume` variants instead of moving boxed/heap `SyntaxNode` trees back and forth on the resume stack! Every `Resume` frame becomes tiny and copy-cheap. |
| 2.4 | `NonZeroU128` macro `stable_id!` (`calc-syntax/src/view_id.rs:6-75`) | Exact 128-bit nonzero UUID parsing, validation, ordering, hashing, and `8-4-4-4-12` lowercase hex formatting. | Blood `0.0.25` has no `u128` primitive: represent as a clean `Copy + Eq + Ord + Hash` struct `Uuid128 { hi: u64, lo: u64 }` with shared constructor/parse/format helpers wrapped by `AnchorId`, `DocId`, `NoteId` (`hi != 0 || lo != 0` enforced by `parse` / `from_parts`). |
| 2.5 | `SemanticTemplateKey { normalized_ir: Arc<str>, ... }` (`calc-syntax/src/lib.rs:28-32`) | Immutable equality/hashing key for shared formula plans. | Plain `str` (which is `Eq + Hash + Clone` and `Portable` in Blood `0.0.25`, keeping `calc_syntax` pure, affine, and simple). |
| 2.6 | `NAME_START` / `NAME_CONTINUE` in `calc-func` (`address_name_classes.rs`) | Exact Excel build 20430/CV2 identifier character classification. | Co-locate `name_classes.blood` directly in `pkg/calc_syntax` (pure `caps: []`), exposing `pub fn name_character(ch: u32, initial: bool) -> bool` and `pub fn address_name_character(unit: u16, initial: bool) -> bool` so `calc_syntax`, `calc_func`, and `calc_fml` share one single source of truth with no crate cycle. |

---

### Bucket 3 — Accidental Rust / Borrow-Checker Ceremony (Eliminate with Proof)

| # | Rust Ceremony | Proof No Excel Corner Case Depends On It |
|---|---|---|
| 3.1 | Manual `impl Drop for SyntaxNode` (`tree.rs:104-123`), `impl Clone for SyntaxNode` (`tree.rs:125-159`), `impl PartialEq for SyntaxNode` (`tree.rs:161-185`) | Only existed because Rust's recursive `Vec<SyntaxChild::Node(SyntaxNode)>` overflows the call stack on recursive `drop`/`clone`/`eq` at depth 4,096–8,191. With Blood's flat arena-indexed `SyntaxTree`, all nodes live in a flat `Vec<SyntaxNodeData>` (zero recursive ownership), so destruction is a single flat buffer free with O(1) stack depth. |
| 3.2 | `serde` `Serialize`/`Deserialize` boilerplate in `calc-syntax/src/view_id.rs:46-58` | Serialization is an external codec concern (not an Excel formula invariant); in BloodCell, `view_id` provides `to_uuid_str()` and `parse_uuid(s) fails { InvalidId }` directly, and `calc_syntax` needs zero external serializer deps (`caps: []`). |
| 3.3 | `#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test)]` & `on_a_one_megabyte_stack` thread-spawn plumbing (`parser.rs:1131+`, `acceptance.rs:2850-2876`) | Rust-specific test-harness & wasm-bindgen macros. Blood `test "..." { ... }` runs uniformly natively and on VM, and flat arena + iterative parser guarantees O(1) native stack usage everywhere. |
| 3.4 | `String::from_utf16_lossy` / `chars: Vec<char>` / `token.clone()` in `Parser::bump()` (`lexer.rs:11`, `parser.rs:1011`) | Rust's borrow checker prevented moving tokens out of `self.tokens` while borrowing `&self.tokens[self.index]`. In Blood, the parser can store `tokens: Vec<Token>` directly into the final `SyntaxTree` (or take/index by `TokenId(u32)`), avoiding duplicating every token string during parsing. |
| 3.5 | `#[allow(non_snake_case)]`, `macro_rules! stable_id!`, `impl std::error::Error` | Rust macro/trait boilerplate; Blood uses direct `fails { InvalidId }` typed errors and plain functions/structs. |

---

## Audit Verification Checklist for Critic

1. Does `-2^2` parse as `BinaryExpr(PrefixExpr(-, 2), ^, 2)` and `2^3^2` as `BinaryExpr(BinaryExpr(2, ^, 3), ^, 2)`? **YES** (§1.2).
2. Does `-2%` parse as `PostfixExpr(PrefixExpr(-, 2), %)` and `50%^2` as `BinaryExpr(PostfixExpr(50, %), ^, 2)`? **YES** (§1.2).
3. Does `@-A2:A3` parse as `PrefixExpr(@, PrefixExpr(-, RangeExpr(A2, :, A3)))` while `-@A2:A3` parses as `PrefixExpr(-, PrefixExpr(@, RangeExpr(A2, :, A3)))`? **YES** (§1.2).
4. Do `A1.:B10`, `A1:.B10`, `A1.:.B10`, `1.:3`, `1:.3`, `A:.A` parse as `TrimRangeExpr` with 0 diagnostics (ignoring stale upstream doc comments), while `A1 :.B10` produces `"unexpected token Dot"` (not `UnsupportedSyntax`)? **YES** (§1.4, §1.6).
5. Are all 14 `calc_value.WorksheetErrorCode` literals lexed case-insensitively in longest-first order, and does `#REF!A1` / `#REF!#REF!` parse as `QualifiedReferenceExpr` while `#DIV/0!A1` emits a trailing-token diagnostic? **YES** (§1.3, §1.5).
6. Are all `TextSpan` offsets in UTF-16 code units (non-BMP = 2 units) and does `tree.source_text() == input` hold for every valid, incomplete, malformed, and empty string? **YES** (§1.1).
7. Does `MAX_FUNCTION_NESTING = 64` count both `CallExpr` and `InvokeExpr` and report on depth 65 only, while 8,192-char deep chains parse without native recursion? **YES** (§1.7).
8. Does `calc_syntax` remain `caps: []` with `deps: [calc_value]` and zero dependency on `calc_func` by owning `name_classes.blood` and `a1_column`? **YES** (Executive Summary, §2.6).
