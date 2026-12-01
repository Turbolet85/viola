@history_item n=1 marker=2026-10-04-dialog-answers-by-dialog-id
**2026-10-04-dialog-answers-by-dialog-id** — set the precedent that a hook which waits on the wrapper is bounded below the `hooks.json` `timeout`, and on expiry exits 0 with no body and leaves the human's TUI as it was (fail open, the limit on the driver, never the human). The event path's new wait on the append and its past-deadline fail-open arm take the same shape. The 750 ms deadline has to stay a bound on the hook, never on a key.

@history_item n=2 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** — the dialog path that already waits: the hook's bound (3605 s) sits under the `hooks.json` dialog `timeout` (3615 s), and at the hold's end the wrapper replies `null`. That is the same `null` reply the event request will now wait on (scope fact (a)). The entry also ruled that a hold bounds the driver, never the human (no human-facing time limit added). The scope says to re-read the dialog path for what it shares, and this is the a11y record of it.

@history_item n=3 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** (the plugin against an impostor wrapper) — created the not-assertable plugin entity behind `contract/hook-call/server-verify-failed`: a hook event or dialog call that meets a server that is not the recorded wrapper sends no frame and fails open (exit 0, empty stdout and stderr, under 1.0 s), through the shared `connect` / `NotSent` in `src/cmd/hook.rs` (`tests/hook_fail_open.rs`). The new request form goes through the same connect. This floor ("no other behaviour of the fail-open floor changes") must keep holding, and the new past-deadline arm sits beside these `NotSent` details.

@history_item n=4 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (the plugin against a strict-modes-refused instance) — created `contract/hook-call/strict-modes-failed`: a refused hook returns exit 0 at once, under 1.0 s, with no `config.json` read, no stdin read, no frame, no line and no SessionEnd append (`hook_refused_by_the_instance_check_fails_open_and_writes_nothing`). The new wait must come after this check and leave the refused arm untouched. The row's "no SessionEnd append" clause sits right beside the append the hook will now wait on.

@history_item n=5 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (hook and MCP on a refused socket directory: not-assertable) — created `contract/hook-call/socket-dir-refused`: no frame, fail open, exit 0, empty streams, and one `hook-decision` record at WARN with `detail` `socket-dir-refused` (`connect`, `NotSent`, `Asked` in `src/cmd/hook.rs`; `security_negative_a_hook_fails_open_on_the_socket_directory`). This is the nearest precedent for the chunk's new closed fail-open detail word on the `hook-decision` / delivery line: one record, no stream byte, the entity still not-assertable.

