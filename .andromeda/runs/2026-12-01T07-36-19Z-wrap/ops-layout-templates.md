@row_set n=1 row=contract/cli-verbs/open cell=promise seen=1 detector=none
value: Starts a wrapped claude session in a new foot terminal window beside its parent; its flags are a closed allowlist (--parent, --role overseer|builder|worker, --cwd, --workspace, --model, --effort, --agent, --json), the only words allowed after `--` are `claude` alone, and no shell runs.
basis: fct-ysitfoto
because: viola open now takes `--agent <AGENT>`, so the closed allowlist the row names must name it beside the other flags.
@row_add n=1 row=contract/agent-flag/run-and-open area=surface-cli fact=F1 detector=D-design-cli-wording
boundary: the --agent flag
item: viola run and viola open
promise: Each of viola run and viola open takes `--agent <AGENT>`, whose only word is `claude`, the default; any other word is refused with clap's usage text, its error `an agent is one of claude`, exit 2, before any home read, log or spawn.
basis: fct-ysitfoto
because: The chunk adds `--agent` to run and open with a closed word set and a refusal wording, and the run verb row cannot hold it within its bound.
@row_add n=2 row=contract/agent-flag/hook area=surface-cli fact=F2 detector=none
boundary: the --agent flag
item: viola hook
promise: The hidden viola hook takes `--agent <AGENT>`, default `claude`; a word outside the set ends silently, exit 0, with empty streams and nothing written, and the plugin passes no `--agent`.
basis: fct-ysitfoto
because: The chunk adds `--agent` to the hidden hook verb with a silent end for an unknown word, a promise at the plugin boundary no row states.
@row_add n=3 row=decision/agent-kind-shown-by-no-reader area=surface-cli fact=F3 detector=none
name: Agent kind shown by no reader
rule: The recorded agent kind is shown by no CLI or MCP reader: viola list, viola list --json, the MCP list item and the viola switch reply carry no kind.
basis: fct-tqr22enr
because: The chunk records the kind in the snapshot and the events log only, leaving every reader unchanged, a choice no row of the cli surface states.
