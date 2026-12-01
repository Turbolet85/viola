@history_item n=1 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** — `viola mcp` made a hidden verb with no help row; the entry keeps the layout's "no human surface" true for the hidden verbs. That clause is decision/no-banner's (`viola hook` and `viola mcp` have no human surface), so the hook's new fail-open arm must stay silent: no stdout or stderr byte, nothing for the layout to show.

@history_item n=2 marker=2026-10-04-wait-and-last
**2026-10-04-wait-and-last** — added the exit-21 pair `unable  <name>  instance-unreachable` + `hint:` and made every `cli` verb print `error: internal error` once from the one catch site. This is the origin of contract/cli-refusals/instance-unreachable and contract/cli-internal-error/human. The hook is not a `cli` catch-site verb and fails open instead, and nothing in this chunk should route it there.

@history_item n=3 marker=2026-10-04-dialog-answers-by-dialog-id
**2026-10-04-dialog-answers-by-dialog-id** — added `answer` to the catch-site verbs (internal error, no hint). It shows the pattern: a verb joins the internal-error list only when it exits 1 through the shared catch site. The hook does not, and its new detail word is a fail-open word, not a refusal.

@history_item n=4 marker=2026-10-04-the-wheel
**2026-10-04-the-wheel** — `pause` / `release` joined the internal-error catch site on any unexpected reply. It is a precedent for how an unexpected wrapper reply is handled on the CLI side. The hook's awaited `hook.event` reply must fail open, not take this route.

@history_item n=5 marker=2026-10-09-epoch-3-cleanup
**2026-10-09-epoch-3-cleanup** — `viola send`'s client-side `not-delivered` refusals (exit 13), the meaning behind contract/cli-exit-codes/13. The hook's unanswered request is not a `not-delivered` refusal: it exits 0 under the fail-open floor and maps to no CLI exit code.

@history_item n=6 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** — added the server-check cause to exit 21: no frame is written on a mismatch, and the exit carries its own hint (contract/frame-verb-hints/server-verify-failed). The hook connects to the same wrapper channel. If its request path passes through the verified `connect`, a refusal there must still fail open with no stream byte, never print the frame verbs' hint.

@history_item n=7 marker=2026-10-26-explicit-session-links
**2026-10-26-explicit-session-links** (the exit-21 `unable` lines, the server check and the catch site; the result lines; the strict-modes refusal of the driven instance) — `link` / `unlink` joined the exit-21 hints and the server check (six to eight frame verbs), and a wrapper error became the wrapper-fault line, exit 20 (contract/cli-exit-codes/20). The strict-modes check was placed before any role file or log opens. Trap recorded there: opening a role file narrows the home to 0700, so a check placed after `client::start` passes a widened home. The frame-verb list in contract/frame-verbs/strict-modes-refused grew from this entry, and the hook is not on it.

