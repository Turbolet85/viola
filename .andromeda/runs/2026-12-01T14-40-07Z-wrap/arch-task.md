@task_prose part=session
The session made the launch profile per adapter: each agent adapter now declares its launch flags (model flag, effort flag, default model, default effort) as one declaration, or declares none.
The agent contract lost its default-pair and launch-args methods and its tuple form of the launch flags; one launch-flags method answers the declaration or nothing, and the Claude adapter answers its own literals and its compiled default pair.
The launch pair goes on the child's command line after the plugin flag only for an adapter that declares flags; a start over an adapter that declares none is refused internal-error before any snapshot, child or bind, and a switch answers -32603 before the flight guard (no kind of the closed set reaches either arm).
The child's environment strip became two tiers: the adapter's own strip joined with a CLAUDE-name floor every adapter's child gets; the claude_env_keep list is honoured for a claude child alone.
The model word's byte class grew by slash and colon (first byte a lowercase letter, at most 64 bytes, unchanged), in the validator, its fixed usage message and the config schema's default_model pattern.
The switch's respawn now takes plugin words, resume words and the pair from the recorded agent kind's adapter; a recorded word outside the closed set keeps the default adapter, left as a carry on the generic worker start.
@task_file n=1 path=crates/viola-core/src/lib.rs
what: viola-core, the agent-neutral core crate: the model word validator and its closed byte class
@task_file n=2 path=crates/viola-agent/src/lib.rs
what: viola-agent, the one agent adapter contract: the Agent trait, the launch flags declaration and the strip plan
@task_file n=3 path=crates/viola-agent-claude/src/adapter.rs
what: the Claude adapter in viola-agent-claude: its answer to the agent contract, the Claude flag literals and compiled default launch pair it declares
@task_file n=4 path=src/agent.rs
what: the root bin's agent selection: adapter by kind and the child environment strip joining the adapter's own strip with the CLAUDE-name floor
@task_file n=5 path=src/run/launch.rs
what: the start's launch pair: the compiled default pair, the config default read and the model and effort argument check
@task_file n=6 path=src/run/mod.rs
what: the wrapper start path: the child's command line (plugin flag, launch pair, caller's arguments) and the child spawn
@task_file n=7 path=src/cmd/run.rs
what: the run verb's start: program resolution, pinned copy and plugin, the strip plan, the default pair and the child argv by the selected agent kind
@task_file n=8 path=src/run/switch.rs
what: the in-place model and effort switch: the channel switch method and the child respawn with the recorded pair
@task_file n=9 path=src/cmd/revive.rs
what: the revive verb: resumes a gone instance in place through the start path with the recorded launch pair
@task_file n=10 path=src/cmd/adopt.rs
what: the adopt verb: takes an unwrapped claude session under a wrapper, its model argument check
@task_file n=11 path=src/cmd/run/test_cases.rs
what: unit cases of the run start: the launch pair read and the first snapshot
@task_file n=12 path=src/cmd/run/test_cases_start.rs
what: unit cases of the run start order and its launch pair
@task_file n=13 path=crates/viola-state/src/board.rs
what: viola-state's board read model: the list item's shown model and effort from the launch record
@task_file n=14 path=schemas/config.v1.json
what: the config.json schema: the config keys, including the default_model pattern
@task_file n=15 path=tests/cli_controls_not_disableable.rs
what: integration test: the human controls stay CLI-only and cannot be disabled, its model argument case
@task_file n=16 path=tests/contract_bounded_readers.rs
what: census test: every boundary names a bounded read that stands
@task_file n=17 path=tests/path1_run_start.rs
what: end-to-end test of the run start path over the fake agent: the child's command line and launch pair
@task_file n=18 path=tests/cli_open.rs
what: end-to-end test of the open verb: the terminal argv it hands the window
@task_item n=1 part=touches
The model word format contract: its class grows from lowercase letters, digits, dots and hyphens to those plus slash and colon; the first byte and the 64-byte bound stay; a row stating dots or hyphens only is stale.
@task_item n=2 part=touches
The config.json default_model contract and the config keys-equal-the-schema rule: the schema's default_model pattern now admits slash and colon.
@task_item n=3 part=touches
The run --model argument contract (and the model argument of revive, adopt, open and switch): the fixed usage message now names the class with colon and slash.
@task_item n=4 part=touches
The compiled default launch pair decision: the pair stays the constant in the Claude agent crate and is now the default the Claude adapter declares, no longer a contract method.
@task_item n=5 part=touches
The launch pair contract on the child's command line: the pair goes after the plugin flag only for an adapter that declares model and effort flags, not at every start and resume of any child.
@task_item n=6 part=touches
The Claude-first-behind-one-adapter-contract decision and the second-agent-as-sibling-crate decision: the contract's default-pair and launch-args methods are retired and the tuple launch flags replaced by one optional declaration.
@task_item n=7 part=touches
The Claude flag literals in the agent crate decision: the literals stay in the agent crate and are now handed through the adapter's declaration.
@task_item n=8 part=touches
The inherited CLAUDE names stripped from the child decisions (child-env-claude-strip, claude-env-stripped-from-child): every adapter's child now loses every inherited CLAUDE name through a floor; a row saying any child keeps a claude_env_keep name is stale.
@task_item n=9 part=touches
The config.json claude_env_keep contract: the keep list is the Claude child's alone; another adapter's child never keeps a CLAUDE name.
@task_item n=10 part=touches
The R8 parent-identity floor decision: the floor now covers every adapter's child, joined with the adapter's own strip.
@task_item n=11 part=touches
The environment strip reads names only decisions: the new two-tier strip still reads names only; the process-start env_kept and env_stripped_known lines are unchanged.
@task_item n=12 part=touches
The switch-in-place decision and the channel switch method: the respawn takes plugin words, resume words and pair from the recorded agent kind's adapter; an adapter with no declared flags answers -32603 before the flight guard.
@task_item n=13 part=touches
The channel fault code -32603: a switch over an adapter that declares no flags now answers it.
@task_item n=14 part=touches
The CLI internal-error output: a start over an adapter that declares no flags is refused internal-error right after program resolution.
@task_item n=15 part=touches
The child spawned last in the start order decision: the new no-flags refusal stands before any snapshot, child or bind.
@task_item n=16 part=touches
The revive hands the recorded pair and recorded launch pair on the child's command line decisions: the recorded pair is checked against the grown model class and handed only through the declaring adapter.
@task_item n=17 part=touches
The launch pair handed, never verified decision: the pair is handed as before, now through the adapter's declaration.
@task_item n=18 part=touches
The list item model contract and the board read model: the shown launch model is checked by the grown model class.
@task_item n=19 part=touches
The bounded readers decision: its census needle was re-pointed after the config default read took two more arguments.
@task_fact n=1 slug=established-decisions
fact: Each agent adapter declares its launch flags (model flag, effort flag, default model, default effort) or declares none; an adapter that declares none gets no launch pair, and is refused internal-error at a start before any snapshot, child or bind and -32603 at a switch, until the generic worker start decides its launch line.
@task_fact n=2 slug=occupied-resources
fact: The child's environment strip is two tiers: the adapter's own strip joined with a CLAUDE-name floor every adapter's child gets; the claude_env_keep list is honoured for a claude child alone.
@task_item n=1 part=untouched
The wheel, its claim, release and human take rules: nothing in the wheel moved.
@task_item n=2 part=untouched
Send, paste, confirmation and readiness gate rows: no send, paste bound or confirmation window changed.
@task_item n=3 part=untouched
Hooks, hook tiers, dialog hold and dialog answer rows: no hook or dialog behaviour changed.
@task_item n=4 part=untouched
The MCP server, its tools, stdin cap and deadlines: no MCP surface changed.
@task_item n=5 part=untouched
Verify, the capability ledger, stamps and recorded fixtures: no ledger row, stamp or verify step changed.
@task_item n=6 part=untouched
The code word format and the ViolaName class: their byte classes are unchanged; only the model word grew.
@task_item n=7 part=untouched
Events log, snapshots, replay and liveness rows: no event kind, field or snapshot shape changed.
@task_item n=8 part=untouched
Socket directory, endpoint naming, peer trust and channel framing rows: no endpoint or frame shape changed.
@task_item n=9 part=untouched
Build system, CI, cargo-deny, toolchain and dependency rows: no crate, dependency or gate added.
@task_item n=10 part=untouched
Child program resolution and the open and up spawns: their resolution is unchanged.
