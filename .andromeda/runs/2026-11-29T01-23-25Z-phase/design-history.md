@history_item n=1 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Surface: cli, 1 row, amd-xbovwxqy) — added `contract/viola-up-outcome/not-taken`. The added text includes "a named instance whose heartbeat is not older than the boot". The reason given: the proposer's wording left out the named instance whose heartbeat is of this boot, and the selection rule also reads that instance as not-taken. F8 makes exactly this clause false: a named `up` takes any gone instance. So this is the row the chunk rewords at its wrap. Only the "name the scan did not find" half stays.

@history_item n=2 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Surface: cli, 6 rows 1 of 2, amd-ybx4pz4y) — added `contract/cli-verb-output/up`, `contract/viola-up-outcome/live` and `name/command/up`. Reworded `decision/list-is-the-board` so that `up` acts on the whole fleet or on the instances it names. This sets the line and `--json` document forms that a named `up` must keep. The named versus unnamed split F8 draws rests on this "instances it names" clause.

@history_item n=3 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Surface: cli, 9 rows 2 of 2, amd-c77zejnh) — added the other closed outcome words (`stale-heartbeat`, `would-open`, `already-live`, `no-session`, `cwd-missing`, `session-live`, `not-live`), plus `contract/viola-up-output/line-order` and `contract/viola-up-output/dry-run`. The nine-word set is closed: a named gone instance ended this boot must now read `live` (or a revive refusal word) where it read `not-taken`. No new word may be added. The unnamed rule's lines and line order must stay as they are, and `--dry-run` must still print `would-open` lines (F7's dry run counts `gone` through it).

@history_item n=4 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Surface: cli, 4 rows 1 of 2, amd-veadijwm) — added `contract/fixed-refusal-pairs/boot-time-unread`, and put `up` on the `strict-modes-failed` list and the fixed `unable:` form lists. The unnamed rule needs the boot time. F8 must decide whether a named `up` still reads it and refuses `boot-time-unread` when it cannot, or skips that read. The current row says `up` selects nothing in that case.

@history_item n=5 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** (ratified: the five 2026-11-24-viola-up entries, amd-rt2dc2ig, amd-szfmyrwo, amd-wyhxwlnw, amd-vn2gqrbv, amd-psrmquly) — the PROVISIONAL marks on every `viola up` row, `not-taken` included, became the operator's own word. So F8's rewording of `not-taken` changes a ratified row. It lands at this chunk's wrap on his relayed F8 answer, not as a delegate edit.

@history_item n=6 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (a stale holder's own code, amd-naaf5x6y) — gave a stale holder its own printed and logged code, `stale-heartbeat`, apart from `already-live`. `up`'s outcome word `stale-heartbeat` ("reads stale and is not re-opened") reuses this code. A named `up` that takes any gone instance must still leave a stale (not gone) instance as `stale-heartbeat`.

@history_item n=7 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (Surface: console, 3 rows, amd-fn2yioas) — created the Surface: console area with `contract/fleet-console-keys/q`, `contract/fleet-console-keys/ctrl-c` and `contract/fleet-console-keys/unbound`, the console's closed key contract. F2's below-floor rule (only `q`, Ctrl-C and a resize act) narrows these key rows. "every other key is read and dropped" must fit the unbound row's wording, or be stated next to it.

@history_item n=8 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (Surface: cli, 5 rows, amd-mb3wr7pe) — added `console` to `--help`'s board row and `decision/list-is-the-board`. It also added the console's exit-1 refusals (`no-terminal`, `home-refused`) to the fixed `unable:` form list. This is background for the list-is-the-board row this chunk rests on. The console's own refusals are not moved here.

@history_item n=9 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (Surface: console, 5 rows, amd-yb6kouuh) — added `contract/fleet-console-view/line-cut` and `contract/fleet-console-view/more-line`, among others. Their stated reason: the console cuts its lines by its own rule (his F4), and a fleet past its rows ends in a more line. These are the view rules a kept prompt is drawn under again once the frame fits the 80x24 floor again.

@history_item n=10 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (Surface: cli, `decision/fleet-console-not-verb-output`, amd-ht2svdd6 and amd-d2bpl2fy) — reworded the row: the console (`viola console`) is its own surface, governed by no verb-output rule. So the floor and redraw behaviour belongs to Surface: console and layout-templates (`decision/console-frame-floor`), not to the CLI verb-output rules.

@history_item n=11 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Typography, amd-sc3gyukb) — gave `decision/cli-ascii-only` its exception: the fleet console's editing line echoes the typed text as typed, UTF-8 included, with controls escaped (his Q9). The editing line's text is what F2 keeps across the stretch below the floor. It must come back with that exception's echo intact.

@history_item n=12 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Surface: cli, 4 rows, amd-3naefbik) — added the same UTF-8 exception to `decision/ascii-only-human-output`. Gave `decision/no-interactive-prompt-or-pager` its exception: the console takes a selection, a confirm, an answer prompt and one editing line. Reworded `decision/list-is-the-board`: the console acts only through child CLI verbs. These are the prompt modes F2 keeps open below the floor. `v` acts through `viola up <name> --json` as a child, which is why F8 reaches the console.

