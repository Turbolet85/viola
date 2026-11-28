@task_prose part=session
The session shortened the fleet console's key line, the one line that names every console binding, from 98 to 79 columns so it draws whole at the 80x24 floor. The line now reads: q quit, jk, l last, p pause, r rel, f focus, v rev, s send, m sw, a ans, o open.
It added a unit test that pins the key line inside the 80-column floor, and it renamed the console's run case so the 80x24 run now asserts the whole key line is drawn.
It added the after phase to the test-only reboot-restore rig (R4b). Its rehearsal plants, ends and restores a fleet over the fakes. Its live arm reads the real fleet read-only and refuses as its first act without a grant, then refuses on a locked desktop. It prints a words-and-counts verdict line: live, placed, parents-first order and gone.
It measured that the rig's gone count sees only stale board items, because the board omits gone instances. An instance that viola up left unrestored therefore appears nowhere in the reading. Nothing was retired, and no dependency, schema or CLI verb changed.
@task_file n=1 path=src/human/console.rs
what: edited - the fleet console's key line, the fixed ASCII line naming every console key binding, and its unit test for the 80-column floor
@task_file n=2 path=src/console/mod.rs
what: edited - the fleet console view and run loop that draws the frame (board rows, editing line, key line) and quits restored on q, with its 80x24 run case renamed
@task_file n=3 path=scripts/r4-up.sh
what: edited - the test-only reboot-and-restore rig (R4a windows phase, R4b after phase) that reads the board and the window lines and prints a verdict line; no agent-run verb and no part of the CLI surface
@task_item n=1 part=touches
Fleet console keys contracts (q, answer, confirm, editing line, unbound keys): the words that label each binding on the key line changed to short forms (rel, rev, sw, ans). The bindings themselves did not change. Any row that quotes the key line's words or its labels is now stale.
@task_item n=2 part=touches
Fleet console view contracts (line cut, caption row, editing line width, more line): the key line is now drawn whole at the 80-column floor instead of being cut. A row on how a console line is cut at the terminal width bears on the key line's new fit.
@task_item n=3 part=touches
Any row holding the console frame's floor (80x24) or the key line's width as a value: the key line's width moved from 98 to 79 columns and is now pinned inside the 80-column floor.
@task_item n=4 part=touches
Fleet console governed by no verb-output rule: the key line is the console's own text, not verb output. Its fit is a console rule, not a CLI table rule.
@task_item n=5 part=touches
Lines never wrapped, and no hardcoded widths or wrapping: the key line now fits the floor without wrapping or cutting. Its width is fixed by its literal and is not read from COLUMNS.
@task_item n=6 part=touches
ASCII-only CLI and human output: the new key line is plain ASCII with no glyph or colour, and it stays inside that rule.
@task_item n=7 part=touches
viola up outcome words (live, not-live) and viola up output line order (parents first): the R4b rig reads the board's live names and the parents-first order after viola up restores a fleet. A row on up's restore order or its outcome words is what that rig measures.
@task_item n=8 part=touches
viola list board STATUS and the stale strip dimmed, never deleted: the R4b measurement shows the board omits gone instances and shows stale items only, so a never-restored instance does not appear on the board. A row on what the board shows for a gone or stale instance is the premise of that finding.
@task_item n=9 part=touches
Placement words (placed, unplaced, window-unseen): the R4b verdict counts placed windows against windows expected (placed=p/w). A row on the placement word placed is what that count reads.
@task_fact n=1 slug=surface-console
fact: The fleet console's key line names every binding in short words within 79 columns, so it draws whole, never cut, at the 80x24 console floor.
@task_item n=1 part=untouched
Brand identity, colour palette, typography, spacing and iconography rows: no colour token, glyph, font or column spacing changed.
@task_item n=2 part=untouched
CLI exit codes, exit 21 causes, refusal hints, fixed refusal pairs and the CLI stderr line forms: no verb's refusal, hint or exit code changed.
@task_item n=3 part=untouched
viola run, revive, verify, wait, last, send, link and unlink output contracts, and the revive and verify refusal lists: none of these verbs changed.
@task_item n=4 part=untouched
Wrapper fault detail, wrapper socket, peer reply screening and log detail codes: the wrapper and its socket are unchanged.
@task_item n=5 part=untouched
Web-page surface and rendered-page absences, the console adopt absence, and the command names: no surface, verb or name was added or freed.
@task_item n=6 part=untouched
The self-validation protocol and anti-pattern rows on spinners, status dots, shimmer and optimistic send confirmation: nothing animated or confirmed changed.
