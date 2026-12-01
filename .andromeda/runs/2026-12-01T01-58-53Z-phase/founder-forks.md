# Founder forks — 2026-12-01-hook-and-readiness-seam (written 2026-12-01T02:36:55Z, P4)

The operator is AWAY (inputs#I1): no dialog was raised. The fork below is his; the driving overseer ruled that this
chunk takes NEITHER arm (inputs#I2): the chunk stays a pure move, no expectation edited, `src/cmd/hook.rs`'s `deliver`
keeps `notify`. OF-1, OF-2 and OF-3 stand as `.andromeda/runs/2026-11-30T23-13-25Z-phase/founder-forks.md` wrote them
(sealed), his word owed.

## OF-4 — The hook-order red (`cry-q23354ui`): loosen the test, or change the wire

The red: `hook_stop_failure_names_the_cause_of_each_cli_error_word` (`tests/hook_events.rs`) read two of 15 turn-end
causes swapped at «Agent adapter seam»'s operator entry 32. Cause, re-read at HEAD fd5feb05 (research
`doc:2026-12-01-hook-and-readiness-seam/research`): `viola hook` sends `hook.event` by `Client::notify` and exits
(`src/cmd/hook.rs:586`); the wrapper's channel server serves one `channel-conn` thread a connection
(`crates/viola-channel/src/server.rs:148`); the fake agent waits for each hook to exit before the next, so two hooks'
appends race only inside the wrapper. No master row promises the events log's order across hooks (searched all seven
masters by subject; `contract/hook-tiers/ordering-spine` promises timing only).

1. **Arm A — the hook waits for the append.** `deliver` sends `hook.event` as a request bounded by the hook's own
   750 ms deadline (`Client::request_until`); the wrapper already answers such a request `null` after the append
   (`src/cmd/run.rs:240`), so no wrapper change. Price: five standing wire rows rewritten — architecture
   `contract/channel-methods/hook-event` and `contract/hook-event/notification`, security-plan
   `contract/wrapper-channel-methods/hook-event`, obs-plan `contract/corr-by-event/channel`, test-plan
   `contract/log-event-corr/channel-request`; every spine hook's duration grows by the append, inside its 750 ms
   deadline and the 1 s `decision/spine-deadline` / `decision/spine-hook-budget`; a send's paste holds the flight guard
   up to `PASTE_BOUND` (5 s), so a hook can pass its deadline after its frame went out — a new fail-open detail is
   needed; a reply now crosses back to the hook, which may read as the «Boundary widening» escalate pattern
   (`rul-r74hshif`). It mends the product race below.
2. **Arm B — the test reads its 15 causes as counts per cause.** One existing expectation moves (the one assertion in
   `tests/hook_events.rs`); no mapping coverage is lost — `api_error_cause_maps_every_cli_error_word`
   (`crates/viola-agent-claude/src/hook.rs`) pins each error word to its cause. Price: the product race stays standing.
3. **Neither, now (taken in this chunk, the overseer's ruling, inputs#I2).** The red stays open on its carry; a
   pre-push or CI red on that ONE case is recorded beside the carry, never re-run for green, and stops no pass. The
   carry is re-pinned at this chunk's wrap to the entry that takes his answer.

**Residual either way but A:** the product race — the wrapper's turn and wheel logic reads order (the running-turn
mark, the fired-wake relabel of `decision/human-prompt-confirms-wheel-take`), and two closely spaced hooks can land
reversed in `events.ndjson`. Unmeasured live.

## Answers
- OF-4: neither arm in this chunk, on the overseer's ruling (inputs#I2); the operator's own word owed.
