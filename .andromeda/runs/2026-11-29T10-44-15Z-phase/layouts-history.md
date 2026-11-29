@history_item n=1 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (1 of 2, amd-knq2hlrh) — `~ contract/cli-verbs/help` puts `up` in the `setup:` row; `~ contract/viola-revive/no-window` and `~ contract/viola-revive/usage` add revive's hidden `--origin`, which `up` hands so a revived window goes back to its recorded workspace. This chunk changes only which gone instances an unnamed `up` takes. The revive path `up` drives, its window replay and its usage stay as they are.

@history_item n=2 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (2 of 2, amd-lnsh5nlv) — `+ contract/cli-verbs/up` (re-opens the fleet after a reboot, parents before children, live instances skipped, CLI-only with no MCP tool and no channel method), `~ decision/board-vs-strip` (up acts on the whole fleet or the names it is given), and `~ contract/cli-exit-codes/21` (up's board refusal prints the fixed state pair). This is the row this chunk rests on and narrows. The new rule for unnamed selection must keep the promise «after a reboot», the parents-first order and the CLI-only boundary. The named form is unchanged.

@history_item n=3 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** (ratified — 2026-11-24-viola-up, both halves, amd-j5lgq34y and amd-eontpln3) — the delegate's PROVISIONAL marks on `contract/cli-verbs/up`, `decision/board-vs-strip` and the revive `--origin` rows are now the operator's own word. These rows are ratified, so changing what an unnamed `up` takes is a change to a ratified promise: the wrap should name it as a row change, not a fix-up.

@history_item n=4 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (Surface: cli, amd-mjy7nauj) — `~ decision/board-vs-strip` adds `console` to the verbs that name no strip. This is part of the board-vs-strip row's wording. An `up` change must leave the row's fleet clause and its strip-less list as they read.

@history_item n=5 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Surface: cli, amd-sjm54i2u) — `~ decision/board-vs-strip` adds «the console running those verbs on its selected row», on a PROVISIONAL delegate confirm. This is the row's current wording and it stays PROVISIONAL. Any rewording of board-vs-strip to cover the new `up` selection must carry that mark.

@history_item n=6 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (Surface: console, amd-xw4igihc) — `+ decision/console-fleet-body-lines` (the fleet drawn as body lines in the board's forest order), PROVISIONAL on the delegate. The console's body is a reader of the board. The scope's one-gone-reader change in `crates/viola-state/src/board.rs` is read by the console too.

@history_item n=7 marker=2026-11-28-fleet-a11y-verification
**2026-11-28-fleet-a11y-verification** (Surface: console, amd-4rzcdce5) — `~ decision/console-fleet-body-lines` adds «then its gone rows by name before the unwrapped separator; no other surface draws a gone row» (his own answer D2). The console's gone rows come from `gone_instances`, the same reader whose `ended` this chunk changes. The console does not read `.ended` today, but this chunk must not make a gone row appear or disappear without a row amendment.

@history_item n=8 marker=2026-11-28-fleet-a11y-verification
**2026-11-28-fleet-a11y-verification** (Surface: console, amd-s5pb5bg7 and amd-fler6wrj) — `+ decision/console-board-read-off-loop` (the board read on its own thread; a log grown in place is read from its kept offset, a replaced log is read whole) and `~ decision/console-redraw-on-change`, both PROVISIONAL on the delegate. A new wrapper-written kind in `events.ndjson` is read by the same log pass, so the kept-offset incremental reading must take it with no full re-read and no change to the console's redraw.

@history_item n=9 marker=2026-10-04-wait-and-last
**2026-10-04-wait-and-last** — the `viola wait` / `viola last` output gains the `session-end` line, and every non-dialog kind takes the `turn-ended` form. This is the origin of `contract/viola-wait-output/turn-ended` and `decision/turn-ended-not-send-outcome`. `wait` wakes by kind alone, so a new wrapper-written kind for a child's own clean exit could wake `wait` and print a new turn-ended line. Decide whether it wakes `wait`, and if it does, it takes the turn-ended form.

@history_item n=10 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** — the `session-end` note was reworded to «every kind without a dialog_id takes the turn-ended form», and `dialog-expired` is the precedent for adding a new wrapper-written event kind that wakes `wait` with its own line. This kind's data is closed and has no dialog_id, so by this rule it would print turn-ended. The precedent also shows that a new human line needs its wording ruled.

@history_item n=11 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — `~ contract/cli-verbs/run` (the trust record written at a verified start, prints nothing while the child runs), `~ contract/viola-run/start-output` and `~ contract/cli-verbs/revive`. The chunk adds the new record at the end of the pump in `src/cmd/run.rs`. The passthrough promise that nothing prints while the child runs means the record is a log line only, with no terminal byte.

@history_item n=12 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** (1 of 2, amd-jvczcqdf) — `~ contract/cli-verbs/run` adds «nor at a switch's respawn of the child», and `~ contract/frame-verbs/strict-modes-refused` adds `switch`. A switch's respawn ends the child while the wrapper lives. The scope says such an end writes no record (no kill, no switch, no respawn). That exclusion is a trap: a switch must never leave the record that keeps an instance down.

@history_item n=13 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** (2 of 2, amd-ontj7dmw) — `+ contract/cli-verbs/switch`, `+ contract/viola-switch-output/switched`, `+ contract/viola-switch-output/json-ok`. Switch resumes the same session id in place. Its late-end screen in `src/run/send/slot.rs` reads the `session-end` kind, so the new kind and the switch exclusion must keep switch's exit set (0, 10, 12, 13, 14, 20, 21) as it is.

@history_item n=14 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** (ratified — 2026-11-24-switching-a-session-s-model-and-effort, both halves, amd-enexpeem and amd-cfh5u6ry) — the respawn clause of `contract/cli-verbs/run` and the `contract/cli-verbs/switch` row now stand on the operator's own word. Both are ratified rows this chunk must not break.

@history_item n=15 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (amd-zap6ccjp, the `viola revive --json` post-preflight gap closed) — origin of `contract/run-revive-start-json/internal-error`: one exit-1 document for a program not found or an error of the start itself, and no document after a `pump_child` error because the child has held the terminal. The new record is written at the end of the pump. Writing it must not add a document or an exit after the child has held the terminal.

@history_item n=16 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (amd-ya3sjrab, the `cli` catch site's `internal-error` document under `--json`) — under `--json`, the catch site prints `{"v":1,"error":"internal-error","detail":null}` on stdout with stderr empty. This backs `contract/cli-json-mode/one-document` and `contract/cli-exit-codes/json-form`. `up --json` must still print exactly one document when the new reading fails.

@history_item n=17 marker=2026-11-08T20-32-52-wrap
**2026-11-08T20-32-52-wrap** (version census 0.2.0) — Surface: web-spa became «no web surface, viola renders no page» (`absence/web-surface`), and the terminal fleet console got its own surface. This confirms that the console is the only surface besides the CLI that shows gone instances, so no page needs the new reading.
