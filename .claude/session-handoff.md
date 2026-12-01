# Session Handoff

**Last Updated:** 2026-12-01T11:41:30Z
**Branch:** build/viola-0.3.0 · 0 ahead of origin/build/viola-0.3.0 as read at this wrap's Setup (this wrap's push lands its commit)
**Status:** clean
**Last Commit:** 2026-12-01-hook-delivery-waits-for-the-append — wrap of «Hook delivery waits for the append» (this wrap's commit)

## Position
- Done: «Hook delivery waits for the append» (`2026-12-01-hook-delivery-waits-for-the-append`) — spine and SessionEnd
  hooks send `hook.event` as a request and wait for the append inside 750 ms; the async tier keeps the notification;
  no capability claimed. Wrap run `.andromeda/runs/2026-12-01T11-04-11Z-wrap/`, directive inputs#I13.
- Next: «Launch profile per adapter» (`chk-wpgji2fx`), the first markerless entry — `/andromeda-phase` to promote it.
- Gated: none.

## Work done
- Masters: architecture 8 · security-plan 4 · test-plan 3 · obs-plan 4 (tx 6312–6315), all on one answer card, the
  operator's own word (inputs#I14). Leaves: 7 findings in 5 files. Curation: no new entry.
- Route: `cry-k6r4ahic` met; two carries on «`viola emit` lifecycle kinds» (the `hook_events` intermittent red, the
  channel debug case); `res-wmwjrte7` re-worded to its two open parts; `res-ha2bqp5g` noted, still standing.

## Drift resolved
- Fit `not_master`, not landed: `decision/hook-tier-split-from-agent-contract` (type 4),
  `decision/spine-hook-order-at-unit-tier` (type 5). Four cross-master duplicates rejected at check 2.

## Notes
- **Deferred learnings:** `recurrence-despite-learning: testing.md 2026-09-24 «Wait on the exact line a test asserts …,
  never on an earlier sibling»` — `tests/hook_agent_kind.rs` took its baseline after `boot` waited on the event line,
  while the boot hook's later lines raced it (mended at this chunk). Carried from before as well — review with
  `/andromeda-wrap-session --review`.
- **Last failed command:** none.
- **Host:** no claude, window, `viola console` or timer started by this wrap; no kept test home removed.

## Session End Status
Completed normally at 2026-12-01 15:00:01
