@leaf_group group=security-plan-2
@leaf_read leaf=.claude/rules/security.md lines=47
last: - 2026-11-24: A new verb that starts through `run::start` in
@leaf_edit n=1 leaf=.claude/rules/security.md line=16 class=stale
leaf-text: `--model`, `--effort`, `--json` and the one word `claude` after the dashes
source: dec-z6izmek6 «viola open takes only the name and the flags --parent, --role overseer|builder|worker, --cwd, --workspace, --model, --effort, --agent claude and --json, and the one word claude after the dashes»
replace-with: `--model`, `--effort`, `--agent claude`, `--json` and the one word `claude` after the dashes
@leaf_edit n=2 leaf=.claude/rules/security.md line=22 class=stale
leaf-text: the closed dialog kind and answer behaviour enums
source: dec-l6xjtjkh «Dialog response parsing, the closed dialog kind, answer behaviour and agent kind enums and the typed-text line-ending normalisation live in the agent contract crate viola-agent»
replace-with: the closed dialog kind, answer behaviour and agent kind enums
@leaf_edit n=3 leaf=.claude/rules/security.md line=19 class=omission
leaf-text: the recorded window origin, `cli` or `agent`, is self-reported by the caller and likewise authenticates nothing.
source: dec-z2hzebeq «The recorded agent kind is a self-recorded word in the snapshot and the event log, re-parsed through the closed kind on read; it authenticates nothing, grants no access and gates no frame.»
replace-with: the recorded window origin, `cli` or `agent`, is self-reported by the caller and likewise authenticates nothing; the recorded agent kind, a self-recorded word in the snapshot and the event log re-parsed through the closed kind on read, authenticates nothing, grants no access and gates no frame.
@leaf_edit n=4 leaf=.claude/rules/security.md line=16 class=omission
leaf-text: never in the user's Claude settings, and leaves only through `list --json` and the MCP list item.
source: dec-jshioxhv «An instance's agent kind is kept only in the snapshot's launch member and the events log's launch lines; no reader shows it, and viola list, list --json, the MCP list item and the switch reply carry no kind.»
replace-with: never in the user's Claude settings, and leaves only through `list --json` and the MCP list item; an instance's agent kind is kept only in the snapshot's launch member and the events log's launch lines, and no reader shows it (`viola list`, `list --json`, the MCP list item and the switch reply carry no kind).
