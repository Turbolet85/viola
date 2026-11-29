@task_prose part=chunk
Records, for every instance however it was started (open, a plain run in a terminal someone else opened, revive, adopt, up, the console's o and v), the workspace its window lives on, as a window line in its record.
Makes up after a reboot bring each instance back to that recorded workspace, a hand-started root included, instead of re-opening it where up was typed with placement unplaced.
Gives the R4b rehearsal, the read-only after phase over the fakes, the hand-started root's placement as a field it can FAIL on, so placed reads n/n only when that root came back to its workspace.
Claims no capability: the fleet's gated live readings stay gated, and this phase makes no live start, opens no window and dispatches nothing to the compositor.
@task_item n=1 part=needs
The start paths' window step: which start writes a window record, from what read of the compositor, with which placement word (placed or unplaced), for open, run, revive, adopt, up and the console's open and view actions.
@task_item n=2 part=needs
A plain viola run started in a terminal another launcher opened now records its own window's workspace at start, where today it writes lineage and launch and no window line.
@task_item n=3 part=needs
viola up's reading of an instance's window record in each of its three states (none, unplaced, placed) and what up does with each: re-open on the recorded workspace, a hand-started root among the fleet.
@task_item n=4 part=needs
The window record on the instance snapshot and in the events log (address, workspace, placement, origin): its fields, how replay of a broken snapshot recovers it, and that every snapshot reader takes it through read-or-replay.
@task_item n=5 part=needs
The window record is a never-log item: it stays only in the snapshot and the events log's window line and leaves only through list --json and the MCP list item; no process log line, diagnostics file or error body carries its address or workspace.
@task_item n=6 part=needs
The compositor seam: its closed request set and its recorded per-version fixtures; whether run finding its own window adds a request or reuses one open and up already make, and the stand-in compositor that answers it in tests.
@task_item n=7 part=needs
Real window placement, re-open and raise are proven only by gated live readings; the fake rehearsal's FAIL side on a hand-started root is a reading over the fakes, never a verification of the real desktop.
@task_item n=8 part=needs
The R4b rehearsal's placed count over the fakes gains the hand-started root as a field that can turn it red; the rehearsal reads its own effects and stays rehearse-only, with no live arm fired.
@task_item n=9 part=needs
Every test start runs under a test-owned user home, the stand-in compositor and the test-scoped PATH, against fake agents only; no test reads the host's real claude or viola state or its real sessions.
@task_item n=10 part=needs
External processes in these tests (the compositor client, the host terminal launcher) are real stub executables on the test PATH, with a stand-in terminal's whole tree ended by the one shared teardown.
@task_item n=11 part=needs
On-disk product state for up and revive cases is produced by viola's own runs, never hand-written snapshots or events lines.
@task_item n=12 part=needs
Test waits on a start's window line key on the logged event, read from that start's own offset, never on a sleep or a retry.
@task_item n=13 part=needs
The list --json item carries the window record as the channel mirror does, for every live instance including a hand-started root.
@task_standing n=1
convention: each new test function is named by the plan's test function naming rule and lives in the integration binary prefixed by its surface
home: 2-test-strategy · test-strategy
@task_standing n=2
convention: each new test creates its own private home and endpoint directories and tears them down, never sharing state with a parallel test
home: test-data-bootstrap
@task_standing n=3
convention: each new test's oracle is a literal of the contract, never a Debug string or a fixture's internals, and it never sleeps or retries
home: 11-test-anti-patterns-never-do-these
@task_standing n=4
convention: each new fixture is synthetic, scrubbed of home paths and usernames, and passes the fixture hygiene walk
home: 7-test-data-fixtures · test-data-fixtures
@task_standing n=5
convention: each new log line is a structured JSON process line with the plan's fields and codes only, detail apart
home: log-format
@task_standing n=6
convention: each new test that starts viola spawns it tied, in a drop guard, with the inherited session variables dropped and LLVM_PROFILE_FILE kept
home: integration-test-strategy
@task_item n=1 part=not_needed
Driver send and its confirmation, the send result documents and refusals: the chunk sends no text to any instance.
@task_item n=2 part=not_needed
Dialog hook decision bodies, dialog hold and expiry, and the answer verb: no dialog path is touched.
@task_item n=3 part=not_needed
Wait and last verbs, their wake kinds and timeouts: the chunk changes no wait semantics.
@task_item n=4 part=not_needed
Hook performance budgets and the hyperfine timing of the spine hooks: no hook is changed.
@task_item n=5 part=not_needed
Fake agent input handling (bracketed paste, /clear, /compact, keystrokes) and the fake agent's turn script: the chunk drives no turn.
@task_item n=6 part=not_needed
Verify stamping, the ledger rows and fixture recording by live verify: no CLI version is verified or stamped.
@task_item n=7 part=not_needed
Wrapper channel link and unlink methods and their event data: no link semantics change.
