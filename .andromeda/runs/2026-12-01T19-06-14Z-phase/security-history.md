@history_item n=1 marker=amd-4oymhttm
**amd-4oymhttm** — 2026-12-01-diagnostics-schema-for-adapters, Error Handling: `~ contract/hook-decision-detail/deadline` (once connected the frame is always written, only the reply wait bounded) and `+ contract/hook-decision-detail/send-deadline` (frame write cut at the 500 ms send bound, "each blocked send that moves no byte"; no direct append; SessionEnd never reaches it). This is the exact row Part 1's carry `cry-upsirxev` must amend again: the per-blocked-send wording is the SO_SNDTIMEO mechanism the carry calls wrong; a TOTAL 500 ms bound from the write's start changes the promise, and the deadline row's "always written" must stay consistent with a cut write.

@history_item n=2 marker=amd-j7dvnsza
**amd-j7dvnsza** — 2026-12-01-hook-delivery-waits-for-the-append, Error Handling: `+ contract/hook-decision-detail/deadline` for a Spine/SessionEnd hook.event request unanswered by its 750 ms deadline, and `~ contract/hook-decision-detail/channel-unreachable` (fault reply, other shape, failed read after the frame). Precedent for the hook tiers' bounded waits; the new total send bound must sit beside the 750 ms reply deadline without changing which detail word each failure writes.

@history_item n=3 marker=amd-ss4pdm3i
**amd-ss4pdm3i** — 2026-12-01-hook-delivery-waits-for-the-append, Threat Model Summary: `~ contract/wrapper-channel-methods/hook-event` (request answered null after the append for Spine and SessionEnd, id-less notification for Activity) and `+ decision/hook-event-request-behind-ipc-controls`. The frame Part 1 bounds is this request; any change to the write path keeps the server-verified-before-frame, peer euid, frame cap and re-validation mapping.

@history_item n=4 marker=amd-yrfueg5n
**amd-yrfueg5n** — 2026-10-26-server-verification-before-any-frame: a hook whose server check fails writes no frame, exits 0 with empty streams and a `hook-decision` of `server-verify-failed`; a refused SessionEnd goes through `append_session_end`. Origin of `decision/hook-refusals-write-no-frame` and `contract/server-verify-refusal/hook`; the send-deadline path, unlike these refusals, makes no direct append — a trap when editing the SessionEnd branch.

@history_item n=5 marker=amd-hubagvb3
**amd-hubagvb3** — 2026-11-01-unix-endpoint-and-home-hardening: a hook on a refused socket directory exits 0, empty streams, no frame, one `hook-decision` of `socket-dir-refused` at WARN. Origin of `contract/socket-dir-refusal/hook`; the hook-decision detail set is closed, so the bounded write adds no new word beyond `send-deadline`.

@history_item n=6 marker=amd-eogaeelp
**amd-eogaeelp** — 2026-11-01-unix-endpoint-and-home-hardening: the client euid check and the fixed order on every client seam (directory check, connect, peer euid decision, server verification). Origin of `decision/client-seam-check-order` / `decision/client-peer-euid-check`; a reworked hook frame write must still come only after that whole order.

@history_item n=7 marker=amd-pgq5ocey
**amd-pgq5ocey** — 2026-11-05-linux-only-code-and-ci: client server verification is one Linux flow (socket dir, peer euid, peer pid + start time) before the first frame, no carve-out. Backs `decision/server-verified-before-any-frame` and `decision/verify-server-before-frame` that the hook's write path rests on.

@history_item n=8 marker=amd-s44ay7ea
**amd-s44ay7ea** — 2026-11-01-unix-endpoint-and-home-hardening: NEVER add an env, flag or feature seam to force a refusing peer-euid decision; decisions proven over injected values. Origin of `decision/no-seam-forcing-peer-refusal` / `decision/no-seam-for-foreign-peer`; the slow-steady-reader witness for Part 1 and the harness's fake stand-in must not add such a seam.

@history_item n=9 marker=amd-4iuh7v3p
**amd-4iuh7v3p** — 2026-10-26-home-and-code-bearing-file-integrity: hook event and dialog paths canonicalise the instance and run `check_instance` before obs init; refused instance exits 0 with no config, stdin, line, frame or append; the capture arm runs ahead. Origin of `decision/hook-strict-check-first` / `decision/hook-strict-modes-first` / `contract/strict-modes-refusal/hook`.

@history_item n=10 marker=amd-da4umyxe
**amd-da4umyxe** — 2026-09-27-hooks-to-normalised-events: hook stdin read through `take(MAX_FRAME + 1)` so an oversize payload is detected, fail-open details `oversize-stdin` · `malformed-json` · `channel-unreachable`. Origin of `contract/hook-stdin/oversize`; the hook's fail-open shape the bounded write extends.

