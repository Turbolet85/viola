@history_item n=1 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — added the console's named exceptions: `~ decision/static-linear-output` (redraws its frame on a resize) and `~ decision/cli-no-interactive-input` (reads keys from stdin in raw mode, redraws on a resize); `~ contract/log-identity/process` gained `process:"console"` with no instance; `contract/cli-fixed-message/form` gained the console's two refusals. This chunk's floor-key rule (only `q`, Ctrl-C and a resize act below 80x24) narrows key handling inside exactly these named exceptions; a resize stays the one non-key event that acts, and any new console text below the floor must keep the fixed-message and no-instance log discipline.

@history_item n=2 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** — `~ decision/static-linear-output` and `~ decision/cli-no-interactive-input` widened the console exception to a redraw when the fleet it shows changes; `decision/claude-agents-read-fails-open` and `decision/strict-modes-refusal-before-any-write` gained console clauses (mid-run refusal restores the terminal first). Matters because below the floor the console still redraws on fleet change and resize, and the kept prompt must be redrawn as it was once the frame fits; Ctrl-C/strict-modes exits must still restore the terminal from the below-floor stretch.

@history_item n=3 marker=2026-11-28-console-actions
**2026-11-28-console-actions** — `~ decision/static-linear-output` (redraw when a key moves the selection or opens a prompt); `+ decision/console-no-key-trap` (n/Escape leaves a confirm, Escape leaves the editing line and answer prompt, Ctrl-C ends from every mode, terminal restored; guard `console_ctrl_c_ends_from_every_mode`); `+ decision/console-editing-line-exception`; `+ decision/console-selection-by-gutter-mark`. The trap to watch: F2 drops Escape and `n` below the floor, so the no-key-trap row must still hold there through `q` and Ctrl-C (Ctrl-C from every mode, a kept open prompt included); the editing line's text is kept, not cancelled, across the below-floor stretch; `console_scroll_follows_the_selection` at 80x5 moves selection by `j`/`k`, which F2 now drops.

