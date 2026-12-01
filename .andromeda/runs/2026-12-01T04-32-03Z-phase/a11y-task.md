@task_prose part=chunk
Adds `--agent claude|generic|agy` to `viola run`, `viola open` and `viola hook`, `claude` the default, so a call naming no agent behaves exactly as before.
Refuses an unknown agent word before any home read, log, pin, spawn or frame; what `generic` and `agy` do here (a closed refusal word or a grown closed set) is decided at P3.
Records each started instance's agent kind in its snapshot and its events log; an older snapshot or log with no kind replays as `claude`, nothing else changed.
Only the `claude` adapter exists; every existing `claude` test stays green with no expectation edited, and readers of the snapshot and log keep their output unchanged for a `claude` instance.
@task_file n=1 path=src/cmd/run.rs mark=edits
what: the `viola run` verb's argument definition and dispatch — edits: its clap definition, the `--agent` flag
@task_file n=2 path=src/cmd/open.rs mark=edits
what: the `viola open` verb's argument definition and dispatch, and the closed argv of the `viola run` it spawns in its terminal — edits: its clap definition, the `--agent` flag, the spawned argv
@task_file n=3 path=src/cmd/hook.rs mark=edits
what: the `viola hook` verb's argument definition and dispatch for hook event and dialog calls — edits: its clap definition, the `--agent` flag
@task_file n=4 path=src/run mark=edits
what: the wrapper's start — edits: where the agent kind enters the snapshot and the events log
@task_file n=5 path=crates/viola-state/src/snapshot.rs mark=edits
what: the instance snapshot's shape — edits: the snapshot shape, the agent kind field
@task_file n=6 path=crates/viola-state/src/replay.rs mark=edits
what: the snapshot replay from the events log — edits: read_snapshot_or_replay, an older state without a kind read as `claude`
@task_file n=7 path=crates/viola-state/src/events.rs mark=edits
what: the events log and its lines — edits: the events-log line that carries the agent kind
@task_file n=8 path=crates/viola-state/src/board.rs mark=edits
what: the board read model over snapshots — edits: the board read model
@task_file n=9 path=crates/viola-agent/src/lib.rs mark=edits
what: the agent contract crate behind the adapter seam — edits: the agent kind's type, if it lives here
@task_file n=10 path=crates/viola-core/src/lib.rs mark=edits
what: the shared core crate — edits: the agent kind's type, if it lives here
@task_file n=11 path=tests/contract_agent_seam.rs mark=edits
what: the agent seam contract test — edits: its stale module doc, only if a step touches the file
@task_item n=1 part=needs
The new `--agent` flag on run, open and hook: a closed set of agent words parsed by clap, `claude` the default, so a call with no flag keeps every existing output, exit code and refusal as before.
@task_item n=2 part=needs
An unknown agent word is a usage refusal with exit 2, printed before any home read, strict-modes check, socket-directory check, log, pin, spawn or frame: the existing exit-2 usage contract binds its exit code and form.
@task_item n=3 part=needs
The ordering rules for start refusals: the strict-modes refusal before any write and the socket-directory refusal before any frame still hold with the new agent check placed ahead of them, and a bad agent word never reaches the home.
@task_item n=4 part=needs
If P3 makes `generic` and `agy` a closed refusal until their entries land, that refusal follows the CLI refusal output: an unable line with a kebab-case code word beside a plain word, a single hint line per code, no colour on the refusal word, no hint naming a release, and under `--json` one clean failure document with no hint.
@task_item n=5 part=needs
Any new fixed CLI string the flag adds (refusal word, hint, help text for `--agent`) is copy from design and pinned by a literal test, never by a pattern.
@task_item n=6 part=needs
`viola --help` and each verb's help: the usage line, the served verbs only and the group labels stay as pinned; the new flag appears in run, open and hook help without disturbing them.
@task_item n=7 part=needs
Printed names are the parsed arguments: any agent word echoed back in a refusal or a line is the parsed value, with C0 and C1 control bytes escaped and no SGR off a terminal.
@task_item n=8 part=needs
`viola open`'s spawned `viola run` carries the agent word in its closed argv; the wrapped TUI it starts keeps the passthrough boundary: zero viola bytes on the terminal, run diagnostics never reaching the terminal, human keystrokes never blocked.
@task_item n=9 part=needs
The agent kind recorded in the snapshot and in an events-log line is a new value; an older snapshot or log with no kind replays as `claude` with nothing else changed, and fails nothing.
@task_item n=10 part=needs
For a `claude` instance the readers of the snapshot and log keep their output unchanged: `viola list` board and `--json`, the MCP list item, `revive`, `up` and the console board, held by the existing tests with no expectation edited.
@task_item n=11 part=needs
`viola hook` with an agent word keeps the hook event and dialog call behaviour and its refusals for `claude`; the hook-order red on the one carried case is recorded beside its carry, never re-run for green.
@task_item n=12 part=needs
No live start of a real agent, no live script arm, no window and no mutation run: every proof is an offline test in the existing suites, and no live reading gates.
@task_standing n=1
convention: each new test is an assertion inside the existing test suites run by nextest, an a11y failure being a nextest failure, with no separate a11y driver or suite
home: bootstrap-phases-derive-for-route-setup-project · 9-ci-integration
@task_standing n=2
convention: each new fixed CLI string is pinned by its literal in a test
home: 8-cognitive-accessibility · cognitive-accessibility
@task_standing n=3
convention: each new test runs in CI with no skip, no retry and zero flakiness
home: 1-a11y-scope-summary · 10-slo-invariants-a11y-budgets
@task_item n=1 part=not_needed
Keyboard navigation of the fleet console (key labels, the editing line, the key trap): the chunk adds no console key and no interactive input.
@task_item n=2 part=not_needed
`viola link` and `viola unlink` result lines and their exits 20 and 21: the chunk does not touch linking.
@task_item n=3 part=not_needed
`viola plugin install` output and exits: the chunk does not touch the plugin.
@task_item n=4 part=not_needed
`viola verify` step lines and the interrupted verify pair: the chunk does not change verify.
@task_item n=5 part=not_needed
`viola wait` waiting and timed_out lines, the MCP wait tool's timeout and the window, reap and dialog hold bounds: the chunk adds no wait and no time bound.
@task_item n=6 part=not_needed
`viola send` refusals (input-not-ready, no-prompt-submitted) and the send-refused-while-typing rule: the chunk does not change sending.
@task_item n=7 part=not_needed
`viola switch` result line: the chunk does not change switching.
@task_item n=8 part=not_needed
The manual Orca and keyboard passes and their test setups: they gate nothing and the chunk runs no live terminal.
@task_item n=9 part=not_needed
Absences of a web or graphical frontend, a touch surface, internationalization and a user time limit: nothing in the chunk reaches them.
