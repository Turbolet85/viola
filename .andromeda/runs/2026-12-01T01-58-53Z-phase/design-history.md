@history_item n=1 marker=2026-10-04-wait-and-last
**2026-10-04-wait-and-last** — cli pattern 3 gained the `session-end` result line (every non-dialog kind takes the `turn-ended` form) and `dialog unknown` for an event with no `dialog_id`. Those are the forms contract/viola-wait-output/event-form and dialog-form hold. When hook events move behind the seam, the normalised kinds and `dialog_id` that `wait` prints must come out byte for byte the same.

@history_item n=2 marker=2026-10-05-dialog-rows-and-re-probe
**2026-10-05-dialog-rows-and-re-probe** — landed the four dialog ledger rows (`question-answer`, `plan-approve-revise`, `question-notes`, `dialog-concurrency`). These are relied rows behind contract/cli-verification/verified that gate dialog answering. Per the scope, the ledger rows stay compiled in the Claude adapter while the dialog hold and answer move behind the contract.

@history_item n=3 marker=2026-10-06-local-command-and-paste-framing-rows
**2026-10-06-local-command-and-paste-framing-rows** — landed the framing ledger rows `long-paste-wrapper`, `tag-escaping` and `local-command-clear`. These are relied rows that the send echo/classify path and the `/clear` readback rest on. They stay in the adapter as screen and ledger facts, and the seam must not change their verdicts.

@history_item n=4 marker=2026-10-06-local-command-send-outcomes
**2026-10-06-local-command-send-outcomes** — the readback box now fills on `/clear`'s measured post-condition (a `session-start` of cause `clear`) as well as on the matching `prompt-submitted`, and adds no new word. This is the origin of contract/send-readback/clear and decision/no-optimistic-send-confirmation's "or the command's post-condition". The post-conditions this chunk routes through the contract must keep that trigger.

@history_item n=5 marker=2026-10-08-first-live-test-and-self-drive
**2026-10-08-first-live-test-and-self-drive** — the `input-not-ready` hint was reworded to the founder's text, because no cause of that refusal has a turn running. It is the literal contract/refusal-hints/not-delivered-input-not-ready holds. It is tied to the pre-send readiness predicate in `src/run/gate.rs`, which this chunk moves behind the seam.

@history_item n=6 marker=2026-10-09-epoch-3-cleanup
**2026-10-09-epoch-3-cleanup** — added the `empty-text` refusal detail, its hint (founder's wording) and its place in exit 13's detail list. These are contract/refusal-hints/not-delivered-empty-text and contract/cli-exit-codes/13. The send classify path that raises it moves behind the contract unchanged.

@history_item n=7 marker=2026-10-11-the-board-viola-list
**2026-10-11-the-board-viola-list** — the board as built: wrapped rows only, STATUS always `unknown`, rows escaping every control as `\xHH`, WHEEL padded to 23, and bare nonzero skip counts in key order. This is the base `src/cmd/list.rs` was built on, behind contract/viola-list-board/skip-counts and decision/list-rows-escape-all-controls.

@history_item n=8 marker=2026-10-13-t06-38-35-wrap
**2026-10-13-t06-38-35-wrap** — the founder confirmed the board's forms (bare skip counts, the empty board's lines, WHEEL 23) as his own wording. contract/viola-list-board/skip-counts and contract/viola-list-table/empty are therefore founder-ruled. A neutral listing row type must not move them.

@history_item n=9 marker=2026-10-14-resume-and-compact-ledger-rows
**2026-10-14-resume-and-compact-ledger-rows** — pattern 2's `[  ] unconfirmable … local command, no measured post-condition` was stated to cover `/compact` unchanged. That is the precedent of contract/viola-send-mirror/unconfirmable, which the local-command list reached through the contract must still produce.

@history_item n=10 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — the unwrapped rack was built. A wrapped row joined to a `claude agents --json` row reads STATUS `idle`/`busy`, otherwise `unknown`. The `-- UNWRAPPED - READ-ONLY --` separator and the unwrapped rows were added (NAME = `sessionId`, `n/a` cells). A failed, oversize or malformed read prints the board as with no `claude`. The `agents-join` ledger row was added. This entry is the source of contract/viola-list-board/status, unwrapped-row, unwrapped-separator and failed-agents-read, all of which the neutral listing row type in `src/run/agents.rs` / `src/cmd/list.rs` must keep exactly (join by child pid or agent session id).

