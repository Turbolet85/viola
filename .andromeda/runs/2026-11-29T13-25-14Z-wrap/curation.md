# Curation — 2026-11-29-up-after-a-graceful-shutdown (wrap 2026-11-29T13-25-14Z-wrap)

CLAUDE.md ecosystem curated:
  Tier 1 (CLAUDE.md USER:session-learnings):  0 new
  Tier 2 (.claude/rules/*):                   0
  Tier 3 (.claude/docs/session-learnings.md): 0
  Filters: 3 dup · 3 task-specific · 0 conflict · 0 deferred
  Extended: T1/CLAUDE.md: "A tool call refused with no verdict by the permission classifier is a transient outage…" + "a refusal WITH a verdict is not routed around either — no scratch clone, no hand run of the refused act; the step is reported not done with the refusal as its reason, and its fail side stands on what was measured before"
    Proof: implement's report, Deviations «Step 13 not done» and Decisions & corrections: the classifier's verdict «Destructive or Unwanted Actions» on the hand run of a scratch clone's `scripts/r4-up.sh … after --rehearse`; delegate viola-overseer's ruling inputs#I5 (not routed around, by the operator's hand or the tool's clone; P4's measured red stands as the fail side); `evidence/r4-fail.md`.
  CLAUDE.md size: 136/200 lines · T1 5.0 KB · 0 of 17 bullets over 600 B

## Dispositions, every Decisions & corrections entry
- implement · the classifier's refusal of the scratch clone's r4-up.sh, the delegate's word inputs#I5 — extended (T1, above).
- implement · sweep hazard: `Wrapper::stop()` drops its `StampedHome`, so a case reading the events log after a stop takes `stop_keep` — rejected, Filter 1 dup: its home is now the master row test-plan decision/events-read-after-stop-keeps-the-home (tx 5739), re-derived into `.claude/rules/testing.md:35` and `.claude/rules/verification-harness.md:42` by the cascade.
- implement · Bash-guard refusals re-issued once each — not a learning: guard refusals that cost their one re-issue (`guard-refused`, telemetry).
- after implement · none during the pass — nothing to weigh.
- after implement · the wrap directive (no question dialog; whose word each row rests on) — rejected, Filter 2 task-specific: this wrap's own direction.
- after implement · the leftover `~/.cache/viola-r4fail-20261129T122850Z/` for the desk — rejected, Filter 2 task-specific: the handoff carries it.
- conversation · a SIGKILLed multi-threaded wrapper's leader reads gone while its threads still hold the listener — rejected, Filter 1 dup: its home is the master row test-plan decision/killed-wrapper-endpoint-wait (tx 5739), re-derived into `.claude/rules/verification-harness.md:42`.
- conversation · a TOML literal string holds no doubled quote (main's cascade patterns file) — rejected, Filter 2 task-specific: one tool's grammar, recorded as an in-pass correction (telemetry).
- conversation · a gate entry's own `timeout` key wins over `--timeout` — rejected, Filter 1: implement's report and its friction carry it; the gate tool's contract, not this project's.
