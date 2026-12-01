@task_prose part=session
The session bounded every hook frame write in total: it ends by 500 ms from the write's start or the spine deadline from the hook's start, whichever comes first, and past that cap it makes one attempt that does not wait.
Measured: one send timeout over a single large write does not bound it against a steady reader on Linux, so each waiting attempt hands the socket at most 16 KiB.
The async hook tier's notify, unbounded before, is now bounded too and writes the hook-decision detail send-deadline on a cut. The client's reply thread now writes its channel-response line before it hands the reply back.
The verification harness boots per adapter kind: viola-harness boot --agent (default claude; any other word is a usage error, exit 2), readiness and status per kind, stand-in programs planted per kind on the session PATH, an agent member in the harness session and supervise records, and the wrapper argv gains --agent claude before the dashes.
Retired: the channel client's private one-shot send-timeout error mapping. No viola product verb, flag, output, exit code or config key changed.
@task_file n=1 path=crates/viola-channel/src/frame.rs
what: the channel's frame codec: the hook frame write and its send bound, the 16 KiB attempt cap, the send-deadline cut
@task_file n=2 path=crates/viola-channel/src/client.rs
what: the channel client: request, request with a deadline, notify, the write cap and the channel-response line order
@task_file n=3 path=src/cmd/hook.rs
what: the viola hook command: hook delivery per tier, the spine deadline cap, the hook-decision detail send-deadline
@task_file n=4 path=crates/viola-e2e/Cargo.toml
what: the verification harness crate's manifest: its new path dependency on the agent crate
@task_file n=5 path=Cargo.lock
what: the workspace lockfile: one dependency edge from the harness crate to the agent crate
@task_file n=6 path=crates/viola-e2e/src/bin/viola-harness.rs
what: the viola-harness command: boot with --agent, status and cleanup of a harness session
@task_file n=7 path=crates/viola-e2e/src/harness/boot.rs
what: the harness boot: adapter kinds, stand-in programs on the session PATH, stamps per kind, readiness per kind
@task_file n=8 path=crates/viola-e2e/src/harness/supervise.rs
what: the harness supervisor: spawns each wrapper with --agent before the dashes and its kind's stand-in child
@task_file n=9 path=crates/viola-e2e/src/harness/status.rs
what: the harness status document: the session state derived per adapter kind
@task_file n=10 path=crates/viola-e2e/src/harness/mod.rs
what: the harness session record: its agent member
@task_file n=11 path=crates/viola-e2e/src/harness/session.rs
what: the harness session options a test boots with: the agent kind, default claude
@task_file n=12 path=crates/viola-e2e/tests/cli.rs
what: the harness command's integration tests: boot with an agent word outside the set is a usage error
@task_file n=13 path=crates/viola-e2e/tests/harness_lifecycle.rs
what: the harness lifecycle tests: the agent word passed to each wrapper
@task_file n=14 path=crates/viola-e2e/src/harness/cleanup.rs
what: the harness cleanup: its unit cases' session records take the agent member
@task_file n=15 path=crates/viola-e2e/tests/harness_tied.rs
what: the harness tied-session tests: session options take the agent member
@task_file n=16 path=crates/viola-e2e/src/harness/run/perf.rs
what: the harness perf session: its boot options take the agent member
@task_file n=17 path=tests/security_negatives_socket_dir.rs
what: the socket-directory security negative tests: a hook fails open on a refused socket directory
@task_item n=1 part=touches
contract/cli-verbs/run: the harness now starts each wrapper with --agent claude before the dashes; check whether the run verb's stated form names the agent word ahead of the launch pair.
@task_item n=2 part=touches
contract/run-revive-usage/pair-after-dashes: the wrapper argv the harness builds places --agent before the dashes and the stand-in program after them; check the row still matches that order.
@task_item n=3 part=touches
contract/viola-list-board/cli-unknown: an unstamped harness session now reads ready with cli_verified false, and stamps are written per adapter kind; check whether the row's CLI-unknown state rests on the stamp step.
@task_item n=4 part=touches
contract/viola-verify-output/record and the viola verify rows: harness boot writes the stamps per adapter kind (claude stamps, others not yet); check whether any row ties the recorded stamp to claude alone.
@task_item n=5 part=touches
decision/cli-holds-every-action and decision/clap-derive-cli-parsing: the new --agent flag is on the test harness command only, parsed by clap with a usage error exit 2; check that no row reads it as a viola product verb or flag.
@task_item n=6 part=touches
contract/cli-exit-codes rows: the harness usage error is exit 2 with reason usage, detail arguments; this is the harness document, not a viola exit code; check that no row's code list absorbs it.
@task_item n=7 part=untouched
The web surface absence: no page, no URL, nothing rendered.
@task_item n=8 part=untouched
The console surface: frame floor, key line, keys below the floor, redraw on change, agents and board reads off the key loop.
@task_item n=9 part=untouched
The viola list board and its styling: columns, widths, truncation, colour depth, token rendering, BAY line, links block, stale rows.
@task_item n=10 part=untouched
The send, wait, last and answer outputs: readback mirror, word column, hints, refusal lines and their --json documents.
@task_item n=11 part=untouched
The viola mcp tools and results, the wheel and handoff verbs, link and unlink output, plugin install, revive and switch outputs and refusals.
@task_item n=12 part=untouched
The CLI conventions on hints, banners, spinners, progress glyphs, pagers, footers and stdout versus stderr.
