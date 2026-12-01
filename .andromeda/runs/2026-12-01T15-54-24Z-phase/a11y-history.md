@history_item n=1 marker=2026-09-24-diagnostics-plane
**2026-09-24-diagnostics-plane** (stale a11y-violation resolved-question bullet) — fixed that `a11y-violation` is not a product `event` value: it is a harness-only row checked by a tests-owned schema, and neither the shipped `ObsEvent` nor the `diag-line.v1.json` enum carries it. A contract test disproved the earlier claim of a "new closed-enum value". This is the direct precedent for this chunk's code-enum = schema-enum equality test: a11y adds no event word to the diag-line enum, and the cli/tui output-discipline cases emit no diagnostics rows.

@history_item n=2 marker=2026-10-16-remove-the-browser-leg
**2026-10-16-remove-the-browser-leg** — removed the obs `ui` process together with the browser a11y leg, leaving obs's `process` enum as `run · hook · mcp · cli`. cli/tui emit no a11y violation rows, and the cli/tui cases run only inside the `coverage` suite under `gate --require coverage,doctest`. Precedent: a process role left the diag-line enum with its emitter. It also backs the picked rows a11y-inside-existing-suites, gate-requires-coverage-doctest and a11y-gate-breach-fails-build: the new role or test must not bring a new suite value.

@history_item n=3 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (1. A11y Scope Summary, contract/log-identity/process, amd-dqq4etdo) — the diagnostics schemas' process enum gained `console`, and `~ contract/log-identity/process` now names `process:"console"` with no instance. This is the nearest precedent for adding a new process role: the a11y row that lists the roles has to be widened in the same chunk that adds the word to the schema. That entry was a delegate's word, ratified by the operator at 2026-11-30T17-16-05Z-wrap (amd-zzz5xxuo).

@history_item n=4 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (1. A11y Scope Summary, amd-5iloyke2) — `~ contract/log-identity/process` added that a `viola adopt` start logs as `process:"run"` with `instance:<ViolaName>`. It shows that a new entry path can reuse an existing role and need no new word. This bears on P3's question of whether the hidden `viola emit` verb needs a new role at all.

@history_item n=5 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (1. A11y Scope Summary, decision/static-linear-output) — `~ decision/static-linear-output` gained its one named exception, the fleet console's redraw. Later entries widened it: 2026-11-28-fleet-console-view for a fleet change and 2026-11-28-console-actions for selection and prompts, both ratified at 2026-11-30T17-16-05Z-wrap. Any new surface that writes to a terminal has to be a named exception here. A diagnostics-only role adds no exception.

@history_item n=6 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (revive's start refusals without batch-script-child) — the closed word `batch-script-child` left the `revive --json` code set with its emitter, on the overseer's technical answer narrowing a «no closed word changes» boundary. This is a direct a11y-side precedent for obs-plan `decision/unemittable-schema-words-removed`, which P3 must weigh before letting a child-subject, emitted-kind or parser word enter ahead of any code that emits it.

@history_item n=7 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the Linux-only platform line) — the diag-line `os` enum was narrowed to `["linux"]` and the a11y checks were tagged `linux` alone. A second example of a diag-line schema enum following what the build can actually emit.

@history_item n=8 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the a11y cases' CI home, the one ubuntu-latest leg) — moved the cli/tui cases into the single `coverage` suite on `ubuntu-latest`, with `gate --require coverage,doctest` as the verdict. This is the current form of the picked rows a11y-cases-inside-coverage-suite and cli-invariants-pass-in-ci. A new equality test, and the mend for the red `wait_human_lines_are_linear`, both run under this gate.

@history_item n=9 marker=2026-09-24-quality-gates
**2026-09-24-quality-gates** — set that CLI output-discipline evidence reports inside the CI `coverage` suite, and that failures surface only as nextest failures in `suites[].failures[]`. This is the origin of contract/structured-violation-json/suites-failures and the coverage-suite rows. The red `cli_wait_last` case is reported through exactly this path.

