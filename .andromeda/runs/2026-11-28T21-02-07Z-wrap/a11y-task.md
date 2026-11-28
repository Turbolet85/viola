@task_prose part=session
The session shortened the fleet console's key line from 98 to 79 columns, so every binding is drawn whole at the 80x24 floor: q quit  jk  l last  p pause  r rel  f focus  v rev  s send  m sw  a ans  o open.
It added a unit test pinning that key line under 80 columns by its literal, and renamed the console's 80-column run case to say it draws the whole key line.
It added the after phase of the R4b live-reading rig, a test-only script: a rehearsal over fakes, and a live arm that refuses first without the operator's grant and on a locked desktop, never fired in this session.
It measured that the rig's gone count cannot see an instance never restored, because the board omits gone instances; that reading and the operator's released step 8 are owed to the next chunk.
No crate, dependency, schema, CI step or master row changed, and nothing was retired.
@task_file n=1 path=src/human/console.rs
what: the fleet console's fixed key line, its keyboard bindings as printed copy, and the unit test holding it inside the 80-column floor
@task_file n=2 path=src/console/mod.rs
what: the fleet console's frame draw, where the key line is drawn, and its 80x24 run test that it draws the whole key line then quits with the terminal restored
@task_file n=3 path=scripts/r4-up.sh
what: the R4 live-reading rig, a test-only script with its rehearsal and its granted live arm reading the real fleet read-only after a reboot; no product surface
@task_item n=1 part=touches
The fleet console's key line is fixed console copy whose words changed (move became jk, release rel, revive rev, switch sw, answer ans); a rule that fixed strings are pinned by literal now covers it through the new 80-column unit test.
@task_item n=2 part=touches
A rule that fixed copy comes from design: the key line's new words come from the operator's own F-K word, not a design table.
@task_item n=3 part=touches
The fleet console's no-key-trap rule: the quit binding and every other binding are now visible on the key line at the 80x24 floor, where before the line ran past 80 columns.
@task_item n=4 part=touches
The console editing line as the one interactive input: the key line now names that input's entry bindings as s send and a ans.
@task_item n=5 part=touches
The console selection carried by a gutter mark: its moving keys are now labelled jk alone on the key line.
@task_item n=6 part=touches
The rule that a11y assertions run inside the existing suites: a new console a11y unit case (every binding visible at the 80x24 floor) runs inside the nextest unit suite, with no separate a11y driver.
@task_item n=7 part=touches
The rule that live readings never gate: the R4b after phase is a live reading over the real fleet, fired only on the operator's grant, and it gates no build; its rehearsal runs over fakes only.
@task_item n=8 part=touches
The rule that human keystrokes are never blocked and refusals never block the human: the plan's expected amendment naming the fleet console as that rule's exception (F-R) was not carried and stays the wrap's on his word.
@task_item n=9 part=touches
Plain output with no colour: the key line stays plain ASCII with no SGR, so a rule that colour is only a second cue still holds over it.
@task_item n=10 part=touches
The manual keyboard pass as a supplement: the console's keyboard reach at the floor is now held by a unit case, the live reading of it still the route entry Fleet a11y verification's.
@task_fact n=1 slug=5-keyboard-navigation
fact: The fleet console's key line shows every binding whole within 80 columns at the 80x24 floor, held by a literal unit test.
@task_item n=1 part=untouched
The CLI refusal contracts (unable and hint lines, exit codes, fault bodies, --json failure documents): no refusal word, code or layout changed.
@task_item n=2 part=untouched
The viola run TUI passthrough contracts and the boundary-driver decisions: no passthrough byte, keystroke route or vt100 handling changed.
@task_item n=3 part=untouched
The viola list board rows (caption, order, colour, stale-row dim, unwrapped separator, NAME truncation): the board's output did not change.
@task_item n=4 part=untouched
The revive, link, up, switch, wait and verify output contracts, and the MCP frame tools: none of their lines or documents moved.
@task_item n=5 part=untouched
The CI integration and SLO rows (GitHub Actions workflow, gate breach, zero flakiness, coverage and doctest): no CI step changed.
@task_item n=6 part=untouched
The time-bound rows (compositor read deadline, open live wait, reap wait, window wait, dialog hold): no bound or deadline moved.
@task_item n=7 part=untouched
The scope-summary absences (internationalization, touch surface, web or graphical frontend, rendered page) and the screen-reader targets: no capability was added or removed.
