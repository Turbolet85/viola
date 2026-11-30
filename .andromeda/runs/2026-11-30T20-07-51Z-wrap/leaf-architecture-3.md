@leaf_group group=architecture-3
@leaf_read leaf=.claude/docs/services/viola.md lines=58
last: - `doc:architecture` · `.claude/rules/api.md` · `.claude/rul
@leaf_read leaf=.claude/docs/stack.md lines=66
last: 5. Commit as `chore: bump {tool} to {version}`
@leaf_read leaf=.claude/docs/workflow.md lines=67
last: This project uses a **reference-based** CLAUDE.md architectu
@leaf_edit n=1 leaf=.claude/docs/services/viola.md line=34 class=omission
leaf-text: `up`, `verify`, `revive --list`, `plugin install`; every other `revive`
source: ctr-d6isq7rt «contract/cli-verbs/switch · CLI verbs · switch — `viola switch <name> [--model <MODEL>] [--effort <EFFORT>] [--json]` takes at least one of `--model` and `--effort`, else a usage error, exit 2»
replace-with: `up`, `verify`, `switch`, `console`, `revive --list`, `plugin install`; every other `revive`
