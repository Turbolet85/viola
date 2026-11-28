@history_item n=1 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (Surface: console, 2 rows) — added decision/console-own-surface (alternate screen, cursor hidden and restored on every end, plain ASCII, no colour) and decision/console-frame-floor (80x24 floor, one-line message below it, unread size 0x0), PROVISIONAL on the delegate viola-overseer. These are the rules this chunk measures for SC 1.4.1 (no colour, states by word) and SC 2.1.2 (the one-line sub-floor frame as a mode to leave), and a new "no key trap" rule row would sit in this area.

@history_item n=2 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (Surface: cli, 4 rows) — the help's `board:` row gained `console` (contract/viola-help/verb-groups, contract/cli-verbs/help), decision/board-vs-strip lists `console` as strip-less, and contract/cli-verbs/console was added (no argument, `--home` only, no `--json`, exit 0 on quit/interrupt/end of input, 1 on refusal). The exit-on-quit/interrupt promise is the baseline for the no-trap reading of `q` / Ctrl-C, and the help labels are one side of the SC 3.2.4 label comparison.

@history_item n=3 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (Surface: cli, decision/shared-captions-fixed) — the console reuses the board's six captions and adds `LAST` after them, PROVISIONAL (delegate viola-overseer). This is the shared label set the SC 3.2.4 consistent-identification check compares across board and console.

@history_item n=4 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (Surface: console, 2 rows) — added decision/console-fleet-body-lines (board rows in forest order and indent between title and key line) and decision/console-redraw-on-change (a re-read once a second, a redraw only on a change), PROVISIONAL. These matter for SC 2.4.7 (does the selection mark survive a redraw) and for "no spinner": nothing redraws while the view stands.

@history_item n=5 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (Surface: cli, decision/no-prompt-or-pager) — reworded to say the console (`viola console`) is its own surface, governed by no verb-output rule, PROVISIONAL. This is a trap for this chunk: the CLI's no-spinner / no-progress / no-prompt rows do not bind the console by their text, so a console "no spinner" reading must be grounded in console rows, or the gap filed as a fork.

@history_item n=6 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (Surface: console, decision/console-agents-read-off-loop) — the agents read runs on its own thread at most every 5 s, so a key never waits on it (the operator's answer F6), PROVISIONAL. This bears on keyboard-only reach and responsiveness while a read or a child action runs.

@history_item n=7 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Surface: console, 2 rows) — decision/console-frame-floor now puts the whole key line on the last row (was `q quit` alone), and decision/console-own-surface gained its exception: the send/switch/open editing line echoes typed text through row escaping (1, 2 or 0 columns a scalar). Both are PROVISIONAL. This defines the editing-line mode this chunk must show can be left, and the key line whose labels SC 3.2.4 reads.

