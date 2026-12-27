# DNA Calc — BloodCell Edition Branding & Visual Identity

This specification defines how the Blood-based parallel release edition of
**DNA Calc** is named, written, and styled across every user-facing surface
(splash screen, About dialog, window chrome, CLI, installers, packages, and
`dnacalc.com`).

## 1. Naming & Capitalization

- **Product name:** **DNA Calc**
- **Edition name:** **BloodCell** (one word, CamelCase — never `Blood Cell` or
  `Bloodcell`)
- **Full display title (UI, installers, downloads, website):**
  `DNA Calc — BloodCell Edition`
- **Prose reference:** `the BloodCell edition of DNA Calc` (lowercase `edition`
  in running sentences)
- **Short subtitle / badge (splash screen, About dialog, window subtitle):**
  `BloodCell Edition`
- **Website & distribution:** Distributed alongside the Rust edition from
  `dnacalc.com` as a parallel product edition sharing the same product identity
  and Excel-compatibility guarantee.

## 2. Visual Palette — Amber-Led Strand Accent (No Red)

BloodCell Edition inherits DNA Calc's **Strand** visual vocabulary and
Excel-DNA-family icon unchanged:

| Role | Token | Hex | Usage |
|---|---|---|---|
| Ink & surrounds | Petrol | `#193F49` | Primary typography, chrome, dark-on-amber ink |
| Structure | Teal | `#318995` | Structural rules, grid framing, secondary accents |
| Live relationship | Cyan | `#3DB6CF` | Selection, live formula/dependency links |
| **Edition highlight & bleed** | **Amber** | **`#FFB301`** | **BloodCell signature accent ("amber bleed")** |

### Strict Color Rules

1. **No red / crimson / blood-red anywhere in edition chrome.** The edition's
   visual signature is a slightly richer, warmer presence of DNA Calc's own
   **Amber (`#FFB301`)**, not a second accent color.
2. **Dark ink on amber:** Always pair Petrol `#193F49` (or near-black dark ink)
   on Amber `#FFB301` fills for contrast — never white text on amber.
3. **Never touch worksheet cells:** Formatted workbook cells keep their own
   colors; selection and grid readability always take precedence over edition
   styling.
4. **Reduced motion:** Any amber highlight or transition degrades to a static,
   direct state change when reduced motion is requested.

## 3. "Amber Bleed" Treatment by Surface

### 3.1 Splash Screen

- **Title:** `DNA Calc` in Petrol `#193F49` (light theme) or crisp light ink on
  Petrol `#193F49` (dark theme), paired with the standard DNA Calc icon.
- **Tagline / wordmark:** Split-tone **`Blood`** in **Amber `#FFB301`** +
  **`Cell`** in Petrol `#193F49` (or `#F4F7F8` on dark surfaces), followed by
  `Edition` in muted Teal `#318995` or subtle weight.
  - On light backgrounds where `#FFB301` small text fails WCAG AA contrast,
    either render `BloodCell Edition` inside an **Amber `#FFB301` pill with
    Petrol `#193F49` bold ink**, or render `Blood` on an amber highlight bar /
    hairline underline (`2 px` `#FFB301`) paired with Petrol text.
- **Amber bleed motif:** A thin `2–3 px` Amber `#FFB301` edge rule along the
  top or left border of the splash card, plus a soft, low-opacity (`8–12%`)
  radial amber ambient wash behind the icon/wordmark corner that gently
  "bleeds" into the surrounding Petrol or warm-paper surface.
- **Progress indicator:** Amber `#FFB301` fill bar during startup loading.

### 3.2 About Dialog

- **Heading:** `DNA Calc`
- **Edition badge:** `BloodCell Edition` amber pill (`#FFB301` fill, `#193F49`
  ink) or hairline-accented subtitle directly below the product title.
- **Metadata block (tabular figures):**
  - `Version`: `<semver>`
  - `Edition`: `BloodCell Edition (Blood <toolchain-version>)`
  - `Compatibility target`: `Excel for Windows (0-ULP bit-exact core)`
  - `Licence`: `MIT`
  - `Website`: `https://dnacalc.com`
- **Accent detail:** Subtle `2 px` Amber `#FFB301` top divider separating the
  product header from version/licence details.

### 3.3 Application Chrome (Optional Subtle Presence)

- Keep the working spreadsheet chrome calm and identical in ergonomics to the
  Rust edition.
- Limit edition differentiation inside the active window to:
  - Window/About metadata (`DNA Calc — BloodCell Edition` in About and optional
    subtle `BloodCell` badge in the title bar / status bar corner).
  - Never recolor formula highlights, selection borders (`Cyan #3DB6CF`), or
    sheet tabs in a way that conflicts with workbook semantics.

### 3.4 Command-Line Interface (`--version`, `--about`, help banners)

- Single-line `--version`:
  ```text
  DNA Calc <version> (BloodCell Edition, Blood <blood-version>)
  ```
- Multi-line `--about`:
  ```text
  DNA Calc — BloodCell Edition
  Version: <version> (<commit>)
  Runtime: Blood <blood-version>
  Target:  Excel for Windows compatibility
  Licence: MIT
  Web:     https://dnacalc.com
  ```
- When stdout is an interactive color-capable TTY (and `NO_COLOR` is unset),
  style `BloodCell Edition` (or `Blood` / the leading accent bar `▍`) in
  24-bit ANSI Amber (`\x1b[38;2;255;179;1m`, fallback 256-color `214`). Emit
  plain text when piped or when `NO_COLOR` is set.

### 3.5 Installers, Packages & Metadata

- **Display name (Windows MSI/EXE, macOS `.dmg`/`.app` metadata, Linux
  `.desktop`):** `DNA Calc (BloodCell Edition)`
- **Package / archive filenames:** `dnacalc-bloodcell-<version>-<target>.<ext>`
- **Installer wizard banner:** Standard DNA Calc icon + `DNA Calc — BloodCell
  Edition` header with an Amber `#FFB301` accent bar on Petrol `#193F49`.
- **Parallel install safety:** Install paths, binary names/aliases, and user
  profile directories should allow the Rust edition and BloodCell Edition to be
  installed side by side without clobbering each other's binaries.
