# Session Handoff

**Last Updated:** 2026-11-29T14:00:08Z
**Branch:** build/viola-0.2.0 · 0 ahead of origin/build/viola-0.2.0 as read at this wrap's Setup (this wrap's push lands its commit)
**Status:** clean
**Last Commit:** this wrap's chunk commit, `feat(2026-11-29-up-after-a-graceful-shutdown): …`

## Position
- Done: 2026-11-29-up-after-a-graceful-shutdown (record `complete`). An unnamed `viola up` now takes an instance
  gone before the boot unless the wrapper recorded its child's own clean exit (`child-exited`) after the newest
  start; a `session-end` decides nothing. The R4b rehearsal ends its fleet as a shutdown does. No capability claimed.
- Next: «Version done-check» (`chk-2ukbxmh5`), the epoch's one markerless entry, not started. It waits on the three
  gated records' acceptance: v2-12 and v2-28 by R4b green after the product re-pin (his word) and his next reboot;
  v2-14 and v2-15 by the console records' live readings.
- Gated (re-checked at this wrap, `route-record.md`): `gated 2026-11-28-the-fleet-on-the-founder-s-host: standing` —
  R4 not fired live. `gated 2026-11-28-fleet-console-view: standing` and `gated 2026-11-28-console-actions: standing`
  — the earlier relay's green report has no artifact in this repository (HYPOTHESIS).

## Work done
- Wrap `.andromeda/runs/2026-11-29T13-25-14Z-wrap/`: the report closed (rev 3); 16 row operations landed over
  architecture (7), security-plan (2), test-plan (5), obs-plan (2), tx 5737–5741; 17 leaf findings applied over 12
  leaves; one T1 extension (CLAUDE.md, the classifier refusal WITH a verdict).
- Main files of the chunk: `crates/viola-core/src/lib.rs` (`EventKind::ChildExited`), `crates/viola-state/src/board.rs`
  (the gone reader), `src/cmd/run.rs` (`pump_end`'s write), `src/cmd/up.rs` (`pick`), the fake agent's
  `--session-end-on-term`, `scripts/r4-up.sh`.

## Drift resolved
- architecture decision/up-selection-rule and decision/one-gone-reader on his F1/F2 (inputs#I3); the new kind's
  contract rows; test-plan's fake-agent rows and the killed-wrapper endpoint wait; obs's untraced line.

## Notes
- **Founder forks:** `.andromeda/runs/2026-11-29T13-25-14Z-wrap/founder-forks.md` (the one-gone-reader mark; two
  delegate rows). The earlier wraps' files stand too.
- **PROVISIONAL for the epoch batch:** `rec.py marks --root .`: rows 23 (18 delegate · 5 unrecorded) · entries 76.
- **Deferred learnings (carried, not curated here):** recurrence-despite-learning, host-linux.md §Processes (the
  `pgrep -f` self-match); recurrence-despite-learning, the `date -u` timestamp rule; host-linux «Transports»;
  verification-harness.md 2026-10-04 «a socket-binding test under a short /tmp root»; testing.md 2026-09-24 «wait on
  the exact line asserted». Review with `/andromeda-wrap-session --review`.
- **Desk (his to remove; nothing removed):** NEW `~/.cache/viola-r4fail-20261129T122850Z/` (step 13's old-rule
  scratch build); and as before `$XDG_RUNTIME_DIR/viola-r7/`; `~/.viola/instances/adopt-probe`;
  `$XDG_RUNTIME_DIR/viola-r5a/` and the trust record for its `typed-in/` folder; `$XDG_RUNTIME_DIR/viola-r5a1-kept/`,
  `viola-r5a2/`, `viola-r5a3/`, `viola-r5b/`, `viola-r3/`, `~/.cache/viola-adopt-probe-kept/`,
  `~/.cache/viola-r4/live-20261124T170559Z/`, `~/.cache/viola-v257-backup-2026-11-24T18-36-18Z/`;
  `~/dev/projects/viola-mutants-scratch/m5/`, `m6/` and `m6-out/`, the r2 entries' `mktemp -d` dirs under `/tmp`.
  His two old ended instances would be tried at his first reboot on the new build (his F2's price); removing them
  is his act.
- **Last failed command:** none.
- **Host:** no claude started this session; the product is not re-pinned.
