# P5 review card 4 — «Diagnostics schema for adapters» (`2026-12-01-diagnostics-schema-for-adapters`)

Folds the review of card 3 (`inputs#I5`, `.andromeda/runs/2026-12-01T15-54-24Z-phase/relay-3.md`). The plan stands at
rev 7 — `landed 2026-12-01-diagnostics-schema-for-adapters/plan rev 7 · 3 new · 5 revised · 0 retired · 100 kept · tx
6426`; its render to open: `.andromeda/cache/docs/2026-12-01-diagnostics-schema-for-adapters/plan.md` (no plan stands in
a chunk's folder; writing there changes no record until a `put`); a diff of the chunk's records:
`python -X utf8 ~/.claude/skills/andromeda-tools/scripts/rec.py diff --root . 2026-12-01-diagnostics-schema-for-adapters`.
The P5 set re-ran whole on rev 7: fence parses (19 entries), planlint 0 hits (25 step references resolved; the four
listed «unchanged» claims read true), research lists parsed (4), snapshots 5 of 5 cited, 0 unparsed (I4, I5 messages,
`n/a`), the baseline listing as before (6 seen green, 9 new, 4 leg); the baselines stand (no entry's `run` changed, the
tree untouched).

## The folded finding (`inputs#I5`)
- **Step 6:** the `hook-decision` detail enum (`schemas/diag-line.v1.json` `allOf/22`) loses `strict-modes-failed` and
  `unverified-cli` — the one enum edited for the pair. It reads, in order: `oversize-stdin`, `malformed-json`,
  `channel-unreachable`, `server-verify-failed`, `socket-dir-refused`, `deadline`, `send-deadline`.
- **Step 7 — the detail enum joins the equality rule** (nothing bound it: the file's one hook-decision case, `:177`,
  validates a single `channel-unreachable` line): `HOOK_DECISION_DETAILS` (7 literals) = `allOf/22`
  (`diag_line_schema_hook_decision_detail_enum_equals_the_detail_literals`); the pair refused on a `hook-decision` and
  still valid on `process-exit` and `trust-record`
  (`diag_line_schema_refuses_the_unwritten_pair_on_a_hook_decision_only`); and the emitted side, in the hook's crate,
  `hook_decision_details_are_the_closed_seven` (every `NotSent`, `Undelivered`, `Asked` word and the two stdin words =
  its own literal of the seven).
- **Control** `hook-pair`: `unverified-cli` re-added to `allOf/22` reads the equality case red.

## Where each word IS still written (none of these changes; plan Implementation notes (f))
- **`strict-modes-failed`** — the exit-21 `instance-unreachable` document's `detail` (`UnreachableCause::StrictModes`:
  `src/cmd/client.rs:35`, `src/cmd/list.rs:72`, `src/cmd/plugin.rs:55`, `src/cmd/up.rs:194`, MCP's frame tools in
  `crates/viola-mcp/src/tools.rs` and `result.rs`); the exit-1 refusal documents (`src/cmd/revive.rs:80`,
  `src/cmd/adopt.rs:63`, `src/cmd/open.rs:99`, `src/cmd/up.rs:350`); a `process-exit` detail (`src/cmd/verify.rs:319`,
  `src/cmd/console.rs:69`; schema `allOf/26`, kept); a `parse-rejected` detail of `ledger-stamps`
  (`src/run/version_gate.rs:242`; schema `allOf/29`, kept).
- **`unverified-cli`** — the refusal reason, exit 12 (`viola_core::RefusalReason::UnverifiedCli`,
  `crates/viola-core/src/lib.rs:207`; written by `src/run/dialog.rs:1223` and `src/run/switch.rs:74`; read by
  `src/cmd/send.rs:68`, `src/cmd/switch.rs:100`); its human hint (`src/human/hints.rs:16`); the board's CLI cell
  (`src/human/board/cells.rs:38`); the start's `trust-record` word (`src/trust_record.rs:286`; schema `allOf/30`, kept).
