@row_set n=1 row=contract/event-data/launch cell=promise seen=1 detector=D-arch-resources
value: `{model, effort, agent}`, all strings, with `source: wrapper`.
basis: fct-xncztw4k
because: The launch line's data gains the agent kind word as a third key, so the event-data contract must name it.
@row_set n=2 row=contract/instance-snapshot/launch cell=promise seen=2 detector=D-arch-resources
value: `launch` is `{model, effort, agent?}`, the pair and kind the start or the latest switch wrote, omitted when absent with no snapshot `v` move; a replay rebuilds it from the log, the last `launch` line replacing the held value, a non-string model or effort reading none, a non-string agent left out.
basis: fct-xncztw4k
because: The snapshot's launch member gains an optional agent and the replay takes it from the last launch line only when a string, so the contract's shape and replay clause must follow.
@row_set n=3 row=contract/wrapper-event-appends/launch cell=promise seen=2 fact=F5 detector=none
value: The wrapper appends `launch` with `source: wrapper` once at every start, after `lineage`, carrying the start's agent kind, and once at every switch, after the old child is reaped and before the respawn, carrying the recorded kind, an absent one as claude; it is log-only and never wakes `wait`.
basis: fct-ysitfoto
because: Every start now writes its agent kind into the launch line and a switch writes the recorded kind, so the append contract must say which kind each line carries.
@row_set n=4 row=contract/cli-verbs/open cell=promise seen=1 detector=D-arch-resources
value: `viola open <name> [--parent <name>] [--role overseer|builder|worker] [--cwd <dir>] [--workspace N] [--model M] [--effort E] [--agent claude] [--json] -- claude`.
basis: fct-ysitfoto
because: viola open now takes an optional --agent, so the verb's synopsis must list it.
@row_set n=5 row=decision/second-agent-sibling-crate cell=rule seen=1 detector=D-arch-decisions
value: A second driven agent arrives as a sibling adapter crate of the agent contract in viola-agent, beside viola-agent-claude, and is named by a word of the closed agent kind.
basis: fct-tqr22enr
because: The adapter contract and the closed agent kind live in viola-agent, not in viola-core, so the row's extraction into viola-core no longer holds and is re-written on the operator's OF-3 answer.
@row_set n=6 row=decision/agent-contract-crate-direction cell=state seen=1 detector=none
value: standing
basis: fct-zb35bpmi
because: The wrap directive on the operator's OF-3 answer sets the provisional marks standing, so the agent contract crate's direction is no longer provisional.
@row_add n=1 row=contract/viola-cli-arguments/run-agent area=occupied-resources fact=F1 detector=D-arch-resources
boundary: viola CLI arguments
item: run --agent
promise: viola run --agent <AGENT> names the start's agent kind, a closed agent word, today claude alone, default claude; any other word is a usage error, exit 2, before any home read, log, pin, spawn or frame.
basis: fct-ysitfoto
because: viola run gains an --agent flag, an occupied argument that the CLI arguments register must hold.
@row_add n=2 row=contract/viola-cli-arguments/open-agent area=occupied-resources fact=F2 detector=D-arch-resources
boundary: viola CLI arguments
item: open --agent
promise: viola open --agent <AGENT> is optional and is passed to the spawned run only when given; an open naming none spawns the argv it spawned before.
basis: fct-ysitfoto
because: viola open gains an optional --agent flag passed through to the spawned run, an occupied argument the register must hold.
@row_add n=3 row=contract/viola-cli-arguments/hook-agent area=occupied-resources fact=F3 detector=D-arch-resources
boundary: viola CLI arguments
item: hook --agent
promise: The hidden viola hook takes --agent <AGENT>, default claude, and answers through that kind's adapter; any other word is a silent exit 0 with no body, no role-file line and no events line; the plugin's hook config passes none.
basis: fct-ysitfoto
because: The hidden hook gains an --agent flag with a fail-open refusal, an occupied argument the register must hold.
@row_add n=4 row=decision/agent-kind-selects-adapter area=established-decisions fact=F4 detector=D-arch-decisions
name: Closed agent kind selects the adapter
rule: The closed agent kind is defined in the agent contract crate, viola-agent, and the adapter is chosen from it at one selection point in the root bin; every existing caller gets the claude adapter.
basis: fct-ysitfoto
because: The chunk lands the closed kind in viola-agent and one kind-to-adapter selection point in the root bin, a decision future adapters must follow and no standing row states.
@row_none n=1 fact=F6 type=7
