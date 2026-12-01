@leaf_group group=architecture+security-plan+layout-templates+obs-plan
@leaf_read leaf=.claude/docs/gotchas.md lines=149
last: - For architectural decisions and their rationale, see `doc:a
@leaf_read leaf=CLAUDE.md lines=136
last: <!-- USER:session-learnings end -->
@leaf_edit n=1 leaf=CLAUDE.md line=25 class=omission
leaf-text: holds dialog response parsing, the closed dialog kind and answer behaviour enums and the typed-text line-ending normalisation, which adapters re-export
source: dec-l6xjtjkh «Dialog response parsing, the closed dialog kind, answer behaviour and agent kind enums and the typed-text line-ending normalisation live in the agent contract crate viola-agent, and adapters re-export them rather than declare their own.»
replace-with: holds dialog response parsing, the closed dialog kind, answer behaviour and agent kind enums and the typed-text line-ending normalisation, which adapters re-export
@leaf_edit n=2 leaf=CLAUDE.md line=36 class=omission
leaf-text: and no address, pid or workspace enters a process-log line;
source: dec-jshioxhv «An instance's agent kind is kept only in the snapshot's launch member and the events log's launch lines; no reader shows it, and viola list, list --json, the MCP list item and the switch reply carry no kind.»
replace-with: and no address, pid or workspace enters a process-log line; an instance's agent kind is kept only in the snapshot's launch member and the events log's launch lines, and no reader, `list --json`, MCP list item or switch reply carries it;
