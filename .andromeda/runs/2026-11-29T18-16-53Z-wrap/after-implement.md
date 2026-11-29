## After implement
- **Report:** 2026-11-29T17-27-14Z-implement — the newest implement run of 2026-11-29-session-workspace-restored-by-up
  (`rec.py runs … --file '*-2026-11-29-session-workspace-restored-by-up.json'`, its last run line), its outcome `green`
  (written 2026-11-29T17:51:35Z).
- **Commits:** since `last_wrap` 2026-11-29T16:13:43Z: `0923dc32e chore(2026-11-29-session-workspace-restored-by-up):
  operator pre-CI commit, for the run this chunk's verdict reads` — the only one (`git log --format='%h %s'
  b0ce571b3..HEAD`).
- **Operator pass:** run in the implement window on the operator's direction (`evidence/operator-pass.md`). Entry
  `bash scripts/agent-run.sh pre-push` green (exit 0, 113.75 s; its document `"ok":true`, coverage suite 4681 passed ·
  0 failed); `gate.py hygiene` `clean — read 279 … 0 host paths kept`; `rec.py land` tx 5802; the pre-CI commit
  `0923dc32`; the push green (`refs/remotes/origin/build/viola-0.2.0 b0ce571b→0923dc32`, the intended move);
  `ci.py conclusion --sha HEAD --wait 1800`: `0923dc32ea7b verdict: green · checks 7/7 · wall 1137 s · runs
  ci#46292380352 completed/success` (fuzz-replay · lint · msrv · perf · release · supply-chain · test). The pass's
  end: as-left green, no fix after the pre-CI commit.
- **Changes after implement:** none — no commit after the pre-CI one; the pass record and its land are the only
  change after it (uncommitted, carried by this wrap).