@history_item n=11 marker=amd-vesfn2bw
**amd-vesfn2bw** — 2026-10-19-dialog-hold-for-the-driver: the dialog reply read bounded at `DIALOG_HOLD_MAX + 5 s`, and no config value makes the hold zero or unbounded. Precedent for the hook's per-tier bounds and for `decision/config-cannot-disable-controls`: the new total send bound is a compiled constant no config, env or flag sets.

@history_item n=12 marker=amd-27lye26x
**amd-27lye26x** — 2026-12-01-agent-selection-and-kind, Authentication & Authorization: `+ decision/agent-kind-authenticates-nothing`. Booting the harness with `--agent` and reading status per adapter kind must treat the recorded kind as a self-recorded word that grants no access and gates no frame.

@history_item n=13 marker=amd-vtwjupdh
**amd-vtwjupdh** — 2026-12-01-agent-selection-and-kind, Data Protection: `+ decision/agent-kind-kept-to-snapshot-and-event-log` — no reader shows the kind; list, list --json, the MCP list item and the switch reply carry none. A harness status reading "per adapter kind" may not add the kind to a product output; it reads it from the snapshot/log only.

@history_item n=14 marker=amd-k5qjl2yr
**amd-k5qjl2yr** — 2026-12-01-agent-selection-and-kind, Threat Model Summary: `~ decision/cli-input-trust-boundary` gains the closed agent-kind check. A harness `--agent` handed to viola run passes through that closed check.

