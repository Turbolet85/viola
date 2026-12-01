@leaf_group group=architecture-3
@leaf_read leaf=.claude/docs/services/viola.md lines=58
last: - `doc:architecture` · `.claude/rules/api.md` · `.claude/rul
@leaf_read leaf=.claude/docs/stack.md lines=66
last: 5. Commit as `chore: bump {tool} to {version}`
@leaf_read leaf=.claude/docs/workflow.md lines=67
last: This project uses a **reference-based** CLAUDE.md architectu
@leaf_edit n=1 leaf=.claude/docs/services/viola.md line=33 class=stale
leaf-text: writes `hook.event` as a request once connected, always, even past the deadline (each blocked send moving no byte for 500 ms is cut, failing open with the `send-deadline` detail and no direct append)
source: dec-af4gafsg «A hook's frame write to its wrapper is bounded as a whole: it ends 500 ms after it starts or, on the event path, at the spine deadline from the hook's start, whichever comes first;»
replace-with: always attempts `hook.event` as a request once connected, its write bounded as a whole (it ends 500 ms after it starts or, on the event path, at the spine deadline from the hook's start, whichever comes first; a write that starts past that cap makes one attempt that does not wait; a cut write fails open with the `send-deadline` detail and no direct append)
