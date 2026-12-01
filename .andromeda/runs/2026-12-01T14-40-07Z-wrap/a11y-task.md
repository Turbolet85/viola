@task_prose part=session
The session gave each agent adapter its own launch profile: the adapter now declares its model flag, effort flag and default model/effort pair, or declares none.
The model word's byte class grew from lowercase letters, digits, dots and hyphens to also take slash and colon (first byte a lowercase letter, at most 64 bytes, unchanged); the usage refusal's fixed message now reads: a model is [a-z0-9.:/-], 1-64 characters, starting with a letter.
The config.json default_model pattern grew by the same two bytes; no config key, env var or flag was added.
Every adapter's child now loses every inherited CLAUDE* name as a floor; the claude_env_keep list keeps a name for a claude child alone.
An adapter that declares no launch flags is refused at a start with the existing internal-error refusal and at a switch with -32603; no kind of the closed set reaches either arm, since only claude exists.
Retired: the contract methods default_pair and launch_args and the tuple form of launch_flags. CI green 7/7; no spec-master edit.
@task_file n=1 path=crates/viola-core/src/lib.rs
what: the shared core crate holding the model word's validator and its closed byte class, beside the code word's validator
@task_file n=2 path=crates/viola-agent/src/lib.rs
what: the agent contract crate — the Agent trait every adapter answers and the new launch-flags declaration
@task_file n=3 path=crates/viola-agent-claude/src/adapter.rs
what: the Claude adapter — its declared model flag, effort flag and default pair, and its own environment strip
@task_file n=4 path=src/agent.rs
what: the wrapper's agent selection — now also the child environment strip, the adapter's own set joined with the CLAUDE* floor
@task_file n=5 path=src/run/launch.rs
what: the start's launch reading — the default model/effort pair read from config.json and the check that no user argument names the pair
@task_file n=6 path=src/run/mod.rs
what: the run component that builds the wrapped child's argv — plugin words, then the model/effort pair only for an adapter that declares flags
@task_file n=7 path=src/cmd/run.rs
what: viola run, the start — the CLI verb's clap model parser and the start's refusal of an adapter with no declared flags (internal-error)
@task_file n=8 path=src/run/switch.rs
what: viola switch's respawn — the recorded kind's adapter, the pair of the switch channel, and the -32603 answer for an adapter with no flags
@task_file n=9 path=src/cmd/revive.rs
what: viola revive — its argument check on the model/effort pair and the recorded pair it re-hands
@task_file n=10 path=src/cmd/adopt.rs
what: viola adopt — the CLI verb's model argument parsed by the model word's validator
@task_file n=11 path=src/cmd/run/test_cases.rs
what: the start's unit test cases for the default pair read
@task_file n=12 path=src/cmd/run/test_cases_start.rs
what: the start's unit test cases for the launch snapshot
@task_file n=13 path=crates/viola-state/src/board.rs
what: the viola list board's rendering, including the shown launch model/effort column
@task_file n=14 path=schemas/config.v1.json
what: the config.json schema — the default_model pattern
@task_file n=15 path=tests/cli_controls_not_disableable.rs
what: the integration suite checking that controls cannot be disabled
@task_file n=16 path=tests/contract_bounded_readers.rs
what: the census suite naming each bounded reader at its boundary
@task_file n=17 path=tests/path1_run_start.rs
what: the end-to-end suite of viola run's start — the argv handed to the wrapped child
@task_file n=18 path=tests/cli_open.rs
what: the end-to-end suite of viola open — the argv handed to the terminal
@task_item n=1 part=touches
A fixed CLI string changed: the model word's usage refusal message now states the class [a-z0-9.:/-]; rows that pin fixed CLI strings by literal or take fixed copy from design rule over it.
@task_item n=2 part=touches
The CLI fixed-message refusal form and the exit-2 usage refusal carry this new message text for run, revive, adopt, open and switch's model argument.
@task_item n=3 part=touches
The model word can now hold slash and colon; any row that says what bytes a printed model word may carry, or that the board's launch column prints, meets the grown class (still printable ASCII, no control byte to escape).
@task_item n=4 part=touches
The viola list board's shown launch column now may print a model word with slash or colon; board structure and order rows rule over that column.
@task_item n=5 part=touches
A new internal-error refusal arm at a start for an adapter that declares no launch flags, before any snapshot, child or bind; rows on the internal-error fault under --json and the revive --json internal-error refusal rule over its shape, though no kind of the closed set reaches it.
@task_item n=6 part=touches
A switch respawn answers -32603 for a recorded adapter with no flags, before the flight guard; a row on viola switch's result line or refusals meets that answer.
@task_item n=7 part=touches
The wrapped child's argv now carries the model/effort pair after the plugin words only for an adapter that declares flags; TUI passthrough entry rows that describe what the child is started with are reached indirectly.
@task_item n=8 part=touches
The child environment strip moved: every adapter's child loses every inherited CLAUDE* name and the keep list keeps a name for a claude child alone; the start's names-only child-start diagnostic line stays off the terminal, unchanged.
@task_item n=9 part=touches
The code word's format row shares the class token with the model word but is a true claim, no change: the code word's class stays [a-z0-9-]; a picker should confirm it is not stale.
@task_item n=10 part=touches
The contract methods default_pair and launch_args and the tuple form of launch_flags are retired, replaced by one launch-flags declaration per adapter; any row naming those methods is stale.
@task_item n=11 part=untouched
Colour and SGR rows (amber DIALOG, bold NAME, dim stale rows, no SGR off a terminal, word beside every SGR span): no colour decision or SGR span changed.
@task_item n=12 part=untouched
Keyboard and wheel rows (human keystrokes never blocked, human key takes the wheel, non-editing stdin list, console key labels): no keystroke handling changed.
@task_item n=13 part=untouched
Screen-reader target and manual pass rows (Orca with GNOME Terminal or foot), and the absences of a web frontend, touch surface and internationalization: untouched.
@task_item n=14 part=untouched
Time bounds (dialog hold, open's live wait, switch reap wait, window wait, compositor read deadline): no bound moved.
@task_item n=15 part=untouched
A11y CI integration and SLO rows (fail-fast gate, zero flakiness, no separate a11y driver, coverage and doctest): no gate or harness surface changed.
@task_item n=16 part=untouched
Link, unlink, plugin install, verify, wait and hook-call output and refusal rows: none of those verbs' output changed.
