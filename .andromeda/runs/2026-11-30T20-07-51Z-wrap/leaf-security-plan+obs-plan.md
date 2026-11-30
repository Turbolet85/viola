@leaf_group group=security-plan+obs-plan
@leaf_read leaf=.claude/rules/ci.md lines=37
last: - 2026-11-20: A WATCH's green run read from CI counts only o
@leaf_stands n=1 leaf=.claude/rules/ci.md line=11
because: §Dependency Security still holds every action pinned by full commit SHA with a version comment (dec actions-pinned-by-sha), least workflow permissions, the cargo-deny and zizmor audits and the event-values-through-env ban.
@leaf_stands n=2 leaf=.claude/rules/ci.md line=12
because: §9 CI Integration still says the gates fail closed, G2 and G4 run if always() and the secret scan always runs, and every artifact uploads only when the job's secret scan succeeded, the perf scan output only when it fails.
@leaf_stands n=3 leaf=.claude/rules/ci.md line=15
because: no row of either source states the amendment rule otherwise, and the pins, permissions and gates the line guards remain rows of these masters.
