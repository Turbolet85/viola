## After implement
- **Report:** 2026-11-30T08-13-11Z-implement — the newest implement run of 2026-11-28-the-fleet-on-the-founder-s-host
  (`rec.py runs … --file '*-2026-11-28-the-fleet-on-the-founder-s-host.json'`, its last run line), its outcome `green`
  (`outcome-2026-11-28-the-fleet-on-the-founder-s-host.md`, gated mode).
- **Commits:** since last_wrap 2026-11-29T18:16:53Z: `670409a13 feat(2026-11-29-session-workspace-restored-by-up): …`
  (the earlier wrap's own commit, not this chunk's) · `44587bfdd chore(2026-11-28-the-fleet-on-the-founder-s-host):
  operator pre-CI commit, for the run this chunk's verdict reads` (this gated run's pass; the base after the gated
  flip `2f4a28d3` is its parent `670409a1`).
- **Operator pass:** the gated run's, `evidence/operator-pass-gated-2.md` (the first pass's `evidence/operator-pass.md`
  stands):
  - entry 16 `bash scripts/agent-run.sh pre-push` green, exit 0, its document `ok:true`, coverage 4681 passed · 0
    failed;
  - entry 17 the seeded `gate.py hygiene` green: `clean — read 63 … 0 host paths kept`;
  - entry 18 the push: RED first (recorded 2026-11-30T08:24:16Z before any re-fire): the gate tool's own open-record
    write into the committed run dir's trail dirtied a tracked file, so the entry's `git diff --quiet` read it; on the
    overseer's technical answer (recorded 2026-11-30T08:43:45Z) the UNPUSHED pre-CI commit `fe2accf7a` was amended to
    `44587bfdd` carrying the dirty trail, journal and land files (no pushed commit rewritten, no force), and the entry
    re-fired without `--run-dir`: green, `670409a13..44587bfdd build/viola-0.2.0 -> build/viola-0.2.0`;
  - entry 19 `ci.py conclusion --sha HEAD`, fired without `--run-dir`: green — `44587bfdd6a6 verdict: green · checks
    7/7 · wall 1089 s · runs ci#46381503634 completed/success` (fuzz-replay · lint · msrv · perf · release ·
    supply-chain · test);
  - the pass's end: pushed `44587bfd`, CI ci#46381503634 green 7/7 — as-left.
- **Changes after implement:** no source file. The amend above (`fe2accf7a` → `44587bfdd`) carried only pipeline
  bookkeeping: the journal `.andromeda/db/log/2026-11-28T19-25-47-…ndjson`, the implement run dir's `gate-…json` and
  `rec-…json` trails (the pass record). Uncommitted at this wrap's start, the pass record's land: the journal and the
  run dir's `rec-…json` (its `rec.py land`), and the handoff.
- **Inputs:** `inputs.py verify`: `inputs: 14 entries — unchanged 8 · drifted 0 · vanished 0 · broken 0 · altered 0 ·
  unreachable 0 · n/a 6 · uncited 3 · unparsed 0`. No DRIFT. The three uncited before this close, cited here:
  - inputs#I10 · message · the overseer's route-dialog answers of the first wrap (2026-11-28T21:37:30Z, delegate,
    PROVISIONAL): the four pooled carries re-pinned to «Version done-check» — they stand there as cry-va7zl3oi ·
    cry-fmziogna · cry-ejve3s6v · cry-52renbg6;
  - inputs#I11 · `relay-r4b-gated.md` · unchanged — the relay of the FIRST R4b firing (2026-11-29, product `f73b8230`,
    boot 15:48:34Z), which also records the first reboot of 2026-11-29 (boot 10:12:02Z) whose unnamed `up` opened
    nothing;
  - inputs#I14 · `gated-wrap-fleet-host-directive.md` · unchanged — this wrap's directive (snapped `--step wrap`):
    v2-12 flips on R4b green; v2-28 said premise by premise and left gated if it flips only after the two console
    records; the operator's scope answers not re-asked, rows on his answers set standing on ONE answer card the
    overseer confirms, rows on a delegate's word stay PROVISIONAL; no question dialog for the operator, every fork to
    the overseer; no live arm.
