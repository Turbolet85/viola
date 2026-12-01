@task_prose part=session
The session gave each agent adapter its own launch profile: the adapter declares its model flag, effort flag and default model/effort pair, or declares none; the contract methods default_pair and launch_args and the tuple form of launch_flags are retired.
The start and the switch's respawn now reach the recorded or chosen kind's adapter for its env strip, plugin words, default pair and argv; the model and effort pair goes after the plugin words only for an adapter that declares flags.
An adapter declaring no flags is refused at a start with the existing internal-error, after program resolution and before any snapshot, child or bind; the switch answers -32603 before its flight guard. No kind of the closed set reaches either arm; only claude exists.
The child's env strip became two-tier: the adapter's own strip joined with a floor, so every adapter's child loses every inherited CLAUDE* name, and the claude_env_keep list keeps a name for a claude child alone; the existing names-only child process-start line is unchanged.
The model word's byte class grew from [a-z0-9.-] to [a-z0-9.:/-] (first byte a lowercase letter, at most 64 bytes, unchanged), in the validator, the fixed usage message and the config schema's default_model pattern; no config key, env var, flag, dependency, log field or event was added.
CI ran green 7/7 on the pushed head; v3-06 implemented, v3-05 not claimed; an out-of-set recorded agent word at the switch is carried to the Generic worker start entry, not settled here.
@task_file n=1 path=crates/viola-core/src/lib.rs
what: viola-core, the shared core crate that emits no telemetry; holds the model word validator (is_model_word) and its byte class
@task_file n=2 path=crates/viola-agent/src/lib.rs
what: viola-agent, the agent contract crate that emits no telemetry; holds the Agent trait and the new LaunchFlags declaration
@task_file n=3 path=crates/viola-agent-claude/src/adapter.rs
what: the Claude adapter, the wrapped claude CLI's agent adapter; its launch flags, default pair and its own CLAUDE env strip plan
@task_file n=4 path=src/agent.rs
what: the root agent seam; the child env strip of a start, the adapter's strip joined with the CLAUDE* identity floor and the claude_env_keep list
@task_file n=5 path=src/run/launch.rs
what: viola run's launch-pair reading, the default model/effort pair read from config.json and the model/effort argument check
@task_file n=6 path=src/run/mod.rs
what: viola run, the wrapper that builds the claude child's argv (plugin flag, then the model/effort pair) and spawns it on the PTY
@task_file n=7 path=src/cmd/run.rs
what: the viola run start, its spawn of the claude child, the env strip, the pin and plugin step and the internal-error refusal arm
@task_file n=8 path=src/run/switch.rs
what: the viola switch respawn over the channel; the recorded kind's adapter, its resume words, pair and -32603 answer
@task_file n=9 path=src/cmd/revive.rs
what: viola revive, the revive start and its preflight argument check of the recorded model/effort pair
@task_file n=10 path=src/cmd/adopt.rs
what: viola adopt, the adopt start's model argument parsing
@task_file n=11 path=src/cmd/run/test_cases.rs
what: unit test cases of the viola run start, the default pair read
@task_file n=12 path=src/cmd/run/test_cases_start.rs
what: unit test cases of the viola run start path
@task_file n=13 path=crates/viola-state/src/board.rs
what: viola-state's board, the shown launch line of an instance (model and effort words)
@task_file n=14 path=schemas/config.v1.json
what: the config.json schema; the default_model pattern
@task_file n=15 path=tests/cli_controls_not_disableable.rs
what: the controls-not-disableable integration suite, the cli refusals that cannot be turned off
@task_file n=16 path=tests/contract_bounded_readers.rs
what: the bounded-readers census suite, each boundary naming a bounded read
@task_file n=17 path=tests/path1_run_start.rs
what: the path-1 run start E2E suite, the claude child's argv at a start over the fake agent
@task_file n=18 path=tests/cli_open.rs
what: the viola open integration suite, the terminal argv handed at an open
@task_item n=1 part=touches
The CLAUDE environment strip decision: the child keeps a claude_env_keep name only when it is a claude child; every adapter's child loses every inherited CLAUDE* name. A row saying the child or the wrapped child keeps a kept name for any child is stale.
@task_item n=2 part=touches
The identity floor always stripped: the floor is now applied to every adapter's child as a second tier joined with the adapter's own strip, the keep list honoured for claude alone.
@task_item n=3 part=touches
The R8 strip logged as names only and the env names-only rule: the strip plan now joins two tiers; the existing names-only process-start line of the child carries the joined plan, still names only, no value read.
@task_item n=4 part=touches
The process-start line of the claude child, its env_kept, env_stripped_count and env_stripped_known fields: their values now come from the joined strip (adapter set plus floor, kept names for claude alone).
@task_item n=5 part=touches
Stripped CLAUDE values never logged and CLAUDE* values never logged: the rule now rules over a strip that every adapter's child goes through, not the Claude adapter alone.
@task_item n=6 part=touches
The CLI internal error contract and the run start refusal: a start whose adapter declares no launch flags is refused with the existing internal-error, after program resolution and before any snapshot, child or bind (no closed-set kind reaches it).
@task_item n=7 part=touches
The JSON-RPC -32603 error and the channel response -32603: the switch answers -32603 for a recorded kind whose adapter declares no flags, before its flight guard.
@task_item n=8 part=touches
The child settings argument never logged and the launch line untraced: the claude child's argv now takes the model/effort pair after the plugin flag only for an adapter that declares flags; no new line or span.
@task_item n=9 part=touches
The run start span attributes and span chain (pty.spawn, run.pin_copy, run.start): the start now reaches the chosen kind's adapter for strip, plugin files, default pair and argv; no attribute added.
@task_item n=10 part=touches
The revive start and adopt start logging as run, and the revive preflight order: the revive argument check of the model/effort pair now goes through the default adapter's declared flags.
@task_item n=11 part=touches
The config.json parse-rejected line (unknown-value on default_model): the accepted model word class grew by / and :, so a provider model word no longer draws a rejection.
@task_item n=12 part=touches
The diag subject claude-child and the child spawn log subject: the start and the switch respawn now spawn through the recorded or chosen kind's adapter; the subject word is unchanged.
@task_fact n=1 slug=span-trace-coverage
fact: The child env strip is two tiers: the adapter's own strip joined with a CLAUDE* floor, so every adapter's child loses every inherited CLAUDE* name, and a claude_env_keep name is kept for a claude child alone.
@task_fact n=2 slug=error-capture-reporting
fact: A start whose adapter declares no model/effort launch flags is refused with internal-error before any snapshot, child or bind, and the switch answers -32603 before its flight guard; no kind of the closed set reaches either arm until Generic worker start decides that adapter's launch line.
@task_item n=1 part=untouched
The diagnostic line schema, its field names, event enum and level rules: no field, event or detail code was added or renamed.
@task_item n=2 part=untouched
The code word class row: the code word keeps its [a-z0-9-] class; only the model word's class grew.
@task_item n=3 part=untouched
Panic capture, the panic line and panic outcome by role: no catch site, hook or panic path moved.
@task_item n=4 part=untouched
CI gates, perf budgets, secret scan and artifact upload rules: no gate, threshold or budget moved; no dependency added or bumped.
@task_item n=5 part=untouched
Metric coverage, heartbeat and liveness rows: no counter, gauge or staleness threshold changed.
@task_item n=6 part=untouched
The send, dialog, wait, wheel and hook paths and their log fields and spans: none was reached.
@task_item n=7 part=untouched
The MCP server, its tools, stdout and refusal codes: not reached.
@task_item n=8 part=untouched
Telemetry exporters, OTel, error reporters and network egress absences: nothing added.