- **Inputs:** `inputs.py verify`: `inputs: 4 entries — unchanged 4 · drifted 0 · vanished 0 · broken 0 · altered 0 ·
  unreachable 0 · n/a 0 · uncited 1 · unparsed 0`. I1 · `../additional/viola-overseer/phase-window-place-directive.md`
  · copy no-repo · unchanged; I2 · `../additional/viola-overseer/window-place-route-adaptation.md` · copy no-repo ·
  unchanged; I3 · `../additional/viola-overseer/relay-window-place-p3.md` · copy no-repo · unchanged; I4 ·
  `../additional/viola-overseer/wrap-window-place-directive.md` · copy no-repo · unchanged — the overseer's wrap
  directive, snapped `--step wrap` by this wrap (cited here: inputs#I4). It changes: whose word each changed row rests
  on (inputs#I3: his own F1–F3 of 2026-11-29, read back at 17:15:22Z — F2 «Да, только чтение» IS the answer card's
  word for the widened rows; the overseer's T1–T5 PROVISIONAL where a delegate's row); no question dialog for the
  operator (a fork of his outside his answers to `founder-forks.md`, a widening outside them its no-change option);
  one route card, record `complete`, no entry minted; nothing live.
- **Scope:** none — the wrap's scope read appended no line: `scope: clean — changed 19 · listed 10 · recorded 9
  (companion 6 · mechanical 0 · in-intent 3 · widening 0) · absorbed 0 · excluded 229` (implement's record rev 4
  stands).
- **Sweep reach:** `cascade.py sweep --pre-pass` over `report-patterns.toml`; its first firing refused (exit 3):
  `start-record`, `stand-in` never fired over the seven masters at 0923dc32 — that refusal (trail
  `cascade-2026-11-29-session-workspace-restored-by-up-pre-pass.json`) is the basis of each one's master zero; re-fired
  with the other four.
  - the run-log `hyprctl-probe` pair (+2 a start where `hyprctl` resolves) · `probe-pair` · standing 2 (obs-plan 2):
    `contract/start-trust-log/trust-record` a true claim sharing the token (the run role file) — no change;
    `contract/diag-subject/hyprctl-probe` holds (the pair around each spawn; a start is one more caller) — no change.
  - the R4b `placed=<p>/<w>` rule (`<w>` every live instance) · `r4b-placed` · standing 1 (test-plan 1):
    `decision/window-reopen-proven-live` a true claim sharing the token (R4 the live proof) — no change; the rule
    stands in `scripts/r4-up.sh` alone, no master site.
  - a start with no window step's `window` line 0 → 1 on a read · `window-line` · standing 8 (architecture 2 ·
    security-plan 1 · test-plan 1 · obs-plan 4): STALE ×5 — architecture `contract/wrapper-event-appends/window`,
    test-plan `contract/run-start-events/order`, obs-plan `contract/run-start-events/window-line`,
    `decision/window-line-untraced`, `contract/run-start-spans/span-chain`; HOLDS ×3 — architecture
    `contract/instance-snapshot/window` (its replay rule stands; the nothing-read keep is its expected add, P2's),
    security-plan `decision/window-record-kept-to-snapshot-and-event-log` (more starts write it, where it says),
    obs-plan `contract/run-span-attributes/run-window` (the field `outcome` alone; `nothing-read` a value of it).
  - `start_record` / `window_read` (plan step 4's «`Some` arm alone» disproved) · `start-record` · master zero (the
    refusal) — no master site: a code shape.
  - the test stand-in compositor and its census (plan Part C's «five hits» disproved) · `stand-in` · master zero (the
    refusal) — owner test-plan, a new row (Expected amendments).
  - the start's ancestor walk (a third beside open's and focus's) · `ancestor-walk` · standing 2 (security-plan 2):
    `decision/open-ancestor-walk-in-memory`, `decision/focus-ancestor-walk-in-memory` true claims sharing the token —
    no change; owner security-plan, a new third row beside them.
  - Expected amendments, each by its pattern: security-plan `decision/window-step-moves-own-terminal-window` ·
    `window-line` (the row is not in its listing: other wording — owner security-plan, P2's read);
    architecture `contract/wrapper-event-appends/window`, `contract/instance-snapshot/window` · `window-line`;
    obs-plan's four · `window-line`; test-plan `contract/run-start-events/order` · `window-line`; design-system
    `contract/placement-word/unplaced` · `window-line` (not in its listing: other wording — owner design-system);
    test-plan the stand-in row · `stand-in`; security-plan the third walk · `ancestor-walk`.
  - Sweep reach: 4 patterns · 13 moved facts, 13 with a pattern (the report's own count: 3 counts moved · 2 claims
    disproved · 8 expected amendments; 2 of the 6 patterns refused unfired) · by line 0 lines · 0 offsets.
- **Outcome, final:** supersedes «`bash scripts/agent-run.sh pre-push`, `gate.py hygiene`, the push, `ci.py
  conclusion --sha HEAD --wait 1800` — `not run — leg operator` (the operator pass's)»: pre-push green · hygiene clean ·
  push green · CI `ci#46292380352` on `0923dc32` green 7/7 (`evidence/operator-pass.md`). Supersedes «`pre-push` and CI
  are the operator pass's»: both green. Every acceptance criterion re-asserted against the final diff: no fix moved
  one — implement's Outcome stands. Watches: none folded. Outcome basis: Setup 4's commit list (the pre-CI commit
  alone), the final HEAD's CI run in `evidence/operator-pass.md`, the pass record; implement's report for the rest.
  Named limit of his F1 answer, read from the code (not a mend): a start makes ONE `clients` read
  (`read_own_window`, `src/run/window.rs`), inside `start` after the trust step and before the first snapshot and
  the child's spawn (`src/cmd/run.rs`), under the seam's per-read `HYPRCTL_DEADLINE` (5 s) with no `WINDOW_WAIT` poll;
  T3 «a shorter bound … without a new row»: none was taken — the seam's one deadline row bounds the read, the
  step's 5 s poll is not run. So a terminal a host launcher maps and then MOVES to another workspace within its first
  second records the workspace `clients` lists at the instant of that one read — the pre-move one when the read lands
  first, the post-move one after; a window not yet listed reads `nothing-read` and the start keeps the record of a
  real recovered snapshot (T2). Nothing re-reads it during the session's life: the record stands until the next start.
- **Decisions & corrections after implement:** none during the pass (`evidence/operator-pass.md` records no fix and no
  ruling). The wrap directive (inputs#I4) carries the rulings this wrap acts on, listed under **Inputs**.
- **Process hygiene, re-measured:** `gate.py census` (this run dir; comm viola · viola-fake-agent · foot · hyprctl ·
  viola-harness · args `projects/viola/target`): `census: 5 running`, none this chunk's — the two overseer `foot`
  terminals and a bare `foot` (the host's), the host plugin's pinned `viola mcp`, the product's `viola wait` (the
  overseer's).
