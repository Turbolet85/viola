@row_add n=1 row=contract/hook-call/agent-word-outside-set area=a11y-scope-summary fact=F1 detector=none
boundary: viola hook event and dialog calls
item: an --agent word outside the set
promise: A hook call given an `--agent` word outside the set exits 0 with empty stdout and stderr and writes no role-file line and no events line, as any unparsed hook call.
basis: fct-ysitfoto
because: The chunk adds `--agent` to the hidden `viola hook` verb, and a word outside the set is a new silent fail-open outcome at the hook boundary that no standing hook-call row names.
@row_add n=2 row=contract/agent-flag/outside-the-set area=8-cognitive-accessibility fact=F2 detector=none
boundary: --agent flag of viola run and viola open
item: a word outside the set
promise: An `--agent` word outside the set is refused with the fixed text `an agent is one of claude` in the CLI's usage-error form, exit 2, before any home is read.
basis: fct-ysitfoto
because: The chunk adds the `--agent` value parser with its own fixed refusal text, a new fixed CLI string at the usage-error boundary that no standing row of the section carries.
