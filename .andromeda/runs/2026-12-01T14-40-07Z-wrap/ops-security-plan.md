@row_add n=1 row=decision/model-word-class area=input-validation fact=F1 detector=D-security-input
name: Model word takes colons and slashes
rule: After its first lowercase letter the model word also takes colons and slashes beside lowercase letters, digits, dots and dashes, one core check for every launch flag, config default_model, the switch channel, the board and revive's recorded pair.
basis: fct-ze4ridjy (is_model_word's class grows by / and :, its callers unchanged), fct-waxo2vc7 (the model word's class [a-z0-9.-] to [a-z0-9.:/-]), fct-y4exoewy
because: The one core model-word check now takes colons and slashes, and the standing launch-flags row cannot carry the grown class within its bound.
@row_set n=1 row=decision/launch-pair-argv-crossing cell=rule seen=1 fact=F2 detector=none
value: The launch pair crosses onto a child's command line only for an adapter that declares model and effort flags, as four separate argv elements, --model and its word then --effort and its word, of a direct spawn, never through a shell, after the plugin-dir flag and before the caller's words.
basis: fct-ze4ridjy (child_launch: the four pair words go after the plugin words only for an adapter whose launch_flags is Some; the Claude adapter declares MODEL_FLAG, EFFORT_FLAG, DEFAULT_PAIR)
because: The pair now crosses only for an adapter that declares launch flags, the Claude adapter declaring them, so the crossing row must say which children receive it.
@row_set n=2 row=decision/r8-claude-env-strip cell=rule seen=4 fact=F4 detector=D-security-auth
value: Every inherited CLAUDE* name is removed from every adapter's child, the adapter's own strip joined to that floor, except a name in claude_env_keep for a claude child alone, and the identity floor is removed whatever that set says; the strip and logs handle names only, never values.
basis: fct-ze4ridjy (child_strip: the adapter's own strip joined with the floor, the keep list honoured only when the kind is claude), fct-rd2looei
because: The keep list now keeps a name for a claude child alone while every adapter's child loses every inherited CLAUDE* name, so the strip row must say both.
@row_set n=3 row=contract/config-json/claude-env-keep cell=promise seen=1 detector=D-security-auth
value: An array of at most 32 names each matching ^CLAUDE[A-Z0-9_]*$, kept for a claude child alone; a bad value is rejected whole and reported as parse-rejected; an identity-floor name in it has no effect.
basis: fct-ze4ridjy (floor applies the keep list only when keeps, keeps true for claude alone), fct-rd2looei (contract/config-json/claude-env-keep carried)
because: A name in claude_env_keep is now kept only for a claude child, so the key's promise must name the child it applies to.
@row_add n=2 row=decision/no-launch-flags-adapter-refused area=error-handling fact=F3 detector=none
name: Adapter declaring no launch flags refused
rule: An agent adapter that declares no launch flags is refused at a start with internal-error after program resolution and before any snapshot, child or bind, and at a switch with -32603 before the flight guard; no kind of the closed set reaches it.
basis: fct-ze4ridjy (the start refuses an adapter whose launch_flags is None with internal-error; the switch answers -32603 before the flight guard), fct-y5sj3vjm
because: The chunk adds a fixed refusal arm for an adapter with no declared launch flags at both the start and the switch, which no standing error row states.
@row_none n=1 fact=F5 type=9
what: The respawn taking its words from the recorded kind's adapter is how the switch is built, and the out-of-set recorded word falling to the Claude adapter is explicitly left unsettled as a carry on Generic worker start (fct-ya65dy5f); the route holds it.
