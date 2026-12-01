@row_add n=1 row=contract/viola-agent-flag/word-outside-the-set area=1-test-scope-summary fact=F1 detector=D-tests-coverage
boundary: viola run and viola open --agent
item: a word outside the closed agent set
promise: viola run and viola open refuse an --agent word outside the closed set, claude alone, as a usage error with exit 2, before any home is read or created and before any log, pin, spawn or frame.
basis: fct-ysitfoto (CLI: `viola run --agent`, `viola open --agent`, any other word exit 2 before any home read, log, pin, spawn or frame); fct-kosi67ju
because: The chunk adds the --agent flag to run and open with a closed value set, and no test-plan row states the refusal promise its subprocess negative case holds.
@row_add n=2 row=contract/viola-hook/agent-flag area=integration-test-strategy fact=F2 detector=D-tests-coverage
boundary: viola hook
item: --agent
promise: viola hook takes --agent naming the agent kind, default claude: --agent claude answers exactly as no flag, and a word outside the closed set fails open with exit 0, empty streams, no role-file line and no events line.
basis: fct-ysitfoto (hidden `viola hook --agent <AGENT>`, default `claude`, any other word `Outcome::Unparsed`, exit 0, empty streams, no role-file line, no events line); fct-k2fttlie
because: The hook's exec-form argv gains an --agent flag, and the integration rows of viola hook name no promise for it.
@row_add n=3 row=contract/event-data/launch area=test-scope-summary fact=F3 detector=D-tests-count-literals
boundary: Event data keys
item: launch
promise: data holds the keys model, effort and agent; every start, run with or without --agent claude, revive and adopt, writes agent claude, and a launch line with no agent reads as claude.
basis: fct-xncztw4k (the `launch` event line's data `{model, effort, agent}`; every start writes `"agent":"claude"`); fct-ysitfoto (`of_recorded` reads an absent word as `Claude`)
because: The launch line's data keys move from two to three and every start records the kind, a promise the test-plan's event-data rows do not carry.
@row_add n=4 row=contract/instance-snapshot/launch area=test-scope-summary fact=F3 detector=D-tests-count-literals
boundary: instance snapshot.json
item: launch
promise: The launch member holds model, effort and an optional agent; every start writes agent claude, the envelope's v stays 1, and a snapshot whose launch holds no agent reads as claude.
basis: fct-xncztw4k (the snapshot's `launch` member gains optional `agent`, the envelope's `v` stays 1); fct-ysitfoto (`of_recorded` reads an absent word as `Claude`)
because: The snapshot's launch member gains a third, optional field that older state lacks, and no test-plan row states how it is written and read.
@row_add n=5 row=contract/switch-launch-line/agent area=e2e-test-strategy fact=F5 detector=D-tests-coverage
boundary: the model and effort switch
item: agent
promise: A switch carries the recorded agent kind onto its launch line and its rewritten snapshot, writing claude where none is recorded and an unrecognised word as recorded; the switch reply keeps only model and effort.
basis: fct-ysitfoto (the switch: `kind_of` — an absent kind written `claude`, an unrecognised word carried as recorded; carried onto the `launch` line and the rewritten snapshot; the reply `{"ok":{"model","effort"}}` unchanged)
because: The switch now writes the kind beside the pair while its reply stays as it was, and no e2e row states what the switch carries.
@row_add n=6 row=contract/viola-open-argv/agent area=e2e-test-strategy fact=F6 detector=D-tests-coverage
boundary: viola open spawned argv
item: --agent
promise: viola open puts --agent and its word into the spawned closed argv only when given; an open naming no agent spawns no --agent.
basis: fct-ysitfoto (`open_argv` pushes `--agent` and its word only when given — an open naming none spawns the argv it spawned before)
because: The closed argv of viola open gains an optional element, and the e2e rows state no promise of when it appears.
@row_none n=1 fact=F4 type=4
relied: Snapshot replay keeps the last launch line's agent only when it is a string, so a replayed launch whose kind is absent reads as claude through the recorded-kind reading.
