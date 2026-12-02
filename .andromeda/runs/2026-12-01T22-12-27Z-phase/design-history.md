@history_item n=1 marker=2026-09-28-capability-ledger-and-viola-verify
**2026-09-28-capability-ledger-and-viola-verify** — set up `viola verify`'s step counter (one static stdout line per ledger row, then `stamped <ver>  <n> pass  <m> fail`) and its exit-1 refusals. The ledger and stamp this chunk proves green start here, so a pre-seam "before" reading of verify's output takes this shape.

@history_item n=2 marker=2026-10-05-real-cli-verify-probes
**2026-10-05-real-cli-verify-probes** — verify grew real-CLI probes and gained its `--help` paragraph (trusted folder, the external CLAUDE.md import blocker) and the named refusal `a recorded fixture is not clean: <file> <code>`. This bears on clause 2 (the `fixtures/claude/<cli-version>/` sets must stay clean) and on any verify run for 2.1.333 (contract/viola-verify-output/help, contract/viola-verify-refusals/unclean-fixture).

@history_item n=3 marker=2026-10-05-dialog-rows-and-re-probe
**2026-10-05-dialog-rows-and-re-probe** — added the four dialog ledger rows (`question-answer`, `plan-approve-revise`, `question-notes`, `dialog-concurrency`). They are part of the relied set that clause 2 must count as unchanged.

@history_item n=4 marker=2026-10-06-local-command-and-paste-framing-rows
**2026-10-06-local-command-and-paste-framing-rows** — added the ledger rows `long-paste-wrapper`, `tag-escaping` and `local-command-clear`. They are part of the relied set that clause 2 compares before and after the seam.

@history_item n=5 marker=2026-10-13-paste-newline-ledger-row
**2026-10-13-paste-newline-ledger-row** — added the 18th row, `paste-newline`. The step counter derives from `LedgerRow::ALL`, so the count carries its rule; a parity check must read the rule, not a literal number.

@history_item n=6 marker=2026-10-13-owed-ledger-rows
**2026-10-13-owed-ledger-rows** — verify prints one step line per relied row, with `MM` = `LedgerRow::relied()`; the statusline rows joined here. Clause 2's "every relied ledger row green" must name the relied set, not all rows.

@history_item n=7 marker=2026-10-14-resume-and-compact-ledger-rows
**2026-10-14-resume-and-compact-ledger-rows** — the `resume-session` row joined the relied set. Revive's and adopt's resume behaviour rests on it, and both are surfaces this chunk covers.

@history_item n=8 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — added the `agents-join` ledger row (the 23rd) and revive's session-live pair (contract/viola-revive-refusals/session-live). Both are claude behaviours the seam must leave unchanged.

@history_item n=9 marker=2026-10-18-compact-post-condition-ledger-row
**2026-10-18-compact-post-condition-ledger-row** — on a verified CLI, `/compact` reads back when a `session-start` of cause `compact` with the same session id arrives; added the 24th row, `local-command-compact`. This is the source of contract/send-readback/compact, which a live drive or a replay must show unchanged.

@history_item n=10 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — several sub-entries. Verify's relied count is 24 on every build, and `shim-resolution` passes when `claude --version` answers. The `.cmd`/`.bat` refusal and `batch-script-child` were retired (revive's `--json` codes are now ten). The cli platform is Linux terminals only, with CI on `ubuntu-latest` (decision/linux-terminal-platform). These are the pre-seam relied count and code lists that clauses 1–3 compare against.

@history_item n=11 marker=2026-10-06-local-command-send-outcomes
**2026-10-06-local-command-send-outcomes** — the readback box fills on `/clear`'s post-condition (a `session-start` of cause `clear`) as well as on `prompt-submitted`. This is the origin of contract/send-readback/clear and of the post-condition clause in decision/no-success-before-confirmation.

@history_item n=12 marker=2026-11-16-send-confirmation
**2026-11-16-send-confirmation** — contract/send-readback/prompt: a match now tolerates a trailing run of ASCII whitespace in the sent text, never a leading trim. A live drive's "read back" judgement and any prompt-submitted parity check must use this matcher.

