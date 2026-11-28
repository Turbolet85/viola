@row_add n=1 row=decision/console-key-line-whole-at-floor area=surface-console fact=F1 detector=none
name: Fleet console key line drawn whole at the floor
rule: The fleet console's key line names every console binding in short words within 79 columns, so it is drawn whole, never cut, at the 80x24 console floor.
why: every binding stays visible at the 80x24 floor
guard: console_keys_fit_the_80_column_floor
basis: fct-xe3ohhoh, fct-hxozxg73, fct-5edbnsbq
because: The chunk shortened the key line to fit the 80-column floor so every binding shows whole, and no design-system row says the key line is exempt from the console's line cut.
