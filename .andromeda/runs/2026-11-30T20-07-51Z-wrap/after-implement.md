## After implement
- **Report:** 2026-11-30T19-31-15Z-implement — the newest implement run of 2026-11-30-version-done-check (`rec.py runs
  --kind '*-implement' --file '*-2026-11-30-version-done-check.json'`, its last run line), its outcome `green`.
- **Commits:** since last_wrap 2026-11-30T17:16:05Z (the `state` view): `d882674ce chore(2026-11-30-version-done-check):
  operator pre-CI commit, for the run this chunk's verdict reads` — the one commit of `git log 2a15c082..HEAD`.
- **Operator pass:** run in the implement window (`evidence/operator-pass.md`, written 2026-11-30T20:06:58Z).
  - Entry 13 (pre-push) green: coverage 4691 passed, 0 failed, gate ok; entry 14 (census) green, `runs 40 · passed 40 ·
    profiles 320 · refused 0` (`evidence/prepush-and-census.txt`).
  - Entries 15 · 16 · 17 (v2-28 · v2-31 · v2-30 readings) green, last line 1 each (`evidence/operator-readings.txt`).
  - Entry 18 hygiene `hygiene: clean — read 241 …` (`evidence/operator-hygiene.txt`); land tx 6001; the pre-CI commit
    d882674ce; entry 19 push green (`refs/remotes/origin/build/viola-0.2.0 2a15c082→d882674c`).
  - Entry 20 `ci.py conclusion --sha HEAD --wait 1800`: `d882674ce8c1 verdict: green · checks 7/7 · wall 965 s · runs
    ci#46499527224 completed/success` (fuzz-replay · lint · msrv · perf · release · supply-chain · test). G2 zero
    panics: `test (ubuntu-latest) · G2 zero panics · success`, `perf (ubuntu-latest) · G2 zero panics · success`.
  - As-left: the final HEAD d882674ce read green; no fix commit.
