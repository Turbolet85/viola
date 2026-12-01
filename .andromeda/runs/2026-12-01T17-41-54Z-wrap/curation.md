# Curation — 2026-12-01-diagnostics-schema-for-adapters (wrap 2026-12-01T17-41-54Z-wrap)

CLAUDE.md ecosystem curated:
  Tier 1 (CLAUDE.md USER:session-learnings):  none
  Tier 2 (.claude/rules/*):                   + api.md: "A stream's send timeout (`set_send_timeout`, Linux `SO_SNDTIMEO`) cuts only a blocked `send` that moves no byte, never a whole `write_all` …"
                                              + testing.md: "A case that walks `schemas/diag-line.v1.json` for one event's closed `detail` enum takes the `allOf` branch whose `then` closes `detail` …"
  Tier 3 (.claude/docs/session-learnings.md): none
  Filters: 0 dup · 0 task-specific · 0 conflict (→ handoff) · 0 deferred (→ handoff)
  No-other-home: none
  Extended: none

## Applied
- api.md (Session Additions, tx 6455) — the per-send bound of a stream send timeout.
  Proof: implement's report, Spec claims disproved «SEND_DEADLINE = 500 ms from the write's start» (Linux `SO_SNDTIMEO` bounds each `send` that moves no byte); measured by `client_request_until_bounds_its_write_to_a_wrapper_that_never_reads` (`crates/viola-channel/src/client.rs:439`) and the chunk's `evidence/measure-unix-send-buffer.md` (a 1 MiB write failed `EAGAIN` after 303 ms with 300 ms set, on a never-read peer); the operator was told the wider bound (inputs#I7 item 2).
- testing.md (Session Additions, tx 6456) — the `allOf` branch whose `then` closes `detail`.
  Proof: implement's report, Decisions & corrections «Sweep hazard: a schema walk for the `hook-decision` detail enum must pick the `allOf` branch whose `then` closes `detail` — the first branch whose `if` names `hook-decision` only pins `message` (`branch_of` takes the key)»; the case `…_detail_enum_equals_the_detail_literals` in `tests/contract_diag_schema.rs`.

## Decisions & corrections — each entry's disposition
Implement's:
- Research omitted `crates/viola-channel/src/lib.rs`; recorded as a companion and admitted by `gate.py guard` — not a learning: the scope record and the guard worked as designed.
- Bash guard refused two `cd` calls, each re-issued once with absolute paths — not a learning: host-linux.md already rules absolute anchoring.
- Sweep hazard (the `allOf` branch) — applied, Tier 2 testing.md.
- The operator's directive (no live session, `date -u`, no wake or timer, the red-by-wording stop, the pass in the window) — not a learning: each clause already stands (CLAUDE.md USER:session-learnings on timestamps and wakes) or is this run's instruction.
After implement's (inputs#I7):
- item 1 (the rows land on his own two answers; the card old beside new) — not a learning: the pipeline's answer-card form, this wrap's instruction.
- item 2 (the rows say what is built; the built bound narrower than told; the total bound owed as a carry) — applied as its durable technical half, Tier 2 api.md; the carry is P5's.
- item 3 (the departures closed by name) — not a learning: closed in the rows and the close.
- item 4 (the route adaptation) — not a learning: P5's.
- item 5 (the last card) — not a learning: this wrap's instruction.
This conversation:
- the answer card's answers (inputs#I8) — not a learning: rulings on this chunk's rows.

CLAUDE.md size: 136/200 · T1 5.0 KB, 0 over 600 B (`health.py check` check 1: «CLAUDE.md 136/200 lines · T1 5.0 KB · 0 of 17 bullets over 600 B (+0.0 KB)»).
