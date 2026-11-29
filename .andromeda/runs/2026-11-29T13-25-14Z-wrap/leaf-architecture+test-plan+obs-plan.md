@leaf_group group=architecture+test-plan+obs-plan
@leaf_read leaf=.claude/docs/commands.md lines=90
last: - `scripts/agent-run.sh logs --instance <name> | jq -c 'select
@leaf_edit n=1 leaf=.claude/docs/commands.md line=23 class=stale
leaf-text: an unnamed one ended on purpose stays down
source: dec-g5ulvvft «an unnamed one only when its heartbeat predates the host boot and its events log holds no child-exited after its newest session-start, so a child that exited by itself stays down.»
replace-with: an unnamed one whose events log holds a child-exited after its newest session-start, its child having exited by itself, stays down