@history_item n=10 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** — fixed that `viola wait` and `viola --help` carry no ESC and no lone CR, alongside the P6 span checks. This is the output-discipline clause that `viola::cli_wait_last wait_human_lines_are_linear`, the case red on ci#46679644114, witnesses, under decision/linear-static-cli-output and contract/viola-wait/waiting-line. A mend for that red must keep the clause. Lengthening a wait is a fork for the overseer.

@history_item n=11 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the cli SGR and escape checks without their Windows arms) — the no-ESC / no-lone-CR check on `viola wait` and `viola --help` is now ungated (it was Unix-only), and `tests/cross_list_rows.rs` holds the no-ESC assertion in every mode. This is the current reach of the linear-output clause that the red wait case belongs to.

@history_item n=12 marker=2026-10-07-send-waits-out-the-paste-hint
**2026-10-07-send-waits-out-the-paste-hint** — added a further outer-PTY case, sequenced on the wrapper's `channel-request` line and the `wheel` record and never on a timer. This is the origin of the picked row boundary-tests-sequenced-on-records. It matters for the intermittent red: its test waits on the session-start record through `tests/support/watch.rs`. A cause found there must keep sequencing on records, with no timer and no retry (decision/zero-flakiness).

@history_item n=13 marker=2026-10-04-the-wheel
**2026-10-04-the-wheel** — made case (3) step-wise, with the resize behind its size receipt and the focus reports behind a mouse-report read barrier, and closed the list of non-editing sequences. This explains decision/wheel-ignores-terminal-events and the record-sequenced form of the boundary cases.

@history_item n=14 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** (the tui passthrough boundary after a contained vt100 feed panic) — added the after-feed-panic entity: none of `panic`, `parse-rejected`, `vt100`, `unable` or `hint:` reaches the outer terminal, and the child's own bytes do (`tests/chaos_feed_panic.rs`). The picked rows contract/tui-passthrough/vt100-feed-panic and after-feed-panic rest on it. New `parse-rejected` `parser` words stay off-terminal, in `diagnostics/` only.

@history_item n=15 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the tui boundary on openpty alone) — openpty alone now hosts the tui boundary. The feed-panic boundary reads that no viola literal reaches the outer terminal and that the child's bytes `e4 b8 ad` do. The zero-viola-bytes case compares byte for byte with an unwrapped fake-agent run, and each boundary clause is its own nextest case on ubuntu-latest. This is the current form of the tui boundary rows.

@history_item n=16 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** (1. A11y Scope Summary, decision/run-diagnostics-off-terminal) — `~ decision/run-diagnostics-off-terminal` gained the rule that the start's trust step reports its word in one `trust-record` line in `diagnostics/`, never as a refusal, exit code or hint. Precedent: a new diagnostics kind lands as a diagnostics line only and never reaches the terminal. This holds for the new role, the child subject and the emitted kinds.

@history_item n=17 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** (1. A11y Scope Summary, contract/tui-passthrough/viola-terminal-bytes) — `~ contract/tui-passthrough/viola-terminal-bytes` now holds zero viola bytes only once the child holds the terminal; a start's automatic verify lines L1 to L5 precede it. Ratified at 2026-11-22T17-29-41Z-wrap (amd-j27p7xpb). This is the current form of the picked row, which no diagnostics change may widen.

@history_item n=18 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (1/3/4 rows: own-bytes, zero-viola-bytes-on-the-terminal, wheel-ignores-terminal-events, portable-pty-outer-pty-driver) — each of these picked rows gained the named exception for a keyed start's automatic-verify lines. They are the current zero-bytes boundary the chunk must leave untouched.

@history_item n=19 marker=2026-11-24-adopt-s-resume-folder
**2026-11-24-adopt-s-resume-folder** (4. ARIA Patterns & Roles, decision/wheel-ignores-terminal-events) — gained a second named exception: after the child ends, a not-resumed adopt's refusal pair or document. Ratified at 2026-11-27T19-07-11Z-wrap. This is the full current exception list of the picked row.

@history_item n=20 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** — a passed `viola revive` enters the TUI passthrough boundary and writes no line of its own while the child holds the terminal. This is the origin of decision/single-vendor-content-boundary and of contract/tui-passthrough/own-bytes. Adopt later joined as a further entry (2026-11-24-viola-adopt, contract/tui-passthrough/entry).

