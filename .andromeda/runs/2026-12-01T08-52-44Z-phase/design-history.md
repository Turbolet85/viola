@history_item n=1 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — (the catch site's `internal-error` document, amd-db4gplsy) first wrote that `run`, `revive`'s start, `mcp` and `hook` stay silent at the catch site, under `--json` too: the origin of decision/silent-catch-sites and contract/cli-catch-site/silent-verbs. The new fail-open arm for an unanswered `hook.event` request has to stay inside this silence (no document, no stderr line), even when the wait for the reply errors.

@history_item n=2 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — (how a frame verb reads no endpoint and a lost call, amd-nhh7jcfw) set the precedent: a failed connect is `instance-dead`, and a wrapper lost with the call open is `endpoint-lost`. The hook's new wait has the same two outcomes (no wrapper, wrapper gone or silent before the reply). The new closed fail-open detail word should be weighed against this existing vocabulary and not collide with it.

@history_item n=3 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — (amd-go4loibi, amd-btv6wzpv) extended decision/silent-catch-sites and contract/cli-catch-site/silent-verbs to `adopt`. These are the latest wording of both picked twin rows, which keep `hook` silent. This chunk changes neither row: the hook stays exit 0 with no stream byte.

@history_item n=4 marker=2026-11-12T03-23-49-rows
**2026-11-12T03-23-49-rows** — turned the masters into rows. This is where the hook's own rows came from: contract/hook-verb/exit-code (`hook` always exits 0), contract/hook-verb/stderr, and contract/cli-colour-decision-order/viola-hook (no colour, glyph or SGR, never stderr). The new wait and its past-deadline arm must keep all three byte-exact, because no amendment has ever loosened them.

@history_item n=5 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — (exit 2's fixed stderr lines, amd-k65k5y2q) restated exit 2 as clap usage text "never produced by `viola hook`", with fixed stderr lines and no `--json` document. This confirms the hook has no exit other than 0. A reply-wait failure must not surface as a usage, fault or exit-2 path.

@history_item n=6 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — (exit 20's closed detail and the fixed `wrapper fault` message, amd-eohruztr) shaped decision/no-hint-for-faults: a fault's human line holds the code only and further detail goes to `diagnostics/`. If the wrapper answers a `hook.event` request with an error instead of `null`, the hook must not print it. Any detail goes only to its delivery or `hook-decision` line, as the closed fail-open word.

@history_item n=7 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — (the code word and the screen on a peer's reply, amd-owfr5fvz) made both clients screen a peer's `refusal` and `detail` through `viola_core::is_code_word`. The hook now reads a reply crossing back from the wrapper (the boundary widening the operator approved), so whatever it records from that reply should pass the same screen. The new detail must be a closed code word, never peer text (decision/no-internals-in-errors).

@history_item n=8 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — (`unknown`'s detail, amd-ngs74kgp) gave decision/no-hint-for-faults part of its why: `unknown`'s detail is a code word or nothing, so a hint would have to guess. It supports a fail-open word that is closed and carries no free text.

@history_item n=9 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** — (the wrapper's silent drop of a refused peer, amd-fx4wprsg) is the source of contract/wrapper-socket/refused-peer: a refused peer is dropped before any frame and the client reads end-of-file. Once the hook waits for a reply, a refused hook meets EOF rather than a `null`. That must land on the fail-open arm (exit 0, no byte, closed detail), not on a hang or a fault.

@history_item n=10 marker=2026-11-15-api-error-turn-end
**2026-11-15-api-error-turn-end** — added decision/api-error-turn-end-shown-as-turn-end. Its later amendments, `2026-11-16-granular-api-error-cause` (one closed cause word of nine in `--json` and MCP `wait` data), and the ratifications `2026-11-17T05-21-35Z-wrap` and `2026-11-27T19-07-11Z-wrap`, all stand. The turn-end causes come in by the hook events whose order this chunk mends. The order witness `hook_stop_failure_names_the_cause_of_each_cli_error_word` reads these causes, and the row's `idle` / `turn-ended` display depends on the order of the appends.

@history_item n=11 marker=2026-11-16-granular-api-error-cause
**2026-11-16-granular-api-error-cause** — widened decision/api-error-turn-end-shown-as-turn-end from the one word `api-error` to a closed set of nine cause words reaching `--json` and MCP `wait`. That cause set is what the order witness (tests/hook_events.rs) iterates, and once two causes landed swapped. The chunk must not change which word lands, only the order of the appends.

@history_item n=12 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** — added decision/permission-request-question-held: a question first raised by a PermissionRequest is held as a pending dialog for `viola answer`. That runs on the `hook.dialog` path, which already waits for the wrapper and is out of scope here but read for what it shares. The new `hook.event` request should follow its wait and deadline pattern without changing the hold.

@history_item n=13 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** — made `mcp` a hidden verb, the basis of decision/mcp-hidden-verb. That row also gives `hook` no human design surface. The new fail-open detail is a log or diagnostic word, not human output, so it needs no hint or help row.

@history_item n=14 marker=2026-11-30-version-done-check
**2026-11-30-version-done-check** — recounted the frame-writing verbs as nine (`switch` added) in contract/refusal-hints/server-verify and the log-detail-code rows `socket-dir-refused` and `server-verify-failed`. Trap: `hook` is in none of these closed verb lists. If waiting for the reply ever routes the hook through the CLI client's server-verify or socket-dir checks, those counts and lists move, and that is a further widening to ask about, not a silent edit.

@history_item n=15 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** — (amd-nodoguut) gave contract/cli-exit-codes/1 its current wording: internal error or the fixed `unable:` refusals of `run`, `revive`, `open`, `focus`, `verify`. `hook` is outside exit 1 entirely, and the past-deadline arm must keep it out by staying at exit 0 (contract/cli-exit-codes/0, contract/hook-verb/exit-code).

@history_item n=16 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — (the Windows VT enable retired from the colour rules, amd-q5giruei) removed rung 7 from the CLI colour decision order. contract/cli-colour-decision-order/viola-hook, the hook's third match, remains, and the target is Linux only. The hook's wait needs no OS arm.
