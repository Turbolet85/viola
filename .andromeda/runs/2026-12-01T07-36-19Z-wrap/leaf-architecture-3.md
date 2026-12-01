@leaf_group group=architecture-3
@leaf_read leaf=.claude/docs/services/viola.md lines=58
last: - `doc:architecture` · `.claude/rules/api.md` · `.claude/rul
@leaf_read leaf=.claude/docs/stack.md lines=66
last: 5. Commit as `chore: bump {tool} to {version}`
@leaf_read leaf=.claude/docs/workflow.md lines=67
last: This project uses a **reference-based** CLAUDE.md architectu
@leaf_edit n=1 leaf=.claude/docs/services/viola.md line=20 class=stale
leaf-text: `launch` `{model, effort}` (the pair the start hands
source: ctr-wjadxiye «`launch` is `{model, effort, agent?}`, the pair and kind the start or the latest switch wrote, omitted when absent with no snapshot `v` move; a replay rebuilds it from the log, the last `launch` line»
replace-with: `launch` `{model, effort, agent?}` (the pair and agent kind the start writes, the appended `launch` line `{model, effort, agent}` carrying the start's kind; the pair the start hands
@leaf_edit n=2 leaf=.claude/docs/services/viola.md line=20 class=omission
leaf-text: - `run` start order (before the wrapper log opens,
source: ctr-lylchid4 «viola run --agent <AGENT> names the start's agent kind, a closed agent word, today claude alone, default claude; any other word is a usage error, exit 2, before any home read, log, pin, spawn or frame.»
replace-with: - `run` start order (`--agent <AGENT>` names the start's agent kind, a closed word, today `claude` alone, default `claude`; any other word is a usage error, exit 2, before any home read, log, pin, spawn or frame; before the wrapper log opens,
@leaf_edit n=3 leaf=.claude/docs/services/viola.md line=32 class=omission
leaf-text: `viola hook` exits 0 on clap errors, channel failures, a failed server check and caught panics
source: ctr-7l2dfvhs «The hidden viola hook takes --agent <AGENT>, default claude, and answers through that kind's adapter; any other word is a silent exit 0 with no body, no role-file line and no events line; the plugin's»
replace-with: `viola hook` (its hidden `--agent <AGENT>`, default `claude`, answering through that kind's adapter, the plugin's hook config passing none; any other word a silent exit 0 with no body, no role-file line and no events line) exits 0 on clap errors, channel failures, a failed server check and caught panics