- **Scope:** none — `gate.py scope`: `clean — changed 0 · listed 0 · recorded 0 … · excluded 16`.
- **Sweep reach:** the report's moved facts, each a pattern of `report-patterns.toml`:
  - the R4b rehearsal count `placed=2/2` → `placed=3/3` — `rehearse-count`: master zero, its basis the control
    refusal recorded in `cascade-2026-11-28-the-fleet-on-the-founder-s-host-pre-pass.json` (no master holds the
    figure); it stands in v2-12's acceptance alone — `no master site — a ledger acceptance` (P7.3's refine);
  - the renamed case `up_leaves_out_an_instance_ended_on_purpose_or_this_boot` → `up_unnamed_takes_a_shutdown_end_
    leaves_out_an_exit_or_this_boot` — `renamed-case`: master zero by the same refusal; `no master site — a ledger
    acceptance`;
  - the evidence file `evidence/r4.md` → `evidence/r4b-2.md` — `evidence-file`: master zero by the same refusal; `no
    master site — a ledger acceptance`;
  - R4b read green live (the close's fact) — `r4b-live`: standing 1, test-plan 1 — `dec-b7dyjzkw`
    (decision/window-reopen-proven-live): «proven only by the gated live reading R4; its R4b phases refuse first until
    granted» — a true claim sharing the token (the reading is now made; the rule still holds), no figure stated; the
    gated report's Expected amendment («the rehearsal figure the masters state for R4b … and its leaf») finds no
    figure in any master: none owed. Leaf 1 (`.claude/docs/tests-summary.md:51`, the same claim) and curation 1
    (`.claude/docs/session-learnings.md:17`) — the cascade's and curation's.
  - Sweep reach: 4 patterns · 4 moved facts, 4 with a pattern (the report's own count) · by line 0 lines · 0 offsets
    (the re-fire with `--pattern r4b-live`: `total (1 pattern) · 3 rows over 3 files`).
- **Outcome, final:** implement's Outcome stands, and the pass closed it: pre-push green, pushed `44587bfd`, CI
  ci#46381503634 green 7/7.
  - **v2-12, proven live.** After a real reboot of the operator's host (boot 2026-11-30T08:08:22Z) his ONE unnamed
    `viola up`, typed by him, re-opened a parent and its child of Viola's own under the product (the release build of
    `670409a1`), parent first, each resumed on its logged session id, each window back on its recorded workspace —
    `r4: green phase=after live=2 placed=2/2 order=parents-first gone=0 resumed=2/2`, exit 0, fired once at
    2026-11-30T08:14:05Z (`evidence/r4b-2.md`, inputs#I12). At that shutdown each log took a `session-end` and no
    `child-exited` (inputs#I12) — fork U1's open measurement, read.
  - **The readings before the green one, each as it was:** (1) the reboot of 2026-11-29 (boot 10:12:02Z, inputs#I11):
    his unnamed `up` opened nothing — never an R4b firing; mended by `2026-11-29-up-after-a-graceful-shutdown`; (2) the
    first R4b, 2026-11-29T15:53:10Z, after the second reboot of that day (boot 15:48:34Z, product `f73b8230`):
    `r4: red phase=after live=2 placed=1/2 order=parents-first gone=0 resumed=2/2` (`evidence/r4b.md`, final as read)
    — the hand-started root's window unplaced; mended by `2026-11-29-session-workspace-restored-by-up`.
  - **Both R4b firings ran by hand,** in the relay's form — `bash scripts/r4-up.sh "$XDG_RUNTIME_DIR/viola-r4b"
    ~/.local/viola-product/bin/viola after ~/.viola --granted` — not as the plan's gated entry, which names
    `"$(command -v viola)"` and the root `$HOME/.cache/viola-r4/after-…`: the relays (inputs#I11, inputs#I12) named the
    product's own path and a root under `$XDG_RUNTIME_DIR`, so their form was fired in place of the entry. The binary
    `command -v viola` resolves to on this host, the pinned `~/.viola/bin/0.1.0-fca8b516cd3f298c/viola`, is
    byte-identical to the product build (sha256 `fca8b516cd3f298c…`, md5 `30af9cdf…`, both read by this wrap at
    2026-11-30T09:03Z; measured first by the overseer, inputs#I15): the entry's path would have read the same build.
  - **matrix#v2-12:** `implemented` → verified at P7.3; its acceptance's three stale details (the renamed case, the
    rehearsal's `placed=2/2` now `placed=3/3`, the live line read from `evidence/r4.md` where it stands in
    `evidence/r4b-2.md`) corrected there by a premise-correction refine, old beside new, nothing weakened.
  - **matrix#v2-28:** still `planned`, gated, no ref — its acceptance needs also his readings of v2-14 (the record
    `2026-11-28-fleet-console-view`) and v2-15 (`2026-11-28-console-actions`), both still gated, and his own
    confirmation; it cannot verify at this wrap.
  - watches: `WATCH: the pre-push coverage merge refusing a truncated fake-agent profile` (cry-wuy6ly7z) — green at the
    first pass's entry 16 (2026-11-28T20:44:00Z) and at this pass's entry 16 (2026-11-30, `ok:true`, 4681 passed):
    2 green runs of the subject, 2 of 3, advancing.
  - Outcome basis: Setup 4's commit list (`44587bfdd` alone past the gated base `670409a1`), the final HEAD's CI run
    ci#46381503634 (`evidence/operator-pass-gated-2.md`), the pass record.
- **Decisions & corrections after implement:**
  - The overseer's technical answer at the pass (recorded 2026-11-30T08:43:45Z): amend the UNPUSHED pre-CI commit to
    carry the trail the gate tool dirtied, and fire the push and the CI read without `--run-dir` so no tracked trail is
    written — `evidence/operator-pass-gated-2.md`.
  - A push entry fired with `--run-dir` into a run dir the pre-CI commit tracks reads its own trail write as a dirty
    tree: `gate.py`'s open-record write lands before the entry's `git diff --quiet` — same record.
  - This wrap's directive (inputs#I14): no question dialog for the operator; every fork to the overseer.
  - This wrap's P2 card, answered by the overseer (delegate, technical, inputs#I15): Q1 rejected a proposed test-plan
    row binding gated readings to the product's path, its why («PATH can resolve to a pinned older copy») false — the
    pinned copy is the product build itself; the answer card confirmed security-plan `amd-bswkjh5s` as resting on
    the operator's own F-R answer (ratified, tx 5859); v2-28 released onto «Version done-check», or a follow-up
    directly ahead of it in this epoch.
- **Process hygiene, re-measured:** `gate.py census` (this run dir): `census: 5 running`, none this chunk's — the two
  overseer `foot` terminals, a bare `foot`, the pinned `viola mcp` of the host plugin, the product's `viola wait` (the
  overseer's). Left on disk, nothing removed: `$XDG_RUNTIME_DIR/viola-r4b` (two empty 0700 dirs `user/`, `no-claude/`);
  the instance `child-a` in his home, live — his to end or keep.
