@row_add n=1 row=decision/console-key-line-whole-at-floor area=5-keyboard-navigation fact=F1 detector=none
name: Fleet console key line whole at the 80-column floor
rule: The fleet console's fixed key line shows every keyboard binding whole within 80 columns, so at the 80x24 floor no binding is cut off.
guard: console_keys_fit_the_80_column_floor
basis: fct-5edbnsbq, fct-hxozxg73
because: The chunk made the console key line show every binding whole at the 80x24 floor, held by a literal unit test, a keyboard-discoverability rule no row of §5 states yet.
