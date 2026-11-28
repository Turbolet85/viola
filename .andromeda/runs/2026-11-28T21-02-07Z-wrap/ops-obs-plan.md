@row_add n=1 row=decision/r4-rig-lines-closed-words-only area=pii-scrubbing-compliance fact=F1 detector=D-obs-pii
name: R4 fleet rig lines carry closed words and counts only
rule: The R4 fleet rig's verdict and refusal lines carry closed words and counts only, never an instance name, pid, workspace number, path or any of a session id's characters.
basis: fct-hxozxg73
because: The chunk adds the R4b after phase with its verdict line and new refusal words, and its PII coverage and the R4b reading still owed are bound to words and counts only, which no standing row of the section says.
