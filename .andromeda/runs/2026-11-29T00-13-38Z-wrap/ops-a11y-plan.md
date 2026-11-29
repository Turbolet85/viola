@row_set n=1 row=decision/console-selection-by-gutter-mark cell=guard seen=1 detector=none
value: view_selected_row_past_the_columns_keeps_its_gutter
basis: fct-r7uz4qeo
because: The chunk built and greened the case that holds the gutter-mark selection, its control holding, so the row names its guard.
@row_set n=2 row=decision/tui-terminal-belongs-to-child cell=guard seen=1 detector=none
value: tui_revive_start_adds_no_viola_bytes
basis: fct-r7uz4qeo
because: The chunk built and greened the case that a revive start adds no viola bytes, its control holding, so the row names its guard.
@row_set n=3 row=decision/console-no-key-trap cell=state seen=1 detector=none
value: standing
basis: fct-xcqw73b3
because: The operator's own F5 answer confirms the no-key-trap decision as it stands, so its provisional mark ends with its words kept.
@row_set n=4 row=decision/state-carried-by-printed-word cell=rule seen=2 fact=F3 detector=D-a11y-surface
value: Each board state is carried by its printed word (stale, DIALOG <kind>, expired, unverified-cli, idle, busy, gone, n/a), never by colour alone.
basis: fct-r2xcb7qq
because: The console's new gone row is carried by the printed word gone with no colour, so the list of state words gains it.
@row_add n=1 row=decision/console-label-prefix-rule area=11-a11y-anti-patterns-never-do-these fact=F1 detector=none
name: Fleet console label-prefix rule
rule: The fleet console follows the label-prefix rule as a decision of its own, standing beside the ban on spinners and leaving the verb-output no-spinner rows as they read.
basis: fct-wrt4fhfh
because: The operator's own F6 answer (option 1 alone) lands the prefix rule as its own row, with no guard because its case was not built.
@row_add n=2 row=decision/console-frame-holds-no-sgr area=6-visual-design-verification fact=F2 detector=D-a11y-surface
name: Fleet console frame holds no SGR
rule: The fleet console's frame holds no SGR sequence at all, over a gone row, a stale row and a pending permission alike, so every state on the console is carried by its printed word (SC 1.4.1).
guard: console_run_frame_holds_no_sgr
basis: fct-7fhutztv
because: The chunk verified SC 1.4.1 on the console by a case over a frame with a gone row, a stale row and a pending permission, and no row states the console's frame is SGR-free.
@row_add n=3 row=decision/console-keys-never-wait-on-board-read area=5-keyboard-navigation fact=F4 detector=D-a11y-surface
name: Console keys never wait on a board read
rule: Board reads never block the fleet console's keys: the board is read on its own thread, and the newest finished read is taken at each poll without waiting (SC 2.1.1).
guard: console_run_key_lands_while_a_board_read_is_held
state: provisional
basis: fct-r7uz4qeo
because: D3 moved the board read onto its own thread so keys land during a held read, on a delegate's technical word, and no keyboard row states it.
@row_add n=4 row=decision/console-gone-row-only-v-acts area=5-keyboard-navigation fact=F5 detector=D-a11y-surface
name: Only v acts on a console gone row
rule: On a gone row of the fleet console only v acts, starting viola up for that name; every other action key does nothing there, while selection and scrolling still count the row.
guard: console_run_on_a_gone_row_only_v_acts
basis: fct-r7uz4qeo
because: D2 added the gone row as a new selectable element of the console with its own key reach, on the operator's own word, and no keyboard row states it.
