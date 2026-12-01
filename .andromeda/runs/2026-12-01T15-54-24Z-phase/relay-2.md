# Fork 4 and fork 4b — the answers, through the overseer's question dialog (P5 card 2 of 2026-12-01-diagnostics-schema-for-adapters)

## Fork 4 — the write bound
Question: once a spine hook always writes its frame (fork 2), the write can block on a wrapper that stopped reading
(a hook frame up to 16 MiB, a Unix socket holding about 176 KiB). How should that write be bounded?
Options, in order: «500 ms, existing word (Recommended)» · «500 ms, new word» · «No bound».

Answer: «500 ms, new word». Notes, verbatim: the operator's own word, the overseer's question dialog, read back
2026-12-01T16:54:39Z: «500 мс, новое слово (Recommended)» — a 500 ms bound on the write from its start, a cut-off write
under its own hook-decision detail word, its emitter built in this chunk. He was told: a stalled wrapper still loses the
event, as today; the worst case stays under SessionEnd's 1.5 s and the CLI's 5 s; the chunk and its wrap grow by the
word's schema, obs, security and fail-open rows. The word's exact spelling is a technical choice: send-deadline unless a
master's naming rule says otherwise.

## Fork 4b — the a11y rows' «Eight time bounds»
Question: should a11y-plan · decision/time-bounds-never-on-human and decision/time-bounds-fall-on-the-driver name the
hook's 750 ms reply deadline and the new send bound?
Options, in order: «Leave the eight as is (Recommended)» · «Name the hook bounds».

Answer: «Leave the eight as is (Recommended)». Notes, verbatim: the driving overseer's technical answer: the rows stay
as they are; the plan drops their expected amendment.
