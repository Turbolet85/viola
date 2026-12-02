# Session Handoff

**Last Updated:** 2026-12-01T21:37:45Z
**Branch:** build/viola-0.3.0 · 0 ahead of origin/build/viola-0.3.0 as read at this wrap's Setup (this wrap's push lands its commit)
**Status:** clean
**Last Commit:** 2026-12-01-harness-boot-per-adapter — wrap of «Harness boot per adapter» (this wrap's commit)

## Position
- Done: «Harness boot per adapter» (`2026-12-01-harness-boot-per-adapter`) — the hook frame write bounded as a whole
  (500 ms from its start or, on the event path, the spine deadline from the hook's start, whichever first; past the cap
  one attempt that does not wait; 16 KiB per waiting attempt as mechanism), the async tier writing `send-deadline`;
  `request_until`'s `channel-response` line before its reply; `viola-harness boot --agent` with readiness, status and
  stand-ins per kind. No capability claimed. Wrap run `.andromeda/runs/2026-12-01T20-46-34Z-wrap/`, directive inputs#I5.
- The carry `cry-upsirxev` is MET (CI ci#46738315329 green 7/7 on 790be894). The folded pre-push red's cause is read
  from the code, not replayed: chunks/2026-12-01-harness-boot-per-adapter/evidence/operator-18-pre-push-red-1.txt stays
  its open reading.
- Next: «Claude default proved unchanged» (`chk-njuj27lx`), the first markerless entry — `/andromeda-phase` to promote it.
- Gated: none.

## Work done
- Masters: architecture 8 · security-plan 2 · obs-plan 3 · test-plan 5 (tx 6506–6516); 9 on the answer card Q1
  (inputs#I6) and 2 on Q2 (inputs#I7), the operator's own word relayed verbatim. Leaves: 13 findings in 6 files.
  Curation: Tier 2 ×2 (testing.md) and one correction in place (api.md 2026-12-01).
- Route: `cry-tmd3izie` (the `generic` boot arms) on «Generic worker start», `cry-7yytebhk` (the `agy` boot arms) on
  «`agy` declarative profile»; `cry-m2xcrnxk` and `cry-4a26bi2q` unchanged.

## Drift resolved
- The spine-deadline exception withdrawn: architecture `decision/spine-deadline` and `contract/hook-tiers/sync-spine`
  back byte-equal to their text before it; test-plan `contract/viola-hook/deadline` and `decision/hook-deadline-timing`
  stand true again unchanged. Two rows the card missed (`decision/hook-connect-deadline`, obs-plan
  `contract/hook-decision-detail/deadline`) caught by the claim sweep, confirmed on Q2. Fit: 1 `not_master`
  (readiness and status per kind), 1 `stands` (the stand-in census, landed as `decision/harness-scoped-path`);
  6 cross-master duplicates rejected at check 2.

## Notes
- **Deferred learnings:** `recurrence-despite-learning: testing.md 2026-11-13 «a package-scoped entry builds no
  root-package binary» (controls stand-in and agent-arg re-fired on entries 15 and 16)`; carried from before:
  `testing.md 2026-11-22 «a census needle spells a product call's arguments verbatim»` and `testing.md 2026-09-24
  «Wait on the exact line a test asserts …»`. Review with `/andromeda-wrap-session --review`.
- **Last failed command:** none.
- **Host:** no claude, window, `viola console` or timer started by this wrap; no kept test home removed.

## Session End Status
Completed normally at 2026-12-02 01:08:35
