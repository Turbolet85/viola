@task_prose part=session
The session shortened the terminal fleet console's key line, its one line of key bindings, from 98 to 79 columns, so every binding shows whole at the console's 80x24 floor; a new unit test pins the line under 80 columns and a console run test was renamed to assert the whole line draws at 80 columns.
It added an after phase to the R4 reboot-reading rig, a test-only script: a live arm that reads the operator's real fleet read-only (the board and the window lines) only with an explicit grant, refusing first without it and refusing on a locked desktop, and a rehearsal that plants a fleet under a test-owned home, ends it and restores it through up.
The after verdict prints words and counts only: live count, placed over with-window, parents-first or child-first order, and a gone count.
It measured that the board omits gone instances, so the rig's gone count sees stale items only and an instance up never restored appears nowhere: a false green; a fix reading the names under the home's instances folder against the board's live names is owed to the next chunk.
No product behaviour, wire contract, dependency, config, CI step or crate changed; the live arm was never fired and the reboot reading stays gated.
@task_file n=1 path=src/human/console.rs
what: edited — the fleet console's human-side key line constant, the one line of key bindings the console draws, and its unit tests
@task_file n=2 path=src/console/mod.rs
what: edited — the terminal fleet console, its draw of the frame and the key line, and its run tests at the 80x24 floor
@task_file n=3 path=scripts/r4-up.sh
what: edited — the test-only R4 rig for the reboot reading of up and window reopen, its windows and after phases, live arm and rehearsal
@task_item n=1 part=touches
The terminal fleet console as the one view: its key line now reads q quit, jk, l last, p pause, r rel, f focus, v rev, s send, m sw, a ans, o open, at 79 columns; any row stating the key line's words or width is touched.
@task_item n=2 part=touches
unicode-width for terminal column widths: the key line's width is what the new 80-column test measures; the dependency itself is unchanged.
@task_item n=3 part=touches
The console's 80x24 floor, wherever a row holds it as a bound: the key line now fits it whole, which it did not at 98 columns.
@task_item n=4 part=touches
list payload liveness and session liveness gone: gone instances are omitted from the board; the rig's gone count misread that, counting stale items only, so a row stating the omission is the premise the session measured against (true, unchanged).
@task_item n=5 part=touches
up re-opens parents before children and up re-opens only instances gone before the boot: the rig's after verdict reads parents-first order and placed windows as the proof of these rules on a real reboot, still unproven live.
@task_item n=6 part=touches
Window features target Hyprland: the rig's live arm reads hyprctl locked as a precondition and the window lines; a locked desktop is refused.
@task_item n=7 part=touches
Real claude CLI only locally and no live claude in CI: the rig's live arm runs only on the operator's host with an explicit grant, and the rehearsal runs on the fake agent under a test-owned home.
@task_item n=8 part=touches
Each test in its own viola home and harness variables never read by viola: the rig reads no environment variable beyond PATH and HOME and rehearses under a test-owned home and a test-scoped PATH.
@task_item n=9 part=touches
Logged session id on the child's command line and session-start event data: the owed next step has the rig read each live instance's two newest session-start lines to confirm the resume on the logged id, printing no id characters; nothing of it is built here.
@task_item n=10 part=touches
The project intent overview says the terminal fleet console is planned, not built; the console exists and this session changed its key line, so that overview line may read stale.
@task_item n=1 part=untouched
Channel protocol, wrapper channel frames, methods, fault codes and the JSON-RPC framing: no frame, method or code changed.
@task_item n=2 part=untouched
MCP tools, MCP results and the stdio server: nothing changed.
@task_item n=3 part=untouched
Hook tiers, hook contract, hook to kind map and hook diagnostics: nothing changed.
@task_item n=4 part=untouched
CLI exit codes, refusal details, revive, verify and up exit documents: no code or document changed; up itself was not edited.
@task_item n=5 part=untouched
Instance snapshot, events log, ledger stamps, config.json and the diagnostics files: no field, format or writer changed.
@task_item n=6 part=untouched
Stack, dependency policy, crate dependency direction, build system and CI approach: no crate, pin, feature, lint or workflow changed.
@task_item n=7 part=untouched
Wheel, send confirmation, dialog hold and paste rules: no behaviour changed; the console's actions are as before.
