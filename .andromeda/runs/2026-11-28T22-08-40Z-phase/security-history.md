@history_item n=1 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (Input Validation) — added `+ decision/console-key-reader-bounded` (raw-mode reads of at most 64 bytes, closed key classes, no key byte on any log line). This is the reader the SC 2.1.1 / 2.1.2 key-reach and no-trap witnesses drive. A test that observes keys must keep key bytes off every line.

@history_item n=2 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (Authentication & Authorization) — added `+ decision/console-terminal-and-home-check` (both stdin and stdout must be terminals, then the home read rule, before any log opens) and `+ contract/strict-modes-refusal/console` (fixed `unable:`/`hint:` pair). These are the console's entry refusals. A PTY harness must give the console a real terminal on both ends, and a refusal shown to the human is a fixed pair, which matters for the SC 3.2.4 label reading.

@history_item n=3 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (Authentication & Authorization) — `~ contract/strict-modes-refusal/console`: at start the refusal writes no line; a home widened mid-run ends the console with exit 1, the pair and one `process-exit` `strict-modes-failed` line. Delegate word, PROVISIONAL. The "a refusal shown" and quit-path modes the no-trap item maps must respect both arms.

@history_item n=4 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (Input Validation; Data Protection) — `~ decision/claude-agents-resolved-from-path` now names viola console (its agents read, resolved on PATH, under MAX_FRAME, run on its own thread). Also added `+ decision/console-agents-child-outlives-quit` (accepted as built, PROVISIONAL). The console's own agents child is the one PATH-resolved child, so tests must keep the test-scoped `PATH` with fake agents. A quit test may see that child live on for up to 5 s.

@history_item n=5 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Input Validation) — `~ decision/console-key-reader-bounded`: now a sequence of closed key classes, with an escape sequence bounded in wait and length. Added `+ decision/console-runs-verbs-as-children` (own exe, `--home`, `VIOLA_NAME`/`VIOLA_DIR` removed, no shell, one child at a time, output read under MAX_FRAME and escaped before it is drawn), `+ decision/console-typed-text-as-data` and `+ decision/console-editing-line-bounded` (Enter/Escape/Interrupt end the read). These rows define every mode and exit key the SC 2.1.1 / 2.1.2 / "no spinner" items measure: one child at a time, and what is drawn while it runs. A changed key or mode is a product change and needs an operator fork. Several rows are PROVISIONAL on a delegate word.

@history_item n=6 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Threat Model Summary) — `~ decision/child-path-trust` gained the exception that console action children are viola's own executable, never a PATH lookup. A later entry set the row's state to provisional. Tests that witness actions must not rely on a PATH-resolved viola.

@history_item n=7 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Data Protection) — added `+ decision/console-action-child-outlives-quit`, `+ decision/console-answer-reads-kind-and-id` (the answer prompt reads only kind and id; a pending question draws one fixed line and starts no child) and `+ decision/console-diagnostics-closed-words` (verb word and exit code, closed key word and count only). These bound what the answer mode and a quit may show or leave. A witness test must assert no name, argument, typed text or child output on a diagnostics line.

@history_item n=8 marker=2026-11-28-the-fleet-on-the-founder-s-host
**2026-11-28-the-fleet-on-the-founder-s-host** (Security Anti-Patterns) — `~ decision/refusals-never-block-human` gained the exception that the console shows a refused action's refusal to the human who typed it: the verb's own lines, no origin change. PROVISIONAL (delegate), on the operator's F-R answer. This is the "a refusal shown" mode the no-trap and consistent-label items read. This chunk's R4b carry comes from that chunk's gated wrap.

@history_item n=9 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** (Input Validation) — added `+ decision/open-closed-argument-allowlist`, `+ decision/open-terminal-direct-spawn`, `+ decision/run-window-flags-checked` and `+ decision/board-window-and-origin-re-parsed`. `~ decision/hyprctl-read-deadline` now says the wrapper's window step resolves hyprctl on PATH under the R8 strip's names. These rows fix what `viola open` writes and spawns, the "fleet starts keep the TUI boundary" reading of open. Its terminal is a direct spawn with a closed argv.

@history_item n=10 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** (Threat Model Summary; Authentication & Authorization; Data Protection) — `~ decision/state-tree-strict-modes-before-use` gained open. Added `+ decision/window-origin-authenticates-nothing`, `+ decision/window-step-moves-own-terminal-window`, `+ decision/window-record-kept-to-snapshot-and-event-log` and `+ decision/open-ancestor-walk-in-memory`. These bound the fleet starts' window effects. Tests must not move or focus a window on the operator's desktop, so any window reading has to come from fakes.

