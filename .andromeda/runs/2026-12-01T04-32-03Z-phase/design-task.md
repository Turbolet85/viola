@task_prose part=chunk
Adds `--agent claude|generic|agy` to the run, open and hook verbs, `claude` the default, so a call naming no agent behaves exactly as before the version.
Refuses an unknown agent word before anything starts: before any home read, log, pin, spawn or frame.
Records each started instance's agent kind in its snapshot and in its events log; an older snapshot or log with no kind replays as `claude` with nothing else changed.
Only the `claude` adapter exists here; what `generic` and `agy` do in this entry is decided at P3. Every existing `claude` test stays green with no expectation edited.
@task_file n=1 path=src/cmd/mod.rs mark=edits
what: the CLI's clap definitions and verb dispatch, the flat CLI verbs and their help groups — edits: the run, open and hook verb definitions and their dispatch
@task_file n=2 path=src/cmd/run.rs mark=edits
what: the run verb, the wrapper start of a wrapped agent instance and its start refusals — edits: the agent selection and its refusal of an unknown word
@task_file n=3 path=src/cmd/open.rs mark=edits
what: the open verb, which opens a terminal and spawns a viola run in it by a closed argv — edits: the closed argv to the spawned run
@task_file n=4 path=src/cmd/hook.rs mark=edits
what: the hook verb, the agent's hook entry with its own exit code and stderr rules — edits: the agent selection on the hook call
@task_file n=5 path=src/run/mod.rs mark=edits
what: the wrapper's start of an instance — edits: where the agent kind enters the snapshot and the events log
@task_file n=6 path=src/run/snapshot.rs mark=edits
what: the wrapper's writing of the instance snapshot — edits: the agent kind in the snapshot it writes
@task_file n=7 path=crates/viola-state/src/snapshot.rs mark=edits
what: the instance snapshot's shape in the state crate — edits: the snapshot shape, carrying the agent kind
@task_file n=8 path=crates/viola-state/src/replay.rs mark=edits
what: the snapshot-or-replay read of an instance's state from its events log — edits: read_snapshot_or_replay, an absent kind read as claude
@task_file n=9 path=crates/viola-state/src/events.rs mark=edits
what: the instance events log and its lines — edits: the events-log line that carries the agent kind
@task_file n=10 path=crates/viola-state/src/board.rs mark=edits
what: the board read model that the list board, the MCP list item and the fleet console read
@task_file n=11 path=crates/viola-agent/src/lib.rs mark=edits
what: the agent contract crate, one candidate home of the agent kind's type (OF-3 standing: kept a path change either way)
@task_file n=12 path=crates/viola-core/src/lib.rs mark=edits
what: the core crate, the other candidate home of the agent kind's type
@task_item n=1 part=needs
The `--agent` flag on the run, open and hook verbs: a closed set of words claude, generic and agy, `claude` the default; the verbs stay flat and their names unchanged.
@task_item n=2 part=needs
An unknown agent word is a usage refusal: exit 2, its line on stderr in the fixed refusal form, ASCII only, naming no path or pid and no internals, before any home read, log, pin, spawn or frame; where it falls among the existing exit-2 usage refusals and the run start refusals' order is P3's to read.
@task_item n=3 part=needs
Under the hook verb the refusal obeys that verb's own exit code and stderr contract, and the hook verb's colour decision; under run it obeys run's start-refusal and colour-decision rules.
@task_item n=4 part=needs
What `--agent generic` and `--agent agy` do in this entry, a closed refusal word until their entries land or the closed set grown entry by entry, is decided at P3 and must be named against every row it reaches: the CLI verbs, the refusal words, the run launch and started line, the snapshot's shape.
@task_item n=5 part=needs
The open verb's closed argv to the run it spawns carries the agent word, so the spawned run starts the same kind; an open naming no agent spawns exactly as before.
@task_item n=6 part=needs
The instance snapshot carries the agent kind; an older snapshot with no kind replays as claude with nothing else changed.
@task_item n=7 part=needs
The events log carries the agent kind on a line of the started instance; an older log with no kind replays as claude, and the log detail codes and existing lines stay as they are.
@task_item n=8 part=needs
The readers of the snapshot and log keep their output unchanged for a claude instance: the list board and its six fixed columns, list --json as one stdout document, the MCP list item, revive, up and the fleet console board; whether any of them shows the kind is P3's reading against the plan.
@task_item n=9 part=needs
viola run stays silent while wrapped and its child-started line and automatic-verify line are unchanged for a claude start with or without `--agent claude`.
@task_item n=10 part=needs
The `--help` output and its verb groups show the new flag on run, open and hook and nothing else changes in them.
@task_item n=11 part=needs
The agent kind's type lives in the agent contract crate or the core crate, OF-3 standing: either placement kept a path change, the second-agent sibling-crate decision unamended.
@task_item n=12 part=needs
Every existing claude test stays green with no expectation edited; the new tests prove the default, the unknown-word refusal before any side effect, the open argv carrying the word, and the kind written and the absent kind replayed as claude.
@task_item n=13 part=needs
No live start of a real agent, no live arm of a live script, no window and no mutation run: every check of this chunk runs without them.
@task_item n=14 part=needs
The carries stand unsettled: v3-01 is not claimed; the hook-order red on its one case is recorded beside its carry and never re-run for green; the stale module doc of the agent-seam contract test is mended only if a step touches that test.
@task_standing n=1
convention: every new human-facing line, refusal or help text is ASCII only, with no decorative glyph, emoji or check-mark prefix
home: surface-cli · surface
@task_standing n=2
convention: data on stdout and messages on stderr; a new refusal names no internals, path or pid and carries no stack trace
home: anti-patterns-never-do-these
@task_item n=1 part=not_needed
The send readback rows, the readback box and the send mirror: the chunk does not touch sending or its confirmation.
@task_item n=2 part=not_needed
The verify verb's output and refusals: the chunk changes no CLI verification.
@task_item n=3 part=not_needed
The focus verb, its exit-1 codes and the placement words: the chunk places and focuses no window.
@task_item n=4 part=not_needed
The link and unlink outputs and their --json documents: no instance links change.
@task_item n=5 part=not_needed
The wait and last outputs, the answer and pause and release verb outputs: none of those verbs takes the agent flag here.
@task_item n=6 part=not_needed
Wrapper fault --json detail, wrapper socket and peer reply screening rows: the wrapper's protocol is not changed.
@task_item n=7 part=not_needed
The adopt refusals and the plugin install verb output: neither verb is touched.
@task_item n=8 part=not_needed
The fleet console's keys and its actions: no console action or key changes; a per-kind board is its own entry.
@task_item n=9 part=not_needed
The web page surface and the rendered page absences: viola renders no page.
@task_item n=10 part=not_needed
The self-validation protocol's squint, swap and signature tests: the chunk adds no new visual design.
