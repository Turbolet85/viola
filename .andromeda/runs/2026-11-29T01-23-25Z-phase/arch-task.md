@task_prose part=chunk
Changes the fleet console's key handling below its 80x24 floor: only q, Ctrl-C and a resize act, every other key is read and dropped, and an open prompt is kept and drawn again as it was once the frame fits.
Changes the up verb's selection rule: a named viola up takes any gone instance whatever its heartbeat; the unnamed viola up stays exactly as it is, and a name the scan does not hold still reads not-taken.
So the console's revive key on a gone row ended this boot now revives it; the console and up tests change to match, and a case pins the unnamed up leaving out an instance ended this boot.
Builds no R4b code: the R4b after arm's one dry run already stands; the live arm stays unfired and its rehearsal and grant-refusal probe are re-run green.
Claims no capability.
@task_file n=1 path=src/console/mod.rs mark=edits
what: the terminal fleet console's state and run loop, its key dispatch and the size read ahead of each press — edits: State::press_read, State::press, the loop's size read in run
@task_file n=2 path=src/cmd/up.rs mark=edits
what: the up verb, its selection of which gone instances to re-open — edits: pick (its named arm, its one caller select)
@task_file n=3 path=tests/tui_console.rs mark=edits
what: the fleet console's PTY tests over the fake agent — edits: console_revive_reaches_an_ended_instance, console_scroll_follows_the_selection, the new floor-key cases
@task_file n=4 path=tests/cli_up.rs mark=edits
what: the up verb's CLI tests over the fake agent — edits: up_leaves_out_an_instance_ended_on_purpose_or_this_boot, the new case pinning the unnamed up
@task_file n=5 path=scripts/r4-up.sh mark=re-reads
what: the R4b up rehearsal script's after arms — its rehearsal and its grant-refusal probe, re-run green with the live arm unfired
@task_item n=1 part=needs
The up selection rule changes: up re-opens only instances gone before the boot for the unnamed form, while a named up takes any gone instance whatever its heartbeat, ended on purpose or ended this boot included.
@task_item n=2 part=needs
The unnamed up after a reboot keeps its rule exactly: an instance with a heartbeat before the boot and no end after its newest start; an instance ended this boot stays left out, pinned by a test case.
@task_item n=3 part=needs
The up CLI verb's outcome for a named instance: a gone instance under that name is taken; a name the scan does not hold still reads not-taken, with its exit code and --json document unchanged.
@task_item n=4 part=needs
Session liveness gone, heartbeat and boot time as the up selection reads them: the named arm no longer requires a heartbeat before the boot.
@task_item n=5 part=needs
up writes no state of its own: the named arm's change selects differently and writes nothing new.
@task_item n=6 part=needs
The terminal fleet console below its 80x24 floor acts only on q, Ctrl-C and a resize; every other key is read and dropped, never queued to act once the frame fits.
@task_item n=7 part=needs
The console keeps an open prompt (a confirm, the answer prompt, the editing line with its text) across the stretch below the floor, in the mode the loop already keeps across a resize, and draws it again as it was once the frame fits.
@task_item n=8 part=needs
The console's revive key on a gone row runs viola up with the instance's name and --json; with the named rule a row ended this boot is revived, so the console revive test drops its back-dated heartbeat.
@task_item n=9 part=needs
Revive resumes a gone instance in place through the start path, resuming the newest logged session id whatever the log's end, as the named up reaches it.
@task_item n=10 part=needs
The console scroll test that ran below the floor moving the selection with j and k changes, since those keys are now dropped there; the floor-key cases are new.
@task_item n=11 part=needs
Every test start runs under a test-owned viola home and the test-scoped PATH against the fake agent only; no live claude, no real terminal key, nothing read of the operator's real homes.
@task_item n=12 part=needs
No live start, no window dispatched to the compositor, no live arm of any rehearsal script fired; the R4b live arm keeps its grant refusal as its first act and stays unfired.
@task_item n=13 part=needs
The local pre-push gate and coverage floors are read at this chunk's pre-push, with the watch on the coverage merge refusing a truncated fake-agent profile.
@task_standing n=1
convention: each new test runs in its own test-owned viola home
home: established-decisions
@task_standing n=2
convention: each new test runs against the fake agent, never a live claude
home: ci-cd-approach
@task_standing n=3
convention: each new test's home is cleaned by its owner and its evidence survives a killed test; its waits share the one bound
home: occupied-resources
@task_standing n=4
convention: an OS-gated new test names its reason
home: cross-cutting-patterns
@task_standing n=5
convention: new test snapshots run in check mode only
home: project-directory-structure
@task_standing n=6
convention: new code and tests pass formatting and clippy with warnings denied, with no print macros
home: build-system
@task_item n=1 part=not_needed
MCP server and MCP tool rows: the chunk changes no MCP tool or its results.
@task_item n=2 part=not_needed
Wrapper channel frames, methods, params and fault codes: nothing of the channel protocol changes.
@task_item n=3 part=not_needed
Hook tiers, hook contracts, hook output and the hook to kind map: no hook changes.
@task_item n=4 part=not_needed
Send, paste, readiness gate and wheel rows: the chunk sends nothing and moves no wheel.
@task_item n=5 part=not_needed
viola verify, ledger stamps and the capability ledger rows: the chunk claims no capability and verifies no CLI version.
@task_item n=6 part=not_needed
Plugin install, pinned exe copy and embedded plugin rows: no start path or install change.
@task_item n=7 part=not_needed
Release, dist and fuzz workspace rows: nothing released or fuzzed.
@task_item n=8 part=not_needed
config.json keys and configuration precedence: no configuration value is added or read anew.
@task_item n=9 part=not_needed
The adopt, switch, link, unlink, focus, open, pause and release verbs: none of them changes.
