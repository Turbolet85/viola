CLAUDE.md ecosystem curated:
  Tier 1 (CLAUDE.md USER:session-learnings):  none
  Tier 2 (.claude/rules/*):                   none
  Tier 3 (.claude/docs/session-learnings.md): + "A frame-verb count in the masters names one of two sets"
    Proof: the P1 site sweep (report-patterns.toml, pattern frame-verbs, sweep-pre-pass-1.1.txt) read «six frame
    verbs» rows true-looking beside «nine» rows; `grep -n refuse_untrusted src/cmd/*.rs` (10 sites, seven frame verbs)
    against `grep 'client::connect('` (9 verbs) split them into two sets; the boundary read-back added architecture
    contract/cli-exit-21/strict-modes-failed. Signals: verified by measurement +0.4 · specific technical detail +0.2
    · no other durable home +0.2 (no master states the two sets; the residual carries the stale rows, not the
    hazard) = 0.8. Filter 2 keep: a sweep hazard.
  Filters: 0 dup · 0 task-specific · 0 conflict (→ handoff) · 0 deferred (→ handoff) · 2 below threshold
  No-other-home: "A frame-verb count in the masters names one of two sets"
  CLAUDE.md size: 136/200 · T1 5.0 KB, 0 over 600 B

Decisions & corrections, each weighed:
- (implement) A plan approve is answered on PreToolUse, never PermissionRequest — rejected, Filter 4: 0.6 (measurement
  +0.4, detail +0.2), no conditional signal: test-plan contract/hook-decision/plan-approve already holds it.
- (implement) A gate control's per-control --timeout yields to its entry's own timeout key — rejected, Filter 4: 0.6
  (measurement +0.4, detail +0.2), no conditional signal: gate-contract §Control states it (the pipeline's letter).
- (implement) Guard refusal: a cd into the skill's references dir — not a learning: a guard refusal that cost its one
  re-issue (the hook already blocks the act).
- (implement) Guard refusal: a cat heredoc to a scratch script — not a learning, as above.
- (implement) Guard refusal: a pipeline tool piped into awk — not a learning, as above.
- (implement) The operator's invocation directives held — not a learning: a directive followed, no correction.
- (close) The pass record holds no correction or ruling — nothing to weigh.
- (close) The wrap directive inputs#I5 — not a learning: its rulings are applied by this wrap (P2, P5, P7), a
  directive of this chunk alone.
- (close) Sweep hazard: a frame-verb count reads two sets — applied, Tier 3 (above).
- (this window) Guard refusals: a cd into the work dir and the run dir, a pipeline tool piped into tail — not a
  learning: each re-issued once, the hook blocking the act.
