@task_prose part=session
Added an agent selection flag --agent to viola run, viola open and the hidden viola hook; its closed set holds the one word claude, which is also the default.
A word outside the set is refused: run and open exit 2 with clap usage text before any home read, log, pin, spawn or frame; the hook exits 0 silently with no role-file line and no events line.
Every start (run, revive, adopt) now records the agent kind claude in the instance snapshot's launch member (optional agent field, envelope v stays 1) and in the launch event line's data, which goes from model and effort to model, effort and agent. Older state with no kind reads as claude.
The replay recovers the kind from the last launch line. A switch carries the recorded kind onto its launch line and snapshot, and its reply is unchanged. open passes --agent to its spawned argv only when the flag was given.
The adapter is now chosen at one selection point by kind. The hook threads that adapter through its dialog handling. The generated plugin hooks are unchanged and pass no --agent.
Measured: twelve existing test expectations were edited rather than the eleven the plan counted. Two new integration binaries and new unit and replay cases were added. Nothing was retired, and no dependency, CI step or harness verb changed.
@task_file n=1 path=crates/viola-agent/src/lib.rs
what: edited — the agent adapter contract crate; now holds the closed agent kind (claude), its wire word and the reading of a recorded kind where absent means claude
@task_file n=2 path=crates/viola-core/src/lib.rs
what: edited — the event kind catalog; the launch event's data keys now model, effort and agent
@task_file n=3 path=crates/viola-state/src/board.rs
what: edited — the list board read over instance snapshots; a launch literal gains the agent field
@task_file n=4 path=crates/viola-state/src/replay.rs
what: edited — snapshot replay from the event log; the last launch line's agent becomes the replayed launch's kind
@task_file n=5 path=crates/viola-state/src/snapshot.rs
what: edited — the instance snapshot shape; the launch member gains an optional agent field
@task_file n=6 path=crates/viola-state/tests/state_replay.rs
what: edited — the state replay tests; two cases added: a cut-short snapshot replayed with the logged agent, an older launch line replayed with no agent
@task_file n=7 path=src/agent.rs
what: edited — the product's adapter selection point; picks the adapter by agent kind and holds the shared value parser of the --agent flags
@task_file n=8 path=src/cmd/adopt.rs
what: edited — the viola adopt verb's start; records the kind claude
@task_file n=9 path=src/cmd/hook.rs
what: edited — the viola hook exec-form entry point; takes --agent and passes the kind's adapter through its hook and dialog handling
@task_file n=10 path=src/cmd/open.rs
what: edited — the viola open verb and its closed spawned argv; passes --agent only when given
@task_file n=11 path=src/cmd/revive.rs
what: edited — the viola revive start; records the kind claude
@task_file n=12 path=src/cmd/run.rs
what: edited — the viola run start; takes --agent and records the kind in the snapshot and the launch line before the first snapshot
@task_file n=13 path=src/cmd/run/test_cases.rs
what: edited — viola run start unit cases; launch literals gain the kind
@task_file n=14 path=src/cmd/run/test_cases_start.rs
what: edited — viola run start unit cases; assert the recorded kind claude
@task_file n=15 path=src/run/launch.rs
what: edited — the launch pair kept to the snapshot and event log; now carries the kind
@task_file n=16 path=src/run/mod.rs
what: edited — the wrapper run loop; launch spec literals gain the kind
@task_file n=17 path=src/run/switch.rs
what: edited — the model and effort switch; carries the recorded kind onto the new launch line and snapshot
@task_file n=18 path=tests/chaos_snapshot_replay.rs
what: edited — the chaos test of a broken snapshot replayed from the log; expects the agent kind
@task_file n=19 path=tests/cli_instance_state.rs
what: edited — CLI instance-state integration tests; the pinned launch data gains agent claude
@task_file n=20 path=tests/cli_revive.rs
what: edited — viola revive integration tests; expect the recorded kind
@task_file n=21 path=tests/contract_agent_seam.rs
what: edited — the agent adapter seam census test; module doc mended, its namer list unchanged
@task_file n=22 path=tests/path1_run_start.rs
what: edited — the viola run start critical-path E2E; expects agent claude on the launch data and snapshot
@task_file n=23 path=tests/cli_agent_kind.rs
what: added — CLI integration binary for the agent kind: run and open refuse words outside the set before any home; run with and without --agent records claude; adopt records claude
@task_file n=24 path=tests/hook_agent_kind.rs
what: added — hook integration binary for the agent kind: an unknown word exits silently and reads nothing; --agent claude answers as with none
@task_item n=1 part=touches
Rows on the snapshot replay field set (snapshot replay recovers a fixed field set, broken snapshot replayed from the log): the replay now also recovers the launch kind from the last launch line.
@task_item n=2 part=touches
Event data key rows and the event line keys: the launch event's data keys go from two (model, effort) to three (model, effort, agent), all known to the catalog, so the tolerant reader counts no unknown field.
@task_item n=3 part=touches
Instance snapshot contract rows (run fields, pinned path, pids, endpoint, started_at): the snapshot's launch member gains an optional agent field and the envelope version stays 1.
@task_item n=4 part=touches
Hooks fail open, silently: viola hook with an unparseable --agent exits 0 with empty streams, no role-file line and no events line.
@task_item n=5 part=touches
viola hook exec-form contract rows (exit code, stdout, stderr): the hook gains a hidden --agent flag that defaults to claude; the generated plugin hook commands and run-start plugin hooks are unchanged and pass none.
@task_item n=6 part=touches
viola run checks before the child, and negative tests on the CLI vector: a new flag whose bad value is refused with exit 2 before any home read, log, pin, spawn or frame.
@task_item n=7 part=touches
Run start events order and the run start critical path: the launch line written at start now carries agent claude.
@task_item n=8 part=touches
Fake agent serves the claude boundary, and the adapter seam: the adapter is now chosen by kind at one selection point, with claude the only kind.
@task_item n=9 part=touches
Closed enums change only by decision: the agent kind is a new closed set (claude alone), widened by decision only.
@task_item n=10 part=touches
Root integration binaries prefixed by surface: two new binaries, one under the cli prefix and one under the hook prefix.
@task_item n=11 part=touches
On-disk product state produced by viola, never hand-written: planted launch literals in replay and state tests now carry the agent key.
@task_item n=12 part=touches
Real adopt and revive start rows: each start now records the kind claude, and a new integration case witnesses adopt.
@task_item n=13 part=touches
Bounded remove-the-guard witness: six controls (agent word, agent absent, replay agent, line agent, switch agent, open agent) each held.
@task_item n=14 part=touches
Chaos tests for self-healing state: the snapshot-replay chaos case now expects the logged agent kind.
@task_fact n=1 slug=1-test-scope-summary
fact: viola run and viola open refuse an --agent word outside the closed set (claude alone) with exit 2, before any home is read or created, any log, pin, spawn or frame. A subprocess test fires each refused word.
@task_fact n=2 slug=integration-test-strategy
fact: viola hook given an --agent word outside the set fails open: exit 0, empty streams, no role-file line, no events line. Given --agent claude, it answers exactly as with no flag.
@task_fact n=3 slug=test-scope-summary
fact: Every start (run with or without --agent claude, revive, adopt) records agent claude in the snapshot's launch member and the launch line's data. Older state with no kind reads as claude.
@task_fact n=4 slug=test-scope-summary
fact: Snapshot replay takes the launch kind from the last launch line when it is a string. An absent or non-string kind leaves it none.
@task_fact n=5 slug=e2e-test-strategy
fact: A switch carries the recorded kind onto its launch line and rewritten snapshot. An absent kind is written claude and an unrecognised word is carried as recorded. The switch reply keeps only model and effort.
@task_fact n=6 slug=e2e-test-strategy
fact: viola open puts --agent and its word into the spawned closed argv only when given. An open that names no agent spawns the argv it spawned before.
@task_item n=1 part=untouched
CI integration, supply-chain gates, cargo-deny bans, MSRV, toolchain pins: no dependency, workflow, CI step or tool version moved.
@task_item n=2 part=untouched
Quality gates, coverage floors, mutation and performance budgets: no threshold, floor or budget moved.
@task_item n=3 part=untouched
Test harness contract (boot, status, cleanup, run, gate, pre-push, agent-run documents and exit codes): no harness verb, status shape or reason changed.
@task_item n=4 part=untouched
MCP tools, tools/list, MCP results and list --json items: no reader shows the kind, and those outputs are unchanged.
@task_item n=5 part=untouched
Send, wait, last, release, answer and dialog decision bodies: their contracts are unchanged.
@task_item n=6 part=untouched
Process log format and log line fields: the kind rides only the untraced launch event line, and no log line was added.
@task_item n=7 part=untouched
Fake agent command line, receipts, recorded fixtures and fixture hygiene: no fixture or fake-agent option changed.
@task_item n=8 part=untouched
Socket directory, strict modes, server identity and peer checks, and exit-21 causes: no security control or refusal code was added or changed.
