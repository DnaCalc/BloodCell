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
