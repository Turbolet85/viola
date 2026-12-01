# Relay 1 — the answer to the twelfth-expectation question

**Asked:** 2026-12-01T06:58Z, by implement run 2026-12-01T06-47-47Z-implement, through the session's question
dialog. The question shown: «Chunk 2026-12-01-agent-selection-and-kind: the integration layer has one red. Of 724
cases, 723 passed. The failing case is path1_start_writes_state_before_the_spawn in tests/cli_instance_state.rs. Its
expectation at line 66 pins the start's launch line data as {"model", "effort"}, and every start now also writes
"agent":"claude" (your K1 word). The plan's own grep finds that line, but its list of eleven expectations (E1–E11)
leaves it out, and the plan says a red on any other expectation waits for your word. If I edit it as a twelfth
expectation, the preservation-guard entry 13 will also read red, because its fixed list names only five modified test
files. That second red comes from the plan's own wording. What should I do?»

**Options shown:** «Edit it as E12 (Recommended)» · «Stop; revise the plan» · «Leave it red».

**Selected:** «Edit it as E12 (Recommended)»

**Notes, verbatim:**

delegate viola-overseer, technical, 2026-12-01T06:58:52Z: edit it as E12 — it is the same expectation class the operator's K1 word covers («Пишут все»: every start writes its kind, the pinned launch data gains the one key), missed by the plan's list, not a new decision. Record old beside new; add nothing else to that file. Entry 13's red is then the plan's wording (its fixed list of five files): record it so, and name the sixth file for the wrap. Before going on, grep every tracked test once more for a pinned launch data literal the list still misses and say the count.
