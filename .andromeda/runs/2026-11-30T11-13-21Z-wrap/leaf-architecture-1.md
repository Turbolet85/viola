@leaf_group group=architecture-1
@leaf_read leaf=.claude/docs/conventions.md lines=61
last: - For warnings and gotchas, see `.claude/docs/gotchas.md`
@leaf_read leaf=.claude/docs/services/viola-agent-claude.md lines=47
last: - `doc:architecture` [CLI Version Compatibility] · `.claude/
@leaf_read leaf=.claude/docs/services/viola-channel.md lines=45
last: - `doc:architecture` §Standard Contracts (Wrapper channel fr
@leaf_read leaf=.claude/docs/services/viola-core.md lines=43
last: - `.claude/docs/stack.md` · `.claude/docs/conventions.md` · 
@leaf_edit n=1 leaf=.claude/docs/conventions.md line=44 class=omission
leaf-text: Home resolution: `--home` → grandparent of `VIOLA_DIR` → `~/.viola/` (as landed,
source: dec-udlqlpkr «viola run passes the home to its claude child only through VIOLA_DIR and to its automatic verify child only through --home, so every per-home file follows it.»
replace-with: Home resolution: `--home` → grandparent of `VIOLA_DIR` → `~/.viola/`; `viola run` passes the home to its claude child only through `VIOLA_DIR` and to its automatic verify child only through `--home`, so every per-home file follows it (as landed,
