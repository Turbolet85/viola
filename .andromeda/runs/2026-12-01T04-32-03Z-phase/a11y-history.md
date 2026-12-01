@history_item n=1 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** (amd-7g3eel46, 8. Cognitive Accessibility) — `~ contract/cli-exit-codes/2` now covers a `viola open` word after `--` other than `claude` alone (one fixed stderr line, no document, echoing none of the refused words), and `~ decision/json-one-document-no-hint` names `viola open` among the exit-2 exceptions. This is the closest precedent for refusing an unknown `--agent` word on `run`/`open`/`hook` "before anything starts". If the refusal is a clap usage error or an open-style exit-2 line, both rows already bind it: a fixed line, no document under `--json`, and no echo of the refused word. `open`'s closed argv to the spawned `viola run` is the same surface the chunk extends.

@history_item n=2 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** (amd-jz6fccbp, 8. Cognitive Accessibility) — `~ contract/cli-refusal/json` now names the `viola answer`, `viola send` and `viola open` exit-2 paths as the only `--json` exceptions (a fixed stderr line, no document). If the unknown-agent refusal adds another fixed exit-2 line, for example on `run` or `hook`, this closed list (and its twin `decision/json-one-document-no-hint`) must grow by name. A refusal that gives a document must keep the one-document, no-hint rule.

