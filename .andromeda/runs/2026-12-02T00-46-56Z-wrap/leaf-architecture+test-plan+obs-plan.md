@leaf_group group=architecture+test-plan+obs-plan
@leaf_read leaf=.claude/docs/commands.md lines=90
last: - `scripts/agent-run.sh logs --instance <name> | jq -c 'sele
@leaf_edit n=1 leaf=.claude/docs/commands.md line=32 class=stale
leaf-text: [--process run|hook|mcp|cli]
source: ctr-d2mgpsqx «One of run, hook, mcp, cli, console; cli is a short-lived verb with a resolved instance, writing its own cli role file; console writes console.ndjson with or without an instance.»
replace-with: [--process run|hook|mcp|cli|console]
