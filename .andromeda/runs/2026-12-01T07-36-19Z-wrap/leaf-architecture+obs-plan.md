@leaf_group group=architecture+obs-plan
@leaf_read leaf=.claude/docs/commands.md lines=90
last: - `scripts/agent-run.sh logs --instance <name> | jq -c 'select
@leaf_edit n=1 leaf=.claude/docs/commands.md line=19 class=omission
leaf-text: [--effort <EFFORT>] -- claude [args]` — wrap a live session;
source: ctr-lylchid4 «viola run --agent <AGENT> names the start's agent kind, a closed agent word, today claude alone, default claude; any other word is a usage error, exit 2, before any home read, log, pin, spawn or frame.»
replace-with: [--effort <EFFORT>] [--agent <AGENT>] -- claude [args]` — wrap a live session; `--agent` names the start's agent kind, a closed agent word (today `claude` alone, default `claude`), any other word a usage error, exit 2, before any home read, log, pin, spawn or frame;
@leaf_edit n=2 leaf=.claude/docs/commands.md line=23 class=stale
leaf-text: [--workspace N] [--model M] [--effort E] [--json] -- claude` — open a session in its own terminal window
source: ctr-3g45airy «contract/cli-verbs/open · CLI verbs · open — `viola open <name> [--parent <name>] [--role overseer|builder|worker] [--cwd <dir>] [--workspace N] [--model M] [--effort E] [--agent claude] [--json] -- claude`.»
replace-with: [--workspace N] [--model M] [--effort E] [--agent claude] [--json] -- claude` — open a session in its own terminal window (`--agent` optional, passed to the spawned run only when given; an open naming none spawns the argv it spawned before)
