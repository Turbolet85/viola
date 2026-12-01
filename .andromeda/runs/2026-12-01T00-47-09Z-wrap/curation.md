# Curation — 2026-11-30-agent-adapter-seam (wrap 2026-12-01T00-47-09Z-wrap)

CLAUDE.md ecosystem curated:
  Tier 1 (CLAUDE.md USER:session-learnings):  none
  Tier 2 (.claude/rules/*):                   + testing.md: "A census of the files that name a crate reads every comment and doc string too, so predict its allow-list with the census's own walk (every product source root it reads), never a narrower grep: a `src/`-only count missed a module doc naming the crate under `crates/*/src`." (confidence 0.8)
    Proof: plan step 10 predicted 23 allow-list entries from a `src/`-only grep; `only_the_named_files_name_the_claude_adapter` measured 21 and its walk over `crates/*/src` read `crates/viola-state/src/stamps.rs`'s module doc as a namer (report, Spec claims disproved; Decisions & corrections «Sweep hazard»). Signals: verified by measurement +0.4 · specific technical detail +0.2 · reached no other durable home +0.2 (no master row, no route annotation, no rule or detector row holds it) = 0.8.
  Tier 3 (.claude/docs/session-learnings.md): none
  Filters: 0 dup · 4 task-specific · 0 conflict (→ handoff) · 0 deferred (→ handoff)
  No-other-home: "a crate-namer census reads comments; predict it with the census's own walk"
  CLAUDE.md size: 136/200 · T1 5.0 KB, 0 over 600 B (health.py check 1: `check 1 · ✓ · CLAUDE.md 136/200 lines · T1 5.0 KB · 0 of 17 bullets over 600 B (+0.0 KB)`)

Dispositions, every *Decisions & corrections* entry (implement's, then `## After implement`'s):
- implement · Bash guard refusals (cd ×2, heredoc to a file ×1, pipe into tail ×1) — not a learning: each act is already refused by the guard hook that names its form.
- implement · «the build is COLD» did not hold (P1's cargo check warmed `target/`) — rejected, Filter 2: task-specific to that run.
- implement · Sweep hazard: a namer census keyed on the crate name reads comments too — applied, Tier 2 testing.md (above).
- after implement · inputs#I5, the route files ride the operator pre-CI commit — rejected, Filter 2: a ruling for this chunk's pass.
- after implement · inputs#I6, the pre-push red pinned open, owner named at the wrap — not a learning: routed to the route (a carry on «Hook parsing and readiness behind the seam», P5).
- after implement · operator entries fire with no `--run-dir` (the push's clean-tree assert read the tool's trail) — duplicate: `.claude/docs/session-learnings.md` «2026-11-30 — A push entry fired with `--run-dir` into a committed run dir reads its own trail as a dirty tree» states it; a recurrence of a recorded defect → handoff Deferred learnings as `recurrence-despite-learning`.
- after implement · inputs#I7, the wrap directive's rulings (the switch word, OF-1/2/3 provisional) — not a learning: landed in the masters and the route.
- after implement · Sweep hazard: the `allow-list` token matches the masters' licence, span-field and log-source allow-lists — rejected, Filter 2: task-specific to this wrap's pattern.
