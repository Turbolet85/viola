@history_item n=1 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** — (amd-xfp5zvcf, amd-dhjwvlu4, amd-7iu65p4v, amd-wojncy7h) the 0.1.0 done-check, this chunk's direct precedent. Its CARRY 1 re-worded every trycmd / assert_cmd claim to `std::process::Command` plus literal pins, which is where rows decision/cli-a11y-by-literal-tests, decision/refusal-layout-literal-pins, decision/fixed-cli-strings-pinned(-by-literal) and decision/cli-output-discipline-assertion-tools come from. It also moved the outer-PTY driver to portable-pty `=0.9.0`. The pattern to follow: a done-check disposes its carries into master text by name.

@history_item n=2 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** — (amd-bmahfviv) gave `DIALOG_HOLD_MIN` / `DIALOG_HOLD_MAX` the owner «0.2.0's first entry» on the founder's conditional, and both stayed PROVISIONAL. The 0.2.0 done test should confirm that owner discharged it (see 2026-11-15-live-round-on-the-trimmed-product) or name it as a residual. Rows: decision/dialog-hold-bounds-the-driver, contract/event-line/dialog-expired.

@history_item n=3 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** — made the dialog hold configurable (60–3600 s) and added the `dialog-expired` line that wakes `wait`. The hold bounds the driver, never the human. This is the origin of decision/dialog-hold-bounds-the-driver and contract/event-line/dialog-expired, which the console-path tests (permission `n`, plan `y`) rest on.

@history_item n=4 marker=2026-11-15-live-round-on-the-trimmed-product
**2026-11-15-live-round-on-the-trimmed-product** — moved decision/dialog-hold-bounds-the-driver from provisional to standing after the ceiling was measured live. This is the evidence for any done-test reading of the dialog-hold carry.

@history_item n=5 marker=2026-10-16-remove-the-browser-leg
**2026-10-16-remove-the-browser-leg** — put the cli / tui a11y cases inside the `coverage` suite, with `gate --require coverage,doctest` as the verdict. A breach is `suite-failed` / `suite-skipped` / `suite-missing` / `artifact-missing`. It banned `#[ignore]` (zero flakiness), and a11y has no artifact or suite value of its own. This defines "every gate green" for the a11y side. Rows: decision/a11y-cases-inside-coverage-suite, decision/a11y-gate-breach-fails-build, decision/zero-flakiness, decision/no-own-a11y-artifact, decision/a11y-runs-in-existing-test-suites.

@history_item n=6 marker=2026-09-24-quality-gates
**2026-09-24-quality-gates** — moved CLI output-discipline evidence under the CI test job's single instrumented `coverage` suite (`run --coverage`). That suite's profile merge is what cry-sh2hk5wm's truncated-profile red breaks. Any mend must keep the a11y cases reporting inside `coverage`, with failures only in `suites[].failures[]` (contract/structured-violation-json/suites-failures).

@history_item n=7 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — (amd-ob6ilhui, amd-hcbqnaev, amd-ra6p35f6, amd-t4neqrve) set the matrix to `[ubuntu-latest]` alone and the runner to `scripts/agent-run.sh run`. Each tui boundary clause became its own nextest case on that leg. Added the Linux-only platform line, and the manual pass is now Orca alone (GNOME Terminal for cli, foot on Hyprland for tui), founder-owned and gating nothing. "Every gate green on Linux" is read on this one leg. Rows: decision/linux-only, decision/manual-orca-pass, decision/manual-a11y-pass-gates-nothing.

@history_item n=8 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — (amd-cxsgoqj5) a dated measurement on retired legs is re-worded by its owner and never left as current. That is the precedent for how this done-check states CI readings: dated, with their run ids.

@history_item n=9 marker=2026-09-28-mutation-testing-to-the-epoch-boundary
**2026-09-28-mutation-testing-to-the-epoch-boundary** — the CLI output-discipline invariants P4 / P6 meet mutation only at the epoch-boundary audit (`run --mutants`). This chunk is Epoch 7's close and its scope says "no mutation run". The plan should state that the epoch audit (the 2026-11-30T17-05-01Z code audit) covers it. Row: decision/cli-invariants-pass-in-ci.

