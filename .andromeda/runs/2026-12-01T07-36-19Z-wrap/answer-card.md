# Answer card — 2026-12-01-agent-selection-and-kind (wrap 2026-12-01T07-36-19Z)

## Q1 — the boundary widening the operator answered himself (rul-bznresq5)
His answer, on record: inputs#I2 (relayed verbatim by viola-overseer, read back 2026-12-01T06:31:07Z) —
**«Разрешаю (Recommended)»**: «`--agent` joins `open`'s closed argument allowlist AND `run`'s checked launch flags;
the rows he ratified on 2026-11-27 are amended with a Decisions Log entry at this chunk's wrap.»

The escalated operations lying wholly inside that answer:
- `ops-security-plan.md · decision/open-closed-argument-allowlist` · input-validation · fit: fits type 1 — `--agent
  claude` joins open's flag list.
  - old: «viola open takes only the name and the flags --parent, --role overseer|builder|worker, --cwd, --workspace,
    --model, --effort and --json, and the one word claude after the dashes; any other word, or a parent equal to the
    name, is exit 2 before any home read, log, pin or spawn.»
  - new: «… --model, --effort, --agent claude and --json, …» (the rest unchanged)
- `ops-main-security-plan.md · decision/launch-flags-checked` · input-validation · fit: fits type 1 — run's `--agent`
  joins the checked launch flags. The 300-char bound shortens the cell:
  - old: «viola run's, revive's, adopt's and switch's --model must be a model word, 1 to 64 bytes, a lowercase letter
    first, then lowercase letters, digits, dots and dashes, and --effort one of the five effort words of claude
    --help; a bad value is a usage error, exit 2, before anything is read.»
  - new: «viola run's, revive's, adopt's and switch's --model must be a model word (1 to 64 bytes: a lowercase
    letter, then lowercase letters, digits, dots, dashes), --effort one of claude --help's five effort words, and
    run's --agent a closed agent word; a bad value is exit 2 before anything is read.»

## Q2 — outside his answer: the hidden `viola hook --agent` (plain «Boundary widening», rul-r74hshif)
His «Разрешаю» names open's allowlist and run's launch flags; the hook's validated argv also admits `--agent` (default
`claude`; any other word a silent exit 0, nothing read or written; `plugin/hooks/hooks.json` passes none). The plan
named it and the P5 card (delegate viola-overseer, inputs#I3) approved it; no word of his covers it.
- `ops-architecture.md · contract/viola-cli-arguments/hook-agent` · occupied-resources · fit: fits type 3
- `ops-security-plan.md · decision/hook-unknown-event-silent-exit` · input-validation · fit: fits type 1

## Answers

As given (inputs#I6, relayed verbatim by viola-overseer):

Q1 (the answer card, `answer-card.md`) — «Confirm (Recommended)» — notes: the operator's OWN word, the overseer's question dialog, read back 2026-12-01T08:13:02Z: «Подтверждаю (Recommended)» — both rows shown to him old beside new, the shortened cell said to him (every condition on the model word and the effort kept; only the words «a usage error» fell out before «exit 2»); relayed verbatim by viola-overseer

Q2 (the hidden `viola hook --agent`) — «Allow (Recommended)» — notes: the operator's OWN word, the same dialog, read back 2026-12-01T08:13:02Z: «Разрешаю (Recommended)» — he was told the hook's --agent (default claude, another word a silent exit 0, hooks.json passing none), that the route line he approved read «on run, open, hook», and that the two rows describing it need his direct word; relayed verbatim by viola-overseer
