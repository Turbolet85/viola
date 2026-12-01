@task_prose part=chunk
Admits the diagnostics vocabulary the adapter seam needs, through Decisions Log entries and the diag-line schema: a new process role beside run, hook, mcp, cli and console; a child subject for an adapter's child that is not Claude; emitted-kind words; and parser words of the parse-rejected parser enum.
Adds the rule, held by a test, that the code's event-kind enum and the schema's event enum stay equal.
Research first says which of those words this entry can add and witness now, with only the claude adapter in the tree, and which would name a kind no build emits yet.
Adds no emitter and no new runtime path, and does not widen the Claude adapter crate.
Also takes up the intermittent CI red (case wait_human_lines_are_linear timed out waiting for the session-start record). It re-reads what the case waits for and what writes the missing record, and names either a cause, a mend and a case that fails for that cause, or an OPEN residual.
@task_file n=1 path=schemas/diag-line.v1.json mark=edits
what: the diag-line schema, the closed vocabulary of every diagnostics line — edits: the process role enum, the closed subject enum, the event enum, the parse-rejected parser enum
@task_file n=2 path=schemas/diag-detail.v1.json mark=edits
what: the diag-detail schema, the closed detail words of a diagnostics line — edits: the same enum where the detail schema carries it
@task_file n=3 path=tests/cli_wait_last.rs mark=re-reads
what: the CLI wait and last check whose case wait_human_lines_are_linear failed in CI waiting for the session-start record
@task_file n=4 path=tests/support/watch.rs mark=re-reads
what: the test watch helper whose bounded wait for the session-start record timed out (events 3)
@task_item n=1 part=needs
The diagnostics process-log line's closed process role gains one role beside run, hook, mcp, cli and console. Its name, and which process writes under it, are closed at P3.
@task_item n=2 part=needs
The closed diag-line subject enum gains a child subject for an adapter's child that is not Claude, beside the claude-child subject or replacing it (closed at P3).
@task_item n=3 part=needs
The new words are emitted-kind words (the kinds an adapter's emitter reports) and parser words of the parse-rejected line's closed parser enum. Every word stays a closed word of the schema; no free text or upstream value enters a diagnostics line through them.
@task_item n=4 part=needs
A new test holds the code's event-kind enum and the schema's event enum equal, so a word cannot enter one without the other.
@task_item n=5 part=needs
Each admitted word is entered through a Decisions Log entry of the master that owns it. A closed word no build can emit is not added ahead of its emitter unless P3 closes otherwise.
@task_item n=6 part=needs
The never-log floor stands over the new words and the lines that would carry them: no CLAUDE values, no credentials, no hook payload or transcript content, no paths. User content goes only to diagnostics, and only under the default-deny field rule.
@task_item n=7 part=needs
No Claude-specific shape leaves the Claude adapter crate. The new child subject and emitted-kind words are adapter-neutral, and the API-error classes stay inside the adapter.
@task_item n=8 part=needs
A recorded child subject, process role or agent kind word is a label in diagnostics. It authenticates nothing and is never used as an identity or a target.
@task_item n=9 part=needs
Parse-rejected lines come from tolerant parsing of child output and hook or MCP input. A new parser word names which parser refused, and carries no rejected text and no parser error chain.
@task_item n=10 part=needs
CI red research: what the SessionStart hook does when it waits for the wrapper's reply to the append, and whether it failed open. That means reading whether the failed run's log names a hook-decision detail (deadline, channel-unreachable or another), a deadline, or a late append.
@task_item n=11 part=needs
A mend for the CI red comes with a case that fails for the named cause on today's tree. A mend that only lengthens a wait is a fork for the overseer, shown with its measurement. The case is never re-run for green.
@task_item n=12 part=needs
Host bound for research and proof: no real claude, agy, pi or hermes CLI, no live rig arm, no window, no mutation run. Every new test runs against the fake agent under its own home.
@task_standing n=1
convention: every new test uses its own test home, never the user's viola home or the Claude home, and removes only directories it created
home: secret-management · security-anti-patterns
@task_standing n=2
convention: any test-only seam a new test needs lives only under the fake-agent test feature and is compiled out of release
home: security-anti-patterns
@task_standing n=3
convention: a new diagnostics word or log line holds closed words and counts only, under the never-log floor and with upstream text never interpolated
home: bootstrap-phases-derive-for-route-setup-project
@task_standing n=4
convention: a new fixture follows recorded fixture hygiene, scrubbed of paths, usernames and emails or refused whole
home: data-protection · security-anti-patterns-never-do-these
@task_item n=1 part=not_needed
The MCP tool contracts, MCP stdin caps and MCP tool inputs: the chunk adds no tool and changes no MCP input.
@task_item n=2 part=not_needed
The wrapper channel methods and the channel frame params: the chunk adds no method and changes no frame.
@task_item n=3 part=not_needed
The revive --json codes, verify refusal codes and verify probe residuals: no revive or verify surface changes.
@task_item n=4 part=not_needed
The pinned binary, pinned folder and plugin file placement rows: nothing is placed, re-hashed or rewritten.
@task_item n=5 part=not_needed
The window, Hyprland recorder, focus and open rows: no window step is touched.
@task_item n=6 part=not_needed
The send and paste text character sets, and the bracketed paste rules: no typed text path changes.
@task_item n=7 part=not_needed
The rmcp feature set and the release, attestation and self-update rows in api-security and dependency-security: no dependency or release stage is added.
@task_item n=8 part=not_needed
The live rig arm rows (HB, KR, MB, MCP, SF, wake, context): live arms are out of this chunk's host.
@task_item n=9 part=not_needed
The absences of a hosting, database, webhook, file upload or user account surface: none is approached.
