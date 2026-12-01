@history_item n=1 marker=2026-10-04-dialog-answers-by-dialog-id
**2026-10-04-dialog-answers-by-dialog-id** — §8 Timeout extensions: a raised dialog takes `viola answer` only within a deadline; on expiry the hook exits 0 with no body, the dialog renders for the human in the `claude` TUI, and a later answer is refused `not-delivered` / `unknown-dialog` (exit 13). Origin of decision/dialog-hold-bounds-the-driver and contract/cli-exit-codes/13: moving `src/run/dialog.rs` behind the contract must keep the fail-open hook exit and the exit-13 refusal byte for byte.

@history_item n=2 marker=2026-10-04-the-wheel
**2026-10-04-the-wheel** — Widened the non-editing set to the closed list of focus reports, mouse reports and terminal replies (F-W2), every other byte editing, proven by the classifier's unit table; the wheel probed by an `answer` to no pending dialog (exit 13 driver, 10 human). Root of decision/non-editing-sequences and contract/tui-passthrough/focus-mouse-resize-sequences: the send gate's wheel reads, which this chunk routes through the seam, must not change what counts as human editing.

@history_item n=3 marker=2026-10-07-send-waits-out-the-paste-hint
**2026-10-07-send-waits-out-the-paste-hint** — A verified `viola send` waits in the readiness gate at most `GATE_MAX_WAIT` (8.5 s), then is refused `not-delivered` / `input-not-ready`; the bound falls on the driver only, and a key during the wait takes the wheel and the send is refused `human-typing`, held by `send_under_the_paste_hint_a_human_key_during_the_gate_wait_wins` (sequenced on the `channel-request` line and the `wheel` record, never a timer). Directly binds `src/run/gate.rs` moving behind the seam: decision/human-key-takes-the-wheel's guard and contract/send-refusal/input-not-ready must stay green unedited.

@history_item n=4 marker=2026-10-08-first-live-test-and-self-drive
**2026-10-08-first-live-test-and-self-drive** — The closed non-editing list extended by exact grammar with seven more `CSI` replies, nearest human keys and one-field neighbours staying typing; one live takeover reading recorded as supplemental, never gating. Origin of decision/stdin-classifier-non-editing-list and decision/live-readings-never-gate: any classifier the adapter seam touches keeps this exact list, and no live start is needed (the scope bans live runs).

@history_item n=5 marker=2026-10-11-the-board-viola-list
**2026-10-11-the-board-viola-list** — The board's caption order pinned by the `CAPTION` literal; `list`'s fixed strings and exit-21 pairs pinned by literals; each state carried by its word. Precedent for decision/fixed-cli-strings-pinned and contract/viola-list-board/order: `src/cmd/list.rs` reworked to a neutral row type must leave every pinned board literal unedited.

@history_item n=6 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — `viola list` makes one `claude agents --json` read (direct spawn, `take(MAX_FRAME + 1)`, 5 s kill); the `-- UNWRAPPED - READ-ONLY --` separator and unwrapped rows (NAME the escaped `sessionId`, `n/a` in WHEEL / DIALOG / CLI) print only when the read lists a session no wrapped row joins; a failed, oversize, malformed or timed-out read leaves the board and passes revive (fail open); the bound falls on viola's own child. The very read `src/run/agents.rs` / `src/cmd/list.rs` now move behind the contract with a neutral row: contract/viola-list-board/unwrapped-separator, decision/claude-agents-read-fails-open and the agents-read time bound must hold unchanged; the `sessionId` NAME and `escape_row` are the trap when the row type goes neutral.

@history_item n=7 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** — Built the board's colour spans (amber only on `DIALOG`, dim on stale rows, bold NAME; none under `--json`, a pipe, `NO_COLOR` or `TERM=dumb`), checked under the outer PTY by `cross_list_rows_style_each_span_beside_its_word_on_a_terminal`. contract/viola-list-board/colour rests on it; a neutral listing row must still feed the same spans.

@history_item n=8 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** — The MCP `wait` cap (`WAIT_CAP` 50 000 ms) listed as a driver-only bound, no key touched. One of the eight bounds of decision/time-bounds-fall-on-the-driver; the seam keeps it as is.

