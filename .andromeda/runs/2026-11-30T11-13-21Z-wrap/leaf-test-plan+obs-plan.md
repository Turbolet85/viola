@leaf_group group=test-plan+obs-plan
@leaf_read leaf=.claude/rules/observability.md lines=47
last: - 2026-11-28: A new `ObsEvent` moves three lists, not two: b
@leaf_edit n=1 leaf=.claude/rules/observability.md line=40 class=stale
leaf-text: the nine CLI frame verbs one `process-exit{exit_code:21, detail:"socket-dir-refused", during:"connect"}`
source: ctr-4xjxwogo «A refused socket directory logs detail socket-dir-refused with no path, pid or uid, and exits 21 at the eight CLI frame verbs and 1 at the start of run, revive and adopt.»
replace-with: the eight CLI frame verbs one `process-exit{exit_code:21, detail:"socket-dir-refused", during:"connect"}`
@leaf_edit n=2 leaf=.claude/rules/observability.md line=42 class=omission
leaf-text: by one `console-action{verb, exit_code}` line per finished child in `console.ndjson` (no name, argument or output)
source: ctr-pspx3lhv «Logged once per key read with key, a word of its closed set, required; on the editing line one read's keys write at most one line a class (text, backspace, unbound) with a count, the count required for text;»
replace-with: by one `console-action{verb, exit_code}` line per finished child in `console.ndjson` (no name, argument or output); a `console-key` line carries only its closed `key` word (on the editing line at most one line a class, `text`, `backspace` or `unbound`, with a `count`), never the key's bytes or any typed text
