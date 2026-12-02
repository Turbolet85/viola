---
paths:
  - "crates/viola-channel/**"
  - "crates/viola-mcp/**"
  - "src/cmd/**"
---
# API Rules

> Full migrated v3 rule archived in `.andromeda/harness/docs/rule-archive-api.md`.



Path-scoped rules for viola's interfaces: the wrapper channel, the MCP tools and the CLI verbs. Authoritative sources: `.andromeda/architecture.md` §Conventions + §Standard Contracts; `.andromeda/security-plan.md` §API Security + §Error...

## Four interfaces, one binary
- CLI verbs · MCP tools (stdio JSON-RPC 2.0) · the hook stdin/stdout contract (owned by Claude Code) · the wrapper channel (JSON-RPC 2.0 over ndjson on a local socket). No REST write surface, GraphQL, gRPC, tRPC or WebSocket.
- A new listener or channel method needs a Security Decisions Log entry first. CLI `--json` documents, MCP error results and channel error data carry codes and fixed messages only, no path, pid or upstream text; `tests/contract_error_bod...

## Versioning
- Every channel `params`, event line and snapshot carries integer `v` (starts at 1); every `params` also carries `sender` (`CARGO_PKG_VERSION`). Adding a field/kind is additive; removing or re-meaning bumps `v`. A newer `params.v` → `-32...

## Wrapper channel
- Methods: `send`, `wait`, `last`, `answer`, `pause`, `release`, `link`, `unlink`, `switch` (`{model?, effort?}`, at least one, reading no `from`, answered `{model, effort}` or a refusal `human-typing`, `unverified-cli`, or `not-delivered`; generic/unknown agent → `-32603`)
- Success `{"result":{"ok":<payload>}}`; refusal `{"result":{"refusal":"<reason>","detail":<string|null>}}` (a normal outcome); protocol fault `{"error":{code,message,data}}` with `-32700/-32600/-32601/-32602/-32603` — `-32603` is exactl...
- `RefusalReason` (kebab-case): `human-typing` · `unverified-cli` · `not-delivered` · `unknown` (`#[serde(other)]`; by design a code word outside the closed list stays visible in the document and in `refused: <word>`, and its exit is `un...
- Frames: `Read::take(MAX_FRAME)` before `read_line` (over → `-32600` + close); `behavior`, `dialog_id` (u64), wheel holder and dialog kind are closed types; `link`/`unlink` names through `ViolaName::try_new`; optional additive `conn`. O...
- `release` carrying a string `from` → `-32602` with `data:{"reason":"release-from-driver"}`; a `from` neither absent, `null` nor a string, or one that carries a `budget` key of any value (`null` included), → `-32602` with `data: null`,...
- `release` `{from?}` → `{wheel}`; a `release` on a driver-held wheel changes nothing. No budget gate exists: `send` is never refused for usage.

## CLI
- Human text by default (`viola console`, the terminal fleet console's own surface, alone takes no `--json` and draws its own screen;`viola list`'s human mode alone reads `NO_COLOR`, `TERM` and `COLORTERM` in every build, never set, only...
- Exit codes: 0 ok · 1 internal / a `run` start refusal (its refused home-tree check before the wrapper log included: the home or the instance pair, no log, no child; its refused socket directory too, `socket_dir_ready` before any snapsh...
- Prompt text only from stdin or `--file`; `ViolaName` arguments via `value_parser = parse_viola_name` (`viola run --parent` included, its `--role` a code word; `run`'s, `revive`'s, `adopt`'s and `switch`'s `--model` a model word, 1 to 6...
- The CLI adds `from` from its own `VIOLA_NAME` when set; the MCP server adds it from its own `VIOLA_NAME` only when it has a name of its own.

## MCP
- Tools exactly `send · wait · last · answer · list`; `release`, `pause`, `link`, `unlink`, `focus`, `up` and `switch` stay CLI-only (no MCP tool raises a window; adding one is a boundary widening of its own). Schemas are advisory — each...
- Success: `isError:false` + the channel `ok` payload as `structuredContent`; refusal, unreachable, fault or invalid params: `isError:true` + codes only, text `refused: <code>`; `instance-unreachable` carries its cause in `detail` throug...

## GUI
- viola has no web or graphical frontend; its view beyond `viola list` is the keyboard-driven terminal fleet console tiled on Hyprland (matrix#v2-14), opened by `viola console` (no `--json`; it reads the human's keys from its own termina...


## Session Additions