@history_item n=11 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** (Threat Model Summary, the later W1 entry) — `~ decision/cwd-only-in-snapshot` and `~ decision/spawn-cwd-snapshot-only` changed from provisional to standing on the operator's relayed W1 answer: the recorded cwd stands on `viola up`'s terminal argv as built. The cwd may appear there and nowhere else, never on a log line, error or stdout, which binds what the up/revive reading may print.

@history_item n=12 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Input Validation) — `~ decision/open-terminal-direct-spawn` now covers `viola up`, which starts only the pinned `viola revive <name> --origin` in the recorded cwd. `~ decision/run-window-flags-checked` covers revive's hidden `--origin`, and `~ contract/revive-arguments/id` adds `--origin` to `--list`'s conflicts. These are the up/revive rows the TUI-boundary item reads against the code.

@history_item n=13 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Threat Model Summary; Authentication & Authorization) — `~ contract/cli-exit-codes/21` adds up's board-scan refusal. `~ decision/cwd-only-in-snapshot` and `~ decision/spawn-cwd-snapshot-only` add up's terminal argv, landed provisional and later made standing. Added `+ contract/strict-modes-refusal/up` (exit 21, no line, nothing spawned) and `+ decision/up-checks-before-log-and-spawn`. These are up's refusal and ordering constraints for the fleet-start reading and for R4b's rehearsal under a test-owned home.

@history_item n=14 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** (Threat Model Summary; Error Handling; Authentication & Authorization; Data Protection) — exit 21 now covers viola focus. `~ decision/cli-frame-verbs-strict-modes-first` names focus. Added `+ decision/focus-raises-only-ancestry-windows` and `+ decision/focus-ancestor-walk-in-memory`, both later made standing on F-A. A trap was corrected: focus runs the instance check, not the home-tree check, so `decision/state-tree-strict-modes-before-use` dropped it. The console's focus action rests on these. Tests must dispatch no focus to a real compositor.

@history_item n=15 marker=2026-11-25-placing-without-moving-the-view
**2026-11-25-placing-without-moving-the-view** (Authentication & Authorization) — `~ decision/window-step-moves-own-terminal-window`: the step switches back once only when the move changed the workspace, and a failed read changes no placement. Added `+ decision/r7-place-script-closes-own-terminal`. This is the precedent for a live `scripts/r*.sh` acting only on its own terminal, the bound R4b's rehearsal form keeps. Both were ratified 2026-11-27.

@history_item n=16 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (Authentication & Authorization) — added `+ decision/r5-adopt-script-ends-own-processes`, `+ decision/adopt-signals-no-foreign-process` and `+ contract/strict-modes-refusal/adopt`. The start-check rows (`start-checks-home-tree-before-log-opens`, `start-checks-socket-dir-before-bind`) now name adopt. This is the live-script precedent for `scripts/r4-up.sh`: a script ends only processes it started. It bears on R4b-2, whose `instances/` read meets an adopted name such as adopt-probe.

@history_item n=17 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (Data Protection; Threat Model Summary; Secret Management; Input Validation) — the trust-record and `CLAUDE_CONFIG_DIR` rows (`start-writes-trust-record-flag-only`, `no-writes-under-claude-home`, `viola-writes-nothing-in-claude-dir`, `nothing-written-under-claude-home`, `r8-claude-env-strip`, `credential-strip-by-name-only`, `env-not-config-channel`, `no-stored-secrets`) now name adopt's start. `decision/session-id-argv-closed-shape` gained the operator-typed id. Each is ratified W1/W2/W5. These are the picked rows' current wording for any start a test makes. A start under a test home still writes the trust flag into the Claude config its child reads, so `CLAUDE_CONFIG_DIR` must point into test scratch.

@history_item n=18 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** — the operator's own word ratified every PROVISIONAL mark standing at a80df0e5. That covers open, up, window, lineage, launch-pair, switch and r7 rows, among them `open-closed-argument-allowlist`, `open-terminal-direct-spawn`, `run-window-flags-checked`, `board-lineage-and-links-name-checked`, `up-checks-before-log-and-spawn` and `window-step-moves-own-terminal-window`, all now standing. The fleet-start rows this chunk reads are settled. Only the 2026-11-28 console rows remain provisional.

