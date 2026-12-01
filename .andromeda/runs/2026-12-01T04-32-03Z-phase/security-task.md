@task_prose part=chunk
Adds a closed `--agent claude|generic|agy` flag to `viola run`, `viola open` and `viola hook`, `claude` the default, so a start, open or hook call that names no agent behaves exactly as before.
Refuses an unknown agent word before anything starts: before any home read, log, pin, spawn or frame.
Records each started instance's agent kind in its snapshot and in its events log; an older snapshot or log with no kind replays as `claude` with nothing else changed.
Only the `claude` adapter exists here; what `--agent generic` and `--agent agy` do is settled at P3, and every existing `claude` test stays green with no expectation edited.
@task_file n=1 path=src/cmd/mod.rs mark=edits
what: the CLI's clap verb definitions and dispatch — edits: the `run`, `open` and `hook` argument definitions and their dispatch
@task_file n=2 path=src/cmd/run.rs mark=edits
what: the `viola run` verb, the wrapper start's CLI entry — edits: its argument handling for the agent word
@task_file n=3 path=src/cmd/open.rs mark=edits
what: the `viola open` verb and its closed argument allowlist, the argv of the `viola run` it spawns in its terminal — edits: that closed argv
@task_file n=4 path=src/cmd/hook.rs mark=edits
what: the `viola hook` verb, the Claude Code hook contract's entry — edits: its argument handling for the agent word
@task_file n=5 path=src/run/mod.rs mark=edits
what: the wrapper's start — edits: where the agent kind enters the snapshot and the events log
@task_file n=6 path=src/run/snapshot.rs mark=edits
what: the wrapper's snapshot writer, the instance's state record
@task_file n=7 path=viola-state mark=edits
what: the state crate — the snapshot shape and its replay, the events-log line that carries the kind, the board read model — edits: the snapshot shape, `read_snapshot_or_replay`, the events-log line, the board read model
@task_file n=8 path=viola-agent mark=edits
what: the agent contract crate, the candidate home of the agent kind's type (the other candidate the core crate)
@task_item n=1 part=needs
The new `--agent` value is CLI input crossing the CLI trust boundary: a closed set parsed into a closed type, checked before any home read, log, pin, spawn or frame, with no default that changes a no-agent call's behaviour.
@task_item n=2 part=needs
The unknown-agent refusal: a usage refusal on a fixed message with a fixed exit code that interpolates nothing and holds no path, pid, id or upstream text, and that leaves no trace (no log line, no file, no snapshot).
@task_item n=3 part=needs
Indirect, through `viola open`: its closed argument allowlist and the direct spawn of its terminal — the agent word may join the argv it hands to the `viola run` it spawns only as a closed, checked value, one argv element, no shell.
@task_item n=4 part=needs
Indirect, through `viola hook`: the hook stays silent, exits zero and fails open to the human; its instance and strict-modes checks still come before any read, and a refused or unknown agent word on a hook call writes no frame.
@task_item n=5 part=needs
The agent kind recorded in the snapshot: written only by the instance's wrapper, under the owner-only modes of the viola home, through the one shared replace helper; the kind a closed word, never a path or free text.
@task_item n=6 part=needs
The agent kind carried on an events-log line: a closed word only, kept to the snapshot and the event log, never user content, with event-log readers bounded and tolerant of torn lines and rotation keeping modes.
@task_item n=7 part=needs
Replay of an older snapshot or log with no kind: read only after the strict-modes check, through the versioned-tolerant parse of viola's own formats, falling back to `claude`; a replayed snapshot stays inert — it runs nothing and frames nothing.
@task_item n=8 part=needs
Readers of the snapshot and events log — `list --json`, the MCP list item, `revive`, `up`, the console board — keep their output unchanged for a `claude` instance; any reader that shows the kind shows it only when it re-parses to a closed word.
@task_item n=9 part=needs
The kind's type and its home in the agent contract crate or the core crate: shared validators live in one crate every surface calls; the sync crates stay tokio-free; the placement (OF-3) stays a path change either way.
@task_item n=10 part=needs
Whatever P3 decides for `generic` and `agy` — a closed refusal word until their entries land, or the flag's closed set grown entry by entry — the outcome is a closed code word or closed set value, and no flag, config or env value it adds switches off a control.
@task_item n=11 part=needs
The claude start unchanged: the claude child's launch line, its hermetic environment with inherited CLAUDE credentials stripped, its PATH and pinned binary re-hash stay exactly as they are when the kind is `claude`.
@task_item n=12 part=needs
The snapshot and events-log parsers that gain a kind field stay parser surfaces in fuzz scope, bounded by the shared frame cap and the default JSON depth limit.
@task_item n=13 part=needs
Every existing `claude` test stays green with no expectation edited; no live start of a real `claude`, `agy`, `pi` or `hermes`, no live arm of any rig script, no window, no mutation run.
@task_standing n=1
convention: each new test runs in its own viola home, never the user's, with test homes kept out of git
home: secret-management
@task_standing n=2
convention: CI and tests hold no secrets and never start the real claude CLI; the fake agent stands in for it
home: threat-model-summary
@task_standing n=3
convention: a test seam lives only under the fake-agent feature and is compiled out of release builds
home: security-anti-patterns
@task_standing n=4
convention: a new recorded or viola-format fixture is scrubbed, reviewed before commit and walked by the fixture hygiene check
home: security-anti-patterns-never-do-these
@task_item n=1 part=not_needed
The wrapper's channel methods for send, answer, wait, last, pause, release, switch, link and unlink and their params: the chunk adds no channel method and changes no frame of those.
@task_item n=2 part=not_needed
MCP tool inputs and MCP stdin handling (send, answer, wait, last, timeout_ms, oversize lines): the chunk adds no MCP tool or tool argument.
@task_item n=3 part=not_needed
Typed text and dialog free text: the paste character sets, control-character refusals, line-ending normalisation and bracketed paste — no send or answer path changes.
@task_item n=4 part=not_needed
`viola verify`: its probes, stamps writer, fixture refusal codes and probe residuals — the chunk neither runs nor changes verify.
@task_item n=5 part=not_needed
The live rigs and their arms (HB, KR, MB, MCP, SF, R3W, R4, R5, R7, live plugin-install rounds): the chunk arms no rig and starts nothing live.
@task_item n=6 part=not_needed
Plugin install and the marketplace tree: the chunk writes no plugin file and installs nothing.
@task_item n=7 part=not_needed
The Hyprland recorder, focus and window placement: the chunk adds no window step and moves no window.
@task_item n=8 part=not_needed
Release stage: dist attestations, release workflow caching and the self-update policy — nothing ships in this chunk.
@task_item n=9 part=not_needed
Messaging token and socket secrets and the secret-manager absence: the chunk touches no messaging surface.
@task_item n=10 part=not_needed
Console key reader, editing line and the console's typed-text hand-off to its verbs: the console's input paths are untouched; the board per kind is its own entry.
