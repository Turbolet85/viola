@leaf_group group=architecture+security-plan+layout-templates+test-plan+obs-plan
@leaf_read leaf=.claude/docs/gotchas.md lines=149
last: - For architectural decisions and their rationale, see `doc:a
@leaf_read leaf=CLAUDE.md lines=136
last: <!-- USER:session-learnings end -->
@leaf_edit n=1 leaf=.claude/docs/gotchas.md line=94 class=omission
leaf-text: the R8 rule: `viola-agent-claude::plan_strip` removes every inherited `CLAUDE*` name matched exactly, except a name in `config.json` `claude_env_keep`, and always every `IDENTITY_FLOOR` name
source: dec-opfbpjfx «Every inherited CLAUDE* name is removed from every adapter's child, the adapter's own strip joined to that floor, except a name in claude_env_keep for a claude child alone, and the identity floor is removed»
replace-with: the R8 rule: every adapter's child loses every inherited `CLAUDE*` name matched exactly (a floor joined with the adapter's own strip), except a name in `config.json` `claude_env_keep`, which a `claude` child alone honours, and always every `IDENTITY_FLOOR` name
@leaf_stands n=1 leaf=CLAUDE.md line=38
because: The line names only CLAUDE_CONFIG_DIR's value read by verify and the run, revive and adopt start when claude_env_keep keeps it, which dec-opfbpjfx's except cell still states unchanged; the pass only scoped claude_env_keep to a claude child, the one adapter those reads serve.
