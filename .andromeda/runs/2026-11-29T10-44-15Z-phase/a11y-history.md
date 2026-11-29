@history_item n=1 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (+ contract/viola-up-output/instance-line) — added the `viola up` per-instance line (`<name>  <word>` / `<name>  live  <placement>`, plain ASCII, no SGR, one write) as a human output surface under the plan's output discipline. This is the surface this chunk's new unnamed-`up` selection rule feeds: more instances taken after a shutdown means more of these lines, and they keep the same form. The chunk adds no outcome word (F2 option 1), so the line's closed words stand. The row was ratified at 2026-11-27T19-07-11Z-wrap.

@history_item n=2 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (~ contract/cli-exit-codes/21; + decision/open-live-wait-bound) — exit 21 now covers `viola up` on the board's strict-modes refusal, with no line. Open's 30 s live wait became its own row, and up reuses that wait without adding a bound. This is a constraint for this chunk: a new board reading in `crates/viola-state/src/board.rs` must keep up's strict refusal and its reuse of the open wait as they are, adding no new time bound on the human.

@history_item n=3 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** — the wrapper started appending one `dialog-expired` line that wakes a parked `wait` (row contract/event-line/dialog-expired). This is the precedent for a wrapper-written event kind in `events.ndjson`. The new "child exited by itself" kind this chunk adds is the same kind of wrapper append, and `wait` wakes by kind alone (`src/cmd/wait.rs:137`). The new kind's effect on `wait` and the closed event lines has to be decided the way `dialog-expired`'s was.

@history_item n=4 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** (~ decision/run-diagnostics-off-terminal) — the off-terminal rule gained the trust step's single `trust-record` diagnostics line, which is never a refusal, exit code or hint. This is the pattern the wrapper's new child-exit record must follow: it is written to the log, never to the terminal, and moves no exit code or hint of `viola run`.

@history_item n=5 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** (~ decision/wrapped-tui-reads-as-unwrapped) — named the one exception to "wrapped reads as unwrapped": the trust record written before the spawn. This chunk records the child's own clean exit after the TUI ends and must add no second screen-level difference.

@history_item n=6 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** (~ contract/tui-passthrough/viola-terminal-bytes, ~ contract/tui-passthrough/human-keystrokes, ~ decision/human-keystrokes-never-blocked except) — zero viola bytes and never-blocked keys now hold "once the wrapped child holds the terminal", with the start's automatic-verify window as the one exception before the child. The chunk's record is written at the pump's end, after the child exits. That is outside both windows, so it must write nothing to the terminal unless a new named exception is ratified. Ratified at 2026-11-22T17-29-41Z-wrap.

@history_item n=7 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (~ contract/tui-passthrough/own-bytes, ~ decision/zero-viola-bytes-on-the-terminal except, ~ decision/wheel-ignores-terminal-events except, ~ decision/portable-pty-outer-pty-driver except) — every zero-bytes and outer-PTY row gained the same automatic-verify exception, "brought to the built". This is the trap for this chunk: a boundary row changes only when built behaviour adds terminal bytes, and then every sibling row must name the exception. The child-exit record in `src/cmd/run.rs` and `src/run/mod.rs` must stay byte-silent on the outer PTY.

@history_item n=8 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (+ decision/compiled-shapes-over-signatures) — added the compiled-shapes row next to the screen-parsing ban. This chunk must take its "on purpose" signal from the child's exit status and the wrapper, never by reading the vendor screen (F3 option 1: no reason crosses).

@history_item n=9 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** (~ contract/tui-passthrough/human-keystrokes, ~ decision/human-keystrokes-never-blocked) — the keystroke bound became the paste's in-flight chunk and closing marker on the one writer thread. The new exit record goes at the pump's end and must not add a wait in the key path.

@history_item n=10 marker=2026-11-24-adopt-s-resume-folder
**2026-11-24-adopt-s-resume-folder** (~ decision/wheel-ignores-terminal-events except) — added the one standing exception for bytes after the child ends: a not-resumed `viola adopt`'s refusal pair or document. This is the closest precedent for this chunk's work after the child exits. Anything the wrapper does after its child's own clean exit falls under this row. A new terminal-visible write there would need its own named exception, so the record must reach `events.ndjson` alone. Ratified at 2026-11-27T19-07-11Z-wrap.

