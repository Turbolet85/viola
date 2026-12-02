@leaf_group group=architecture-1
@leaf_read leaf=.claude/docs/conventions.md lines=61
last: - For warnings and gotchas, see `.claude/docs/gotchas.md`
@leaf_read leaf=.claude/docs/services/viola-agent-claude.md lines=47
last: - `doc:architecture` [CLI Version Compatibility] · `.claude/
@leaf_read leaf=.claude/docs/services/viola-channel.md lines=45
last: - `doc:architecture` §Standard Contracts (Wrapper channel fr
@leaf_read leaf=.claude/docs/services/viola-core.md lines=43
last: - `.claude/docs/stack.md` · `.claude/docs/conventions.md` · 
@leaf_edit n=1 leaf=.claude/docs/conventions.md line=40 class=omission
leaf-text: `viola run --agent <AGENT>` names the start's agent kind, a closed agent word, today `claude` alone, default `claude` (any other word a usage error, exit 2, before any home read, log, pin, spawn or frame);
source: ctr-7l2dfvhs «The hidden viola hook takes --agent <AGENT>, default claude, and answers through that kind's adapter; any other word is a silent exit 0 with no body, no role-file line and no events line; the plugin's hook config passes none.»
replace-with: `viola run --agent <AGENT>` names the start's agent kind, a closed agent word, today `claude` alone, default `claude` (any other word a usage error, exit 2, before any home read, log, pin, spawn or frame); the hidden `viola hook --agent <AGENT>`, default `claude`, answers through that kind's adapter (any other word a silent exit 0 with no body, no role-file line and no events line; the plugin's hook config passes none);
@leaf_edit n=2 leaf=.claude/docs/services/viola-channel.md line=26 class=omission
leaf-text: a cut write fails open with the send-deadline detail and makes no direct append.
source: ctr-wcemv65z «Sync within about 1 s: the channel, else, only when the frame was never sent, a direct try-lock append of the event, else nothing; its frame never blocks on the write, so it fails open as deadline or channel-unreachable, never send-deadline»
replace-with: a cut write fails open with the send-deadline detail and makes no direct append; a SessionEnd hook's frame never blocks on the write, so it fails open as deadline or channel-unreachable, never send-deadline, and only a frame never sent falls back to a direct try-lock append.
