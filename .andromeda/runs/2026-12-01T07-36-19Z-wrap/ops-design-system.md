@row_set n=1 row=decision/fixed-phraseology-vocabulary cell=rule seen=2 detector=D-design-cli-wording
value: Short fixed words (`open`, `RB`, `unable`, `human-typing`, `not-delivered`, the agent word `claude`) are the vocabulary of every label, CLI column and refusal, with no filler and no guessing.
basis: fct-ysitfoto, fct-tqr22enr
because: The chunk adds the closed agent word `claude` and the refusal text naming it, so the fixed vocabulary must name the agent word.
@row_add n=1 row=contract/cli-agent-flag/claude area=surface-cli fact=F1 detector=D-design-cli-wording
boundary: --agent of viola run and viola open
item: claude
promise: `claude` is the one word of the closed agent set and the default; any other word is refused with clap's usage text, its error `an agent is one of claude`, and exit 2, before any home read, log line, spawn or frame.
basis: fct-ysitfoto, fct-kosi67ju
because: viola run and viola open gain a closed --agent flag whose refusal is a new CLI output, and no row of the surface states it.
@row_add n=2 row=contract/hook-verb/agent-flag area=surface-cli fact=F2 detector=none
boundary: The hook verb
item: --agent
promise: `hook` takes `--agent`, `claude` the default and the one word it accepts; any other word ends silent: exit 0, stdout and stderr empty, no line written.
basis: fct-ysitfoto, fct-k2fttlie
because: The hidden hook verb gains --agent with a silent end for an outside word, a promise the hook-verb rows do not state.
@row_add n=3 row=decision/agent-kind-shown-in-no-output area=surface-cli fact=F3 detector=none
name: Agent kind shown in no output
rule: The agent kind a session was started with is kept only in its instance state and events log; no human or `--json` output shows it, and an unrecorded kind reads as `claude`.
basis: fct-xncztw4k, fct-ysitfoto
because: The chunk records the kind while leaving every board, list and document unchanged, a choice about the surface no row states.
