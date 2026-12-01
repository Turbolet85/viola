@leaf_group group=security-plan-2
@leaf_read leaf=.claude/rules/security.md lines=47
last: - 2026-11-24: A new verb that starts through `run::start` in
@leaf_edit n=1 leaf=.claude/rules/security.md line=22 class=omission
leaf-text: Shared validators live in `viola-core` (the three exceptions:
source: dec-l6xjtjkh «decision/agent-contract-shared-validators · Dialog and typed-text validators in the contract crate — Dialog response parsing, the closed dialog kind and answer behaviour enums and the typed-text line-ending normalisation live in»
replace-with: Shared validators live in `viola-core` (the exceptions: dialog response parsing, the closed dialog kind and answer behaviour enums and the typed-text line-ending normalisation live in the agent contract crate `viola-agent`, which adapters re-export rather than declare their own;
@leaf_edit n=2 leaf=.claude/rules/security.md line=24 class=stale
leaf-text: (`viola_agent_claude::hook::typed_text`; it holds no CR
source: dec-l6xjtjkh «decision/agent-contract-shared-validators · Dialog and typed-text validators in the contract crate — Dialog response parsing, the closed dialog kind and answer behaviour enums and the typed-text line-ending normalisation live in»
replace-with: (`viola_agent::typed_text`, re-exported by the Claude adapter; it holds no CR