@history_item n=11 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (~ contract/log-identity/process, ~ contract/json-fault/internal-error, ~ contract/tui-passthrough/entry) — the process tag `run` came to cover an adopt start, adopt's start joined the roles that stay silent at the internal-error catch site, and adopt became a third way into the passthrough. The wrapper that writes the new record serves `run`, a passed `revive` and a passed `adopt` alike. The record's diagnostics carry `process:"run"`, and a failed write must leave the start silent on the terminal under the internal-error rule.

@history_item n=12 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (the `cli` catch site's `internal-error` document) — under `--json` the catch site prints the `internal-error` document, while `run`, revive's start, `mcp` and `hook` stay silent there. This is where the picked row contract/json-fault/internal-error comes from. A fault in the new record write or the new board reading must keep `run` silent and give `up` the document under `--json`.

@history_item n=13 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (~ contract/log-identity/process) — the process tag gained `process:"console"` with no instance. The console reads the gone rows through the one gone reader this chunk changes (`gone_instances` in `crates/viola-state/src/board.rs`). Any diagnostics the new reading emits keep their tags per role.

@history_item n=14 marker=2026-11-28-fleet-a11y-verification
**2026-11-28-fleet-a11y-verification** (~ decision/state-carried-by-printed-word, adding `gone`; ~ decision/tui-terminal-belongs-to-child guard `tui_revive_start_adds_no_viola_bytes`) — the console's gone row is carried by the printed word `gone`, and the revive start's zero-viola-bytes case is the row's guard. The new reading in the shared gone reader must not change which word the console prints, and the guard case must stay green with the new exit record in place.

@history_item n=15 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** — a passed `viola revive` entered the TUI passthrough boundary, and the zero-SGR and zero-own-lines clauses were made to name it (`tests/chaos_revive.rs`). This is the origin of the "or a passed `viola revive`" clauses in the picked passthrough and no-SGR rows. The child-exit record is written under every start that shares `run`'s pump, revive's included.

@history_item n=16 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** — the colour decision was built: it reads `NO_COLOR`, `TERM`, `COLORTERM` and stdout's terminal state, with no SGR under `--json` or a passthrough role. This is the source of the picked no-SGR rows. `viola up`'s instance line stays plain under them, and so do any lines added for instances re-opened after a shutdown.

@history_item n=17 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (literal pins over `std::process::Command`; portable-pty `=0.9.0`) — trycmd and assert_cmd were reworded to literal pins in root and unit tests, and the outer-PTY driver moved to the workspace's exact `=0.9.0` pin, which a11y never re-pins. Any fixed string this chunk touches (the up line, `tests/cli_up.rs`) stays pinned by literal. Outer-PTY cases run on the inherited pin.

@history_item n=18 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the tui boundary on openpty alone; the a11y cases on the one `ubuntu-latest` leg; the Linux-only platform line) — the PTY host is openpty only, each boundary clause is its own nextest case on `ubuntu-latest`, and every surface is Linux only. The chunk's change to the PTY seam's exit in `crates/viola-pty/src/lib.rs` (telling a signal death from a clean exit) has only the openpty arm to handle, and its witnesses run on that one leg.

@history_item n=19 marker=2026-11-21-key-after-a-resize
**2026-11-21-key-after-a-resize** (~ decision/no-screen-content-parsing except) — set the current wording of the rig's closed-word exception. Each widening came through its own ratified row change, starting at 2026-11-13-verify-readiness-on-the-input-box and 2026-11-17-standing-live-rig. The trap for this chunk: the fake agent's new SIGTERM SessionEnd option and the R4b rehearsal must read no vendor screen text. Any new screen reading would need its own row change.

@history_item n=20 marker=2026-10-19-overseer-switch-to-viola
**2026-10-19-overseer-switch-to-viola** — recorded the takeover clause's second live reading on Linux, supplemental and never gating (the source of decision/live-readings-never-gate). The chunk's own proof stays on the fakes in CI (`tests/cli_up.rs`, `scripts/r4-up.sh after --rehearse`). The founder's next-reboot reading is supplemental and gates nothing.
