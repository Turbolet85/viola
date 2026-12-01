@leaf_group group=test-plan-2
@leaf_read leaf=.claude/rules/verification-harness.md lines=81
last: - 2026-11-24: A live-reading script prints verdict words fro
@leaf_edit n=1 leaf=.claude/rules/verification-harness.md line=28 class=omission
leaf-text: Steps in order: `cargo build
source: ctr-vld4mihh «--agent takes a word from the closed adapter set, default claude; only claude boots, and generic or agy is a usage error with detail arguments, exit 2, before any build and with no session dir.»
replace-with: `--agent` takes a word from the closed adapter set (default `claude`); only `claude` boots, and `generic` or `agy` is a usage error (exit 2, with detail arguments) before any build and with no session dir. Steps in order: `cargo build
@leaf_edit n=2 leaf=.claude/rules/verification-harness.md line=28 class=stale
leaf-text: copy the fake agent to `target/agent-run/<session>/bin/claude`
source: dec-fcvfjiaw «The fake agent is copied into the session's bin dir under every program name of the booted adapter kind, and that dir put first on a PATH passed per child, never set on the harness process.»
replace-with: copy the fake agent into `target/agent-run/<session>/bin/` under every program name of the booted adapter kind (`claude` for claude)
@leaf_edit n=3 leaf=.claude/rules/verification-harness.md line=28 class=omission
leaf-text: `LedgerRow::relied()`) unless `--unstamped`
source: dec-cwsurc6f «The harness boot takes a fresh home under a new session folder, stamps it through viola verify where the booted adapter kind stamps, unless asked to leave it unstamped, then starts one wrapper per instance under a supervisor»
replace-with: `LedgerRow::relied()`) where the booted adapter kind stamps, unless `--unstamped`
@leaf_edit n=4 leaf=.claude/rules/verification-harness.md line=28 class=omission
leaf-text: recorded as `agents_mode` in `session.json` and `supervise.json`
source: ctr-37c6ghfs «agent is the adapter kind's word, written in session.json and supervise.json alike; a missing agent reads claude, and a word outside the closed set fails the record's parse.»
replace-with: recorded as `agents_mode` in `session.json` and `supervise.json` (both also record `agent`, the adapter kind's word: a missing `agent` reads `claude`, a word outside the closed set fails the record's parse)
