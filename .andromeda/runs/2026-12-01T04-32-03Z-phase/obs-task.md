@task_prose part=chunk
Adds `--agent claude|generic|agy` to `viola run`, `viola open` and `viola hook`, `claude` the default, so a start, open or hook call naming no agent behaves exactly as before the version.
Refuses an unknown agent word before any home read, log, pin, spawn or frame.
Records each started instance's agent kind in its snapshot and in its events log; an older snapshot or events log without a kind replays as `claude` with nothing else changed.
Only the `claude` adapter exists here; what `generic` and `agy` do in this entry (a closed refusal or a set grown entry by entry) is P3's decision.
Re-asserts every existing `claude` test green with no expectation edited, and keeps the output of list --json, the MCP list item, revive, up and the console board unchanged for a `claude` instance.
@task_file n=1 path=src/cmd/mod.rs mark=edits
what: the CLI verb definitions and dispatch, the role classification from argv — edits: the clap definitions and dispatch of run, open and hook
@task_file n=2 path=src/cmd/run.rs mark=edits
what: the viola run verb, the wrapper start entry — edits: the --agent flag and its refusal
@task_file n=3 path=src/cmd/open.rs mark=edits
what: the viola open verb and its closed argv to the viola run it spawns in its terminal — edits: the --agent flag and the spawned run's argv
@task_file n=4 path=src/cmd/hook.rs mark=edits
what: the viola hook verb, the hook role that fails open with exit 0 — edits: the --agent flag
@task_file n=5 path=src/run/mod.rs mark=edits
what: the wrapper's start, where the start's snapshot is written and its start events land in the events log — edits: where the kind enters the snapshot and the events log
@task_file n=6 path=crates/viola-state/src/snapshot.rs mark=edits
what: the state crate's snapshot shape — edits: the snapshot's kind field
@task_file n=7 path=crates/viola-state/src/replay.rs mark=edits
what: the snapshot rebuilt by replay, read_snapshot_or_replay — edits: an older snapshot or log without a kind read as claude
@task_file n=8 path=crates/viola-state/src/events.rs mark=edits
what: the events log, the product audit stream and its event line — edits: the events-log line that carries the kind
@task_file n=9 path=crates/viola-state/src/board.rs mark=edits
what: the board read model over the snapshots and events log
@task_file n=10 path=crates/viola-agent/src/lib.rs mark=edits
what: the agent contract crate, which emits no telemetry — edits: the kind's type (or viola-core, P3's choice)
@task_item n=1 part=needs
The run, open and hook verbs take an `--agent` flag over the closed set claude, generic, agy with claude the default; a call naming no agent keeps every output, exit code, log line and event it had before.
@task_item n=2 part=needs
An unknown agent word is refused before any home read, diagnostics init, process log, pin, spawn or frame: the refusal opens no role file and writes no diagnostics line, and reaches stderr as a fixed, pathless message from a typed error, never a serde or clap chain carrying user input.
@task_item n=3 part=needs
The role is still classified from argv before clap; the new flag on hook must not change how the hook role, its instance check or its log init order is decided.
@task_item n=4 part=needs
On the hook verb the flag stays inside the hook's own rules: exit 0 always, nothing on stderr, stdout carries the decision body only, silent without a trusted instance, one config read and one log open per hook.
@task_item n=5 part=needs
viola open's closed argv to the spawned viola run carries the chosen agent, and open's CLI process-log lines stay as they were for a claude open.
@task_item n=6 part=needs
The snapshot gains the instance's agent kind as a closed word; an older snapshot without one reads as claude through replay with no state-recovered, parse-rejected or snapshot-unsupported outcome added for its absence, and the replayed snapshot's live fields and unreachability stay as they are.
@task_item n=7 part=needs
The events log carries the kind on a start's product line in the event line's shape; an older events log without the kind replays as claude, the start events keep their order and window line, and each line is still one append write that the reader never heals.
@task_item n=8 part=needs
Product readers read the snapshot only through replay; list --json, the MCP list item, revive, up and the console board keep their output unchanged for a claude instance, whether any of them shows the kind being P3's reading.
@task_item n=9 part=needs
The kind is never written into process diagnostics lines as an event payload copy; any kind field P3 lands on a diagnostics line or span is additive to the line schema, a closed enum value under the default-deny field allow-list, and leaves frozen field names and the claude-child subject untouched.
@task_item n=10 part=needs
The kind is a value of argv only: never read from an environment variable or config key, and the level filter and verbosity stay unaffected by it.
@task_item n=11 part=needs
The kind's type lives in viola-agent or viola-core, each of which emits no telemetry; the state and agent crates stay synchronous and build without Tokio, and the obs dependencies stay Tokio-free and C-free.
@task_item n=12 part=needs
Every existing claude test stays green with no expectation edited, and the run start's process-start, process-exit and claude-child lines, start span attributes and exit-1 detail codes read exactly as before for a claude start.
@task_item n=13 part=needs
New tests prove the flag, the refusal and the old-snapshot replay against the fake agent and synthetic state only; no live start of a real claude, agy, pi or hermes, no live arm of any r-script, no window, no mutation run.
@task_item n=14 part=needs
The hook-order red on hook_stop_failure_names_the_cause_of_each_cli_error_word is a standing carry: a red on that one case alone is recorded beside it, never re-run for green; the other three carries (v3-01 unclaimed, OF-1 and OF-3 owed, OF-2's provisional placement) stay standing.
@task_standing n=1
convention: each new integration test's home lives under the one integration-test root the secret scan reads, kept until the gate steps run
home: 9-ci-integration · ci-integration
@task_standing n=2
convention: each diagnostics line a new test's process emits is schema-checked, and the zero-panics gate holds over its home
home: ci-integration
@task_standing n=3
convention: a new test waits on a log or event line by reading it, never by sleeping, and asserts by exit code
home: 10-slo-invariants-telemetry-budgets
@task_standing n=4
convention: any new log line is emitted through the obs_event macro with a closed event word, no raw tracing macro or print macro, no bare instrument attribute
home: 11-obs-anti-patterns-never-do-these
@task_standing n=5
convention: each new fixture or recorded state input is synthetic and scrub-clean, never a telemetry source
home: 1-obs-scope-summary
@task_standing n=6
convention: each new error type has a fixed Display text that interpolates nothing
home: 7-error-capture-reporting
@task_item n=1 part=not_needed
The channel's JSON-RPC protocol, its params, response codes and connection correlation: the chunk changes no frame or method.
@task_item n=2 part=not_needed
The send, wait, last, answer and dialog paths and their log lines, span chains and refusal details: the kind changes none of them.
@task_item n=3 part=not_needed
The wheel, pause and release methods and their log events.
@task_item n=4 part=not_needed
Link and unlink, their events-log lines and their link-name rules.
@task_item n=5 part=not_needed
viola verify, plugin install, the capability ledger and the stamps writer.
@task_item n=6 part=not_needed
The MCP server's stdin framing, MAX_FRAME limits and its wait, last, send and answer tool refusals.
@task_item n=7 part=not_needed
CI artifact upload, secret-scan hit reports, retention and fuzz or mutation artifact rules.
@task_item n=8 part=not_needed
Future error reporter, OTel export, network egress and telemetry receiver absences and their conditions.
@task_item n=9 part=not_needed
Heartbeat file ticks, liveness staleness and degraded status.
@task_item n=10 part=not_needed
The PTY seam's paste, spawn and kill-fallback events and vt100 feed containment.
@task_item n=11 part=not_needed
Launch profiles, diagnostics schema per adapter, generic worker boot, agy profile and hook shim: their own entries.
