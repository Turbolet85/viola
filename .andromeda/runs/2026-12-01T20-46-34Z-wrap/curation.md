# Curation — 2026-12-01-harness-boot-per-adapter (wrap 2026-12-01T20-46-34Z-wrap)

CLAUDE.md ecosystem curated:
  Tier 1 (CLAUDE.md USER:session-learnings):  none
  Tier 2 (.claude/rules/*):                   + testing.md: "A test layer that tells the channel client's `channel-response` line from the server's keys on the thread that writes it …" (confidence 0.8)
                                              + testing.md: "A «before» measure taken right after a boot … first reads that the boot fires the hook at all …" (confidence 0.8)
                                              ~ api.md 2026-12-01: corrected in place (a correction, cap-exempt)
  Tier 3 (.claude/docs/session-learnings.md): none
  Filters: 0 dup · 4 task-specific / not a learning · 0 conflict · 0 deferred (1 recurrence → handoff)
  No-other-home: "a channel-response layer keys on the writing thread, never on srv_conn" · "a before-measure after a boot first reads that the boot fires its hook"
  CLAUDE.md size: 136/200 · T1 5.0 KB, 0 over 600 B (health.py check 1)

## Applied
- testing.md 2026-12-01 (srv_conn) — measured +0.4 · technical detail +0.2 · no other home +0.2 = 0.8; Tier 2, test
  authoring (registry: testing.md).
  Proof: evidence/prepush-red-fold.md, 2026-12-01T20:17:18Z — the layer keyed on the absence of `srv_conn` read GREEN
  over the old product (2.005 s, the server's line held); re-keyed on the thread name it read RED 3 of 3 (left 0).
- testing.md 2026-12-01 (boot fires no hook) — measured +0.4 · technical detail +0.2 · no other home +0.2 = 0.8;
  Tier 2, test authoring.
  Proof: evidence/prepush-red-fold.md — the wait added to `hook_fail_open::hook_refused_by_the_instance_check_fails_open_and_writes_nothing`
  timed out in all 5 cases of block firing 2 («timed out waiting for the boot hook's hook-decision», receipt lines 0);
  its kept home held no `hook-builder.ndjson`; reverted (the file equals a1e98080's).
- api.md 2026-12-01 — CORRECTED in place, `[corrected 2026-12-01: …]`: the entry said a send timeout «cuts only a blocked
  `send` that moves no byte, never a whole `write_all`» and to «name such a bound per blocked send»; measured, one large
  `send` to a steady reader is no bound either (Linux re-arms the timeout per buffer allocation).
  Proof: evidence/red-before-green.md, the middle reading — a 4 MiB write to a reader taking 4096 B per 20 ms ran past
  3 s; capped at 16 KiB per waiting attempt, 0.517 s / 0.509 s. Routed here by the cascade (cascade-dispositions.md,
  «Curation homes on the claim»).

## Every Decisions & corrections entry, dispositioned
Implement's:
1. `SO_SNDTIMEO` re-armed per buffer allocation inside one send → corrected at api.md 2026-12-01 (above); the master's
   home is architecture decision/hook-frame-send-bound's `why` (P2, Q1).
2. Recurrence of testing.md 2026-11-13 (package-scoped control entries UNREPRODUCED in the clone) → a dedup hit on a
   DEFECT entry: `recurrence-despite-learning` → the handoff's Deferred learnings.
3. The guard's allow-list and the companions → not a learning: the mechanism working (`guard: clean`).
4. Guard refusals, one re-issue each (a `cd`, a pipe into `grep`) → not a learning: `guard-refused`, the guard holding.
5. The pre-push red's fold directed by the operator's message and inputs#I4 → not a learning: a ruling for this
   chunk's case (Filter 2).
6. A channel-response layer cannot key on `srv_conn` → applied, testing.md (above).
7. A before-measure after a boot must check the boot fires its hook → applied, testing.md (above).
8. No other operator word; the directive kept → not a learning.
The close's (`## After implement`):
9. The wrap directive (inputs#I5): one answer card for the re-changed rows, the cap and the one attempt marked as the
   overseer's → not a learning: this chunk's procedure, carried by the card and the sidecar entries.
10. The pass's one ruling (the fold) → as 5.
This wrap's conversation:
11. The card missed two rows of the same claim (Q2) → not a session learning: pipeline telemetry (the reconcile
    checkpoint's `contract.cascade-miss`), never curated.
