## After implement
- **Report:** 2026-11-28T23-43-45Z-implement — the newest implement run of 2026-11-28-fleet-a11y-verification
  (`rec.py runs … --file '*-2026-11-28-fleet-a11y-verification.json'`, its last run line), its outcome `green` (Part
  B; Part A's run 2026-11-28T23-22-13Z-implement ended at its part boundary, its outcome read as its report).
- **Commits:** since last_wrap 2026-11-28T21:02:07Z: `55ec6edac chore(2026-11-28-fleet-a11y-verification): operator
  pre-CI commit, for the run this chunk's verdict reads` · `2f4a28d39 feat(2026-11-28-the-fleet-on-the-founder-s-host):
  the fleet on the founder's host over the fakes — gated on R4b after his real reboot` (the prior chunk's wrap commit,
  the base).
- **Operator pass:** ran in the Part B window (`evidence/operator-pass.md`, written 2026-11-29T00:12:00Z). Entry 23
  `bash scripts/agent-run.sh pre-push` green on its first firing (exit 0, 111.81 s, coverage suite `"passed":4642,
  "failed":0`, `"breaches":[]`, `history: unmoved`); entry 24 `gate.py hygiene` `clean — read 285 …`, `rec.py land`
  `unchanged · 10 file(s)`; the pre-CI commit `55ec6eda`, the tree clean after it; entry 25 the push, green, the one
  history move `refs/remotes/origin/build/viola-0.2.0 2f4a28d3→55ec6eda`; entry 26 `ci.py conclusion --sha HEAD
  --wait 1800`: `55ec6edace1c verdict: green · checks 7/7 · wall 733 s · runs ci#46204183845 completed/success`
  (fuzz-replay · lint · msrv · perf · release · supply-chain · test). The pass's end: as-left, green.
- **Changes after implement:** no commit after the pre-CI one. One directed edit of the wrap's, made before the
  new-text listing on the overseer's wrap directive (`inputs#I6`, item 3, deviation 10): `scripts/r4-up.sh`'s header
  gains a paragraph under its verdict lines — `gone=<g>` counts the board's items not live plus every gone instance
  `viola up`'s rule takes, by every one of the four words its dry run gives such an instance (`would-open`,
  `no-session`, `cwd-missing`, `session-live`), never `would-open` alone. Comment lines only (`bash -n` exit 0); the
  file is in the chunk's own list, so the scope read lists it (`scope: clean`). Adds to **Counts / qualifiers moved**
  and **Harness / gate surface**.
- **Inputs:** `inputs.py verify` (this wrap): `I1 · ../additional/viola-overseer/phase-a11y-directive.md · copy
  no-repo · unchanged` · `I2 · message: delegate viola-overseer · copy message · n/a` · `I3 ·
  ../additional/viola-overseer/relay-console-live-fixes.md · copy no-repo · unchanged` · `I4 ·
  ../additional/viola-overseer/relay-console-actions-live.md · copy no-repo · unchanged` · `I5 · message: delegate
  viola-overseer · copy message · n/a` · `I6 · ../additional/viola-overseer/wrap-a11y-directive.md · copy no-repo ·
  unchanged` · `I7 · ../additional/viola-overseer/relay-a11y-forks.md · copy no-repo · unchanged`; summary `inputs: 7
  entries — unchanged 5 · drifted 0 · vanished 0 · broken 0 · altered 0 · unreachable 0 · n/a 2 · uncited 2 ·
  unparsed 0` — the two uncited are I6 and I7, snapped at this wrap (`--step wrap`) and cited here. No DRIFT.
  - `inputs#I6` — the overseer's wrap directive (the operator away, reached only through the overseer): five items —
    whose word each row rests on; F2, F7, F8 land no row here; the report's departures closed by name; one route
    dialog minting «Console floor keys and a named up» placed first; the last card's block. It changes: the record
    goes `complete`, no capability flips; no question dialog for the operator.
  - `inputs#I7` — the operator's own answers to F1-F8 (his dialogs of 2026-11-28T23:42:59Z, 23:46:38Z, 23:47:09Z,
    read back 23:47:37Z), relayed verbatim by viola-overseer, each his chosen option label: F1 «Оставить как есть
    (Recommended)» · F2 «Только q, Ctrl-C, ресайз (Recommended)» · F3 «Оставить и записать (Recommended)» · F4
    «Оставить метку (Recommended)» · F5 «Подтвердить как есть (Recommended)» · F6 «Только правило меток
    (Recommended)» · F7 «Да, один dry-run (Recommended)» · F8 «Именованный up берёт любую (Recommended)». The forks'
    options stand in `.andromeda/runs/2026-11-28T22-08-40Z-phase/founder-forks.md`. His own words: a row landed on
    them carries no PROVISIONAL mark. Rows at this wrap: F1, F3, F5, F6 (option 1 alone); F4 moves nothing; F2, F7,
    F8 are code of the new entry, their rows at its wrap.
