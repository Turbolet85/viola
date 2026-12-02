# Security Rules

> Full migrated v3 rule archived in `.andromeda/harness/docs/rule-archive-security.md` and `.andromeda/harness/docs/security-summary.md`.

Universal security requirements for viola (no `paths:` frontmatter — unconditionally loaded, kept lean). Authoritative source: `.andromeda/security-plan.md` (tier Minimal with local-boundary controls).

## Secrets & local trust boundary
- NEVER-log floor: `CLAUDE_CODE_MESSAGING_TOKEN`/`_SOCKET` and R8-stripped `CLAUDE*` values reach no log, diagnostic, event, snapshot, stamp, fixture, or error; never commit `.env*`, test homes, tokens, or hardcode secrets in `include_str!` plugin files.
- Unix socket only (Linux; multi-OS code at tag `multi-os-final`), in verified 0700 per-user dir (`$XDG_RUNTIME_DIR/viola/` or `/tmp/viola-<uid>/`), never `/tmp` root or abstract namespace; post-bind chmod 0600 is secondary only.
- Before the first frame of any method (incl. `hook.event`), verify server euid, pid, and sysinfo start time against a strict-modes-checked `snapshot.json` in the same process.
- Home: 0700 dirs, 0600 files via `OpenOptionsExt::mode` (pinned `bin/<ver>-<hash>/viola` 0700); run strict-modes before create/chmod/open; event log, heartbeat, and diagnostics append opens never follow symlinks.
- Exec paths: `hooks.json`/`.mcp.json` use absolute pinned exe (`marketplace/viola/.mcp.json` uses canonical exe + `--home`). `viola run` resolves child to abs path for portable-pty; hidden `--origin` (`cli`|`agent`) and `--place` (int).
- `verify` & capture: hidden `hook <ev> --capture <DIR>` (verify-only) takes abs existing dir, `take(MAX_FRAME+1)`, raw 0600 write, no `VIOLA_*`/obs. Verify's 6 PTY children run under R8 strip, `MAX_FRAME`, never type into dialogs (`rule-archive-security.md`).
- Stamp gate: non-`null` dialog decisions and `switch` require a `viola verify` stamp for the child's CLI version where every relied ledger row passes (only `browser-tools-prompt` may read `absent`).

## Input validation & state
- Shared validators live in `viola-core` (dialog parsing, closed enums, line-ending normalization in `viola-agent`). Home resolves `--home` -> shape-valid `VIOLA_DIR` grandparent -> `~/.viola/` across CLI verbs and `viola mcp`.
- `validate_paste_text` allows LF/CR/TAB and refuses all other C0/DEL/C1 (`not-delivered`/`control-character`, never strip). Cap every external read with `Read::take(MAX_FRAME)` (16 MiB); `console` reads raw keys `<= 64` B into closed classes.
- `revive`, statusline & hold: both `revive` arms run `strict::check_instance` (`check_home_tree` on start). Viola reads/runs no statusline or shell. `dialog_hold_s` read once at start (`take(MAX_FRAME)`, 60–3600s, default 60); budget gate removed.

## Dependencies, CI & env
- `cargo deny check` (`>=0.20.2`: MIT, Apache-2.0, Zlib, Unicode-3.0; 0BSD exception only for `doctest-file`). Commit `Cargo.lock`; pin `[workspace.dependencies]`; rmcp `>=3.4.1,<3.5` features `server`+`transport-io` (`scripts/rmcp-features.sh`).
- `fuzz/` stays an isolated workspace excluded from root `[workspace]` and `viola` links. Release build (`scripts/release-check.sh`) judges artifact records only and refuses test-only binaries or `test-support`/`fake-agent` features.
- CI & `pre-push`: pin GitHub Actions by full commit SHA + version comment, `persist-credentials: false`, workflow `permissions: {}`, job `contents: read`, no `rust-cache` in release. `pre-push` checks host pins natively on Linux under `/usr/bin/env -i`.
- Env allowlist: outside `VIOLA_*`, product builds read only `XDG_RUNTIME_DIR`, `PATH`, `NO_COLOR`/`TERM`/`COLORTERM`, 2 `fake-agent` seams, and `CLAUDE_CONFIG_DIR` (when `claude_env_keep` retains it); no config/env/flag disables controls or widens redaction.

## Error handling
- `thiserror` Display uses fixed messages (no paths/payloads); channel `-32603` & MCP faults return `"internal error"`/`data: null`; MCP `isError` carries codes only. Full detail goes only to 0600 `instances/<name>/diagnostics/detail-*.ndjson`.

## Session Additions