@history_item n=9 marker=2026-10-18-compact-post-condition-ledger-row
**2026-10-18-compact-post-condition-ledger-row** — §8 names the send confirm windows: `CONFIRM_WINDOW_FALLBACK` 10 s, and `COMPACT_CONFIRM_WINDOW` 40 s for `/compact` on a verified CLI; unconfirmed, `not-delivered` / `no-prompt-submitted`; the bound falls on the driver only. Directly binds the delivery confirmation and its post-conditions (`src/run/send.rs`, `send/{slot,classify,echo}.rs`) moving behind the contract: contract/send-refusal/no-prompt-submitted's windows stay compiled in the Claude adapter, unchanged.

@history_item n=10 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** — The dialog hold became `dialog_hold_s` (60–3600 s, default 60, a `DialogHold`), under the `hooks.json` dialog timeout 3615 s and the hook's bound 3605 s; at the hold's end the wrapper replies `null` and appends one `dialog-expired` line that wakes `wait`; any human key hands a held dialog back at once. Source of contract/config-json/dialog-hold-s, contract/event-line/dialog-expired and decision/dialog-hold-bounds-the-driver: the dialog hold, mapping and answer body this chunk puts behind the contract must keep these bounds and the human hand-back.

@history_item n=11 marker=2026-10-19-overseer-switch-to-viola
**2026-10-19-overseer-switch-to-viola** — Second live takeover reading: a founder's key wrote `wheel{holder:"human",cause:"human-input"}`, the next driver `send` exited 10 `human-typing` with no `send-issued`, `viola release` returned the wheel. Evidence behind decision/critical-path-human-takes-wheel and contract/cli-exit-codes/10 that the send path behind the seam must preserve; supplemental only.

@history_item n=12 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** (the plugin against an impostor wrapper) — First not-assertable plugin entity: a `viola hook` event or dialog call meeting a server that is not the recorded wrapper sends no frame and fails open, exit 0, empty stdout and stderr, under 1.0 s (`src/cmd/hook.rs` `connect`, `NotSent`; `tests/hook_fail_open.rs`). Origin of contract/hook-call/server-verify-failed and decision/no-assertions-for-plugin-and-ipc: re-routing hook.rs's parse through the adapter must not move the shared connect's fail-open or add a human-facing byte.

@history_item n=13 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (the plugin against a strict-modes-refused instance) — A refused hook call returns exit 0 at once, empty streams, under 1.0 s, with no `config.json` read, no stdin read, no frame, no line, no SessionEnd append; a `VIOLA_DIR` naming no instance directory writes nothing (`hook_refused_by_the_instance_check_fails_open_and_writes_nothing`). Origin of contract/hook-call/strict-modes-failed: the instance check runs before obs init and before any stdin parse, so the adapter's hook-payload parse must stay after it — a trap when hook.rs's event dispatch is restructured.

@history_item n=14 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** — Added the tui boundary after a contained vt100 feed panic: the driver's `send` refused `not-delivered` / `input-not-ready` (exit 13) while a typed human key still reaches the child, no viola literal on the outer terminal (`tests/chaos_feed_panic.rs`). Origin of contract/tui-passthrough/after-feed-panic: the readiness predicate moved behind the seam must still refuse on a poisoned screen and never leak `panic` / `parse-rejected` / `vt100` text.

@history_item n=15 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — `--json` failures are one clean document (`cli_error_documents_hold_no_path_or_upstream_text`), except the `viola answer` / `viola send` exit-2 paths (fixed `UNUSABLE_RESPONSE` / `UNUSABLE_TEXT` stderr line, no document, named in `NOT_ERROR_BODIES`); a peer's refusal screened to a code word; the census of error writers (`error_bodies_each_name_a_writer_and_a_witness_that_stand`, `thiserror_messages_interpolate_nothing`). Binds contract/cli-json-failure/*, decision/json-failure-documents-are-clean, decision/error-bodies-have-writer-and-witness and decision/thiserror-messages-interpolate-nothing: any new error type the `Agent` trait's hook / dialog / send / listing methods introduce must be named in the census and interpolate nothing.