- **Scope:** none appended — `gate.py scope` (this wrap, after the directed edit): `scope: clean — changed 14 ·
  listed 12 · recorded 2 (companion 0 · mechanical 0 · in-intent 2 · widening 0) · absorbed 0 · excluded 240`;
  implement's two in-intent lines stand.
- **Sweep reach:** `cascade.py sweep --pre-pass` over `report-patterns.toml` (12 patterns), first firing exit 3:
  `control: r4b-resumed, r4b-gone never fired over the seven masters' pre-pass text … this refusal, the trail's
  record, is the basis of each named pattern's master zero` (`cascade-2026-11-28-fleet-a11y-verification-pre-pass.json`);
  re-fired with the ten named patterns, exit 0. Per moved fact:
  - `r4b-resumed` (Counts: the verdict line's ` resumed=<r>/<n>`, green needs `r == n`) — standing 0, the refusal its
    basis: no master site — a test-only operator-fired script's verdict grammar, stated in its header alone.
  - `r4b-gone` (Counts: `gone` widened; deviation 10's four words) — standing 0, the refusal its basis: no row names
    the count or the set; the script header states it (the directed edit above).
  - `q-wheel-line` (Expected: the question key) — design-system 1 (`contract/fleet-console-keys/question`): stale →
    set. Owner design-system.
  - `gone-rows` (Expected: gone rows) — design-system 1 (`contract/fleet-console-view/selection`): stale → set;
    layout-templates 1 (`decision/console-fleet-body-lines`): add-to → set; the gone row's cells a new design-system
    row (no site). Owners design-system, layout-templates.
  - `board-thread` (Expected: D3) — layout-templates 2: `decision/console-redraw-on-change` stale → set,
    `decision/console-agents-read-off-loop` no change (the new decision stands beside it); obs-plan 1
    (`decision/no-log-crate-bridge`, its guard name holds `read_on` in another word): a true claim sharing the token,
    no change. Owner layout-templates.
  - `one-gone-reader` (Expected: architecture) — architecture 1 (`decision/up-selection-rule`): no change HERE — the
    row is F8's, owed to the new entry with its code (`inputs#I6` item 2); the one gone reader is a new architecture
    row. Owner architecture.
  - `guard-cells` (Expected: the guards) — design-system 1 (`decision/console-one-action-at-a-time`), layout-templates
    1 (`decision/console-own-surface`), a11y-plan 2 (`decision/tui-terminal-belongs-to-child`,
    `decision/console-selection-by-gutter-mark`): each takes its guard cell (routine). Owners as named.
  - `f1-q-key` (F1) — design-system 2: `contract/fleet-console-keys/q` stale → narrowed «from the list»,
    `contract/fleet-console-keys/ctrl-c` a true claim (Ctrl-C from every mode), no change; a11y-plan 1
    (`decision/console-no-key-trap`): a true claim, no change by F1. Leaves 3: `.claude/rules/frontend.md:8` stale
    (re-derived after the row, `inputs#I7` F1), `.claude/docs/design-summary.md:49` stale («`q`, Ctrl-C (from every
    mode)»), `.claude/rules/a11y.md:19` true (Ctrl-C). Owner design-system.
  - `f3-hangup` (F3) — layout-templates 1 (`contract/cli-verbs/console`): add-to — the hangup limit; test-plan 4 and
    a11y-plan 1 (the fake agent's and the wrapped child's SIGHUP, another subject): no change. Leaves 3, another
    subject. Owner layout-templates.
  - `f5-no-key-trap` (F5) — a11y-plan 1 (`decision/console-no-key-trap`): its `state` provisional → standing, its
    words kept. Owner a11y-plan.
  - `f6-label-prefix` (F6) — design-system 1 (`decision/no-spinners-in-verb-output`), a11y-plan 1
    (`decision/no-spinners`): NO change (F6 option 2 not taken; one of the eight verb-output rows he left untouched);
    layout-templates 1 (`decision/console-key-line-fits-floor`): no change, the new rule stands beside it. The prefix
    rule a new a11y-plan row (no site). Owner a11y-plan.
  - `d6-busy-question` (deviation 6) — design-system 3: `decision/console-one-action-at-a-time` already states «any
    other action key reads busy» while a child runs, which covers `a` on a question: NOTHING (no row); the other two
    rows and 6 leaves are the board's `busy` STATUS word, another subject.
  Sweep reach: 10 patterns · 12 moved facts, 12 with a pattern (this close's count: implement's 2 Counts facts, 5
  Expected-amendments entries, and this close's 5 — F1, F3, F5, F6, deviation 6) · by line 0 lines · 0 offsets.
- **Outcome, final:**
  - supersedes «the operator pass's pre-push, hygiene and CI entries — owed to the pass»: entry 23 pre-push green,
    entry 24 hygiene clean, entry 25 the push green, entry 26 `ci#46204183845` on `55ec6eda` completed/success 7/7.
  - Deviation 1 (the PTY case's `focus` oracle), closed: over the fakes a wrapper booted outside a stand-in terminal
    has no window by ancestry, so the pause-0 → focus-0 → wheel-line path is witnessed only by the unit case
    `console_run_answer_on_a_question_pauses_then_focuses`; END TO END over the fakes the focus exit 0 and the wheel
    line after it stay unwitnessed. His live re-reading of D1 (`p5-card-2` row 6) covers it.
  - Deviation 2 (the back-dated heartbeat), closed: it goes to the new entry «Console floor keys and a named up»
    (F8), which makes a named `viola up <name>` take any gone instance and removes the back-dated heartbeat from
    `console_revive_reaches_an_ended_instance`.
  - Deviation 6 (`a` on a question reads `busy` beside a running child), closed: NOTHING — design-system
    `decision/console-one-action-at-a-time` already states it («any other action key reads busy»).
  - Deviation 8 (`console_draws_a_booted_wrapper_and_its_end` re-pointed), closed: the case pinned the pre-D2 rule
    that a stopped wrapper leaves no row; D2 (his own word, `inputs#I3`) keeps the ended instance as a gone row, so the
    re-point follows his answer; no master row stated the pre-D2 rule (the `gone-rows` pattern's
    «stopped wrapper leaves no row» alternative: 0 rows).
  - Deviation 10 (R4b-2's set), closed: stated in the script's header (the directed edit); no row names the count
    (`r4b-gone` standing 0).
  - watches: WATCH cry-2lbkqplr (the pre-push coverage merge refusing a truncated fake-agent profile) · 1 green run at
    this pass [operator entry 23, `pre-push` fired 2026-11-28T23:56:50Z: no truncated or malformed profile line] — it
    did not recur; with the route's «1 so far», 2 green runs of 3.
  - outcome basis: Setup 4's commit list (the pre-CI commit `55ec6eda`, no commit after it), the final HEAD's CI run
    `ci#46204183845` recorded in `evidence/operator-pass.md`, the pass record; implement's Outcome stands for the rest.
- **Decisions & corrections after implement:**
  - The operator's own answers F1-F8 (`inputs#I7`), each his option label, relayed verbatim by viola-overseer: rows
    at this wrap for F1, F3, F5, F6 (option 1 alone); F2, F7, F8 code of a new entry placed first, their rows at its
    wrap; F4 moves nothing.
  - The overseer's wrap directive (`inputs#I6`): the operator away, no question dialog raised; a fork of his outside
    his recorded answers goes to `founder-forks.md`, a widening outside them takes no change; an answer card wholly
    inside his recorded answers is confirmed by the overseer; D3's layout-templates rows and the architecture row of
    the one gone reader are PROVISIONAL on a delegate's word (viola-overseer, technical).
  - The F6 prefix rule lands with no guard cell: the F4 unit case its fork named was not built (no Part B step held
    it; a search of `src/console/` and `tests/tui_console.rs` for a prefix case finds none), so the row states what
    is built and names no test.
  - Sweep hazard: a pattern for the one gone reader written on its slug `up-selection-rule` lands on F8's row, which
    is NOT this wrap's to change — a hit on a row whose change belongs to a later entry is dispositioned no change.
- **Process hygiene, re-measured:** `gate.py census --comm viola --comm viola-fake-agent --comm viola-harness --comm
  foot --comm claude --comm hyprctl --args projects/viola/target` (this wrap's run dir): `census: 7 running` — none
  of this repository's `target/`; `foot` ×3, `claude` ×2 (the overseer sessions), `viola mcp` (`~/.viola/bin/…`),
  `viola wait viola-builder` (`~/.local/viola-product/bin/viola`): not this chunk's — the operator's, left running.
