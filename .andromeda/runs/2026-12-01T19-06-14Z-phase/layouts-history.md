@history_item n=1 marker=2026-12-01-agent-selection-and-kind
**2026-12-01-agent-selection-and-kind** — (amd-jh47xfjs, amd-k4dpt5jy) `~ contract/cli-verbs/run` now reads «--agent <AGENT> takes claude alone, the default», and `contract/cli-verbs/open`'s closed allowlist gained `--agent`. This is the direct precedent for `--agent` on the harness's boot. Only `claude` is accepted today, so a boot that names any other kind meets the same one-word allowlist. If the harness's `--agent` must echo the verb's words, any widening of the word set touches this row again.

@history_item n=2 marker=2026-12-01-launch-profile-per-adapter
**2026-12-01-launch-profile-per-adapter** — (amd-2n35b5z7) `~ contract/run-revive-start-json/internal-error`: when the start meets an adapter that declares no model and effort flags, it refuses with the existing `internal-error` (exit 1, one document, stderr empty) right after it resolves the program. The adapter declaration seam that boot-per-adapter extends is set here, and so is how a missing adapter capability shows on the cli: an existing code, no new word.

@history_item n=3 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — (amd-u7fc44ei) `~ contract/cli-verbs/run`, `~ contract/viola-run/start-output`, `~ contract/cli-verbs/revive`: on a verified CLI the start writes the claude trust record for an untrusted folder and adds no refusal, exit code, hint, `--json` code or terminal byte. The step depends on a verified (stamped) CLI. For an unstamped session, the trust write and its no-output promise need restating per adapter kind.

@history_item n=4 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — (amd-4cufnzt5; ratified by amd-qfze2g56 at 2026-11-22T17-29-41Z-wrap) `~ contract/viola-run/start-output`: before the child, only a key-on start's automatic verify line and verify's own output reach the terminal, and they are discarded under `revive --json`. This auto-stamp is what an unstamped session skips. The harness's readiness and status for an adapter that takes no `viola verify` stamp must not lean on this line or its output.

@history_item n=5 marker=2026-11-25-placing-without-moving-the-view
**2026-11-25-placing-without-moving-the-view** — (amd-vke7brhd; ratified by amd-7audx42w at 2026-11-27T19-07-11Z-wrap) `+ contract/viola-verify-refusals/untrusted-folder` (exit 1, code `untrusted-folder`, the fixed pair, no step line, no summary, no stamp) and `~ contract/viola-verify-output/failing-row`: a run whose first screen read trust or imports is a refusal, not a failing row, and writes no stamp. Both rows are picked. They set the paths that write no stamp, which an unstamped-session reading has to tell apart.

@history_item n=6 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — (amd-4bd6dbuu; ratified by amd-kxo2a4wf at 2026-11-27T19-07-11Z-wrap) `+ contract/run-revive-usage/pair-after-dashes`: a `--model` or `--effort` after the dashes is a usage refusal, exit 2, one fixed stderr line that echoes none of the caller's words. A harness boot that builds a `viola run … -- <agent>` line must keep the launch pair before the dashes.

@history_item n=7 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — (amd-jvczcqdf; ratified by amd-enexpeem) `~ contract/cli-verbs/run`: run prints nothing at a switch's respawn of the child. This is the prior wording of the run row that the `--agent` amendment rewrote. Any further change to that row must keep the respawn clause.

@history_item n=8 marker=2026-09-28-capability-ledger-and-viola-verify
**2026-09-28-capability-ledger-and-viola-verify** — the `viola verify` output structure and its `unable:`/`hint:` pairs: CLI not found, unreadable version, a dirty recording. A failing-row run exits 1 and still writes the stamp. These are the origin of the picked `cli-not-found`, `version-unreadable` and `failing-row` rows. The stamp the harness reads for a claude session comes from this verb, and these refusals name the claude CLI by its literal.

@history_item n=9 marker=2026-10-05-real-cli-verify-probes
**2026-10-05-real-cli-verify-probes** — `viola verify --help` gained the paragraph: run it from a folder you trust in Claude Code, and an unapproved external CLAUDE.md import blocks the probe. This trust/imports precondition led later to the `untrusted-folder` refusal. A harness that boots in a temp folder meets it.

@history_item n=10 marker=2026-10-13-interrupted-verify-cleanup
**2026-10-13-interrupted-verify-cleanup** — verify's stopped form: SIGINT/SIGTERM before its rows are checked prints only the `unable: verify was stopped before it finished` / `hint:` pair on stderr, with stdout empty, exit 1 and no stamp. This is the origin of the picked `contract/viola-verify-output/stop` row, which is another path that writes no stamp. The wording was ratified in the 2026-10-20T06-58-31-wrap batch.

@history_item n=11 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — (amd-aucyyl2q) verify's stop is `SIGINT` / `SIGTERM` alone and the relied count is one set on every build. (amd-5fsmeey3) The `.cmd`/`.bat` pair left verify's refusals: a closed word no build can emit leaves with its emitter. (amd-f2ytfghi) The Windows VT enable left the plain-output conditions. That rule bears on any adapter-kind word or refusal this chunk names without code behind it. The entry also shapes the picked stop and plain-output rows.

@history_item n=12 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** — (amd-kqw36xvm) verify's home pair: a refused home, `ledger/`, `bin/` or `plugin/` before its log opens, or a refused stamps write, gives exit 1 with no step line and no summary. The run/revive starts check the home tree before the wrapper log opens. This is the origin of the picked `home-not-private` row. A harness boot that builds a temp viola home has to make it owner-only or it meets this pair.

@history_item n=13 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** — set the uncoloured conditions (`--json`, a pipe, `NO_COLOR` including empty, `TERM=dumb`) behind the picked `decision/plain-output-modes`. The harness reads viola's output through pipes, so it always gets the plain form.

@history_item n=14 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** — Expression level 0.0 names the `viola run` / `viola revive` passthrough, the clause now in `decision/plain-output-modes`. The start writes nothing of its own while the child holds the terminal. Each revive refusal is one `unable:` + `hint:` pair on stderr with stdout empty, the stdout/stderr split the harness's readiness parsing rests on.

@history_item n=15 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — (amd-ya3sjrab) under `--json` the catch site prints `{"v":1,"error":"internal-error","detail":null}` on stdout with stderr empty, which keeps `contract/cli-json-mode/one-document` and `contract/cli-exit-codes/json-form`. (amd-zap6ccjp) `revive --json` is the machine road to run's start causes, run itself having no `--json`. A harness that reads start outcomes per adapter reads them through this road.

@history_item n=16 marker=2026-10-04-wait-and-last
**2026-10-04-wait-and-last** — every non-dialog kind takes the `turn-ended` form of `viola wait`. `waiting:` goes on stderr only on a terminal without `--json`, and `--json` prints one document. This is the origin of `decision/turn-ended-not-send-outcome` and of the stdout/stderr split the harness's status/readiness reads lean on.

@history_item n=17 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** — (amd-z6yaakhq) the exit-code map: 11 retired and never reused, and 14 reads an older wrapper's `budget-paused` as `unknown`. This is the precedent for how a row of `contract/cli-exit-codes/*` (12 `unverified-cli` is picked) changes. A send exits 12 on an unverified CLI, so an unstamped session's sends meet exit 12 unless the stamp's reading is replaced.

@history_item n=18 marker=2026-11-12T03-23-49-rows
**2026-11-12T03-23-49-rows** — the master's text became rows (decision · contract · absence), each verified against the code. From then on every change to a picked row lands as a `~`/`+`/`−` row operation, and a stale clause has to be amended against what the code shows.
