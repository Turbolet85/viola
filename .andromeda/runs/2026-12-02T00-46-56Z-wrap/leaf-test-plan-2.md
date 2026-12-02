@leaf_group group=test-plan-2
@leaf_read leaf=.claude/rules/verification-harness.md lines=81
last: - 2026-11-24: A live-reading script prints verdict words fr
@leaf_edit n=1 leaf=.claude/rules/verification-harness.md line=40 class=stale
leaf-text: `start` (it records no argv: a test claim about the child's argv is read from the live child's `/proc` cmdline, never from the receipt)
source: dec-d5iw22pb «The fake agent's start receipt records no argv but the parsed model and effort words.»
replace-with: `start` (it records no argv but the parsed model and effort words, which a test may assert from it: any other test claim about the child's argv is read from the live child's `/proc` cmdline, never from the receipt)
@leaf_stands n=1 leaf=.claude/rules/verification-harness.md line=41
because: Line 41 lists the fake agent's built modes and their argv-only options and makes no claim about what the start receipt records, so the row's added model and effort words leave it true.