@history_item n=6 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (the tui boundary and the wrapper's drop of a refused peer) — added the boundary clause that a peer the wrapper refuses is dropped in `accept_loop` before its worker thread and any frame, writing nothing to the outer terminal and moving no wheel. The chunk widens the wrapper's side, with a reply crossing back to the hook on the one-thread-per-connection server. That reply path must keep the zero-viola-bytes and wheel boundary.

@history_item n=7 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (MCP's `isError` body names its cause) — closed the cause words carried in `detail` (`instance-unreachable-detail/*`, including `server-verify-failed`, `socket-dir-refused`, `strict-modes-failed`). It kept the hook calls failing open and the plugin entities not-assertable. A new closed fail-open word joins a closed set and must be named the same way. Exit 21's closed list is the CLI side and does not move for a hook.

@history_item n=8 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — set `contract/code-word/format` (1 to 64 bytes of `[a-z0-9-]`, a lower-case letter first; `viola_core::is_code_word`), screened peer replies to code words (`decision/peer-replies-screened-to-code-words`), and built the error-writer census (`error_bodies_each_name_a_writer_and_a_witness_that_stand`, `thiserror_messages_interpolate_nothing`). The new fail-open detail word must be a code word. If the request path adds an error variant or reads the wrapper's reply, the census and the screening rows bind it.

@history_item n=9 marker=2026-11-21-mcp-calls-bounded
**2026-11-21-mcp-calls-bounded** — the closest precedent for this chunk: a deadline on a call to the wrapper (the MCP call deadline) was added to `decision/time-bounds-fall-on-the-driver` and `decision/time-bounds-never-on-human`, and the closed unreachable-cause set gained a new member, `call-deadline` (`+ contract/instance-unreachable-detail/call-deadline`). Whether the hook's deadline, now bounding a wait on the append, is a new bound (and on whom it falls), and whether its new fail-open word joins a closed set, follow this shape.

@history_item n=10 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — the operator's F1 answer (option 1): the two time-bound list rows were capped at «Eight time bounds», and a new bound takes a row of its own (`decision/open-live-wait-bound`, `decision/window-wait-bound`, `decision/hyprctl-read-deadline`). Both lists are full. If the hook's append wait counts as a time bound, it lands as its own row and does not extend the "Eight" lists.

@history_item n=11 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** (the operator's answers to F-A and F1 ratified) — stated the rule for full lists: "a later bound a row only where it is new on a new bearer". `viola focus`'s 5 s read added nothing because a standing row already named it. Use this test to decide whether the hook's existing 750 ms deadline (now bounding a wait on the append) needs a row at all.

@history_item n=12 marker=2026-11-22-epoch-4-cleanup
**2026-11-22-epoch-4-cleanup** — `+ decision/start-verify-stop-grace-off-the-human`: with both time-bound lists full at their bound, a new bound landed as a row of its own beside them, per the operator's ruling. This is a second precedent for where a hook-wait bound row would go.

@history_item n=13 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — ratified the «Eight» lead of `decision/time-bounds-never-on-human` and `decision/time-bounds-fall-on-the-driver` (state standing, the operator's «Принять обе»). It also set the current text of `contract/json-fault/internal-error` (run, revive's and adopt's start, mcp and hook stay silent at the catch site), `decision/socket-dir-refusal-before-any-frame` and `decision/strict-modes-refusal-before-any-write`, all among the picked rows. The hook stays silent on any new fault arm the request form opens.

@history_item n=14 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** — removed `viola hook statusline`'s 5 s deadline from both time-bound lists and `− contract/viola-hook-statusline/exit`. This is a precedent that a deadline inside a `viola hook` arm was listed as a time bound, with whom it falls on. It bears on whether the hook event's 750 ms deadline, now a wait, enters the a11y bound rows.

@history_item n=15 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — `~ decision/run-diagnostics-off-terminal`: a start's outcome is reported in one diagnostics line, never as a refusal, exit code or hint. The same entry added the Claude config lock wait as a bound falling on viola's own start. The hook's new fail-open word likewise lives only in a log line, never on the terminal or in an exit code.

@history_item n=16 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** — rewrote `contract/tui-passthrough/human-keystrokes` and `decision/human-keystrokes-never-blocked`: a key waits behind at most the paste's in-flight chunk and closing marker, on one queued writer thread. Scope fact (b): a send's paste holds the flight guard for up to 5 s. A hook waiting on an append must not lengthen any human key's wait past this bound.

@history_item n=17 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** — added paste write to both time-bound lists and wrote the automatic-verify exceptions into `contract/tui-passthrough/own-bytes`, `decision/zero-viola-bytes-on-the-terminal`, `decision/wheel-ignores-terminal-events` and `decision/portable-pty-outer-pty-driver`. These are the current texts of the picked passthrough rows that the hook's wait must leave intact: zero viola bytes, the wheel unmoved.

@history_item n=18 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — set the start's automatic-verify window as the one exception in `contract/tui-passthrough/human-keystrokes`, `contract/tui-passthrough/viola-terminal-bytes` and `decision/human-keystrokes-never-blocked` (ratified at 2026-11-22T17-29-41Z-wrap). The chunk adds no new exception, so these rows' only exception stays the verify window.

@history_item n=19 marker=2026-10-07-send-waits-out-the-paste-hint
**2026-10-07-send-waits-out-the-paste-hint** — the keyboard harness rule that boundary cases are sequenced on log records (the wrapper's `channel-request` line, the `wheel` record), never on a timer, and that a gate bound falls on the driver while a human key wins (`decision/boundary-tests-sequenced-on-records`, `decision/human-key-takes-the-wheel`). The chunk's deterministic ORDER witness must force the interleaving on records, never on a timer or luck.

@history_item n=20 marker=2026-10-16-remove-the-browser-leg
**2026-10-16-remove-the-browser-leg** — put the cli/tui a11y cases as ordinary nextest cases in the `coverage` suite under `gate --require coverage,doctest`, with no a11y artifact, suite value or driver of their own (`decision/a11y-cases-inside-coverage-suite`, `decision/no-own-a11y-artifact`, `decision/no-separate-a11y-driver`). The order witness and the new fail-open case land as plain nextest cases there.

@history_item n=21 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the a11y cases' CI home; the server-verify and socket-directory carve-outs retired) — the a11y CI is the one `ubuntu-latest` leg (`scripts/agent-run.sh run`). The plugin server-identity and socket-directory hook entities now hold on Linux with no macOS or off-Unix arm, `tests/security_negatives_socket_dir.rs` their witness. The hook-call rows this chunk must keep hold on that one leg.

@history_item n=22 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** — the cli checks are `std::process::Command` with literal pins (`decision/cli-a11y-by-literal-tests`, `decision/fixed-cli-strings-pinned-by-literal`), and the outer-PTY driver is portable-pty `=0.9.0` (`decision/portable-pty-outer-pty-driver`). Any new hook case or literal follows these tools.

@history_item n=23 marker=2026-10-08-first-live-test-and-self-drive
**2026-10-08-first-live-test-and-self-drive** — recorded live readings of the takeover clause as supplemental and never gating (`decision/live-readings-never-gate`). The chunk runs no live start, and its order measurements must not rest on live readings.
