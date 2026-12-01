@row_add n=1 row=decision/control-edit-still-compiles area=test-strategy fact=F1 detector=none
name: Remove-the-guard control edits still compile
rule: A remove-the-guard control's edit must leave the code compiling so the case fails on its own assertion: a control that drops an entry of a fixed-size array moves the array's length with the line, and a mapping whose arm a control removes ends in a wildcard arm.
why: A control edit that does not compile reads no result on its own assertion.
basis: fct-ixy4cafb, fct-n7qmspno, fct-nna2wx6c
because: The chunk ruled that a control over a fixed-size array moves its length with the line, and shaped the adapter's mappings with a wildcard arm for the same reason; no row of test-plan states this rule for controls.
@row_none n=1 fact=F2 type=4
what: How the live-session listing's failure enum is built and the inline case pinning its two words is code; decision/agents-parser-fails-to-unknown already holds that an oversize or malformed listing reads unknown, and the report leaves it true.
@row_none n=2 fact=F3 type=4
what: The adapter's unit cases against its own literals are code under decision/no-assertion-beyond-compiled-literals, which the report leaves true; the wildcard-arm shape the controls rely on is carried by the F1 row's rule.