@history_item n=4 marker=2026-11-28-fleet-a11y-verification
**2026-11-28-fleet-a11y-verification** — the upstream entry whose forks F2, F7, F8 this chunk lands: `~ decision/console-selection-by-gutter-mark` guard `view_selected_row_past_the_columns_keeps_its_gutter`; `~ decision/console-no-key-trap` provisional to standing (F5 «Подтвердить как есть»); `~ decision/state-carried-by-printed-word` gained `gone`; `+ decision/console-key-labels-prefix-their-words`. Matters: the no-key-trap row now stands as written, so the below-floor key drop must not contradict it (an amendment to its wording may be owed if Escape no longer leaves a prompt below the floor); `gone` rows are the ones a named `viola up` (and the console's `v`) now takes whatever the heartbeat.

@history_item n=5 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — `+ contract/viola-up-output/instance-line` (one plain-ASCII line per instance, `<name>  <word>` or `<name>  live  <placement>`, no SGR, one write); `~ contract/cli-exit-codes/21` named `viola up` on the board's strict-modes refusal; the time-bound rows reworded to «Eight» and `decision/open-live-wait-bound` noted up's reuse of open's 30 s wait as no new bound. F8 changes `pick`'s named arm, so a named up of a gone instance ended this boot now prints a taken line where it printed `not-taken`; the instance-line form and exit 21 must stay as they are, and no new time bound is added.

@history_item n=6 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** — ratified the delegate-word `+ contract/viola-up-output/instance-line` (amd-hskjgrmk) and the `send`/`switch` `human-typing` rows, every PROVISIONAL mark at a80df0e5 ended. The instance-line row this chunk's named `up` prints through stands on the operator's own word; F8 changes which instances are taken, not the line.

@history_item n=7 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — new «a start against a holder» entity: exit 1 tells `stale-heartbeat` (a stale holder; stale heartbeat is exit 1's cause alone) from `already-live` (live holder or a fresh replayed beat); a frame verb against a stale instance reads `instance-dead`. These are the picked `contract/start-holder-refusal/*` rows: a named `viola up` that now takes a gone instance whatever its heartbeat must not change how a start against a holder refuses, and the unnamed rule's heartbeat-before-boot test rests on the same heartbeat reading.

@history_item n=8 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — `~ contract/log-identity/process` named a `viola adopt` start under `process:"run"`; `~ contract/tui-passthrough/entry` added adopt; start-refusal rows gained adopt. The process row the console's log tag lives in; a revive reached through the console's `v` (`viola up <name>`) starts under `process:"run"`, the console itself staying `process:"console"`.

@history_item n=9 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** — `~ decision/wheel-ignores-terminal-events` except (a keyed start's automatic-verify lines before the child) and `~ decision/portable-pty-outer-pty-driver` except (checks hold from the child's start); `~ decision/zero-viola-bytes-on-the-terminal`. Both are picked rows: the console floor-key and named-up tests run on the same portable-pty outer-PTY driver, and a resize there is a non-editing event that must still move no wheel.

@history_item n=10 marker=2026-11-24-adopt-s-resume-folder
**2026-11-24-adopt-s-resume-folder** — `~ decision/wheel-ignores-terminal-events` except gained a not-resumed `viola adopt`'s refusal after the child ends. The picked row's except text as it stands; any wording this chunk adds to it must keep both named exceptions.

@history_item n=11 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — `contract/tui-passthrough/human-keystrokes` and `viola-terminal-bytes` hold from the child's start, with the automatic-verify window the one exception; `decision/human-keystrokes-never-blocked` gained that except. The origin of the picked portable-pty row's except; the console is its own surface, not the passthrough, so its floor key drop is no breach of the never-blocked rule, which binds `viola run`/revive starts.

@history_item n=12 marker=2026-10-04-the-wheel
**2026-10-04-the-wheel** — set the closed non-editing list (focus reports, mouse reports, terminal replies; every other byte editing), proved by the classifier's unit table, case (3) step-wise behind a resize receipt. Basis of the picked `decision/non-editing-sequences` and `decision/stdin-classifier-non-editing-list` rows; the console's below-floor reading of keys (act only on `q`, Ctrl-C, resize) is a separate closed class in `src/console/keys.rs`, not this classifier.

@history_item n=13 marker=2026-10-08-first-live-test-and-self-drive
**2026-10-08-first-live-test-and-self-drive** — widened the terminal-reply grammars by exact match (one-field and one-prefix neighbours stay typing) and recorded a supplemental live takeover reading, never gating. Source of the picked `decision/stdin-classifier-non-editing-list` («ratified, exact grammars») and `decision/live-readings-never-gate`: this chunk fires no live arm, and its tests gate on fakes only.

@history_item n=14 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — the a11y cases run in the `test` job's single instrumented `coverage` suite on `ubuntu-latest` alone, gated by `gate --require coverage,doctest`; each tui boundary clause its own nextest case there; F-W2 passes through with no Windows arm; runner `scripts/agent-run.sh run`. The home of the picked CI rows: the new floor-key and named-up cases land as ordinary nextest cases inside `coverage`, none skipped.

@history_item n=15 marker=2026-10-16-remove-the-browser-leg
**2026-10-16-remove-the-browser-leg** — cli/tui a11y cases became nextest cases in the `coverage` suite, no a11y stage, artifact or driver of their own; the failure condition is a `gate --require coverage,doctest` breach (`suite-failed`, `suite-skipped`, `suite-missing`, `artifact-missing`); zero flakiness bans `#[ignore]`; §11 bans a `suite` value or separate a11y driver. Basis of the picked `decision/a11y-runs-in-existing-test-suites`, `a11y-gate-breach-fails-build`, `zero-flakiness`: the changed `console_scroll_follows_the_selection` and `console_revive_reaches_an_ended_instance` must be fixed, never ignored or retried.

@history_item n=16 marker=2026-09-24-quality-gates
**2026-09-24-quality-gates** — moved CI's CLI output-discipline evidence into the single instrumented `coverage` suite gated by `gate --require coverage,doctest`; failures surface as nextest failures in `suites[].failures[]`. Origin of the picked `decision/a11y-cases-inside-coverage-suite` and `decision/ci-test-gate-no-skips`.

@history_item n=17 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** — the cli checks are `std::process::Command` with literal pins (was assert_cmd/trycmd); every fixed CLI string pinned by literal; the tui driver portable-pty `=0.9.0`, inherited, never re-pinned. Basis of the picked `decision/cli-output-discipline-assertion-tools`, `cli-a11y-by-literal-tests`, `fixed-cli-strings-pinned`, `tui-boundary-driver-pin`: `tests/cli_up.rs` pins `up`'s lines by literal, and the console floor-key cases ride the workspace's portable-pty pin.

@history_item n=18 marker=2026-09-28-mutation-testing-to-the-epoch-boundary
**2026-09-28-mutation-testing-to-the-epoch-boundary** — the CLI output-discipline invariants P4, P6 meet mutation only at the epoch-boundary audit (`run --mutants`), no per-chunk or CI mutation gate. Bears on the picked `decision/cli-invariants-pass-in-ci`: this chunk runs no mutation (also a scope boundary).

@history_item n=19 marker=2026-11-08T20-32-52-wrap
**2026-11-08T20-32-52-wrap** — §5–§7 frontend stubs became N/A, §5 naming the terminal fleet console's keyboard reach as «Fleet a11y verification»'s; no web or graphical frontend. The picked §5 overview: the console's keyboard reach (now with the below-floor floor keys) is carried by the console rows, not by any web keyboard contract.

@history_item n=20 marker=2026-11-13-verify-readiness-on-the-input-box
**2026-11-13-verify-readiness-on-the-input-box** — `~ decision/no-screen-content-parsing` rule named the compiled footer, input-box rule and prompt rows, the prompt row read for its opening char only (ratified at 2026-11-27T19-07-11Z-wrap). A picked row: the console's tests read viola's own console frame, never the rendered `claude` screen beyond its signatures.

@history_item n=21 marker=2026-11-20-a-quoted-modal-never-blocks-a-send
**2026-11-20-a-quoted-modal-never-blocks-a-send** — `~ decision/no-screen-content-parsing` rule gained «the compiled shapes over them». Current wording of the picked row; this chunk adds no screen reading.

@history_item n=22 marker=2026-11-21-key-after-a-resize
**2026-11-21-key-after-a-resize** — `~ decision/no-screen-content-parsing` except gained the rig's box-row cell-attribute reading after a KR resize (ratified 2026-11-22T17-29-41Z-wrap). The latest form of the picked row's except, and a precedent for a key read after a resize as a test-only closed-word reading; the console's resize-then-key floor cases read no vendor screen.
