@leaf_group group=architecture-1
@leaf_read leaf=.claude/docs/conventions.md lines=61
last: - For warnings and gotchas, see `.claude/docs/gotchas.md`
@leaf_read leaf=.claude/docs/services/viola-agent-claude.md lines=47
last: - `doc:architecture` [CLI Version Compatibility] · `.claude/
@leaf_read leaf=.claude/docs/services/viola-channel.md lines=45
last: - `doc:architecture` §Standard Contracts (Wrapper channel fr
@leaf_read leaf=.claude/docs/services/viola-core.md lines=43
last: - `.claude/docs/stack.md` · `.claude/docs/conventions.md` · 
@leaf_edit n=1 leaf=.claude/docs/services/viola-channel.md line=21 class=stale
leaf-text: (+ notification `hook.event`)
source: ctr-tkgvotyp «Sent by `hook`, a request answered `null` after the append from a spine or SessionEnd hook, id-less with no reply from an async-tier one»
replace-with: (+ `hook.event`, a request answered `null` after the append from a spine or SessionEnd hook, an id-less notification with no reply from an async-tier one)
@leaf_edit n=2 leaf=.claude/docs/services/viola-channel.md line=24 class=stale
leaf-text: Only `hook.event` may be id-less.
source: ctr-u5mveqso «Sent id-less with no reply only by an async-tier hook; a spine-tier or SessionEnd hook sends it as a request answered null.»
replace-with: Only an async-tier hook's `hook.event` may be id-less; a spine-tier or SessionEnd hook sends it as a request answered `null`.
@leaf_edit n=3 leaf=.claude/docs/services/viola-channel.md line=26 class=omission
leaf-text: The wrapper serves `hook.event` (`{ts, event:{kind, data}, transcript?}`, re-validated,
source: dec-hielejn6 «A spine-tier or SessionEnd hook sends hook.event as a request and waits, inside its one hook deadline, for the wrapper's null reply written after the event line is appended»
replace-with: The wrapper serves `hook.event` (`{ts, event:{kind, data}, transcript?}`, re-validated, a request from a spine-tier or SessionEnd hook answered `null` after the event line is appended,
@leaf_edit n=4 leaf=.claude/docs/conventions.md line=20 class=stale
leaf-text: `ts` on every instance event and the `hook.event` frame (request frames carry no instant)
source: dec-u4y5h6gf «Every instance event, and the `hook.event` frame, request or notification, carries its own instant in the field `ts`; other request frames carry no instant»
replace-with: `ts` on every instance event and the `hook.event` frame, request or notification (other request frames carry no instant)
