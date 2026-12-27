# Blood `v0.0.23` Toolchain Notes

- **Install:** `curl -fsSLO https://github.com/anomalyco/blood/raw/HEAD/tools/install/install.sh && sh install.sh`
- **Built-in guides:** `blood guide`, `blood guide std`, `blood guide list`; clone `https://github.com/anomalyco/blood` (shallow) for `skills/blood/SKILL.md`, `docs/guide/{effects,testing,perf,ffi,ownership}.md`, and `pkg/verify/`.
- **Verified syntax gotchas (`v0.0.23`):**
  - `let x: u64 = 0` is already mutable (never `let mut`); pass `mut x` / `move x` at call sites.
  - `fn f(x: T) -> U needs { S } fails { E }` — return type comes **before** `needs` and `fails`.
  - Literal `$` inside interpolated strings is escaped as `$$` (not `\$`).
  - `provide { std.tasks.PoolTasks }` is roots-only (`main` / `test`); non-entry helpers declare `needs { std.tasks.Tasks }`.
  - C FFI shims live in `c/*.c` declared in `package.blood`; keep `caps: []` on pure packages so WASM32 stays clean.
  - Inner loop: `blood test -k <pat>`, `blood test --fuzz --replay <token>`. Finish gate: `blood check && blood lint`. Head-to-head benchmarks: `blood profile --against "<rust-cmd>"` and `blood bench --save`.
- **Verified runtime & test runner gotchas (`v0.0.23`):**
  - **Integer overflow traps:** Integer `*` and `-` trap on overflow at runtime (known to crash PRNG/`RAND` and `LCM` if left unchecked). Use explicit wrapping/widening arithmetic wherever modulo wrap or large intermediates are intended.
  - **`str.push_byte` is ASCII-only:** `str.push_byte` traps on non-ASCII bytes (`>= 0x80`). Always build non-ASCII / UTF-8 Excel text via UTF-8-safe char/byte-slice operations, never `str.push_byte`.
  - **Test timeouts & verdict caching:** `blood test` applies a **30-second default timeout** and **caches test results** across runs unless `BLOOD_NO_VERDICT_CACHE=1` is set. Always export `BLOOD_NO_VERDICT_CACHE=1` in `./tools/parity-gate` and verification runs so cached verdicts never mask regressions, and run large witness/corpus sweeps via the compiled parity driver (or explicit timeout overrides).
  - **Cross-platform paths & architectures:** Never hard-code Linux home paths to `DnaCalc` or fixtures (always resolve via `DNACALC_ROOT` env var or CLI flags). Gate hardware x87 execution/tests (`calc_x87_hw`) to `x86_64`; `aarch64` (Apple Silicon / ARM64) runs on `calc_soft87`.