@history_item n=13 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Surface: console, 5 rows 1 of 3, amd-gkfthrax) — added `decision/console-actions-run-cli-verbs` and `contract/fleet-console-view/selection`. Reworded `contract/fleet-console-keys/unbound` ("binds to nothing in its mode") and `contract/fleet-console-keys/ctrl-c` (exit 0 from every mode). These are the key and mode rows F2 narrows below the floor. Moving the selection with `j` and `k` below the floor is now dropped (`console_scroll_follows_the_selection` at 80x5). Ctrl-C from every mode must still hold there.

@history_item n=14 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Surface: console, 6 rows 2 of 3, amd-uxfgkiif) — added `contract/fleet-console-keys/confirm`, `contract/fleet-console-keys/editing-line`, `contract/fleet-console-view/editing-line-width`, `contract/fleet-console-keys/answer`, `contract/fleet-console-keys/question` and `decision/console-result-rows-are-verb-output`. These state the confirm, the answer prompt and the editing line, with its Enter/Escape and width rule, that F2 keeps as they were across the stretch below the floor. `v`'s revive confirm is the path the F8 PTY case drives.

@history_item n=15 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Surface: console, 3 rows 3 of 3, amd-23kujzrv) — added `decision/console-one-action-at-a-time`, `absence/console-adopt` and `contract/fleet-console-view/above-line`. A running child's line and busy keys must stay coherent when the frame drops below the floor and comes back. `v` stays a revive through `up`, with no adopt action.

@history_item n=16 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Surface: cli, `decision/one-progress-pattern` and `decision/step-counter-only-progress-pattern`, amd-nfmewdwc, amd-txj4pwbm and amd-jmpsbias) — the console's static running line, drawn while an action child runs, became the named exception to the one-progress-pattern rules, still provisional. A running line below the floor must not turn into a second, live-redrawing pattern.

@history_item n=17 marker=2026-11-28-fleet-a11y-verification
**2026-11-28-fleet-a11y-verification** (Surface: console, 5 rows 1 of 2, amd-3f2mjg6e) — narrowed `contract/fleet-console-keys/q` to "from the list" (his F1, provisional on the delegate's card confirm). Widened `contract/fleet-console-keys/unbound`: every action key but `v` on a gone row is ignored. Widened `contract/fleet-console-view/selection` to cover gone rows. Changed `contract/fleet-console-keys/question` to pause then focus. Gave `decision/console-one-action-at-a-time` its guard. This is the same entry's fork batch F2, F7 and F8 come from. F2 must square "`q` acts below the floor" with `q` quitting only from the list while a prompt is kept. Only `v` on a gone row reaches F8's named `up`.

@history_item n=18 marker=2026-11-28-fleet-a11y-verification
**2026-11-28-fleet-a11y-verification** (Surface: console, 1 row 2 of 2, amd-waixoeni) — added `contract/fleet-console-view/gone-row`, the gone row with its fixed cells, which `v` revives. F8 lets `v` on a gone row ended this boot revive it, and `console_revive_reaches_an_ended_instance` drops its back-dated heartbeat. This is the console row whose promise F8 makes true, where that entry's Part A deviation 2 measured `not-taken`.

@history_item n=19 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** (the colour layer and the width cut, amd-dw5o7rze) — made the width stdout's own size by `viola_pty::host_size()`, with `COLUMNS` never read and a piped stdout having no width (the `decision/columns-never-read` row; ratified 2026-10-20). F2's resize and the size read ahead of the press in `run` must come only from the terminal, never from `COLUMNS`.

@history_item n=20 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the cli width read by TIOCGWINSZ alone, amd-mutrsnzo) — `host_size()` is a `TIOCGWINSZ` ioctl only; the Windows `GetConsoleScreenBufferInfo` arm was removed. The floor check that F2 keys on reads its size through this path alone.

@history_item n=21 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (exit 2's fixed stderr lines, amd-k65k5y2q) — gave `decision/json-one-document-on-stdout` its exception: an oversize `answer` and an unusable `send` exit 2 with a fixed stderr line and no document. Under `--json` everything else is one stdout document. A named `viola up <name> --json`, run by `v` as a child, must keep printing its one `{"v":1,"ok":{"instances":[…]}}` document whatever F8 selects.

@history_item n=22 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (the `--json` failures the witness drives, amd-skxu24vm) — the origin of `decision/json-failure-documents-clean`: every CLI `--json` failure prints one document, exits its literal code, leaves stderr empty, and holds no ESC, path or upstream text (guard `tests/cli_error_bodies.rs`). `up`'s named failure paths (`not-taken`, exit 1) stay under this guard.

@history_item n=23 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (exit 21's document names its cause, amd-qvu57cdd) — reworded the Streams line behind `decision/no-hint-under-json`: no `hint:` under `--json`, the typed fields and their `detail` being the whole answer. A named `up --json` adds no hint line under F8.

@history_item n=24 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (Surface: cli, 1 row, amd-dkn423wu) — added `decision/permission-request-question-held`: a PermissionRequest question is held as a pending dialog that `viola answer` answers. A human key, an expired hold or an unverified CLI leaves it to the human. The console's answer prompt (`a`) rests on this. F2 keeps that prompt open across the stretch below the floor.

@history_item n=25 marker=2026-11-08T20-32-52-wrap
**2026-11-08T20-32-52-wrap** (version census 0.2.0, brand, surface and bans scoped to the CLI, amd-iq2x6bhq) — scoped "no interactive prompt, no TUI mode and no pager" to a verb's output (C-183), and the live-redraw ban to verb output. The fleet console inherits the CLI's design direction and takes its own redraw rules. That is why the console may redraw a kept prompt once the frame fits again.
