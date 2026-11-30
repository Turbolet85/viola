CLAUDE.md ecosystem curated:
  Tier 1 (CLAUDE.md USER:session-learnings):  none
  Tier 2 (.claude/rules/*):                   + host-linux.md: "A pinned viola copy names its build in its directory … compare the two files' sha256 before calling it another build than the product"
  Proof: ~/.local/viola-product/bin/viola and ~/.viola/bin/0.1.0-fca8b516cd3f298c/viola read sha256 fca8b516cd3f298c… and md5 30af9cdf… both, by this wrap at 2026-11-30T09:03Z; the overseer's measurement first (inputs#I15); the close's false claim re-landed (tx 5860).
  Tier 3 (.claude/docs/session-learnings.md): + "A push entry fired with --run-dir into a committed run dir reads its own trail as a dirty tree"
  Proof: evidence/operator-pass-gated-2.md, entry 18 red at 2026-11-30T08:24:16Z (`git status` after: the run dir's gate trail alone modified), re-fired without --run-dir green.
                                              + "A matrix acceptance that names test cases goes stale when a later chunk renames one"
  Proof: report-gated, Spec claims disproved (v2-12: renamed case, placed=2/2 → 3/3, evidence/r4.md → evidence/r4b-2.md); outcome deviation 4 (the ref re-written).
  Filters: 0 dup · 1 task-specific · 0 conflict (→ handoff) · 0 deferred (→ handoff)
  Recurrence: the T1 `date -u` timestamp rule — this wrap typed an estimated `ts` into an evolve append (09:04:10Z against a clock of 09:03:15Z), refused by the tool (exit 3, nothing written) and re-fired from `date -u`: recurrence-despite-learning, logged, no new entry.
  CLAUDE.md size: 136/200 · T1 5.0 KB, 0 over 600 B

Decisions & corrections, each disposition:
- implement: «The overseer's direction (inputs#I13): the gated run by the letter …» — not a learning: a one-run direction.
- implement: «A gated plan's count atom can be moved by a later chunk built while the record stood gated: the re-base's count rule caught it» — not a learning: the mechanism (the gated re-base) worked as designed; nothing to change.
- implement: «A matrix acceptance naming test cases goes stale when a later chunk renames one …» — applied, Tier 3.
- close: «The overseer's technical answer at the pass: amend the UNPUSHED pre-CI commit …» — rejected, Filter 2 (task-specific to that pass); its general half applied as the Tier 3 push-entry entry.
- close: «A push entry fired with --run-dir into a run dir the pre-CI commit tracks reads its own trail write as a dirty tree» — applied, Tier 3.
- close: «This wrap's directive (inputs#I14): no question dialog for the operator; every fork to the overseer» — not a learning: this wrap's directive.
- close: «This wrap's P2 card, answered by the overseer (inputs#I15) …» — the Q1 half applied as the Tier 2 host-linux entry; the card's other answers are this wrap's dispositions, not learnings.
