@history_item n=1 marker=2026-09-28-cli-output-tokens
**2026-09-28-cli-output-tokens** (clap built without `color`) — no dependency may read a colour or terminal variable, so every styled byte is viola's own SGR module's (`decision/hand-written-sgr-module`, the colour-decision-order rows). A new contract crate (`viola-agent`) or a moved adapter must pull in no dependency that styles output or reads `CLICOLOR_FORCE` / `NO_COLOR`; a dependency precedent for the seam's `cargo deny` / sync-list work.

@history_item n=2 marker=2026-09-28-capability-ledger-and-viola-verify
**2026-09-28-capability-ledger-and-viola-verify** — landed `verify`'s step counter and its exit-1 refusals (`the claude CLI was not found`, `the CLI version could not be read`), now `contract/viola-verify-refusals/cli-not-found` and `version-unreadable`. The verify ledger stays Claude-only behind the adapter (scope); these words must read byte for byte after the move.

@history_item n=3 marker=2026-10-05-real-cli-verify-probes
**2026-10-05-real-cli-verify-probes** — the named `a recorded fixture is not clean: <file> <code>` refusal (`contract/viola-verify-refusals/unclean-fixture`), the founder's live ruling; a fixture-screening path the seam may relocate, its closed codes unchanged.

@history_item n=4 marker=2026-10-14-resume-and-compact-ledger-rows
**2026-10-14-resume-and-compact-ledger-rows** — the `resume-session` ledger row (`--resume <id>` reopens the session under that id), relied on every OS. Resume arguments are one of the contract's methods (v3-01); this row is the Claude adapter's witness for them and must read `pass` as before.

@history_item n=5 marker=2026-10-13-owed-ledger-rows
**2026-10-13-owed-ledger-rows** — verify counts one step line per relied row, `MM` = `LedgerRow::relied()`'s count (the count carries its rule); with **2026-11-05-linux-only-code-and-ci** (verify's relied count on every build: 24, `shim-resolution` passes when `claude --version` answers) it fixes `contract/viola-verify-output/step-line` / `summary` / `summary-line`. Moving the ledger behind the Claude adapter must keep `relied()` and the count unchanged — no stamp may read differently (scope Boundaries).

@history_item n=6 marker=2026-10-13-interrupted-verify-cleanup
**2026-10-13-interrupted-verify-cleanup** — verify's interrupted pair (`contract/viola-verify-refusals/interrupted`), exit 1, no step line or summary; wording ratified at 2026-10-20-t06-58-31-wrap. A fixed pair the verify path must keep after any re-plumbing.

@history_item n=7 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (run's and revive's start refusals at the home-tree check; verify's home-tree and stamps refusals) — `run`'s start checks the home, `ledger/`, `bin/`, `plugin/`, the pinned copy and its `plugin/<key>/` before any log; `verify` checks home, `ledger/`, `bin/`, `plugin/` and its `stamps.json` update (`contract/viola-run-start-refusals/home-tree-check`, `contract/viola-revive-refusals/home-tree-check`, `contract/viola-verify-refusals/home-tree-check`, `stamps-update`). The plugin dir and verify ledger stay Claude-only behind the adapter; these checks and their order (before any log, no child) must survive the move.

@history_item n=8 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the .cmd/.bat refusal and batch-script-child retired; strict-modes readings without an OS arm; Windows VT enable retired) — `AgentError::BatchScriptChild` left the agent crate and `revive --json`'s codes went to ten; a home under a regular file is a strict-modes refusal with no OS arm (`contract/strict-modes/home-under-regular-file`); rung 7 left the colour decision order. Precedent of trimming `viola-agent-claude`'s error surface, and a trap: the seam must not reintroduce an OS arm or a retired code word.

@history_item n=9 marker=2026-10-06-local-command-send-outcomes
**2026-10-06-local-command-send-outcomes** — the readback fills on `/clear`'s measured post-condition (a `session-start` of cause `clear`), not only on `prompt-submitted` (`contract/send-readback/clear`). Hook parsing moves behind the adapter; the session-start cause it yields is what fills the box.

@history_item n=10 marker=2026-10-18-compact-post-condition-ledger-row
**2026-10-18-compact-post-condition-ledger-row** — `/compact` read back by a same-session `session-start` of cause `compact` on a verified CLI, `unconfirmable` otherwise (`contract/send-readback/compact`). Ties the readback to both the hook shape (Claude-only) and the version gate; neither may move in behaviour.

@history_item n=11 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** — `+ contract/send-readback/mcp`, `~ contract/send-readback/unconfirmable`: `/mcp` confirmed by a local-command stdout tag in the session transcript on a verified CLI with a declared transcript. The transcript read is a Claude behaviour the seam must route through the adapter without changing.

@history_item n=12 marker=2026-11-19-context-as-a-local-command
**2026-11-19-context-as-a-local-command** — `+ contract/send-readback/context`, `~ contract/send-readback/unconfirmable`, `~ contract/cli-verification/verified`, `~ contract/cli-verification/unverified-cli`: verified means a stamp reading every relied row `pass`; else transport only. The version gate is Claude-only behind the adapter (scope); this is the gate's exact rule to preserve.

