@task_prose part=chunk
Makes every instance record the workspace its window lives on, however it was started: open, a plain run in a terminal someone else opened, revive, adopt, up, and the console's o and v; today a plain run writes no window line at all.
Makes viola up after a reboot bring each instance back to that recorded workspace, a root included, a hand-started root among them, instead of re-opening it where up was typed with placement unplaced.
Gives the R4b rehearsal (the read-only after phase over the fakes) the hand-started root's placement as a field it can FAIL on, so placed reads n/n only when that root came back to its workspace; its FAIL side is measured at P3 first.
This phase measures at P3 and writes the operator's forks; it makes no live start, runs no real claude, opens or moves no window and dispatches nothing to the compositor (a read-only query of its state is allowed).
@task_file n=1 path=src/run/window.rs mark=edits
what: the viola run start's window step, which writes the window line into the events log with its workspace and placement word, under the run.window start span — edits: the run start's window step
@task_file n=2 path=src/cmd/up.rs mark=edits
what: the viola up verb, its reading of an instance's window record (none, unplaced, placed) and what it does with each, logging to the CLI process-log file for viola up — edits: up's reading of the window record and its re-open of a root
@task_file n=3 path=src/cmd/open.rs
what: the viola open verb's window step, which reads the compositor and writes the window line with its placement word, logging to the CLI process-log file for viola open
@task_file n=4 path=src/cmd/revive.rs
what: the viola revive start, which logs as run, and its window step
@task_file n=5 path=src/cmd/adopt.rs
what: the viola adopt start, which logs as run, and its window step
@task_file n=6 path=src/console/action.rs
what: the console's o and v actions, which open an instance and write its window line
@task_file n=7 path=crates/viola-hyprland/src/lib.rs
what: the Hyprland seam (viola-hyprland), its closed request set and its hyprctl JSON parsing
@task_file n=8 path=scripts/r4-up.sh mark=edits
what: the R4b rehearsal in its rehearsal form over the fakes, its read-only after phase and its placed=p/w count — edits: the placed field, gaining the hand-started root's placement as a field it can fail on
@task_item n=1 part=needs
The events log's window line written at every start path, plain run included, carrying address, workspace, placement and origin; a run start that today writes lineage and launch and no window line now writes one, in the run start events' order.
@task_item n=2 part=needs
The window record in the snapshot and the events log is a NEVER-log floor item: it stays only in the snapshot and the events log's window line, and leaves only through list --json and the MCP list item; the chunk's code must not copy workspace, address or placement into any process log or detail line.
@task_item n=3 part=needs
viola up's reading of each instance's window record through the snapshot's replay, never a raw snapshot read, and its re-open of a root, a hand-started root included, on the recorded workspace rather than where up was typed.
@task_item n=4 part=needs
The run start's window step: if run reads the compositor for its own window at start (a new read path, an operator fork), it goes through the Hyprland seam's closed request set, as a hyprctl-probe subject, and its reply's parse failure surfaces as unknown with a parse-rejected line of parser hyprctl-json, never a guess.
@task_item n=5 part=needs
The Hyprland seam's recorded fixtures under fixtures/hyprland/0.56.2: whether run finding its own window adds a request or reuses one open or up already make, and any new or reused fixture stays recorded, scrub-required and no telemetry source.
@task_item n=6 part=needs
The start spans: the window line has no trace of its own; the run.window start span's attributes stay as declared, with no endpoint, path, workspace address or env value on any start span.
@task_item n=7 part=needs
viola run stays silent on the terminal: the run start's window step prints nothing to the terminal it started in, its faults reaching only its process log as closed detail codes.
@task_item n=8 part=needs
viola up's process-log lines in the CLI process-log file and its process-exit detail codes: what up does when the recorded workspace no longer exists or the compositor read fails is an operator fork left to P3, and whatever it is must end in a closed detail code with no path or pid.
@task_item n=9 part=needs
Deterministic event emission: the same start over the same stand-in compositor writes the same window line, so the rehearsal and the tests can read it back.
@task_item n=10 part=needs
The R4b rehearsal's placed=p/w count, read from the events log's window lines over the fakes, gaining the hand-started root's placement as a field that turns the verdict red.
@task_item n=11 part=needs
Every test start runs under a test-owned home, the stand-in compositor and the test-scoped PATH, against fake agents only; no real claude, no real compositor dispatch, nothing of the operator's real home read, in CI or at P3.
@task_item n=12 part=needs
The revive and adopt starts log as run, so their window step's lines land in the instance's run process log with the run start's common fields.
@task_standing n=1
convention: each new integration or E2E test's emitted lines are schema-checked against the diagnostics line schema, its home lives under the one integration-test root and is kept until the gate steps run
home: 9-ci-integration · ci-integration
@task_standing n=2
convention: each new log line goes through the obs_event macro with a closed event value, default-deny field allow-list, corr set explicitly where correlated, and no raw tracing or print macro
home: 11-obs-anti-patterns-never-do-these
@task_standing n=3
convention: each new or changed span is declared with skip all arguments, a static low-cardinality name of the area.operation form and an explicit field allow-list
home: 4-span-trace-coverage · span-trace-coverage
@task_standing n=4
convention: each new test waits on log or event lines by reading them, never by sleeping, and the build fails on any panic line it leaves
home: 10-slo-invariants-telemetry-budgets · slo-invariants-telemetry-budgets
@task_item n=1 part=not_needed
The hook paths: hook stdout, stderr, fail-open, hook-decision details and the spine and session-end hook budgets; the chunk adds nothing to viola hook.
@task_item n=2 part=not_needed
The send, dialog, wheel and confirm-window paths, their span chains, log fields and refusal details; no start path's window step touches them.
@task_item n=3 part=not_needed
The channel JSON-RPC lines, their params, -32603 and the link and unlink methods and events.
@task_item n=4 part=not_needed
The MCP frame tools' refusals and the wait, last, send and answer tools; only the MCP list item carries the window record, and it is read unchanged.
@task_item n=5 part=not_needed
The future error reporter, Sentry, OTel SDK, exporters, network egress and hosted deployment rows: the chunk adds no reporter, exporter or network path.
@task_item n=6 part=not_needed
The verify and plugin install paths: verify step and summary lines, verify spawn subjects and their exit codes.
@task_item n=7 part=not_needed
Heartbeat staleness, liveness transitions and list liveness: the chunk changes no liveness reading.
