@leaf_group group=security-plan-1
@leaf_read leaf=.claude/docs/security-summary.md lines=77
last: **Full plan:** `.andromeda/security-plan.md`.
@leaf_edit n=1 leaf=.claude/docs/security-summary.md line=61 class=omission
leaf-text: dialog response parsing and the closed dialog kind and answer behaviour enums live in the agent contract crate `viola-agent`
source: dec-l6xjtjkh «Dialog response parsing, the closed dialog kind, answer behaviour and agent kind enums and the typed-text line-ending normalisation live in the agent contract crate viola-agent, and adapters re-export»
replace-with: dialog response parsing and the closed dialog kind, answer behaviour and agent kind enums live in the agent contract crate `viola-agent`
@leaf_edit n=2 leaf=.claude/docs/security-summary.md line=29 class=omission
leaf-text: leaving only through `list --json` and the MCP list item; an instance's window record
source: dec-jshioxhv «An instance's agent kind is kept only in the snapshot's launch member and the events log's launch lines; no reader shows it, and viola list, list --json, the MCP list item and the switch reply carry no kind.»
replace-with: leaving only through `list --json` and the MCP list item; an instance's agent kind kept only in the snapshot's launch member and the events log's launch lines, shown by no reader (no kind in `viola list`, `list --json`, the MCP list item or the switch reply); an instance's window record
