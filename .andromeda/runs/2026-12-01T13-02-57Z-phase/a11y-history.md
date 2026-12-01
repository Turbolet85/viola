@history_item n=1 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — (+ contract/viola-switch-output/result-line; ~ contract/frame-verb-refusal/strict-modes-failed, ~ contract/frame-verb-refusal/server-verify-failed; ~ contract/cli-exit-codes/10; ~ decision/send-refused-while-human-typing; + decision/respawn-reap-bound) added `viola switch`'s one plain-ASCII, no-SGR result line `<name>  switched  <model> <effort>` and put switch among the exit-21 and exit-10 refusals. The switch line prints the recorded model word, so widening the model grammar with `/` and `:` changes what this pinned line can carry. Its literal pin and its no-SGR/ASCII promise must still hold for a word like `org/model:tag`, and the validator's refusal must keep switch's refusal forms.

@history_item n=2 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** — ratified the switch chunk's delegate-word rows (contract/cli-exit-codes/10, the frame-verb refusal lists, decision/respawn-reap-bound) on the operator's own word. The switch rows this chunk extends now stand ratified, and a change to the model-word grammar they print can't lean on a provisional reading.

@history_item n=3 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — (~ contract/cli-exit-codes/2, ~ decision/json-one-document-no-hint, ~ contract/cli-refusal/json) made a `viola open` word after `--` other than `claude` alone (or a parent equal to the name) an exit-2 refusal. That refusal is one fixed stderr line that echoes none of the refused words and gives no `--json` document. The chunk touches `open`'s argv and program resolution (v3-05 clause 4) and keeps `--agent claude` alone, so this exit-2 path and its no-echo rule bound any new launch-flag or model word placed on `open`'s terminal argv.

@history_item n=4 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — made `viola revive --json` print one exit-1 document for every refusal of the start it shares with `run`. In that rule a `claude` not found at a start reads as the `internal-error` document with no human pair (contract/viola-revive-json/start-refusal, contract/revive-json-refusal/internal-error). It also fixed `unknown`'s detail as a code word or nothing. The chunk keeps the user's own program resolution on `run`/`open`/`up` and changes the env strip that could affect resolution: a program-not-found must keep reading as `internal-error`, and no new start refusal (e.g. a bad model word) may print a document outside the closed code set.

@history_item n=5 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — set the `--json` failure document rule: one document, literal exit, empty stderr, no ESC and no path or upstream text (decision/json-failure-documents-are-clean, contract/cli-json-failure/document). It added the census guards `thiserror_messages_interpolate_nothing` and `error_bodies_each_name_a_writer_and_a_witness_that_stand`, `is_code_word` screening (contract/code-word/format) and the exit-2 exception. Any new model-word or launch-profile validation error the chunk adds must interpolate no value (no refused model word echoed) and must be named in the writer census.

@history_item n=6 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — (~ decision/wrapped-tui-reads-as-unwrapped except; ~ decision/run-diagnostics-off-terminal) made the start write the CLI's trust record before the spawn, so a wrapped `claude` opens on its session box. It also made the trust step report one `trust-record` diagnostics line, never a refusal, exit code or hint. This is the precedent for a start step that changes the child's environment or launch without touching the terminal. The chunk's declared defaults, flags and two-tier strip go into the same start, and any diagnostics they emit belong in `diagnostics/`, not on the terminal.

@history_item n=7 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — (~ contract/tui-passthrough/viola-terminal-bytes, ~ contract/tui-passthrough/human-keystrokes; decision/human-keystrokes-never-blocked except) made zero viola bytes hold only once the child holds the terminal. The one exception is a keyed start's automatic verify lines L1–L5 and verify's own output. A start reshaped behind the adapter declaration must add no other pre-child byte.

@history_item n=8 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** — (~ contract/tui-passthrough/own-bytes; ~ decision/zero-viola-bytes-on-the-terminal except; ~ decision/wheel-ignores-terminal-events except; ~ decision/portable-pty-outer-pty-driver except) wrote the automatic-verify exception into each terminal-bytes row. It also ratified the 2026-11-20 rows. These are the exact rows this chunk's start changes must keep true, witnessed by the outer-PTY byte-for-byte comparison with an unwrapped run.

@history_item n=9 marker=2026-11-24-adopt-s-resume-folder
**2026-11-24-adopt-s-resume-folder** — (~ decision/wheel-ignores-terminal-events except; ~ contract/cli-refusal/unable-line) added the second zero-bytes exception: a not-resumed `viola adopt`'s refusal pair or document after the child ends. It also counted adopt's three own `unable:` refusals. Adopt runs the start this chunk changes, so its post-child exception and fixed-message forms stand beside the start's new behaviour.

@history_item n=10 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — (~ contract/tui-passthrough/entry; ~ contract/start-json-refusal/document; ~ contract/json-fault/internal-error; ~ contract/cli-refusal/unable-line; start refusals) made adopt's start run `run`'s shared start, entering the passthrough. This made every start refusal and the silent internal-error catch site cover adopt. The scope's start in `src/run/` is shared by `run`, `revive` and `adopt`, so a refusal or default injection the chunk adds reaches all three and the rows naming them.

@history_item n=11 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** — put the strict-modes check first in `run`, revive's start and `verify` (`checked_exe`, `refuse_tree` over the home, `bin/`, the pinned copy): exit 1, the home/instance pair with `hint:` last, no child. This is where the start resolves and checks the program it spawns today. It bears on premise (c), how the child program is resolved on `run`/`open`/`up`, and on what an env strip could break before those refusals.

