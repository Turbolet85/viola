@task_prose part=session
The session added an agent selection flag, --agent, to viola run (default claude), viola open (optional, passed on only when given) and the hidden viola hook (default claude); claude is the one word the set holds.
A word outside the set is refused by the CLI's argument parser with its usage text and exit 2 before any home read, log, pin, spawn or frame; its fixed text reads an agent is one of claude. On viola hook the same parse error is silent: exit 0, empty streams, no line written.
Every start (run, revive, adopt) now records the agent kind claude in the instance snapshot's launch member and on the launch event line, whose data keys move from model and effort to model, effort and agent; a switch carries the recorded kind; older state with no kind reads as claude.
No reader shows the kind: the list board, list --json, the MCP items and the switch's reply are unchanged; the plugin's hook wiring passes no --agent.
The adapter for a kind is chosen at one selection point; the hook's handlers now take the kind's adapter. No exit code, refusal layout, SGR rule, help group or time bound was added or moved.
@task_file n=1 path=crates/viola-agent/src/lib.rs
what: the agent adapter contract crate; now holds the closed agent kind (claude alone), its wire word and the reading of a recorded kind
@task_file n=2 path=crates/viola-core/src/lib.rs
what: the shared core catalog of event kinds and their data keys; the launch event row gains the agent key
@task_file n=3 path=crates/viola-state/src/board.rs
what: the board state built from snapshots and the events log, the source the viola list board reads
@task_file n=4 path=crates/viola-state/src/replay.rs
what: the replay of the events log into instance state; the last launch line's agent becomes the held launch's
@task_file n=5 path=crates/viola-state/src/snapshot.rs
what: the instance snapshot shape; its launch member gains an optional agent field, the envelope version unchanged
@task_file n=6 path=crates/viola-state/tests/state_replay.rs
what: the state replay tests; two cases added for the logged agent and an older launch line with none
@task_file n=7 path=src/agent.rs
what: the one agent selection point choosing the adapter for a kind, and the shared parser of the --agent word with its fixed error text
@task_file n=8 path=src/cmd/adopt.rs
what: the viola adopt verb, whose start records the kind claude
@task_file n=9 path=src/cmd/hook.rs
what: the hidden viola hook verb, the plugin's hook event and dialog calls; gains --agent and threads the kind's adapter
@task_file n=10 path=src/cmd/open.rs
what: the viola open verb and its closed argv to the started run; gains an optional --agent passed on only when given
@task_file n=11 path=src/cmd/revive.rs
what: the viola revive verb, whose start records the kind claude
@task_file n=12 path=src/cmd/run.rs
what: the viola run verb and the start path; gains --agent and writes the kind into the recorded launch before the first snapshot and launch line
@task_file n=13 path=src/cmd/run/test_cases.rs
what: the run verb's unit cases
@task_file n=14 path=src/cmd/run/test_cases_start.rs
what: the start path's unit cases, reading the recorded kind claude
@task_file n=15 path=src/run/launch.rs
what: the launch spec and recorded launch pair of model and effort, now with the agent kind
@task_file n=16 path=src/run/mod.rs
what: the run wrapper's session loop that carries the launch into its state
@task_file n=17 path=src/run/switch.rs
what: the viola switch respawn of the model and effort pair; carries the recorded kind onto its launch line and snapshot, its reply unchanged
@task_file n=18 path=tests/chaos_snapshot_replay.rs
what: the chaos test of snapshot and events-log replay
@task_file n=19 path=tests/cli_instance_state.rs
what: the CLI instance state test; its pinned launch data gains the agent key
@task_file n=20 path=tests/cli_revive.rs
what: the viola revive CLI tests
@task_file n=21 path=tests/contract_agent_seam.rs
what: the agent seam census test of the names of the claude adapter; its module doc mended, the list unchanged at 11
@task_file n=22 path=tests/path1_run_start.rs
what: the viola run start path tests, reading the recorded kind on a default start
@task_file n=23 path=tests/cli_agent_kind.rs
what: new CLI tests of --agent: run and open refuse a word outside the set before any home, run and adopt record claude
@task_file n=24 path=tests/hook_agent_kind.rs
what: new tests of viola hook --agent: a word outside the set exits silently and reads nothing, claude answers as with none
@task_item n=1 part=touches
The CLI usage-error exit 2 rows: viola run and viola open now refuse an --agent word outside the set through the argument parser with its usage text and exit 2, before any home is created or anything is written.
@task_item n=2 part=touches
The hook-call rows over viola hook event and dialog calls: hook gains a hidden --agent flag whose parse error is answered silently with exit 0, empty streams and no line, beside the refusals those rows already list.
@task_item n=3 part=touches
The fixed CLI strings pinned by literal and fixed copy from design rows: a new fixed text, an agent is one of claude, and the wire word claude are printed by the value parser of the three flags.
@task_item n=4 part=touches
The viola --help rows (served verbs only, usage line): viola run shows a new --agent option and viola open an optional one; hook stays hidden.
@task_item n=5 part=touches
The no-stack-trace and no-bare-error-text rows and the refusal format rows: the --agent refusal is the parser's usage text, not an unable/hint pair, as for any other usage error.
@task_item n=6 part=touches
The printed names are parsed arguments row: the agent word printed in the refusal and recorded is the parsed argument from a closed set.
@task_item n=7 part=touches
The viola run TUI passthrough entry and run diagnostics rows: a start with no --agent behaves as before save the recorded kind; the kind rides the log-only launch line and never reaches the terminal.
@task_item n=8 part=touches
The viola revive --json start refusal and start refusal rows: revive and adopt starts now record the kind claude; their refusals and outputs are unchanged.
@task_item n=9 part=touches
The viola switch output result line row: a switch now carries the recorded kind onto its launch line and snapshot while its result line and reply stay model and effort.
@task_item n=10 part=touches
The viola list board rows (order, caption, empty board): the board reads the snapshot whose launch member gained an optional agent field; no column, caption or word was added and no reader shows the kind.
@task_item n=11 part=touches
The boundary check never inspects claude content row: the hook's handlers now take the adapter of the selected kind rather than the fixed claude adapter; claude remains the only kind.
@task_fact n=1 slug=a11y-scope-summary
fact: viola hook given an --agent word outside the set exits 0 with empty stdout and stderr and writes no role-file or events line, as any unparsed hook call.
@task_fact n=2 slug=8-cognitive-accessibility
fact: The --agent value parser's fixed refusal text is an agent is one of claude, printed in the CLI's usage-error form with exit 2 before any home read.
@task_item n=1 part=untouched
Colour and SGR rows (amber, bold, dim, word beside every SGR, no SGR off a terminal, colour decision inputs): no colour or escape sequence was added or moved.
@task_item n=2 part=untouched
Screen-reader target and setup rows, manual keyboard and Orca passes: no output a reader hears changed shape.
@task_item n=3 part=untouched
CI integration and SLO rows (fail-fast gate, zero flakiness, coverage suite, no skips): no harness verb, CI step or gate threshold changed.
@task_item n=4 part=untouched
Human keystroke, wheel, focus-mouse-resize and send-refused-while-typing rows: the passthrough's keystroke handling and wheel rules are untouched.
@task_item n=5 part=untouched
Time-bound rows (dialog hold, open live wait, reap, window wait, compositor read deadline): no bound was added or moved.
@task_item n=6 part=untouched
viola link, unlink, verify, wait, up and plugin install output rows, and the instance-unreachable and exit 10 to 21 rows: none of these verbs or codes changed.
@task_item n=7 part=untouched
Absence rows (web or graphical frontend, touch surface, internationalization, user time limit, rendered page): no such surface was added.
@task_item n=8 part=untouched
Console rows (editing line, gutter mark, key labels, no key trap): the fleet console was not reached.