@history_item n=13 marker=2026-11-16T06-05-33-wrap
**2026-11-16T06-05-33-wrap** — the founder ratified the trailing-only tolerance of contract/send-readback/prompt. A leading trim waits for a live reading carried on «Standing live rig with a screen model»; that is a live-measurement carry this chunk's live drive must not quietly claim.

@history_item n=14 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** — added contract/send-readback/mcp and changed contract/send-readback/unconfirmable. `/mcp` reads back by a transcript stdout tag on a verified CLI with a declared transcript; the unconfirmable list is `/remote-control`, `/cost`, `/usage`.

@history_item n=15 marker=2026-11-19-context-as-a-local-command
**2026-11-19-context-as-a-local-command** — added contract/send-readback/context and changed contract/cli-verification/verified and unverified-cli. `verified` needs a stamp that reads every relied row `pass`; a stamp missing a relied row reads unverified until re-stamped. This bears directly on clause 3 and the 2.1.333 trap: an old stamp of a smaller relied set, or no stamp, leaves the CLI `unverified-cli` (transport only).

@history_item n=16 marker=2026-11-17-trust-record-ledger-row
**2026-11-17-trust-record-ledger-row** — added contract/viola-verify-output/trust-record-names-nothing: a relied row writes and removes a trust record in the Claude config, and no verify output names the file, key or value. Any verify run that stamps 2.1.333 must keep that.

@history_item n=17 marker=2026-11-18-browser-tools-prompt-modal
**2026-11-18-browser-tools-prompt-modal** — verify's step line gains the verdict `absent`, on the `browser-tools-prompt` row only, and it counts as a pass; the summary and summary-line `n` count it. "Every relied row green" must read `absent` on that row as green, not as a failure.

@history_item n=18 marker=2026-11-18-the-live-home-s-re-stamp-and-the-product-re-pin
**2026-11-18-the-live-home-s-re-stamp-and-the-product-re-pin** — added contract/viola-verify-output/browser-tools-line: a run that met the browser-tools prompt prints one fixed line before the summary. This chunk is the precedent for a live re-stamp and a product re-pin, the two costs this chunk must measure for 2.1.333 and the pinned build.

@history_item n=19 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — added the six contract/auto-verify-line rows. When a start verifies an unstamped CLI version itself, `run` and `revive` print one of five fixed stderr lines (verifying, did-not-verify, earlier-red, verifying-elsewhere, no-stamp). A live drive on 2.1.333 with no stamp will trigger this automatic verify, which costs extra live starts, and the line must read as built.

@history_item n=20 marker=2026-11-25-placing-without-moving-the-view
**2026-11-25-placing-without-moving-the-view** — changed contract/auto-verify-line/did-not-verify and no-stamp: an automatic verify refused for an untrusted folder prints the no-stamp `unstamped` line and leaves the version unattempted. This is a trap if the live drive's folder is not trusted in Claude Code.

@history_item n=21 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** — the founder ratified the verify-output rows (`absent`, summary, trust-record), the auto-verify lines and the paste-cut rows. Also added decision/permission-request-question-held: a PermissionRequest question is held for `viola answer`, and on an unverified CLI it is left to the human. These rows stand, and this proof rests on them.

@history_item n=22 marker=2026-10-13-interrupted-verify-cleanup
**2026-10-13-interrupted-verify-cleanup** — a verify stopped by Ctrl-C or TERM prints no step line or summary, only `unable: verify was stopped before it finished` / `hint: run viola verify again to stamp this CLI`, and exits 1 (contract/viola-verify-refusals/interrupted). A capped live verify's stop rule meets this.

@history_item n=23 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** — added the home-tree checks. The `run`/`revive` start and `verify` check the home, `ledger/`, `bin/`, `plugin/` (and the pinned copy) before any log, and refuse with the home-state or instance-state pair. Also covers a `stamps.json` update refused by strict modes and the frame verbs' instance-state pair. A live drive's scratch home must pass these checks (owner-only modes), or it reads a refusal, not a claude regression.

