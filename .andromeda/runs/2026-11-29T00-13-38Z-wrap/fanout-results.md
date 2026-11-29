# Fan-out results — 2026-11-28-fleet-a11y-verification wrap

architecture: add 1 · set 1 · retire 0 · none 0 · ops-architecture.md
security-plan: add 2 · set 1 · retire 0 · none 1 · ops-security-plan.md
design-system: add 1 · set 6 · retire 0 · none 0 · ops-design-system.md
layout-templates: add 1 · set 3 · retire 0 · none 0 · ops-layout-templates.md
test-plan: add 3 · set 0 · retire 0 · none 0 · ops-test-plan.md
obs-plan: add 1 · set 0 · retire 0 · none 0 · ops-obs-plan.md
a11y-plan: add 4 · set 4 · retire 0 · none 0 · ops-a11y-plan.md
main: ops-main-layout-templates.md (set 2) · ops-main-layout-templates.2.md (set 1, state) · ops-main-a11y-plan.md (add 1)

## Dispositions

ops-architecture.md
decision/board-read-model-shape · apply — check 1: routine (Accurate this-chunk addition): the chunk's board::GoneInstance carries cwd, which the rule says no type of the board read model holds; the except names it · word: delegate viola-overseer, 2026-11-28, inputs#I2
decision/one-gone-reader · apply — check 5: the plan's expected amendment «architecture — the one gone reader», state provisional on the delegate's technical word · word: delegate viola-overseer, 2026-11-28, inputs#I2

ops-security-plan.md
decision/console-answer-reads-kind-and-id · apply — check 1: routine: his own D1 answer makes `a` on a question run pause then focus, so the row's «draws one fixed line and starts no child» is false; the console's verbs already run as its children, so no new crossing · word: relayed verbatim by viola-overseer, 2026-11-28, inputs#I3
decision/one-gone-instance-reader · reject — check 2: the fact's home is architecture decision/one-gone-reader
decision/console-gone-row-revive-only · reject — check 2: the fact's home is design-system contract/fleet-console-keys/unbound