@history_item n=13 marker=2026-11-16-send-confirmation
**2026-11-16-send-confirmation** — `~ contract/send-readback/prompt`: a match is the sent text or the sent text with its trailing ASCII whitespace run removed; ratified by the founder at **2026-11-16T06-05-33-wrap** (leading trim waits for a live reading). The `prompt-submitted` parse rides the hook shapes moving behind the adapter.

@history_item n=14 marker=2026-11-15-api-error-turn-end
**2026-11-15-api-error-turn-end** — `+ decision/api-error-turn-end-shown-as-turn-end`; widened by **2026-11-16-granular-api-error-cause** to one closed cause word of nine in `--json` and MCP `wait` event data; ratified at 2026-11-17T05-21-35Z-wrap and 2026-11-27T19-07-11Z-wrap. The turn-end cause is parsed from Claude's hook payload and reaches `viola-mcp`; the seam must keep the nine words and their MCP path unchanged.

@history_item n=15 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** — `+ decision/permission-request-question-held`: a question first raised by PermissionRequest is held for `viola answer`; an unverified CLI leaves it to the human. A hook-shape decision (Claude's PermissionRequest) that the hook parsing behind the adapter must still produce. The same wrap ratified the auto-verify lines, the verify `absent` rows and `paste-cut`.

@history_item n=16 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — `+ contract/auto-verify-line/{verifying, did-not-verify, earlier-red, verifying-elsewhere, no-stamp, line-form}`: `run` and `revive` run the automatic verify of the parsed `claude` version at start, one stderr line each; amended by **2026-11-25-placing-without-moving-the-view** (untrusted-folder refusal reads `unstamped`, version unattempted). The version gate and the parsed claude version sit squarely in the start path the seam reshapes; every one of these lines must print as before for a claude session.

@history_item n=17 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** — the `revive` refusals, their fixed order and hints (`contract/viola-revive-refusals/*`), `--list` lines, and "no hint names `viola release`" (`decision/no-hint-names-release`); `revive`'s hint carries `viola run <name> -- claude --resume <id>`. The resume path is a contract method; the hint text names claude and must not move in this chunk.

@history_item n=18 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — `revive` gains the session-live refusal from one `claude agents --json` read (skipped under `--fork`, a failed read passes) (`contract/viola-revive-refusals/session-live`), and the `agents-join` ledger row. The agents read is a Claude behaviour reached by `revive`; it belongs behind the adapter with its pass-on-failure rule intact.

@history_item n=19 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** — `revive --json` documents `{"v":1,"error":"<code>","detail":null}` and `--list --json`; extended by **2026-10-31-exit-cause-code-catalogue** (`revive --json`'s documents and its codes; the catch site's `internal-error` document; `run`, `revive`'s start, `mcp` and `hook` silent at the catch site) and **2026-11-01-unix-endpoint-and-home-hardening** (`socket-dir-refused`, the run/revive socket-directory pair, confirmed at 2026-11-06-version-done-check). These fix `contract/viola-revive-json-codes/*`, `contract/revive-json-refusal-code/*`, `contract/cli-catch-site/*` and `decision/no-json-after-child-held-terminal`; a `pump_child` error prints no document — a trap if the seam moves error mapping across a crate boundary.

@history_item n=20 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — `viola_core::is_code_word` screens a peer's reply in both clients, `reply_of` (`src/cmd/client.rs`) and `of_reply` (`crates/viola-mcp/src/result.rs`); `viola_channel::sanitised_fault` closes exit 20's detail on CLI and MCP; exit 2's fixed stderr lines; `--json` failures witnessed clean by `tests/cli_error_bodies.rs` (guard of `decision/json-failure-documents-clean`). `viola-mcp` is a seam consumer; its result screening and the guard test must stay untouched.

@history_item n=21 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — `~ contract/cli-exit-codes/2`: `run` and `revive` refuse a pair after `--` with the fixed `PAIR_AFTER_DASHES` line, exit 2, no document. Launch arguments become a contract method; this parse precedes the child and must keep its line and exit.

@history_item n=22 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** — `viola mcp` is a hidden verb (`#[command(hide = true)]`), run by the plugin, in no `--help` row (`decision/mcp-hidden-verb`). The MCP server is a seam consumer; it keeps no human surface and only MCP frames on stdout.

@history_item n=23 marker=2026-10-17-optional-plugin-install
**2026-10-17-optional-plugin-install** — `viola plugin install`'s four stdout lines naming `claude plugin marketplace add` / `claude plugin install viola@viola` and its exit-21 home-state pair (`contract/cli-verb-output/plugin-install`, `contract/cli-strict-modes-refusal/plugin-install`); wording ratified at 2026-10-20-t06-58-31-wrap. The optional plugin is a contract method, but the plugin dir stays Claude-only behind the adapter — these Claude-naming lines are the Claude adapter's and stay byte for byte.

@history_item n=24 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — `up`'s output, nine closed outcome words, line order, `--dry-run`, not-live hint, boot-time-unread pair, `decision/list-is-the-board`'s `up` clause; all ratified at 2026-11-27T19-07-11Z-wrap; `not-taken` narrowed by **2026-11-29-console-floor-keys-and-a-named-up**. `up` is one of the five seam consumers (spawns via revive's start); its words must not move.

@history_item n=25 marker=2026-11-29-session-workspace-restored-by-up
**2026-11-29-session-workspace-restored-by-up** — `~ contract/placement-word/unplaced`, `~ contract/origin-word/agent`, `~ contract/origin-word/cli`: a start's own window read carries origin `agent` under a parsed own `VIOLA_NAME`, else `cli`; ratified at 2026-11-30T17-16-05Z-wrap. The environment the start reads and strips is a contract method (environment strip); `VIOLA_NAME` handling must keep these words.

@history_item n=26 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — `adopt` starts through `run`'s start and pumps its child silently: `decision/run-prints-nothing-while-wrapped`, `contract/viola-run-output/child-started`, `decision/start-refusals-show-no-path-or-pid`, `contract/cli-start-refusal/fixed-message`, `decision/silent-catch-sites`, `contract/cli-catch-site/silent-verbs`, `decision/no-json-after-child-held-terminal` all gained `adopt`; session-live pair ratified at 2026-11-25T00-52-39Z-wrap. `adopt` shares the start the seam reshapes, though the scope names only run/hook/revive/up/MCP — it must be carried along.

@history_item n=27 marker=2026-11-24-adopt-s-resume-folder
**2026-11-24-adopt-s-resume-folder** — `adopt`'s not-resumed end writes its fixed pair or `--json` document after the child released the terminal, the one named exception to `decision/no-json-after-child-held-terminal` and `contract/viola-run-output/child-started`; ratified at 2026-11-27T19-07-11Z-wrap. Resume detection is agent-specific; a trap if the resume method's result changes how this end is reached.

@history_item n=28 marker=2026-11-30-version-done-check
**2026-11-30-version-done-check** — `contract/log-detail-codes/socket-dir-refused` now names `adopt`'s start beside `run`'s and `revive`'s, and nine frame verbs with `switch`. The latest edit to a picked row; the seam must keep these log codes written at the same start sites.

@history_item n=29 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — `~ contract/cli-exit-codes/13`: exit 13 gains `dialog-pending`, `no-session`, `child-not-ended`, `resume-failed` (ratified at 2026-11-27T19-07-11Z-wrap). `switch` restarts a child with resume arguments; those details depend on the resume path the contract absorbs.

@history_item n=30 marker=2026-10-08-first-live-test-and-self-drive
**2026-10-08-first-live-test-and-self-drive** — the `input-not-ready` hint wording (`contract/refusal-hints/not-delivered-input-not-ready`), the founder's. Readiness mode is a contract method; the refusal it yields keeps this hint.

@history_item n=31 marker=2026-11-13-rows-proposal-rule-work
**2026-11-13-rows-proposal-rule-work** — `~ contract/refusal-hints/refusal-line`: `send` and `answer` print the same hint for the same reason or detail, an opaque or absent `not-delivered` detail prints none. A cross-verb invariant the seam must not split when hint keys move.

@history_item n=32 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** — `~ decision/fixed-phraseology-vocabulary` (no `budget-paused`), `~ decision/no-hint-names-viola-release`, `~ contract/cli-exit-codes/10-14` (11 retired, never reused). Retired words the adapter must not revive.

@history_item n=33 marker=2026-10-04-wait-and-last
**2026-10-04-wait-and-last** — `wait`'s `session-end` line takes the event form, `dialog unknown` for an event with no `dialog_id`; with **2026-10-19-dialog-hold-for-the-driver** (`dialog-expired` takes the dialog form, its record carrying `dialog_id`) these fix `contract/viola-wait-output/event-form` / `dialog-form`. Event kinds come from hook parsing behind the adapter; their kinds and `dialog_id` must come out the same.

@history_item n=34 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** — the colour layer: `NO_COLOR` present (empty included) disables colour, width from `viola_pty::host_size()`; with the rows `contract/cli-colour-decision-order/*` (run, hook, mcp print no SGR). No seam crate may add output styling or a terminal read outside the SGR module.

@history_item n=35 marker=2026-11-28-console-actions
**2026-11-28-console-actions** — `~ decision/list-is-the-board`: `console` acts on its selected strip only through the CLI verbs it runs as children (ratified at 2026-11-30T17-16-05Z-wrap). The latest form of a picked row; the console stays a consumer of the verbs, not of the adapter.

@history_item n=36 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** (`~ contract/cli-exit-codes/1`) — row 1's latest form: fixed `unable:` refusals of `run`, `revive`, `open`, `focus`, `verify`, `--json` only for revive's shared-start, open's and focus's refusals and the catch site; ratified at 2026-11-24T17-14-08Z-wrap. Moving run/revive start code must not give `run` a `--json` document.

@history_item n=37 marker=2026-11-12T03-23-49-rows
**2026-11-12T03-23-49-rows** — the masters became rows, a master holding what a planner must respect and the code the rest. The scope forbids amending masters in the phase; the seam's crate graph, deny and fake-agent rows go to the wrap's expected amendments in this row form.