@history_item n=16 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — Exit 21 under `--json` names its cause in `detail` (`strict-modes-failed`, `server-verify-failed`, …); MCP's `isError` body carries the same cause; the `cli` catch site's `internal-error` document with run, revive's start, mcp and hook silent there. Source of contract/instance-unreachable-detail/*, contract/instance-unreachable-json/document and contract/json-fault/internal-error: hook stays silent on a fault, and the closed cause words must not move when the seam re-routes the calls.

@history_item n=17 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** — Hook and MCP on a refused socket directory: the hook call sends no frame, fails open (exit 0, empty streams), its one record a `hook-decision` at WARN with `detail` `socket-dir-refused` (`security_negative_a_hook_fails_open_on_the_socket_directory`); the client euid refusal's limit of proof (injected euids, remove-the-guard runs). Origin of contract/hook-call/socket-dir-refused, contract/instance-unreachable-detail/socket-dir-refused and decision/client-euid-refusal-test-strategy: the hook's `connect` / `NotSent` / `Asked` path must keep its one WARN record when the parse moves to the adapter.

@history_item n=18 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — The tui boundary on openpty alone (F-W2 closed list, F-W3 Windows readings retired), each boundary clause its own nextest case on `ubuntu-latest`; the a11y cases' CI home the one `coverage` suite there. Frames the proof this chunk relies on: the whole existing suite green on ubuntu-latest with no expectation edited is the a11y evidence (decision/output-discipline-a11y-fallback, decision/cli-output-discipline-assertion-tools).

@history_item n=19 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** — The cli checks re-worded to `std::process::Command` with literal pins (was assert_cmd / trycmd); every fixed CLI string, hints and result lines included, pinned by literal; the dialog hold's `DIALOG_HOLD_MIN` / `DIALOG_HOLD_MAX` PROVISIONAL, owned by 0.2.0's first entry. Source of decision/fixed-cli-strings-pinned, decision/refusal-layout-literal-pins and decision/cli-a11y-by-literal-tests: the seam must leave each pin untouched (a moved pin is a named P3 expectation edit).

@history_item n=20 marker=2026-11-13-verify-readiness-on-the-input-box
**2026-11-13-verify-readiness-on-the-input-box** — `~ decision/no-screen-content-parsing`: the screen is parsed only for compiled signatures — footer literals, the input box's rule and prompt rows, modal literals — the prompt row only for its opening char; ratified 2026-11-27. The readiness signatures the scope keeps compiled in the Claude adapter are exactly this bound: moving the predicate behind the contract must not widen what the vendor screen is read for.

@history_item n=21 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** — Removed the budget gate on sends (exit 11 retired, never reused; budget-paused out of the time-bound and state-word lists). Precedent that send gating's refusal set is closed and shrank: the seam must not reintroduce a send-side gate or reuse exit 11.

@history_item n=22 marker=2026-11-15-live-round-on-the-trimmed-product
**2026-11-15-live-round-on-the-trimmed-product** — `~ decision/dialog-hold-bounds-the-driver` state provisional → standing, the ceiling measured live and the dialog read on screen after expiry. The dialog path behind the seam rests on a standing row.

@history_item n=23 marker=2026-11-17-standing-live-rig
**2026-11-17-standing-live-rig** — `~ decision/no-screen-content-parsing` except: the test-only live rig reads trust selector place, input box state and modals as closed words. Start of the rig exception chain the readiness parse sits beside; the adapter must keep the product parse to signatures only.

@history_item n=24 marker=2026-11-19-a-live-stopfailure-payload
**2026-11-19-a-live-stopfailure-payload** — `~ decision/no-screen-content-parsing` except: the rig reads the box row's cell attributes after a turn end, as closed words, never text. Tied to StopFailure hook payload handling, whose parse moves into the adapter here (cf. carried `cry-q23354ui`, the turn-end cause order).

@history_item n=25 marker=2026-11-19-context-as-a-local-command
**2026-11-19-context-as-a-local-command** — `~ decision/no-screen-content-parsing` except: box-row attributes read after a send too — a local command with no turn end; ratified 2026-11-22. Bears on the local-command list the scope routes through the contract: a local command's confirmation path differs from a turn's.

