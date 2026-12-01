@row_set n=1 row=decision/r8-claude-env-strip cell=except seen=2 detector=none
value: Persistent-environment names listed in config.json claude_env_keep are kept for a claude child alone.
basis: fct-ze4ridjy, fct-rd2looei, fct-yhrpd2at
because: The child strip now joins every adapter's own strip with the CLAUDE* floor and honours claude_env_keep only for a claude child, so the keep exception no longer holds for any child.
@row_set n=2 row=decision/child-env-strip cell=except seen=1 detector=none
value: a name listed in claude_env_keep survives for a claude child alone
basis: fct-ze4ridjy, fct-yhrpd2at
because: claude_env_keep now keeps a name only when the child is a claude child, so the exception as written over-states it for every other adapter's child.
@row_add n=1 row=contract/model-word/format area=unit-test-strategy fact=F1 detector=none
boundary: model words
item: format
promise: A model word is 1 to 64 bytes of lower-case letters, digits, dots, colons, slashes and hyphens, starting with a lower-case letter.
basis: fct-ze4ridjy, fct-waxo2vc7, fct-7mmncqfc
because: The model word's class grew by slash and colon, held at the unit tier by a table, a 512-case property and remove-the-guard controls, and no row of the unit strategy states the model word's format beside the code word's.
@row_add n=2 row=contract/child-argv/model-word area=6-e2e-test-strategy fact=F2 detector=none
boundary: the child argv
item: model word
promise: A model word, a provider word carrying slash and colon included, reaches the child as exactly one argv element, at a run start and at open.
basis: fct-7mmncqfc
because: The grown model word is witnessed end to end over the fake agent arriving as one argv element at the start and at open, a promise no standing row of the e2e strategy states.
@row_add n=3 row=decision/claude-floor-witnessed-at-unit-tier area=6-e2e-test-strategy fact=F3 detector=none
name: CLAUDE* floor witnessed at the unit tier
rule: Every adapter's child loses every inherited CLAUDE* name, claude_env_keep keeping a name for a claude child alone; the floor and its join with an adapter's own strip are witnessed at the unit tier under remove-the-guard controls.
why: Only the claude adapter exists, so no other kind of child can be started end to end.
guard: floor-keep and floor-join controls; tui_env_strip
basis: fct-ze4ridjy, fct-6wkz76tg, fct-y5sj3vjm
because: The strip became a floor every adapter's child takes with the keep list Claude's own, and the operator's directive holds it at the unit tier since only claude exists.
@row_add n=4 row=decision/no-flags-adapter-refused-at-unit-tier area=e2e-test-strategy fact=F4 detector=none
name: No-flags adapter refusal held at the unit tier
rule: An adapter that declares no model and effort flags is handed no pair; a start of it is refused internal-error before any snapshot, child or bind, and a switch to it answers -32603 before its flight guard; both are held at the unit tier.
why: No kind of the closed agent set declares no flags, so no end-to-end start can reach the refusal.
basis: fct-ze4ridjy, fct-6ygl3ihb, fct-y5sj3vjm
because: The chunk builds the refusal arm for an adapter without a launch declaration, reachable by no kind, so its tier is a decision the e2e strategy must state.
