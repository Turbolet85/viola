@leaf_group group=test-plan-1
@leaf_read leaf=.claude/docs/tests-summary.md lines=65
last: **Full plan:** `.andromeda/test-plan.md`. Path-scoped rules:
@leaf_read leaf=.claude/rules/testing.md lines=135
last: - 2026-11-28: In a `viola console` keystroke case, a lone ES
@leaf_edit n=1 leaf=.claude/docs/tests-summary.md line=27 class=stale
leaf-text: (activity and wheel records, and a harness-origin `prompt-submitted`, never wake a parked `wait`)
source: ctr-ic6eivw6 «contract/viola-wait/non-waking-records · viola wait · activity and wheel records — Activity and wheel records, child-exited records, and a harness-origin prompt-submitted, never wake a parked wait.»
replace-with: (activity and wheel records, child-exited records, and a harness-origin `prompt-submitted`, never wake a parked `wait`)
@leaf_edit n=2 leaf=.claude/docs/tests-summary.md line=21 class=omission
leaf-text: the argv-only `--stop-reading` makes it never read stdin
source: ctr-6dsh7jwa «The argv-only --session-end-on-term makes the fake agent ignore SIGHUP and block SIGTERM from its first step; on SIGTERM it fires the recorded SessionEnd, waits for its hook, closes its hooks»
replace-with: the argv-only `--session-end-on-term` makes it ignore SIGHUP and block SIGTERM from its first step and, on SIGTERM, fire the recorded SessionEnd, wait for its hook, close its hooks, drop its registry row and exit 0 (an ended input waiting up to `TERM_WAIT` for it), the argv-only `--stop-reading` makes it never read stdin
@leaf_edit n=3 leaf=.claude/rules/testing.md line=35 class=omission
leaf-text: the test asserts that panic line and its `parse-rejected` line present itself.
source: dec-mjdu2dzr «Events read after a stop keep the test home — A case that reads an instance's events log after stopping its wrapper stops it by the stop that keeps the test home.»
replace-with: the test asserts that panic line and its `parse-rejected` line present itself. A case that reads an instance's events log after stopping its wrapper stops it by the stop that keeps the test home: a plain stop drops the stamped home, removing the test home and the log with it.
