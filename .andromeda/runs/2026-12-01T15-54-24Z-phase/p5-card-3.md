# P5 review card 3 — «Diagnostics schema for adapters» (`2026-12-01-diagnostics-schema-for-adapters`)

Card 2 (`.andromeda/runs/2026-12-01T15-54-24Z-phase/p5-card-2.md`) asked fork 4 plainly; its answers are folded here
(`inputs#I4`, `.andromeda/runs/2026-12-01T15-54-24Z-phase/relay-2.md`). The plan stands at rev 6 — `landed
2026-12-01-diagnostics-schema-for-adapters/plan rev 6 · 0 new · 2 revised · 0 retired · 103 kept · tx 6424`; its render
to open: `.andromeda/cache/docs/2026-12-01-diagnostics-schema-for-adapters/plan.md` (no plan stands in a chunk's folder;
writing there changes no record until a `put`); a diff of the chunk's records:
`python -X utf8 ~/.claude/skills/andromeda-tools/scripts/rec.py diff --root . 2026-12-01-diagnostics-schema-for-adapters`.
The P5 set re-ran whole on rev 6: fence parses (19 entries), planlint 0 hits (24 step references resolved; the two
«unchanged» claims the fold made false — step 4's «unchanged in code», step 5's «No code change» — re-worded at rev 6),
research lists parsed (4), snapshots 4 of 4 cited, 0 unparsed (I4 a message, `n/a`); the baselines stand (no entry's
`run` changed, the tree untouched).

## Fork 4 — folded on the operator's own word (`inputs#I4`)
- **Step 1:** `request_until` writes on the calling thread under `SEND_DEADLINE` = 500 ms from the write's start; a
  write blocked at it (`WouldBlock` / `TimedOut`) returns a new `ChannelError::SendDeadline` (fixed message «channel
  frame could not be written in time», its row in `channel_error_display_is_a_fixed_literal`); any other write failure
  stays `Io`. The cut frame is read `Closed` by the wrapper and dropped, nothing appended.
- **Step 1, the hook half:** `deliver` → `Undelivered::SendDeadline`, `ask` → `Asked::SendDeadline`, both writing
  `hook-decision` `detail` **`send-deadline`** (the overseer's spelling; free across the tree and the masters, a code
  word); a SessionEnd so failed makes no direct append. Step 6 adds the word to the schema's `hook-decision` detail
  enum, its emitter this step.
- **Steps 9 and 10:** the client case returns `SendDeadline` inside 3 s against an endpoint that never reads and a 1 MiB
  frame (red today: `Deadline` at 10 s; red after step 1 without the bound: never returns); the hook cases read
  `send-deadline` inside 1.5 s on the spine and dialog paths, nothing appended. Step 7 adds
  `diag_line_schema_takes_send_deadline_on_a_hook_decision`.
- **Fork 4b** (the overseer's technical answer): a11y-plan's «Eight time bounds» rows stand; their expected amendment is
  dropped.
- **Census re-swept** for the new names (`Undelivered`, `Asked`, `ChannelError`, `"deadline"`, the message): 3 hits in
  the census suites and 1 file in the tests, each read, none spelling a changed call (plan §Test Commands).

## Acceptance criteria — each with its must-fail reading
| Criterion | Entry | Must-fail reading |
|---|---|---|
| a frame is written before `request_until` returns, whatever its deadline | 4 | today's tree: the calling-thread capture holds 0 `channel-request` lines — `write-first` |
| the write is bounded: a stalled wrapper and a 1 MiB frame return `SendDeadline` inside 3 s | 4 | today's tree returns `Deadline` at 10 s; step 1 without the bound never returns — `send-bound` |
| a hook on a stalled wrapper reads `send-deadline` inside 1.5 s (spine and dialog), nothing appended | 5 | `send-word` (the arm removed → `channel-unreachable`) |
| `send-deadline` stands in the schema's hook-decision enum; an unlisted word is refused | 7 | the case's own refusal row (`send-late`) |
| a spine hook past its deadline sends one frame and reads `deadline`; SessionEnd no direct append | 5 | `deadline-word`; not red today by construction |
| the `parser` enum = the nine emitted words; census both ways | 7 | `parser-census` |
| both schemas' `process` enum = `PROCESS_ROLES` | 7 | `process-literal` |
| every test home line validates against the edited schema | 14, 15, CI G4 | the existing gate, seen green |
| `wait_human_lines_are_linear` green; a red recorded with its kept home | 8, 14 | not reproducible without load (`inputs#I1`); the client case is its cause's red |
| guard clean · perf under `SPINE_DEADLINE` · layers `"ok":true` · CI green | 9-15, 19 | guard both sides in a clone (`.andromeda/runs/2026-12-01T15-54-24Z-phase/controls-p5.md`) |

## Controls (ids ≤ 16, each edit compiles)
`send-bound` · `send-word` · `write-first` · `deadline-word` · `parser-census` · `process-literal` — implement's one-shot
`gate.py control`, `--timeout 900`.

## Masters read
Every rows file and every history file whole (card 2, `inputs#I3` point 2); the rows that read reached stand in the
plan's Expected amendments (the a11y pair dropped on fork 4b).

## Expected amendments (wrap), grown by fork 4
architecture · decision/spine-hook-loses-event-not-turn, decision/hook-connect-deadline (the send bound named),
decision/sync-hooks-wait-for-the-append, contract/hook-tiers/ordering-spine · test-plan · decision/hook-connect-deadline,
decision/hook-deadline-timing, contract/viola-hook/deadline, decision/session-end-direct-append · obs-plan ·
contract/hook-decision-detail/deadline, `+ contract/hook-decision-detail/send-deadline`,
contract/hook-decision-detail/fail-open-codes, decision/diag-schema-matches-event-enum,
contract/parse-rejected-detail/control-character, the Decisions Log entries (the four reserved words; `send-deadline`)
· security-plan · contract/hook-decision-detail/deadline, `+ contract/hook-decision-detail/send-deadline`.

## Refusals met since card 2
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
- Fork 4 — the write bound (standing — `.andromeda/runs/2026-12-01T15-54-24Z-phase/p5-card-2.md`): ENDED as a held row,
  answered (`inputs#I4`) and folded into the plan.
- **A finding, for your word:** `schemas/diag-line.v1.json`'s `hook-decision` detail enum (`allOf/22`) also holds
  `strict-modes-failed` and `unverified-cli`, which no build writes there — every `hook-decision` is written at
  `src/cmd/hook.rs:404-417` and `:509-517` from the fail-open words alone, and obs ·
  log-coverage/contract/hook-decision-detail/fail-open-codes says «no hook arm writes strict-modes-failed or
  unverified-cli». By obs · decision/unemittable-schema-words-removed they leave. Proposed: a CARRY on «Version
  done-check» (its «schema … budgets at zero» line), not folded here — the route line names parser words, not this
  enum; folding it here is your word, and adds one schema edit and one case to step 6/7.