@history_item n=11 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** — built the colour layer and width cut of `viola list`: the `DIALOG` word in the attention token, a stale row dimmed end to end, and an unwrapped NAME cut to the width less 65. This is the as-built behaviour of decision/stale-strip-dimmed-not-deleted and decision/dialog-pending-cocked-strip on the CLI, and the listing seam must not disturb it.

@history_item n=12 marker=2026-10-18-compact-post-condition-ledger-row
**2026-10-18-compact-post-condition-ledger-row** — on a verified CLI, `/compact` is read back by a `session-start` of cause `compact` carrying the session's own id; on an unverified CLI it stays `unconfirmable`. The `local-command-compact` ledger row was added. This is the source of contract/send-readback/compact, one of the post-conditions this chunk reaches through the contract.

@history_item n=13 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** — `dialog-expired` takes the dialog form (`<kind>  <name>  dialog <id>  cursor <n>`), because the expired hold's record carries `dialog_id`. This is part of contract/viola-wait-output/dialog-form. The dialog hold in `src/run/dialog.rs` moves behind the seam and must keep writing that record.

@history_item n=14 marker=2026-10-20-epoch-5-cleanup
**2026-10-20-epoch-5-cleanup** — the readback box's one place is the CLI mirror. The cocked strip keeps its slot and shows `DIALOG` plus the kind, amber on the CLI. This is the current wording of decision/readback-box and decision/dialog-pending-cocked-strip.

@history_item n=15 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — four changes bear on this chunk:
- Exit 2's fixed stderr lines: clap text "never from `viola hook`", plus `UNUSABLE_RESPONSE` for an oversize `answer` and `UNUSABLE_TEXT` for an unusable `send`, with no `--json` document. This is contract/cli-exit-codes/2.
- The code-word screen on a peer's `refusal`/`detail`.
- `unknown`'s detail is a code word or nothing.
- The `--json` failure witness `tests/cli_error_bodies.rs` (decision/json-failure-documents-clean).

The send and answer refusals routed through the contract must keep these shapes.

@history_item n=16 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — the catch site's `internal-error` document was added, and `run`, `revive`'s start, `mcp` and `hook` were named silent at the catch site, under `--json` too. This is the origin of decision/silent-catch-sites and contract/cli-catch-site/silent-verbs. The hook verb, reparsed through the contract, must stay silent: exit 0, no stderr (contract/hook-verb/exit-code, stderr).

@history_item n=17 marker=2026-11-08T20-32-52-wrap
**2026-11-08T20-32-52-wrap** (version census 0.2.0 — brand, surface and bans scoped to the CLI) — the readback box's one place is the CLI mirror, and Semantic Colors keeps only the CLI's status guards (refused send folded, `turn-ended`, nonzero `skipped`, bare strip, no-spinner `busy`). These are the guards behind decision/turn-ended-never-fills-readback, decision/skipped-count-stays-visible and decision/bare-strips-never-target.

@history_item n=18 marker=2026-11-13-rows-proposal-rule-work
**2026-11-13-rows-proposal-rule-work** — ~ contract/refusal-hints/refusal-line: `send` and `answer` print the same hint for the same reason or detail, and a `not-delivered` refusal with an opaque detail or none prints no hint. Moving send gating and dialog answers behind the contract must keep the two verbs' hints shared.

@history_item n=19 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** — the gate was removed, with these row changes:
- ~ decision/fixed-phraseology-vocabulary (`budget-paused` dropped)
- ~ contract/cli-exit-codes/10-14 (11 retired, never reused)
- ~ contract/viola-list-table/bay-line (skip counts only)
- − several budget rows

This is the current vocabulary, exit range and BAY line the send and list paths print. Exit 11 must not be reused.

@history_item n=20 marker=2026-11-15-api-error-turn-end
**2026-11-15-api-error-turn-end** — + decision/api-error-turn-end-shown-as-turn-end: an API-error turn end is a plain `turn-ended` with a closed `cause` word, never the error text. This is the hook payload mapping (StopFailure → turn-ended + cause) that this chunk moves into the Claude adapter. It bears directly on carried freight cry-q23354ui (`hook_stop_failure_names_the_cause_of_each_cli_error_word`).

@history_item n=21 marker=2026-11-16-granular-api-error-cause
**2026-11-16-granular-api-error-cause** — ~ decision/api-error-turn-end-shown-as-turn-end: the cause grew from `api-error` to a closed set of nine words in `--json` and MCP `wait` event data, with no human-output change. The hook parse behind the seam must keep the nine-word mapping. The cry-q23354ui test reads the causes one by one, and two were found swapped. The row promises the words, not their order.

