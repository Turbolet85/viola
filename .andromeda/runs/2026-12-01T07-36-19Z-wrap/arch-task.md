@task_prose part=session
The session adds agent selection by kind: a closed agent kind (one member, claude) in the agent contract crate, and one selection point in the root bin that maps a kind to its adapter.
viola run takes --agent (default claude), viola open takes an optional --agent it passes on to the run it spawns, and the hidden viola hook takes --agent (default claude); any other word is refused by the CLI parser before any home read, and hook refuses it silently with exit 0 and no line.
Every start (run, revive, adopt) now records its kind: the launch event line's data grows from model and effort to model, effort and agent, and the instance snapshot's launch member gains an optional agent; the snapshot envelope v stays 1.
A switch carries the recorded kind onto its new launch line and rewritten snapshot; an absent recorded kind reads claude, an unrecognised word is carried as recorded; the switch reply stays model and effort.
The snapshot replay takes the kind from the last launch line when it is a string; older state without a kind reads claude.
No crate, module, dependency, crate edge, config key, env var, schema file or harness step was added; the plugin's hook config passes no --agent.
@task_file n=1 path=crates/viola-agent/src/lib.rs
what: the agent adapter contract crate; edited to hold the closed agent kind type, its wire word and its reading of a recorded word
@task_file n=2 path=crates/viola-core/src/lib.rs
what: the normalised event kinds and their data-key table; edited so the launch kind's data keys are model, effort and agent
@task_file n=3 path=crates/viola-state/src/board.rs
what: the board read model behind list; edited for the launch member's new optional field
@task_file n=4 path=crates/viola-state/src/replay.rs
what: the snapshot replay from the events log; edited to recover the kind from the last launch line
@task_file n=5 path=crates/viola-state/src/snapshot.rs
what: the instance snapshot shape; edited so its launch member gains optional agent, omitted when absent
@task_file n=6 path=crates/viola-state/tests/state_replay.rs
what: the snapshot replay tests; edited with cases for a logged kind and an older launch line with none
@task_file n=7 path=src/agent.rs
what: the root bin's adapter selection; edited to hold the one kind-to-adapter selection point and the shared --agent value parser
@task_file n=8 path=src/cmd/adopt.rs
what: the adopt verb, a start through the start path; edited so adopt records the claude kind
@task_file n=9 path=src/cmd/hook.rs
what: the hidden hook command; edited to take --agent and answer through the selected kind's adapter
@task_file n=10 path=src/cmd/open.rs
what: the open verb and its closed argv for the spawned run; edited to take --agent and pass it only when given
@task_file n=11 path=src/cmd/revive.rs
what: the revive verb, a start through the start path; edited so revive records the claude kind
@task_file n=12 path=src/cmd/run.rs
what: the run verb and the start order; edited to take --agent and write the kind into the recorded launch before the first snapshot and launch line
@task_file n=13 path=src/cmd/run/test_cases.rs
what: the run verb's unit cases; edited for the start spec's new kind
@task_file n=14 path=src/cmd/run/test_cases_start.rs
what: the start path's unit cases; edited so the recorded launch reads the claude kind
@task_file n=15 path=src/run/launch.rs
what: the launch pair handling of a running wrapper; edited to carry the kind beside the pair
@task_file n=16 path=src/run/mod.rs
what: the wrapper's run loop module; edited for the launch's new kind field
@task_file n=17 path=src/run/switch.rs
what: the in-place model and effort switch; edited to carry the recorded kind onto the switch's launch line and snapshot
@task_file n=18 path=tests/chaos_snapshot_replay.rs
what: the chaos test of snapshot replay; edited for the kind in the replayed launch
@task_file n=19 path=tests/cli_instance_state.rs
what: the integration test of the instance state a start writes; edited so the pinned launch data carries agent claude
@task_file n=20 path=tests/cli_revive.rs
what: the revive integration tests; edited so a revived start's launch reads the claude kind
@task_file n=21 path=tests/contract_agent_seam.rs
what: the adapter seam census of claude-naming sites; its module doc edited, its list unchanged at eleven
@task_file n=22 path=tests/path1_run_start.rs
what: the run start path integration tests; edited so the start's launch line and snapshot read the claude kind
@task_file n=23 path=tests/cli_agent_kind.rs
what: new integration tests of the --agent flag on run and open and of adopt's recorded kind
@task_file n=24 path=tests/hook_agent_kind.rs
what: new integration tests of hook's --agent: claude answers as with none, any other word exits silently
@task_item n=1 part=touches
contract/event-data/launch: the launch event data now holds model, effort and agent; the data keys move from two to three.
@task_item n=2 part=touches
contract/instance-snapshot/launch: the snapshot's launch member gains optional agent (absent reads claude), its fields two to three; contract/snapshot-envelope/v stays 1.
@task_item n=3 part=touches
contract/wrapper-event-appends/launch: a switch's launch line now carries the recorded kind beside the new pair.
@task_item n=4 part=touches
contract/normalised-event-kinds/launch and decision/event-kinds-agent-neutral: the launch kind's data key table in the core crate gains agent, so the events reader counts no unknown field for it.
@task_item n=5 part=touches
contract/cli-verbs/open: open gains an optional --agent, passed onto the spawned run's argv only when given.
@task_item n=6 part=touches
contract/viola-cli-arguments rows for run (run-model, run-effort, run-origin and their siblings): run gains --agent beside them, a closed value with default claude.
@task_item n=7 part=touches
decision/second-agent-sibling-crate: re-written on the operator's OF-3 answer; the closed kind lives in the agent contract crate, the selection in the root bin, later adapters as sibling crates.
@task_item n=8 part=touches
decision/claude-first-behind-adapter-contract: the adapter is now chosen by kind at one selection point, claude the one kind and the default.
@task_item n=9 part=touches
decision/claude-shapes-isolated, decision/claude-shapes-in-one-crate, decision/agent-contract-crate-direction: the agent contract crate now holds the wire word claude as a kind; std-only, no new edge; the state crate takes no edge to it.
@task_item n=10 part=touches
decision/snapshot-replay-log-fields-only: the replay now also recovers the kind from the last launch line when it is a string.
@task_item n=11 part=touches
decision/absent-optional-fields-omitted, decision/missing-equals-null-on-read, decision/versioned-tolerant-own-formats, decision/versioned-records-no-migrations: older snapshots and launch lines without a kind read claude, no version move.
@task_item n=12 part=touches
decision/switch-in-place and contract/channel-methods/switch: a switch now writes the recorded kind; its reply stays model and effort.
@task_item n=13 part=touches
decision/revive-pair-from-record and decision/revive-in-place: revive and adopt record the claude kind, not a kind read from the record.
@task_item n=14 part=touches
decision/run-start-order: the start writes the kind into the recorded launch before the first snapshot and launch line.
@task_item n=15 part=touches
contract/viola-hook-exit-codes/0, decision/hooks-fail-open, decision/hook-never-writes-stderr: a hook given an unknown --agent word exits 0 with empty streams, no role-file line and no events line.
@task_item n=16 part=touches
contract/cli-exit-codes/2, contract/viola-open-exit-codes/2: run and open refuse an agent word outside the set with the parser's usage error, exit 2, before any home read, log, pin, spawn or frame.
@task_item n=17 part=touches
decision/hyprctl-direct-spawn and decision/cli-flag-and-subcommand-style: open's closed spawn argv gains --agent and its word between --effort and --origin.
@task_item n=18 part=touches
decision/launch-pair-handed-not-verified, decision/default-launch-pair, decision/recorded-pair-on-child-argv: the kind is recorded beside the pair but not put on the claude child's argv; the child argv is unchanged.
@task_item n=19 part=touches
decision/wrapper-events-log-only: the kind rides only the log-only launch line and the snapshot; no reader or list item shows it.
@task_item n=20 part=touches
name/command/hook and name/command/open, name/command/run: no command taken or freed, but each verb gains --agent.
@task_fact n=1 slug=occupied-resources
fact: viola run --agent takes a closed agent word, today claude alone, default claude; any other word is a usage error, exit 2, before any home read, log, pin, spawn or frame.
@task_fact n=2 slug=occupied-resources
fact: viola open --agent is optional and is passed to the spawned run only when given; an open naming none spawns the argv it spawned before.
@task_fact n=3 slug=occupied-resources
fact: the hidden viola hook takes --agent, default claude; any other word is a silent exit 0 with no body, no role-file line and no events line; the plugin's hook config passes none.
@task_fact n=4 slug=established-decisions
fact: the closed agent kind is defined in the agent contract crate and the adapter is chosen from it at one selection point in the root bin; every existing caller gets the claude adapter.
@task_fact n=5 slug=standard-contracts
fact: every start writes its agent kind into the snapshot's launch and the launch line; a switch writes the recorded kind, an absent one as claude, an unrecognised word carried as recorded.
@task_fact n=6 slug=standard-contracts
fact: the recorded agent kind is shown by no reader: the list item, list --json, the MCP list item and the switch reply are unchanged.
@task_item n=1 part=untouched
MCP tools, their results and the MCP list item: unchanged, they show no kind.
@task_item n=2 part=untouched
The wrapper channel frames, protocol version, fault codes and refusal details: no method, field or code changed.
@task_item n=3 part=untouched
The stack, dependencies, cargo-deny policy, toolchain and MSRV: no crate, dependency or edge added or bumped.
@task_item n=4 part=untouched
CI, the pre-push gate, coverage floors, fuzz and perf: no harness verb, step or threshold moved.
@task_item n=5 part=untouched
config.json keys, VIOLA_ and AGENT_RUN_ environment names, and the child environment: none added or changed.
@task_item n=6 part=untouched
The wheel, send, readiness gate, paste, dialog hold and confirmation rules: the session reaches none of them.
@task_item n=7 part=untouched
Capability ledger stamps, verify and its refusal codes, the pinned copy and the plugin install: unchanged.
@task_item n=8 part=untouched
Hyprland seam errors, window features, the socket directory and endpoint naming: unchanged.
@task_item n=9 part=untouched
Binary and crate names: no binary or crate added, renamed or freed.
