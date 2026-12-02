---
paths:
  - "src/cmd/**"
---

# Frontend Rules

> Full verbatim rule archived in `.andromeda/harness/docs/rule-archive-frontend.md` and `.andromeda/harness/docs/design-summary.md`.

Path-scoped rules for viola's built surfaces: human CLI (`cli`) and terminal fleet console (`viola console`, `matrix#v2-14`). Viola renders no web/graphical page. Authoritative sources: `.andromeda/design-system.md` and `.andromeda/layout-templates.md`.

## Fleet console (`viola console`)
- Enters alt screen with hidden cursor (restored on every exit), plain ASCII, no colour; editing line (send/switch/open) echoes UTF-8 via row escaping (1/2/0-col widths); refreshes board 1/s and `claude agents` `<= 1/5s` off key loop; redraws on change only.
- Frame floor `80x24`: row 1 `viola console`, last row all key bindings in 80 cols; below floor prints `viola console needs 80x24; this terminal is <cols>x<rows>` (unread `0x0`), preserving open confirm/prompt/edit state; overflow uses `...`, `... <n> more`, `... <n> above`.
- Body lists forest-ordered wrapped then gone rows (LIVE `gone`, `n/a` STATUS/WHEEL/DIALOG) before unwrapped separator; `j`/`k`/arrows move; `l/p/r/f/v/s/m/a/o` run child CLI verbs 1 at a time (`a` on question runs `pause`+`focus`, no question text); `q`/Ctrl-C/EOF exits 0.

## Palette, typography & motion
- Palette has 8 values only (no `--c-*`, depth, radius, or font-stack tokens); amber = `dialog_pending` only; handoff blue unused on CLI (`overseer -> builder` plain); type is terminal monospace.
- Motion: base expression 0.2 (CLI 0.2 on TTY, 0.0 otherwise) has zero motion; no spinners, no CLI redraws, no duration scale.

## Components & verb outputs
- Fixed captions `NAME · LIVE · STATUS · WHEEL · DIALOG · CLI` (console adds 7th `LAST`: `12s`/`4m`/`2h`/`3d`/`unknown`/`n/a`); readback words `open`, `read back`, `unable`, `unconfirmable`; never print or log window address, pid, or workspace.
- Verb lines: `open`/`up` print `<name>  live  <placement>` (8 closed words); `focus` `<name>  focused`; `switch` `<name>  switched  <model> <effort>`; `turn-ended` never fills readback box; API-error turn end shows `idle` + 1 of 9 closed cause words in `--json`/MCP only.

## CLI surface (`src/cmd/**`)
- Colour order (first match -> none): `--json`, `run`, `hook`/`mcp`, `NO_COLOR` (even empty), `TERM=dumb`, non-TTY. SGR only for amber `DIALOG`, dim `stale` row, bold NAME (never `unable`/`fail`); depth from `COLORTERM`/`TERM` (ignore `COLUMNS`/`CLICOLOR*`/`CI`).
- `list` draws wrapped rows as 2-space-indented tree (never cut), unwrapped under `-- UNWRAPPED - READ-ONLY --` (cut to `col-3`+`...` via `host_size()`, never `COLUMNS`, never mid-escape), and links under `-- LINKS --` sorted/deduped with no SGR.
- Streams: stdout = results (`mcp` frames only); stderr = TTY context, auto-verify line, refusals `unable  <name>  <reason>  <detail>` or `unable: <text>` + 1 `hint:` (omitted under `--json`, where errors are stdout `{"v":1,"error":"<code>","detail":...}`).
- Exit 21 `--json` emits `instance-unreachable` + 6 causes (`strict-modes-failed`, `instance-dead`, `unwrapped-name`, `endpoint-lost`, `server-verify-failed`, `socket-dir-refused`); exit 2 (`UNUSABLE_*`/`PAIR_AFTER_DASHES`) writes stderr only; `pump_child` emits no `--json`.
- ASCII only (`->`, `[RB]`/`[  ]`/`[/ ]`, ` - `); no stack traces or "done"; `viola --help` pinned to `board:`/`traffic:`/`wheel:`/`handoff:`/`setup:` + `Options:` (`tests/cli_output_plain.rs`; `viola mcp` hidden).
- Escaping & hints: `list` escapes all C0/DEL/C1 as `\xHH`; `wait`/`last`/`link` keep `\n`/`\t`; console escapes C0/C1; never strip; no hint names `viola release`; no hint for `unknown`, `wrapper fault`, `internal error`, or opaque `not-delivered`.

## Session Additions
_This section is owned by `/wrap-session`. setup-project preserves content added here on re-run._
