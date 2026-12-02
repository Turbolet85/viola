@leaf_group group=test-plan-1
@leaf_read leaf=.claude/docs/tests-summary.md lines=65
last: **Full plan:** `.andromeda/test-plan.md`. Path-scoped rules:
@leaf_read leaf=.claude/rules/testing.md lines=139
last: - 2026-12-01: A «before» measure taken right after a boot, b
@leaf_edit n=1 leaf=.claude/docs/tests-summary.md line=50 class=stale
leaf-text: never from the receipt, which records no argv)
source: dec-d5iw22pb «decision/child-argv-read-from-proc · Child argv read from the live child's cmdline — A test claim about the child's argv is read from the live child's /proc cmdline, never from the fake agent's receipt.»
replace-with: never from the receipt, which records no argv but the parsed model and effort words, which a test may assert from it)
@leaf_edit n=2 leaf=.claude/rules/testing.md line=40 class=stale
leaf-text: never from the fake agent's receipt, which records no argv)
source: dec-d5iw22pb «decision/child-argv-read-from-proc · Child argv read from the live child's cmdline — A test claim about the child's argv is read from the live child's /proc cmdline, never from the fake agent's receipt.»
replace-with: never from the fake agent's receipt, which records no argv but the parsed model and effort words, which a test may assert from its start receipt)
