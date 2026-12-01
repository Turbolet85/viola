# P5 review card 2 — «Diagnostics schema for adapters» (`2026-12-01-diagnostics-schema-for-adapters`)

Folds the review of card 1 (`inputs#I3`, `.andromeda/runs/2026-12-01T15-54-24Z-phase/p5-card-1.md`). The plan stands at
rev 4 — `landed 2026-12-01-diagnostics-schema-for-adapters/plan rev 4 · 11 new · 12 revised · 0 retired · 79 kept · tx
6421`; its render to open: `.andromeda/cache/docs/2026-12-01-diagnostics-schema-for-adapters/plan.md` (no plan stands in
a chunk's folder; writing there changes no record until a `put`); a diff of the chunk's records:
`python -X utf8 ~/.claude/skills/andromeda-tools/scripts/rec.py diff --root . 2026-12-01-diagnostics-schema-for-adapters`.
The P5 set re-ran whole on rev 4: fence parses (19 entries), planlint 0 hits (24 step references resolved), research
lists parsed (4), snapshots 3 of 3 unchanged and cited, 0 unparsed; the baselines stand (no entry's `run` changed, the
tree untouched).

## Point 1 — the bound the mend removes (`inputs#I3` 1)
**The write CAN block** (measured, `.andromeda/cache/chunks/2026-12-01-diagnostics-schema-for-adapters/evidence/measure-unix-send-buffer.md`):
a fresh Unix stream connection whose peer never reads takes 180 224 B, then a blocking write waits without bound;
with `SO_SNDTIMEO` 300 ms a 1 MiB write failed `EAGAIN` after 303 ms. A hook frame reaches `MAX_FRAME`, 16 MiB
(security-plan · decision/max-frame-shared-cap). No timeout stands today (the relay's search, re-run: 0 hits). So no
proof of «cannot block» exists, and the plan bounds the write:
- **Step 1:** `request_until` sets `set_send_timeout(Some(SEND_DEADLINE))` before the write — `SEND_DEADLINE` = **500 ms**,
  a new `pub const` in `crates/viola-channel/src/client.rs`, fixed from the write's start (never the budget left, so a
  frame a reading wrapper takes always goes out). Against the budgets: a normal start ends by the 750 ms reply
  deadline; a stalled wrapper costs at most write-start + 500 ms — under SessionEnd's 1.5 s budget while the write
  starts before 1 s, far under the CLI's 5 s spine `timeout`; a relation case pins `SEND_DEADLINE < SPINE_DEADLINE`.
- **The detail word:** a write cut at the bound is `ChannelError::Io` → `channel-unreachable` — no new word. The cut
  frame reaches the wrapper with no `\n`, read `Closed` and dropped, nothing appended (`frame.rs:32-39`); SessionEnd
  makes no direct append for it, as today's helper-thread write did not.
- **The case that fails for that cause (step 9):** an endpoint bound and never served, a 1 MiB `params`, a 10 s
  deadline, the result read on a thread under 3 s: red on today's tree (it returns `Deadline` at 10 s), red after step
  1 without the bound (it never returns), green at ~500 ms with it; control `send-bound`. **Step 10:** the hook on a
  stalled wrapper reads `channel-unreachable` inside 1.5 s, nothing appended.
- **HELD — fork 4, asked plainly now (below):** the bound reaches master rows beyond the operator's answer to fork 2:
  architecture · decision/hook-connect-deadline · obs-plan and security-plan · contract/hook-decision-detail/channel-unreachable ·
  test-plan · decision/hook-deadline-timing, contract/viola-hook/deadline, decision/session-end-direct-append ·
  a11y-plan · decision/time-bounds-never-on-human and its twin («Eight time bounds», which count no hook bound today).
  Step 1's bound and steps 9-10 are not built until his own answer is on record; nothing else of the plan waits on it.

## Point 2 — the letter's P4 read (`inputs#I3` 2)
Read whole now: the security-plan, test-plan, design-system, layout-templates and a11y-plan rows files and the
security-plan and test-plan histories (every rows file and history file of the run, whole). The whole read **changed the
plan**: it reached rows the search had missed — test-plan · decision/hook-deadline-timing («Spine hooks exit within the
spine deadline, SessionEnd within about one second») and contract/viola-hook/deadline, test-plan ·
decision/session-end-direct-append, a11y-plan · decision/time-bounds-never-on-human and decision/time-bounds-fall-on-the-driver,
and security-plan · decision/max-frame-shared-cap, the size that makes point 1's bound owed. Each now stands in the plan's
Expected amendments or in fork 4. design-system and layout-templates: nothing reached.

## Acceptance criteria — each with its must-fail reading
| Criterion | Entry | Must-fail reading |
|---|---|---|
| a frame is written before `request_until` returns, whatever its deadline | 4 | today's tree: the calling-thread capture holds 0 `channel-request` lines — `write-first` |
| **(HELD)** the write is bounded: a stalled wrapper and a 1 MiB frame return `Io` inside 3 s | 4 | today's tree returns `Deadline` at 10 s; step 1 without the bound never returns — `send-bound` |
| **(HELD)** a hook on a stalled wrapper reads `channel-unreachable` inside 1.5 s, nothing appended | 5 | — the same bound; `send-bound` read through it |
| a spine hook past its deadline sends one frame and reads `deadline`; SessionEnd no direct append | 5 | `deadline-word`; not red today by construction |
| the `parser` enum = the nine emitted words; census both ways | 7 | `parser-census` |
| both schemas' `process` enum = `PROCESS_ROLES` | 7 | `process-literal` |
| every test home line validates against the edited schema | 14, 15, CI G4 | the existing gate, seen green |
| `wait_human_lines_are_linear` green; a red recorded with its kept home | 8, 14 | not reproducible without load (`inputs#I1`); the client case is its cause's red |
| guard clean · perf under `SPINE_DEADLINE` · layers `"ok":true` · CI green | 9-15, 19 | guard both sides in a clone (`.andromeda/runs/2026-12-01T15-54-24Z-phase/controls-p5.md`) |

## Controls (ids ≤ 16, each edit compiles)
`send-bound` (client.rs: the `set_send_timeout` call removed) · `write-first` · `deadline-word` · `parser-census` ·
`process-literal` — implement's one-shot `gate.py control`, `--timeout 900`.

## Baselines (unchanged since card 1, the tree untouched)
4 green 172/172 · 6 green 136/136 · 7 green 127/127 · 8 green 13/13 · 9 green, both sides controlled · 10 green
(session-start mean 12.3 ms, the others 2.2-2.3) · 11 green · 12 recorded, QUIET · 14 green 726/726.

## Refusals met since card 1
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
- Fork 4 — the write bound, held for the operator's own answer: the bound, its number and the rows it reaches (above).
