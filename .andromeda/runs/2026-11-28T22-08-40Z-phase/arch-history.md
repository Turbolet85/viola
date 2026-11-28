@history_item n=1 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — (amd-kdkaijbj, amd-ze7vsapq, amd-4y7gezj4, amd-5usqs2od, amd-kl2tgcsv) registered `name/command/console`, added `console` as the fifth codes-only role file (`decision/codes-only-process-logs`), named the console's two refusals under `contract/cli-exit-codes/1` (fixed unable/hint pair, exit 1), and wrote the console's exception into `decision/new-capabilities-as-verbs`, `decision/cli-human-text-json-exit-codes` and `decision/cli-output-conventions`: the console takes no `--json` and draws its own screen. This chunk measures that screen (keys, modes, labels), so these rows fix the surface it verifies and say that a refusal goes out only as the fixed pair, never as a document. The exceptions were applied on the delegate's word (PROVISIONAL), so any new rule row about the console is the operator's fork.

@history_item n=2 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** — (amd-keakozf5, amd-vgkr6bys) added the console to `decision/agents-join-read-ungated` (its agents read runs on its own thread and is not gated) and gave `decision/strict-modes-check-before-log` and `decision/refused-check-writes-no-line` their one named exception: a home that fails the check while the console runs ends it with exit 1, the home pair and one `process-exit` line of `strict-modes-failed`. That mid-run end is one of the console's exits, so the no-trap mode map (SC 2.1.2) must include it, and the state shown for an agents read that failed (status `unknown`) must be carried by a word.

@history_item n=3 marker=2026-11-28-console-actions
**2026-11-28-console-actions** — (amd-2w4u72be) added `decision/unicode-width-column-widths`: unicode-width is a direct, exactly pinned dependency of the root bin, used for the column widths of the console's editing line (PROVISIONAL, delegate word). A measurement of the 80-column cut, the selected-row mark surviving a cut (SC 2.4.7) or the editing-line mode should treat widths as this crate computes them. Adding any other crate to do this would be a stack change, not a test.

@history_item n=4 marker=2026-11-08T20-32-52-wrap
**2026-11-08T20-32-52-wrap** — (amd-yhjsmkbm) the 0.2.0 census replaced the deferred web frontend with the keyboard-driven terminal fleet console tiled on Hyprland, owed by «Console scaffold», «Fleet console view» and «Console actions» (`decision/terminal-fleet-console`; the absences of a graphical frontend, a graphical surface and a mobile view). It is where the console's keyboard-only, no-graphics premise comes from. Every a11y criterion here is read against a terminal surface, never a page.

@history_item n=5 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** — (amd-vpwmntai) registered NO_COLOR / TERM / COLORTERM as colour reads that are read and never set (`decision/colour-env-decides-only-sgr`, the `contract/human-output-colour-env/*` rows). They decide only whether SGR bytes are written and how deep; COLUMNS, CLICOLOR, CLICOLOR_FORCE and CI are not read. Precedent: any further environment read, or a colour fact that reaches a control, needs its own ratification. This bears on SC 1.4.1: the console draws no colour, so a state must never rest on SGR, and no test may make colour a carrier.

@history_item n=6 marker=2026-09-28-cli-output-tokens
**2026-09-28-cli-output-tokens** — (amd-o5dyo3vl) built clap without its `color` feature (`decision/clap-without-color-feature`, `decision/clap-cli-parser`), so viola's own colour layer is the only reader of the colour variables, and made `src/human.rs` the single human writer. A help, usage or version query this chunk takes as a read-only state query prints plain text, so a test can assert that the console's help and the CLI's help carry no SGR.

@history_item n=7 marker=2026-10-13-epoch-4-cleanup
**2026-10-13-epoch-4-cleanup** — (amd-d75ftk44) split `src/human.rs` into the `human` module root and its phases under `src/human/` (`hints.rs`, `board.rs`, `verbs.rs`, `mirror.rs`, …). The root bin's only human writer stays that module (`decision/single-human-writer`). For SC 3.2.4 the labels to compare (hint lines, board words, verb result lines) live there and in `src/human/console.rs`. A relabel to make them consistent would be a product change, so it is a fork.

@history_item n=8 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** — (amd-4mwu76co, amd-yb6wl2vw, amd-wwrofgpf, amd-nsjdh77t) reworded `decision/human-always-wins-wheel`: a key is never delayed past the current paste's in-flight chunk and its closing marker. It also bounded the paste at a compiled 5 s inside `decision/send-time-bound`, added `paste-cut` to the send refusal order (`contract/send-refusal/order`) and added the hint line `contract/human-hint-lines/paste-cut`. Two things bear on this chunk. The send action's longest block, which the «no spinner» clause times, is built from this bound. And the paste-cut hint is one of the labels SC 3.2.4 compares.

@history_item n=9 marker=2026-10-18-compact-post-condition-ledger-row
**2026-10-18-compact-post-condition-ledger-row** — (amd-k7gppjwl) gave `/compact` its own 40 s confirmation window (`COMPACT_CONFIRM_WINDOW`, beside the 10 s fallback), so a compact send blocks up to 48.5 s plus the paste. With the 5 s paste bound that is the 53.5 s the directive names for «no spinner». What the console draws while a send runs must be measured against that bound, under the fake agent.

@history_item n=10 marker=2026-10-07-send-waits-out-the-paste-hint
**2026-10-07-send-waits-out-the-paste-hint** — (amd-b526vyeu) raised `GATE_MAX_WAIT` to 8.5 s and made the gate wait for the input box. The send reads the wheel and the running turn again after the gate (`contract/send-refusal/order`, `decision/send-never-queued`, `decision/send-time-bound`). Trap: any case that reads a verified, literal-less screen through a clock that never advances waits forever. Fake-agent console tests that drive a send must account for it.

@history_item n=11 marker=2026-11-20-a-quoted-modal-never-blocks-a-send
**2026-11-20-a-quoted-modal-never-blocks-a-send** — (amd-qvt3cztz) set the wording and cause of `contract/human-hint-lines/input-not-ready` ("<name> was not ready for input; send again, …", for a standing modal). Ratified at 2026-11-22T17-29-41Z-wrap. It is one of the fixed labels the console's send result can show, so it is an input to the SC 3.2.4 label comparison.

@history_item n=12 marker=2026-10-09-epoch-3-cleanup
**2026-10-09-epoch-3-cleanup** — (amd-fwnkjhck) added `empty-text` as a `not-delivered` detail (`contract/send-refusals/empty-text`, `contract/not-delivered-details/empty-text`), refused before any frame and placed second in the refusal order. An empty send from the console's editing line takes this refusal, so the "refusal shown" mode and its words include it.

@history_item n=13 marker=2026-09-25-pty-wrapper-on-windows
**2026-09-25-pty-wrapper-on-windows** — (amd-clwmgl5z) recorded that while the child runs, `viola run` writes nothing except the child's own output (`decision/run-terminal-child-only`), and set the explicit child cwd and viola's own program resolution (`decision/child-cwd-explicit`, `decision/child-program-resolution`). This is the base row for «fleet starts keep the TUI boundary»: what `open`, `up` and `revive` write to the operator's terminal versus the spawned terminal.

@history_item n=14 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — (amd-mihql7xg, amd-td2rk4hf, amd-n2c3zjmc, amd-wvo6m226, amd-27fjcw4e, amd-ek3pttsh) built `viola open`:
- `contract/viola-open-exit-codes/0`: one human line `<name>  live  <placement>`, or one `--json` document.
- `contract/viola-open-exit-codes/1` and `/2`.
- `terminal-not-found` and `not-live` as exit-1 words.
- the hidden `run --origin` and `run --place`.
- the `window` event and snapshot field.
- `open` added to `decision/no-start-over-live-instance`.

It also ratified that `viola up` opens each terminal in the recorded cwd (`contract/instance-snapshot/cwd`). These rows define what `open` writes to the operator's terminal, against which the TUI-boundary clause is read.

@history_item n=15 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — (amd-klbjvbrt, amd-dbf2m7we, amd-5j2lz4ky, amd-cf4bubag, amd-spn7ppfc, amd-lxnfy53i, amd-cwbqplt5) built `viola up`:
- `decision/up-selection-rule`: only instances gone before the boot; an unnamed one ended on purpose stays down.
- `decision/up-parents-first`.
- `decision/up-writes-no-state`: names and closed words only, never a window address, pid or workspace; `--dry-run` spawns nothing.
- `contract/viola-up-exit-codes/0`, `/1` and `/21`.
- the hidden `revive --origin`.
- lineage read only to order re-opens (`decision/lineage-label-only`).
- the fake foot's `foot-spawns.ndjson`.

All of these were ratified at 2026-11-27T19-07-11Z-wrap. They are the rules `scripts/r4-up.sh`'s rehearsal reads. R4b-2 rests on two of them: `up` leaves a purposely ended instance down, and the board omits gone instances. That is why `gone` must be read from `instances/` and which names count against green must be stated.

@history_item n=16 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** — (amd-jbmryn35, amd-iflnvu5p, amd-o7ws6ic3, amd-fpqwgfkd, amd-zy4d3gnc, amd-zjl4enuz) added the `lineage` event and the snapshot field, recovered by replay. It added the list item's `parent?` and `role?` (`parent` kept only when it names another instance) and the top-level `links?`. It made lineage a label only (`decision/lineage-label-only`, guarded by a census test) and added `run --parent`/`--role`. R4b-1 needs «at least one live parent edge», so it reads exactly these list fields. Because of the label-only rule, an edge never changes wheel, link or send behaviour.

@history_item n=17 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** — (amd-cuhxvhre, amd-6lmcqivl, amd-ik5pljrk) built `viola revive`. It resumes in place, appending to `events.ndjson` (`decision/revive-in-place`, `decision/revive-resumes-in-place`). Its first record is `wheel` driver/start, a ruling of the founder. It added the snapshot's `cwd` as the revived child's spawn directory and the replay's `session_chain`, one link per `session-start`. R4b-1 reads two `session-start` lines per live instance, the same id, the newer one after the boot: that is this append-in-place resume. Any test of `revive` from the console runs this start.

@history_item n=18 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — (amd-tygcu36s, amd-mzho2hbo, amd-234ket6n, amd-quxrv25i, amd-nqm5c33r, amd-3xzg2cdg, amd-ueiwgekm) added the launch pair. A revive keeps the recorded model and effort (`decision/revive-in-place`, `decision/revive-resumes-in-place`), and the `launch` event is appended after `lineage` (`contract/wrapper-event-appends/launch`). It added `revive --model/--effort` (`contract/cli-verbs/revive`) and the list item's `model?`/`effort?`. A rehearsal that counts lines in an events log must expect `lineage` then `launch` at every start.

@history_item n=19 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — (amd-bitbnstr, amd-fgwitppd) built the board's single `claude agents --json` read and join (`contract/board/*`, `contract/list-item/wrapped`, `decision/agents-listing-never-errors`). The revive preflight also gained `session-live` (`decision/revive-refuses-live-session`; `--fork` skips it, and a failed read passes). That is a console revive refusal whose words must be checked, and a state the board shows, idle/busy/unknown, which SC 1.4.1 requires to be a word.

@history_item n=20 marker=2026-10-11-the-board-viola-list
**2026-10-11-the-board-viola-list** — (amd-vfif6xvi) made `list` a caller-side board (`decision/list-is-caller-side-read`, `decision/list-reads-state-directly`). Gone instances are omitted (`contract/list-payload/liveness`, `contract/list-item/liveness`). One failed check refuses the whole board with exit 21 (`decision/board-refused-whole`, made the founder's at 2026-10-13T06-38-35-wrap). This is the source of the R4b-2 trap: the board never lists a gone instance, so `gone` can only be read from `instances/`. The console's view reads this same board.

@history_item n=21 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** — (amd-eo6dv3qb, amd-wvjbyiil, amd-a6napnco, amd-vfqmf6zm, amd-dfrxylka) did five things:
- put `viola list`'s home on one read rule (`decision/list-home-read-rule`: a 0750 home refuses the board).
- added `socket-dir-refused` as a refusal of the start (exit 1, `contract/run-start-refusals/socket-dir-refused`, eleventh revive code at the time).
- added the frame verbs' exit-21 cause (`contract/cli-exit-21/socket-dir-refused`).
- registered the test-owned socket roots.
- registered the stale socket file a force-killed wrapper leaves (`decision/stale-socket-file-left`).

Test-owned homes for the console and its starts must meet these modes and paths.

@history_item n=22 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — (amd-l6vcl476, amd-lqa2vdge, amd-jngfazmk, amd-yzdexu2r, amd-tr4cohy3) made several changes:
- `revive --json` now documents every refusal of its start (`contract/viola-revive-json/*`, `contract/cli-json-output/revive-refusal*`).
- A stale holder gets its own code, `stale-heartbeat`.
- The `cli` catch site prints an `internal-error` document (`contract/cli-internal-error/output`, `contract/cli-json-output/internal-error`).
- Each exit-21 hint is placed last on stderr in plain ASCII (`contract/exit-21-human-hints/placement`).
- The no-endpoint reading is `instance-dead` vs `unwrapped-name` (`decision/no-live-endpoint-dead-or-unwrapped`).
- A pump error prints no document, because the child holds the terminal (`contract/revive-json/pump-error`).

These are the words and placements an SC 3.2.4 comparison and the TUI-boundary reading of `revive` hold the console to.

@history_item n=23 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — (amd-zmsktnf7, amd-hx2suh4t, amd-wkz3xqej, amd-sjbu5y3g) made viola Linux only, with the 0.2.0 window features on Hyprland (`decision/window-features-target-hyprland`). It retired `batch-script-child`, so revive has ten `--json` codes (`contract/viola-revive-json-error-codes/*`). Program resolution became a given path as given and a bare name on `PATH` (`decision/child-program-resolution`), and the PTY became openpty alone. Console tests run on Linux CI only, the test-scoped `PATH` is how the fake agent is found, and no OS gate may name another OS.

@history_item n=24 marker=2026-11-14-hyprland-seam
**2026-11-14-hyprland-seam** — (amd-d36myitf, amd-gmhhmluw, amd-psw7sp5p, amd-yrtxs4fo) added `viola-hyprland` as the one compositor seam (`decision/hyprland-seam-crate`). It is sync and depends on viola-core alone. It has a closed error set (`contract/hyprland-seam-errors/unsupported`: no hyprctl given, nothing spawned), a direct hyprctl spawn (`decision/hyprctl-direct-spawn`) and the test-only `viola-hypr-tap`. This chunk may run no compositor dispatch. Fleet-start tests stay on the seam's fakes or on its `unsupported` arm.

@history_item n=25 marker=2026-11-23-seam-requests-for-viola-open
**2026-11-23-seam-requests-for-viola-open** — (amd-awhe4a7m, amd-i73n6amg) widened `decision/hyprctl-direct-spawn` to the two measured Lua forms, `hl.dsp.focus` and `hl.dsp.window.move`, with only closed values inserted (ratified 2026-11-27). Focus and placement from the console reach the compositor only through these forms. A read-only hyprctl query is the only compositor contact this chunk allows.

@history_item n=26 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** — (amd-ucar3yln, amd-2ielop6e, amd-o227gtex, amd-5fru2iqk, amd-3swkvzri, amd-rliwwvtl, amd-wx4suxis) built `viola focus <name> [--json]` (`contract/cli-verbs/focus`). Its six exit-1 refusals and its strict-modes exit 21 are in `contract/cli-exit-21/strict-modes-failed`. `decision/focus-has-no-driver-form` makes it CLI-only, with no MCP tool, and is standing. Focus is one of the console actions whose keyboard reach is measured, and its refusal words are among the labels compared.

@history_item n=27 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — (amd-zqfvjh3b, amd-dcpzjliq, amd-chk4orxc, amd-oq6673zw, amd-4px47hzj, amd-y2c2jzia, amd-u5y3nzbw) added `viola adopt` to the starts that refuse a live or stale name (`decision/no-start-over-live-instance`, `decision/run-refuses-held-name`). Adopt's start is silent at the internal-error catch site (`decision/silent-roles-at-internal-error-catch`, `contract/cli-json-output/internal-error`). Adopt also refuses a session that a live claude holds. This is the current list of start rules that every fleet start, and a console-driven revive, obeys.

@history_item n=28 marker=2026-11-24-adopt-s-resume-folder
**2026-11-24-adopt-s-resume-folder** — (amd-gttvjvzs) wrote the one exception to `decision/no-document-after-child-held-terminal`: `adopt --json` prints its `not-resumed` document after the child has released the terminal. Nothing of `run` or `revive` does this. It holds the TUI boundary from the start's side: once a child has held the terminal, no start writes a document there.

@history_item n=29 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — (amd-47claoze, amd-xo4jntnv, amd-lb5tlen2, amd-2dezy377, amd-7szmmph3) built `viola switch` (`contract/cli-verbs/switch`, `decision/switch-in-place`, `decision/switch-cli-only`, `decision/switch-writes-no-user-settings`). A standing switch now also refuses a send `turn-running` (`decision/send-never-queued`). Ratified 2026-11-27. Switch is one of the console actions, and it runs up to a reap bound, so it is part of what the «no spinner» clause times.

@history_item n=30 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — (amd-m6kilzox, amd-ht3gqoka) put an automatic verify into the start, after the bind and before the trust record (`decision/run-start-order`). It is keyed by `config.json` `verify_new_cli`. A fleet start can therefore run a verify before its child. Tests of `open`/`up`/`revive` must use a stamped fake-agent home, so no verify spawns, and the TUI-boundary reading must cover what an automatic verify writes.

@history_item n=31 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — (amd-s4susov6, amd-bsqfib5j, amd-peqz77j5, amd-zplwnroz) made every start write the untrusted spawn folder's trust record on a verified CLI (`decision/run-start-order`). The trust record is keyed by the spawn directory (`decision/spawn-directory-confined-to-snapshot`; `revive` keys it by `cwd`). A kept `CLAUDE_CONFIG_DIR` is read to find the config (`decision/no-environment-configuration`, `decision/env-var-viola-prefix`). Tests must never touch the real `~/.claude*`. A test-owned home with a fake config keeps a start off the operator's files.

@history_item n=32 marker=2026-11-15-live-round-on-the-trimmed-product
**2026-11-15-live-round-on-the-trimmed-product** — (amd-p4nskdyc) widened `decision/wheel-starts-with-driver`: a key the human types into the folder-trust dialog before the session starts takes the wheel. It also made `contract/dialog-hold-end/null-reply` standing: expiry ends only the hook's wait, and the dialog stays drawn. Both are wheel and dialog states the console shows. The trust-key case is a way the wheel moves to `human` without a console action.

@history_item n=33 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** — (amd-5kexzqze) made the dialog hold configurable, 60 to 3600 s (`decision/dialog-hold-bound`), and added the `dialog-expired` record, which wakes `wait`. The console's answer prompt (permission/plan) works on a dialog held by this hold. A held dialog can expire while the prompt mode is open, and a later answer is refused `unknown-dialog` (`contract/channel-answer/unknown-dialog`, `contract/answer-refusals/unknown-dialog`). That is a transition the no-trap mode map must include.

@history_item n=34 marker=2026-10-04-the-wheel
**2026-10-04-the-wheel** — (amd-ls6vg54x, amd-jajq4grh) defined the closed non-editing byte list (`decision/closed-non-editing-byte-list`, `decision/wheel-byte-source-claim`) and served pause/release, with release returning the wheel only through the CLI (`decision/wheel-returns-only-through-release`, `decision/explicit-wheel-release`). The wheel's two words are `human`/`driver` with a cause (`contract/event-data/wheel`). The console's pause and release actions, and the wheel state it shows by word (SC 1.4.1), rest on these.

@history_item n=35 marker=2026-11-16-survey-key-keeps-the-wheel
**2026-11-16-survey-key-keeps-the-wheel** — (amd-ymopqegq) records the founder's ruling «Выкинуть фичу»: a key answering the CLI's session-feedback survey takes the wheel like any other byte (`decision/closed-non-editing-byte-list`). The list grows only by measured shapes (precedent from 2026-10-08-first-live-test-and-self-drive, amd-irfz2nbx). A verification may not teach the wheel a new non-editing key.

@history_item n=36 marker=2026-10-10-session-links
**2026-10-10-session-links** — (amd-cynxvnpa) built the implicit link, recorded only when not already held (`contract/event-line/link`, `source: wrapper`). A refused send or answer, or a `from` equal to the wrapper's own name, links nothing. Console-driven sends record links by this rule. A rehearsal that reads events lines must not take `link` lines for lineage parent edges.

@history_item n=37 marker=2026-09-27-instance-state-and-start-order
**2026-09-27-instance-state-and-start-order** — (amd-w6xnk3tr) set the liveness rule: pid plus OS start time decide `gone` whatever the heartbeat says, and `live` (≤5 s) vs `stale` follow from it (`decision/liveness-heartbeat-and-pid`, `decision/session-liveness-heartbeat-and-start-time`, `contract/session-liveness/*`). A `live` or `stale` name refuses a start. This defines the live/stale/gone words the console shows and what R4b counts as `gone`.

@history_item n=38 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** — (amd-2xkhgagt, amd-yaisec55, amd-d7zf6zxp) did three things:
- A refused home tree is now exit 1 before any log: `contract/run-start-refusals/home-tree`, and the `strict-modes-failed` document under `revive --json`.
- Every snapshot reader moved onto the replay (`decision/snapshots-read-through-replay`, `decision/replayed-snapshot-gives-no-live-endpoint`).
- A replayed snapshot's liveness now rests on the heartbeat alone (`decision/replayed-snapshot-liveness`).

Test homes for the starts must pass the strict modes. A replayed instance reads `live` or `gone`, never `stale`, which is a case the console's state words must still cover.

@history_item n=39 marker=2026-10-10-self-healing-state
**2026-10-10-self-healing-state** — (amd-tv5abjti) made the next append heal a torn last line, with readers counting it and never rewriting (`decision/torn-last-line-healed`). It also built the replay that recovers only log-derived fields (`decision/snapshot-replay-log-fields-only`). R4b's reading of `session-start` lines from an events log must tolerate a torn last line and count it, never treat it as a record. The log is never rotated (`decision/events-log-never-rotated`).

@history_item n=40 marker=2026-11-15-mutation-and-coverage-baselines-green
**2026-11-15-mutation-and-coverage-baselines-green** — (amd-ulkcs264) moved the shared root wait bound to 12 s (`WITHIN`) and added `decision/test-sockets-under-short-tmp-root`: every test channel socket binds under a test-owned short `/tmp` root, never under `TMPDIR`. New PTY console tests must use the shared bound and the short socket root. A test home that put sockets under a long `TMPDIR` would break the path-length bound.

@history_item n=41 marker=2026-11-04-linux-and-macos-parity
**2026-11-04-linux-and-macos-parity** — (amd-liofzxhz, amd-wbuntcnq) added the one shared `Frozen` guard, which makes a wrapper read stale by SIGSTOP polled until the process state is `T` (`decision/root-tests-freeze-wrappers-with-one-guard`). It also added the OS-gated tests census (`decision/os-gated-tests-named`, `contract_os_gated_tests`), which `2026-11-05-linux-only-code-and-ci` extended to fault any gate naming another OS. A console test of the `stale` state uses `Frozen`. Any OS-gated new test needs its `GATES` row and reason.

@history_item n=42 marker=2026-10-20-epoch-5-cleanup
**2026-10-20-epoch-5-cleanup** — (amd-2drlugte) gave the test-home keepers a 9 GiB headroom floor on the dev host's tmpfs. It also gave `scripts/profraw-census.sh` its `--case` form, which named the killer of a truncated coverage profile: a hangup reaching the fake agent's hooks. The carried watch item (the pre-push coverage merge refusing a truncated fake-agent profile, «file header is corrupt») matches this precedent. If it recurs, the case form is the instrument that names the writer and the case that kills it.

@history_item n=43 marker=2026-10-07-a-send-ending-in-a-newline-is-confirmed
**2026-10-07-a-send-ending-in-a-newline-is-confirmed** — (amd-qglx73bx) registered `scripts/profraw-census.sh` and `target/profraw-census/`: exit 0 only when every run passed and profiles equal runs with no third or short profile, 1 otherwise, 2 on a usage error (`contract/profraw-census-exit-codes/0`, `/1`, `/2`). No CI job or pre-push stage runs it. It is the operator-side tool for the truncated-profile watch item that rides on this chunk.

@history_item n=44 marker=2026-10-03-mutation-scoring-completion
**2026-10-03-mutation-scoring-completion** — (amd-k7fwebtm) made the pre-push gate run natively on the Linux host under a cleared env with only HOME and PATH crossing (`decision/local-pre-push-gate`, `decision/pre-push-filter-not-verdict`). CI on the pushed sha stays the verdict of record. The truncated-profile red that this chunk watches surfaced here. A red pre-push stops the pass, and a stalled-start red is a finding about the backing, never re-run for green (2026-10-07-test-homes-off-the-contended-volume).

@history_item n=45 marker=2026-09-28-hook-perf-gate
**2026-09-28-hook-perf-gate** — (amd-2yjcmpsi) added `FAKE_AGENT_HOOK_PANIC` beside `FAKE_AGENT_PUMP_DELAY_MS` (from 2026-09-26-local-linux-pre-push-gate, amd-w5cuondc) as the only ratified fake-agent test seams (`decision/fake-agent-test-seams`, `decision/env-var-viola-prefix`). Both are read only under the `fake-agent` feature. Fake-agent console tests may use only these seams. A new env seam would be a boundary widening, not a test.

@history_item n=46 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** — (amd-erwjyeur, amd-2ihmkjkz) did two things:
- The CLI verbs now take the `VIOLA_DIR` home step (`decision/session-home-from-viola-dir`, `decision/viola-home-resolution`). It was ratified at 2026-10-18-plugin-precedence-live-readings, and 2026-11-22T17-29-41Z-wrap amended it so the start's automatic verify child takes the home by `--home`.
- `revive` gained `--json`.

A test-owned home must reach every child, the console's starts included, through `--home`/`VIOLA_DIR`, so that nothing touches `~/.viola`.

@history_item n=47 marker=2026-11-17-standing-live-rig
**2026-11-17-standing-live-rig** — (amd-jx6fbauq, amd-lxfs7moi, amd-sagvvcy5) extended `decision/vt100-screen-model` and `decision/vt100-readiness-gate`: vt100 is also the screen model the test-only live rig reads its child from. It also registered `viola-live-rig` as a never-released test binary. A test that drives the console under its own PTY and reads its frame can read it through vt100 in test code. The live rig itself is a live arm and out of scope here.

@history_item n=48 marker=2026-11-18-trust-record-row-read-live
**2026-11-18-trust-record-row-read-live** — (amd-mxhtxdn3) restated that `run` never reads screen content: the screen's one row-text exit is read by verify alone (`decision/screen-rows-read-only-by-verify`). A test that witnesses the console's frame must read it from its own PTY in test code. Making the product read rows to support a test would cross this rule.

@history_item n=49 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** — (amd-xkprquln) pinned portable-pty at `=0.9.0` behind viola's own pty seam (`decision/portable-pty-behind-pty-seam`, `decision/portable-pty-seam`, `decision/pty-seam-portable-pty`), with openpty the only backend. PTY-driven console tests use the same pinned crate. Any harness PTY should go through the existing seam or test support, not a new dependency.

@history_item n=50 marker=2026-09-24-log-redaction-and-never-log-floor
**2026-09-24-log-redaction-and-never-log-floor** — (amd-nab336eu) kept anyhow context chains only in the owner-only instance detail file, never on stdout or stderr (`decision/error-context-detail-file-only`, `decision/error-chain-to-diagnostics-only`). What the console and the fleet starts write to the operator's terminal on an error is the fixed internal-error line or pair, never a chain. The TUI-boundary reading checks for that.
