@leaf_group group=architecture-1
@leaf_read leaf=.claude/docs/conventions.md lines=61
last: - For warnings and gotchas, see `.claude/docs/gotchas.md`
@leaf_read leaf=.claude/docs/services/viola-agent-claude.md lines=47
last: - `doc:architecture` [CLI Version Compatibility] · `.claude/r
@leaf_read leaf=.claude/docs/services/viola-channel.md lines=45
last: - `doc:architecture` §Standard Contracts (Wrapper channel fra
@leaf_read leaf=.claude/docs/services/viola-core.md lines=43
last: - `.claude/docs/stack.md` · `.claude/docs/conventions.md` · `.
@leaf_edit n=1 leaf=.claude/docs/services/viola-channel.md line=26 class=omission
leaf-text: takes a busy deadline (`connect` = `connect_by(…, busy_deadline(now))`, 2 s).
source: dec-af4gafsg «A hook's frame write to its wrapper runs under a 500 ms send timeout, kept below the spine deadline, that cuts each blocked send moving no byte, never the write in total; a cut write fails open with the send-deadline detail and makes no direct append.»
replace-with: takes a busy deadline (`connect` = `connect_by(…, busy_deadline(now))`, 2 s). A hook's frame write (`Client::request_until`) runs under the 500 ms `SEND_DEADLINE` send timeout, below the spine deadline, that cuts each blocked send moving no byte, never the write in total; the frame is always written once connected, the reply deadline bounding only the wait for the reply, and a cut write fails open with the send-deadline detail and makes no direct append.
