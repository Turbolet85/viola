@task_prose part=session
The session changed the bound on a hook's frame write to the wrapper over the IPC channel: it used to be 500 ms for each blocked send, so a reader that kept taking bytes could hold the write open. It is now one total bound, 500 ms from the write's start or the spine deadline from the hook's start, whichever comes first.
The async-tier hook is now bounded too and writes the send-deadline detail on its hook-decision line when cut. Spine and dialog hooks already wrote it. A dialog hook's ask sets no cap.
Measured: on a Linux Unix stream socket a send timeout bounds neither one large write nor a write_all against a steady reader. Each waiting attempt now hands the socket at most 16 KiB. A steady-reader write ends near 0.51 s instead of 3 s.
The channel client's request reply thread now writes its channel-response diagnostics line before it returns the reply, so a hook's own hook-decision line never comes before it.
The verification harness boot takes an agent kind (only claude today, any other word a usage error with exit 2). Readiness, status, stamps and stand-in programs on a test PATH are now set per kind. The harness session and supervise records gain an agent member.
Retired: a private send-timeout mapping in the channel client. No product CLI output, refusal text, exit code, colour, terminal byte or user-facing string changed.
@task_file n=1 path=crates/viola-channel/src/frame.rs
what: the IPC channel's frame writer, holding the hook's bounded frame write: a total deadline, attempts of at most 16 KiB, and a cut mapped to send-deadline
@task_file n=2 path=crates/viola-channel/src/client.rs
what: the IPC channel client that a hook uses to reach its wrapper: the write cap, the bounded request and notify, and the channel-response diagnostics line written before the reply returns
@task_file n=3 path=src/cmd/hook.rs
what: the viola hook event and dialog calls: the spine-deadline cap on every tier's frame write and the async tier's send-deadline hook-decision detail
@task_file n=4 path=crates/viola-e2e/Cargo.toml
what: the e2e verification harness crate's manifest, now depending on the agent crate
@task_file n=5 path=Cargo.lock
what: the workspace lock file, one dependency edge added
@task_file n=6 path=crates/viola-e2e/src/bin/viola-harness.rs
what: the verification harness binary: its boot command takes an agent word, and any word outside the set is a usage error with exit 2
@task_file n=7 path=crates/viola-e2e/src/harness/boot.rs
what: the harness boot: per-kind readiness, stamps, and stand-in programs placed ahead of the inherited PATH
@task_file n=8 path=crates/viola-e2e/src/harness/supervise.rs
what: the harness supervisor that starts each wrapper with the agent word and the kind's stand-in child
@task_file n=9 path=crates/viola-e2e/src/harness/status.rs
what: the harness status derivation, per agent kind
@task_file n=10 path=crates/viola-e2e/src/harness/mod.rs
what: the harness session record, gaining the agent member
@task_file n=11 path=crates/viola-e2e/src/harness/session.rs
what: the harness session options used by e2e tests, gaining the agent kind
@task_file n=12 path=crates/viola-e2e/tests/cli.rs
what: the harness CLI tests, covering the boot agent-word usage error
@task_file n=13 path=crates/viola-e2e/tests/harness_lifecycle.rs
what: the harness lifecycle tests, covering the agent word passed to each wrapper
@task_file n=14 path=crates/viola-e2e/src/harness/cleanup.rs
what: the harness cleanup; only its unit-test session records take the agent member
@task_file n=15 path=crates/viola-e2e/tests/harness_tied.rs
what: the harness tied-session tests; only their session options take the agent member
@task_file n=16 path=crates/viola-e2e/src/harness/run/perf.rs
what: the harness perf session's boot options, which take the agent kind
@task_file n=17 path=tests/security_negatives_socket_dir.rs
what: the socket-directory security-negative test of a hook failing open, which now waits on the boot hook's hook-decision record before it counts lines
@task_item n=1 part=touches
Time bounds fall on the driver only, and never on the human: the hook frame write is a driver-side bound. It is now total, 500 ms from the write's start or the spine deadline from the hook's start, whichever first. Before, it was per blocked send. A row that lists the driver's bounds or their values is touched.
@task_item n=2 part=touches
Rows listing the bounded driver waits beside the compositor-read 5 s, window-wait 5 s, reap 10 s, open live-wait 30 s and dialog hold: the hook frame write now has its own total bound. A row that names it per blocked send is stale.
@task_item n=3 part=touches
viola hook event and dialog calls (the hook-call contracts): the hook still fails open. The async tier now also writes send-deadline when cut. The dialog call sets no write cap.
@task_item n=4 part=touches
Error bodies have a writer and a witness: send-deadline gains a writer, the async-tier hook. New tests witness it.
@task_item n=5 part=touches
Code words (the code word format, unlisted code words stay visible): send-deadline is an existing word with a wider set of writers. No new code word is added.
@task_item n=6 part=touches
Run diagnostics never reach the terminal, and zero viola bytes on the terminal: the channel-response and hook-decision diagnostics lines now come in a fixed order. They are still written off the terminal to role files.
@task_item n=7 part=touches
Plugin and IPC channel not assertable, and internal crates not assertable: the IPC channel crate's frame write and client changed. Only unit and integration tests cover them. No a11y assertion is added.
@task_item n=8 part=touches
Boundary tests sequenced on records: a hook test now waits on the boot hook's hook-decision record before it counts a role file's lines. The client's reply order makes that record-sequencing hold.
@task_item n=9 part=touches
No harsh timeouts without warning, and no time limit on the user: the new total bound cuts only a hook's write to its wrapper. That write fails open and never waits on a human.
@task_item n=10 part=touches
Zero flakiness, no retries: a pre-push red from a window in the channel-response line order was fixed in the product's order, not by a retry. One test wait added in error was reverted.
@task_item n=11 part=touches
CLI exit codes 2 (usage): the verification harness boot now refuses an agent word outside the set as a usage error with exit 2 and detail arguments. This is the harness's document, not the viola CLI's.
@task_fact n=1 slug=cognitive-accessibility
fact: A hook's frame write to its wrapper is bounded at 500 ms in total from the write's start, or by the spine deadline from the hook's start, whichever comes first. The bound falls on the hook, never the human. It applies to the spine, dialog and async tiers, and on a cut the hook fails open with send-deadline.
@task_item n=1 part=untouched
viola list board, caption, colour, SGR, dim, bold, amber and NAME truncation rows: no board output or colour changed.
@task_item n=2 part=untouched
CLI refusal layout, the unable and hint lines, one hint per code, and --json failure and refusal documents: no product refusal text or document changed.
@task_item n=3 part=untouched
viola run TUI passthrough, human keystrokes, the wheel, and focus, mouse and resize sequences: the passthrough and stdin classifier are unchanged.
@task_item n=4 part=untouched
viola --help, viola verify, wait, send, switch, up, link, unlink, revive and plugin install output contracts: no command output changed.
@task_item n=5 part=untouched
The screen-reader setups, the manual keyboard and Orca passes, and the console editing line: no change.
@task_item n=6 part=untouched
A11y tier, scope, CI workflow, the gate and its coverage and doctest requirements, and the structured violation JSON: no gate, workflow or a11y suite changed.
@task_item n=7 part=untouched
Absences (internationalization, touch surface, web or graphical frontend, rendered page): none gained or lost.
@task_item n=8 part=untouched
Start, frame-verb, MCP-tool and instance-unreachable refusals (socket-dir-refused, strict-modes-failed, server-verify-failed, call-deadline): their words and order are unchanged.
