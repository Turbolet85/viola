@leaf_group group=security-plan+obs-plan
@leaf_read leaf=.claude/rules/ci.md lines=36
last: - 2026-11-20: A WATCH's green run read from CI counts only o
@leaf_stands n=1 leaf=.claude/rules/ci.md line=11
because: Dependency Security still pins every action by full commit SHA with a version comment, sets least workflow permissions, holds the cargo-deny and zizmor audits and bars event values inside run, so the pointer still names what it holds.
@leaf_stands n=2 leaf=.claude/rules/ci.md line=12
because: CI Integration still makes every gate fail closed, runs G2, G4 and the secret scan after a failed step, and uploads artifacts only when the job's secret scan succeeded, with the perf scan output uploaded only when that scan fails per security-plan's perf-uploads-scan-gated.
