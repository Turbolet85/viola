@row_set n=1 row=contract/model-word/format cell=promise seen=1 detector=none
value: A model word is 1 to 64 bytes, a lower-case letter first, then lower-case letters, digits, dots, colons, slashes or hyphens.
basis: fct-ze4ridjy, fct-waxo2vc7, fct-y4exoewy
because: The model word's class after the first byte grew by / and :, so the row naming only dots and hyphens reads false.
@row_set n=2 row=contract/child-argv/launch-pair cell=promise seen=1 detector=none
value: `--model <M> --effort <E>` follows `--plugin-dir` and precedes the caller's arguments at every start and every resume of an adapter that declares model and effort flags.
basis: fct-ze4ridjy, fct-rd2looei
because: The pair words now go after the plugin words only for an adapter whose launch flags declaration is present, so the every-start promise must name that condition.
@row_set n=3 row=decision/default-launch-pair cell=rule seen=1 detector=none
value: The compiled default model and effort pair is one named constant, DEFAULT_PAIR, in the Claude agent crate, declared by the Claude adapter as its default, and the effort words are the five of claude --help; no environment variable sets the pair.
basis: fct-ze4ridjy, fct-x4c7ehiz, fct-rd2looei
because: The contract's default-pair method is retired and DEFAULT_PAIR is now the default the Claude adapter declares in its launch flags, so the row must say how the default reaches the start.
@row_set n=4 row=decision/claude-env-stripped-from-child cell=except seen=1 detector=none
value: A name listed in config.json claude_env_keep is kept for a claude child alone, unless it is an identity-floor name.
basis: fct-ze4ridjy, fct-rd2looei
because: The keep list is now honoured only when the child's kind is claude, so an exception that keeps a listed name for any wrapped child reads false.
@row_set n=5 row=decision/child-env-claude-strip cell=rule seen=1 fact=F2 detector=none
value: The child's environment strip is the adapter's own strip joined with a floor every adapter's child gets: every inherited CLAUDE* name, matched exactly, removed unless config.json claude_env_keep names it, which a claude child alone honours.
basis: fct-ze4ridjy, fct-rd2looei, fct-6wkz76tg
because: The strip became two tiers, the adapter's own joined with a CLAUDE-name floor for every adapter, so the row that spoke of the claude child alone must state the floor every child gets.
@row_add n=1 row=decision/adapter-declares-launch-flags area=established-decisions fact=F1 detector=none
name: Each adapter declares its launch flags or none
rule: Each agent adapter declares its launch flags (model flag, effort flag, default model, default effort) or declares none; an adapter that declares none is handed no launch pair, and is refused internal-error at a start before any snapshot, child or bind, and -32603 at a switch.
guard: child_launch_with_no_declared_flags_hands_no_pair
basis: fct-ze4ridjy, fct-x4c7ehiz, fct-6ygl3ihb, fct-y5sj3vjm
because: The agent contract replaced its default-pair and launch-args methods with one optional launch flags declaration, a decision binding every future adapter that no standing row holds.