@history_item n=24 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** — `revive`'s refusals and hints in a fixed order, its `--list` lines, and its silence once the child starts. This is the pre-seam form of contract/viola-revive-refusals/* and contract/viola-revive-output/list-line, which this chunk must show unchanged.

@history_item n=25 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** — `revive --json` refusal documents `{"v":1,"error":"<code>","detail":null}` and `--list --json`. Both are part of the revive surface the proof covers.

@history_item n=26 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — several sub-entries. Exit 21's document names its cause; the catch site prints an `internal-error` document; the catch sites stay silent for `run`, `revive`'s start, `mcp` and `hook`; `revive --json` gets its codes; a `pump_child` error prints no document. The silent, hook and mcp rows are exactly where an adapter seam could leak output.

@history_item n=27 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** — the socket-directory pair at the `run`/`revive` start, exit 21's `socket-dir-refused`, `revive --json`'s socket-dir code, and the wrapper silently dropping a refused peer (contract/wrapper-socket/refused-peer). These are start-path behaviours the claude adapter must keep.

@history_item n=28 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — peer replies are screened by code word, exit 20's `wrapper fault` detail is closed, and exit 2 prints fixed stderr lines with no document. The guard `tests/cli_error_bodies.rs` (decision/json-failure-documents-clean) is an existing test in clause 1's suite that holds these bytes.

@history_item n=29 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** — `viola mcp` is a hidden verb, run only by the plugin (decision/mcp-hidden-verb). MCP is an in-scope surface whose output must stay unchanged.

@history_item n=30 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — `adopt` joined `run`'s silent start: decision/run-prints-nothing-while-wrapped, contract/viola-run-output/child-started, decision/silent-catch-sites, start refusals with no path or pid, and contract/viola-adopt-refusals/session-live. Adopt is an in-scope claude surface.

@history_item n=31 marker=2026-11-24-adopt-s-resume-folder
**2026-11-24-adopt-s-resume-folder** — when adopt's session does not resume, it writes its fixed pair or `--json` document after the child releases the terminal. This is the one exception to "no output past the child"; it also added contract/viola-adopt-refusals/not-resumed.

@history_item n=32 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — `viola up`'s output, its nine outcome words, line order, dry run, not-live hint and boot-time-unread pair. `up` is an in-scope surface (scope Boundaries), and the seam now routes the claude starts it spawns.

@history_item n=33 marker=2026-11-29-console-floor-keys-and-a-named-up
**2026-11-29-console-floor-keys-and-a-named-up** — changed contract/viola-up-outcome/not-taken: a named gone instance is taken whatever its heartbeat reads, and `not-taken` appears only for a name the scan did not hold.

@history_item n=34 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — changed contract/cli-exit-codes/2: `run`/`revive` refuse a launch pair placed after `--` with the fixed `PAIR_AFTER_DASHES` line at exit 2. The launch pair later moved behind the adapter declaration (launch profile per adapter), so this refusal must read as it did before.

@history_item n=35 marker=2026-11-15-api-error-turn-end
**2026-11-15-api-error-turn-end** — added decision/api-error-turn-end-shown-as-turn-end: an API-error turn ends as a plain `turn-ended` with a closed cause word. This is hook-event behaviour the claude adapter must keep; decision/turn-ended-never-fills-readback rests beside it.

@history_item n=36 marker=2026-11-16-granular-api-error-cause
**2026-11-16-granular-api-error-cause** — the turn-end cause grew to a closed set of nine words in `--json` and MCP `wait` data, ratified 2026-11-17. This is part of the hook and wait output a before/after census compares.

@history_item n=37 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** — changed contract/cli-exit-codes/13 and added contract/refusal-hints/not-delivered-paste-cut: the paste write is bounded, with a `paste-cut` refusal. The seam now routes this send path through the adapter.

@history_item n=38 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — exit 13 gained `dialog-pending`, `no-session`, `child-not-ended` and `resume-failed`, and `switch` became a frame verb (strict-modes and server-verify checks). This is claude-specific restart behaviour that now sits behind the seam.

