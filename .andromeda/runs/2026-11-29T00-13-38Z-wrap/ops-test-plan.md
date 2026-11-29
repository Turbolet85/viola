@row_add n=1 row=decision/pty-key-after-screen-stands area=test-strategy fact=F1 detector=none
name: PTY keys given only once the previous screen stands
rule: A PTY test's key reader gives each key only once the previous mode's screen stands, under a bounded deadline and never a sleep.
why: A lone ESC read together with the next key decodes as one Alt sequence.
basis: fct-i4f7k27g
because: The chunk's console PTY cases adopt a key reader that waits for each mode's screen before the next key, a convention later PTY cases must keep.
@row_add n=2 row=decision/console-unit-cases-gate-on-board-reads area=test-strategy fact=F2 detector=none
name: Console unit cases synchronised on board reads
rule: Console unit cases synchronise on the board read's call count, never on time.
why: The console reads the board on a thread of its own.
basis: fct-njr7rsk3
because: The board read moved onto its own thread and the console unit cases were re-shaped to gate on its call count, a convention later console cases must follow.
@row_add n=3 row=decision/console-question-answer-witnessed-through-pause area=e2e-test-strategy fact=F3 detector=none
name: Console question answer witnessed end to end through pause
rule: Over the fakes the console's answer on a question is witnessed end to end only through pause; focus exiting 0 and the wheel line after it are held by a unit case and by the live reading v2-15.
why: Over the fakes a wrapper booted outside a stand-in terminal has no window by ancestry, so focus exits 1 there.
guard: console_run_answer_on_a_question_pauses_then_focuses
basis: fct-wziaa3dn
because: The chunk's pause-then-focus pair leaves focus 0 and the wheel line unwitnessed end to end over the fakes, a coverage limit the next console work must know.
