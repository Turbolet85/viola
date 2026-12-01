@task_prose part=session
The session bounded the hook's frame write in total: every write of a hook frame now ends by 500 ms from its start or the spine deadline from the hook's start, whichever comes first, with one attempt that does not wait once that cap has passed.
A measurement showed that one large write is not bounded by a socket send timeout on Linux, so each waiting attempt now hands the socket at most 16 KiB.
The async-tier hook's activity notify is now bounded too (it had no bound before), and a cut on it now writes the hook-decision detail send-deadline instead of channel-unreachable. The hook verb still fails open and stays silent.
The channel client's request now writes its own channel-response diagnostics line before it returns the reply, so a hook's own later hook-decision line never comes before it.
The verification harness (a test tool, not the viola CLI) got boot --agent with the closed adapter-kind word, defaulting to claude. Readiness, status, stamping and the fake stand-in programs now work per adapter kind, and its session and supervise records hold an agent member.
Nothing was retired but a private send-timeout mapping helper in the channel client. No viola product command, output, exit code, colour or config changed.
@task_file n=1 path=crates/viola-channel/src/frame.rs
what: the channel's frame codec, which writes and reads one length-delimited frame on the local socket. It now has the bounded frame write: a total cut, at most one non-waiting attempt past the cut, waiting attempts of at most 16 KiB, and a blocked or timed-out write mapped to the send-deadline error
@task_file n=2 path=crates/viola-channel/src/client.rs
what: the channel client the hook uses to reach its instance (request, bounded request, notify). It gains a write cap, writes each bounded request and notify under the total send bound, and writes its channel-response line before it hands back the reply
@task_file n=3 path=src/cmd/hook.rs
what: the hook verb (viola hook), the fail-open hook handler for every tier. Its delivery caps the frame write at the spine deadline from the hook's start, and the async tier's activity notify maps a send cut to the hook-decision detail send-deadline
@task_file n=4 path=crates/viola-e2e/Cargo.toml
what: the end-to-end test crate's manifest, which gains the workspace adapter crate as a dependency
@task_file n=5 path=Cargo.lock
what: the workspace lockfile, which gains one internal dependency edge
@task_file n=6 path=crates/viola-e2e/src/bin/viola-harness.rs
what: the verification harness's own command line (viola-harness, a test tool), whose boot now takes --agent with the closed adapter-kind word; any other word gives the harness's usage document and exit 2
@task_file n=7 path=crates/viola-e2e/src/harness/boot.rs
what: the verification harness's session boot: the closed set of adapter kinds, readiness per kind, stamping per kind, the fake stand-in programs planted per kind ahead of the inherited PATH, and the unstamped session
@task_file n=8 path=crates/viola-e2e/src/harness/supervise.rs
what: the verification harness's supervisor, which spawns each wrapper with --agent before -- and names the child as the stand-in program for the kind
@task_file n=9 path=crates/viola-e2e/src/harness/status.rs
what: the verification harness's status derivation (ready and so on), now chosen per adapter kind; the status document is unchanged
@task_file n=10 path=crates/viola-e2e/src/harness/mod.rs
what: the verification harness's session record (session.json), which gains the agent member
@task_file n=11 path=crates/viola-e2e/src/harness/session.rs
what: the verification harness's session options for test sessions, which gain the adapter kind (claude by default)
@task_file n=12 path=crates/viola-e2e/src/harness/cleanup.rs
what: the verification harness's session cleanup; only its unit cases' session-record literals take the agent member
@task_file n=13 path=crates/viola-e2e/src/harness/run/perf.rs
what: the verification harness's perf run of the hook timings; its boot options take the adapter kind
@task_file n=14 path=crates/viola-e2e/tests/cli.rs
what: the harness command-line tests, which add the case where an adapter word outside the set is a usage error before any build
@task_file n=15 path=crates/viola-e2e/tests/harness_lifecycle.rs
what: the harness lifecycle tests, which add the case where boot passes the agent word to each wrapper
@task_file n=16 path=crates/viola-e2e/tests/harness_tied.rs
what: the tied-session harness tests; their session-option literals take the adapter kind
@task_file n=17 path=tests/security_negatives_socket_dir.rs
what: the security negative case for the socket directory, where a hook fails open on a refused socket directory; it now waits for the boot hook's hook-decision before it counts the hook's lines
@task_item n=1 part=touches
contract/hook-verb/exit-code: the hook verb's exit code under fail-open. A send cut on any tier, now including the async tier, fails open. The exit code is unchanged, but check that the row's wording of when the hook exits still holds.
@task_item n=2 part=touches
contract/hook-verb/stderr: the hook verb writes nothing to stderr. The new send-deadline path on the async tier and the total-bound cut stay silent. Check that the row still holds.
@task_item n=3 part=touches
contract/cli-catch-site/silent-verbs and decision/silent-catch-sites: the hook is a silent verb whose catch site now also covers a bounded notify that returns a send-deadline error.
@task_item n=4 part=touches
contract/cli-colour-decision-order/viola-hook: the hook verb's place in the colour decision order. It prints nothing, so this is indirect through the hook verb's change.
@task_item n=5 part=touches
name/command/hook: the hook verb whose delivery changed. The name is unchanged and kept.
@task_item n=6 part=touches
contract/log-detail-codes rows: the list of log detail codes. The hook-decision detail send-deadline now has a new writer (the async tier) and a total bound in place of a per-blocked-send bound. Flag any row here that holds the send-deadline detail, its writers or its 500 ms per-send wording.
@task_item n=7 part=touches
Any row whose cell holds the hook send bound as 500 ms per blocked send: that value is now a total of 500 ms from the write's start, capped at the spine deadline from the hook's start.
@task_item n=8 part=touches
Any row that orders a hook's diagnostics lines: the client's channel-response line is now written before the reply is returned, so it comes before the hook's own hook-decision line.
@task_item n=9 part=touches
decision/linux-terminal-platform: Linux as the platform. The session measured a Linux socket behaviour (a send timeout is re-armed for each buffer allocation inside one send) that the bounded write now relies on. This is indirect, a platform fact.
@task_item n=10 part=touches
contract/cli-exit-codes/2 and decision/json-one-document-on-stdout: the verification harness's boot now gives a usage document with exit 2 for an adapter word outside the set. That is the test harness's own command line, not the viola CLI's exit-code contract. Flag it only if a row claims the harness.
@task_item n=11 part=touches
contract/cli-verification/unverified-cli, contract/cli-verification/verified and contract/auto-verify-line/no-stamp: the verification harness now stamps per adapter kind, and an unstamped claude session reads ready with cli_verified false. This is indirect, through the stamp records the CLI verification state reads.
@task_item n=12 part=touches
contract/flight-progress-strip/status and contract/flight-progress-strip/live: the async-tier activity a strip's status reads from may now be cut at the send bound and not delivered. This is indirect, through the hook's activity delivery.
@task_item n=1 part=untouched
Brand identity, colour palette, typography, spacing, depth, border radius and iconography: no glyph, colour token, column, separator or type rule moved.
@task_item n=2 part=untouched
The viola list board and table, the fleet console's keys and view, and the console refusals: the session changed no board, row or console behaviour.
@task_item n=3 part=untouched
The run, revive, up, adopt, link, unlink, focus, send, wait, last and verify verb outputs, their refusals, their --json codes and the exit-21 causes: no verb's output or refusal changed.
@task_item n=4 part=untouched
Refusal hints, fixed refusal pairs, strict-modes refusals, peer reply screening, the wrapper fault detail and the wrapper socket's refused peer: no hint, refusal or screening rule moved.
@task_item n=5 part=untouched
The anti-patterns and the self-validation protocol, the web-page and rendered-page absences, and the CLI tape absence: the session added no surface and no output form.
