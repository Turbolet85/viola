@leaf_group group=architecture-1
@leaf_read leaf=.claude/docs/commands.md lines=90
last: - `scripts/agent-run.sh logs --instance <name> | jq -c 'sele
@leaf_read leaf=.claude/docs/conventions.md lines=61
last: - For warnings and gotchas, see `.claude/docs/gotchas.md`
@leaf_edit n=1 leaf=.claude/docs/commands.md line=23 class=omission
leaf-text: names given narrow the fleet, a name not scanned reads `not-taken`; `--dry-run` spawns nothing
source: ctr-uv2g64ih «names given narrow the fleet, each taken whenever gone, and a name not scanned reads not-taken»
replace-with: names given narrow the fleet, each taken whenever gone, a name not scanned reads `not-taken`; `--dry-run` spawns nothing
@leaf_edit n=2 leaf=.claude/docs/conventions.md line=40 class=omission
leaf-text: (names given narrow the fleet, a name not scanned reads `not-taken`; CLI-only, no MCP tool and no channel method)
source: ctr-uv2g64ih «names given narrow the fleet, each taken whenever gone, and a name not scanned reads not-taken»
replace-with: (names given narrow the fleet, each taken whenever gone, and a name not scanned reads `not-taken`; CLI-only, no MCP tool and no channel method)
