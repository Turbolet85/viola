@leaf_group group=test-plan-1
@leaf_read leaf=.claude/docs/tests-summary.md lines=65
last: **Full plan:** `.andromeda/test-plan.md`. Path-scoped rules:
@leaf_read leaf=.claude/rules/testing.md lines=137
last: - 2026-12-01: A case that walks `schemas/diag-line.v1.json` f
@leaf_edit n=1 leaf=.claude/docs/tests-summary.md line=21 class=stale
leaf-text: and harness `boot` step 4, unless `--unstamped`
source: dec-cwsurc6f «The harness boot takes a fresh home under a new session folder, stamps it through viola verify where the booted adapter kind stamps, unless asked to leave it unstamped, then starts one wrapper per instance»
replace-with: and harness `boot` step 4 where the booted adapter kind stamps, unless `--unstamped`
@leaf_edit n=2 leaf=.claude/docs/tests-summary.md line=16 class=omission
leaf-text: exit 0/1/2
source: ctr-vld4mihh «--agent takes a word from the closed adapter set, default claude; only claude boots, and generic or agy is a usage error with detail arguments, exit 2, before any build and with no session dir.»
replace-with: exit 0/1/2; `boot --agent` takes a word of the closed adapter set, default `claude`, and only `claude` boots (`generic` or `agy` a usage error, `detail` `arguments`, exit 2, before any build and with no session dir)
@leaf_edit n=3 leaf=.claude/docs/tests-summary.md line=18 class=omission
leaf-text: the harness record is `target/agent-run/<session>/session.json`
source: ctr-37c6ghfs «agent is the adapter kind's word, written in session.json and supervise.json alike; a missing agent reads claude, and a word outside the closed set fails the record's parse.»
replace-with: the harness record is `target/agent-run/<session>/session.json` (its `agent` the adapter kind's word, written in `session.json` and `supervise.json` alike: a missing `agent` reads `claude`, a word outside the closed set fails the record's parse)
@leaf_edit n=4 leaf=.claude/docs/tests-summary.md line=44 class=omission
leaf-text: not its frame's write, always made once connected
source: dec-w5tzt5pk «The hook frame write's total bound is asserted against a slow steady reader on a real socket, for request and notify alike, ending send-deadline, and by unit cases over an injected clock: a cut inside the»
replace-with: not its frame's write, always made once connected, whose own total bound is asserted against a slow steady reader on a real socket, request and notify alike, ending `send-deadline`, and by unit cases over an injected clock