@history_item n=39 marker=2026-11-30-version-done-check
**2026-11-30-version-done-check** — the last master edit before the seam: the server-verify hint and the `socket-dir-refused`/`server-verify-failed` log codes now name `switch` (nine frame verbs) and `adopt`'s start. This is the most recent recorded reading of these rows before the seam's chunks.

@history_item n=40 marker=2026-11-12T03-23-49-rows
**2026-11-12T03-23-49-rows** — the master became rows with handles, each checked against the code of that time. The handles in this chunk's rows file date from here, and an "as the code shows" fate means the code, not the prose, holds the rest.

@history_item n=41 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** — `budget-paused` was retired: exit 11 is retired and never reused (a `budget-paused` refusal from an older wrapper reads `unknown`, exit 14), and the fixed vocabulary no longer holds it. A before/after census must not count budget behaviour as lost by the seam.

@history_item n=42 marker=2026-11-13-rows-proposal-rule-work
**2026-11-13-rows-proposal-rule-work** — changed contract/refusal-hints/refusal-line (`send` and `answer` share hints, and an opaque detail gets none) and contract/exit-21-json-cause/unwrapped-name (a symlinked instance directory reads `strict-modes-failed`).

@history_item n=43 marker=2026-10-04-wait-and-last
**2026-10-04-wait-and-last** — `wait`'s `session-end` line and `dialog unknown`, plus message-mode escaping, with `--json` serde-escaped (contract/cli-message-escaping/json, contract/viola-wait-output/event-form). A live drive reads this wait output.

@history_item n=44 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** — `dialog-expired` takes `wait`'s dialog form (contract/viola-wait-output/dialog-form); the founder worded it on 2026-10-20.

@history_item n=45 marker=2026-10-08-first-live-test-and-self-drive
**2026-10-08-first-live-test-and-self-drive** — the first live test and self-drive, which set the `input-not-ready` hint wording (contract/refusal-hints/not-delivered-input-not-ready). It is a precedent for a live drive and a candidate recorded "before" reading for clause 4.

@history_item n=46 marker=2026-10-09-epoch-3-cleanup
**2026-10-09-epoch-3-cleanup** — added the `empty-text` refusal and its hint (contract/refusal-hints/not-delivered-empty-text).

@history_item n=47 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** — added the colour layer and its decision order (`NO_COLOR` counts when present, empty value included; contract/cli-colour-decision-order/*). `viola run` prints no SGR while the child runs.

@history_item n=48 marker=2026-09-28-cli-output-tokens
**2026-09-28-cli-output-tokens** — clap is built without its `color` feature (decision/clap-without-colour-feature), held by `cli_output_plain`.

@history_item n=49 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — added `viola open` and the eight closed placement words (contract/placement-word/*), and put `open` into the fixed-form refusal lists and exit 1.

@history_item n=50 marker=2026-11-29-session-workspace-restored-by-up
**2026-11-29-session-workspace-restored-by-up** — changed contract/placement-word/unplaced: a start reads its own window and records `unplaced` when it moved none. This is a `run` start-path behaviour the seam must keep.

@history_item n=51 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** — `focus` joined contract/cli-exit-codes/1, the fixed `unable:` lists and exit 21's `strict-modes-failed`; ratified in the same chunk's later ratification entry.

@history_item n=52 marker=2026-11-28-console-actions
**2026-11-28-console-actions** — added the `except` clauses on decision/cli-ascii-only, decision/ascii-only-human-output, decision/step-counter-only-progress-pattern and decision/one-progress-pattern (the console's editing line and running line); ratified 2026-11-30.

@history_item n=53 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** — retired the Git Bash warning, so prompt text comes only from stdin or `--file` (decision/prompt-text-from-stdin-or-file), and confirmed the socket-directory pair's wording.

@history_item n=54 marker=2026-11-08T20-32-52-wrap
**2026-11-08T20-32-52-wrap** — the 0.2.0 version census scoped brand, surface and bans to the CLI. The readback box's one place is the CLI mirror (decision/readback-box), and a verb's output has no spinner.
