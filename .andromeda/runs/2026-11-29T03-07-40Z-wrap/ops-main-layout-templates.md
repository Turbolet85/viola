@row_add n=1 row=decision/console-keys-below-the-floor area=surface-console detector=none
name: Console keys below the frame floor
rule: Below the 80x24 frame floor only q, Ctrl-C and a resize act; every other key logs the console-key word unbound and changes nothing, an open confirm, answer prompt or editing line kept with its text and drawn again, acting, once the frame fits.
guard: console_prompt_kept_below_the_floor_is_drawn_again_once_it_fits
basis: fct-zj54an7r · fct-mdd7fury · fct-rc2mfsq6
because: The console now reads its size ahead of each key and below the floor lets only q, Ctrl-C and a resize act, the prompt kept, the operator's own F2 answer, which the frame-floor row cannot take within its rule's bound.
@row_add n=2 row=decision/console-q-below-the-floor-in-a-prompt area=surface-console detector=none
name: q below the frame floor quits only from the list
rule: Below the 80x24 frame floor q quits only from the list: inside an open confirm, answer prompt or editing line it is unbound like any other key, and only Ctrl-C ends the console there.
guard: console_state_below_the_floor_keeps_a_confirm
state: provisional
basis: fct-zj54an7r
because: press_read below the floor passes q on only in the list mode, a reading of the operator's F2 words that is the overseer's (M1), so the clause stands apart from his own rows and provisional.
