@row_add n=1 row=decision/console-key-line-fits-floor area=surface-console fact=F1 detector=D-layout-surface
name: Console key line whole within 80 columns
rule: The terminal fleet console's key line names every key binding within 80 columns, so the 80x24 frame floor shows it whole; a binding that would push it past 80 columns takes a shorter label, never a dropped key.
guard: console_keys_fit_the_80_column_floor
basis: fct-xe3ohhoh, fct-5edbnsbq
because: The chunk cut the key line to 79 columns so every binding shows at the 80x24 floor, and the frame-floor row, already near its bound, does not say the key line must fit whole with no key dropped.