@history_item n=12 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — dropped `batch-script-child` (the `.cmd`/`.bat` program refusal) from revive's start codes, leaving `pinned-hash-mismatch` · `squatted-name` · `socket-dir-refused` · `internal-error`. It also moved every a11y cli/tui case to the one `ubuntu-latest` leg's `coverage` suite and put the tui boundary on openpty alone. The chunk's start refusals and their witnesses live on that closed set and that single leg; no per-OS program-resolution arm remains.

@history_item n=13 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** — added `socket-dir-refused` as a start refusal of `run`/revive (exit 1, fixed `unable:`/`hint:` pair, revive's eleventh `--json` code). This set the precedent: a new start refusal gets a closed founder-ratified word, a fixed-message pair, a literal pin and a `--json` document. Any refusal the launch profile or model grammar adds at the start needs the same.

@history_item n=14 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** — gave `revive` `--json` on both arms: each exit-1 refusal is one `{"v":1,"error":"<code>","detail":null}` document with empty stderr, and the human `unable:`/`hint:` pair stays byte-identical (contract/revive-json-refusal/document, contract/revive-human-refusal/pair). Revive's start is the chunk's start, so these forms bind it.

@history_item n=15 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** — made a passed `viola revive` enter the TUI passthrough boundary, writing no line of its own while the child holds the terminal, and gave its refusals the fixed-message form. It is the origin of the revive clauses in contract/tui-passthrough/own-bytes and decision/tui-terminal-belongs-to-child that the shared start must keep.

@history_item n=16 marker=2026-11-28-fleet-a11y-verification
**2026-11-28-fleet-a11y-verification** — (~ decision/tui-terminal-belongs-to-child guard) named `tui_revive_start_adds_no_viola_bytes` as the guard of the row that the tui terminal belongs to the child. A start reshaped by the adapter declaration must keep that guard green.

@history_item n=17 marker=2026-10-11-the-board-viola-list
**2026-10-11-the-board-viola-list** — pinned `list`'s strings by literal and held its row escape by units: ESC, C1, DEL, `\n` and `\t` become `\xHH`, with no ESC or non-ASCII byte on either stream. This is the escape behind decision/control-character-escaping and decision/control-bytes-escaped. A widened model word (`/`, `:`) that reaches `list`, `list --json` or the board must still pass the escape and fixed-width-row rules. `/` and `:` are printable and need no escape, but grammar-bounded length matters for row width.

@history_item n=18 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — put every unwrapped NAME through `escape_row` on one line, held in three modes (piped, `NO_COLOR`/`TERM=dumb`, outer PTY). It also established that the `claude agents --json` read fails open. This is the precedent for printing externally sourced words on the board, relevant where the model word is shown.

@history_item n=19 marker=2026-10-26-explicit-session-links
**2026-10-26-explicit-session-links** — made the names in hints and link result lines the verb's own parsed `ViolaName` arguments, never read back from a reply or log (decision/printed-names-are-parsed-arguments). It also printed a non-RFC 3339 `since` through `escape_message`. This is the precedent for printing a recorded value read back from a log or snapshot. The chunk's premise (e) covers an older recorded model word or config value under the grown grammar; that value must be printed escaped or validated.

@history_item n=20 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** — built the colour layer and its reads (`NO_COLOR`, `TERM`, `COLORTERM`, stdout terminal state), none under `--json` or a passthrough role, and the `--help` group labels (contract/cli-help/group-labels, decision/no-sgr-in-plain-modes). The chunk adds no verb; `--help`'s served-verb table must not move. The env strip must not change how viola itself reads `NO_COLOR`/`TERM`, since the strip applies to the child's environment only.

@history_item n=21 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** — re-worded the cli checks to `std::process::Command` with literal pins (decision/fixed-cli-strings-pinned, decision/refusal-layout-literal-pins, decision/cli-a11y-by-literal-tests). It also moved the outer-PTY driver to portable-pty `=0.9.0` (decision/portable-pty-outer-pty-driver). Any new fixed string the chunk adds (a model-word refusal, a launch line) is pinned this way, not by trycmd.

@history_item n=22 marker=2026-10-16-remove-the-browser-leg
**2026-10-16-remove-the-browser-leg** — made the cli/tui a11y cases ordinary nextest cases in the `test` job's `coverage` suite under `gate --require coverage,doctest`. A11y gets no suite value, separate driver or artifact of its own (decision/a11y-runs-in-existing-test-suites, decision/no-separate-a11y-driver, decision/no-own-a11y-artifact). The chunk's a11y witnesses land inside existing suites.

@history_item n=23 marker=2026-09-24-quality-gates
**2026-09-24-quality-gates** — made CI cli output-discipline evidence report inside the `coverage` suite gated by `gate --require coverage,doctest`, with failures only in `suites[].failures[]`. This is the origin of decision/a11y-cases-inside-coverage-suite and contract/structured-violation-json/suites-failures.

@history_item n=24 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** — removed the statusline start variant that wrote a settings override and passed `--settings` on the child's argv (− decision/statusline-output-passed-byte-for-byte). It is the last precedent of the start altering the `claude` child's argv. The scope's boundary, no argv change on the default path beyond v3-06's grammar, rests on that argv as it now stands.

@history_item n=25 marker=2026-11-12T03-23-49-rows
**2026-11-12T03-23-49-rows** — turned the master into rows (decision · contract · absence), each verified against the code. Every picked row's handle and the `+`/`~`/`−` operation form this chunk's expected amendments must use date from here.
