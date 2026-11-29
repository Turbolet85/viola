@task_prose part=chunk
Makes one unnamed viola up after a host reboot reopen every instance that was live at the shutdown, parents first, still leaving out one its human ended on purpose in the session.
Adds a new wrapper-written event kind with closed data and one cause: its child exited cleanly by itself while the wrapper lived. The unnamed up selection rule leaves out only an instance whose last end carries that record.
Makes the PTY seam's exit tell a signal death from a clean exit, moves the one gone reader onto the new reading, and retires the unused replay end reader onto that one reader.
Makes the R4b rehearsal end its fake fleet the way a shutdown does: the wrapper gone first with no line, then the stand-in's recorded SessionEnd. Its FAIL side is measured first, with the old rule over the new ending reading red.
Changes no hook path, adds no signal handler to viola run, and leaves the named form of up as it is.
@task_file n=1 path=src/cmd/up.rs mark=edits
what: the viola up command, its unnamed selection rule over gone instances and the instance line it prints — edits: pick
@task_file n=2 path=crates/viola-state/src/board.rs mark=edits
what: the board, the one gone reader read by up and the fleet console alike — edits: log_pass, GoneInstance.ended, gone_instances
@task_file n=3 path=crates/viola-core/src/lib.rs mark=edits
what: the core event model, the event kinds the event line carries — edits: EventKind, its data keys, its pinned lists
@task_file n=4 path=src/cmd/run.rs mark=edits
what: the viola run wrapper command and its pump — edits: the write of the new event at the pump's end after the child's own clean exit
@task_file n=5 path=crates/viola-pty/src/lib.rs mark=edits
what: the PTY seam, the outer-PTY boundary driver's child exit status — edits: the exit read (try_wait, exit_code) so a signal death stays apart from a clean exit
@task_file n=6 path=crates/viola-state/src/replay.rs mark=edits
what: the state replay reader of the event log — edits: ended_after_last_start, retired onto the one gone reader
@task_file n=7 path=tests/contract_bounded_readers.rs mark=edits
what: the bounded-readers contract test, the census of log readers — edits: the census witness for the retired end reader
@task_file n=8 path=src/bin/viola-fake-agent.rs mark=edits
what: the fake agent stand-in used by tests and rehearsals — edits: a new option under which it fires its recorded SessionEnd on SIGTERM
@task_file n=9 path=scripts/r4-up.sh mark=edits
what: the R4b up rehearsal script over fakes — edits: end_wrapper, end_pid, the rehearsal's fleet ending order and its FAIL side
@task_file n=10 path=tests/cli_up.rs mark=edits
what: the viola up CLI test suite — edits: up_unnamed_leaves_out_ended_or_this_boot_and_named_takes_them
@task_item n=1 part=needs
The unnamed up selection rule: a gone instance whose last end has no clean-exit record is taken, as is one where the log cannot tell (a session-end and no record). Only an end carrying the record keeps it down. No new outcome word is added.
@task_item n=2 part=needs
Instances viola up reopens are still opened parents first in the existing lineage order. Each one is reported by the viola up output instance line in its existing form.
@task_item n=3 part=needs
The new event kind written by the wrapper has closed data and one cause only, and is pinned in the event kinds' lists. It joins the event line's set of kinds.
@task_item n=4 part=needs
The record is written only for a child that exited cleanly while the wrapper lived, and only where the wrapper was not ending it itself (no kill, no switch, no respawn). A child dead by a signal or exiting non-zero writes none.
@task_item n=5 part=needs
The wrapper's new write goes to the event log only. Run diagnostics and any viola bytes never reach the terminal the TUI passthrough hands to the child.
@task_item n=6 part=needs
The PTY seam's exit read keeps a signal death apart from a clean exit code. The outer-PTY boundary driver stays the one boundary through which the child's exit is read.
@task_item n=7 part=needs
The one gone reader carries the new reading. Up and the fleet console read gone instances through it alone, and the retired replay reader leaves the bounded-readers census.
@task_item n=8 part=needs
No hook-payload field crosses into the event log, and the CLI's SessionEnd reason stays dropped at the parse. The vendor-content boundary stays single and is not widened.
@task_item n=9 part=needs
The fake agent's new option fires its recorded SessionEnd on SIGTERM. Its interactive exit keeps firing none.
@task_item n=10 part=needs
The R4b rehearsal ends its fleet in the measured shutdown order, and its red side is measured before green. It runs over fake agents only, as a rehearsal reading that gates nothing live.
@task_item n=11 part=needs
The up CLI test is re-pinned so the shutdown shape (killed wrapper, direct-append session-end) is taken and the /exit shape (record standing) is left out. Named up still takes both.
@task_item n=12 part=needs
Every test start runs under a test-owned home and the test-scoped PATH against fake agents only. No real claude runs and no live capture is taken.
@task_item n=13 part=needs
The named form of up and its handling of ended instances are unchanged. No capability is claimed and no gated line is re-worded.
@task_standing n=1
convention: each new a11y-relevant assertion lives inside the existing test suites, not a separate a11y driver or suite
home: 1-a11y-scope-summary · bootstrap-phases-derive-for-route-setup-project
@task_standing n=2
convention: the CI test gate allows no skipped test, and a failing assertion is a nextest failure that fails the build
home: 1-a11y-scope-summary · 10-slo-invariants-a11y-budgets
@task_standing n=3
convention: each new test is deterministic, with zero flakiness and no retries
home: 10-slo-invariants-a11y-budgets
@task_standing n=4
convention: boundary tests are sequenced on records, never on timing or screen content, and live readings never gate
home: keyboard-test-harness
@task_item n=1 part=not_needed
viola revive refusals, its --list output and its --json documents: the chunk does not touch revive, and revive reads no session-end.
@task_item n=2 part=not_needed
viola link and unlink, plugin install, and viola --help group labels and rows: the chunk adds no verb and changes no help text.
@task_item n=3 part=not_needed
MCP frame tools, frame verb refusals and hook call refusals: the hook path and the channel stay unchanged.
@task_item n=4 part=not_needed
Colour, SGR, bold, dim, amber and NAME truncation rules in visual design: the chunk prints no new styled output.
@task_item n=5 part=not_needed
Keyboard navigation of the fleet console, its key labels and its editing line: the console's keys are not touched.
@task_item n=6 part=not_needed
Screen-reader targets and the manual Orca and keyboard passes: the chunk adds no surface for a manual pass.
@task_item n=7 part=not_needed
Send and answer refusals, dialog hold and expiry, and the wheel-taking rules: the chunk sends nothing and holds no dialog.
@task_item n=8 part=not_needed
Driver time bounds for open, window placement, compositor reads and a switch's reap: the chunk adds no wait or deadline.
@task_item n=9 part=not_needed
viola wait output and its timed_out contract: wait still wakes by kind alone and is not changed.
@task_item n=10 part=not_needed
Absences of a web, graphical or touch frontend and of internationalization: these do not bear on a log reading.
