@task_prose part=session
Every session now has its workspace in its record however it started: a plain viola run, a hand viola revive and viola adopt make one read-only compositor read at start and record the terminal window they find, placement unplaced, origin agent under a wrapped session's own name else cli.
That read asks the compositor for its window list alone, matches only the nearest of at most 8 ancestor pids, moves nothing, polls nothing and puts no address, pid or workspace on any output or process-log line.
A start that reads its window appends one existing-kind window line after launch; a start that reads nothing writes no line and keeps the window of a real recovered snapshot, never one from a replay.
viola up now returns a hand-started root to the workspace its start recorded, with one move, and the R4b rehearsal counts every live instance in its placed figure (was only those with an earlier window line).
No new verb, flag, env var, output line, outcome word, placement word, exit code or refusal; test starts now see a stand-in compositor first on their PATH, held by a new census.
@task_file n=1 path=src/run/window.rs
what: the start's window step and the new read-only start read of its own terminal window (the ancestry bound of 8, the unplaced record)
@task_file n=2 path=src/cmd/run.rs
what: the shared start of viola run, revive and adopt; it now chooses the start's window record and whether a window line is written
@task_file n=3 path=src/cmd/run/test_cases.rs
what: unit cases of the start's first snapshot and its window record and line
@task_file n=4 path=src/cmd/revive.rs
what: viola revive, which builds its start with the window read
@task_file n=5 path=src/cmd/adopt.rs
what: viola adopt, which builds its start with the window read
@task_file n=6 path=scripts/r4-up.sh
what: the R4b viola up rehearsal and live proof, its placed figure over every live instance and its stand-in move fixtures
@task_file n=7 path=crates/viola-e2e/src/harness/boot.rs
what: the agent harness session boot, its session bin now holding the stand-in compositor
@task_file n=8 path=crates/viola-e2e/src/rig/isolate.rs
what: the rig's child isolation, planting a stand-in compositor first on a rehearsal child's PATH
@task_file n=9 path=crates/viola-e2e/src/rig/mod.rs
what: the rig's rehearsed environment for its children
@task_file n=10 path=tests/cli_up.rs
what: integration cases of viola up, now returning a hand-started root to its start workspace
@task_file n=11 path=tests/contract_hyprland_seam.rs
what: the compositor seam contract tests and the new census of every PATH reader in the tests planting a stand-in compositor
@task_file n=12 path=tests/cli_revive.rs
what: integration cases of viola revive, a hand revive now reading its window and moving nothing
@task_file n=13 path=tests/cli_focus.rs
what: integration cases of viola focus, finding a hand-started session's window by ancestry
@task_file n=14 path=tests/run_cli.rs
what: integration cases of viola run's run-log lines, now with the compositor probe pair
@task_file n=15 path=tests/contract_diag_schema.rs
what: the diagnostic log schema check over lines from real runs
@task_file n=16 path=tests/support/fake.rs
what: test support for the fake agent, now the shared stand-in compositor
@task_file n=17 path=tests/support/home.rs
what: test support for a scratch home and the PATH it gives a child
@task_file n=18 path=tests/support/outer_pty.rs
what: test support for an outer terminal spawn, now with the stand-in compositor first on PATH
@task_file n=19 path=tests/support/tied.rs
what: test support for a tied viola child, now with the stand-in compositor first on PATH
@task_item n=1 part=touches
contract/placement-word/unplaced: its meaning widens to also cover a start that read its own window and moved none, beside a start where no workspace was asked.
@task_item n=2 part=touches
contract/origin-word/agent and contract/origin-word/cli: the origin word is now also set on a start with no window step, agent under a parsed own wrapped-session name, else cli.
@task_item n=3 part=touches
contract/viola-up-outcome/live and contract/cli-verb-output/up: viola up now returns a hand-started root to its start workspace and reads it as live with placed, one move; a later start that reads nothing keeps that workspace.
@task_item n=4 part=touches
contract/placement-word/placed: a hand-started root restored by viola up now reaches placed from the window its start read.
@task_item n=5 part=touches
contract/viola-up-output/line-order and contract/viola-up-outcome/not-live: check they still hold now that every live instance, hand-started ones included, has a recorded workspace for up to move it to.
@task_item n=6 part=touches
contract/viola-revive-output/after-child-start and contract/viola-run-output/child-started: a hand revive, a plain run and adopt now make one compositor read before the child's spawn and print nothing for it; the visible output is unchanged.
@task_item n=7 part=touches
contract/placement-word/window-unseen and contract/placement-word/unreachable: no placement word was added; a start that reads nothing has no placement word (nothing-read is a span outcome only), and an unreachable move stays as it was.
@task_item n=8 part=touches
contract/viola-focus-exit-1-codes/window-not-found: focus of a hand-started session still finds its window by ancestry; its case now runs against a stand-in compositor.
@task_item n=9 part=touches
decision/no-spinner, decision/one-progress-pattern and decision/no-spinners-in-verb-output: the start read is one compositor read under the seam's 5 s deadline with no poll and no wait shown, so they hold.
@task_item n=10 part=touches
decision/start-refusals-show-no-path-or-pid and decision/no-internals-in-errors: the start read puts no window address, pid or workspace on any line; they hold.
@task_item n=11 part=touches
decision/run-prints-nothing-while-wrapped: a wrapped start now also makes the read, origin agent, and still prints nothing.
@task_item n=12 part=touches
name/command/revive, name/command/run, name/command/up: no verb name taken or freed; adopt shares the same start.
@task_fact n=1 slug=surface-cli
fact: viola up returns a hand-started root (a plain viola run, a hand viola revive or viola adopt) to the workspace its start read, because every start records its terminal's workspace once at start and that record stands until its next start.
@task_item n=1 part=untouched
Brand identity, colour palette, typography, spacing, iconography and the fleet console surface: no glyph, colour, column, key or view changed.
@task_item n=2 part=untouched
viola list board and table rows: no column, status word, width or skip count moved.
@task_item n=3 part=untouched
Send readback, the readback box and viola send mirror rows: no send path changed.
@task_item n=4 part=untouched
viola verify output and refusals, the auto-verify line and CLI verification state: no verify step or line changed.
@task_item n=5 part=untouched
CLI exit codes, exit 21 causes, refusal hints, strict-modes refusals and the run, revive and adopt refusal rows: no code, cause or refusal added or moved.
@task_item n=6 part=untouched
viola link and unlink, viola wait, viola last, wrapper fault detail and peer reply screening: none reached.
@task_item n=7 part=untouched
The web-spa and rendered-page absences and the self-validation protocol: still hold, no page added.
