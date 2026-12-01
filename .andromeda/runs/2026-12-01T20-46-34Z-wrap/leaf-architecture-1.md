@leaf_group group=architecture-1
@leaf_read leaf=.claude/docs/conventions.md lines=61
last: - For warnings and gotchas, see `.claude/docs/gotchas.md`
@leaf_read leaf=.claude/docs/services/viola-agent-claude.md lines=47
last: - `doc:architecture` [CLI Version Compatibility] · `.claude/
@leaf_read leaf=.claude/docs/services/viola-channel.md lines=45
last: - `doc:architecture` §Standard Contracts (Wrapper channel fr
@leaf_read leaf=.claude/docs/services/viola-core.md lines=43
last: - `.claude/docs/stack.md` · `.claude/docs/conventions.md` · 
@leaf_edit n=1 leaf=.claude/docs/conventions.md line=54 class=omission
leaf-text: and the root bin, `viola-agent-claude` and `viola-mcp` depend on it
source: dec-lsinj3df «viola-agent, the agent adapter contract crate, is sync and std-only and depends only on viola-core and third-party crates; the root bin, viola-agent-claude, viola-mcp and the test-only viola-e2e depend on it.»
replace-with: and the root bin, `viola-agent-claude`, `viola-mcp` and the test-only `viola-e2e` depend on it
@leaf_edit n=2 leaf=.claude/docs/services/viola-channel.md line=26 class=stale
leaf-text: A hook's frame write (`Client::request_until`) runs under the 500 ms `SEND_DEADLINE` send timeout, below the spine deadline, that cuts each blocked send moving no byte, never the write in total; the frame is always written once connected, the reply deadline bounding only the wait for the reply, and a cut write fails open with the send-deadline detail and makes no direct append.
source: dec-af4gafsg «A hook's frame write to its wrapper is bounded as a whole: it ends 500 ms after it starts or, on the event path, at the spine deadline from the hook's start, whichever comes first; a write that»
replace-with: A hook's frame write (`Client::request_until`) is bounded as a whole: it ends 500 ms (`SEND_DEADLINE`) after it starts or, on the event path, at the spine deadline from the hook's start, whichever comes first, handing the socket at most 16 KiB per waiting attempt, and a write that starts past that cap makes one attempt that does not wait; once connected the frame is always attempted, the reply deadline bounding only the wait for the reply, and a cut write fails open with the send-deadline detail and makes no direct append.
