@row_add n=1 row=decision/console-keys-below-the-floor area=surface-console fact=F1 detector=D-layout-surface
name: Console keys below the frame floor
rule: Below the 80x24 frame floor the console acts only on q in the list, Ctrl-C from every mode and a resize; any other key logs the console-key word unbound and keeps the mode, an open prompt and its text, the selection and the shown result, the kept prompt drawn again and acting once the frame fits.
guard: console_prompt_kept_below_the_floor_is_drawn_again_once_it_fits
state: provisional
basis: fct-zj54an7r, fct-mdd7fury, fct-kksjepox, fct-yr2xcwtg
because: The chunk makes the below-the-floor frame drop every key but q in the list, Ctrl-C and a resize while keeping an open prompt, and decision/console-frame-floor cannot hold that within its rule's bound, so the key rule stands as its own row, provisional as the overseer's M1 reading.
