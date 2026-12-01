## After implement
- **Report:** 2026-12-01T06-47-47Z-implement — the newest implement run of 2026-12-01-agent-selection-and-kind
  (`rec.py runs --kind '*-implement' --file '*-2026-12-01-agent-selection-and-kind.json'`, its last run line), its
  outcome `green` (`outcome-2026-12-01-agent-selection-and-kind.md`: «Outcome: green (on the chunk's own gates; one red
  by the plan's own wording)»).
- **Commits:** since `last_wrap` 2026-12-01T03:27:47Z: `1d5522876` chore(2026-12-01-hook-and-readiness-seam): wrap Part
  2 of the adapter seam (the prior wrap's own commit) · `2e6cfff8f` chore(2026-12-01-agent-selection-and-kind): operator
  pre-CI commit, for the run this chunk's verdict reads. The pass's commits from the base `1d552287`: `2e6cfff8f` alone.
- **Operator pass:** run in implement's window (evidence/operator-pass.md, written 2026-12-01T07:35:01Z). Entries
  24–26 (boot smoke) green, fired by implement P3 (evidence/smoke-operator-24-26.txt); 27 `bash scripts/agent-run.sh
  pre-push` green, exit 0, 127.8 s, coverage 4715 passed · 0 failed (evidence/operator-27-pre-push.txt); 28
  `gate.py hygiene` `hygiene: clean` (evidence/operator-28-hygiene.txt); 29 the push green, `history moved:
  refs/remotes/origin/build/viola-0.3.0 1d552287→2e6cfff8`; 30 `ci.py conclusion --sha HEAD --wait 1800` —
  `2e6cfff8fb29 verdict: green · checks 7/7 · wall 1105 s · runs ci#46596989961 completed/success` (fuzz-replay ·
  lint · msrv · perf · release · supply-chain · test) (evidence/operator-29-30-push-and-ci.txt). The pass's end:
  as-left — HEAD `2e6cfff8f` pushed, CI green on it; the overseer re-read it at 2026-12-01T07:36:00Z: tree `2e6cfff8` =
  upstream, ci#46596989961 green 7 of 7 (inputs#I5).
- **Changes after implement:** none — no commit after the pre-CI one, no fix commit (operator-pass.md «Commits after
  the pre-CI commit: none»); no directed edit of the wrap's.
- **Inputs:** `inputs.py verify` (fired before this close): I1 · ../additional/viola-overseer/phase-agent-kind-directive.md
  · copy no-repo · unchanged; I2 · ../additional/viola-overseer/relay-agent-kind-p3.md · copy no-repo · unchanged (the
  operator's own answers: the widening «Разрешаю», K1, K2, OF-1, OF-2, OF-3, OF-4); I3 · message (the P5 word yes,
  delegate viola-overseer) · n/a; I4 · message (delegate viola-overseer, technical: E12) · n/a; I5 ·
  ../additional/viola-overseer/wrap-agent-kind-directive.md · copy no-repo · unchanged — UNCITED at that firing, cited
  here: the wrap directive, snapped `--step wrap` at this wrap. It changes: v3-01 (on the operator's OF-1 soft reading,
  its line refined to that reading by his own word, the five not-promised points kept in its note) and v3-04 flip; the
  widening rows (`--agent` in `decision/open-closed-argument-allowlist` and `decision/launch-flags-checked`, with a
  Decisions Log entry) and the other expected amendments land on inputs#I2; OF-3's row
  `decision/second-agent-sibling-crate` re-written, the provisional marks set standing; «Hook delivery waits for the
  append» minted as the next entry; entry 13 recorded as a red of the plan's wording on the overseer's technical word.
  Summary: `inputs: 5 entries — unchanged 3 · drifted 0 · vanished 0 · broken 0 · altered 0 · unreachable 0 · n/a 2 ·
  uncited 1 · unparsed 0` (the uncited one I5, cited by this bullet). No DRIFT.
- **Scope:** none appended by the wrap — `gate.py scope`: `scope: clean — changed 24 · listed 23 · recorded 1
  (companion 1 · mechanical 0 · in-intent 0 · widening 0) · absorbed 0 · excluded 242` (the one record line
  implement's: `tests/cli_instance_state.rs` companion, delegate viola-overseer, inputs#I4).
- **Sweep reach:** `cascade.py sweep --pre-pass` over `report-patterns.toml` (trail
  `cascade-2026-12-01-agent-selection-and-kind-pre-pass.json`); the first firing refused (exit 3) with `control:
  agent-flag, namers, expectations never fired over the seven masters' pre-pass text` — that refusal is each named
  pattern's master zero; re-fired with the twelve others, exit 0. Per moved fact:
  - the `launch` line's data keys 2 → 3 — `launch-data`: standing 3, architecture 3 (`contract/viola-channel-methods`
    switch answer `ctr-qd4d52i7` — a switch reply `{model, effort}`, a true claim sharing the token, unchanged: the reply
    carries no kind; `contract/event-data/launch` `ctr-xw4xo2fx` — stale, amend; `contract/instance-snapshot/launch`
    `ctr-wjadxiye` — stale, amend); leaves 5 (cascade's).
  - the snapshot `launch` member 2 → 3 fields — `snap-launch`: standing 2, architecture 1 (`ctr-wjadxiye`, stale) ·
    security-plan 1 (`decision/launch-pair-kept-to-snapshot-and-event-log` `dec-62b4vb7f`, names the kind beside the
    pair — amend).
  - a switch writes the recorded kind — `appends-launch`: standing 2, architecture 2
    (`contract/wrapper-event-appends/launch` `ctr-yemjpoxs` — amend; `ctr-t3m4inxx`, the window line after a switch's
    `launch` line — true, unchanged).
  - `--agent` on run, open, hook — `agent-flag`: master zero (the refusal above); the new
    `contract/viola-cli-arguments` row(s) are adds; owner architecture.
  - `contract/cli-verbs/open` — `verb-open`: standing 2, architecture 1 (`ctr-3g45airy`, amend) · layout-templates 1
    (`ctr-lsboc7mb`, amend).
  - `contract/cli-verbs/run` — `verb-run`: standing 1, layout-templates 1 (`ctr-mwmuxurd`, amend).
  - `decision/open-closed-argument-allowlist` — `open-allowlist`: standing 1, security-plan 1 (`dec-z6izmek6`, amend,
    the widening).
  - `decision/launch-flags-checked` — `launch-flags`: standing 1, security-plan 1 (`dec-yklnwv7k`, amend, the widening).
  - `decision/launch-pair-kept-to-snapshot-and-event-log` — `pair-kept`: standing 1, security-plan 1 (`dec-62b4vb7f`,
    amend).
  - the kind authenticates nothing — `pair-authn`: standing 1, security-plan 1
    (`decision/launch-pair-authenticates-nothing` `dec-5no5pony`, the precedent; a new row beside it — add).
  - `decision/fixed-phraseology-vocabulary` — `phraseology`: standing 1, design-system 1 (`dec-nok77hz3`, amend: the
    agent word `claude`).
  - `decision/second-agent-sibling-crate` — `sibling-crate`: standing 1, architecture 1 (`dec-yarxguwe`, re-write,
    OF-3).
  - `decision/claude-first-behind-adapter-contract` — `claude-first`: standing 1, architecture 1 (`dec-ycv6ekql`; only
    if fit reads the operation a master's).
  - the census list `CLAUDE_ADAPTER_NAMERS` unchanged at 11 — `namers`: master zero (the refusal above) — no master
    site, a test's list.
  - the expectations edited 11 → 12 and the plan's «eleven» disproved — `expectations`: master zero (the refusal
    above) — no master site, a plan-and-ledger fact.
  Sweep reach: 12 patterns · 15 moved facts, 15 with a pattern (this close's own count) · by line 0 lines · 0 offsets.
- **Outcome, final:** implement's Outcome stands, with: the operator pass green (above) — CI ci#46596989961 green 7/7
  on HEAD `2e6cfff8f`, pre-push green (4715 passed · 0 failed); the OF-4 case
  `hook_stop_failure_names_the_cause_of_each_cli_error_word` not red in pre-push nor CI. Entry 13 (the `--diff-filter=M`
  preservation guard) stays red by the plan's own wording: its fixed list names five modified test files, the sixth
  `tests/cli_instance_state.rs` (E12, inputs#I4) — recorded at P7.1 as `red — the plan's wording`, on the overseer's
  technical word given once in the wrap directive (inputs#I5 item 4), not the operator's own word for that line. The
  acceptance «(tests) exactly the eleven expectations E1-E11 are edited» read against twelve — UNMET as written; E12
  edited on the delegate viola-overseer's technical word (inputs#I4) as the class the operator's K1 word («Пишут все»,
  inputs#I2) covers, not his own word for that line. The added case `adopt_records_claude_as_its_kind` (a witness
  extended for v3-04's adopt clause, testing.md 2026-10-06) stands. `cry-ykuvtygj`'s module-doc point: implement mended
  `tests/contract_agent_seam.rs`'s module doc (lines 2-6, the new-text listing) to the soft reading. Outcome basis:
  Setup 4's commit list (`2e6cfff8f` alone past the base), the final HEAD's CI run in evidence/, the pass record.
- **Decisions & corrections after implement:** the wrap directive (inputs#I5): v3-01 flips on the operator's OF-1 soft
  reading, its ledger line refined to it on his word (inputs#I2), the five not-promised points kept in its note; v3-02
  not claimed; entry 13's red recorded once as the plan's wording on the overseer's technical word; any other path in
  that diff would stop the wrap. No correction or ruling during the pass (operator-pass.md «none»).
- **Process hygiene, re-measured:** `gate.py census --args projects/viola/target/debug/viola` at the wrap — `census:
  none running` (own tree excluded: 8).