- **Changes after implement:** none — no commit after the pre-CI one; no directed edit of the wrap's.
- **Inputs:** `inputs.py verify` (this wrap): `inputs: 5 entries — unchanged 4 · drifted 0 · vanished 0 · broken 0 ·
  altered 0 · unreachable 0 · n/a 1 · uncited 1 · unparsed 0`.
  - I1 · `../additional/viola-overseer/phase-done-check-0.2.0-directive.md` · copy · unchanged
  - I2 · `~/.viola/ledger/stamps.json` · copy · unchanged
  - I3 · `../additional/viola-overseer/relay-done-check-p3.md` · copy · unchanged
  - I4 · message, the session driver viola-overseer carrying the P5 card · copy · n/a (a message has no live source)
  - I5 · `../additional/viola-overseer/wrap-done-check-0.2.0-directive.md` · copy · unchanged — snapped at this wrap
    (`--step wrap`), cited here (inputs#I5; `verify` printed it UNCITED before this close existed). The overseer's wrap
    directive. What it changes:
    - v2-28, v2-31 and v2-30 flip on the operator's OWN recorded words — v2-28 «Подтверждаю (Recommended)»
      2026-11-30T12:09:41Z; v2-31 «Да, verified (Recommended)» and v2-30 «Verified на этом чтении (Recommended)»
      (inputs#I3). A row resting on the P5 `yes` (inputs#I4, delegate viola-overseer) alone lands `state:
      provisional`.
    - The expected amendments as the P5 card named them, the design-system start list gaining `adopt` only if the
      code's list holds it (read: it does — `src/cmd/adopt.rs:158` calls `run::start`, whose bind refusal is
      `src/cmd/run.rs:476` `socket-dir-refused`); old beside new for every cell a bound shortens.
    - The route adaptation: the card's «Beyond the plan» rows by name (inputs#I4, carried by implement's report
      verbatim); after this wrap no markerless entry and no homeless carry stands.
    - Two leftovers of the 2026-11-30T17-16-05Z boundary wrap ride this wrap if its letter gives a door: (a) obs-plan's
      history sidecar holds no heading for marker `2026-11-17-cli-machine-contract`; (b) v2-28's release paragraph
      names the retired entry `chk-hiipxr5m`.
    - The version's close: what the letter orders at a version's last wrap; the Epoch 7 diagnosis and code audit not
      run here.
- **Scope:** none — this wrap's scope read appended no line: `scope: clean — changed 12 · listed 11 · recorded 1
  (companion 0 · mechanical 0 · in-intent 1 · widening 0) · absorbed 0 · excluded 238` (the one recorded line is
  implement's, `src/bin/viola-fake-agent/foot.rs` · in-intent).
- **Sweep reach:** `cascade.py sweep --pre-pass --patterns-file .andromeda/runs/2026-11-30T20-07-51Z-wrap/report-patterns.toml`
  (baseline d882674c; trail `cascade-2026-11-30-version-done-check-pre-pass.json`; listing `sweep-pre-pass-1.1.txt`).
  - **frame-verbs** (the frame-verb count, 8 → 9 with `switch`; token `security_negatives_socket_dir`) — standing 39:
    architecture 4 · security-plan 6 · design-system 4 · layout-templates 2 · test-plan 11 · obs-plan 8 · a11y-plan 4.
    - stale, this chunk's fact (4): obs-plan `contract/socket-dir-refused-exit/codes` (ctr-4xjxwogo, «the eight CLI frame
      verbs»); obs-plan `contract/process-exit-detail/server-verify-failed` (ctr-aeg4yl52, «The eight CLI frame
      verbs»); design-system `contract/refusal-hints/server-verify` (ctr-oguzcxzn, «the eight frame-writing verbs»);
      security-plan `decision/frame-verb-check-order` (dec-nsrvmuyo) — its why «runs link and unlink alongside the
      other six frame verbs»: the test now runs seven others (`switch` joined `VERBS`, 9 elements). The fourth is a
      site the plan's list did not name.
    - stale, pre-existing — the strict-modes count, not this chunk's change (2): test-plan
      `contract/strict-modes-refusal/21` (ctr-jpab56xa, «the six frame verbs printing the instance pair») and obs-plan
      `contract/strict-modes-refusal-exit/21` (ctr-4yotlmdu, «The six frame verbs, link / unlink, focus and up's board
      scan»). Basis: `grep -n "refuse_untrusted" src/cmd/*.rs` — 10 call sites (last, pause, answer, link, switch,
      wait, release, focus, send, plus the definition in client.rs); the frame verbs among them are send, wait, last,
      answer, pause, release and switch = seven, as design-system ctr-nrpvfuyp already states («the seven frame
      verbs' strict-modes refusals»). `switch` gained its strict-modes refusal at 2026-11-24-switching-a-session-s-model-and-effort.
    - true, its count already nine or seven (3): design-system ctr-nqctqkhe («nine frame-writing verbs»), test-plan
      ctr-hjfzl3cb («the nine frame verbs»), design-system ctr-nrpvfuyp («seven frame verbs' strict-modes»).
    - true claim sharing the token, no count or list (30): the other rows — «frame verbs» as a class, and the
      `guard: security_negatives_socket_dir` rows (security-plan dec-qmrhmmvs, dec-qnxvsl7p; test-plan dec-h5ijfepd;
      obs-plan dec-6b66qhf4), whose guard keeps its name.
  - **verb-list** (a list of the frame verbs naming `link` and `unlink`, read for a list of eight without `switch`) —
    standing 73: architecture 19 · security-plan 14 · design-system 13 · layout-templates 6 · test-plan 8 · obs-plan 10 ·
    a11y-plan 3.
    - stale, this chunk's fact (3): architecture `contract/cli-exit-21/socket-dir-refused` (ctr-wzinpktt, «On send,
      wait, last, answer, pause, release, link and unlink»); design-system `contract/log-detail-codes/socket-dir-refused`
      (ctr-o5gyoqsr, the same eight, its start list «at `run`'s and `revive`'s start» lacking `adopt`, which the code
      holds); design-system `contract/log-detail-codes/server-verify-failed` (ctr-o7dtyhm7, the same eight at the
      server-verification refusal — a site the plan's list did not name; `switch` reaches `client::connect` at
      `src/cmd/switch.rs:111`).
    - stale, pre-existing — the instance-check lists (2): test-plan `decision/instance-check-before-role-file`
      (dec-gwjhbrmz, «viola link, unlink, send, wait, last, answer, pause and release run the instance check»: `switch`
      (`src/cmd/switch.rs:40`) and `focus` (`src/cmd/focus.rs:38`) run it too); obs-plan
      `decision/instance-source-per-role` (dec-3yrm5k42, «cli verbs that act on an instance (send, wait, last, answer,
      pause, release, link, unlink) take the target argument»: `switch` and `focus` take it too).
    - true, a list already holding `switch` (7): security-plan dec-pmdeyzjd; design-system ctr-p2ulheic, ctr-pwvbecet;
      layout-templates ctr-l7oek6er; obs-plan ctr-7tjreakr, dec-4vztpgai; a11y-plan ctr-36u6i5xh.
    - true claim sharing the token (61): rows about the link and unlink verbs themselves (their channel methods,
      output, exit codes, params, records, the MCP tool list, the console's `handoff:` row, the spoken phraseology),
      the strict-modes non-frame list of design-system ctr-nrpvfuyp and the not-running hint list of layout-templates
      ctr-l6ftkizo — none a frame-verb connect list.
    - (the counts above: 3 + 2 + 7 + 61 = 73.)
  - **switch-busy** (a switch busy only from its request to the new child's `session-start`, `SendSlot::begin_switch`)
    — standing 1: security-plan 1. add-to (1): security-plan `decision/switch-refusal-order` (dec-ste6arna), its
    running-turn rung gaining the window — the plan's expected amendment.
  - Expected amendments, owners: obs-plan ×2 (frame-verbs), architecture ×1 (verb-list), design-system ×2 (frame-verbs
    1, verb-list 1), security-plan ×1 (switch-busy); `architecture · contract/hook-event/appended-line` not carried
    (implement's disposition; no master site moves).
  - Spec claims disproved: both are plan claims — `no master site — a plan's wording (step 6's fixture, the controls'
    per-control --timeout)`.
  - Sweep reach: 3 patterns · 4 moved facts, 2 with a pattern (the report's own count: the frame-verb count and the
    switch busy window; the two plan claims have no master site) · by line 0 lines · 0 offsets.
- **Outcome, final:**
  - supersedes «Every gate green on Linux and zero unlogged panics: rest on the `ci.py` operator entry at the final
    HEAD — the operator pass's, not yet read»: met — ci#46499527224 over d882674ce8c1 `verdict: green · checks 7/7`,
    G2 zero panics success in `test` and `perf`.
  - supersedes «`gate.py hygiene` · `git diff --quiet && git diff --cached --quiet && git push` · `ci.py conclusion
    --sha HEAD --wait 1800` — not run by implement: the operator pass's»: green · green · green (entries 18 · 19 · 20,
    `evidence/operator-pass.md`).
  - (version done test) every capability of the 37 verified or deferred: read at this wrap's P7.3 by the coverage
    gate and the `coverage_line` view, its word on the wrap's last card.
  - Watches: none folded.
  - Outcome basis: Setup 4's commit list (d882674ce alone), the final HEAD's CI run ci#46499527224 in
    `evidence/operator-pass.md`, the pass record; implement's report for what only it holds.
- **Decisions & corrections after implement:**
  - The pass record holds no correction or ruling (`evidence/operator-pass.md` §Corrections or rulings: none).
  - The wrap directive (inputs#I5): the three capabilities flip on the operator's own recorded words; a row resting on
    the P5 `yes` alone lands `state: provisional`; the design-system start list gains `adopt` only as the code holds it
    (it does); no real `claude`, no live `scripts/r*.sh` arm, no scheduled wake or timer, every time from `date -u`;
    the Epoch 7 diagnosis and code audit not run here.
  - Sweep hazard: a frame-verb count reads two different sets — the socket-directory and server-verify sets reached at
    `client::connect` (nine with `switch`), and the strict-modes set refused by `client::refuse_untrusted` (seven frame
    verbs, beside `link` / `unlink` / `focus`); a pattern on «frame verbs» alone lists both, and each count is read
    against its own call.
- **Process hygiene, re-measured:** `gate.py census --comm viola --comm foot --comm viola-fake-agen --comm
  cargo-nextest --args projects/viola/target` (this wrap's run dir): `census: 5 running` — foot ×3 (the overseer's and
  the host's), the pinned 0.1.0 `viola mcp`, the product's `viola wait viola-builder`; none started by this chunk's
  runs or this wrap.
