# Curation — 2026-12-01-claude-default-proved-unchanged (wrap 2026-12-02T00-46-56Z-wrap)

CLAUDE.md ecosystem: no new learnings this session.
  Filters: 0 dup · 3 task-specific / below threshold · 0 conflict (→ handoff) · 0 deferred (→ handoff) · 1 recurrence (→ handoff)
  Corrections: 1, at its source — the rule clause «the fake agent's receipt, which records no argv»
  (`.claude/rules/testing.md` §What to assert, generated body) was corrected at its master: test-plan
  decision/child-argv-read-from-proc (tx 6612 why, tx 6613 except), and the cascade re-derived `.claude/rules/testing.md:40`,
  `.claude/rules/verification-harness.md:40` and `.claude/docs/tests-summary.md:50` (cascade-dispositions.md § Leaves).
  CLAUDE.md size: 136/200 · T1 5.0 KB, 0 over 600 B (`health.py check` row: «check 1 · ✓ · CLAUDE.md 136/200 lines · T1
  5.0 KB · 0 of 17 bullets over 600 B (+0.0 KB)»; its `records` row read «INDETERMINATE: `rec.py check` exited 3 —
  rec.py check: timed out after 120 s»)

## Every Decisions & corrections entry, dispositioned
Implement's (report §Decisions & corrections):
- inputs#I17 — the re-entry invocation (stop before entry 36, no window, wake or timer): not a learning — one run's
  directive, held.
- inputs#I18 — the go for R3WB and the pass: not a learning — one run's directive, followed.
- Plan premise measured false (step 7d: verify's typed children are handed `--model haiku`, no effort): rejected —
  Filter 2/4: a code fact of one command (+0.4 measurement, +0.2 detail, −0.2 task-specific = 0.4); the report and the
  test-plan row's new exception carry it.
- The step-7b red reproduced the live failure — the rig's live branch alone built an argv the rehearsal never built:
  rejected — Filter 4 no-other-home cannot fire: this wrap amended it into test-plan
  decision/rig-wrapped-arms-share-launch-pair (tx 6611, provisional); its own score 0.6 (+0.4 measurement, +0.2 detail)
  rejects at the exact threshold.
- Guard refusals (a `cd` into the skills dir; a `rec.py query` piped into `cut`): not a learning — the guard refused
  each act and the re-issue passed; the hook holds the rule.
- Sweep hazard: none new.
Earlier runs' outcome files (the report's outcome basis):
- Recurrence of `verification-harness.md` 2026-11-13 («the newest installed CLI can move between a plan and its live
  proof»), met at entry 13 (PATH's `claude` 2.1.334 against a plan asserting 2.1.333): Filter 1 dedup hit on a DEFECT
  entry → `recurrence-despite-learning`, to the handoff's Deferred learnings.
- The rig's wrapped arm built `--model haiku` after `--`, refused by `viola run` since 2026-11-23 (structural blind
  spot): same disposition as the step-7b entry — master home, test-plan decision/rig-wrapped-arms-share-launch-pair.
`## After implement` (Decisions & corrections after implement):
- inputs#I19's four directions (v3-03's words and note, the departures closed by name, the route, start nothing live):
  not a learning — this wrap's directive, carried out at P2/P5/P7.
This wrap's conversation: no operator correction. The card's add landing without `state: provisional` is pipeline
telemetry (an evolve record), never a curation candidate.

Proof (the correction at its source): report §Spec claims disproved — `src/bin/viola-fake-agent.rs:1085-1086`, the
receipt's `start` line carrying the parsed `--model` / `--effort` words.
