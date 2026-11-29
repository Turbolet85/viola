@task_prose part=chunk
Every start path (viola open, a plain viola run in a terminal someone else opened, revive, adopt, up, the console's o and v) records the workspace its window lives on as a window line with a placement word.
viola up after a reboot brings each instance back to its recorded workspace, a hand-started root included, instead of re-opening it where up was typed and recording placement unplaced.
The R4b rehearsal over the fakes gains the hand-started root's placement as a field it can FAIL on, so placed reads n/n only when that root came back; its FAIL side is measured first at P3.
This phase claims no capability, makes no live start, runs no real claude, opens or moves no window and dispatches nothing to the compositor; it stops at P3 with the operator's forks.
@task_file n=1 path=src/cmd/open.rs mark=edits
what: the viola open start path — edits: its window step (which window line it writes, from what read, with what placement word)
@task_file n=2 path=src/run/mod.rs mark=edits
what: the viola run start, the wrapper started in a terminal another program opened — edits: its window step, today writing no window line
@task_file n=3 path=src/cmd/revive.rs mark=edits
what: the viola revive start path — edits: its window step
@task_file n=4 path=src/cmd/adopt.rs mark=edits
what: the viola adopt start path — edits: its window step
@task_file n=5 path=src/cmd/up.rs mark=edits
what: viola up, the fleet restore after a reboot — edits: its reading of an instance's window record (none, unplaced, placed) and what it does with each, its window step
@task_file n=6 path=src/cmd/console.rs mark=edits
what: the fleet console — edits: its o and v starts' window step
@task_file n=7 path=crates/viola-hyprland/src/lib.rs
what: the Hyprland compositor seam, its closed request set of hyprctl reads
@task_file n=8 path=fixtures/hyprland/0.56.2
what: the recorded Hyprland reply fixtures for the compositor seam
@task_file n=9 path=scripts/r4-up.sh mark=edits
what: the R4b rehearsal over the fakes — edits: its placed=<p>/<w> count, gaining the hand-started root's placement as a field that can fail
@task_item n=1 part=needs
The window step of every start path: a window line written with workspace and a placed or unplaced placement word, now also from a plain viola run.
@task_item n=2 part=needs
viola up's handling of an instance's window record: none, unplaced and placed, and returning a hand-started root to its recorded workspace rather than the one up was typed on.
@task_item n=3 part=needs
The window step's wait stays bounded at 5 s, including any new compositor read a plain viola run makes for its own window.
@task_item n=4 part=needs
Each compositor read is bounded at 5 s; a new or reused hyprctl request from the run start stays inside that deadline.
@task_item n=5 part=needs
Time bounds of the window step and up's restore fall on the driver only, never on the human at the terminal.
@task_item n=6 part=needs
The viola up output instance line, as up reports each instance it restores and where it placed it.
@task_item n=7 part=needs
A plain viola run's window step writes nothing to the human's terminal: run diagnostics never reach the terminal and zero viola bytes appear in the TUI passthrough.
@task_item n=8 part=needs
The window record (address, workspace, placement, origin) stays only in the snapshot and the events log's window line, leaving only through list --json and the MCP list item.
@task_item n=9 part=needs
The R4b rehearsal's placed count fails on a hand-started root that did not come back; live readings never gate the build.
@task_item n=10 part=needs
Every test start runs under a test-owned home, the stand-in compositor and a test-scoped PATH, against fake agents only.
@task_standing n=1
convention: each new test's a11y assertions live inside the existing suites and run as nextest failures, with no separate a11y driver
home: bootstrap-phases-derive-for-route-setup-project
@task_standing n=2
convention: each new test runs in the CI test gate with no skips, no retries and zero flakiness
home: 1-a11y-scope-summary · 10-slo-invariants-a11y-budgets
@task_standing n=3
convention: each new fixed output string is pinned by its literal in a test
home: 8-cognitive-accessibility
@task_item n=1 part=not_needed
The list board's colour, SGR, dim, bold, truncation and caption rows: the chunk changes no board rendering.
@task_item n=2 part=not_needed
Human keystrokes, the wheel, send refused while typing and the closed non-editing stdin list: the chunk does not touch who holds the input.
@task_item n=3 part=not_needed
The revive --json refusal documents, start-against-holder refusals, socket-directory and strict-modes refusals: the chunk adds no refusal.
@task_item n=4 part=not_needed
viola link and unlink, plugin install, switch, wait, verify and send output rows: none of those verbs changes.
@task_item n=5 part=not_needed
MCP frame tool and hook call refusal rows: the MCP list item's window field is carried as it is, no frame tool changes.
@task_item n=6 part=not_needed
The --help group labels, usage line and served verbs: no verb is added or renamed.
@task_item n=7 part=not_needed
The screen-reader target and setup rows and the manual Orca pass: the window placement has no screen-reader surface.
@task_item n=8 part=not_needed
Dialog hold, dialog-expired, dialog amber and answer rows: dialogs are not reached.
