@leaf_group group=security-plan-1
@leaf_read leaf=.claude/docs/security-summary.md lines=77
last: **Full plan:** `.andromeda/security-plan.md`.
@leaf_edit n=1 leaf=.claude/docs/security-summary.md line=16 class=omission
leaf-text: no key byte reaching any log line.
source: dec-tyekqy4a «viola console runs every action as a child of its own executable with --home, the verb and the name, VIOLA_NAME and VIOLA_DIR removed, never through a shell and one child at a time; each output stream is read under MAX_FRAME and each line escaped before it is drawn.»
replace-with: no key byte reaching any log line; it runs every action as a child of its own executable with `--home`, the verb and the name (`VIOLA_NAME` and `VIOLA_DIR` removed, never through a shell, one child at a time), each output stream read under `MAX_FRAME` and each line escaped before it is drawn, and hands typed text to its verbs as data only (send's text on stdin unchanged, switch's words only as `--effort=` / `--model=` values, open's name as one argv element, answer's body a closed behaviour word on stdin).
@leaf_edit n=2 leaf=.claude/docs/security-summary.md line=19 class=omission
leaf-text: the MCP list tool and `viola console`; its output untrusted and bounded by `MAX_FRAME`)
source: dec-timvrgtj «Spawned child processes are whatever the calling process's PATH resolves to. · except: viola console's action children are viola's own executable, never a PATH lookup. · provisional»
replace-with: the MCP list tool and `viola console`; its output untrusted and bounded by `MAX_FRAME`; `viola console`'s action children are viola's own executable, never a PATH lookup)
@leaf_edit n=3 leaf=.claude/docs/security-summary.md line=72 class=omission
leaf-text: never a byte typed into any dialog, nothing written by viola under `~/.claude`
source: dec-tgxu6nua «viola verify's interactive children never get a byte written into any dialog, and a start showing a modal is killed with no key; a browser-tools prompt standing at start is left for the human to answer once in claude, as verify says before its summary.»
replace-with: never a byte typed into any dialog (a start showing a modal killed with no key; a browser-tools prompt standing at start left for the human to answer once in claude, as verify says before its summary), nothing written by viola under `~/.claude`
