@leaf_group group=test-plan-1
@leaf_read leaf=.claude/docs/tests-summary.md lines=65
last: **Full plan:** `.andromeda/test-plan.md`. Path-scoped rules
@leaf_read leaf=.claude/rules/testing.md lines=136
last: - 2026-12-01: A census of the files that name a crate reads
@leaf_edit n=1 leaf=.claude/docs/tests-summary.md line=44 class=omission
leaf-text: the hook's own connect deadline is the 750 ms `CONNECT_DEADLINE`, asserted below it
source: dec-jg7yzzuk «The hook's own connect deadline is 750 ms, below the spine deadline the gate enforces; for a spine or SessionEnd hook it bounds both the connect and the wait for the wrapper's reply after its append»
replace-with: the hook's own connect deadline is the 750 ms `CONNECT_DEADLINE`, asserted below it, which for a spine or SessionEnd hook bounds both the connect and the wait for the wrapper's reply after its append, an Activity-tier hook awaiting no reply
