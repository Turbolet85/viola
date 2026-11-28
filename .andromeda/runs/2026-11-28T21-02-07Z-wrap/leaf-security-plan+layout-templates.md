@leaf_group group=security-plan+layout-templates
@leaf_read leaf=.claude/docs/gotchas.md lines=149
last: - For architectural decisions and their rationale, see `doc:a
@leaf_read leaf=CLAUDE.md lines=136
last: <!-- USER:session-learnings end -->
@leaf_edit n=1 leaf=CLAUDE.md line=34 class=omission
leaf-text: security refusals go only to automation (`send` / `answer`), never to the human;
source: dec-qqb3py4s «except: The fleet console shows a refused action's refusal to the human who typed it: the refusals shown are the verb's own lines, with no origin change.»
replace-with: security refusals go only to automation (`send` / `answer`), never to the human (save the fleet console, which shows a refused action's refusal, the verb's own lines with no origin change, to the human who typed it);
