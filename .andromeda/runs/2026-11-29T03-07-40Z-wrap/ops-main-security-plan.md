@row_set n=1 row=decision/console-editing-line-bounded cell=rule seen=1 detector=none
value: The console's editing line holds at most MAX_FRAME bytes, a char past the bound counted unbound and appended to nothing; Enter, Escape and Interrupt end the read and the rest of that read is dropped; below the 80x24 frame floor Enter, Escape and a char are counted unbound, the text kept.
basis: fct-zj54an7r · fct-rc2mfsq6
because: Below the frame floor press_read counts every editing-line key but Interrupt unbound and keeps the text (F2), so Enter and Escape no longer end the read there and the rule must say so.