ops-design-system.md
contract/fleet-console-keys/question · apply — check 5: the plan's expected amendment, his own D1 answer · word: relayed verbatim by viola-overseer, 2026-11-28, inputs#I3
contract/fleet-console-view/selection · apply — check 5: the plan's expected amendment, his own D2 answer · word: relayed verbatim by viola-overseer, 2026-11-28, inputs#I3
contract/fleet-console-keys/unbound · apply — check 1: routine (Accurate this-chunk addition): on a gone row only `v` acts (D2, his own answer) · word: relayed verbatim by viola-overseer, 2026-11-28, inputs#I3
contract/fleet-console-keys/q · escalate → Q1 — check 1: Held items landed on the operator's word (rul-o2tr55aj): F1, held by the plan for his word, answered after it · resolved: apply (Q1) — delegate viola-overseer, 2026-11-29: the answer card confirmed by the overseer's wrap directive (inputs#I6), each row inside his own F1 answer «Оставить как есть (Recommended)», his dialogs of 2026-11-28T23:42:59Z and 23:46:38Z, relayed verbatim by viola-overseer, inputs#I7
decision/console-one-action-at-a-time · apply — check 5: the plan's guard cell, console_run_running_line_stands_across_board_reads green, its control `still` holds
decision/stable-session-slots · reject — check 3: the row is the strip bay's slot order, which `viola list` draws; D2's gone rows are the console's alone and `viola list` draws none, so the strip bay's order does not change
contract/fleet-console-view/gone-row · apply — check 5: the plan's expected amendment «a new design-system row for the gone row's cells», his own D2 answer · word: relayed verbatim by viola-overseer, 2026-11-28, inputs#I3

ops-layout-templates.md
decision/console-fleet-body-lines · reject — check 2: its clause «on one only v acts» has its home in design-system contract/fleet-console-keys/unbound; main's shorter set stands in ops-main-layout-templates.md
decision/console-redraw-on-change · apply — check 5: the plan's expected amendment (D3) · word: delegate viola-overseer, 2026-11-28, inputs#I3
decision/console-own-surface · apply — check 5: the plan's guard cell, console_run_frame_holds_no_sgr green, its control `sgr` holds
decision/console-board-read-off-loop · apply — check 5: the plan's expected amendment «a new decision beside decision/console-agents-read-off-loop» (D3), state provisional · word: delegate viola-overseer, 2026-11-28, inputs#I3

ops-test-plan.md
decision/pty-key-after-screen-stands · apply — check 1: routine (Accurate this-chunk addition): Part B's deviation 12, the key reader its PTY cases adopted
decision/console-unit-cases-gate-on-board-reads · reject — check 7: not_master type 4 — the basis retells how a few console unit cases were re-shaped for the threaded read; the test code holds it
decision/console-question-answer-witnessed-through-pause · reject — check 7: stands as decision/console-actions-proven-live — the live reading of the console's actions already stands there; the coverage limit itself is named in the report's close (deviation 1)

ops-obs-plan.md
decision/board-read-uninstrumented · reject — check 3: the report records «no new line» as a fact of D3, not a decision anyone ruled; a row would mint a ruling with no word behind it

ops-a11y-plan.md
decision/console-selection-by-gutter-mark · apply — check 5: the plan's guard cell, view_selected_row_past_the_columns_keeps_its_gutter green, its control `gutter` holds
decision/tui-terminal-belongs-to-child · apply — check 5: the plan's guard cell, tui_revive_start_adds_no_viola_bytes green, its control `revive-byte` holds
decision/console-no-key-trap · escalate → Q1 — check 1: Held items landed on the operator's word (rul-o2tr55aj): F5, its provisional mark ended on his word · resolved: apply (Q1) — delegate viola-overseer, 2026-11-29: the answer card confirmed by the overseer's wrap directive (inputs#I6), the row inside his own F5 answer «Подтвердить как есть (Recommended)», his dialogs of 2026-11-28T23:42:59Z and 23:46:38Z, relayed verbatim by viola-overseer, inputs#I7
decision/state-carried-by-printed-word · apply — check 1: routine (Accurate this-chunk addition): the console's gone row prints the word `gone`, no colour (D2, his own answer) · word: relayed verbatim by viola-overseer, 2026-11-28, inputs#I3
decision/console-label-prefix-rule · reject — check 7 (ahead of fit): its rule names the prefix rule without stating it; main's own add, decision/console-key-labels-prefix-their-words, stands in ops-main-a11y-plan.md
decision/console-frame-holds-no-sgr · reject — check 2: the fact's home is layout-templates decision/console-own-surface (no colour, its guard console_run_frame_holds_no_sgr)
decision/console-keys-never-wait-on-board-read · reject — check 2: the fact's home is layout-templates decision/console-board-read-off-loop
decision/console-gone-row-only-v-acts · reject — check 2: the fact's home is design-system contract/fleet-console-keys/unbound

ops-main-layout-templates.md
decision/console-fleet-body-lines · apply — check 5: the plan's expected amendment, his own D2 answer · word: relayed verbatim by viola-overseer, 2026-11-28, inputs#I3
contract/cli-verbs/console · escalate → Q1 — check 1: Held items landed on the operator's word (rul-o2tr55aj): F3, the hangup stated as a limit · resolved: apply (Q1) — delegate viola-overseer, 2026-11-29: the answer card confirmed by the overseer's wrap directive (inputs#I6), the row inside his own F3 answer «Оставить и записать (Recommended)», his dialogs of 2026-11-28T23:42:59Z and 23:46:38Z, relayed verbatim by viola-overseer, inputs#I7

ops-main-layout-templates.2.md
decision/console-redraw-on-change · apply — check 1: the D3 rows rest on a delegate's technical word (inputs#I6 item 1), so the row carries the provisional mark · word: delegate viola-overseer, 2026-11-28, inputs#I3

ops-main-a11y-plan.md
decision/console-key-labels-prefix-their-words · escalate → Q1 — check 1: Held items landed on the operator's word (rul-o2tr55aj): F6 option 1 alone · resolved: apply (Q1) — delegate viola-overseer, 2026-11-29: the answer card confirmed by the overseer's wrap directive (inputs#I6), the row inside his own F6 answer «Только правило меток (Recommended)», his dialogs of 2026-11-28T23:42:59Z and 23:46:38Z, relayed verbatim by viola-overseer, inputs#I7