- **On a `hook-decision` line:** nowhere — `grep -rn -E 'hook-decision' … | grep -E 'strict-modes-failed|unverified-cli'`
  over the tests and the sources: 0 hits; every `hook-decision` is written at `src/cmd/hook.rs:404-417` and `:509-517`
  from the fail-open words alone. The two fixture hits of the words are recorded upstream question text
  (`fixtures/claude/2.1.287/PreToolUse.ask-user-question.json`, `PermissionRequest.ask-user-question.json`), content.

## Acceptance criteria — each with its must-fail reading
| Criterion | Entry | Must-fail reading |
|---|---|---|
| a frame is written before `request_until` returns, whatever its deadline | 4 | today's tree: 0 `channel-request` lines in the calling-thread capture — `write-first` |
| the write is bounded: a stalled wrapper and a 1 MiB frame return `SendDeadline` inside 3 s | 4 | today `Deadline` at 10 s; step 1 without the bound never returns — `send-bound` |
| a hook on a stalled wrapper reads `send-deadline` inside 1.5 s (spine and dialog), nothing appended | 5 | `send-word` |
| `send-deadline` in the hook-decision enum; an unlisted word refused | 7 | the case's own refusal row (`send-late`) |
| **the hook-decision enum = the seven words a hook writes; the pair refused there only** | 7, 5 | `hook-pair` |
| a spine hook past its deadline sends one frame and reads `deadline`; SessionEnd no direct append | 5 | `deadline-word`; not red today by construction |
| the `parser` enum = the nine emitted words; census both ways | 7 | `parser-census` |
| both schemas' `process` enum = `PROCESS_ROLES` | 7 | `process-literal` |
| every test home line validates against the edited schema | 14, 15, CI G4 | the existing gate, seen green |
| `wait_human_lines_are_linear` green; a red recorded with its kept home | 8, 14 | not reproducible without load (`inputs#I1`); the client case is its cause's red |
| guard clean · perf under `SPINE_DEADLINE` · layers `"ok":true` · CI green | 9-15, 19 | guard both sides in a clone (`.andromeda/runs/2026-12-01T15-54-24Z-phase/controls-p5.md`) |

## Controls (ids ≤ 16, each edit compiles or is a schema edit)
`send-bound` · `send-word` · `write-first` · `deadline-word` · `hook-pair` · `parser-census` · `process-literal` —
implement's one-shot `gate.py control`, `--timeout 900`.

## Expected amendments (wrap), grown by the fold
obs-plan · contract/hook-decision-detail/fail-open-codes loses its clause «no hook arm writes strict-modes-failed or
unverified-cli» (and gains `send-deadline`); obs-plan · decision/diag-schema-matches-event-enum names the
`hook-decision` detail enum among the enums held equal; the Decisions Log entry records the pair's removal beside
`send-deadline`. The rest as card 3 (`.andromeda/runs/2026-12-01T15-54-24Z-phase/p5-card-3.md`).

## Refusals met since card 3
none.

## Capabilities
None claimed.

## Beyond the plan
- Route: a CARRY on «`viola emit` lifecycle kinds» — the process role of the `viola emit` verb, its parser word and any
  emitted-kind diag word into both schemas and their obs rows with its emitter. (standing — `.andromeda/runs/2026-12-01T15-54-24Z-phase/p5-card-1.md`)
- Route: a CARRY on «Generic worker start» — the child subject of a non-Claude child into the schema with its
  `process-start` fields. (standing — `.andromeda/runs/2026-12-01T15-54-24Z-phase/p5-card-1.md`)
- Route: `cry-m2xcrnxk` stays OPEN with this chunk's reading as its hypothesis; `cry-4a26bi2q` not joined. (standing —
  `.andromeda/runs/2026-12-01T15-54-24Z-phase/p5-card-1.md`)
- The finding's CARRY on «Version done-check» (proposed — `.andromeda/runs/2026-12-01T15-54-24Z-phase/p5-card-3.md`):
  ENDED, folded into this chunk on `inputs#I5`.