@history_item n=19 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** — added `+ decision/lineage-parent-authenticates-nothing`, `+ decision/lineage-kept-to-snapshot-and-event-log` and `+ decision/board-lineage-and-links-name-checked`. R4b-1's "at least one live parent edge" reads lineage, which stays in the snapshot and event log and authenticates nothing. The script must print words only, never a name or an id.

@history_item n=20 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** — revive spawns in the recorded cwd, used only as the spawn directory. The session id after `--resume` has the closed shape, and `--list` prints only session-shaped ids. Revive checks the instance before using state. These are the origin of `revive-recorded-cwd-spawn-dir`, `session-id-argv-*` and `refusals-hold-no-paths-pids-ids`. R4b-1 reads session-start lines, so it must print no id characters, consistent with these rows.

@history_item n=21 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — the start of run and revive writes the CLI trust flag for an untrusted spawn folder. The recorded cwd becomes the trust-record key (`~ revive-recorded-cwd-spawn-dir`, `~ revive-cwd-spawn-only`, `~ cwd-only-in-snapshot`, `~ spawn-cwd-snapshot-only`), and `CLAUDE_CONFIG_DIR`'s value is read when kept. Any test start writes into the Claude config its child reads, so the test environment must keep that config in test scratch and never in the real `~/.claude*`.

@history_item n=22 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** — the terminal colour facts `NO_COLOR`, `TERM` and `COLORTERM` are admitted, compared only, for viola list's human mode; `COLUMNS`, `CLICOLOR` and `CI` are never read; width comes from the host terminal size. This is the origin of `colour-env-only-compared`, `terminal-colour-facts`, `colour-facts-choose-sgr-only` and `no-width-or-colour-override-env`. SC 1.4.1 "states by word" holds because the console draws no colour. Any colour or env read added to the console would widen this admitted set and need its own entry.

@history_item n=23 marker=2026-10-11-the-board-viola-list
**2026-10-11-the-board-viola-list** — `viola list` became a strict-modes entry point with a whole-board refusal and no line. Rows escape every control character as `\xHH` so each stays one line. This is the origin of `whole-board-refusal`, `list-scan-checks-before-open` and `human-output-escapes-controls`. The console's board and the 80-column cut must keep the one-line escaping the focus-visible and redraw readings rest on.

