@task_prose part=chunk
After a host reboot, one unnamed `viola up` re-opens every instance that was live at the shutdown, parents first, and still leaves out an instance its human ended on purpose inside the session.
The signal is new: the wrapper writes one new event kind to the event log (closed data, one cause) only when its child exits cleanly while the wrapper is alive and is not ending it itself; the one gone reader reads that record, and an end without it is taken.
The PTY seam's exit learns to tell a signal death from a clean exit; the replay helper with no product caller is retired onto the one gone reader, and the bounded-readers census follows.
The R4b rehearsal is changed to end its fleet the way a real shutdown does (wrapper gone first with no line, then the stand-in's recorded SessionEnd by the hook's direct append), and its red side under the old rule is measured first.
No signal handler in `viola run`, no hook-path or adapter-parse change, no hook-payload field crosses into the event log, no real `claude`, no live start.
@task_file n=1 path=src/cmd/up.rs mark=edits
what: viola up, the unnamed up selection rule over gone instances, parents first — edits: `pick` (the unnamed arm's `beat_before && !ended` rule; the named arm stands)
@task_file n=2 path=crates/viola-state/src/board.rs mark=edits
what: the board, the one gone reader read by up and the console alike — edits: `log_pass`, `GoneInstance.ended`, `gone_instances`
@task_file n=3 path=crates/viola-core/src/lib.rs mark=edits
what: the core crate's event kinds of the event log, their data keys and pinned lists — edits: `EventKind`, its data keys, its pinned lists
@task_file n=4 path=src/cmd/run.rs mark=edits
what: viola run, the wrapper and its pump around the claude child — edits: the pump's end, where the new record is written after the child's own clean exit
@task_file n=5 path=src/run/mod.rs mark=edits
what: the wrapper's run module and its child-exit process log line, beside which the new record is written — edits: `log_child_exit` and its neighbourhood
@task_file n=6 path=crates/viola-pty/src/lib.rs mark=edits
what: the PTY seam, the child's exit status as the wrapper reads it — edits: the exit read (`try_wait` to `exit_code()`), so a signal death is no longer folded into code 1
@task_file n=7 path=crates/viola-state/src/replay.rs mark=edits
what: the state crate's event-log replay helpers — edits: `ended_after_last_start`, retired onto the one gone reader
@task_file n=8 path=tests/contract_bounded_readers.rs mark=edits
what: the bounded-readers census check, every product reader bounded or named — edits: the census witness for the retired replay reader
@task_file n=9 path=src/bin/viola-fake-agent.rs mark=edits
what: the fake agent, the test-only stand-in for claude — edits: a new option under which the stand-in fires its recorded SessionEnd on SIGTERM
@task_file n=10 path=scripts/r4-up.sh mark=edits
what: the R4b up rehearsal script over a test-owned fleet of fake agents — edits: `end_wrapper`, `end_pid`, the rehearse arm's ending of its fleet
@task_file n=11 path=tests/cli_up.rs mark=edits
what: the CLI tests of viola up under a test home — edits: `up_unnamed_leaves_out_ended_or_this_boot_and_named_takes_them`
@task_item n=1 part=needs
A new event kind in the event log, written by the wrapper itself and not by the hook: its data closed, one cause only, held to the closed types for protocol fields and to the pinned kind lists of the core crate; it carries no user content, no path, pid, id or upstream text.
@task_item n=2 part=needs
The record is written only for a child that exited cleanly (status 0) while the wrapper lived and was not itself ending it; a kill, a switch, a respawn, a signal death or a non-zero exit writes none. The switch rule that the wrapper ends only its own child stays as it is.
@task_item n=3 part=needs
The PTY seam's child exit read must tell a signal death from a clean exit, without any new seam or option that could switch a control off.
@task_item n=4 part=needs
The one gone reader reads the new record in its log pass of the event log under the existing reader rules: bounded lines, torn lines tolerated, unknown or malformed data read tolerantly, the reader never writes; the census of bounded readers stays whole after the replay helper is retired.
@task_item n=5 part=needs
The unnamed up selection rule changes: a gone instance with a beat before the boot is taken unless the new record stands after its newest session-start; where the log cannot tell (a session-end and no record) it is taken, with no new outcome word. Parents-first order and the named form are unchanged.
@task_item n=6 part=needs
viola up keeps its check order: the home strict-modes check before its log opens and before any spawn, and its strict-modes refusal unchanged, with the new reading done only after those checks.
@task_item n=7 part=needs
viola run gains no signal handler; the hook's SessionEnd path and the Claude adapter's parse stay unchanged, so the CLI's SessionEnd reason stays dropped at the parse and no hook-payload field crosses into the event log (hook payload is content; tolerant hook parsing). No boundary widening.
@task_item n=8 part=needs
Other readers of the session-end kind (wait waking by kind, the wrapper's turn state and the switch's late-end screen) must not read the new kind as an end; the new kind is a separate value they do not wake on.
@task_item n=9 part=needs
The wrapper's write of the record goes through the existing event-log append: owner-only modes, torn last line healed on append, rotation keeping modes and offsets; it adds nothing to the process log beyond the closed words already there.
@task_item n=10 part=needs
The stand-in agent's new option (fire the recorded SessionEnd on SIGTERM) is a test seam: present only under the fake-agent feature and compiled out of release; a new seam or environment read needs its log entry.
@task_item n=11 part=needs
The rehearsal script ends only processes it started under its own test-owned home and test-scoped PATH: TERM to its own wrapper first, then the stand-in's recorded SessionEnd lands by the hook's direct append with the channel unreachable; the hook still fails open, silent and exits 0. No live arm runs.
@task_item n=12 part=needs
The up tests pin the new rule: the shutdown shape (a killed wrapper and a direct-append session-end) is taken, the in-session exit shape (the record standing) is left out, under a test-owned home against fake agents only.
@task_item n=13 part=needs
The phase reads nothing of the operator's real Claude home, and of his real viola home only two event logs read-only; no line of them is copied into the tree as a fixture or test data.
@task_standing n=1
convention: each new test or rehearsal start runs under its own test-owned home and the test-scoped PATH, against fake agents only, never the real claude CLI
home: secret-management
@task_standing n=2
convention: each new test seam lives only under the fake-agent feature and is compiled out of the release build
home: security-anti-patterns
@task_standing n=3
convention: each new event or log line holds closed words and counts only, never user content, CLAUDE values, paths or upstream text
home: bootstrap-phases-derive-for-route-setup-project
@task_item n=1 part=not_needed
MCP server tools, their inputs, stdin cap and error documents: the chunk adds or changes no MCP tool.
@task_item n=2 part=not_needed
Wrapper channel methods, channel frame params, channel JSON-RPC error codes and channel refusals: no channel method or frame is added; the record is written by the wrapper to its own event log.
@task_item n=3 part=not_needed
Send, answer and dialog text rules (bracketed paste, paste and dialog character sets, empty-text and control-character refusals): the chunk types nothing into any instance.
@task_item n=4 part=not_needed
viola verify, its stamps, probes, fixture refusal codes and the live rig arms: the chunk runs no verify and no live rig.
@task_item n=5 part=not_needed
Pinned binary placement and re-hash, plugin install, marketplace tree and trust record writing: untouched by the up selection rule.
@task_item n=6 part=not_needed
Window placement, focus, open and the Hyprland recorder: the chunk opens, moves or closes no window and changes no placement step.
@task_item n=7 part=not_needed
revive arguments and its JSON codes: revive reads only the session-start chain and is not changed.
@task_item n=8 part=not_needed
Link and unlink, pause and release from the driver, lineage name checks: lineage order is used as it stands, unchanged.
@task_item n=9 part=not_needed
Console keys, editing line and console action children: the console reads gone instances but no console code changes.
@task_item n=10 part=not_needed
Credential stripping from the child environment and messaging secrets: no environment handed to the child changes.
@task_item n=11 part=not_needed
Advisory floors, CVE response times and dependency update review: the chunk adds no dependency.
@task_item n=12 part=not_needed
Absences of hosting, network listeners, outbound calls, accounts, databases and uploads: none is approached by a local event record.