@history_item n=8 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Surface: cli, decision/board-vs-strip) — the console runs the strip verbs as CLI children on its selected row (the operator's answers F1, F2·F7), PROVISIONAL. Console actions inherit the verbs' output and exits, which is where the "no spinner while a child action runs" question and the label consistency with verb output come from.

@history_item n=9 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Surface: console, decision/console-frame-floor state) — the row was marked `provisional` (delegate overseer's technical word, the operator away) until his word at the epoch batch. A row this chunk proposes on top of it carries the same standing, and the operator's ratification is still owed.

@history_item n=10 marker=2026-11-28-the-fleet-on-the-founder-s-host
**2026-11-28-the-fleet-on-the-founder-s-host** (Surface: console, + decision/console-key-line-fits-floor) — the key line was cut to 79 columns so every binding shows at the 80x24 floor; a binding that would overflow takes a shorter label and no key is dropped; guard `console_keys_fit_the_80_column_floor` (the operator's F-K «Короткие метки»). This is the precedent for the short labels SC 3.2.4 compares against the help and the prompts, and keyboard reach rests on every key being shown.

@history_item n=11 marker=2026-11-08T20-32-52-wrap
**2026-11-08T20-32-52-wrap** (version census 0.2.0) — the CLI ban was rescoped to "no interactive prompt and no pager in a verb", the fleet console being no verb's output and taking its own surface. Shared vocabulary: the console reuses the six captions. This is the origin of the boundary between verb-output rules and the console's own surface, which the TUI-boundary and no-spinner clauses read across.

@history_item n=12 marker=2026-10-16T14-58-10-wrap
**2026-10-16T14-58-10-wrap** (Shared vocabulary) — the parity line fixed the six captions, their words and slot order for any future surface, which the console now is. This is the root of decision/shared-captions-fixed and of the label consistency this chunk checks.

@history_item n=13 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** — gave `viola revive` its output structure: a passed start prints nothing of its own while the child holds the terminal, each refusal is exit 1 with one `unable:` and one `hint:` line on stderr, and `revive` joined the `setup` help group. This is the base of contract/viola-revive/start-output and refusal-shape, which the "fleet starts keep the TUI boundary" clause reads against the code.

@history_item n=14 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — added revive's fifth pair (session open in another claude, `--fork`), the fixed preflight order (holder, logged session, session-live, recorded directory, a failed agents read passing), the unwrapped rack and STATUS join on the board. These are the sources of the picked rows contract/viola-revive/preflight-order, session-live-check, session-open-elsewhere, unwrapped-rack and status-join.

@history_item n=15 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** — `viola revive` took `--json`, each refusal one stdout document with stderr empty. This matters for what a revive start writes to the terminal under `--json`, a mode the TUI-boundary reading must cover.

@history_item n=16 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (the `viola revive --json` post-preflight gap closed) — after a passed preflight a start refusal prints one document, but a `pump_child` error prints none "the child having held the terminal". This is the precedent for where viola stops writing to the terminal once the child holds it, the TUI boundary in code.

@history_item n=17 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (a stale holder's code under `viola revive --json`) — `already-live` was split from `stale-heartbeat`, with the human pairs byte-identical. This bears on contract/viola-revive-refusals/already-live and contract/viola-run/already-live, which `up` and the console's revive surface.

@history_item n=18 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (exit 21's document carries its cause in `detail`) — the strict-modes and server-verify exit-21 documents carry `detail` codes. This is the source of contract/frame-verbs/strict-modes-refused's `strict-modes-failed` document and of contract/cli-exit-codes/21.

@history_item n=19 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — contract/cli-verbs/run, contract/viola-run/start-output and contract/cli-verbs/revive say the start writes the CLI's trust record and adds no refusal, exit code, hint, `--json` code or terminal byte. This is part of the TUI-boundary rows the open/up/revive starts are read against.

@history_item n=20 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — contract/viola-run/start-output now allows, before the child, only a key-on start's automatic verify line and verify's own output (discarded under `revive --json`). This is the one sanctioned pre-child write, a trap when this chunk reads "the start writes nothing" against the code.

@history_item n=21 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (ratified, 2026-11-20-a-new-cli-version-stamped-automatically, contract/viola-run/start-output) — the delegate's confirm of the automatic-verify start-output wording was ratified by the founder. That row now stands on the founder's own word, and this chunk cannot re-word it without a fork.

@history_item n=22 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (Surface: cli, + decision/permission-request-question-answerable) — a PermissionRequest question with no armed dialog is a held dialog that `viola answer` reaches, except under a human key, an expired hold or an unverified CLI. This is the rule behind the console's "answer a permission" action, whose keyboard reach this chunk measures.

@history_item n=23 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** (1 of 2) — contract/cli-verbs/run gained "nor at a switch's respawn of the child", the setup row gained `switch`, and `switch` joined the frame verbs' strict-modes refusal. The no-byte-at-respawn promise is part of the TUI boundary, and the help label `switch` is one side of the console's switch label.

@history_item n=24 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** (2 of 2) — added contract/cli-verbs/switch and its switched / `--json` output rows. These are the verb and the exits behind the console's switch action and its result line.

@history_item n=25 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** (ratifications) — the operator's own word ratified the PROVISIONAL marks of 2026-11-22-lineage-registry (1 of 2), 2026-11-23-model-and-effort-at-launch, 2026-11-24-viola-up (both parts) and 2026-11-24-switching-a-session-s-model-and-effort (both parts). The board tree order, `up`, `switch` and the revive usage rows this chunk rests on stand on his word, not the delegate's.

@history_item n=26 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — added contract/cli-verbs/open (closed flag allowlist, `--` only `claude`, no shell), contract/viola-open/parent-default and contract/viola-revive/no-window, and put `open` in the setup row. These are the `open` rows the TUI-boundary clause reads (what open writes to the operator's terminal versus the spawned one).

@history_item n=27 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (1 of 2) — `up` joined the setup row, and contract/viola-revive/no-window now covers the hidden `--origin` that moves the revived window to its recorded workspace. This is the window-placement path `up` drives through revive, relevant to what the fleet starts leave to the spawned terminal.

@history_item n=28 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (2 of 2) — added contract/cli-verbs/up (each candidate revived in its own terminal, parents before children, live ones skipped, CLI-only), named `up`'s board refusal in contract/cli-exit-codes/21, and widened decision/board-vs-strip. This is the `up` row the TUI-boundary clause and the R4b carry read.

@history_item n=29 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Surface: cli, 1 row) — contract/viola-help/verb-groups was re-stated with `board:    list, focus` and `up` in setup. This is the help wording in the label comparison.

@history_item n=30 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** — added contract/cli-verbs/focus (a CLI-only human control on Hyprland), `focus` in the `board:` row, and focus's strict-modes pair in exit 21. Focus is one of the console actions whose keyboard reach and label this chunk checks.

@history_item n=31 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — added `adopt` to the setup row as its own row contract/viola-help/setup-row (the verb-groups row naming it without verbs, past its bound), and retired contract/cli-catch-site/internal-error. This is the source of the picked help rows.

@history_item n=32 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** (1 of 2, 2 of 2, and the no-link-column entry) — the board draws wrapped rows as a tree with an indented NAME and a -- LINKS -- block, column-widths counts the indent, and decision/no-link-column keeps the six columns. The console's body lines reuse this forest order and indent, and the selection mark must stay visible beside it (SC 2.4.7).

@history_item n=33 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** — decision/board-planning-forms-wording was narrowed to the bare skip counts and the empty board's three lines, and the budget cells left the BAY line. This explains the current form of the picked wording row and the words the board, so the console, still carry.

@history_item n=34 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** — built the grouped `--help` table and the styled TTY board: bold NAME, amber DIALOG, a dim stale row always with the word `stale`, uncoloured modes, and the unwrapped NAME cut from the host pty size, never COLUMNS. This is the source of the colour-as-second-cue and truncation rows, the CLI side of SC 1.4.1 and of the 80-column cut the selection mark must survive.

@history_item n=35 marker=2026-10-20-t06-58-31-wrap
**2026-10-20-t06-58-31-wrap** — the founder ratified served-verbs-only help and the board width from `host_size()`. The help and width rows this chunk compares labels against stand on his word.

@history_item n=36 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the Windows VT enable leaves the cli colour surface) — the uncoloured conditions are `--json`, a pipe, NO_COLOR or TERM=dumb, with the VT clause gone. This is the current form of contract/viola-list-board/uncoloured-modes and decision/plain-output-modes.

@history_item n=37 marker=2026-10-11-the-board-viola-list
**2026-10-11-the-board-viola-list** — the board as built: widths NAME/LIVE 5/STATUS 7/WHEEL 23/DIALOG 17/CLI, no trailing space, `unknown` cells and `DIALOG unknown`. The console's caption row reuses these, and the word cells are what carry state (SC 1.4.1).

@history_item n=38 marker=2026-10-13-t06-38-35-wrap
**2026-10-13-t06-38-35-wrap** — the founder confirmed WHEEL 23 and the board's planning forms as his wording. Console labels taken from the board cannot be re-worded here without a fork.

@history_item n=39 marker=2026-10-26-explicit-session-links
**2026-10-26-explicit-session-links** (the `handoff:  link, unlink` help row built) — the help became the five-row grouped table. This is the wording base for contract/viola-help/verb-groups and contract/cli-verbs/help in the label comparison.

@history_item n=40 marker=2026-10-04-wait-and-last
**2026-10-04-wait-and-last** — fixed the wait/last lines: `waiting:` only on a terminal stderr without `--json`, and the exit-21 `unable  <name>  instance-unreachable` pair. This is the source of the stdout/stderr split and of the no-spinner `last` row, which the console's `last` action runs as a child.

@history_item n=41 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** — exit 21 `instance-unreachable` gained the server-verification cause and hint beside the not-running hint. This matters for contract/cli-refusals/instance-unreachable, the refusal text the console shows when an action's child refuses.

@history_item n=42 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (the unwrapped-name and endpoint-lost hints) — each exit-21 cause got its own last-line hint, so the refusal a console action surfaces is one of several hint texts.

@history_item n=43 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (both entries) — the `run`/`revive` start's home-tree refusal pair (exit 1, no log, no child) and the frame verbs' exit-21 instance pair before any role file opens. These are the sources of contract/run-revive-start/home-tree-refused and contract/frame-verbs/strict-modes-refused, read for what a start writes before any child holds the terminal.

@history_item n=44 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (the socket-directory refusal of the `run` and `revive` starts) — exit 1 before any snapshot, child or bind, with the fixed pair. This is the source of contract/run-revive-start/socket-dir-refused, part of what a fleet start may write before the TUI boundary.

@history_item n=45 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — revive's usage gained `--model` / `--effort`, and a launch pair after the dashes is refused. These are the flags the console's open/switch editing lines and `up` pass to revive.

@history_item n=46 marker=2026-11-18-browser-tools-prompt-modal
**2026-11-18-browser-tools-prompt-modal** — verify's step line stays one appended line a row, with no progress bar and no redraw. This is the single progress pattern (decision/single-progress-pattern) the "no spinner" clause is set against.
