@history_item n=1 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — (the `cli` catch site's `internal-error` document; the revive post-preflight gap) the catch site prints `{"v":1,"error":"internal-error","detail":null}` on stdout under `--json` in place of `error: internal error`, and `viola revive --json`'s shared start refusals print one exit-1 document (`internal-error` for a program not found or a start error, whose chain the catch site still logs), while a `pump_child` error prints none. This is where contract/cli-internal-error/json and contract/run-revive-start-json/internal-error come from. The done test's «zero unlogged panics across the fleet verbs and console» reads this one catch site.

@history_item n=2 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — (Surface: cli, 3 rows and 2 rows) + contract/cli-verbs/adopt and the `setup:` row; − contract/cli-catch-site/internal-error, because adopt's start is a silent role at the catch site, like the revive start, and the promise stands under contract/cli-internal-error/human and /json. Trap for the panic read: the adopt and revive starts print nothing at the catch site, so the chunk has to read their panics from the logs, not from the terminal.

@history_item n=3 marker=2026-11-28-fleet-a11y-verification
**2026-11-28-fleet-a11y-verification** — (Surface: cli, 1 row) ~ contract/cli-verbs/console: a hangup of the console's terminal ends it by SIGHUP with no exit line, a limit the operator chose to keep (F3). (Surface: console) + decision/console-board-read-off-loop; ~ decision/console-redraw-on-change, off the key loop. This bears on cry-sh2hk5wm: a `viola` process ended by a signal mid-exit is the hypothesis for the truncated coverage profile, and the console's signal end is a recorded instance of that path. It also bounds the «zero unlogged panics» read, since a signal end leaves no exit line.

@history_item n=4 marker=2026-11-28-console-actions
**2026-11-28-console-actions** — ~ decision/board-vs-strip: the console runs the strip verbs as CLI children on its selected row. ~ decision/console-frame-floor: the key line takes the last row. + the console-own-surface exception for the editing line. cry-77isipm2's tests (`n` to a permission, `y` to a plan, the `busy` refusal while an action runs, src/console/mod.rs) test this child-running action path. The tests must work over the fakes and start no live session.

@history_item n=5 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** — + decision/permission-request-question-answerable: a PermissionRequest question with no armed dialog is a held dialog that viola answer reaches. The same wrap ratified the 2026-11-18 verify `absent` rows and the 2026-11-20 automatic-verify start output. The console's «permission answered `n`» test in cry-77isipm2 rests on this row.

@history_item n=6 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — (Surface: cli, 3+3+1 rows) + contract/cli-verbs/up (CLI-only, no MCP tool); ~ decision/board-vs-strip (up re-opens the fleet or the instances it names); ~ contract/cli-exit-codes/21 (up's board refusal prints the fixed state pair); revive's hidden `--origin`; `up` in the help's `setup:` row. cry-77isipm2's tests for up's `not-live` outcome and `boot-time-unread` refusal (src/cmd/up.rs) must hold these rows. The exit-21 row says how up's board refusal prints.

@history_item n=7 marker=2026-11-29-session-workspace-restored-by-up
**2026-11-29-session-workspace-restored-by-up** — ~ contract/cli-verbs/up: revives each instance at its recorded working directory and workspace. ~ contract/cli-verbs/adopt: reads its window once and records it unplaced. ~ contract/viola-revive/no-window. Ratified at 2026-11-30T17-16-05Z-wrap. These are the current up and adopt promises that the fleet-verb read and the new up tests are checked against.

@history_item n=8 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — ~ contract/viola-revive/usage (`--model` / `--effort`, which conflict with `--list`); + contract/run-revive-usage/pair-after-dashes (exit 2, one fixed line). Ratified at 2026-11-27T19-07-11Z-wrap. These are the fakes-level legs of v2-30. The P3 read maps each of its clauses, and cry-4gddmrco asks only that `viola run --help` names `--model` and `--effort`.

@history_item n=9 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — + contract/cli-verbs/switch, contract/viola-switch-output/switched, /json-ok. ~ contract/cli-verbs/run: no byte at a switch's respawn. ~ contract/frame-verbs/strict-modes-refused: switch makes the frame verbs nine. Ratified at 2026-11-27T19-07-11Z-wrap. These are v2-31's surface, built over the fakes; R6a/R6b on a real CLI are still unmeasured (cry-ejve3s6v). The ninth frame verb is the count cry-a3aymvgi says obs-plan still states as eight.

@history_item n=10 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — + contract/cli-verbs/open: a closed flag allowlist, only `claude` after `--`, no shell. + contract/viola-open/parent-default and contract/viola-revive/no-window. `open` joins the help's `setup:` row. `open` is one of the fleet verbs whose panics the done test reads.

@history_item n=11 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** — + contract/cli-verbs/focus. ~ contract/cli-exit-codes/21: focus's strict-modes refusal prints the fixed state pair. `board:` holds list and focus. The operator's F-A/F-B answers ratified it at 2026-11-24T17-14-08Z-wrap. `focus` is a fleet verb in the done test's panic read.

@history_item n=12 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — + contract/cli-verbs/console (`board:` holds console); ~ decision/board-vs-strip (console names no strip); + decision/console-own-surface and decision/console-frame-floor under a new Surface: console. Ratified at 2026-11-30T17-16-05Z-wrap. This is the origin of the console rows that the done test's console panic read covers.

@history_item n=13 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** — ~ decision/shared-captions-fixed: the console adds `LAST` after the six captions. + decision/console-fleet-body-lines, decision/console-redraw-on-change, decision/console-agents-read-off-loop (agents read at most every 5 s). ~ decision/no-prompt-or-pager: the console is its own surface. Ratified at 2026-11-30T17-16-05Z-wrap. These are the picked console rows that the chunk's console tests must not break.

@history_item n=14 marker=2026-11-28-the-fleet-on-the-founder-s-host
**2026-11-28-the-fleet-on-the-founder-s-host** — + decision/console-key-line-fits-floor (guard console_keys_fit_the_80_column_floor): the key line was cut to 79 columns. Its chunk's R4b evidence is what v2-28's proof reads.

@history_item n=15 marker=2026-11-29-console-floor-keys-and-a-named-up
**2026-11-29-console-floor-keys-and-a-named-up** — + decision/console-keys-below-the-floor; + decision/console-q-below-the-floor-in-a-prompt (the overseer's reading). Ratified at 2026-11-30T17-16-05Z-wrap. This sets which console key paths the new console tests may reach below the floor.

@history_item n=16 marker=2026-11-30T17-16-05Z-wrap
**2026-11-30T17-16-05Z-wrap** — the operator's «Ратифицировать всё» moves every console row's state from provisional to standing (console-board-read-off-loop, console-frame-floor, console-own-surface, console-q-below-the-floor-in-a-prompt, console-redraw-on-change). It ratifies the console, up and adopt entries of 2026-11-28 and 2026-11-29. No PROVISIONAL mark stands in this plan at 46fae1f0, which is the «0 pending» state the done test starts from; nothing this chunk lands may reopen one.

@history_item n=17 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** — ratifies the delegate marks of lineage-registry, model-and-effort-at-launch, viola-up (both), switching (both) and placing-without-moving-the-view. These are the v2-30 and v2-31 surface rows the P3 block rests on.

@history_item n=18 marker=2026-11-18-browser-tools-prompt-modal
**2026-11-18-browser-tools-prompt-modal** — ~ contract/viola-verify-output/step-line (`pass|absent|fail`); ~ /summary (`n` counts an `absent` browser-tools-prompt row); ~ /exit-0. Ratified at 2026-11-22T17-29-41Z-wrap. The «relied rows stamped» read counts `absent` as a counted row. cry-eqecli3c (the 24th relied row read live on 2.1.325 only) is about this row.

@history_item n=19 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — (verify's relied count) `MM` is all 24 rows on every build, ending `local-command-compact`; the Windows set is gone. (per-OS help wording) `viola <verb> --help` names the program by its executable. «Every gate green on Linux» rests on this Linux-only ruling. The relied count the done test states is checked against this.

@history_item n=20 marker=2026-10-18-compact-post-condition-ledger-row
**2026-10-18-compact-post-condition-ledger-row** — took the verify wireframe to 24 relied rows (`[NN/24]`, `stamped … 24 pass  0 fail`). This is the relied count of the stamped fixture sets. cry-hgpcvcy7 notes that the 2.1.325 stamp stands at 21 rows and only 2.1.328 has a 24-row stamp.

@history_item n=21 marker=2026-10-13-interrupted-verify-cleanup
**2026-10-13-interrupted-verify-cleanup** — the summary closes only a completed run. A stopped run prints the `unable:`/`hint:` pair, no summary and no stamp, exit 1 (contract/viola-verify/summary). The stamped-rows read must not count a stopped run as a stamp.

@history_item n=22 marker=2026-11-25-placing-without-moving-the-view
**2026-11-25-placing-without-moving-the-view** — + contract/viola-verify-refusals/untrusted-folder. ~ contract/viola-verify-output/failing-row: a run whose first screen read trust or imports is a refusal and writes no stamp, while a failing row still stamps. Ratified at 2026-11-27T19-07-11Z-wrap. This sets which verify runs count as stamped.

@history_item n=23 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — ~ contract/viola-run/start-output: a key-on start runs verify automatically, and its output reaches the terminal (discarded under `revive --json`). Ratified at 2026-11-22T17-29-41Z-wrap. This is how a new CLI version gets stamped, which bears on the relied-rows-stamped read.

@history_item n=24 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — ~ contract/cli-verbs/run, contract/viola-run/start-output, contract/cli-verbs/revive: the start writes the trust record (flag only), keyed by the recorded directory, and adds no refusal or terminal byte. This is the relied `trust-record` row behind cry-3aruqnl2, read `pass` live on 2.1.325 only.

@history_item n=25 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** — gave `viola revive` its output structure: a silent passed start, the `--list` rows, and each refusal as exit 1 with one `unable:` and one `hint:` line last and an empty stdout (contract/viola-revive/refusal-shape and /start-output).

@history_item n=26 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** — `viola revive` takes `--json` on both forms, and `--json` is the machine view of every data verb, revive included (decision/json-on-every-data-verb). `revive --list` joins the catch-site verbs while a revive start stays outside them.

@history_item n=27 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** — `viola --help` is built as the grouped table, while `viola <verb> --help` stays clap's per-verb usage (contract/viola-verb-help/usage). cry-4gddmrco's remaining ask, that `viola run --help` names `--model` and `--effort`, is read through that per-verb usage.

@history_item n=28 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** — ~ decision/board-planning-forms-wording: now bare skip counts and the empty board's three lines. ~ contract/cli-exit-codes/11: retired and never reused. ~ /14. Picked rows that came from retiring the budget gate; no refusal may map to 11.

@history_item n=29 marker=2026-10-13-t06-38-35-wrap
**2026-10-13-t06-38-35-wrap** — the founder confirmed the board's planning forms as his wording, superseding the operator's word. This is the «why» of decision/board-planning-forms-wording.

@history_item n=30 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — the `unknown` refusal's detail is a code word or nothing. `unknown`, `wrapper fault` and `internal error` still take no hint. This is the except clause of decision/hint-for-every-cause.

@history_item n=31 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — (the unwrapped-name and endpoint-lost hints; exit 21's `detail`) gives each exit-21 cause its own hint and its own `detail` code. This is where decision/hint-for-every-cause and contract/cli-exit-codes/21 come from. Any new refusal the chunk's tests read must keep one hint per cause.

@history_item n=32 marker=2026-11-08T20-32-52-wrap
**2026-11-08T20-32-52-wrap** — (the 0.2.0 version census) no web surface, so viola renders no page (absence/web-surface). The terminal fleet console takes its own surface and reuses the six captions. The CLI ban on interactive verbs is scoped to the verbs. This is the 0.2.0 scope the done test closes.

@history_item n=33 marker=2026-11-12T03-23-49-rows
**2026-11-12T03-23-49-rows** — the masters became rows (226 rows; relied: 45 kept · 12 cut), each verified against the code. This is the row form the P1 search of all seven masters reads.
