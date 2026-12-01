@history_item n=1 marker=2026-10-04-wait-and-last
**2026-10-04-wait-and-last** — fixed the `viola wait` / `viola last` lines as built: every non-dialog kind takes the `turn-ended` form, a dialog event with no dialog_id reads `dialog unknown`, plus one `--json` document. Moving hook parsing behind the seam must keep the normalised event kinds feeding these exact lines (contract/viola-wait-output/turn-ended, contract/viola-wait-output/dialog-unknown, contract/cli-verbs/wait).

@history_item n=2 marker=2026-10-04-dialog-answers-by-dialog-id
**2026-10-04-dialog-answers-by-dialog-id** — added `viola answer` to the cli catch site. This is the origin of the answer verb whose dialog hold, mapping and answer body (`src/run/dialog.rs`) now move behind the contract; its output (contract/viola-answer-output/answered, unknown-dialog) must stay byte-identical.

@history_item n=3 marker=2026-10-06-local-command-send-outcomes
**2026-10-06-local-command-send-outcomes** — the read-back line got a second trigger: `/clear` on a verified CLI is confirmed by its new-session post-condition (a session-start with cause clear and a new id). This is the first post-condition the send-confirmation seam must carry unchanged (contract/viola-send-output/read-back-clear). It also kept the rule that refusal rungs apply to a listed command as to any text.

