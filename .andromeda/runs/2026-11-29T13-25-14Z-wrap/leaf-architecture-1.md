@leaf_group group=architecture-1
@leaf_read leaf=.claude/docs/conventions.md lines=61
last: - For warnings and gotchas, see `.claude/docs/gotchas.md`
@leaf_read leaf=.claude/docs/services/viola-agent-claude.md lines=47
last: - `doc:architecture` [CLI Version Compatibility] · `.claude/r
@leaf_read leaf=.claude/docs/services/viola-channel.md lines=45
last: - `doc:architecture` §Standard Contracts (Wrapper channel fr
@leaf_read leaf=.claude/docs/services/viola-core.md lines=43
last: - `.claude/docs/stack.md` · `.claude/docs/conventions.md` · `
@leaf_edit n=1 leaf=.claude/docs/services/viola-core.md line=20 class=omission
leaf-text: and again after a switch's `launch` line when the snapshot holds a window, log-only, never waking `wait`);
source: ctr-tiwssn2l «contract/normalised-event-kinds/child-exited · normalised event kinds · child-exited — `child-exited` is a normalised event kind, appended by the wrapper alone, log-only, that never wakes `wait`.»
replace-with: and again after a switch's `launch` line when the snapshot holds a window, log-only, never waking `wait`) and `child-exited` (`data` `{}`; `source: wrapper`, appended by the wrapper alone, log-only, never waking `wait`);
@leaf_edit n=2 leaf=.claude/docs/services/viola-channel.md line=26 class=omission
leaf-text: (`{ts, event:{kind, data}, transcript?}`, re-validated, appended
source: ctr-u5dkeywy «contract/hook-event/kind · channel hook.event · kind — One of session-start, prompt-submitted, turn-ended, session-end, activity, never a wrapper kind such as child-exited; data is an object;»
replace-with: (`{ts, event:{kind, data}, transcript?}`, re-validated, its kind never a wrapper kind such as `child-exited`, appended
@leaf_stands n=1 leaf=.claude/docs/conventions.md line=40
because: The `viola up` clause says it re-opens instances gone before the boot and takes a named one whenever gone, which dec-g5ulvvft still states; the child-exited test for unnamed ones is a selection detail the clause never claimed otherwise.
