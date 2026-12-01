@leaf_group group=test-plan-1
@leaf_read leaf=.claude/docs/tests-summary.md lines=65
last: **Full plan:** `.andromeda/test-plan.md`. Path-scoped rules
@leaf_read leaf=.claude/rules/testing.md lines=136
last: - 2026-12-01: A census of the files that name a crate reads
@leaf_edit n=1 leaf=.claude/docs/tests-summary.md line=44 class=omission
leaf-text: which for a spine or SessionEnd hook bounds both the connect and the wait for the wrapper's reply after its append, an Activity-tier hook awaiting no reply
source: dec-jg7yzzuk «for a spine or SessionEnd hook it bounds the connect and the wait for the wrapper's reply after its append, not its frame's write, always made once connected; an Activity-tier hook awaits no reply.»
replace-with: which for a spine or SessionEnd hook bounds the connect and the wait for the wrapper's reply after its append, not its frame's write, always made once connected, an Activity-tier hook awaiting no reply