@history_item n=22 marker=2026-11-17T05-21-35Z-wrap
**2026-11-17T05-21-35Z-wrap** — decision/api-error-turn-end-shown-as-turn-end went from provisional to standing on the founder's own word, and the delegate's confirm of the nine-word cause was ratified. The row is ruled, so a change to its behaviour is the operator's fork, not a technical one.

@history_item n=23 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** (ratified — 2026-11-15-api-error-turn-end, and 2026-11-24-switching-a-session-s-model-and-effort 1 of 2) — the operator ratified the API-error turn-end row and exit 13's four switch details (`dialog-pending`, `no-session`, `child-not-ended`, `resume-failed`). Both are standing rows this chunk must not move.

@history_item n=24 marker=2026-11-16-send-confirmation
**2026-11-16-send-confirmation** — ~ contract/send-readback/prompt: a match is the sent text, or the sent text with its trailing ASCII whitespace run removed. A leading trim does not match. This is the delivery-confirmation rule that `src/run/send/echo.rs` / `classify.rs` reach through the contract, and its matching must not change.

@history_item n=25 marker=2026-11-16T06-05-33-wrap
**2026-11-16T06-05-33-wrap** — the founder ratified contract/send-readback/prompt's trailing-only tolerance (provisional dropped). A leading trim waits on a live reading carried by «Standing live rig with a screen model». This is a constraint on the confirmation predicate moved behind the seam.

@history_item n=26 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** — ~ contract/send-readback/unconfirmable (the no-post-condition list `/remote-control`, `/cost`, `/usage`) and + contract/send-readback/mcp (stdout-echo confirmer on a verified CLI with a declared transcript). These define the local-command list and post-conditions that this chunk routes through the contract.

@history_item n=27 marker=2026-11-19-context-as-a-local-command
**2026-11-19-context-as-a-local-command** — + contract/send-readback/context; ~ contract/send-readback/unconfirmable (`/context` cases); ~ contract/cli-verification/verified and unverified-cli (a stamp must read every relied row `pass`). This completes the local-command post-condition set and the verified gate that send confirmation reads through the contract.

@history_item n=28 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** — ~ contract/cli-exit-codes/13 (+ `paste-cut`) and + contract/refusal-hints/not-delivered-paste-cut. These belong to the send path's refusal set that moves behind the seam.

@history_item n=29 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** — two changes:
- + decision/permission-request-question-held: a question first raised by a PermissionRequest is held for `viola answer`, and a human key, an expired hold or an unverified CLI leaves it to the human. This is the dialog hold and mapping in `src/run/dialog.rs` and the hook's PermissionRequest parse, both moved behind the contract.
- The paste-cut rows (exit 13 and the hint) were ratified.

@history_item n=30 marker=2026-11-22-epoch-4-cleanup
**2026-11-22-epoch-4-cleanup** — ~ contract/refusal-hints/not-delivered-paste-cut: the provisional clause was lifted, and the hint text stands as built.

@history_item n=31 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** — rows changed:
- ~ decision/list-six-fixed-columns and contract/viola-list/columns: six columns, captions and slot order fixed; the tree indent inside NAME; links in the `-- LINKS --` block.
- ~ contract/viola-list-table/row-order: each wrapped child drawn under its parent.
- ~ contract/viola-list-board/name-column-width.

`src/cmd/list.rs`, rewired to a neutral listing row, must keep these.

@history_item n=32 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — ~ contract/cli-exit-codes/2: `PAIR_AFTER_DASHES` was added beside `UNUSABLE_RESPONSE` / `UNUSABLE_TEXT`, and the row keeps "never from `viola hook`". This is the current exit-2 row the hook verb is bound by.

@history_item n=33 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — ~ contract/cli-exit-codes/13: `dialog-pending`, `no-session`, `child-not-ended` and `resume-failed` were added, so exit 13's closed `not-delivered` detail set is now eleven words. The switch verb is a frame verb. The send gating routed through the contract must keep that closed set.

@history_item n=34 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — ~ decision/silent-catch-sites and ~ contract/cli-catch-site/silent-verbs: `adopt` joins `run`, `revive`'s start, `mcp` and `hook` as silent at the catch site. This is the current list the hook verb sits in.