@history_item n=15 marker=amd-3rexr4su
**amd-3rexr4su** — 2026-12-01-agent-selection-and-kind, Input Validation: `~ decision/launch-flags-checked` (run's `--agent` a closed agent word, exit 2 before anything read) and `decision/agent-contract-shared-validators` set standing. The harness's boot choice must map onto this closed word set, not a free string.

@history_item n=16 marker=amd-lyf7tzfz
**amd-lyf7tzfz** — 2026-12-01-agent-selection-and-kind, Input Validation: open's allowlist gains `--agent claude`; `decision/hook-unknown-event-silent-exit` names an `--agent` word outside the closed set as a silent exit 0; the agent kind enum lives in viola-agent. Only `claude` exists in code; a kind no code holds cannot be booted or witnessed yet.

@history_item n=17 marker=amd-se5eks6r
**amd-se5eks6r** — 2026-12-01-agent-selection-and-kind: `decision/agent-contract-shared-validators` ratified (OF-3), contract validators kept in viola-agent and re-exported by adapters — the home for any per-adapter readiness/kind validator the harness relies on.

@history_item n=18 marker=amd-d6pzrxsy
**amd-d6pzrxsy** — 2026-12-01-launch-profile-per-adapter, Secret Management: `~ decision/r8-claude-env-strip` — every adapter's child loses every inherited CLAUDE* name, the adapter's own strip joined, `claude_env_keep` for a claude child alone. A fake stand-in program the harness boots is such a child and gets the same floor.

@history_item n=19 marker=amd-edhzw42l
**amd-edhzw42l** — 2026-12-01-launch-profile-per-adapter, Input Validation: `~ decision/launch-pair-argv-crossing` (pair crosses only for an adapter that declares the flags) and `~ contract/config-json/claude-env-keep` (kept for a claude child alone). Per-adapter boot must respect which children take the pair and the keep list.

@history_item n=20 marker=amd-he5f5s5b
**amd-he5f5s5b** — 2026-12-01-launch-profile-per-adapter, Input Validation: `~ decision/launch-flags-checked` model word class grows by `/` and `:`. Current form of the row a harness `--agent`/model pass-through relies on.

@history_item n=21 marker=amd-kls4yh5k
**amd-kls4yh5k** — 2026-11-14-hyprland-seam, Threat Model Summary: `~ decision/child-output-tolerant` and `~ decision/child-output-tolerant-unknown` — a failure becomes unknown or a closed failure word. A fake stand-in's output read per adapter kind falls under the same tolerant, closed-word parse.

@history_item n=22 marker=amd-zmp42jfy
**amd-zmp42jfy** — 2026-12-01-hook-and-readiness-seam, Input Validation: `~ decision/claude-agents-read-fail-open` — the agents read fails to closed words `oversize`/`malformed`, no upstream text crossing. Precedent for the readiness seam the harness's per-kind readiness wait reads through.

@history_item n=23 marker=amd-d74wzrrq
**amd-d74wzrrq** — 2026-10-16-unwrapped-sessions-on-the-board: `claude agents --json` children of list/revive/verify resolved by `run::resolve_program` from the caller's PATH, stdout `take(MAX_FRAME + 1)`, killed at 5 s. Origin of `decision/claude-agents-resolved-from-path` / `decision/child-output-bounded`: a fake stand-in first on a test PATH is what these lookups will find.

@history_item n=24 marker=amd-rjqgl3a3
**amd-rjqgl3a3** — 2026-11-24-viola-adopt, Input Validation: `~ decision/claude-agents-resolved-from-path` adds adopt's live-elsewhere check; with amd-6hysgkrk (console) the row's caller list grew per caller. Every PATH-resolving caller the fake stand-in shadows is named there.

@history_item n=25 marker=amd-6hysgkrk
**amd-6hysgkrk** — 2026-11-28-fleet-console-view, Input Validation: `~ decision/claude-agents-resolved-from-path` names viola console among the PATH callers.

@history_item n=26 marker=amd-l2btr5qg
**amd-l2btr5qg** — 2026-11-05-linux-only-code-and-ci: child program resolution is a given path or a bare name on PATH, `ProgramNotFound` otherwise; list and mcp resolve `claude` as a bare name. Origin of `decision/run-resolves-absolute-program` / `decision/claude-resolved-from-path` — the mechanism a test-PATH stand-in relies on.

@history_item n=27 marker=amd-qegtos6q
**amd-qegtos6q** — 2026-11-28-console-actions, Threat Model Summary: `~ decision/child-path-trust` except — console action children are viola's own exe, never a PATH lookup (made standing by amd-pnph5wny). Spawned children otherwise trust PATH: the boundary a fake stand-in on a test PATH sits on.

@history_item n=28 marker=amd-rgbf2n4h
**amd-rgbf2n4h** — 2026-09-26-local-linux-pre-push-gate: the `FAKE_AGENT_PUMP_DELAY_MS` test seam, fake-agent-only, compiled out of release, a NEVER for another seam without a Decisions Log entry. Origin of `decision/test-seams-compiled-out` / `decision/test-seams-fake-agent-only` / `decision/new-env-read-needs-log-entry`: a fake stand-in must add no new env read or seam to the product without its own entry.

@history_item n=29 marker=amd-w32zk6mx
**amd-w32zk6mx** — 2026-09-28-hook-perf-gate: the second test seam `FAKE_AGENT_HOOK_PANIC`, and the rule that another seam needs its own entry (founder-ratified widening). Precedent for what a new test seam costs.

@history_item n=30 marker=amd-okzja6o7
**amd-okzja6o7** — 2026-10-17-cli-output-discipline: the colour facts joined the admitted env set; NEVER another seam or environment read without its own Decisions Log entry. Rests `decision/controls-not-switchable` / `decision/no-control-switch-off` exceptions; the harness's test PATH and stand-in must not become a product env read.

@history_item n=31 marker=amd-k6isc45z
**amd-k6isc45z** — 2026-09-27-epoch-2-cleanup: release-check refuses `test-support`/`fake-agent` artifacts (probe 5/5). Origin of `decision/release-build-no-test-binaries` / `decision/release-build-without-test-features`: a fake stand-in binary added to the workspace must be test-only and refused by `scripts/release-check.sh`.

@history_item n=32 marker=amd-f3edlwmg
**amd-f3edlwmg** — 2026-09-29-t15-07-57-wrap: `scripts/release-check.sh` refuses any executable other than `viola` and any `test-support`/`fake-agent` artifact; `test-support` enabled only by root dev-dependencies. Binding for where a stand-in program may be built.

@history_item n=33 marker=amd-sv6vmlsl
**amd-sv6vmlsl** — 2026-10-03-mutation-scoring-completion: pre-push launches every child natively under `/usr/bin/env -i` with exactly HOME (passwd) and PATH of constant dirs, no other launcher, no uid-0 launch. Origin of `decision/pre-push-empty-environment-launch` / `decision/hermetic-child-environment` / `decision/nothing-runs-as-root`: prepending a test PATH dir for the stand-in must stay inside the test, never a host-valued assignment in the gate (a widening needing its own entry).

@history_item n=34 marker=amd-3n7ikxsr
**amd-3n7ikxsr** — 2026-10-16-remove-the-browser-leg: pre-push PATH narrowed to four constant elements, the HOME+PATH-only rule kept. Current form of the gate environment a harness test PATH must not widen.

@history_item n=35 marker=amd-5ndzdd2g
**amd-5ndzdd2g** — 2026-09-28-capability-ledger-and-viola-verify: the real CLI runs only locally; verify runs in CI only against the fake agent. Origin of `decision/real-cli-local-only` / `decision/ci-no-secrets-no-real-claude`, the reason the stand-in exists: no test may reach a real CLI through PATH.

@history_item n=36 marker=amd-wcq5r2gb
**amd-wcq5r2gb** — 2026-11-18-browser-tools-prompt-modal, Authentication & Authorization: `~ decision/unverified-cli-gate` — a covering stamp is one on which every relied row counts (pass, or absent on browser-tools-prompt alone). "Unstamped sessions" in the harness must not weaken this gate: an adapter with no verify stamp gets no non-null answer.

@history_item n=37 marker=amd-irbphoes
**amd-irbphoes** — 2026-11-19-a-live-stopfailure-payload: the StopFailure exception to `decision/unverified-cli-gate` settled on the founder's word (no ledger row, no verify probe; with amd-ujiti3em dropping its spent owner). Precedent for how an unstamped surface is carved out of the gate: by a named, ratified exception, not by the harness.

@history_item n=38 marker=amd-veaha3ze
**amd-veaha3ze** — 2026-10-04-dialog-answers-by-dialog-id: run's version gate reads stamps through `read_stamps_strict`; refusal, unreadable or malformed is `cli_verified:false`; NEVER answer non-null unless the gate read stamps strictly. Origin of `decision/version-gate-strict-stamps-read` / `contract/strict-modes-refusal/version-gate`: an unstamped session reads `cli_verified:false`, which the harness status must report as such.

@history_item n=39 marker=amd-76oabfbm
**amd-76oabfbm** — 2026-11-24-switching-a-session-s-model-and-effort: `contract/cli-exit-codes/12` covers answer or switch refused unverified-cli. What an unstamped session's answer/switch returns.

@history_item n=40 marker=amd-zynpqlbf
**amd-zynpqlbf** — 2026-11-19-a-fired-scheduled-wake-keeps-the-wheel: `decision/stamps-written-only-by-verify` except — only the test-only live rig seeds a kept stamp into its own CC or R3W scratch home (first set by amd-yystcyia). A harness that boots unstamped sessions must not seed or write stamps.json outside that named exception.

@history_item n=41 marker=amd-jas4miib
**amd-jas4miib** — 2026-10-26-home-and-code-bearing-file-integrity: stamps checked before `ledger/` is created and again under lock; verify's home tree before its log; a check never after a narrowing create. Origin of `decision/stamps-checked-under-lock`, `decision/stamps-strict-check-first`, `decision/strict-check-before-narrowing`.

@history_item n=42 marker=amd-ap3enen5
**amd-ap3enen5** — 2026-10-26-home-and-code-bearing-file-integrity: the dated strict-modes gaps retired; every client checks the instance before reading the snapshot; a refusal writes no frame and no line. Origin of `decision/strict-modes-before-snapshot-read` / `decision/snapshot-strict-checked-before-trust` the harness status read sits behind.

@history_item n=43 marker=amd-xuzwgrgf
**amd-xuzwgrgf** — 2026-10-26-home-and-code-bearing-file-integrity: run and revive's start hold the home tree to `check_home_tree` before the wrapper log (later joined by open and adopt). Origin of `decision/state-tree-strict-modes-before-use`: a harness boot through run inherits this order.

@history_item n=44 marker=amd-lpyytsy6
**amd-lpyytsy6** — 2026-10-07-test-homes-off-the-contended-volume: test-side removals under `target/e2e-home` take only dirs the test side created; the two keepers follow a linked base only when safe. Trap: with the relative-target check neutralised a keeper makes `backing/` in a copied tree. Origin of `decision/e2e-home-removal-own-dirs-only` / `decision/e2e-home-keepers-linked-base`; harness boot/cleanup in `crates/viola-e2e` must keep these.

@history_item n=45 marker=amd-zhokj6dz
**amd-zhokj6dz** — 2026-10-20-epoch-5-cleanup: the keepers also refuse a backing below the 9 GiB headroom floor, fixed message naming no path. Part of `decision/e2e-home-link-guard`.

@history_item n=46 marker=amd-nqp34a4a
**amd-nqp34a4a** — 2026-11-16-wait-wake-condition: `decision/test-removal-own-dirs-only` gains the fourth way — another build's stamp dir whose lock is taken with try_lock (ratified standing by amd-uomxqu25). Harness cleanup's removal set is closed to these four ways.

@history_item n=47 marker=amd-zhyjbrd4
**amd-zhyjbrd4** — 2026-11-20-a-quoted-modal-never-blocks-a-send: `~ decision/input-box-readiness-from-literals` — one predicate on compiled literals decides readiness for verify and run's pre-send gate (with its quote except, amd-vjnqackf; ratified amd-h5wdvcjv). A per-adapter-kind readiness wait in the harness must read readiness through compiled signatures, never from runtime text.

@history_item n=48 marker=amd-vjnqackf
**amd-vjnqackf** — 2026-11-20-a-quoted-modal-never-blocks-a-send: the readiness row's except — a modal literal's row is a quote only when not option-shaped with the box below; a lone quote still refuses.

@history_item n=49 marker=amd-a3mziedv
**amd-a3mziedv** — 2026-11-13-verify-readiness-on-the-input-box: `+ decision/input-box-readiness-from-literals`, the readiness predicate gaining the box's own rows, a ratified widening. Origin of the readiness row the boot readiness wait rests on.
