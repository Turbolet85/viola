@task_prose part=chunk
viola hook's event path stops sending hook.event to the wrapper as a fire-and-forget notification and sends it as a channel request instead.
The hook exits only once the wrapper has answered after appending the event to the events log, inside the hook's 750 ms deadline, so two back-to-back hook events land in the order their hooks ran.
Past the deadline, or with no answer, the hook fails open as today (exit 0, no stdout or stderr byte) and records one new closed fail-open detail word.
It adds a deterministic test that forces the interleaving and fails on today's tree for the race's own reason, and keeps the existing strict-order hook test as the witness the fix mends.
P3 re-measures the wrapper's reply to a hook.event request, the hook's time budget under the spine deadline, and what still depends on the old fire-and-forget delivery.
@task_file n=1 path=src/cmd/hook.rs mark=edits
what: the viola hook command, the hook client that delivers hook events and dialogs to the wrapper over the channel and fails open to the human — edits: the deliver path for hook.event, its deadline and its fail-open arm
@task_file n=2 path=tests/hook_events.rs mark=re-reads
what: the hook events test whose case hook_stop_failure_names_the_cause_of_each_cli_error_word reads the stop-failure causes in strict events-log order, kept unedited as the witness of the hook-order race
@task_item n=1 part=needs
The wrapper channel method hook.event changes from a notification to a request that the hook waits on. The wrapper's existing reply (null, after the append) becomes the acknowledgement that crosses back to the hook. This widens the hook.event channel boundary, and the operator's word covers that widening alone.
@task_item n=2 part=needs
The hook.event channel frame keeps its params and its wrapper-side re-validation. The wrapper still re-validates every input and drops an invalid hook frame. Sending the frame as a request changes only the frame's form and the reply. It does not change what the wrapper appends or the events log's line shape.
@task_item n=3 part=needs
The hook's wait for the reply is bounded by the hook's 750 ms deadline and must stay inside the spine deadline and the spine hook budget. A frame that went out but got no answer in time ends the wait. The hook never blocks the CLI past its deadline.
@task_item n=4 part=needs
A new fail-open arm for an unanswered or late request follows the hooks-fail-open floor. It exits 0, writes no stdout or stderr byte and never blocks the human. No other behaviour of the fail-open floor changes.
@task_item n=5 part=needs
The new fail-open cause adds one closed detail word to the hook-decision detail boundary, next to channel-unreachable, malformed-json, oversize-stdin, server-verify-failed and socket-dir-refused. It is a code word only and holds no path, pid, id, payload text or upstream error text.
@task_item n=6 part=needs
The hook now reads a reply from the wrapper, so the client-side reply rules apply to the event path. The read is bounded and capped at the frame limit, as the hook dialog reply read is. The hook reads the reply as closed values or code words only. A wrapper fault or error reply is sanitised and turns into the fail-open arm, never into output.
@task_item n=7 part=needs
The request still goes out only after the hook's existing client checks, in their order: the instance and strict-modes check first, then the socket-directory check, then server verification, before any frame. A refused hook still writes no frame. Only a Matches server verdict lets the request out.
@task_item n=8 part=needs
The hook payload stays content: the hook's tolerant parsing, its closed security fields and its silent exit on an unknown event are unchanged by the new delivery. Nothing from the payload or the reply goes to stderr, stdout or the process log beyond closed words.
@task_item n=9 part=needs
The change must not add a channel method or a listener and must not widen the boundary any further. The only widening allowed is the reply crossing back to the hook. Any further widening is asked of the operator and the chunk stops.
@task_item n=10 part=needs
The deterministic order witness may need a test-only seam to force the interleaving (for example a delay in the wrapper's pump or hook path). Such a seam stays under the fake-agent test feature and is compiled out of the release build.
@task_item n=11 part=needs
The new tests and the order witness run against the fake agent in their own test homes. They use no real claude CLI, no live start, no window and no CI secret.
@task_item n=12 part=needs
The order the wrapper's turn and wheel logic reads from the events log is the subject of the fix. That covers the running-turn mark and the fired-wake relabel of a human prompt that confirms a wheel take. The wrapper's wheel and human-input rules are read, not changed.
@task_standing n=1
convention: each new test runs in its own viola home and never touches the user's home or the e2e-home backing
home: secret-management
@task_standing n=2
convention: each new test seam exists only under the fake-agent test feature and is compiled out of release
home: security-anti-patterns
@task_standing n=3
convention: each new log line or detail word holds closed code words and counts only, never user content, upstream text or paths
home: bootstrap-phases-derive-for-route-setup-project
@task_standing n=4
convention: each new test runs in CI with no secrets and no real claude CLI
home: threat-model-summary
@task_item n=1 part=not_needed
The MCP server's tools, their inputs, structuredContent and isError results, and the MCP stdin line cap: the chunk changes no MCP tool.
@task_item n=2 part=not_needed
viola revive and its --json codes, the revive list, and the recorded cwd or session id on the child argv: revive is untouched.
@task_item n=3 part=not_needed
viola verify, its probes, its stamps, its fixture scrubbing and its refusal codes: no verify run and no recorded fixture is part of the chunk.
@task_item n=4 part=not_needed
The send, answer and paste-text rules: the bracketed paste, the paste and dialog free-text character sets, and the empty-text and control-character refusals. The chunk changes no typed-text path.
@task_item n=5 part=not_needed
Live rig arms, live plugin-install rounds and the r-series scripts: the chunk does no live start.
@task_item n=6 part=not_needed
Window placement, focus, open and the Hyprland recorder rules: no window is involved.
@task_item n=7 part=not_needed
The pinned binary and plugin files, the marketplace tree, the trust record and the Claude home rules: the chunk does not install or place anything.
@task_item n=8 part=not_needed
The rules that keep the recorded agent kind, launch pair, lineage, link names and window record in the snapshot and the event log: the chunk records none of them.
@task_item n=9 part=not_needed
The link, unlink, pause, release and switch channel methods and their CLI verbs, refusals and exit codes: only hook.event changes.
@task_item n=10 part=not_needed
The console's key reader, editing line and action children: the console is untouched.
@task_item n=11 part=not_needed
The release workflow, dist attestations, self-update and crate publishing: the chunk adds no release step.