@history_item n=3 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (amd-6kt7moqw, `--json`'s one document and its exit-2 exception) — the origin of the exit-2 exception: measured, the exit-2 paths write a fixed line whatever `--json` says, and `NOT_ERROR_BODIES` (`tests/contract_error_bodies.rs`) names them. A new fixed exit-2 line for an unknown agent word must join `NOT_ERROR_BODIES` and the exception rows, or the one-document rule breaks.

@history_item n=4 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (amd-ahrrqlje, a peer's refusal screened to a code word) — set the code-word format (1 to 64 bytes of `[a-z0-9-]`, a lower-case letter first, `viola_core::is_code_word`) and made a word outside the closed refusal list visible by design, taking `unknown`'s exit 14. This binds any new closed refusal word P3 may mint for `--agent generic`/`agy` (`contract/code-word/format`, `decision/unlisted-code-words-stay-visible`, `contract/cli-exit-codes/14`). An older reader meeting such a word reads it as unknown, exit 14.

@history_item n=5 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (amd-ty5ro7y6 and amd-5uz5ioef, the census of error writers and the `--json` failure witness) — added `error_bodies_each_name_a_writer_and_a_witness_that_stand`, `product_error_writers_are_each_named` and `thiserror_messages_interpolate_nothing` (`tests/contract_error_bodies.rs`), plus `cli_error_documents_hold_no_path_or_upstream_text` (`tests/cli_error_bodies.rs`). Any new error type or refusal body for an unknown or unbuilt agent kind (for example in `viola-agent`/`viola-core`) must be named in the census with a standing witness. Its `thiserror` message must interpolate nothing, so it does not echo the refused word.

@history_item n=6 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (amd-xzhtjnkz, `unknown`'s detail a code word or nothing) — `unknown` (exit 14) is the one refusal with no hint, its detail a code word or nothing. This is the standing exception in `decision/refusal-ends-with-hint`. Any other new refusal the chunk adds must end with its own `hint:`.

@history_item n=7 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (amd-nx4hgeqm, the exit-cause table and one hint per code) — `no_two_codes_share_a_hint`, `no_hint_names_release` and the exit-cause table `tests/cross_exit_causes.rs` hold every code to its own hint and to a table row in human and `--json` modes. A new refusal code for the agent flag needs a distinct hint and a row there, or a named place in the table's header comment.

@history_item n=8 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (amd-muk7fxfb, `viola revive --json` documents every refusal of its start) — every refusal of the start that `run` shares with revive, and later adopt, gives one exit-1 `{"v":1,"error":"<code>","detail":null}` document. If the agent kind enters the shared start (`src/run/`) with a refusal of its own, revive's and adopt's `--json` start rows (`contract/start-json-refusal/document`) gain it. The chunk's "readers unchanged for claude" includes revive replaying an older snapshot as `claude`.

@history_item n=9 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (amd-ruw2kqsf, exit 21's `--json` document names its cause) — made exit 21's `detail` a closed cause word (`strict-modes-failed`, `instance-dead`, `unwrapped-name`, `endpoint-lost`, `server-verify-failed`), later grown to `socket-dir-refused` and `call-deadline`. These are the `contract/instance-unreachable-detail/*` rows picked for this chunk. A hook or open call with `--agent` must keep these causes and their order unchanged for a `claude` instance.

@history_item n=10 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (amd-hv7cbqdf, a refused socket directory at the start) — the precedent for adding a closed word to the start: `socket-dir-refused` became revive's eleventh exit-1 code, and `viola run`'s socket-directory refusal joined the fixed-message `unable: <text>` / `hint:` form. It was checked before any snapshot, bind or child, naming only the parsed name. This is the shape the picked rows `contract/start-refusal/socket-dir` and `contract/revive-json-refusal/socket-dir-refused` hold. The founder ruled the new word himself, so a new agent refusal word is likewise a founder-level widening.

@history_item n=11 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (amd-likmmngr and amd-wjuy56h4, hook and frame verbs on a refused socket directory) — `viola hook` event and dialog calls fail open on a refused socket directory (exit 0, empty streams, one `hook-decision` WARN record with `detail` `socket-dir-refused`), and `socket-dir-refused` is exit 21's sixth cause. `hook` gains `--agent` here: the hook's fail-open contract (`contract/hook-call/socket-dir-refused`) must hold for every agent word. An unknown agent word on `hook` must not turn a fail-open path into a visible refusal unless P3 names the change.

@history_item n=12 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** (amd-qerkfruc, the plugin against an impostor wrapper writes no human-facing byte) — established that a `viola hook` event or dialog call meeting a server that is not the recorded wrapper sends no frame and fails open (exit 0, empty stdout and stderr, under 1.0 s), held by `tests/hook_fail_open.rs`. This is the picked row `contract/hook-call/server-verify-failed`. Behaviour must stay unchanged when `hook` is called with no `--agent` or with `--agent claude`.

@history_item n=13 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (amd-nx5xxktu, amd-4mtb63sy and amd-rkig7nsy, strict-modes refusals) — put the strict-modes check first in `run`, revive's start and `verify` (exit 1, home-state pair, before any log or child). A refused hook call returns exit 0 at once with no `config.json` or stdin read, no frame and no line. The scope wants an unknown agent word refused "before any home read, log, pin, spawn or frame". That ordering sits against these strict-modes-first rows (`contract/start-refusal/home-strict-modes`, `contract/hook-call/strict-modes-failed`, `decision/strict-modes-refusal-before-any-write`): P3 must state which refusal comes first.

@history_item n=14 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (amd-5iloyke2, amd-t56hv7r7 and amd-brkf4xj5, adopt joins the start's refusal rows) — when `viola adopt` began running `run`'s shared start, every start-refusal row grew by name: `contract/start-refusal/home-strict-modes`, `contract/start-refusal/socket-dir`, `decision/strict-modes-refusal-before-any-write`, `decision/socket-dir-refusal-before-any-frame`, `contract/start-json-refusal/document` and `decision/claude-agents-read-fails-open`. This is the precedent for a change to the shared start: each row naming the starts must be checked when the kind enters `src/run/`.

@history_item n=15 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (amd-tfsofqpx and amd-nq5jwfk7, passthrough entry and the unable line) — `contract/tui-passthrough/entry` names `viola run`, a passed `viola revive` and a passed `viola adopt` as the ways into the passthrough. `contract/cli-refusal/unable-line` lists which refusals use the one-line `unable: <text>` form. A new agent-word refusal on `run`/`open` must be placed in one of the two refusal forms by name.

@history_item n=16 marker=2026-11-24-adopt-s-resume-folder
**2026-11-24-adopt-s-resume-folder** (amd-fyginvql and amd-gnbjzc2t) — `contract/cli-refusal/unable-line` counts adopt's own refusals as three, and `decision/wheel-ignores-terminal-events` gained a second named exception: after the child ends, a not-resumed adopt's refusal reaches the terminal. Both are picked rows. Any terminal byte the agent selection adds around the child must be a named exception like these.

@history_item n=17 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** (amd-o2edema5 and amd-okhtl4vb) — `contract/tui-passthrough/human-keystrokes`, `contract/tui-passthrough/viola-terminal-bytes` and `decision/human-keystrokes-never-blocked` now hold "once the wrapped child holds the terminal", with the start's automatic verify window as the one exception. The unknown-agent refusal falls before the child too. It must write only a refusal (no viola bytes once a child exists) and must not widen the pre-child window unnamed.

@history_item n=18 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (amd-refwghjv, amd-mnayni5d and amd-dnp5wv3m, zero-viola-bytes exceptions) — `contract/tui-passthrough/own-bytes`, `decision/zero-viola-bytes-on-the-terminal`, `decision/wheel-ignores-terminal-events` and `decision/portable-pty-outer-pty-driver` each gained the named exception for a keyed start's automatic-verify lines before the child. All are picked rows. A `claude`-default start must leave the outer-PTY stream byte-identical to an unwrapped run, so the chunk's "no expectation edited" holds these exceptions as they stand.

@history_item n=19 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** (amd-l6dqgcim and amd-ffaj6zcz) — the human-keystroke bound is now the paste's in-flight chunk and closing marker, written by one queued writer thread (`contract/tui-passthrough/human-keystrokes`, `decision/human-keystrokes-never-blocked`). Moving send or paste behind the adapter contract must keep this bound word for word for `claude`.

@history_item n=20 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** (amd-5s4as3gs, amd-ye2mir4l and amd-sobg3z7r) — `decision/run-diagnostics-off-terminal` gained the start's trust step: one `trust-record` diagnostics line, never a refusal, exit or hint. `decision/wrapped-tui-reads-as-unwrapped` gained the trust-record exception, and the time-bound list gained the Claude config lock wait. These are `claude`-specific start behaviours. The kind entering the start must leave them unchanged for `claude`, and P3 must say whether a non-`claude` kind (refused here) ever reaches them.

@history_item n=21 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** (amd-mj3eoy5f) — put a passed `viola revive` into the TUI passthrough boundary and the zero-SGR list (`decision/no-sgr-in-plain-modes`, `decision/no-sgr-without-tty`, `decision/no-sgr-off-terminal`), and made revive's refusals fixed-message pairs. Revive replays an older snapshot, so a snapshot or log without a kind (replayed as `claude`) must reach this boundary unchanged.

@history_item n=22 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** (amd-v4eranj7) — gave `revive` `--json` on both arms, with each exit-1 refusal one hint-free document and `--list --json` printing `{"v":1,"ok":{"sessions":[…]}}`. Revive is one of the readers the chunk must keep output-identical for a `claude` instance, so a kind field may not appear in these documents unless P3 names it.

@history_item n=23 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** (amd-mgxi75yc) — built the `--help` group labels (`contract/cli-help/group-labels`), pinned by `help_is_the_grouped_verb_table` and `help_lists_only_served_verbs`, and the no-SGR rule under `--json` or a passthrough role. Adding `--agent` to `run`/`open`/`hook` changes clap's help for those verbs. Whatever help text is pinned by literal must be updated on purpose, and the grouped verb table must stay unchanged.

@history_item n=24 marker=2026-10-17-optional-plugin-install
**2026-10-17-optional-plugin-install** (amd-jgedbgkf) — made `viola plugin` alone a clap usage error at exit 2 (picked row `contract/cli-usage-error/exit-2`). An unknown `--agent` value rejected by clap's `value_enum` would be the same exit-2 usage class. P3 must decide whether the refusal is a clap usage error or a typed refusal with its own code.

@history_item n=25 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** (amd-4e3yglqx) — retired exit 11 (`budget-paused`) never to be reused, so an older wrapper's word reads `unknown`, exit 14. This is a constraint if P3 mints a new typed exit for an unbuilt agent kind: exit 11 is closed, and a word an older reader does not know shows as exit 14.

@history_item n=26 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (amd-xfp5zvcf, amd-dhjwvlu4 and amd-7iu65p4v) — moved CLI output discipline to `std::process::Command` with literal pins in root and unit tests, holding each refusal's `unable` / `hint:` layout, typed exit code and hint-free `--json`. These rows bind here: `decision/fixed-cli-strings-pinned`, `decision/refusal-layout-literal-pins`, `decision/cli-a11y-by-literal-tests`. Any new refusal line or hint the agent flag adds is pinned this way, with no trycmd case.

@history_item n=27 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (amd-wojncy7h) — the TUI boundary driver is portable-pty `=0.9.0`, which a11y inherits as-is and never re-pins (`decision/tui-boundary-driver-pin`, `decision/portable-pty-outer-pty-driver`). Outer-PTY cases the chunk touches use the workspace pin unchanged.

@history_item n=28 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (amd-t4neqrve and amd-ob6ilhui) — the TUI boundary runs on openpty alone. The zero-viola-bytes case compares the outer-PTY stream byte for byte with an unwrapped fake-agent run, and each boundary clause is its own nextest case in the `coverage` suite on the one `ubuntu-latest` leg. Those cases are the "existing `claude` tests" that must stay green with no expectation edited, and `fake-agent` is the harness a kind-aware start must keep driving.

@history_item n=29 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (amd-zxeranwa) — dropped `batch-script-child` from revive's closed exit-1 codes on the overseer's technical answer, recorded as a narrowing of a «no closed word changes» boundary. This is the precedent that any change to a closed refusal-word list, grown or narrowed, is named and ruled. It bears on P3's choice to refuse `generic`/`agy` with a closed word or to grow the flag's set entry by entry.

@history_item n=30 marker=2026-10-16-remove-the-browser-leg
**2026-10-16-remove-the-browser-leg** (amd-rzjqqb4j) — a11y cases are ordinary nextest cases in the `coverage` suite, with no a11y suite value, driver, artifact or gate of their own. This binds the picked rows `decision/a11y-runs-in-existing-test-suites`, `decision/no-separate-a11y-driver`, `decision/no-own-a11y-artifact` and `decision/a11y-failures-are-nextest-failures`. Any a11y case the chunk adds lands this way.

@history_item n=31 marker=2026-09-24-quality-gates
**2026-09-24-quality-gates** (amd-5wp3loiu) — in CI, the CLI output-discipline tests report inside the `test` job's single instrumented `coverage` suite under `gate --require coverage,doctest`, with failures only in `suites[].failures[]`. This is the origin of `decision/a11y-cases-inside-coverage-suite` and `contract/structured-violation-json/suites-failures`.

@history_item n=32 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** (amd-yuipwrxy) — `list` and `revive` each make one bounded `claude agents --json` read (5 s kill) that fails open, a bound on viola's own child. This is the origin of `decision/claude-agents-read-fails-open`, a `claude`-specific read. The kind-aware board and revive must keep it unchanged for `claude`, and P3 must say whether it is skipped for a non-`claude` kind.

@history_item n=33 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (amd-6tq6husi) — `decision/claude-agents-read-fails-open` now also says that in the console a failed read hands an empty list, so STATUS reads unknown. `decision/strict-modes-refusal-before-any-write` gained the console's mid-run exception. The console board is one of the readers that must stay unchanged for a `claude` instance; the board per kind is «Mixed-fleet board and console»'s.

@history_item n=34 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (amd-6lueixiq and amd-dqq4etdo) — `decision/strict-modes-refusal-before-any-write` gained `console` among the exit-1 starts. `contract/log-identity/process` gained `process:"console"`, the precedent for a new field or value in the diagnostics and log identity. The kind added to the events log must be checked against this log-identity row, and the strict-modes row must stay unchanged.

@history_item n=35 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (amd-hskjgrmk and amd-aw7jxlya) — added `contract/viola-up-output/instance-line` as a human output surface and made `viola up` exit 21 on the board's strict-modes refusal. `up` reads the snapshot and is a reader the chunk must keep output-identical for `claude`. Revive and up per adapter are «Revive and up per adapter»'s.

@history_item n=36 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (amd-562ap5xd and amd-2slcezqa, the time-bound lists) — `decision/time-bounds-never-on-human` became «Eight time bounds». By the operator's F1 answer, any later bound gets a row of its own where it is new on a new bearer. If agent selection adds any wait, it lands as its own row, never as an edit to the eight-bound list.

@history_item n=37 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (amd-k2c3cma2 and amd-y3t2lind, the «Eight» lead ratified) — the operator's «Принять обе» ratified the «Eight time bounds» leads of `decision/time-bounds-never-on-human` and `decision/time-bounds-fall-on-the-driver`. The row stands as his word, and its list is closed.

@history_item n=38 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** (amd-iftqahhw) — the dialog hold is configurable (60–3600 s), bounds the driver only, and any human key hands a held dialog back at once (`decision/dialog-hold-bounds-the-driver`). The `viola hook` dialog path gains `--agent`, and with no agent named this hold and its handback must behave as before.

@history_item n=39 marker=2026-10-07-send-waits-out-the-paste-hint
**2026-10-07-send-waits-out-the-paste-hint** (amd-kfy5w7r3) — added the outer-PTY case `send_under_the_paste_hint_a_human_key_during_the_gate_wait_wins`, the guard of the picked row `decision/human-key-takes-the-wheel`. It is an existing `claude` test the chunk must keep green unedited through any adapter-routed start.

@history_item n=40 marker=2026-10-11-the-board-viola-list
**2026-10-11-the-board-viola-list** (amd-hwhn4er6) — the board's caption order NAME · LIVE · STATUS · WHEEL · DIALOG · CLI is pinned by the `CAPTION` literal and `list`'s fixed strings by literal. If P3 reads that the board shows the kind, the caption and its literal pins change on purpose. Otherwise `list` must stay byte-identical for `claude`, which the chunk requires.

@history_item n=41 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** (amd-d7o3hjai) — `decision/terminal-structural-equivalents` (picked) now lists the caption line, the unwrapped separator, the `-- LINKS --` separator, the plain-space NAME indent and the `--help` group labels. Any kind marker on the board would be a structural carrier this row must name.

@history_item n=42 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** (amd-x2vhdms7) — `decision/strict-modes-refusal-before-any-write` and `contract/cli-exit-codes/21` grew by name when a new verb (`focus`) took the strict-modes refusal. This is the lineage of the picked row: the verb lists in these rows are closed and grow only by name.
