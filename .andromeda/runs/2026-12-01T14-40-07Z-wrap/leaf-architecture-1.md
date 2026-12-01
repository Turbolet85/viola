@leaf_group group=architecture-1
@leaf_read leaf=.claude/docs/conventions.md lines=61
last: - For warnings and gotchas, see `.claude/docs/gotchas.md`
@leaf_read leaf=.claude/docs/services/viola-agent-claude.md lines=47
last: - `doc:architecture` [CLI Version Compatibility] · `.claude/
@leaf_read leaf=.claude/docs/services/viola-channel.md lines=45
last: - `doc:architecture` §Standard Contracts (Wrapper channel fr
@leaf_read leaf=.claude/docs/services/viola-core.md lines=43
last: - `.claude/docs/stack.md` · `.claude/docs/conventions.md` ·
@leaf_edit n=1 leaf=.claude/docs/conventions.md line=45 class=omission
leaf-text: `claude_env_keep` (the R8 pass-list of `CLAUDE*` names, an array
source: dec-ysshfvlo «A name listed in config.json claude_env_keep is kept for a claude child alone, unless it is an identity-floor name.»
replace-with: `claude_env_keep` (the R8 pass-list of `CLAUDE*` names, kept for a claude child alone, an array
@leaf_edit n=2 leaf=.claude/docs/services/viola-agent-claude.md line=6 class=omission
leaf-text: holds `DEFAULT_PAIR`, the one compiled default model and effort pair, with
source: dec-bkfjgmje «The compiled default model and effort pair is one named constant, DEFAULT_PAIR, in the Claude agent crate, declared by the Claude adapter as its default»
replace-with: holds `DEFAULT_PAIR`, the one compiled default model and effort pair, declared by the Claude adapter as its default, with
@leaf_edit n=3 leaf=.claude/docs/services/viola-agent-claude.md line=28 class=omission
leaf-text: every inherited `CLAUDE*` name (matched exactly) is removed unless it is in `config.json` `claude_env_keep`
source: dec-wkwptjhn «every inherited CLAUDE* name, matched exactly, removed unless config.json claude_env_keep names it, which a claude child alone honours.»
replace-with: the child's strip is the adapter's own strip joined with a floor every adapter's child gets: every inherited `CLAUDE*` name (matched exactly) is removed unless it is in `config.json` `claude_env_keep`, which a claude child alone honours
@leaf_stands n=1 leaf=.claude/docs/conventions.md line=18
because: The line states the ViolaName shape, not the model word, so the model word's widened characters leave it true.
@leaf_stands n=2 leaf=.claude/docs/conventions.md line=40
because: The line calls `--model` a model word without restating its characters, which ctr-3ybjyp2h still defines.
@leaf_stands n=3 leaf=.claude/docs/conventions.md line=13
because: CLAUDE_CONFIG_DIR's value is still read by verify and the run, revive and adopt start only when claude_env_keep keeps it, as dec-opfbpjfx's except still says.
@leaf_stands n=4 leaf=.claude/docs/services/viola-agent-claude.md line=11
because: The line only lists IDENTITY_FLOOR and plan_strip among the crate's items and claims nothing about whose child the keep list serves.
@leaf_stands n=5 leaf=.claude/docs/services/viola-agent-claude.md line=23
because: The line names the R8 identity floor as a compiled ledger row, which no changed row contradicts.
@leaf_stands n=6 leaf=.claude/docs/services/viola-core.md line=6
because: The line states the code word shape of is_code_word, not the model word, so the model word's change leaves it true.
@leaf_stands n=7 leaf=.claude/docs/services/viola-core.md line=23
because: The line states the ViolaName shape, not the model word, so the model word's widened characters leave it true.
