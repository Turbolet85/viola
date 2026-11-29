@task_prose part=session
Every session start now records the workspace of its own terminal window, however it started: a plain viola run, a hand viola revive without --origin and viola adopt make one read-only compositor clients read of the window of the nearest of at most 8 ancestor pids, moving nothing.
That read runs inside a run.window span whose one field outcome reads unplaced or nothing-read; a read that found a window appends one existing-kind window line after launch (placement unplaced, origin agent under a parsed own VIOLA_NAME, else cli); a nothing-read start writes no window line and keeps a real recovered snapshot's window, a replayed or absent snapshot none.
Every start where a hyprctl resolves now writes one more hyprctl-probe process-start and process-exit pair on its run log, after trust-record: the run log's line counts moved by +2.
viola up now returns a hand-started root to its start workspace; the R4b rehearsal's placed rule counts every live instance (red placed=2/3 before, green placed=3/3 after).
No test start reaches the host's compositor: test and harness spawns that inherit PATH put a stand-in compositor first, held by a new closed census of the PATH readers.
No new IPC method, endpoint, event kind, log field, env var, CLI flag, placement word, schema or config key; nothing retired.
@task_file n=1 path=src/run/window.rs
what: the run's window step and the start's compositor read, the run.window span and its outcome, the client of the Hyprland seam
@task_file n=2 path=src/cmd/run.rs
what: the viola run start, its window record, its window line in the events log and its first snapshot write
@task_file n=3 path=src/cmd/run/test_cases.rs
what: the unit cases of the run start, its first snapshot and window line cases and the in-process start span case
@task_file n=4 path=src/cmd/revive.rs
what: the viola revive start arm, which starts as run
@task_file n=5 path=src/cmd/adopt.rs
what: the viola adopt start, which starts as run
@task_file n=6 path=scripts/r4-up.sh
what: the R4b viola up reading and its rehearsal, its verdict line and placed rule
@task_file n=7 path=crates/viola-e2e/src/harness/boot.rs
what: the agent-run harness boot and its session bin beside the fake agent
@task_file n=8 path=crates/viola-e2e/src/rig/isolate.rs
what: the e2e rig's child environment isolation and its PATH
@task_file n=9 path=crates/viola-e2e/src/rig/mod.rs
what: the e2e rig and its rehearsal children's environment
@task_file n=10 path=tests/cli_up.rs
what: the viola up integration tests
@task_file n=11 path=tests/contract_hyprland_seam.rs
what: the Hyprland seam contract tests and the inherited-PATH stand-in census
@task_file n=12 path=tests/cli_revive.rs
what: the viola revive integration tests
@task_file n=13 path=tests/cli_focus.rs
what: the viola focus integration tests
@task_file n=14 path=tests/run_cli.rs
what: the viola run integration tests pinning the run process log's line shape and line counts
@task_file n=15 path=tests/contract_diag_schema.rs
what: the diagnostic line schema conformance check over lines from real runs
@task_file n=16 path=tests/support/fake.rs
what: the test support for the fake agent and the shared stand-in compositor
@task_file n=17 path=tests/support/home.rs
what: the test home support and its PATH builder
@task_file n=18 path=tests/support/outer_pty.rs
what: the test support spawning viola under an outer PTY
@task_file n=19 path=tests/support/tied.rs
what: the test support spawning a tied viola child
@task_item n=1 part=touches
contract/run-start-events/window-line: stale; the window line is now written under --origin, or when a start with no window step read its window (placement unplaced, origin cli or agent), and never on a nothing-read start.
@task_item n=2 part=touches
decision/window-line-untraced: stale; the window line of a start's read is now written from inside a run.window span on every start whose hyprctl resolves.
@task_item n=3 part=touches
contract/run-start-spans/span-chain: stale; the run.window span now opens on every start whose hyprctl resolves, not only under --origin.
@task_item n=4 part=touches
contract/run-span-attributes/run-window: its one field outcome gains the value nothing-read, and reads unplaced for a start's read; no field added.
@task_item n=5 part=touches
contract/run-start-events/order: a start that read its window, beside one under --origin, writes one window line after launch.
@task_item n=6 part=touches
contract/diag-subject/hyprctl-probe and contract/process-log/child-and-probe-lifecycle: a start is one more caller; each start where a hyprctl resolves writes one hyprctl-probe process-start and process-exit pair on the run log.
@task_item n=7 part=touches
contract/start-trust-log/trust-record and the run process log rows (contract/run-process-log/common-fields, process-start-self, process-exit-self): the hyprctl-probe pair now follows trust-record in a start's run log, its line count +2 where a hyprctl resolves.
@task_item n=8 part=touches
decision/revive-start-logs-as-run, decision/adopt-start-logs-as-run and contract/cli-log-file/revive-start: a hand revive without --origin and adopt reach the window read through the one run start, so they record the window they read.
@task_item n=9 part=touches
contract/cli-log-file/up and contract/process-exit-detail/exit-1-up: viola up now returns a hand-started root to its start workspace, the workspace its start read.
@task_item n=10 part=touches
decision/no-paths-in-run-spans and decision/no-endpoint-path-or-env-in-spans: the run.window span on the start's read carries outcome alone, no window address, pid or workspace.
@task_item n=11 part=touches
decision/r8-strip-logged-as-names-only and decision/stripped-claude-values-never-logged: the start's hyprctl spawn runs with the R8 names stripped.
@task_item n=12 part=touches
decision/home-level-lines-path-free, decision/no-paths-or-pids-in-detail-codes and decision/no-pii-in-span-fields: the start's read puts no address, pid or workspace on a process-log line; its ancestry chain of at most 8 pids is held in memory only.
@task_item n=13 part=touches
contract/parse-rejected/hyprctl-json and decision/peer-replies-screened-as-code-words: the start's clients reply is parsed through the seam's address parse and its text dropped at the parse.
@task_item n=14 part=touches
contract/replayed-snapshot/live-fields, decision/no-raw-snapshot-reads and decision/no-endpoint-over-replayed-snapshot: a nothing-read start keeps a real recovered snapshot's window record, a replayed snapshot carries none.
@task_item n=15 part=touches
decision/uninstrumented-components and decision/window-view-restore-uninstrumented: the start's compositor read is a new instrumented step, through the run.window span and the hyprctl-probe pair.
@task_item n=16 part=touches
decision/diag-lines-schema-checked-in-unit-tests and decision/schema-conformance-gate: the schema check over real run lines now reads the hyprctl-probe pairs, its line count 20 to 26.
@task_item n=17 part=touches
decision/ci-verify-fake-agent-only and decision/os-gated-test-census: the harness session bin now holds a stand-in compositor beside the fake agent, and a new closed census holds every inherited-PATH reader of the tests.
@task_item n=18 part=touches
decision/test-homes-under-e2e-home and decision/test-homes-under-scan-root: the shared stand-in compositor dir lives under the cargo target tmp dir, first on every PATH a tied or outer-PTY test child is given.
@task_fact n=1 slug=pii-scrubbing-compliance
fact: A start's own-window read records its window address and workspace only in the snapshot and the events log; no process-log line or span carries an address, pid or workspace, and its ancestry chain of at most 8 pids is never written.
@task_fact n=2 slug=span-trace-coverage
fact: A start with no window step makes one compositor clients read, bounded by the seam's one read deadline and never polled, inside run.window; outcome unplaced writes one window line, nothing-read writes none.
@task_fact n=3 slug=ci-integration
fact: No test or harness start reaches the host's compositor: every test spawn that inherits PATH puts a stand-in compositor first, and a closed census of the PATH readers fails on any unlisted one.
@task_item n=1 part=untouched
The channel, JSON-RPC and MCP rows: no method, frame, tool, refusal or cause word moved.
@task_item n=2 part=untouched
The hook, dialog, send, wait and wheel path rows and their spans and log fields: none of those paths changed.
@task_item n=3 part=untouched
Panic capture and error reporting rows, the panic outcome by role and the detail-file line: no panic or error path changed.
@task_item n=4 part=untouched
The OTel, exporter, error reporter, network egress and metrics-pipeline absences: no telemetry stage or dependency added.
@task_item n=5 part=untouched
CI secret scan, artifact upload and retention rows, and the perf and hook budget rows: no gate, budget or threshold moved.
@task_item n=6 part=untouched
Log file location, rotation, owner-only modes, config.json keys, service identity and log level rows: no log field, file, key or level added.
@task_item n=7 part=untouched
Heartbeat, liveness and staleness rows: no liveness rule changed.
@task_item n=8 part=untouched
The exit-1 and exit-21 detail code rows and the strict-modes and socket-dir refusal rows: no detail code added or moved.
