@task_prose part=chunk
Adds `--agent claude|generic|agy` to `viola run`, `viola open` and `viola hook`, `claude` the default, so a call naming no agent behaves exactly as before.
Refuses an unknown agent word before anything starts: before any home read, log, pin, spawn or frame.
Records each started instance's agent kind in its snapshot and its events log; an older snapshot or log with no kind replays as `claude`, nothing else changed.
Only the `claude` adapter exists; what `--agent generic` and `--agent agy` do here is decided at P3.
Re-asserts every existing `claude` test green with no expectation edited, and keeps unchanged for a `claude` instance the output of list --json, the MCP list item, revive, up and the console board.
@task_file n=1 path=src/cmd/run.rs mark=edits
what: the viola run verb, its clap definition and its start — edits: the --agent flag
@task_file n=2 path=src/cmd/open.rs mark=edits
what: the viola open verb, its clap definition and the closed argv of the viola run it spawns in its terminal — edits: the --agent flag, the spawned argv
@task_file n=3 path=src/cmd/hook.rs mark=edits
what: the viola hook verb, its clap definition and dispatch — edits: the --agent flag
@task_file n=4 path=src/cmd/mod.rs mark=edits
what: the CLI verb definitions and dispatch — edits: dispatch of run, open and hook
@task_file n=5 path=src/run/mod.rs mark=edits
what: the wrapper's start — edits: where the agent kind enters the snapshot and the events log
@task_file n=6 path=src/run/snapshot.rs mark=edits
what: the wrapper's snapshot write at start — edits: the agent kind field
@task_file n=7 path=crates/viola-state/src/snapshot.rs mark=edits
what: the instance snapshot shape — edits: the agent kind field, read as claude when absent
@task_file n=8 path=crates/viola-state/src/replay.rs mark=edits
what: the snapshot replay from the events log — edits: read_snapshot_or_replay, a log without a kind replaying as claude
@task_file n=9 path=crates/viola-state/src/events.rs mark=edits
what: the events log lines — edits: the line that carries the agent kind
@task_file n=10 path=crates/viola-state/src/board.rs mark=edits
what: the board read model over snapshots
@task_file n=11 path=crates/viola-agent/src/lib.rs mark=edits
what: the agent contract crate — edits: the agent kind type, if it lives here rather than in viola-core
@task_item n=1 part=needs
The run, open and hook verbs' usage and help: a new `--agent` flag over a closed set, `claude` the default, parsed by clap derive.
@task_item n=2 part=needs
The refusal of an unknown agent word: a usage refusal fired before any home read, log, pin, spawn or frame, in the shared refusal line form with its exit code, its hint last on stderr, and its --json form one document.
@task_item n=3 part=needs
What `--agent generic` and `--agent agy` do while only the claude adapter exists: a closed refusal word or the flag's closed set grown entry by entry, each master row it reaches named (the CLI verbs, the refusal words, the launch line, the snapshot's shape).
@task_item n=4 part=needs
The open verb's spawned run: the closed argv it hands its terminal carries the agent word through unchanged.
@task_item n=5 part=needs
The instance snapshot and the events log gain the agent kind; an older snapshot or log without one replays as claude, nothing else changed.
@task_item n=6 part=needs
The viola run start output and its start refusals stay exactly as before for a call naming no agent or naming claude.
@task_item n=7 part=needs
The readers of the snapshot and log keep their output unchanged for a claude instance: viola list and its --json document, the MCP list tool item, viola revive and its --list, viola up, the console board; whether any shows the kind is read at P3 against the masters.
@task_item n=8 part=needs
The hook verb's handling stays as before for a call naming no agent; the hook-order red on the stop-failure cause case stands as a carry, recorded and never re-run for green.
@task_item n=9 part=needs
The agent kind's type lives in the agent contract crate or the core crate, kept a path change either way.
@task_item n=10 part=needs
Every existing claude test stays green with no expectation edited.
@task_standing n=1
convention: each new refusal cause carries a hint naming the next verb, last on stderr, never quoting text or naming paths
home: surface-cli
@task_standing n=2
convention: each new --json output, refusal included, is one typed document on stdout with its exit code
home: surface-cli
@task_item n=1 part=not_needed
The web surface: viola renders no page.
@task_item n=2 part=not_needed
The send verb's output, read back lines, readback mirror and send refusals: the chunk changes no send.
@task_item n=3 part=not_needed
The verify verb's output and refusals: no verify step changes.
@task_item n=4 part=not_needed
The link and unlink output, the plugin install output and the wheel verb output of pause and release.
@task_item n=5 part=not_needed
The switch, wait, last, answer and focus verb output and the MCP send, wait, last and answer tools.
@task_item n=6 part=not_needed
The console's key line, key handling below the frame floor and frame floor size: no console key or frame changes.
@task_item n=7 part=not_needed
The CLI token rendering of colours, radius, spacing and motion, and the styling module: no new styled output.
