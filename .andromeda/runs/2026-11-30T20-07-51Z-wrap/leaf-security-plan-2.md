@leaf_group group=security-plan-2
@leaf_read leaf=.claude/rules/security.md lines=47
last: - 2026-11-24: A new verb that starts through `run::start` in
@leaf_edit n=1 leaf=.claude/rules/security.md line=16 class=omission
leaf-text: then resumes the session in place on the new pair.
source: dec-tyekqy4a «viola console runs every action as a child of its own executable with --home, the verb and the name, VIOLA_NAME and VIOLA_DIR removed, never through a shell and one child at a time»
replace-with: then resumes the session in place on the new pair; `viola console` runs every action as a child of its own executable (never a PATH lookup) with `--home`, the verb and the name, `VIOLA_NAME` and `VIOLA_DIR` removed, never through a shell and one child at a time, each output stream read under `MAX_FRAME` and each line escaped before it is drawn, and hands typed text to its verbs as data only (send's text on stdin unchanged, switch's words only as `--effort=` or `--model=` values never as flags, open's typed name as one argv element, answer's body a closed behaviour word on stdin).