@history_item n=10 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** — (amd-wjuy56h4, amd-wmthfgif, amd-hv7cbqdf) added `socket-dir-refused` as exit 21's sixth cause, and the entity names EIGHT frame verbs. The hint is pinned by `SOCKET_DIR` / `HINT` with `no_hint_names_release` / `no_two_codes_share_a_hint`. The start's refusal is exit 1. This is the source of carry cry-a3aymvgi's stale «eight» count. Rows: contract/frame-verb-refusal/socket-dir-refused, decision/socket-dir-refusal-before-any-frame, contract/instance-unreachable-detail/socket-dir-refused.

@history_item n=11 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — added `switch` to the strict-modes-failed and server-verify-failed frame-verb lists but NOT to the socket-dir-refused list. This is why the frame verbs are now nine and why cry-a3aymvgi finds a stale «eight». The same entry extended exit 10 `human-typing` to switch and added decision/respawn-reap-bound (10 s, standing at 2026-11-27T19-07-11Z-wrap). That bound is the RESPAWN_REAP_BOUND in carry cry-ejve3s6v (R6a/R6b, v2-31).

@history_item n=12 marker=2026-10-26-explicit-session-links
**2026-10-26-explicit-session-links** — the precedent for a frame-verb count moving: «six» → «eight» when link / unlink joined, with every list naming the verbs re-worded in one pass. The count fix for socket-dir-refused (cry-a3aymvgi) needs the same treatment.

@history_item n=13 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — (amd-hskjgrmk, amd-aw7jxlya, amd-2slcezqa) added contract/viola-up-output/instance-line (plain ASCII, no SGR, one write per line). Extended contract/cli-exit-codes/21 to `viola up` on the board's strict-modes refusal. Added decision/open-live-wait-bound (30 s, then not-live), which `up` reuses. cry-77isipm2's new tests for up's `not-live` outcome and `boot-time-unread` refusal must hold these rows.

@history_item n=14 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** — ratified the delegate marks of contract/viola-up-output/instance-line, switch's exit-10 and human-typing rows, decision/respawn-reap-bound and adopt's not-resumed wheel exception, all as they stand. The up and switch rows this chunk's tests and carries touch are therefore standing, not provisional.

@history_item n=15 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** — extended exit 21 and decision/strict-modes-refusal-before-any-write to `viola focus` before any compositor read. Ratified by amd-chrwe53y, which also records that focus's 5 s compositor read adds no new bound. This is part of the fleet-verb panic and refusal surface the done test reads.

@history_item n=16 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — (amd-5iloyke2, amd-t56hv7r7, amd-brkf4xj5, amd-nq5jwfk7, amd-tfsofqpx) added adopt to the start refusals, contract/log-identity/process, the fixed-message form and contract/cli-refusal/unable-line («two own refusals»). It made adopt a way into the passthrough. Its later wrap ratified the «Eight» leads of decision/time-bounds-never-on-human and decision/time-bounds-fall-on-the-driver as standing (amd-k2c3cma2, amd-p2adyjzy, amd-y3t2lind…amd-el2hj6zz). A new bound lands as a row of its own, never in those lists.

