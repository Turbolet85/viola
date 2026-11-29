# Session Handoff

**Last Updated:** 2026-11-29T10:25:21Z
**Branch:** build/viola-0.2.0 · 0 ahead of origin/build/viola-0.2.0 as read at this wrap's Setup (this wrap's push lands its commit)
**Status:** clean
**Last Commit:** chore(route): operator-requested adaptation — 0-pending wrap (a new head entry «Up after a graceful shutdown»)

## Position
- Done: 2026-11-29-console-floor-keys-and-a-named-up (record `complete`); 0 pending, 3 gated.
- Next: «Up after a graceful shutdown» (`chk-jmsbdsjs`, the new head, ahead of «Version done-check»), on the
  operator's answers relayed by the overseer (`.andromeda/runs/2026-11-29T10-23-35Z-wrap/inputs/I1-shutdown-up-route-adaptation.md.txt`).
  After a host reboot one unnamed `viola up` reopens every instance that was live at the shutdown, parents first, and
  none that was ended on purpose. Its research is how to tell the two apart; «on purpose» is his fork at its P3. It
  also makes the R4b rehearsal end its fleet as a shutdown does. It claims no capability.
- Gated (re-checked at this wrap): `gated 2026-11-28-the-fleet-on-the-founder-s-host: standing` — the live reading of
  2026-11-29 read red on the unnamed `up`, R4b not fired; v2-12 and v2-28 are read by R4b at his next reboot, after the
  new head is built and the product re-pinned. `2026-11-28-fleet-console-view` and `2026-11-28-console-actions`: the
  relay reports his live re-reading of 2026-11-29 green on both. HYPOTHESIS: relayed only, with no artifact in this
  repository; their gated runs read it.

## Work done
- 0-pending route adaptation (`.andromeda/runs/2026-11-29T10-23-35Z-wrap/adaptation-record.md`): new entry tx 5696
  with 4 carries, one carry rewritten tx 5697 (an `abstained` `RED:` token). No master touched, no curation.
- The host record's `BLOCKED-ON` was not re-worded. The letter gives no door («A falsified premise on a `gated` line has
  no path: a frozen line is never edited»). Its new words ride the new head's carry `cry-bm7jsphx`.

## Drift resolved
- none (no chunk wrapped, no master touched).

## Notes
- **Founder forks:** `.andromeda/runs/2026-11-29T03-07-40Z-wrap/founder-forks.md` still stands (F7's row is held out of
  the master and needs his word; M1 is PROVISIONAL). The earlier wraps' files stand too.
- **PROVISIONAL for the epoch batch:** `rec.py marks --root .`: rows 22 (18 delegate · 4 unrecorded) · entries 74.
- **Deferred learnings (carried, not curated here):** recurrence-despite-learning, host-linux.md §Processes (the
  `pgrep -f` self-match); recurrence-despite-learning, the `date -u` timestamp rule; host-linux «Transports»;
  verification-harness.md 2026-10-04 «a socket-binding test under a short /tmp root»; testing.md 2026-09-24 «wait on
  the exact line asserted». Review with `/andromeda-wrap-session --review`.
- **Desk (his to remove; nothing removed):** `$XDG_RUNTIME_DIR/viola-r7/`; `~/.viola/instances/adopt-probe`;
  `$XDG_RUNTIME_DIR/viola-r5a/` and the trust record for its `typed-in/` folder; `$XDG_RUNTIME_DIR/viola-r5a1-kept/`,
  `viola-r5a2/`, `viola-r5a3/`, `viola-r5b/`, `viola-r3/`, `~/.cache/viola-adopt-probe-kept/`,
  `~/.cache/viola-r4/live-20261124T170559Z/`, `~/.cache/viola-v257-backup-2026-11-24T18-36-18Z/`;
  `~/dev/projects/viola-mutants-scratch/m5/`, `m6/` and `m6-out/`, the r2 entries' `mktemp -d` dirs under `/tmp`.
  This session also rebuilt `target/release/viola` at 0899ca0d (sha256 `8a0f83fa…09824`); it was not installed.
- **Last failed command:** none.
- **Host:** rebooted 2026-11-29T10:12:02Z (relay). PATH's claude was not re-read; no claude started this session.

## Session End Status
Completed normally at 2026-11-29 13:12:57
