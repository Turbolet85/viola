@leaf_group group=architecture+security-plan
@leaf_read leaf=.claude/rules/api.md lines=43
last: - 2026-12-01: A stream's send timeout (`set_send_timeout`, L
@leaf_edit n=1 leaf=.claude/rules/api.md line=23 class=omission
leaf-text: they stand at the three seams, `cmd::client::connect`, `cmd::hook`'s `connect` and `viola-mcp`'s `frame`.
source: dec-af4gafsg «A hook's frame write to its wrapper is bounded as a whole: it ends 500 ms after it starts or, on the event path, at the spine deadline from the hook's start, whichever comes first;»
replace-with: they stand at the three seams, `cmd::client::connect`, `cmd::hook`'s `connect` and `viola-mcp`'s `frame`. A hook passes the channel client a 750 ms connect deadline; once connected it always attempts its frame, the write bounded as a whole (it ends 500 ms after it starts or, on the event path, at the spine deadline from the hook's start, whichever comes first; a write starting past that cap makes one attempt that does not wait; at most 16 KiB handed to the socket per waiting attempt), a cut write failing open with `send-deadline`, and the connect deadline then bounding only the wait for the reply.