@history_item n=8 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (the six frame verbs' exit-21 instance pair) — `client::refuse_untrusted` runs the strict-modes check first in the frame verbs, which print the state-files pair, exit 21, no log line. This is the origin of contract/frame-verbs/strict-modes-refused and the fixed-state-pair exception of contract/cli-exit-codes/21. A refused check writes no line, by the founder's answer.

@history_item n=9 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — the `unknown` refusal's detail is a code word or nothing, and `unknown`, `wrapper fault` and `internal error` take no hint. This is decision/hint-for-every-cause's exception list and contract/cli-exit-codes/14. A peer reply is screened to code words, which is a precedent for a closed detail word on the hook's new fail-open arm.

@history_item n=10 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (exit 21's document carries its cause in `detail`; the `cli` catch site's `internal-error` document; the unwrapped-name and endpoint-lost hints) — retired `detail:null` for one closed cause word per exit-21 cause. This created the contract/instance-unreachable-detail/* set and the not-wrapped and wrapper-went-away hints (contract/frame-verb-hints/not-wrapped, contract/frame-verb-hints/wrapper-went-away). It is the precedent for adding a new closed detail word: a widening shown to and ruled by the founder. The endpoint-lost cause ("wrapper went away during the call") is the CLI's own reading of a wrapper lost mid-request, the case a waiting hook now meets and must turn into a fail-open word, not exit 21.

@history_item n=11 marker=2026-11-01-t02-46-44-wrap
**2026-11-01-t02-46-44-wrap** — the founder's word ratified the provisional records of 2026-10-31-exit-cause-code-catalogue (Q2, Q3, the P5 word, the halt). As a result, the exit-21 detail words and hints this chunk sits beside stand ratified.

@history_item n=12 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (the socket-directory refusal of the starts; `server-verify-failed` reaches macOS; exit 21's sixth cause `socket-dir-refused`) — `check_endpoint_dir` went into the CLI's `connect`, a refusal reads `socket-dir-refused`, and every exit-21 cause has its own hint. This is the source of contract/instance-unreachable-detail/socket-dir-refused and contract/frame-verb-hints/socket-dir-refused. A hook connecting through the same `connect` meets these refusals and must fail open.

@history_item n=13 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the server-check hint without its OS scope) — the server-check sentence is unscoped on the Linux-only target, and the macOS carve-out is retired. contract/frame-verb-hints/server-verify-failed reads as one Linux behaviour, with no per-OS arm to keep.

@history_item n=14 marker=2026-11-08T20-32-52-wrap
**2026-11-08T20-32-52-wrap** — dropped the «on Unix» qualifiers from the socket-directory refusals and stated absence/web-surface (viola renders no page). The picked absence row and the unqualified socket-dir hint come from it.

@history_item n=15 marker=2026-11-12T03-23-49-rows
**2026-11-12T03-23-49-rows** — the master became rows, each verified against the code, with no row for what the code alone holds. Any change this chunk lands to an exit or refusal row goes in as a `~` / `+` row operation at wrap, never as a body edit. The hook's fail-open detail word is a cli-surface row only if a planner must respect it.

@history_item n=16 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** (1 of 2) — set contract/cli-exit-codes/14 to «`unknown`; an older wrapper's `budget-paused` reply also reads as `unknown`» and retired exit 11 as never reused. It is a precedent for reading an unrecognised wrapper reply as a fixed word, and for how a retired code stays out of the exit map.

@history_item n=17 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** (the 3 rows; the ratification of F-A and F-B) — contract/cli-exit-codes/21 gained `viola focus` among the strict-modes fixed-state-pair verbs, later ratified. This is one of the row's two latest rewordings, and any further change to that row extends this list.

@history_item n=18 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (2 of 2) — contract/cli-exit-codes/21 gained the board refusal of `viola up`, giving the row's present wording. Ratified at 2026-11-27T19-07-11Z-wrap.

@history_item n=19 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — removed contract/cli-catch-site/internal-error in favour of contract/cli-internal-error/human and contract/cli-internal-error/json, because a silent start role (adopt) sits outside the catch site. It is a precedent: a silent role like the hook is named outside the catch site's internal-error promise, not added to it.

@history_item n=20 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** (1 of 2) — contract/frame-verbs/strict-modes-refused gained `switch`, giving its present verb list. Ratified at 2026-11-27T19-07-11Z-wrap. The hook is not a frame verb and keeps no strict-modes exit 21.

@history_item n=21 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** — ratified the delegate words of 2026-11-24-viola-up and 2026-11-24-switching-a-session-s-model-and-effort, among others. contract/cli-exit-codes/21 and contract/frame-verbs/strict-modes-refused now stand on the operator's word.

@history_item n=22 marker=2026-12-01-agent-selection-and-kind
**2026-12-01-agent-selection-and-kind** — the chunk just before this one, which placed it, amended only contract/cli-verbs/open and contract/cli-verbs/run for `--agent`, with no layout row for `viola hook`'s `--agent`. That confirms the hook still has no human-surface row, so this chunk's new fail-open word is expected in the wire / obs / test rows, not in layouts, unless a planner must respect it.
