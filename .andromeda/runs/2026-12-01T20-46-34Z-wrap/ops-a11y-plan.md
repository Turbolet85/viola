@row_add n=1 row=decision/hook-frame-write-bound area=cognitive-accessibility fact=F1 detector=none
name: A hook's frame write is bounded at 500 ms
rule: A hook's frame write to its wrapper ends by 500 ms in total from the write's start or by the spine deadline from the hook's start, whichever comes first, on the spine, dialog and async tiers; a cut hook fails open with send-deadline, and the bound falls on the hook, never on the human.
basis: fct-sj4ex7bl, fct-ycmg4dn2
because: The chunk bounds every hook frame write in total, the async tier included and writing send-deadline on a cut, and no row of the section names this time bound or says it falls on the hook rather than the human.
