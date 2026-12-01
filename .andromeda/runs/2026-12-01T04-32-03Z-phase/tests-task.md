@task_prose part=chunk
Adds an agent selector `--agent claude|generic|agy` to `viola run`, `viola open` and `viola hook`, `claude` the default, so a start, open or hook call naming no agent behaves exactly as before.
Refuses an unknown agent word before anything starts: before any home read, log, pin, spawn or frame.
Records each started instance's agent kind in its instance snapshot and in its events log; an older snapshot or log with no kind replays as `claude` with nothing else changed.
Only the `claude` adapter exists; what `generic` and `agy` do in this entry (a closed refusal word, or the closed set grown entry by entry) is decided at P3.
Re-asserts that every existing `claude` test stays green with no expectation edited, and that the snapshot and log readers keep their output unchanged for a `claude` instance.
@task_file n=1 path=src/cmd/ mark=edits
what: the CLI verbs' clap definitions and dispatch, and the closed argv `viola open` hands the `viola run` it spawns in its terminal — edits: the `run`, `open` and `hook` argument definitions and their dispatch, `open`'s spawned argv
@task_file n=2 path=src/run/ mark=edits
what: the wrapper's start, which writes the instance snapshot and the first records of the events log — edits: the place the agent kind enters the snapshot and the events log
@task_file n=3 path=tests/contract_agent_seam.rs mark=edits
what: the agent contract seam test binary — edits: its stale module doc, mended only if a step touches the file
@task_item n=1 part=needs
The CLI arguments of `viola run`, `viola open` and `viola hook` gain an `--agent` flag over a closed set (`claude`, `generic`, `agy`) with `claude` as the default; a call naming no agent keeps every existing exit code, output and event unchanged.
@task_item n=2 part=needs
An unknown agent word is a usage refusal placed before any home read, strict-modes check, log open, pin, child spawn or channel frame — the ordering rules of what `viola run` checks before the child and of checks before any log or frame bind where the refusal sits, alongside the existing exit-2 usage refusals.
@task_item n=3 part=needs
`viola hook` takes the flag without losing its hook contract: hooks fail open, the hook's instance check comes first, its exit code, stdout, stderr and deadline stay as they are for a hook call naming no agent.
@task_item n=4 part=needs
`viola open` passes the chosen agent in the closed argv of the `viola run` it spawns in its terminal; the spawned start's argv stays closed.
@task_item n=5 part=needs
The instance snapshot gains the agent kind as a field written at the wrapper's start by its single writer; the existing snapshot fields (pid, child_pid, endpoint, pinned_bin, started_at) keep their shape.
@task_item n=6 part=needs
The events log carries the agent kind on a record of a start (the event line keys, event data keys and run-start event order are reached); the event line format stays one JSON line per record.
@task_item n=7 part=needs
Snapshot replay (read-or-replay) recovers the kind: a snapshot or events log written before the version, holding no kind, reads and replays as `claude` with every other recovered field unchanged; replay still writes no file and every product snapshot reader still goes through read-or-replay.
@task_item n=8 part=needs
Forward and backward tolerant reading: the event log reader and snapshot reader tolerate a missing kind and an unknown field, counting and skipping rather than failing.
@task_item n=9 part=needs
Readers of the snapshot and log keep their output byte-identical for a `claude` instance: `viola list --json` items, the MCP list item and its CLI parity, `revive`, `up` and the console board.
@task_item n=10 part=needs
The agent kind is a closed type living in the agent contract crate or the core crate (a path change either way); a closed enum changes only by a recorded decision, and the sync crates keep building without tokio.
@task_item n=11 part=needs
Whatever P3 decides for `--agent generic` and `--agent agy`, the outcome is a closed, literal refusal word or code word in the existing format, shown verbatim (an unknown refusal word stays visible), with the matching CLI exit code and `--json` failure document.
@task_item n=12 part=needs
Every existing `claude` test stays green with no expectation edited; the fake agent keeps serving the claude boundary unchanged.
@task_item n=13 part=needs
New tests drive the flag through the real `viola` binary as a subprocess in a fresh private test home, with the fake agent on a test-scoped PATH and the test-started viola dropping inherited session env; no real `claude`, `agy`, `pi` or `hermes` is started.
@task_item n=14 part=needs
An older-state replay test must produce its kind-less snapshot or log without hand-writing product state: on-disk product state comes from viola itself or from committed fixtures kept as retired words, never hand-written, and replay is tested on real files.
@task_item n=15 part=needs
The hook-order red carried open (the stop-failure cause case in the hook events binary) is recorded beside its carry if it reds, never retried or re-run for green; no test retry or sleep synchronisation is added.
@task_item n=16 part=needs
Expected outputs of the new cases (refusal lines, `--json` documents, snapshot and event fields) are pinned by literal asserts, never by Debug strings or snapshot crates for CLI output.
@task_standing n=1
convention: each new root integration test binary is prefixed by the surface it tests and the CLI is tested as a subprocess
home: 2-test-strategy
@task_standing n=2
convention: each new test function follows the test function naming rule
home: 2-test-strategy
@task_standing n=3
convention: each new test creates its own private home and seeds its own data
home: test-data-fixtures · 7-test-data-fixtures
@task_standing n=4
convention: each new test spawning viola holds it tied in a drop guard and drops inherited session variables
home: integration-test-strategy
@task_standing n=5
convention: no new test uses sleeps, retries, shared mutable state or process-wide env mutation, and its oracles are literals
home: 11-test-anti-patterns-never-do-these
@task_standing n=6
convention: new code keeps the coverage floors of the comprehensive tier and every test failure fails the build
home: 10-quality-gates-coverage-targets · quality-gates-coverage-targets
@task_item n=1 part=not_needed
Driver send, paste framing and send confirmation (typed text, empty-text, human-typing, /clear and /compact confirmation): the chunk changes nothing in how text reaches the child.
@task_item n=2 part=not_needed
Dialog answering and wheel handling (the answer verb, release, wheel records, implicit link on send, link and unlink methods): the chunk adds no dialog, wheel or link behaviour.
@task_item n=3 part=not_needed
MCP frame tools (send, answer, wait) and their invalid-params fields and tool argument schemas: the chunk adds no MCP tool or tool argument.
@task_item n=4 part=not_needed
Live rig readings and live-proven rows (window placement, raise, re-open, adopt, console view and actions, terminal reply readings): the entry runs no live start, no live arm and no window.
@task_item n=5 part=not_needed
Mutation run verdict, thresholds and cargo-mutants harness rows: the entry runs no mutation.
@task_item n=6 part=not_needed
Harness commands and their documents (boot, cleanup, status, supervise, gate, pre-push, secret scan, schema check): the chunk adds no harness surface.
@task_item n=7 part=not_needed
Fake-agent command-line modes, screens, receipts and input contracts: the chunk adds no fake-agent mode; no generic or agy adapter, launch profile, harness boot or hook shim is built.
@task_item n=8 part=not_needed
Fuzz targets, fuzz corpora and nightly fuzzing: the chunk adds no fuzz target.
@task_item n=9 part=not_needed
Verify ledger, stamps and recorded-fixture recording by live verify: the chunk records no new fixture set from a live CLI and changes no verify step.
