@leaf_group group=masters
@leaf_read leaf=.claude/docs/gotchas.md lines=149
last: - For architectural decisions and their rationale, see `doc:
@leaf_read leaf=CLAUDE.md lines=136
last: <!-- USER:session-learnings end -->
@leaf_edit n=1 leaf=CLAUDE.md line=7 class=stale
leaf-text: a keyboard-driven terminal fleet console is planned, not built, and there is no web or graphical frontend
source: ctr-pmmvureb «contract/cli-verbs/console · CLI verbs · viola console — Shows the terminal fleet console in the human's terminal; it takes no argument, the global `--home` only and no `--json`»
replace-with: a keyboard-driven terminal fleet console (`viola console`) shows the fleet in the human's terminal, and there is no web or graphical frontend
