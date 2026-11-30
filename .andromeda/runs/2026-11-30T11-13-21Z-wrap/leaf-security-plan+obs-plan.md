@leaf_group group=security-plan+obs-plan
@leaf_read leaf=.claude/rules/ci.md lines=36
last: - 2026-11-20: A WATCH's green run read from CI counts only on
@leaf_stands n=1 leaf=.claude/rules/ci.md line=11
because: Dependency Security still holds every action pinned by full commit SHA with a version comment (decision/actions-pinned-by-sha), least workflow permissions, the cargo-deny and zizmor audits and the workflow bans the line points to.
@leaf_stands n=2 leaf=.claude/rules/ci.md line=12
because: CI Integration still says the gates fail closed, G2, G4 and the secret scan run after a failed step, and uploads go only on a passing secret scan, with the perf scan output uploaded only when that scan fails (decision/perf-uploads-scan-gated).
