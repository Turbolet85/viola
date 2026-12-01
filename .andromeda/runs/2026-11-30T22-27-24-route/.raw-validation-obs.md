# Obs validation — route draft

## Insert
- Between `Launch profile per adapter` and `Claude default proved unchanged`: **"Diagnostics schema extended for adapters — new process role, child subject, emitted-kind and parser words added through Decisions Log entries; ObsEvent and schema kept equal"** (epoch: `Epoch 1 — Foundation`)
  Reason: `schemas/diag-line.v1.json` closes `process` (run|hook|mcp|cli|console), `subject` (claude-child …) and `hook_event` under default-deny G4 (per obs-plan §8 decision/default-deny-log-fields, §3 decision/diag-schema-matches-event-enum, §1 decision/diag-schema-additive-only). Without these words, every generic, agy and emit line fails the schema gate.

## Rewrite
- `Launch profile per adapter`: "per-adapter environment strip" → "per-adapter environment strip, logged as a count and variable names only, never values"
  Reason: per obs-plan §2 decision/r8-strip-logged-as-names-only and §4 contract/claude-child-process-start/env-fields, the strip's telemetry is names-only, and that has to hold for each new adapter's strip too.
- `Generic worker start`: "no Claude flag or stamp" → "no Claude flag or stamp; child process-start/exit pair read from the process handle, no cli_version or cli_verified claim"
  Reason: per obs-plan §1 decision/child-exit-from-process-handle and §5 contract/claude-child-process-log/handle-wait-exit, child lifecycle lines come from the handle wait, and the Claude-only version fields must not be faked for a generic child.
- `Generic output tail`: "no screen model, served by `last`" → "no screen model, served by `last`; tail bytes never reach any log line or span"
  Reason: per obs-plan §1 decision/pty-byte-stream-never-logged, §2 decision/no-telemetry-from-screen and §11 decision/no-hot-path-instrumentation, PTY output is user content and cannot become telemetry.
- `` `viola emit` lifecycle kinds ``: "fail-open" → "fail-open silently: own role file, one-line panic, empty stderr, exit 0, timed under the hook perf gate"
  Reason: emit is a new hook-like process, so it needs the hook obs contract: panic hook first, role taken from argv before clap, no stderr, and the max < 1.0 s budget (per obs-plan §7 decision/role-classified-before-clap, §1 decision/hook-fail-open-silent, §10 decision/hook-obs-overhead-budget).
- `Emitted blocking dialogs`: "answered on CLI and MCP" → "answered on CLI and MCP; dialog lines carry dialog_id as corr and codes only, never question, answer or plan text"
  Reason: per obs-plan §1 decision/dialog-text-never-logged and §3 contract/dialog-log-line/required-fields, emitted dialogs must keep the same corr join and content ban as Claude hook dialogs.
- `` `agy` hook shim ``: "fake-agent and shim suite in CI" → "fake-agent and shim suite in CI, homes under the scanned e2e root, covered by zero-panics, schema and secret-scan gates"
  Reason: per obs-plan §9 decision/test-homes-under-scan-root, a test home outside `target/e2e-home` hides hook-style panics that exit 0 from G2, G4 and the secret scan.
- `Version done-check`: "every v3 capability verified or deferred by name" → "every v3 capability verified or deferred by name; zero-unlogged-panics, schema-conformance and secret-scan budgets at zero across all adapters"
  Reason: per obs-plan §10 decision/zero-unlogged-panics and decision/error-budget-zero-tolerance, the Polish chunk must enforce the SLO invariant for the new roles and adapters.