@history_item n=17 marker=2026-11-24-adopt-s-resume-folder
**2026-11-24-adopt-s-resume-folder** — moved contract/cli-refusal/unable-line to adopt's «three own refusals» (not-resumed) and extended contract/cli-fixed-message/form. It added a second exception to the wheel's zero-bytes rule (a not-resumed adopt's pair after the child ends). Adopt is one of the fleet verbs whose panics the done test reads.

@history_item n=18 marker=2026-11-25-placing-without-moving-the-view
**2026-11-25-placing-without-moving-the-view** — added `viola verify`'s untrusted-folder refusal to contract/cli-fixed-message/form. The row as picked has the closed list of fixed-message refusals.

@history_item n=19 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — `viola open`'s exit-2 program refusal joined the exceptions to one `--json` document (contract/cli-exit-codes/2, decision/json-one-document-no-hint, contract/cli-refusal/json). `open` is one of the fleet verbs in the zero-unlogged-panics reading.

@history_item n=20 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — named `viola console` as its own surface. It is the except on decision/static-linear-output and decision/cli-not-keyboard-interactive (raw-mode keys, redraw), added `process:"console"` with no instance to contract/log-identity/process, and added the console's two refusals to contract/cli-fixed-message/form and to decision/strict-modes-refusal-before-any-write (exit 1). The console is in the done test's panic reading, and its records carry `process:"console"`.

@history_item n=21 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** — widened the console exceptions to a redraw on a fleet change. decision/claude-agents-read-fails-open now hands an empty list in the console (STATUS reads unknown). decision/strict-modes-refusal-before-any-write gained the console's mid-run refusal: terminal restored, exit 1, one process-exit line. All were ratified at 2026-11-30T17-16-05Z-wrap.

@history_item n=22 marker=2026-11-28-console-actions
**2026-11-28-console-actions** — added the console's actions (confirm, answer prompt, editing line), decision/console-no-key-trap and decision/console-editing-line-exception, and extended the static-output except to selection and prompt redraws. cry-77isipm2's new over-the-fakes tests (a permission answered `n`, a plan answered `y`, the `busy` refusal while an action runs, src/console/mod.rs) exercise exactly these modes and must keep the no-key-trap and one-key-leaves rules.

@history_item n=23 marker=2026-11-29-console-floor-keys-and-a-named-up
**2026-11-29-console-floor-keys-and-a-named-up** — limited decision/console-no-key-trap and decision/console-editing-line-exception to «at or above the 80x24 frame floor». Below the floor, n / Escape / Enter are unbound and Ctrl-C still ends from every mode. New console tests should run at or above the floor, or assert the below-floor form.

@history_item n=24 marker=2026-11-28-fleet-a11y-verification
**2026-11-28-fleet-a11y-verification** — added `gone` to decision/state-carried-by-printed-word and added decision/console-key-labels-prefix-their-words (rel, rev, sw, ans). It made decision/console-no-key-trap standing and gave guards to the gutter-mark and revive-zero-bytes rows. This was the console's a11y verification entry, and its guards are part of what "every gate green" holds.

@history_item n=25 marker=2026-11-30T17-16-05Z-wrap
**2026-11-30T17-16-05Z-wrap** — the last wrap before this chunk. The operator's «Ратифицировать всё» ended every PROVISIONAL mark standing at 46fae1f0 (the console rows: static-output except, key trap, editing line, gutter mark, key-label prefix, agents-read and strict-modes console clauses, log-identity console). No a11y row this chunk rests on stays provisional. Its inputs are where the v2-28 confirmation is recorded.

@history_item n=26 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** — (amd-6ykawwgx, amd-qz4yruua, amd-vs6xk4ua, amd-zvwgc5n4) extended decision/critical-path-dialog-answer to «a question first raised by PermissionRequest». Added paste write to both time-bound lists. Split decision/compiled-shapes-over-signatures into its own row, and ratified Epoch 4's delegate marks. These are the critical-path and time-bound rows the console's permission and plan answer tests must respect.

@history_item n=27 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — decision/run-diagnostics-off-terminal gained «the start's trust step reports its word in one `trust-record` line there, never as a refusal, exit code or hint». The config lock wait joined both time-bound lists. This is the `trust-record` behaviour behind carry cry-3aruqnl2 (the relied `trust-record` row, read `pass` live on 2.1.325 only).

@history_item n=28 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — a keyed start's automatic verify window is the one named exception to human-keystrokes-never-blocked and to zero viola bytes. This is the auto-stamp mechanism behind "relied rows stamped" and the 2.1.326 / 2.1.327 / 2.1.328 stamp carries (cry-hgpcvcy7, cry-7jlshvj2). Ratified at 2026-11-22T17-29-41Z-wrap.

@history_item n=29 marker=2026-11-18-browser-tools-prompt-modal
**2026-11-18-browser-tools-prompt-modal** — contract/viola-verify/step-line now prints `pass|absent|fail`, with `absent` only on the browser-tools-prompt row. This bears on carry cry-eqecli3c (the browser-tools-prompt literal and the 24th relied row read live on 2.1.325 only) and on the stamped-row count the done test states.

@history_item n=30 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — built `tests/cross_exit_causes.rs` with `no_two_codes_share_a_hint` and `no_hint_names_release` (the picked guards of decision/one-hint-per-code and decision/no-hint-names-release). It put the cause in exit 21's `detail` (contract/cli-exit-codes/21). Any hint or code touched while disposing carries must keep these tables green.

@history_item n=31 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — added the census `error_bodies_each_name_a_writer_and_a_witness_that_stand` (the guard of decision/error-bodies-have-writer-and-witness) and `product_error_writers_are_each_named`. It defined the code-word screen (contract/code-word/format) and made `unknown`'s detail a code word or nothing (the except on decision/refusal-ends-with-hint). Every new error writer or refusal in the built items must be named in the census.

@history_item n=32 marker=2026-10-13-interrupted-verify-cleanup
**2026-10-13-interrupted-verify-cleanup** — verify's interrupted pair (one `unable:` line, `hint:` last, exit 1), the origin of that clause in contract/cli-refusal/unable-line. It is relevant if any verify reading in the done test meets an interrupted run.

@history_item n=33 marker=2026-10-07-send-waits-out-the-paste-hint
**2026-10-07-send-waits-out-the-paste-hint** — the boundary case is sequenced on the wrapper's `channel-request` line and the `wheel` record, never a timer, and it states its limit. This is the precedent behind decision/boundary-tests-sequenced-on-records. The new console and up tests over the fakes, and any mend to the hanging wait tests (cry-x5wbcckc), should sequence on records, not clocks.

@history_item n=34 marker=2026-10-19-overseer-switch-to-viola
**2026-10-19-overseer-switch-to-viola** — the takeover clause's second live reading, supplemental and never gating. Its precedent is decision/live-readings-never-gate, which applies to every «unmeasured on a real CLI» carry this chunk can only defer or rule on, never gate on.

@history_item n=35 marker=2026-11-17-standing-live-rig
**2026-11-17-standing-live-rig** — first named the test-only live rig's exception to decision/no-screen-content-parsing (closed words only, raw frames local and gitignored). Carry cry-pwsitilr's intermittent `rig_rehearsal_reads_the_box_empty_after_x_and_del` red reads the box through this exception.

@history_item n=36 marker=2026-11-19-context-as-a-local-command
**2026-11-19-context-as-a-local-command** — widened the rig except to box-row cell attributes «after a turn end or send». This rests on the founder's «2 клавиши: x, DEL» answer, the x / DEL reading of the flaky rig rehearsal (cry-pwsitilr). Ratified 2026-11-22T17-29-41Z-wrap.

@history_item n=37 marker=2026-11-21-key-after-a-resize
**2026-11-21-key-after-a-resize** — added the KR resize reading to the rig except of decision/no-screen-content-parsing. cry-pwsitilr's hypothesis was carried from «Key after a resize» (the settle counts quiet from a byte received before the key). Any mend of that wait stays inside this except: closed words, never text.

@history_item n=38 marker=2026-11-20-a-quoted-modal-never-blocks-a-send
**2026-11-20-a-quoted-modal-never-blocks-a-send** — added «the compiled shapes over them» to decision/no-screen-content-parsing. That row later split decision/compiled-shapes-over-signatures (picked).

@history_item n=39 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** — built the SGR spans (bold NAME, amber DIALOG, dim stale; `unable` / `fail` never coloured) and the outer-PTY check `cross_list_rows_style_each_span_beside_its_word_on_a_terminal`, the guard of decision/sgr-beside-its-word. It also built the `--help` group labels. Part of the green gate set.

@history_item n=40 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** — retired exit 11 and `budget-paused` and removed the budget pause from the time-bound lists and from decision/state-carried-by-printed-word. No carry or test may revive those words.

@history_item n=41 marker=2026-10-16T14-58-10-wrap
**2026-10-16T14-58-10-wrap** — left the tier `Standard (1)` for the founder to re-decide, resting on terminal surfaces alone. 2026-11-01-t02-46-44-wrap kept it. Row: decision/a11y-tier-standard.

@history_item n=42 marker=2026-11-01-t02-46-44-wrap
**2026-11-01-t02-46-44-wrap** — the founder's answer kept the a11y tier `Standard (1)` and superseded Epoch 6's provisional records. The tier stands for the 0.2.0 close.

@history_item n=43 marker=2026-11-08T20-32-52-wrap
**2026-11-08T20-32-52-wrap** — the 0.2.0 census: no web or graphical frontend. §5–§7 and the web keys read N/A, and the console's keyboard reach was given to «Fleet a11y verification». This is the source of the picked absences and N/A lines for the 0.2.0 close.

@history_item n=44 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — origin of the bounded `claude agents --json` read (5 s kill, fail open), the «agents read» member of both time-bound lists and decision/claude-agents-read-fails-open. That read is the one cry-knh33qy4 (verify's bounded agents read false-reds under a stalled host) must not loosen without a measurement.
