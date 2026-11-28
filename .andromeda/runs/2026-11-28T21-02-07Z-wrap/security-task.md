@task_prose part=session
The session shortened the fleet console's key line, the bindings line drawn at the bottom of viola console, from 98 to 79 columns so every binding shows at the 80x24 floor, with a unit test pinning it and an 80-column run test renamed.
It added an after phase to the R4 live rig test script: a rehearsal that plants, ends and restores a fake fleet over a test-owned home and PATH, and a live arm that reads the operator's real fleet read-only after his reboot.
The live arm refuses r4b-not-granted as its first act without --granted, refuses locked on a locked desktop before any home read, and reads only the board and the window lines; it reads no env var beyond PATH and HOME.
Its verdict line holds words and counts only (live, placed, order, gone) and prints no name, address, pid, workspace number or path; new refusal words no-jq and no-home stand beside r4b-not-granted, root-present, no-hyprctl and locked.
It measured that the rig's gone count sees stale items only, since the board omits gone instances, so an instance never restored reads a false green; the live arm stays unfired and gated on the operator's own reading.
No dependency, schema, config, channel method, CI step or product refusal moved.
@task_file n=1 path=src/human/console.rs
what: edited — the console's human-facing text, the key line constant naming every console binding (q quit, move, last, pause, release, focus, revive, send, switch, answer, open), and its unit test of the 80-column floor
@task_file n=2 path=src/console/mod.rs
what: edited — viola console, the fleet console's run loop and frame draw over the board; only a test renamed to the whole key line drawn at 80 columns
@task_file n=3 path=scripts/r4-up.sh
what: edited — the R4 live rig, a test-only script that plants, ends and restores a fleet and reads the board and window lines; new after phase with its live arm gated on --granted and the locked check
@task_item n=1 part=touches
decision/refusals-never-block-human: the plan expected it amended with the console named as its exception (the overseer's F-R); not carried by the implement run, left to the wrap on the operator's own word.
@task_item n=2 part=touches
decision/console-diagnostics-closed-words and other console rows that speak of the key line: the key line's words and width changed (98 to 79 columns); a row stating its width or its words is stale.
@task_item n=3 part=touches
decision/console-key-reader-bounded: the bindings shown on the key line are the console's closed key set; the shown words changed, the key set did not.
@task_item n=4 part=touches
decision/console-terminal-and-home-check: the console run at the 80x24 floor is the test that now draws the whole key line.
@task_item n=5 part=touches
decision/escape-terminal-controls and decision/no-width-or-colour-override-env: the key line stays plain ASCII with no colour, and no width override was added.
@task_item n=6 part=touches
Live rig rules (decision/live-round-rig-keys-own-pty, decision/r5-adopt-script-ends-own-processes, decision/r7-place-script-closes-own-terminal): the R4 rig gains an after phase whose rehearsal ends and restores only the processes it planted and whose live arm reads the real fleet read-only.
@task_item n=7 part=touches
decision/adopt-signals-no-foreign-process and decision/test-removal-own-dirs-only: the R4 rehearsal ends only its own stand-in wrappers and works under a test-owned home.
@task_item n=8 part=touches
decision/tests-use-own-home: the R4 rehearsal runs under a test-owned home and a test-scoped PATH; the live arm takes the operator's home only with --granted.
@task_item n=9 part=touches
decision/hyprctl-read-deadline and decision/hyprland-reply-text-dropped: the R4 live arm calls hyprctl locked before any home read and refuses locked; it keeps window lines as counts only.
@task_item n=10 part=touches
decision/board-home-read-rule and decision/list-home-read-rule: the R4 live arm reads the board of a home it is handed and refuses no-home when that home is no directory.
@task_item n=11 part=touches
decision/new-env-read-needs-log-entry: the R4 rig reads no env var beyond PATH and HOME; no new env read.
@task_item n=12 part=touches
decision/refusals-hold-no-paths-pids-ids and decision/no-identity-values-in-refusals: the R4 verdict line and its refusal words hold words and counts only, no name, address, pid, workspace number, path or session id.
@task_item n=13 part=touches
decision/nothing-runs-as-root and decision/no-uid-0-launch: the R4 rig keeps its root-present refusal.
@task_fact n=1 slug=authentication-authorization
fact: The R4 live rig's after phase reads the operator's real fleet read-only, the board and the window lines only; it refuses r4b-not-granted as its first act without his --granted, and refuses locked on a locked desktop before any home read.
@task_fact n=2 slug=data-protection
fact: The R4 live rig's after-phase verdict line holds closed words and counts only (live, placed, order, gone) and prints no instance name, address, pid, workspace number or path.
@task_item n=1 part=untouched
Dependency security: no crate, pin, floor, licence or advisory rule moved; no CI step or workflow changed.
@task_item n=2 part=untouched
The channel, MCP and CLI contracts: no method, tool, frame, exit code, refusal word of the product, error code or JSON document changed.
@task_item n=3 part=untouched
Input validation of typed and pasted text, hook payloads, the frame cap and the config: no validator or bound changed.
@task_item n=4 part=untouched
Strict-modes, socket-directory and peer-euid checks and their refusal contracts: no check, order or message changed.
@task_item n=5 part=untouched
Secret management and the credential strip: no credential handling changed; the credential census read 0.
@task_item n=6 part=untouched
Verify, its probes, stamps and fixtures, the pinned binary and plugin files: not reached.
@task_item n=7 part=untouched
revive and up restore order and the board's liveness payload: not changed; the board still omits gone instances, which the rig only misread.