@history_item n=26 marker=2026-11-19-a-fired-scheduled-wake-keeps-the-wheel
**2026-11-19-a-fired-scheduled-wake-keeps-the-wheel** — `~ decision/no-screen-content-parsing` except gains box-row reads before any send; ratified 2026-11-22. Part of the same bound on screen reading the readiness/confirmation seam must not exceed.

@history_item n=27 marker=2026-11-20-a-quoted-modal-never-blocks-a-send
**2026-11-20-a-quoted-modal-never-blocks-a-send** — `~ decision/no-screen-content-parsing` rule: the readiness predicate also reads the compiled shapes over the literals (a modal label row's option shape, the box's rows below it); ratified 2026-11-22. Directly the readiness predicate `src/run/gate.rs` exposes through the contract; the shapes stay compiled in the adapter.

@history_item n=28 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — contract/tui-passthrough/human-keystrokes and decision/human-keystrokes-never-blocked gain the one exception: a start's automatic verify window before the child starts; ratified 2026-11-22. The verify window is Claude host half kept outside the seam (allow-list), so the exception stays as written.

@history_item n=29 marker=2026-11-21-mcp-calls-bounded
**2026-11-21-mcp-calls-bounded** — Added the MCP call deadline to both time-bound rows and `call-deadline` as an instance-unreachable cause. Part of the eight bounds the seam must keep on the driver.

@history_item n=30 marker=2026-11-21-key-after-a-resize
**2026-11-21-key-after-a-resize** — `~ decision/no-screen-content-parsing` except: box-row reads after a KR resize, closed words only; ratified 2026-11-22. Current text of the row's except the rows file carries.

@history_item n=31 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** — The paste became chunks on one queued writer thread: human keys wait behind at most the in-flight chunk and closing marker (contract/tui-passthrough/human-keystrokes, decision/human-keystrokes-never-blocked). Binds `src/run/send.rs` behind the seam: the writer queue's ordering and bound must not move.

@history_item n=32 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** — Added «paste write» to both time-bound rows; `~ decision/critical-path-dialog-answer` names a question first raised by PermissionRequest; `+ decision/compiled-shapes-over-signatures`; zero-viola-bytes exceptions for a keyed start; ratified the no-screen-content-parsing chain. The PermissionRequest-raised question is a hook-payload shape the adapter now alone parses — the dialog critical path must keep it answerable.

@history_item n=33 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** — contract/viola-list-board/order and the structural-equivalent rows gain the tree-drawn wrapped rows (plain-space NAME indent) and the `-- LINKS --` block. The board structure a neutral listing row in `src/cmd/list.rs` must still produce.

@history_item n=34 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — contract/cli-exit-codes/2, contract/cli-refusal/json and decision/json-one-document-no-hint name the answer / send / open exit-2 fixed lines with no document. The answer and send exit-2 paths stay as written when dialog / send move behind the seam.

@history_item n=35 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** — contract/cli-exit-codes/21 and decision/strict-modes-refusal-before-any-write extended to focus (ratified 2026-11-24). Current text of two bound rows; no change from the seam.

@history_item n=36 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — The two time-bound lists capped at «Eight» (three later bounds got rows of their own), contract/cli-exit-codes/21 names `viola up`. Trap: the bound lists are full — any bound the seam surfaces newly must land as its own row, not in these lists.

@history_item n=37 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — contract/cli-exit-codes/10 and decision/send-refused-while-human-typing extended to `switch` (ratified 2026-11-27); switch added to the frame-verb refusal lists. Send and switch share the human-typing refusal the gate behind the seam must keep.

@history_item n=38 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — decision/claude-agents-read-fails-open extended to adopt's preflight; the «Eight» leads of both time-bound rows ratified, standing. The listing read behind the seam feeds revive's and adopt's preflight too, each failing open.

@history_item n=39 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** — `~ decision/claude-agents-read-fails-open`: in the fleet console a failed agents read hands an empty list, so STATUS reads `unknown` (ratified 2026-11-30, amd-ydzpgaj7). A third consumer of the listing: the neutral row type must keep the console's empty-list fail-open as well as the board's and the preflights'.

@history_item n=40 marker=2026-11-28-fleet-a11y-verification
**2026-11-28-fleet-a11y-verification** — `~ decision/state-carried-by-printed-word` gains `gone`. Current state-word list the board and console keep, sourced partly from the listing read.
