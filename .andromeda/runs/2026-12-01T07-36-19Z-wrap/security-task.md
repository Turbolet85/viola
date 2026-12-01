@task_prose part=session
The session added an agent choice: viola run, viola open and the hidden viola hook each take --agent, a closed set that holds the one word claude, run and hook defaulting to claude, open passing it on only when given.
Any other word is refused by one shared value parser before any home read, log, pin, spawn or frame: run and open exit 2 with the usage text; hook treats it as an unparsed call and exits 0 silently, writing no role-file line and no events line.
Every start (run, revive, adopt) now records the agent kind beside the launch pair, in the instance snapshot's launch member (an optional field, envelope v unchanged) and in the launch event line, whose data keys go from two to three (model, effort, agent).
A switch carries the recorded kind onto its launch line and rewritten snapshot; the switch reply and params are unchanged; the replay keeps the logged kind only when it is a string; older state with no kind reads claude.
The adapter is now chosen at one selection point from the kind; the hook threads that adapter through its handlers. No dependency, crate edge, config key, env var, channel method, MCP tool or listener was added; nothing retired.
@task_file n=1 path=crates/viola-agent/src/lib.rs
what: the agent contract crate — gains the closed agent kind type (one word claude) with its word check and its reading of a recorded kind, absent read as claude
@task_file n=2 path=crates/viola-core/src/lib.rs
what: the core crate's event kind catalog — the launch event's data keys now model, effort and agent, so the events reader counts no unknown field
@task_file n=3 path=crates/viola-state/src/board.rs
what: the board model that viola list reads from the snapshot — carries the launch member's new kind field, shows no kind
@task_file n=4 path=crates/viola-state/src/replay.rs
what: the snapshot replay over the event log — the last launch line's agent, when a string, becomes the held launch's kind
@task_file n=5 path=crates/viola-state/src/snapshot.rs
what: the instance snapshot format — the launch member gains an optional agent field, the envelope version unchanged
@task_file n=6 path=crates/viola-state/tests/state_replay.rs
what: the replay tests — a cut-short snapshot replayed with the logged kind, an older launch line replayed with no kind
@task_file n=7 path=src/agent.rs
what: the binary's adapter selection point — picks the adapter from the agent kind, and the shared value parser of the three --agent flags with its fixed refusal text
@task_file n=8 path=src/cmd/adopt.rs
what: viola adopt's start — records the kind claude
@task_file n=9 path=src/cmd/hook.rs
what: the hidden viola hook verb — takes --agent and threads the kind's adapter through its event and dialog handling
@task_file n=10 path=src/cmd/open.rs
what: viola open and its closed argument allowlist for the child argv — passes --agent and its word only when given
@task_file n=11 path=src/cmd/revive.rs
what: viola revive's start — records the kind claude
@task_file n=12 path=src/cmd/run.rs
what: viola run's checked launch flags and the start that writes the recorded launch pair, now with the kind, before the first snapshot and the launch line
@task_file n=13 path=src/cmd/run/test_cases.rs
what: unit cases of viola run's start — construction for the new kind member
@task_file n=14 path=src/cmd/run/test_cases_start.rs
what: unit cases of the start's recorded launch — expect the kind claude in the record
@task_file n=15 path=src/run/launch.rs
what: the launch record the wrapper holds and appends as the launch event line — gains the kind
@task_file n=16 path=src/run/mod.rs
what: the wrapper's run loop — carries the launch record with its kind
@task_file n=17 path=src/run/switch.rs
what: the wrapper's switch of the launch pair, which rewrites the snapshot and appends a launch line — now carries the recorded kind, an unrecognised word carried as recorded
@task_file n=18 path=tests/chaos_snapshot_replay.rs
what: the chaos test of snapshot replay — expects the kind in the replayed launch
@task_file n=19 path=tests/cli_agent_kind.rs
what: new integration tests — run and open refuse a word outside the set before any home exists; run with and without --agent claude records claude; adopt records claude
@task_file n=20 path=tests/cli_instance_state.rs
what: instance state tests — the pinned launch event data now holds the agent key
@task_file n=21 path=tests/cli_revive.rs
what: revive tests — expect the kind in the revived start's launch record
@task_file n=22 path=tests/contract_agent_seam.rs
what: the adapter seam census test — its module doc mended, its list of Claude namers unchanged at eleven
@task_file n=23 path=tests/hook_agent_kind.rs
what: new hook tests — a word outside the set exits silently and reads nothing; --agent claude answers as with none
@task_file n=24 path=tests/path1_run_start.rs
what: the run start path tests — expect the kind claude in the snapshot and the launch line
@task_item n=1 part=touches
decision/open-closed-argument-allowlist: viola open's closed argument allowlist widens by --agent and its closed word, placed after the effort flag and before the origin flag, passed only when given (an operator-approved boundary widening).
@task_item n=2 part=touches
decision/launch-flags-checked: viola run's flags checked before anything is read now include --agent, refused by a value parser with exit 2 before any home read, log, pin, spawn or frame.
@task_item n=3 part=touches
decision/launch-flags-refused-after-dashes and decision/run-lineage-flags-checked and decision/run-window-flags-checked: run's checked flag set gains a sibling; a picker should check whether the --agent flag's place among the checked flags needs naming beside them.
@task_item n=4 part=touches
decision/launch-pair-kept-to-snapshot-and-event-log: the kind is now kept beside the pair in the same two places only — the snapshot's launch member and the launch event line; no reader shows it.
@task_item n=5 part=touches
decision/launch-pair-authenticates-nothing: the precedent for a new row that the recorded kind authenticates nothing.
@task_item n=6 part=touches
decision/board-launch-pair-re-parsed: the board model's launch member gains the kind field; the board and list --json show no kind.
@task_item n=7 part=touches
decision/replayed-snapshot-fallbacks and decision/replayed-snapshot-inert: the replay now takes the last launch line's agent when it is a string and leaves it none otherwise; an absent kind reads claude.
@task_item n=8 part=touches
decision/hook-unknown-event-silent-exit, decision/hook-silent-exit-zero and decision/hook-silent-and-exit-zero: a hook --agent word outside the set is a parse failure that exits 0 with empty streams and no role-file or events line.
@task_item n=9 part=touches
decision/hooks-fail-open and decision/hook-fails-open: the hook's refused agent word fails open the same way; the plugin's hook commands pass no --agent, so the default claude holds.
@task_item n=10 part=touches
decision/hook-instance-check-first and decision/hook-strict-check-first: the --agent parse runs as part of argument parsing, before the instance and strict-modes checks.
@task_item n=11 part=touches
decision/cli-input-checked-before-frame, decision/cli-input-trust-boundary and decision/frame-connect-check-order: a new CLI input checked at the boundary by a closed value parser.
@task_item n=12 part=touches
decision/closed-types-for-protocol-fields and decision/channel-closed-types: the agent kind is a closed enum in the contract crate; a recorded word is re-parsed through it on read.
@task_item n=13 part=touches
decision/effort-word-check-in-agent-crate, decision/agent-contract-shared-validators and decision/shared-validators-in-core: the agent word check lives in the agent contract crate, not the core crate, beside the dialog and typed-text validators.
@task_item n=14 part=touches
decision/fixed-error-display-messages and decision/refusals-hold-no-paths-pids-ids: the value parser's refusal is the fixed text an agent is one of claude.
@task_item n=15 part=touches
decision/switch-method-behind-ipc-controls, contract/wrapper-channel-methods/switch and contract/channel-frames/switch-params: the switch now carries the recorded kind onto its launch line and rewritten snapshot; its params and its reply of model and effort are unchanged.
@task_item n=16 part=touches
decision/snapshot-written-only-by-wrapper: the wrapper's start and switch write the new kind field; the writer rule holds unchanged.
@task_item n=17 part=touches
decision/parser-fuzz-scope and decision/events-reader-bounded-lines: the snapshot and launch line formats each gain one optional key; the events reader counts no unknown field for it.
@task_item n=18 part=touches
decision/controls-not-switchable and decision/no-control-switch-off: --agent is a new flag; it selects an adapter and switches off no control.
@task_item n=19 part=touches
decision/data-classes: the recorded kind is a closed word, no content and no personal data.
@task_fact n=1 slug=input-validation
fact: viola run, viola open and viola hook take --agent from a closed set holding the one word claude, checked by one shared value parser before any home read, log, pin, spawn or frame; run and hook default to claude; run and open refuse any other word with exit 2.
@task_fact n=2 slug=input-validation
fact: a viola hook --agent word outside the set is an unparsed call — exit 0, empty streams, no role-file line, no events line; the plugin's hook commands pass no --agent.
@task_fact n=3 slug=authentication-authorization
fact: the recorded agent kind authenticates nothing — a self-recorded word in the snapshot and the event log, re-parsed through the closed kind on read, granting no access and gating no frame.
@task_fact n=4 slug=data-protection
fact: the agent kind is kept to the snapshot's launch member and the launch event line only; no reader shows it — viola list, list --json, the MCP list item and the switch reply carry no kind.
@task_fact n=5 slug=input-validation
fact: a recorded kind reads as claude when absent; the replay keeps a logged kind only when it is a string; a switch carries an unrecognised recorded word as recorded, which selects no adapter.
@task_item n=1 part=untouched
The MCP server, its tools, inputs, stdin cap and isError results: no tool, field or refusal changed; the MCP list item shows no kind.
@task_item n=2 part=untouched
Secret management: the credential strip, the hermetic child environment and the canary scans — no env var read or kept was added.
@task_item n=3 part=untouched
Dependency security: no crate, feature, pin, advisory ignore or licence moved; no new crate edge.
@task_item n=4 part=untouched
The socket directory, peer euid and server verification checks and their refusal contracts: no channel method or listener was added.
@task_item n=5 part=untouched
Paste, typed-text and dialog-answer validation, their character sets and refusal words: unchanged.
@task_item n=6 part=untouched
viola verify, its probes, stamps and fixture hygiene: unchanged.
@task_item n=7 part=untouched
CI workflows, the release build and test-seam rules: no workflow, gate or seam changed.
@task_item n=8 part=untouched
config.json keys and the dialog hold: no configuration key was added.
