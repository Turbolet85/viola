@task_prose part=chunk
First, the carry: the hook's frame write to the wrapper's channel gets a TOTAL bound — it ends, written whole or cut and read as send-deadline, within 500 ms of the write's start whatever the reader's pace, replacing today's per-blocked-send timeout that a slow but steady reader can hold past 500 ms.
A new witness proves it: a slow steady reader endpoint taking a few bytes at a time and never stalling 500 ms, red on today's tree, made deterministic by a bounded reading, never by a sleep-timed race.
Then the entry: the test harness's boot takes an agent choice (--agent), its readiness wait and its status document read per the booted adapter's kind, and a booted session whose adapter takes no verify stamp is admitted as unstamped.
A fake stand-in program is put first on a test PATH so no test reaches a real agent CLI through PATH; only the claude adapter exists in code today.
At the wrap the send-deadline rows of the plans are amended again on a new answer card.
@task_file n=1 path=crates/viola-channel/src/client.rs mark=edits
what: the channel client the hook's frame write goes through, holding the hook frame send bound — edits: SEND_DEADLINE and the socket send timeout set from it
@task_file n=2 path=crates/viola-e2e/src/harness/boot.rs mark=edits
what: viola-harness's boot of a test session and its readiness wait — edits: boot taking the agent choice, the readiness wait per adapter kind
@task_file n=3 path=crates/viola-e2e/src/harness/status.rs mark=edits
what: viola-harness's status and its JSON document — edits: the status document read per adapter kind, the unstamped session's status
@task_file n=4 path=crates/viola-e2e/src/harness/cleanup.rs mark=edits
what: viola-harness's cleanup of what a boot created, and its JSON
@task_file n=5 path=scripts/agent-run.sh
what: the thin shim over viola-harness, its contract unchanged
@task_item n=1 part=needs
The hook frame write's send bound: 500 ms in total from the write's start, the write ending whole or cut; a cut write is read by the hook as the hook-decision detail send-deadline.
@task_item n=2 part=needs
A hook whose frame write is cut still fails open to the human: it writes no stderr, exits zero, and its refusal never blocks the human.
@task_item n=3 part=needs
The bounded write sits after the client's own checks: the socket-directory check, the strict-modes check and the server verification still come before any frame byte, and a refused peer still gets no frame.
@task_item n=4 part=needs
The slow steady reader witness: a test-only endpoint the test binds itself, in a per-user owner-only socket directory never at the temp root, exclusive bind, under the test's own home; it never drives a foreign peer.
@task_item n=5 part=needs
Any test seam the witness needs to slow the reader or time the write stays test-only, under the fake-agent feature, compiled out of the release build.
@task_item n=6 part=needs
The harness boot's agent choice is CLI input checked before use, to a closed set of adapter kinds; the recorded agent kind authenticates nothing and is kept where agent kind already lives.
@task_item n=7 part=needs
Readiness per adapter kind: the boot's readiness wait reads its session's output bounded and by deadline, against compiled literals, and fails to unknown rather than trusting free text.
@task_item n=8 part=needs
Unstamped sessions: a session whose adapter takes no viola verify stamp; the harness writes no stamp (only viola verify writes the stamps file), reads stamps only through the strict-modes check, and the unverified-CLI gate and the rule that dialog answers need a verify stamp still hold for an unstamped session.
@task_item n=9 part=needs
The status document per adapter kind: the harness's JSON carries closed words and counts, no paths, pids, ids or upstream text, and its error messages interpolate nothing.
@task_item n=10 part=needs
The fake stand-in program first on a test PATH: child processes trust PATH, so the test PATH is the test's own and the stand-in is a test-only binary the release build refuses; no real claude, agy, pi or hermes is started.
@task_item n=11 part=needs
Real agent CLIs run only locally, never in CI; CI holds no secrets and starts no real CLI.
@task_item n=12 part=needs
Children the harness boots get the hermetic child environment: inherited CLAUDE credentials stripped by name, parent identity variables stripped, nothing launched as root.
@task_item n=13 part=needs
Harness cleanup removes only the directories the test created, follows only a safe linked e2e-home base, and never touches the e2e-home backing.
@task_item n=14 part=needs
At the wrap, the hook-decision detail send-deadline contract is amended again to read the total bound from the write's start.
@task_standing n=1
convention: every new test runs under its own home, never the user's viola home or Claude home
home: secret-management
@task_standing n=2
convention: every new test-only program or seam stays out of the release build, behind the test-only feature
home: threat-model-summary · input-validation
@task_standing n=3
convention: every new environment read, seam or channel endpoint needs a log entry
home: security-anti-patterns-never-do-these
@task_standing n=4
convention: every new log or diagnostics line holds closed words and counts only, no user content, no CLAUDE values, owner-only files
home: bootstrap-phases-derive-for-route-setup-project
@task_standing n=5
convention: every new CI artifact a test leaves is gated by the artifact canary scan
home: bootstrap-phases
@task_item n=1 part=not_needed
The MCP server's tools, their inputs, structuredContent and isError rows: the chunk adds or changes no MCP tool.
@task_item n=2 part=not_needed
Typed text, paste character sets, send and answer refusals, and the bracketed paste: the chunk types nothing into a session.
@task_item n=3 part=not_needed
The wheel, human typing, pause and release, and the release-from-driver refusal: no driver or wheel behaviour changes.
@task_item n=4 part=not_needed
revive, its arguments and its --json codes, the replayed snapshot and the recorded cwd: the chunk revives nothing.
@task_item n=5 part=not_needed
link and unlink, their verbs, exit codes and event lines: no link behaviour changes.
@task_item n=6 part=not_needed
viola console, its key reader, editing line and action children: the console is not touched.
@task_item n=7 part=not_needed
The live rig's arms and their captures, and the live plugin-install rounds: no live arm runs and none is changed.
@task_item n=8 part=not_needed
Window placement, focus, open and the Hyprland recorder: the chunk opens no window.
@task_item n=9 part=not_needed
viola verify's probes, their residuals, fixture refusal codes and trusted-folder rules: the chunk runs no verify and changes none of its probes.
@task_item n=10 part=not_needed
Absences of a network listener, hosting, database, accounts or secret manager: the chunk adds no such surface.
