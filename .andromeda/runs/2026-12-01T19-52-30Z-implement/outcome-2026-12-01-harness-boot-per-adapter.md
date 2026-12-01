# Outcome — 2026-12-01-harness-boot-per-adapter (run 2026-12-01T19-52-30Z-implement)

**Outcome: green + smoke.** Next: the operator pass (entries 18 `pre-push`, 19 `gate.py hygiene`, 20 the push, 21
`ci.py conclusion`), then `/andromeda-wrap-session`.

## The pre-push fold (after the first operator pass stopped red, inputs#I4)
- Operator entry 18 read red at 2026-12-01T20:12:26Z (operator-18-pre-push-red-1.txt). Folded on the operator's word:
  `request_until`'s reply thread writes its `channel-response` line before it sends the reply (client.rs); its case
  `client_request_until_writes_its_response_line_before_it_returns_the_reply` red 3 of 3 over the old product, green
  after; control `response-order` holds. Sweep: `tests/security_negatives_socket_dir.rs` mended (companion, word
  inputs#I4); `hook_agent_kind` closed by the product order; a wait added to `tests/hook_fail_open.rs` in error, red
  5 of 5 in entries 7 and 16 at block firing 2, reverted. Block firing 3: `entries 21 · green 16 · red 0 · recorded 1 ·
  timeout 0 · not-run 4`; guard clean, companions excluded 4 (adds `tests/security_negatives_socket_dir.rs` (serves
  `crates/viola-channel/src/client.rs`)). Details: evidence/prepush-red-fold.md.

## Files changed
Listed (13): `crates/viola-channel/src/frame.rs` · `crates/viola-channel/src/client.rs` · `src/cmd/hook.rs` ·
`crates/viola-e2e/Cargo.toml` · `Cargo.lock` · `crates/viola-e2e/src/bin/viola-harness.rs` ·
`crates/viola-e2e/src/harness/{boot,supervise,status,mod,session}.rs` · `crates/viola-e2e/tests/{cli,harness_lifecycle}.rs`.
Recorded companions (3): `crates/viola-e2e/src/harness/cleanup.rs` · `crates/viola-e2e/tests/harness_tied.rs` ·
`crates/viola-e2e/src/harness/run/perf.rs`.

## Deviations, with justifications
- Each waiting attempt hands the socket at most 16 KiB (`ATTEMPT_MAX`, frame.rs): the plan's one-write attempt left
  both steady-reader cases red at 3.0 s (Linux re-arms `SO_SNDTIMEO` per buffer allocation inside one `send`).
- Controls `stand-in` and `agent-arg` re-fired on entries 15 and 16: on the plan's entries 9 and 10 they read
  UNREPRODUCED (the clone builds no root binary for a `-p viola-e2e` entry). All seven hold.
- Three extra unit cases in boot.rs; a hand smoke of `boot --agent claude` → `status` → `cleanup` (green).
- Scope record: three `companion` lines, each serving a listed path, self (`scope: clean — changed 16 · listed 13 ·
  recorded 3`).

## The guard entry's pass line (gate.py show --n 11)
guard: allowed 13 — Cargo.lock, crates/viola-channel/src/client.rs, crates/viola-channel/src/frame.rs, crates/viola-e2e/Cargo.toml, crates/viola-e2e/src/bin/viola-harness.rs, crates/viola-e2e/src/harness/boot.rs, crates/viola-e2e/src/harness/mod.rs, crates/viola-e2e/src/harness/session.rs, crates/viola-e2e/src/harness/status.rs, crates/viola-e2e/src/harness/supervise.rs, crates/viola-e2e/tests/cli.rs, crates/viola-e2e/tests/harness_lifecycle.rs, src/cmd/hook.rs · companions excluded 3 — crates/viola-e2e/src/harness/cleanup.rs (serves `crates/viola-e2e/src/harness/mod.rs`), crates/viola-e2e/src/harness/run/perf.rs (serves `crates/viola-e2e/src/harness/boot.rs`), crates/viola-e2e/tests/harness_tied.rs (serves `crates/viola-e2e/src/harness/session.rs`) · changed 16 · excluded 0
guard: clean

Each excluded companion serves its listed file's widened struct: `cleanup.rs` two `SessionRecord` test literals,
`harness_tied.rs` two `SessionOptions` literals, `run/perf.rs` the perf session's `BootOptions` literal.

## Gates
`entries 21 · green 16 · red 0 · recorded 1 · timeout 0 · not-run 4` (the four operator legs). Controls:
`control: 5 holds · 0 timeout · 0 does not hold · 2 unreproduced · clone removed`, then
`control: 2 holds · 0 timeout · 0 does not hold · 0 unreproduced · clone removed`.

## Surfaced / stuck
None. The plan's step 1 claim measured false is a **Spec claims disproved** bullet of the report, not a surface.

## Process hygiene
| process | started by | final state |
|---|---|---|
| `claude` pid 6692 (viola-overseer) | not this run (the overseer pair) | left running: the overseer's session — the overseer's |
| `viola wait viola-builder` pid 1842991 (product) | not this run | left running: the overseer's product wait — the overseer's |
| `~/.viola/bin/0.1.0-…/viola mcp` pid 3532158 | not this run | left running: a session's MCP server — its session's |
| gate entries' and controls' trees | this run | terminated (by the gate tool; no survivor line) |
| smoke session `smoke-agent` supervisor and wrappers | this run | terminated (`cleanup`: processes_gone true, endpoint_gone true) |

## Decisions & corrections
- `SO_SNDTIMEO` re-armed per buffer allocation inside one Unix-stream `send`: a total write bound needs a deadline and
  attempts below one allocation (evidence/red-before-green.md).
- Recurrence of testing.md 2026-11-13 (package-scoped control entries UNREPRODUCED in the clone).
- Bash guard refusals, one re-issue each: a `cd` into the evidence folder; a tool's output piped into `grep`.
