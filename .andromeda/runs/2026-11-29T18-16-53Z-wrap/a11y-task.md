@task_prose part=session
Every session now records its workspace however it started: a plain viola run, a hand viola revive and viola adopt make one read-only compositor clients read at start, before the child spawns, and record the window of the nearest of at most 8 ancestor pids as unplaced, with one window event line after launch.
That start read is one request under the seam's per-read 5 s deadline, with no poll and no window-step wait; it moves no window and never moves the wheel; a start that reads nothing writes no window line and keeps a real recovered snapshot's record.
viola up now returns a hand-started root to the workspace its start recorded; the R4b rehearsal counts every live instance in its placed rule and went red then green.
A start where hyprctl resolves gains one hyprctl-probe process-start and process-exit pair on its run log; nothing reaches the terminal and no address, pid or workspace goes on a process-log line.
Every test start now takes a stand-in compositor first on its PATH, so no test reaches the host's compositor; a new census closes the list of test PATH readers.
No IPC method, endpoint, event kind, env var, CLI flag, placement word, schema field or refusal was added; the operator pass and CI ran green.
@task_file n=1 path=src/run/window.rs
what: the window step and the start's compositor read: the ancestry bound, the one clients read of its own window, the run.window span
@task_file n=2 path=src/cmd/run.rs
what: viola run's start: the launch, the trust step, the first snapshot and its window record and event line, before the child is spawned into the TUI passthrough
@task_file n=3 path=src/cmd/run/test_cases.rs
what: the in-process unit cases of the run start, the first snapshot's window record and line
@task_file n=4 path=src/cmd/revive.rs
what: viola revive's start, now reaching the start read without --origin
@task_file n=5 path=src/cmd/adopt.rs
what: viola adopt's start, now reaching the start read
@task_file n=6 path=scripts/r4-up.sh
what: the R4b viola up rehearsal and live reading script, its placed rule and its stand-in reply set
@task_file n=7 path=crates/viola-e2e/src/harness/boot.rs
what: the agent-run harness session boot, its session bin now holding the stand-in compositor beside claude
@task_file n=8 path=crates/viola-e2e/src/rig/isolate.rs
what: the e2e rig's child isolation, planting a stand-in compositor first on a rehearsal child's PATH
@task_file n=9 path=crates/viola-e2e/src/rig/mod.rs
what: the e2e rig, its rehearsed environment taking the stand-in compositor while a live start keeps the host's
@task_file n=10 path=tests/cli_up.rs
what: the viola up integration suite, now proving a hand-started root is returned to its start workspace
@task_file n=11 path=tests/contract_hyprland_seam.rs
what: the Hyprland seam contract suite, now holding the census of test PATH readers planting a stand-in compositor
@task_file n=12 path=tests/cli_revive.rs
what: the viola revive integration suite, its case that a revive without --origin reads its window and moves nothing
@task_file n=13 path=tests/cli_focus.rs
what: the viola focus integration suite, focus of a hand-started session found by ancestry
@task_file n=14 path=tests/run_cli.rs
what: the viola run CLI suite pinning the run log's line shapes and counts
@task_file n=15 path=tests/contract_diag_schema.rs
what: the diagnostics schema contract suite validating run-log lines from real runs
@task_file n=16 path=tests/support/fake.rs
what: the test fake agent support, now the shared stand-in compositor
@task_file n=17 path=tests/support/home.rs
what: the test home support, its PATH builder with the stand-in compositor first
@task_file n=18 path=tests/support/outer_pty.rs
what: the outer-PTY boundary driver support for TUI passthrough tests, now giving its child the stand-in compositor on PATH
@task_file n=19 path=tests/support/tied.rs
what: the tied viola spawn helper for integration tests, now giving its child the stand-in compositor on PATH
@task_item n=1 part=touches
decision/window-wait-bound: the window step's 5 s wait still bounds only the --origin window step; the new start read runs no poll and takes no part of that wait, so the row must be read for whether it now says or implies every compositor wait at start is the window step's.
@task_item n=2 part=touches
decision/hyprctl-read-deadline: each compositor read bounded at 5 s now also bounds the one start read every plain run, hand revive and adopt makes where hyprctl resolves; its value did not move, its reach widened.
@task_item n=3 part=touches
decision/time-bounds-never-on-human and decision/time-bounds-fall-on-the-driver: a start now makes one compositor read, up to the 5 s per-read deadline, before the child is spawned into the human's terminal; indirectly through viola run's start.
@task_item n=4 part=touches
decision/no-unwarned-timeouts and absence/user-time-limit: the start read adds a bounded wait before the TUI appears with no printed line; check that no row now misstates the waits a start can hold.
@task_item n=5 part=touches
decision/run-diagnostics-off-terminal and contract/tui-passthrough/run-diagnostics: a start gains a hyprctl-probe process-start and process-exit pair on its run log and a run.window span whose outcome reads unplaced or nothing-read, all off the terminal.
@task_item n=6 part=touches
decision/zero-viola-bytes-on-the-terminal and contract/tui-passthrough/viola-terminal-bytes and contract/tui-passthrough/own-bytes: the start read writes nothing to the terminal; the rows hold over a start that now does more before the passthrough entry.
@task_item n=7 part=touches
contract/tui-passthrough/entry: the passthrough entry of viola run, revive and adopt now follows one start compositor read and a window event line when it found a window.
@task_item n=8 part=touches
decision/wheel-ignores-terminal-events and decision/human-key-takes-the-wheel: the start read moves no window and never moves the wheel; indirectly through the window component.
@task_item n=9 part=touches
contract/viola-up-output/instance-line: viola up now returns a hand-started root and prints it hand live placed, where before such a root had no recorded workspace.
@task_item n=10 part=touches
decision/paths-not-carried: no window address, pid or workspace goes on a process-log line from the start read; the ancestor chain is held in memory only.
@task_item n=11 part=touches
decision/portable-pty-outer-pty-driver and decision/tui-boundary-driver-pin: the outer-PTY boundary driver now puts a stand-in compositor first on the PATH of a child that sets none.
@task_item n=12 part=touches
decision/zero-flakiness and decision/a11y-runs-in-existing-test-suites and decision/a11y-cases-inside-coverage-suite: new start-read, first-snapshot and viola up cases sit in the existing suites, and every test start now takes a stand-in compositor so no case depends on the host's compositor.
@task_item n=13 part=touches
decision/live-readings-never-gate: the R4b rehearsal's placed rule now counts every live instance; its rehearsal still ends rehearsed, not a live reading.
@task_item n=14 part=touches
decision/screen-reader-target-tui and decision/tui-screen-reader-test-setup: Orca with foot on Hyprland; the session's terminal window on Hyprland is now recorded at every start, read-only, which a manual TUI pass meets.
@task_item n=15 part=touches
contract/viola-revive-json/start-refusal and contract/start-json-refusal/document: a revive without --origin now reaches the start read inside the same start; no refusal, code word or document was added, so the rows should hold.
@task_item n=16 part=untouched
Refusal, hint, fault and exit-code rows: no refusal, code word, hint, exit code or --json failure document was added, changed or retired.
@task_item n=17 part=untouched
Colour and SGR rows, the viola list board, its captions, stale rows and NAME truncation: no output styling or board layout moved.
@task_item n=18 part=untouched
viola --help, link and unlink, plugin install, MCP frame tools, hook calls and frame verb refusals: none of these verbs or surfaces changed.
@task_item n=19 part=untouched
Keyboard rows, the fleet console's editing line, its key labels, gutter mark and key trap: no console or keyboard input changed.
@task_item n=20 part=untouched
The absences of a web, graphical or touch frontend, of i18n and of a rendered page, the WCAG and compliance rows, the tier, the structured violation JSON and the CI workflow and gate rows: none moved.
