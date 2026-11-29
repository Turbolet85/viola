@task_prose part=chunk
Changes the fleet console's key dispatch below its 80x24 floor: only q, Ctrl-C and a resize act, every other key is read and dropped, and an open prompt (a confirm, the answer prompt, the editing line with its text) is kept and drawn again once the frame fits.
Changes viola up's selection rule: a named viola up takes any gone instance whatever its heartbeat, the unnamed viola up after a reboot stays exactly as it is, and a name the scan does not hold still reads not-taken; so the console's v on a gone row ended this boot revives it.
Builds no code for R4b's one dry run (it already stands in the live arm of the R4 up script); re-runs that arm's rehearsal and its grant-refusal probe, the live arm kept unfired.
Claims no capability; builds nothing of the other forks; adds tests over test-owned homes and fake agents only.
@task_file n=1 path=src/console/mod.rs mark=edits
what: the fleet console's state and run loop, holding its key dispatch and its kept prompt mode across a resize — edits: State::press_read, State::press, the loop's size read ahead of the press in run
@task_file n=2 path=src/cmd/up.rs mark=edits
what: viola up, the verb that selects gone instances from the board scan and revives them — edits: pick (its named arm), as called by select
@task_file n=3 path=tests/tui_console.rs mark=edits
what: the console's PTY tests over fake agents under a test-owned home — edits: console_revive_reaches_an_ended_instance, console_scroll_follows_the_selection, the new floor-key cases
@task_file n=4 path=tests/cli_up.rs mark=edits
what: viola up's CLI tests over fake agents under a test-owned home — edits: up_leaves_out_an_instance_ended_on_purpose_or_this_boot (its named and unnamed halves)
@task_file n=5 path=scripts/r4-up.sh mark=re-reads
what: the R4b after rig's rehearsal and its grant-refusal probe, re-run green; its live arm, whose grant refusal is its first act and which runs viola up --dry-run --json once, stays unfired
@task_item n=1 part=needs
The console's key reader below the floor: keys stay inside the closed key classes, and only q, Ctrl-C and a resize act; every other key is read and dropped, with no action child started and nothing appended to a prompt.
@task_item n=2 part=needs
The kept open prompt across a stretch below the floor: a confirm, the answer prompt and the editing line keep their state and text unchanged; the editing line stays inside its bound, and its typed text stays data handed to a verb only when submitted.
@task_item n=3 part=needs
The answer prompt kept below the floor still holds only the dialog kind and id it read; nothing more of the dialog is kept or drawn because of the stretch.
@task_item n=4 part=needs
viola up's selection rule changed: a named up takes any gone instance whatever its heartbeat, an instance ended this boot included; the unnamed up keeps its rule (a heartbeat before the boot and no end after the newest start); a name the scan does not hold reads the not-taken outcome.
@task_item n=5 part=needs
The name viola up takes is checked through the viola name check and validated name type before any lookup, and an instance path is built only from that validated name; an unwrapped agent name is no target.
@task_item n=6 part=needs
viola up's own checks stay ahead of the changed rule: its strict-modes check of the home and the board scan's read rule come before its log opens and before any spawn, the strict-modes refusal of viola up unchanged.
@task_item n=7 part=needs
viola up's outcome line for a named instance it cannot take (not-taken) and its --json form hold closed code words only, no path, pid or id, and human output escapes control characters.
@task_item n=8 part=needs
Indirect, through the console's v action: it runs viola up with the name and --json as a child of the console's own executable, the name passed as one argv element, never through a shell; the console reads the child's answer as closed values only.
@task_item n=9 part=needs
Indirect, through viola revive as named up now reaches it for an instance ended this boot: revive resumes the newest logged session id whatever the log's end, and its own refusals (strict modes, socket directory, start collision check of already-live and stale-heartbeat) still run before any spawn.
@task_item n=10 part=needs
Adopt-like reach stays bounded: named up acts only on instances of the user's own home's board, signals or ends no process it did not start, and starts its children in the recorded cwd only.
@task_item n=11 part=needs
console_revive_reaches_an_ended_instance drops its back-dated heartbeat and proves v revives a gone row ended this boot; console_scroll_follows_the_selection is reworked since j and k at 80x5 are now dropped; new floor-key cases prove q, Ctrl-C and a resize act below the floor, other keys drop, and an open prompt is redrawn as it was.
@task_item n=12 part=needs
up_leaves_out_an_instance_ended_on_purpose_or_this_boot flips its named half (a named instance killed this boot is now taken) and keeps its unnamed half pinning the unnamed rule; a case pins the unnamed up leaving out an instance ended this boot.
@task_item n=13 part=needs
Every test start runs under a test-owned home and the test-scoped PATH, against fake agents only, with no real claude; test seams stay under the fake-agent feature and compiled out of release.
@task_item n=14 part=needs
No live arm of any rig script is fired; no live start, no window opened, moved, focused or closed, nothing dispatched to the compositor, no key to a real terminal, nothing sent to a real instance, nothing read of the user's real Claude home or viola home.
@task_item n=15 part=needs
R4b's after rig re-run: its rehearsal and its grant-refusal probe stay green; the grant refusal remains the live arm's first act ahead of its one viola up --dry-run --json over the home it reads.
@task_item n=16 part=needs
The pre-push gate is read at this entry's pre-push for the watched coverage merge refusing a truncated fake-agent profile; its children launch with a hermetic, empty environment and it installs nothing.
@task_item n=17 part=needs
The chunk claims no capability and no control is switched off by it: no new config key, environment read or flag reaches the floor rule or the up selection rule.
@task_standing n=1
convention: each new test runs under its own test-owned home, never the user's real home
home: secret-management
@task_standing n=2
convention: each new test seam stays only under the fake-agent feature
home: security-anti-patterns
@task_standing n=3
convention: each new test's teardown removes only the directories that test created, following only a safe linked base
home: security-anti-patterns-never-do-these
@task_standing n=4
convention: each new test home is kept out of git, and no secret or local home is committed
home: bootstrap-phases
@task_item n=1 part=not_needed
The MCP server and its tools, tool inputs, stdin line cap and isError results: the chunk changes no MCP tool.
@task_item n=2 part=not_needed
The wrapper channel's methods, frames, error codes and peer euid checks: the chunk adds no channel method or frame and changes no client or server seam.
@task_item n=3 part=not_needed
The hook contract, its stdin, decisions and capture arm: the chunk touches no hook path.
@task_item n=4 part=not_needed
viola send, answer and the paste text character set, bracketed paste and send refusals: the chunk sends no text to an instance.
@task_item n=5 part=not_needed
viola verify, its stamps, probes, fixture refusal codes and real-CLI runs: the chunk runs no verify and records no fixture.
@task_item n=6 part=not_needed
The live rigs' arms and their keep rules (HB, KR, MB, MCP, SF, wake, context, credentials copy): none is built or fired here.
@task_item n=7 part=not_needed
Window placement, focus, open and the Hyprland recorder: the chunk acts on no window.
@task_item n=8 part=not_needed
Pinned binary placement, re-hash and plugin file rewriting, plugin install and the marketplace tree: unchanged by this chunk.
@task_item n=9 part=not_needed
Release, signing, self-update, dist attestations and the release workflow: the chunk has no release stage.
@task_item n=10 part=not_needed
Event log rotation and growth, diagnostics levels and config.json keys: the chunk adds no log line and no config value.
@task_item n=11 part=not_needed
Link and unlink, pause and release, and the switch method: the chunk touches none of them.
@task_item n=12 part=not_needed
Absences of the web stack (database, file upload, webhook, websocket, hosting, accounts, remote access, network listener): nothing of them is added.
