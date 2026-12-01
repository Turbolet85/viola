@leaf_group group=architecture+security-plan
@leaf_read leaf=.claude/rules/api.md lines=42
last: - 2026-11-24: A verb that opens its log on a home it resolve
@leaf_edit n=1 leaf=.claude/rules/api.md line=20 class=stale
leaf-text: `hook.event` (notification, `{ts, event:{kind, data}, transcript?}`:
source: ctr-tkgvotyp «Sent by `hook`, a request answered `null` after the append from a spine or SessionEnd hook, id-less with no reply from an async-tier one; `{ts, event:{kind, data}, transcript?}`»
replace-with: `hook.event` (a request answered `null` after the append from a spine-tier or SessionEnd hook, an id-less notification with no reply from an async-tier one, `{ts, event:{kind, data}, transcript?}`:
