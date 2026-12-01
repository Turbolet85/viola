@history_item n=1 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** — made `viola mcp` a hidden verb (no argument but `--home`, run only by the plugin's `.mcp.json` with `["mcp"]`, in no help row) whose five tools are the driver's machine view of the CLI verbs: success = the `--json` `ok` payload less `v`, refusal = `isError: true` + `refused: <code>`, `invalid-params` with a closed field word, no tool naming release/pause/link/unlink. Why it matters: these are the rows (decision/mcp-*, contract/mcp-tools/*, contract/mcp-tool-results/*) the seam must leave byte-identical while `viola-mcp` stops depending on `viola-agent-claude` for the dialog answer parse and typed-text normalisation.

@history_item n=2 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** (Surface: cli, 1 of 2) — reworded decision/mcp-hides-wheel-and-handoff-verbs: the ban covers the verbs only, the MCP list tool's result now carries the board's held links as data (ratified by 2026-11-27T19-07-11Z-wrap). Why it matters: the MCP list result shape is a standing contract the adapter refactor of `viola-mcp` must not move.

@history_item n=3 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** — ratified the PROVISIONAL marks of 2026-11-22-lineage-registry (mcp-hides row), 2026-11-23-model-and-effort-at-launch, 2026-11-24-viola-up (both parts), 2026-11-24-switching-a-session-s-model-and-effort (both parts) and 2026-11-25-placing-without-moving-the-view. Why it matters: the run/revive/up/switch/verify rows the seam reroutes stand ratified, so no behaviour of them may move under the "no behaviour change" boundary.

@history_item n=4 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — contract/cli-verbs/run, contract/viola-run/start-output and contract/cli-verbs/revive gained the start's write of the claude CLI's trust record for an untrusted session folder on a verified CLI (flag only, keyed by the recorded directory for revive), adding no refusal, exit code, hint, `--json` code or terminal byte. Why it matters: a Claude-specific start step reached by `run` and `revive` — it must move behind the Claude adapter (or stay Claude-only behind it) with the promise that it adds no byte kept intact.

@history_item n=5 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — contract/viola-run/start-output now says a key-on start runs `viola verify` after the bind, only its automatic verify line and verify's own output reaching the terminal before the child (discarded under `revive --json`); ratified 2026-11-22T17-29-41Z-wrap. Why it matters: the version gate and verify ledger are named Claude-only behind the adapter; the start's automatic verify must keep this exact output order when routed through the seam.

@history_item n=6 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — contract/viola-revive/usage gained `--model` / `--effort` (conflicting with `--list`) and contract/run-revive-usage/pair-after-dashes added the usage refusal (exit 2, one fixed stderr line, echoing no caller word) for a launch pair after the dashes. Why it matters: launch arguments are one of the contract methods the seam carries; the refusal and the flag-to-argument mapping are rows the Claude adapter must keep byte-identical.

@history_item n=7 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — added contract/cli-verbs/switch (resume the same session id with a new model/effort, exits 0/10/12/13/14/20/21, writes nothing to the user's settings) and extended contract/cli-verbs/run with no byte at a switch's respawn of the child; switch joined the frame verbs' strict-modes refusal. Why it matters: switch's respawn uses the resume arguments and launch pair — both seam methods — and the respawn's silence is a promise the refactor must hold.

@history_item n=8 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** — created the `viola revive` output structure: silent passed start, `--list` rows `<ts>  <cause>  <id>` with cause `startup|clear|resume|compact` else `unknown`, every refusal exit 1 with one `unable:` and one `hint:` last, its pairs (state files, already live, the two no-session pairs, recorded directory). Why it matters: the origin of the revive rows picked (refusal-shape, list-cause, refusals) that the resume path through the adapter must leave unchanged; the `--list` cause words are Claude's session-start causes.

@history_item n=9 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — added revive's session-open-elsewhere pair and fixed the start's preflight order (holder, logged session, session-live via one `claude agents --json` read skipped under `--fork`, a failed read passing, then the recorded directory); also verify's `agents-join` row. Why it matters: the session-live check is an agent-specific `claude agents --json` read inside revive's start — a decision the seam must carry without reordering the preflight (contract/viola-revive/preflight-order, session-live-check).

@history_item n=10 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** — gave `viola revive` its `--json` (one `{"v":1,"error":"<code>","detail":null}` document per refusal, exit 1, empty stderr; pairs byte-identical without it) and made `--json` the machine view of every data verb, revive included. Why it matters: origin of contract/viola-revive-json/* and decision/json-on-every-data-verb, which the revive path through the adapter must keep.

@history_item n=11 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (revive sub-entries; the catch-site `internal-error` document) — added `stale-heartbeat` beside `already-live`, closed revive's post-preflight gap with one exit-1 document for a start refusal shared with run (`pinned-hash-mismatch`, `squatted-name`, `internal-error` for a program not found or a start error; a `pump_child` error prints none), and the `--json` internal-error document. Why it matters: contract/run-revive-start-json/* rows — "program not found" maps to `internal-error`; when the default program and start move behind the adapter, the error mapping to these codes must not change.

@history_item n=12 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — removed `AgentError::BatchScriptChild` and its start and verify arms (revive's codes 11 -> 10, verify's `.cmd`/`.bat` pair gone), plugin install's `<dir>` quoting made single-quote POSIX, verify's relied count one set on every build. Why it matters: precedent for an agent error enum leaving with its emitter in `viola-agent-claude`; the seam's error type must still map to the same closed codes, and contract/viola-plugin-install/dir-quoting stands as written.

@history_item n=13 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (home-tree refusals) — run and revive starts check the home tree (home, `ledger/`, `bin/`, `plugin/`, the pinned copy) before the wrapper log opens, home pair or instance pair, exit 1, no log, no child; verify checks home/`ledger/`/`bin/`/`plugin/` too. Why it matters: `plugin/` and `ledger/` are Claude-only artifacts (plugin dir, verify ledger) the adapter will own; the check order before the log opens (contract/run-revive-start/home-tree-refused, contract/viola-verify-refusals/home-not-private) must survive the move.

@history_item n=14 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (socket-directory refusal of the run and revive starts) — added the exit-1 socket-directory pair before any snapshot, child or bind, and `socket-dir-refused` among revive's `--json` start codes; the "on Unix" qualifier dropped by 2026-11-08T20-32-52-wrap. Why it matters: a start-sequence step (contract/run-revive-start/socket-dir-refused, contract/run-revive-start-json/socket-dir-refused) that must stay ahead of the child spawn when spawn goes through the adapter.

@history_item n=15 marker=2026-10-17-optional-plugin-install
**2026-10-17-optional-plugin-install** — created the `viola plugin install` output structure (four lines, `--json` ok document, exit-21 strict-modes refusal, exit-1 catch site, `<dir>` the home joined with `marketplace`); its lines ratified as built by 2026-10-20-t06-58-31-wrap; `detail:"strict-modes-failed"` and the internal-error document added by 2026-10-31-exit-cause-code-catalogue. Why it matters: the optional plugin is a named seam method and stays Claude-only behind the adapter; contract/viola-plugin-install/* is the byte contract it must keep.

@history_item n=16 marker=2026-10-20-t06-58-31-wrap
**2026-10-20-t06-58-31-wrap** — the founder's batch made `viola plugin install`'s lines and verify's interrupted pair stand as worded (planning-form marks removed). Why it matters: the plugin install and verify-stop rows the seam touches are ratified wording, not planning forms, so none may be reworded in passing.

@history_item n=17 marker=2026-09-28-capability-ledger-and-viola-verify
**2026-09-28-capability-ledger-and-viola-verify** — landed `viola verify`'s step-line/summary structure, usage `viola verify [--record <DIR>] [-- <program> [args…]]` and its unable/hint refusal pairs. Why it matters: the verify ledger is Claude-only behind the adapter; contract/viola-verify-output/* and viola-verify-refusals/* originate here, and the program default (claude) is the adapter's default-program decision.

@history_item n=18 marker=2026-10-05-real-cli-verify-probes
**2026-10-05-real-cli-verify-probes** — added verify's `--help` paragraph (run from a trusted folder; an unapproved external CLAUDE.md import blocks the probe) and the named fixture refusal `a recorded fixture is not clean: <file> <code>`. Why it matters: contract/viola-verify-output/help-paragraph and contract/viola-verify-refusals/fixture-not-clean are picked; both are Claude-specific texts that stay with the Claude adapter unchanged.

@history_item n=19 marker=2026-10-13-interrupted-verify-cleanup
**2026-10-13-interrupted-verify-cleanup** — added verify's stopped form (SIGINT/SIGTERM before rows: only the stopped pair, stdout empty, no summary, no stamp, exit 1). Why it matters: origin of contract/viola-verify-output/stop and viola-verify-refusals/stopped, which the verify path behind the adapter must keep.

@history_item n=20 marker=2026-10-14-resume-and-compact-ledger-rows
**2026-10-14-resume-and-compact-ledger-rows** — landed the `resume-session` ledger row (`--resume <id>` reopens the session under that id). Why it matters: resume arguments are an explicit seam method; this ledger row is the verified evidence the Claude adapter's resume form rests on.

@history_item n=21 marker=2026-11-18-browser-tools-prompt-modal
**2026-11-18-browser-tools-prompt-modal** — verify's step line gained `absent` (browser-tools-prompt row only), the summary counts it, exit 0 when every relied row counts; ratified by 2026-11-22T17-29-41Z-wrap. Why it matters: current wording of contract/viola-verify-output/step-line, summary and exit-0 — ledger rows read as before is a boundary of this chunk.

@history_item n=22 marker=2026-11-25-placing-without-moving-the-view
**2026-11-25-placing-without-moving-the-view** — added contract/viola-verify-refusals/untrusted-folder (trust or imports form at the first screen of Runs B–E: exit 1, `untrusted-folder`, no stamp) and narrowed failing-row accordingly; ratified by 2026-11-27T19-07-11Z-wrap. Why it matters: a Claude screen-reading decision inside verify that stays Claude-only behind the adapter, with its stamp rule intact.

@history_item n=23 marker=2026-10-06-local-command-send-outcomes
**2026-10-06-local-command-send-outcomes** — `/clear` read back by its new-session post-condition (session-start cause `clear`, a new session id) on a verified CLI. Why it matters: contract/viola-send-output/read-back-clear depends on Claude's hook shapes (session-start cause), which stay Claude-only behind the adapter; hook parsing is a seam method.

@history_item n=24 marker=2026-10-18-compact-post-condition-ledger-row
**2026-10-18-compact-post-condition-ledger-row** — `/compact` read back by a session-start of cause `compact` with the session's own id inside its 40 s window, else `not-delivered` / `no-prompt-submitted`; unconfirmable on an unverified CLI. Why it matters: contract/viola-send-output/read-back-compact rests on the hook parse and version gate the seam relocates.

@history_item n=25 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** — `/mcp` read back by a new stdout tag in the session transcript; `/cost`, `/usage` and `/mcp` without a readable transcript unconfirmable. Why it matters: contract/viola-send-output/read-back-mcp and unconfirmable are Claude transcript/hook decisions the adapter must answer unchanged.

@history_item n=26 marker=2026-11-19-context-as-a-local-command
**2026-11-19-context-as-a-local-command** — added contract/viola-send-output/read-back-context and widened unconfirmable for `/context`. Why it matters: another Claude-specific local-command read-back that moves behind the adapter with no expectation edited.

@history_item n=27 marker=2026-10-09-epoch-3-cleanup
**2026-10-09-epoch-3-cleanup** — `viola send` refuses `control-character` and `empty-text` itself before any frame (exit 13, struck line, hint last, one document under `--json`), and the wrapper makes the same two refusals for a frame sent straight to it. Why it matters: decision/wrapper-repeats-send-refusals and contract/send-refusals/* rest on the typed-text normalisation `viola-mcp` today takes from `viola-agent-claude`; moving it behind the contract must keep client, wrapper and MCP refusing identically.

@history_item n=28 marker=2026-11-16-send-confirmation
**2026-11-16-send-confirmation** — contract/viola-send-output/read-back widened to match a prompt-submitted equal to the typed text less a trailing run of space, TAB, CR and LF; ratified by 2026-11-16T06-05-33-wrap. Why it matters: the read-back match uses the typed-text normalisation that is a seam candidate; the trailing-only tolerance must not change.

@history_item n=29 marker=2026-11-16T06-05-33-wrap
**2026-11-16T06-05-33-wrap** — ratified the trailing-only read-back tolerance on the founder's own word (a leading trim waits for a live reading). Why it matters: the tolerance is fixed wording; the seam may not widen or narrow it.

@history_item n=30 marker=2026-11-13-rows-proposal-rule-work
**2026-11-13-rows-proposal-rule-work** — added contract/viola-answer-output/not-delivered-hints (answer reuses send's hints for five not-delivered details). Why it matters: the answer verb and its MCP tool share the dialog answer parse `viola-mcp` takes from `viola-agent-claude`; the hint table is a picked row the refactor must keep.

@history_item n=31 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** — added decision/permission-request-question-answerable (a PermissionRequest-raised question with no armed dialog is a held dialog answerable by `viola answer` and the MCP answer tool) and ratified the browser-tools-prompt, auto-stamp and paste-cut entries. Why it matters: a Claude hook shape (PermissionRequest) the adapter's hook parsing must still classify the same way, for both the CLI and MCP answer paths.

@history_item n=32 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — added contract/cli-verbs/open (`viola open` in a new foot window, closed flag allowlist, only `claude` alone after `--`, no shell) and `setup:` gained `open`. Why it matters: the `-- claude` allowance names the agent program; the seam's default program must not loosen that allowlist (and `tests/cli_open.rs` carries the open CI residual the scope reads by rule).

@history_item n=33 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — added contract/cli-verbs/up (CLI-only, no MCP tool, no channel method), revive's hidden `--origin`, up's exit-21 board refusal and decision/board-vs-strip's fleet clause. Why it matters: `up` is one of the five callers the seam names; it reaches the adapter through revive and must stay out of MCP.

@history_item n=34 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — added contract/cli-verbs/adopt (resume a plain claude session by id under viola) and the `setup:` row. Why it matters: adopt resumes by session id — the adapter's resume arguments — and is a start the refactor reroutes.

@history_item n=35 marker=2026-11-29-session-workspace-restored-by-up
**2026-11-29-session-workspace-restored-by-up** — adopt reads its terminal window once and records it unplaced; revive without `--origin` records its window unplaced; up returns each instance to its recorded workspace (ratified by 2026-11-30T17-16-05Z-wrap). Why it matters: current text of contract/cli-verbs/adopt and up, which the seam's rerouting of start paths must keep.

@history_item n=36 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** — contract/cli-exit-codes/21 named `viola focus` among the verbs whose strict-modes refusal prints the fixed state pair (ratified by its own later entry). Why it matters: contract/cli-exit-codes/21 is picked; the exit map the seam touches carries this wording.

@history_item n=37 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Surface: cli) — decision/board-vs-strip: the console runs the strip verbs as CLI children on its selected row (ratified by 2026-11-30T17-16-05Z-wrap). Why it matters: the console reaches run/revive/switch only through CLI children, so the seam has no separate console caller to wire.

@history_item n=38 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (Surface: console) — added decision/console-agents-read-off-loop (the console reads the claude agents list on its own thread at most every 5 s), ratified by 2026-11-30T17-16-05Z-wrap. Why it matters: a `claude agents` read outside the five named callers; when "no crate outside the adapters names a Claude behaviour" is checked, this read is one to route or name.

@history_item n=39 marker=2026-11-30T17-16-05Z-wrap
**2026-11-30T17-16-05Z-wrap** — ratified the console rows and the PROVISIONAL entries amd-neeoddwx (console agents read), amd-sjm54i2u (board-vs-strip), amd-dwcbigwx and amd-b5iax5re (adopt, revive no-window, up). Why it matters: every picked console and up/adopt row now stands on the operator's word; none is open to reword in this chunk.