@history_item n=24 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (the board's one rule on the home) — `board::scan` holds the home to the read rule, so a readable home is refused with or without an instance. Other sub-entries of this chunk add the `socket-dir-refused` cause and the socket-directory check at the start and at clients. These are the origin of `list-home-read-rule`, `board-home-read-rule` and `start-checks-socket-dir-before-bind`. Test homes must be 0700 or every console and board start refuses.

@history_item n=25 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (the board's read rule confirmed) — the OPEN mark on the board's read rule is lifted on the founder's word. `board-home-read-rule` stands ratified.

@history_item n=26 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** — every client checks the instance before reading the snapshot, and a refusal writes no line. The home tree is checked at run/revive start before the wrapper log. Unstattable homes are refused, and the diagnostics opens refuse symlinks. This is the origin of `strict-modes-before-snapshot-read`, `client-strict-modes-first`, `start-checks-home-tree-before-log-opens` and `unstattable-home-refused`. A standing trap: opening a log narrows the home to 0700, so a check placed after it passes a widened home (`strict-refusal-leaves-no-trace`, `strict-check-before-narrowing`).

@history_item n=27 marker=2026-10-10-budget-governor
**2026-10-10-budget-governor** (the two instance checks ahead of any log) — this is the measured precedent that a log opened before or after a refused check erases the state the check refuses. It is the reason behind `strict-refusal-leaves-no-trace` and `start-checks-home-tree-before-log-opens`, and any console witness of a refusal must read the mode left as found.

@history_item n=28 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — exit 21 names a closed cause in `detail`. The `unwrapped-name` and `endpoint-lost` hints come last on stderr in plain ASCII, and the `tests/cross_exit_causes.rs` table checks that no two codes share a hint. These are the refusal lines the console shows verbatim, so the SC 3.2.4 label reading must take them as fixed verb output and not reword them.

@history_item n=29 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — clients take a peer's refusal or detail only as a code word (`is_code_word`) and a fault only through `sanitised_fault`, with a visible-unknown-word exception. This is the origin of `client-reads-closed-values-only` and `reply-code-words-validated`. The console's refusal lines inherit this screen: a refused action shows only closed words.

@history_item n=30 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — the `claude agents --json` child is bounded and killed at 5 s, parses into the closed `oversize`/`malformed`, and fails open. An unwrapped name is never a ViolaName or target and is printed through `escape_row`. This is the origin of `claude-agents-read-fail-open`, `agents-row-name-not-a-target` and `escape-terminal-controls`, which the console's agents read and drawn rows rest on.

@history_item n=31 marker=2026-10-08-first-live-test-and-self-drive
**2026-10-08-first-live-test-and-self-drive** — the human's terminal on `viola run`'s stdin is recorded as an attack-surface vector: a key reaching it is the human's whoever typed it. An agent typing keys with `wtype` was a founder-ratified boundary widening on a nested compositor only. This is the trap behind the scope's "no key to a real terminal": every key a11y test must type only into a PTY the test owns.

@history_item n=32 marker=2026-11-15-live-round-on-the-trimmed-product
**2026-11-15-live-round-on-the-trimmed-product** — added `+ decision/live-round-rig-keys-own-pty`: a live round's rig keys only into its own pty, with the founder's word anew per chunk. Any live clause this chunk gates at the operator's host falls under this grant.

@history_item n=33 marker=2026-11-17-standing-live-rig
**2026-11-17-standing-live-rig** — `~ decision/live-round-rig-keys-own-pty`: one standing rig with a closed argv grant (two down-arrows, Enter only on a read trust row, one x and one DEL), viola typing into no dialog. Added `+ live-rig-credentials-copy` and `+ live-rig-isolated-child`. Ratified 2026-11-22. This is the key grant that bounds any live reading; nothing outside it may be typed.

@history_item n=34 marker=2026-11-17-first-readings-on-the-standing-rig
**2026-11-17-first-readings-on-the-standing-rig** — `~ decision/live-round-rig-keys-own-pty` reached its current rule: the per-chunk word binds only the argv grant; the stop (Ctrl-C into its own pty, or a no-key group kill) needs no word. This is the picked row's present wording, which a gated live clause of this chunk must respect.

@history_item n=35 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — added `+ decision/launch-flags-checked`, `+ launch-pair-argv-crossing`, `+ launch-flags-refused-after-dashes`, `+ launch-pair-kept-to-snapshot-and-event-log` and `+ launch-pair-authenticates-nothing`. `cli-input-trust-boundary` now names the model and effort word checks. The console's switch hands typed words only as `--effort=`/`--model=` values, which these checks bound. Ratified 2026-11-27.

@history_item n=36 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — added `+ switch-ends-only-its-own-child`, `+ switch-refusal-order`, `+ contract/wrapper-channel-methods/switch` and `+ switch-method-behind-ipc-controls`. Exit 12 and `cli-frame-verbs-strict-modes-first` now name switch. The console's switch action and its refusals rest on these. Ratified 2026-11-27.

@history_item n=37 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** — `~ decision/send-text-is-one-bracketed-paste` and `~ decision/bridge-send-one-bracketed-paste` gained the paste-cut exception. Added `+ contract/channel-refusal/paste-cut`. The console's send hands text on stdin unchanged to `viola send`, so its refusal shown can be paste-cut among the not-delivered words.

@history_item n=38 marker=2026-10-09-epoch-3-cleanup
**2026-10-09-epoch-3-cleanup** (trailing CR and LF removed; an empty typed text refused) — this is the origin of `empty-typed-text-refused`, `empty-text-refused` and `contract/send-refusal/empty-text`, and of `never-refuse-line-breaks`. An empty send from the console editing line is refused `empty-text`, one of the refusal modes the no-trap item maps.

@history_item n=39 marker=2026-10-07-a-send-ending-in-a-newline-is-confirmed
**2026-10-07-a-send-ending-in-a-newline-is-confirmed** — "reject, don't strip" stands for refused characters (`reject-dont-strip-paste-text`, `refused-text-never-stripped`), and any other removal from sent or answer text needs its own ruling. The console must hand typed text unchanged, so the witnesses must not rely on any stripping.

@history_item n=40 marker=2026-11-18-browser-tools-prompt-modal
**2026-11-18-browser-tools-prompt-modal** — `~ decision/unverified-cli-gate`, `~ decision/dialog-answers-need-verify-stamp` and `~ contract/cli-exit-codes/12`: a stamp counts when every relied row is pass, or absent on the browser-tools-prompt row alone. Ratified. The console's answer action reaches exit 12 under fakes without a matching stamp, and the witnesses must seed or expect it accordingly.

@history_item n=41 marker=2026-10-19-overseer-switch-to-viola
**2026-10-19-overseer-switch-to-viola** — question option text and descriptions cross into `events.ndjson`, `hook.dialog` and `wait --json` by the founder's widening. Upstream question and option text is never a command (R1). This is why `console-answer-reads-kind-and-id` keeps the console from drawing question or option text; an a11y fix that labels a pending question by its text would cross it.

@history_item n=42 marker=2026-11-19-context-as-a-local-command
**2026-11-19-context-as-a-local-command** — `~ contract/wrapper-channel-methods/send`: a listed local command sent before its transcript exists, or on an unverified CLI, answers ok with confirmed false (unconfirmable). This is a result the console may show after send, part of the "result shown" state that must be carried by a word (SC 1.4.1).

@history_item n=43 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (Threat Model Summary: 3 rows) — `~ contract/wrapper-channel-methods/answer`: a PermissionRequest-raised question is answered allow with `updatedInput`. `verify-screen-read-against-literals` and `verify-signature-only` gained the compiled shapes. The same wrap ratified all of Epoch 4's provisional marks, the live-rig rows among them. The answer contract is a picked row behind the console's answer mode.

@history_item n=44 marker=2026-11-14-hyprland-seam
**2026-11-14-hyprland-seam** — added `+ decision/hyprctl-read-deadline` and `+ decision/hyprland-reply-text-dropped`. `child-output-tolerant` and `child-output-tolerant-unknown` now read a failure as unknown or a closed failure word, and the Address validator lives in the seam crate. The fleet starts' window step reads hyprctl, and no window title may reach a line. The scope allows read-only compositor queries only.

@history_item n=45 marker=2026-11-23-seam-requests-for-viola-open
**2026-11-23-seam-requests-for-viola-open** — `decision/hyprctl-read-deadline` became standing at 5 s. The recorder's string allowlist gained monitors and the move. Added `+ decision/hyprland-recorder-moves-own-window`. Any compositor reading this chunk names stays read-only, and a recorder or move belongs to its own window only.

@history_item n=46 marker=2026-10-18-plugin-precedence-live-readings
**2026-10-18-plugin-precedence-live-readings** (the VIOLA_DIR home step ratified) — the CLI verbs' `VIOLA_DIR` step and canonicalisation were ratified (`cli-home-resolution-order`). The console removes `VIOLA_NAME`/`VIOLA_DIR` from its action children and passes `--home`, which rests on this resolution order.

@history_item n=47 marker=2026-10-10-self-healing-state
**2026-10-10-self-healing-state** — readers skip and count torn lines and never write, and the next append heals the log. This is the origin of `readers-tolerate-torn-lines`, `events-reader-bounded-lines` and `state-readers-never-write`. R4b-1's read of each instance's session-start lines in its events log must tolerate torn lines and write nothing.

@history_item n=48 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** — the bounded-reader census (`product_readers_are_each_bounded_or_named`) requires every product reader to be bounded or named. This is the origin of `bounded-readers-census`. Any new product read found while verifying the console must pass it.

@history_item n=49 marker=2026-10-03-mutation-scoring-completion
**2026-10-03-mutation-scoring-completion** — pre-push launches every child natively under `env -i` with only `HOME` (from passwd) and `PATH`, and no other launcher exists. This is the origin of `pre-push-empty-environment-launch` and `hermetic-child-environment`. The test-scoped `PATH` and the folded pre-push coverage watch run under this hermetic launch, and a host-valued assignment would be a boundary widening.

@history_item n=50 marker=2026-09-28-capability-ledger-and-viola-verify
**2026-09-28-capability-ledger-and-viola-verify** (`MAX_FRAME` consumers extended, verify's CI split) — the real CLI runs only locally, and CI runs verify only against the fake agent. This is the origin of `real-cli-local-only` and `ci-no-secrets-no-real-claude`. It is why every a11y witness here runs on fake agents, with any real-claude clause GATED to the operator's host.

@history_item n=51 marker=2026-11-12T03-23-49-rows
**2026-11-12T03-23-49-rows** — the masters became rows, each verified against the code. A master holds what a planner must respect, and its rows change only through amendment. The scope's "master rows only on the operator's word" (a new no-key-trap rule row among them) lands through this row form, each `+` handle a fork.
