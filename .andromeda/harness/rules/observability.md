---
paths:
  - "src/**/*.rs"
  - "crates/viola-*/src/**/*.rs"
  - "schemas/**"
  - "clippy.toml"
---
# Observability Rules

> Full migrated v3 rule archived in `.andromeda/harness/docs/rule-archive-observability.md` and `.andromeda/harness/docs/obs-summary.md`.

Path-scoped rules for product code that logs, spans, or handles errors. Authoritative source: `.andromeda/obs-plan.md` (tier Standard with Minimal exporter carve-outs); log format bound to `.andromeda/test-plan.md` §3.

## Pipeline
- `tracing` (`viola-agent` emits no logs/spans); `tracing-subscriber` 0.3.23 (`default-features=false`), `fmt().json().flatten_event(true).with_current_span(false).with_span_list(false).with_ansi(false).log_internal_errors(false)`, `MillisUtc`, explicit writer.
- Levels: `filter::Targets` from `config.json` `diagnostics_level` (`info`|`debug`); never `RUST_LOG`, `EnvFilter`, or `env-filter` feature. Third-party targets (`rmcp`, `portable_pty`, `sysinfo`, `interprocess`) stay OFF.

## Sinks
- Codes-only role files: `<home>/diagnostics/{run-<name>,hook-<name>,mcp,cli-<name>,console}.ndjson` (`console` is home-level, no `instance`); `mcp` always writes `mcp.ndjson` (D-09) with no stderr fallback.
- 0600 files in 0700 dirs, `OpenOptions::append`, one `write_all` per complete line; failed log writes are swallowed (`hook` still exits 0); `open_role_file` and `write_detail` (`src/obs.rs`) run strict-modes checks first.
- Init order: panic hook first -> clap -> home/instance/role -> home strict-modes (create if new) -> diagnostics checks/open -> `config.json` -> subscriber -> `process-start` (capture arm exempt).

## Lines
- Emit via `obs_event!` (`viola_core::obs`), attaching `event`, `process`, `instance` (`ProcessCtx`) with static literal `message`; `event` is closed kebab-case `ObsEvent` matching `schemas/diag-line.v1.json` (new values require obs Decisions Log + schema update).
- `corr` (JSON-RPC `id`, `dialog_id`, send `cursor`) is copied as number or string (never `?corr`/`%corr`/renamed); null `corr` or `instance` is key absence, never literal `null`.
- Channel lines carry `conn = "<process>-<pid>-<t0>-<n>"`; wrapper `send-*` carry `conn` + `rpc_id`; `from` logs with `from_trust:"self-reported"` (both absent if the call carried no `from`).
- Default-deny fields per obs-plan §6 (enforced by G4); closed kebab-case `detail` codes (never paths or pids); `viola adopt` session id and wrapped child (`claude-child`/`generic-child`) program path, argv, or `CLAUDE*` values never log.

## Spans
- Use `#[instrument(skip_all, name = "<area>.<operation>", fields(..))]` or `info_span!` with explicit field allow-list only — never bare `#[instrument]` (G1), never `err`/`ret` on serde/user data; pass `corr`, `conn`, `instance` explicitly into threads/tasks.

## Panics, exemptions & hot loops
- `panic = "unwind"` in every profile (G3); panic hook writes 1 line to role file (no stderr); `catch_unwind` at main, `hook` dispatch, and `run` PTY threads; `hook` exits 0 empty stdout; `cli` logs `internal-error` and exits 1 (`error: internal error` or `--json` doc).
- Detail-line `backtrace` keeps raw, un-symbolized frames (`src/panic_frames.rs`: `0x<ip> <module> base=0x<base> +0x<offset>`, `<= 62`). Hidden `hook <ev> --capture` does no obs init/logging; unknown agent word writes neither `hook-invoked` nor `hook-decision`.
- Special verbs: `viola list` (`cli.list`) runs strict-modes before logging (exit 21 opens no log, exemption 7); `viola adopt` logs as `run` (`run-<name>.ndjson`, `not-resumed` on self exit); `--agent generic` logs `generic-child` (no `version-probe`/`trust-record`).
- Span chain: `run.start` > `state.snapshot_recover` > `run.collision_check` > `run.pin_copy` > `run.version_gate` > `channel.bind` > `state.snapshot_write` > `state.heartbeat_start` > `pty.spawn`. No PTY/heartbeat hot-loop logs; Hyprland logs `hyprctl-probe` start/exit.

## Session Additions