@history_item n=4 marker=2026-10-08-first-live-test-and-self-drive
**2026-10-08-first-live-test-and-self-drive** — the `input-not-ready` hint reads `hint: <name> was not ready for input; send again, and if it repeats a human must look at the session` (the founder's wording). The readiness predicate moving behind the seam must still produce this detail and hint (contract/viola-send-output/input-not-ready-hint).

@history_item n=5 marker=2026-10-09-epoch-3-cleanup
**2026-10-09-epoch-3-cleanup** — `viola send` refuses `control-character` and `empty-text` itself before any frame (exit 13, `[/ ] unable`), and the wrapper repeats the same two refusals for a frame sent straight to it. The send-gating split between client and wrapper must keep both sides (decision/wrapper-repeats-send-refusals, contract/viola-send-output/unable).

@history_item n=6 marker=2026-10-11-the-board-viola-list
**2026-10-11-the-board-viola-list** — `viola list` as built: one stdout write, fixed widths, `escape_row` covering DEL and C1, `DIALOG unknown` cells, and the exit-21 / catch-site refusals of list. This is the board the live-session listing's neutral row type feeds (contract/cli-verbs/list, contract/viola-list-board/dialog-unknown, decision/board-row-escaping).

@history_item n=7 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — added the one `claude agents --json` read after the board read, joined by child pid or session id (STATUS idle/busy, else unknown), and the `-- UNWRAPPED - READ-ONLY --` rack sorted by name with the escaped sessionId and `n/a` cells. A failed, oversize or malformed read prints the board as with no claude. It also added revive's `session-live` check (one agents read, skipped under `--fork`, a failed read passes) and verify's `agents-join` ledger row. These are exactly the listing behaviours that must survive the neutral row type (contract/viola-list-board/status-join, unwrapped-rack, agents-read-failure, contract/viola-list/unwrapped-separator, contract/viola-revive/session-live-check, contract/viola-revive-refusals/session-open-elsewhere, contract/viola-revive-json/session-live).

@history_item n=8 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** — styled `viola list` on a TTY and cut an over-wide unwrapped NAME to its column with `...`, never inside an escape, with the width from `host_size()`. The unwrapped NAME derived from the agents row keeps this cut whatever row type carries it.

@history_item n=9 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** — `viola mcp` is a hidden verb whose tools are the CLI verbs' `--json` documents less `v`; a refusal is `isError: true` with `refused: <code>`, and no tool names release, pause, link or unlink. "No human surface" stays true for `viola hook` and `viola mcp`. Part 1 moved MCP behind the seam; this chunk's send, wait, answer and list paths feed those tools (contract/mcp-tools/*, contract/mcp-tool-results/*, decision/no-banner).

@history_item n=10 marker=2026-10-18-compact-post-condition-ledger-row
**2026-10-18-compact-post-condition-ledger-row** — `/compact` is read back by a session-start of cause compact with the session's own id inside its own 40 s window, else `not-delivered` / `no-prompt-submitted`. This is a send post-condition the contract must carry unchanged (contract/viola-send-output/read-back-compact).

@history_item n=11 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** — the wrapper records an expired hold as `dialog-expired` `{dialog_id, dialog_kind}`, which wakes `wait` with `dialog-expired  <name>  dialog <id>  cursor <n>`. Every kind without a dialog_id takes the turn-ended form. The dialog hold moving behind the seam must keep this record and line (contract/viola-wait-output/dialog-expired).

@history_item n=12 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** — scoped the not-running exit-21 hint to the not-running cause and added the server-verify cause for the frame verbs, `send` keeping its `[/ ] unable` mirror. This is the hint table behind contract/frame-verb-hints/instance-not-running and contract/cli-refusals/instance-unreachable, which the send path must not disturb.

@history_item n=13 marker=2026-10-26-explicit-session-links
**2026-10-26-explicit-session-links** — the not-running exit-21 hint extends to link and unlink, and the frame verbs go to eight. Precedent for the verb list in contract/frame-verb-hints/instance-not-running and contract/frame-verbs/strict-modes-refused.

@history_item n=14 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** — the frame verbs (`send` after its text read, `wait`, `last`, `answer`, …) run the instance's strict-modes check first, exit 21 before any role file or log opens, with the state-files pair. Trap: opening a role file narrows the home, so the check order matters. Any reordering in send/answer while routing through the contract must keep it (contract/frame-verbs/strict-modes-refused).

@history_item n=15 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — a peer reply's refusal that is no code word reads `unknown`, and a non-code-word detail reads as none, so `unknown` carries a code word or nothing and takes no hint. Send and answer outcome mapping through the contract must keep this screening (contract/cli-exit-codes/14, decision/hint-for-every-cause).

@history_item n=16 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — exit 21's `--json` document carries its cause in `detail` (`strict-modes-failed`, `instance-dead`, `unwrapped-name`, `endpoint-lost`, `server-verify-failed`, …) and the catch site prints an `internal-error` document under `--json`. These are the refusal shapes the MCP results and the send/wait/answer `--json` keep (contract/frame-verbs/strict-modes-refused, contract/cli-exit-codes/21).

@history_item n=17 marker=2026-10-16T14-58-10-wrap
**2026-10-16T14-58-10-wrap** — cut Surface: web-spa to a stub, leaving the cli surface alone. This is the root of absence/web-surface in the plan's absences; nothing in this chunk may add a page.

@history_item n=18 marker=2026-11-08T20-32-52-wrap
**2026-11-08T20-32-52-wrap** — version census 0.2.0: no web surface, viola renders no page, and the terminal fleet console takes its own surface. This is the standing absence/web-surface and the console area this chunk's console agents read sits in.

@history_item n=19 marker=2026-11-12T03-23-49-rows
**2026-11-12T03-23-49-rows** — the master became rows, each verified against the code, with the code holding the rest. Every picked row's wording dates from here, so a seam move that changes no behaviour should leave all rows standing, as the scope's "no master amended" boundary requires.

@history_item n=20 marker=2026-11-13-rows-proposal-rule-work
**2026-11-13-rows-proposal-rule-work** — added contract/viola-answer-output/not-delivered-hints: answer carries the send hints for `control-character`, `empty-text`, `input-not-ready`, `no-prompt-submitted` and `turn-running`. This shared hint table spans send and answer and must survive the dialog/send split behind the contract.

@history_item n=21 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** (1 of 2) — retired exit 11 (`budget-paused`, never reused) and made an older wrapper's `budget-paused` reply read as `unknown` (14). The send unable row lost 11. The send outcome mapping behind the seam must keep this legacy read (contract/cli-exit-codes/11, contract/cli-exit-codes/14, contract/viola-send-output/unable).

@history_item n=22 marker=2026-11-16-send-confirmation
**2026-11-16-send-confirmation** — widened the read-back match to the typed text less a trailing run of space, TAB, CR and LF; any leading or inner difference leaves the send unconfirmed. This is the confirmation rule the contract's delivery-confirmation method must carry exactly (contract/viola-send-output/read-back).

@history_item n=23 marker=2026-11-16T06-05-33-wrap
**2026-11-16T06-05-33-wrap** — the founder ratified the trailing-only tolerance. A leading trim waits on the live reading carried by «Standing live rig with a screen model». Trap: do not widen the match while moving it behind the seam.

@history_item n=24 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** — the local-command list grew to six by name (/cost and /usage unconfirmable). `/mcp` is confirmed by a new stdout tag in the transcript, read from its end as it stood before the send, and is unconfirmable when no readable transcript was declared. The local-command list and post-conditions are named in scope as moving behind the contract (contract/viola-send-output/read-back-mcp, unconfirmable).

@history_item n=25 marker=2026-11-19-context-as-a-local-command
**2026-11-19-context-as-a-local-command** — `/context` became a listed local command, read back by its stdout tag and unconfirmable on an unverified CLI or before its transcript exists. This is the latest extension of the local-command register the seam carries (contract/viola-send-output/read-back-context, unconfirmable).

@history_item n=26 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** — added the paste-cut hint `hint: <name> did not take the whole text in time; a human must look at the session before the next send` on its own struck mirror line. This is a send outcome the send path behind the contract must still produce (contract/viola-send-output/paste-cut-hint).

@history_item n=27 marker=2026-11-22-epoch-4-cleanup
**2026-11-22-epoch-4-cleanup** — lifted the provisional clause from the paste-cut hint row; the built words stand unchanged (contract/viola-send-output/paste-cut-hint).

@history_item n=28 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** — added decision/permission-request-question-answerable: a question first raised by PermissionRequest with no matching armed dialog is a held dialog that `viola answer` and the MCP answer tool answer, except on a human key, an expired hold or an unverified CLI. It also ratified the paste-cut hint. This hook-to-dialog rule spans exactly the hook parsing and dialog hold this chunk moves behind the contract.

@history_item n=29 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** — the board keeps its own name order drawn as a tree (children indented under parents), and the MCP list tool's result carries the held links as data while no tool names the wheel or handoff verbs. The listing and list tool reached through the contract must keep both (decision/board-ordered-by-name, decision/mcp-hides-wheel-and-handoff-verbs).

@history_item n=30 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** — ratified the delegate's PROVISIONAL words of 2026-11-22-lineage-registry (1 of 2), decision/mcp-hides-wheel-and-handoff-verbs among them. The row now stands on the operator's word.

@history_item n=31 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** — contract/cli-exit-codes/21 names `viola focus` among the strict-modes refusals printing the fixed state pair. This is the current wording of the exit-21 row the frame verbs keep.

@history_item n=32 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (2 of 2) — contract/cli-exit-codes/21 gained the board refusal of `viola up`. This is the latest wording of the exit-21 row, which also names `viola list`'s fixed pair.

@history_item n=33 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** (1 of 2) — added `switch` to contract/frame-verbs/strict-modes-refused. Part 1 of the seam moved the switch row. The frame-verb list this chunk's send/wait/answer share is the one that row states.

@history_item n=34 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (Surface: console, 1 row) — added decision/console-agents-read-off-loop: the console reads the claude agents list on its own thread at most every 5 s, off its drawing and key loop. The failed read's empty list stands in the a11y plan. The live-session listing moved behind the contract also feeds this reader, which must keep its cadence and thread.

@history_item n=35 marker=2026-11-30T17-16-05Z-wrap
**2026-11-30T17-16-05Z-wrap** (ratified amd-neeoddwx) — the operator ratified decision/console-agents-read-off-loop, so it stands on his own word, with no PROVISIONAL mark left on the console area this chunk's listing reaches.
