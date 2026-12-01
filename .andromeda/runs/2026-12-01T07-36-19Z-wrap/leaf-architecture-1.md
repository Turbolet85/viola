@leaf_group group=architecture-1
@leaf_read leaf=.claude/docs/conventions.md lines=62
last: - For warnings and gotchas, see `.claude/docs/gotchas.md`
@leaf_read leaf=.claude/docs/services/viola-agent-claude.md lines=48
last: - `doc:architecture` [CLI Version Compatibility] · `.claude/ru
@leaf_read leaf=.claude/docs/services/viola-channel.md lines=46
last: - `doc:architecture` §Standard Contracts (Wrapper channel fra
@leaf_read leaf=.claude/docs/services/viola-core.md lines=44
last: - `.claude/docs/stack.md` · `.claude/docs/conventions.md` · `
@leaf_edit n=1 leaf=.claude/docs/conventions.md line=40 class=stale
leaf-text: [--model M] [--effort E] [--json] -- claude`
source: ctr-3g45airy «`viola open <name> [--parent <name>] [--role overseer|builder|worker] [--cwd <dir>] [--workspace N] [--model M] [--effort E] [--agent claude] [--json] -- claude`.»
replace-with: [--model M] [--effort E] [--agent claude] [--json] -- claude` (`--agent` passed to the spawned run only when given)
@leaf_edit n=2 leaf=.claude/docs/conventions.md line=40 class=omission
leaf-text: `viola run --role <WORD>` its role, a code word;
source: ctr-lylchid4 «viola run --agent <AGENT> names the start's agent kind, a closed agent word, today claude alone, default claude; any other word is a usage error, exit 2, before any home read, log, pin, spawn or frame.»
replace-with: `viola run --role <WORD>` its role, a code word; `viola run --agent <AGENT>` names the start's agent kind, a closed agent word, today `claude` alone, default `claude` (any other word a usage error, exit 2, before any home read, log, pin, spawn or frame);
@leaf_edit n=3 leaf=.claude/docs/services/viola-core.md line=20 class=stale
leaf-text: (`data` keys `model`, `effort`, both strings;
source: ctr-xw4xo2fx «`{model, effort, agent}`, all strings, with `source: wrapper`.»
replace-with: (`data` keys `model`, `effort`, `agent`, all strings;
@leaf_edit n=4 leaf=.claude/docs/services/viola-core.md line=20 class=omission
leaf-text: one line at every start after `lineage` and one at every switch after the old child is reaped and before the respawn, log-only)
source: ctr-yemjpoxs «The wrapper appends `launch` with `source: wrapper` once at every start, after `lineage`, carrying the start's agent kind, and once at every switch, after the old child is reaped and before the respawn, carrying the recorded kind, an absent one as claude; it is log-only and never wakes `wait`.»
replace-with: one line at every start after `lineage`, carrying the start's agent kind, and one at every switch after the old child is reaped and before the respawn, carrying the recorded kind (an absent one as `claude`), log-only)
