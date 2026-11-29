@task_prose part=chunk
Makes one unnamed `viola up` after a host reboot re-open every instance live at the shutdown, parents first, and still leave out one its human ended on purpose in the session.
Adds a new wrapper-written event kind, recorded only when the child exits cleanly by itself while the wrapper lives, and the unnamed `up` selection rule that reads it from the one gone reader.
Makes the PTY seam's exit tell a signal death from a clean exit, and retires the replay's unused ended-after-last-start reader onto the one gone reader.
Gives the fake agent an option to fire its recorded SessionEnd on SIGTERM, so the R4b rehearsal ends its fleet the way a shutdown does and its fail side reads red under the old rule.
Re-pins the unnamed-up test: a shutdown shape is now taken, an `/exit` shape with the record standing is left out.
@task_file n=1 path=src/cmd/up.rs mark=edits
what: the `viola up` verb, its unnamed gone-instance selection rule and its parents-first lineage order — edits: the `pick` function's unnamed arm
@task_file n=2 path=crates/viola-state/src/board.rs mark=edits
what: the board, the one gone reader read by `up` and the console alike — edits: the log pass, the gone instance's ended reading, the gone-instances list
@task_file n=3 path=crates/viola-core/src/lib.rs mark=edits
what: the event kinds of the event log, their data keys and their pinned kind lists — edits: the `EventKind` enum, its data keys, its pinned lists
@task_file n=4 path=src/cmd/run.rs mark=edits
what: the `viola run` wrapper and its pump — edits: the pump's end, where the wrapper writes the new record after its child's own clean exit
@task_file n=5 path=src/run/mod.rs mark=edits
what: the wrapper's run module and its child-exit process log line — edits: the child-exit logging beside which the new record is written
@task_file n=6 path=crates/viola-pty/src/lib.rs mark=edits
what: the PTY seam, which spawns the child and reports its exit from the process handle — edits: the exit reading, so a signal death is told from a clean exit code
@task_file n=7 path=crates/viola-state/src/replay.rs mark=edits
what: the snapshot replay from the event log — edits: the ended-after-last-start reader, retired onto the one gone reader
@task_file n=8 path=tests/contract_bounded_readers.rs mark=edits
what: the bounded-readers contract suite and its census of external log readers — edits: the census witness of the retired reader
@task_file n=9 path=src/bin/viola-fake-agent.rs mark=edits
what: the fake agent standing in for the claude CLI, its argv options and its fired hook events — edits: a new option firing its recorded SessionEnd on SIGTERM
@task_file n=10 path=scripts/r4-up.sh mark=edits
what: the R4 live rig for `viola up` and its rehearse-only R4b arm — edits: the rehearsal's ending of its fleet (the wrapper and stand-in end), its beats set before the boot, its fail side
@task_file n=11 path=tests/cli_up.rs mark=edits
what: the `viola up` CLI subprocess suite — edits: the test of the unnamed form leaving out ended or this-boot instances and the named form taking them
@task_item n=1 part=needs
The unnamed `up` selection rule: a gone instance with a beat before the boot is taken unless the new clean-self-exit record stands after its newest start; a `session-end` alone no longer keeps it down; the parents-first order stays.
@task_item n=2 part=needs
When the log cannot tell (a `session-end` and no record, today's shape) the unnamed `up` takes the instance; no new outcome word is added to the up verb's output.
@task_item n=3 part=needs
The named form of `up` is unchanged: a named instance is taken whatever its ending.
@task_item n=4 part=needs
The new reading lives in the one gone reader on the board's log pass, read by `up` and the console alike; no second reader of the event log for it, and the reader stays bounded.
@task_item n=5 part=needs
The replay's ended-after-last-start reader, with no product caller, is retired onto the one gone reader, and the bounded-readers census witness follows it.
@task_item n=6 part=needs
A new wrapper-written event kind in the event log: its data closed, one cause only, its line in the event line format with source wrapper, round-tripping through the event kind, and joining the pinned kind lists as a closed enum changes only by decision.
@task_item n=7 part=needs
The wrapper writes the record only for a child that exited by itself while the wrapper lived and was not itself ending it (no kill, no switch, no respawn), and only on a clean exit; a child dead by a signal or exiting non-zero writes none.
@task_item n=8 part=needs
The PTY seam's child exit, read on the process handle never on EOF, must tell a signal death from a clean exit code, where today a signal death is lost to code 1.
@task_item n=9 part=needs
Older and other readers of the event log meet the new kind under the forward-compatible rule: an unknown kind counted and skipped, never failed.
@task_item n=10 part=needs
The other `session-end` readers stay as they read: `wait` wakes by kind alone and its wake kinds stay as they are, the wrapper's turn state and the switch's late-end screen.
@task_item n=11 part=needs
The hook path is not changed: SessionEnd keeps its direct-append fallback when the channel is unreachable, the CLI's reason stays dropped at the parse, and no hook-payload field crosses into the event log.
@task_item n=12 part=needs
`viola run` gains no signal handler; the shutdown is read only as the absence of the record.
@task_item n=13 part=needs
The fake agent gains an argv-only option under which it fires its recorded SessionEnd bytes on SIGTERM; its interactive exit still fires none; the new option joins the fake agent's command-line contract.
@task_item n=14 part=needs
The R4b rehearsal ends its fleet in the measured shutdown order: the wrapper gone first with no line, then the stand-in's recorded SessionEnd by the hook's direct append, the beats set before the boot; its fail side, the old rule over this ending, is measured red with nothing live before the entry is written.
@task_item n=15 part=needs
The live rig arms stay rehearse-only here: no live arm, no real `claude`, no window opened or moved, no capture of a SessionEnd payload; the real fleet re-open stays proven only by the gated live reading R4, and a fake-agent run is no proof of real-CLI behaviour.
@task_item n=16 part=needs
The unnamed-up CLI test: the shutdown shape (killed wrapper, then a direct-append `session-end`) is now taken; an `/exit` shape (child exits cleanly, the record stands) is left out; the named form still takes both.
@task_item n=17 part=needs
Wrapper process-log lines for the child's exit keep their codes-only shape; the record's evidence of a clean exit is the child exit status read on the handle.
@task_item n=18 part=needs
Every test start runs under a test-owned home and the test-scoped PATH against fake agents only, never reading the host's claude sessions or the operator's real viola home.
@task_item n=19 part=needs
New seam tests of a signal death versus a clean exit run on a real openpty spawn with real process faults, never a mocked process or a sleep.
@task_standing n=1
convention: each new test function follows the test function naming rule
home: 2-test-strategy
@task_standing n=2
convention: each new test creates its own fresh home and seeds its own data
home: 2-test-strategy
@task_standing n=3
convention: each new test waits on logged events, never by sleep or retry
home: 11-test-anti-patterns-never-do-these
@task_standing n=4
convention: each new test's oracle is written as a literal, asserting on the contract and never fixture internals
home: 11-test-anti-patterns-never-do-these
@task_standing n=5
convention: on-disk product state in a new test is produced by viola's own runs, never hand-written
home: 7-test-data-fixtures · test-data-fixtures
@task_standing n=6
convention: each test-started viola drops inherited env and is spawned tied, held by a drop guard
home: integration-test-strategy
@task_standing n=7
convention: each new fake-agent start runs from the test-scoped PATH, configured by argv alone
home: 7-test-data-fixtures · test-data-fixtures
@task_item n=1 part=not_needed
MCP server, tools and tool-result contracts: the chunk adds no MCP surface and changes no MCP reply.
@task_item n=2 part=not_needed
The send, answer and release verbs: send confirmation, paste framing, the wheel and its records are untouched.
@task_item n=3 part=not_needed
Dialog hooks and their decision bodies, dialog events and dialog hold timing: no dialog path changes.
@task_item n=4 part=not_needed
Revive refusal codes, exit codes and output: revive reads only the session-start chain and is not changed.
@task_item n=5 part=not_needed
Harness session record, status document, boot readiness and cleanup document contracts: the chunk adds no harness command or field.
@task_item n=6 part=not_needed
Verify output, stamps and fixture recording: no verify run or new recorded fixture; the stand-in replays a SessionEnd already recorded.
@task_item n=7 part=not_needed
Window placement, window raise, adopt and console-action live readings: no window is opened, moved or raised.
@task_item n=8 part=not_needed
Wrapper channel JSON-RPC error bodies and the link and unlink methods: no channel method changes.
@task_item n=9 part=not_needed
Socket-directory and strict-modes refusals and the instance-unreachable causes: no refusal or cause is added or reworded.
