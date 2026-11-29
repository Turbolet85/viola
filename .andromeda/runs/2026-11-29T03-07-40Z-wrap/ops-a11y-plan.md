@row_set n=1 row=decision/console-no-key-trap cell=rule seen=2 detector=none
value: The fleet console has no key trap: at or above the 80x24 frame floor n or Escape leaves a confirm and Escape leaves the editing line and the answer prompt running nothing, and Ctrl-C ends the console from every mode with the terminal restored.
basis: fct-zj54an7r
because: Below the frame floor n and Escape are now dropped as unbound while Ctrl-C still ends from every mode, so the leave-a-prompt clause holds only at or above the floor.
@row_set n=2 row=decision/console-editing-line-exception cell=rule seen=1 detector=none
value: The fleet console's one editing line, for send, switch and open, takes one line, echoed as typed; at or above the 80x24 frame floor Enter hands it to the verb and Escape cancels and runs nothing, and below it the line and its text are kept.
basis: fct-zj54an7r
because: Below the frame floor Enter and Escape on the editing line are now logged unbound and leave the mode and its text as they were, so the Enter and Escape clause holds only at or above the floor.
@row_add n=1 row=decision/console-below-floor-keys area=5-keyboard-navigation fact=F1 detector=D-a11y-surface
name: Console keys below the frame floor
rule: Below the fleet console's 80x24 frame floor only q in the list, Ctrl-C from every mode and a resize act; every other key is logged unbound and changes nothing, an open prompt and its text kept and drawn again once the terminal fits.
guard: console_state_below_the_floor_ends_on_interrupt_from_every_mode
state: provisional
basis: fct-zj54an7r
because: The chunk makes the console's key dispatch depend on whether the frame fits, a keyboard-reach decision §5 must carry, and q dropped inside an open prompt below the floor is a provisional reading.
