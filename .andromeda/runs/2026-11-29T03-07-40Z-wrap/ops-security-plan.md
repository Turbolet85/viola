@row_set n=1 row=decision/console-editing-line-bounded cell=rule seen=1 detector=D-security-input
value: The console's editing line holds at most MAX_FRAME bytes, a char past the bound counted unbound and appended to nothing; Enter, Escape and Interrupt end the read and the rest of that read is dropped, and below the frame floor only Interrupt ends it, every other key counted unbound and the text kept.
basis: fct-zj54an7r
because: Below the frame floor press_read now sends only Interrupt on to the editing line and counts every other key unbound with the text kept, so Enter and Escape no longer end the read there and the rule must say so.
