---
paths:
  - "src/**/*.rs"
  - "crates/*/src/**/*.rs"
---

# Testing Rules, src-scoped pointers

A `#[cfg(test)]` module in product code is bound by `.andromeda/harness/rules/testing.md`, which does not load here. Each line names the part to read there before writing the test; none of its text is repeated.

- Core sections: §Framework (unit tier), §Naming, §Determinism, §What to assert.
- 2026-09-24: observable effect per function; awaited line; `proptest!` bodies; process-global `OnceLock`; test waits and the kill line; operator-token mutants.
- 2026-09-25: remove-the-guard run; inline test modules.
- 2026-09-27: forcing a timing window; a crate's own security test; `const` flag mutants; log lines off the test thread.
- 2026-09-28: a feature-gated test module; no reshaping for mutants.
- 2026-10-07: a moved compiled bound; test clocks and locks.
- Retired 2026-11-08 (`doc:viola-0.2.0/census` history): 2026-09-24 I/O errors per OS (C-445) & `cfg(unix)`-only bodies (C-446); 2026-10-03 cfg-only imports (C-447); 2026-10-26 OS-gated test module's two stacked gates (C-448).

## Session Additions
- 2026-10-10: a kill only at a process the test started (`testing.md`, the entry of that date).
- 2026-11-18: an instrumented child spawned under `env_clear()` from `src/` (`testing.md`, the entry of that date).