@history_item n=21 marker=2026-11-28-fleet-a11y-verification
**2026-11-28-fleet-a11y-verification** (5. Keyboard Navigation, decision/tui-terminal-belongs-to-child) — the row gained its guard `tui_revive_start_adds_no_viola_bytes`. A new adapter child must keep the terminal belonging to the child.

@history_item n=22 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** (the plugin against an impostor wrapper writes no human-facing byte) — origin of contract/hook-call/server-verify-failed: a hook event or dialog call against a non-recorded wrapper sends no frame and fails open (exit 0, empty streams, under 1.0 s). It bears on scope item (b): whether the red run's log names a hook fail-open detail.

@history_item n=23 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (the plugin against a strict-modes-refused instance, not assertable) — origin of contract/hook-call/strict-modes-failed. A refused hook call returns exit 0 at once, with no stdin read, no frame, no line and no SessionEnd append. This is a fail-open path to rule in or out for the missing session-start record.

@history_item n=24 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (hook and MCP on a refused socket directory: not-assertable) — origin of contract/hook-call/socket-dir-refused: no frame, fail open, and one `hook-decision` record at WARN with `detail` `socket-dir-refused`. This is a diagnostics detail word the hook already emits. It is a reading for scope item (b) and a model for a detail word that has an emitter.

@history_item n=25 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (MCP's `isError` body names its cause) — the plugin-entity refusals gained `detail` cause words while staying not-assertable, since no human-facing byte is written. This backs decision/no-assertions-for-plugin-and-ipc: new diagnostics words on these seams add no a11y assertion.

@history_item n=26 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (a peer's refusal screened to a code word) — fixed `viola_core::is_code_word`: 1 to 64 bytes of `[a-z0-9-]`, a lower-case letter first. This is the form of the picked row contract/code-word/format, which every new role, subject, emitted-kind and parser word should meet.

@history_item n=27 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (8. Cognitive Accessibility: time-bounds rows and three new bound rows) — the two time-bound lists got the lead «Eight» and are full at their bound. A later bound gets a row of its own, and only where it is new on a new bearer (ratified in 2026-11-24-viola-focus and 2026-11-24-viola-adopt). Trap: a bound added in the mend for the red wait case cannot widen decision/time-bounds-never-on-human or time-bounds-fall-on-the-driver. It would need its own row.

@history_item n=28 marker=2026-11-22-epoch-4-cleanup
**2026-11-22-epoch-4-cleanup** — `+ decision/start-verify-stop-grace-off-the-human`: the operator's ruling that, with the time-bound lists full, a new bound lands as a row of its own. This is the rule behind item 27.

@history_item n=29 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (cli checks on std::process::Command and literal pins; the outer-PTY driver on portable-pty =0.9.0; the cli tooling in the a11y testing contracts) — renamed the cli tooling to `std::process::Command` plus literal pins and the tui driver to portable-pty `=0.9.0`. This is the current form of the picked rows cli-a11y-by-literal-tests, cli-output-discipline-assertion-tools and portable-pty-outer-pty-driver. Any test this chunk adds follows these tools, with no new a11y tool.

@history_item n=30 marker=2026-09-28-mutation-testing-to-the-epoch-boundary
**2026-09-28-mutation-testing-to-the-epoch-boundary** — the CLI output-discipline invariants P4 and P6 meet mutation only at the epoch-boundary audit. This matches the scope's «no mutation run» and backs the picked row cli-invariants-pass-in-ci.

@history_item n=31 marker=2026-10-08-first-live-test-and-self-drive
**2026-10-08-first-live-test-and-self-drive** — recorded the first live takeover reading as supplemental and never gating (the picked row live-readings-never-gate). The second reading is 2026-10-19-overseer-switch-to-viola. This matches the scope's host limit: no live arm, so a cause the tree alone cannot reach stays a residual and does not become a gating live reading.

@history_item n=32 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — P6: every unwrapped NAME is printed through `escape_row` on one line, held by the `board_row_*` units and `tests/cross_list_rows.rs`. This is the origin of decision/control-bytes-escaped. A non-Claude child's names or words that reach a human surface keep this escape.
