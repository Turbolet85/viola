@task_prose part=session
The session added a closed agent kind (one word, claude) and an --agent flag on viola run, viola open and the hidden viola hook, claude the default.
Every start (run, revive, adopt) now records its kind: the launch event line's data grows from model and effort to model, effort and agent, and the instance snapshot's launch member gains an optional agent (absent reads claude, the envelope v stays 1).
A switch carries the recorded kind onto its own launch line and the rewritten snapshot; replay keeps the last launch line's agent when it is a string; the switch reply is unchanged.
A word outside the set is refused by the argument parser: run and open exit 2 with usage text before any home read, log, pin, spawn or frame; hook treats it as unparsed and exits 0 silently with no role-file line and no events line.
The adapter selection point moved to one function choosing the adapter by kind; the hook's handlers take that adapter; the kind type does no I/O and writes no log line or span; no crate, dependency, log field, span, detail code or gate changed.
@task_file n=1 path=crates/viola-agent/src/lib.rs
what: the viola-agent crate, the agent adapter contract; it gains the closed agent kind type, std-only with no I/O, no log line and no span
@task_file n=2 path=crates/viola-core/src/lib.rs
what: the viola-core crate, the closed event kind table; the launch event's data keys gain agent
@task_file n=3 path=crates/viola-state/src/board.rs
what: the viola-state board, the in-memory instance state built from the snapshot and the events log
@task_file n=4 path=crates/viola-state/src/replay.rs
what: the viola-state replay, which rebuilds a snapshot from the events log; it now keeps the last launch line's agent
@task_file n=5 path=crates/viola-state/src/snapshot.rs
what: the viola-state instance snapshot, its launch member gaining an optional agent with no envelope v move
@task_file n=6 path=crates/viola-state/tests/state_replay.rs
what: the state replay tests, two cases added for the logged agent and an older launch line with none
@task_file n=7 path=src/agent.rs
what: the root binary's agent adapter selection point, choosing the adapter by kind, and the shared --agent value parser
@task_file n=8 path=src/cmd/adopt.rs
what: the viola adopt start, which records claude as its kind
@task_file n=9 path=src/cmd/hook.rs
what: the hidden viola hook verb, its handlers and dialog path now taking the adapter of the given --agent kind
@task_file n=10 path=src/cmd/open.rs
what: the viola open verb and its closed spawn argument list, which passes --agent and its word only when given
@task_file n=11 path=src/cmd/revive.rs
what: the viola revive start, which records claude as its kind
@task_file n=12 path=src/cmd/run.rs
what: the viola run start, its start spec and the start state written before the first snapshot and the launch line
@task_file n=13 path=src/cmd/run/test_cases.rs
what: the viola run start unit cases
@task_file n=14 path=src/cmd/run/test_cases_start.rs
what: the viola run start-state unit cases, reading claude as the recorded kind
@task_file n=15 path=src/run/launch.rs
what: the wrapper's launch pair handling, the recorded model, effort and now agent
@task_file n=16 path=src/run/mod.rs
what: the viola run wrapper loop, carrying the recorded launch
@task_file n=17 path=src/run/switch.rs
what: the wrapper's model and effort switch, which writes a launch line and rewrites the snapshot; it now carries the recorded kind
@task_file n=18 path=tests/chaos_snapshot_replay.rs
what: the chaos snapshot-replay integration tests
@task_file n=19 path=tests/cli_instance_state.rs
what: the instance-state integration tests, their pinned launch data gaining agent claude
@task_file n=20 path=tests/cli_revive.rs
what: the viola revive integration tests
@task_file n=21 path=tests/contract_agent_seam.rs
what: the agent adapter seam census test, its module doc mended; its list of claude namers unchanged at 11
@task_file n=22 path=tests/path1_run_start.rs
what: the run start path integration tests, reading the recorded kind on the launch line and the snapshot
@task_file n=23 path=tests/cli_agent_kind.rs
what: new integration tests of the --agent flag on run and open, the refusal before any home and the kind recorded by run and adopt
@task_file n=24 path=tests/hook_agent_kind.rs
what: new integration tests of viola hook --agent, an unknown word silent with no role-file line, and claude answering as with none
@task_item n=1 part=touches
The rule that the launch line has no trace of its own: the launch line now carries the agent kind, still untraced, and a switch's launch line carries it too.
@task_item n=2 part=touches
The rules keeping event payloads out of process logs and making events.ndjson the product audit stream: the agent kind is a new launch-line payload key written only to the events log and the snapshot, never to a process log line or span.
@task_item n=3 part=touches
The events log line shape and event stream line contracts and the run start events order: the launch line's data keys move from two (model, effort) to three (model, effort, agent); the order of start lines is unchanged.
@task_item n=4 part=touches
The rules that product readers read the snapshot through replay and the replayed snapshot's fields: replay now keeps the last launch line's agent when it is a string, an absent or non-string one leaves it none.
@task_item n=5 part=touches
The hook rules that keep exit 0, fail open silently, never write stderr and write no role-file line before the instance check: a hook given an agent word outside the set is unparsed, exits 0 with empty streams, no role-file line and no events line.
@task_item n=6 part=touches
The hook stdout and hook span contracts (viola hook event, the dialog path): the hook now accepts a hidden --agent, defaulting to claude, and answers with the kind's adapter; with claude it answers as with none.
@task_item n=7 part=touches
The rules that viola-agent and viola-core emit no telemetry: viola-agent gains the kind type and viola-core a catalog row, neither with any I/O, log line or span.
@task_item n=8 part=touches
The run terminal output start-refusal contract and run silent on the terminal: run and open refuse an agent word outside the set with the argument parser's usage text and exit 2, before any home read, log open, pin, spawn or frame.
@task_item n=9 part=touches
The rules that the role is taken from argv before clap and that the home-tree and instance checks precede log init: the new --agent refusal happens at argument parsing, before any process log opens.
@task_item n=10 part=touches
The rules that viola adopt start and viola revive start log as run: both starts now record claude as their kind on the launch line and snapshot.
@task_item n=11 part=touches
The CLI process-log file rows for viola open and viola switch: open gains an optional --agent on its closed argument list, and a switch now writes the recorded kind onto its launch line.
@task_item n=12 part=touches
The rule that there is no agent-mode flag: the new --agent flag selects the wrapped agent kind and is no agent-mode or telemetry flag; a picker should check the name does not clash.
@task_item n=13 part=touches
The rules that claude internals are no contract and the claude-child naming of process-start subjects: the adapter is now chosen by kind through one selection point, claude the only kind, the claude-child subject unchanged.
@task_item n=14 part=touches
The rules that unknown fields are counted by the events reader and schema words no build can emit are removed: agent is now a declared launch data key, so the reader counts no unknown field for it.
@task_fact n=1 slug=span-trace-coverage
fact: The agent kind (closed set, claude alone) is recorded only on the launch event line and in the snapshot's launch member, written by every start and carried by a switch; it is never in a process log line, span or detail code.
@task_fact n=2 slug=span-trace-coverage
fact: viola hook given an agent word outside the set is unparsed: exit 0, empty stdout and stderr, no role-file line and no events line.
@task_fact n=3 slug=3-observability-harness-contract
fact: viola run and viola open given an agent word outside the set exit 2 with the argument parser's usage text before any home read, log open, pin, spawn or frame, so they write no process log line.
@task_item n=1 part=untouched
The MCP server rows (stdio frames, tool results, refusals): no MCP tool, item or result changed; list --json and the MCP list item show no kind.
@task_item n=2 part=untouched
The channel, send, wait, wheel and dialog content rows: no method, reply, refusal word or log field changed; the switch reply stays model and effort.
@task_item n=3 part=untouched
The diagnostics line schema, its field names, levels, detail codes, subject enum and parse-rejected details: no field, code or subject added.
@task_item n=4 part=untouched
The panic capture and error-reporting rows: no panic path, catch site, reporter or error message changed.
@task_item n=5 part=untouched
The CI, gate, secret-scan, perf budget and SLO rows: no CI step, gate, threshold or budget changed; dependencies unchanged.
@task_item n=6 part=untouched
The PII scrubbing, redaction and NEVER-log rows: the kind is a closed word, no content, secret or path is logged.
@task_item n=7 part=untouched
The heartbeat, liveness, config.json, service identity and log file location rows: no key, path, mode or identity changed.
