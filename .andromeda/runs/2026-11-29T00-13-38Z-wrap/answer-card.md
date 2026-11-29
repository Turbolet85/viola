# Answer card — 2026-11-28-fleet-a11y-verification wrap (Q1)

Written 2026-11-29T00:46:08Z. The operator is AWAY (inputs#I6): no question dialog is raised. Every row below lies
inside his own recorded answers; the card is confirmed by the overseer (inputs#I6: «An answer card whose every row lies
inside his own recorded answers is confirmed by the overseer»). That confirm is a delegate's word, PROVISIONAL; the
ratification stays his own answers, named as his in the owning sidecar.

## His answers, cited by record
- F1 «Оставить как есть (Recommended)» · F3 «Оставить и записать (Recommended)» · F5 «Подтвердить как есть
  (Recommended)» · F6 «Только правило меток (Recommended)» — his dialogs of 2026-11-28T23:42:59Z and 23:46:38Z, relayed
  verbatim by viola-overseer, inputs#I7; the forks and their options:
  `.andromeda/runs/2026-11-28T22-08-40Z-phase/founder-forks.md`.

## The escalated operations (Q1 — 4 lines; rul-o2tr55aj, held items landed on his word)
- ops-design-system.md · contract/fleet-console-keys/q · area surface-console · fit: fits type 3 — F1
  - old: `q` quits the fleet console with exit 0.
  - new: `q` quits the fleet console with exit 0 from the list.
- ops-main-layout-templates.md · contract/cli-verbs/console · area surface-cli · fit: fits type 3 — F3
  - old: … and exits 0 on quit, interrupt or end of input, 1 on a refusal or an internal error.
  - new: … and exits 0 on quit, interrupt or end of input, 1 on a refusal or an internal error; a hangup of its
    terminal ends it by the signal, with no exit line.
- ops-a11y-plan.md · decision/console-no-key-trap · area 5-keyboard-navigation · fit: — (a `state` set) — F5
  - old: state provisional · new: state standing (its words kept)
- ops-main-a11y-plan.md · decision/console-key-labels-prefix-their-words · area 8-cognitive-accessibility · fit:
  fits type 1 — F6 option 1 alone
  - old: (none) · new: Each fleet console key-line label is a prefix of the word its prompt and running line use, so a
    key is named the same way wherever the console shows it (SC 3.2.4). No guard: the F4 unit case was not built.
- Not landed (F6 option 2 not taken): a11y-plan decision/no-spinners keeps its words, no console except.

## Beside the card — his own D1 and D2 (inputs#I3), applied on his word, no escalation (old → new)
- design-system contract/fleet-console-keys/question: `a` on a pending question draws the one line `<name>  question -
  answer it in the session (f)` and runs nothing … → `a` on a pending question runs `viola pause` on the session, then
  `viola focus` on its exit 0, and draws the wheel line `<name>  wheel is yours - r returns it`; no question or option
  text is read or shown.
- security-plan decision/console-answer-reads-kind-and-id: … a pending question draws one fixed line and starts no
  child. → … on a pending question the answer key runs viola pause, then viola focus on its exit 0, and the console
  draws a wheel line naming the session.
- design-system contract/fleet-console-view/selection: … moves over wrapped rows only, and none stands on a board with
  no wrapped row. → … moves over wrapped and gone rows only, and none stands on a board with neither.
- design-system contract/fleet-console-keys/unbound: … `a` with nothing pending included; … → … `a` with nothing
  pending and every action key but `v` on a gone row included; …
- design-system contract/fleet-console-view/gone-row (new): the gone row after the wrapped rows, before the unwrapped
  separator, by name — LIVE `gone`, `n/a` ×3, CLI or `n/a`, LAST or `unknown`; list, `list --json` and the MCP list
  item draw none.
- layout-templates decision/console-fleet-body-lines: … forest order and indent. → … forest order and indent, then its
  gone rows by name before the unwrapped separator; no other surface draws a gone row.
- a11y-plan decision/state-carried-by-printed-word: (stale, DIALOG <kind>, expired, unverified-cli, idle, busy, n/a)
  → (… idle, busy, gone, n/a).

## Beside the card — PROVISIONAL, delegate viola-overseer (technical)
- layout-templates decision/console-redraw-on-change: re-reads the board once a second and redraws … → re-reads the
  board once a second off its drawing and key loop and redraws …; its state set provisional.
- layout-templates decision/console-board-read-off-loop (new, provisional): the board read on its own thread, the
  newest finished read taken at each poll, never waited for; a log grown in place read from its kept offset, a replaced
  one whole.
- architecture decision/one-gone-reader (new, provisional): up's selection and the console read gone instances
  through one gone reader of the board read model; architecture decision/board-read-model-shape takes the except that
  the gone instance carries the recorded cwd.

## The guard cells (routine)
- design-system decision/console-one-action-at-a-time · guard console_run_running_line_stands_across_board_reads
- layout-templates decision/console-own-surface · guard console_run_frame_holds_no_sgr
- a11y-plan decision/console-selection-by-gutter-mark · guard view_selected_row_past_the_columns_keeps_its_gutter
- a11y-plan decision/tui-terminal-belongs-to-child · guard tui_revive_start_adds_no_viola_bytes

## The answer
Confirm — delegate viola-overseer, by the wrap directive (inputs#I6, item 1: «An answer card whose every row lies
inside his own recorded answers is confirmed by the overseer»), read 2026-11-29T00:13Z. PROVISIONAL as a confirm; the
four rows rest on his own F1, F3, F5, F6 answers (inputs#I7).
