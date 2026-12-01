@history_item n=1 marker=2026-09-24-diagnostics-plane
**2026-09-24-diagnostics-plane** — (obs_event! field set, schema default-deny keyword) set default-deny in `schemas/diag-line.v1.json` as a top-level `unevaluatedProperties: false` over per-event field lists, not per-event `additionalProperties`, because that cannot see `allOf`/`if-then` properties. It also made `schemas/diag-detail.v1.json` self-contained, with the event enum inlined. This chunk's new role, subject and words must enter both schemas in that shape, and the detail schema's inlined event enum is a second copy that the equality test has to cover (rows decision/schema-top-level-unevaluated-properties, decision/detail-schema-self-contained).

@history_item n=2 marker=2026-09-27-wrapper-channel
**2026-09-27-wrapper-channel** — (corr required rules in the line schema) changed `diag-line.v1.json` to require `corr` per event: on dialog-raised, dialog-answered, release-from-driver, channel-* and the others it lists, and never on hook-invoked. It was optional before. Each new event value has to settle what its corr holds and whether the schema requires it (contract/process-log/event: "each value fixes what its corr holds").

@history_item n=3 marker=2026-09-25-pty-wrapper-on-windows
**2026-09-25-pty-wrapper-on-windows** — (env_kept, D-34 supersedes D-14) gave `process-start{subject:"claude-child"}` the field `env_kept` beside the strip fields: every stripped and kept name, names only, values never read. A non-Claude child subject has to say which of these claude-child fields (env_stripped_count/known, env_kept, cli_version, cli_verified) it carries. The NEVER-log floor on env values holds for it too.

@history_item n=4 marker=2026-09-29-verify-stamped-test-homes-and-harness
**2026-09-29-verify-stamped-test-homes-and-harness** — (verify-probe joins the spawn subjects) added `verify-probe` to the closed `subject` enum with a Decisions Log entry (D-35), because "a new closed value takes a Decisions Log entry". It also set boot readiness `start_records` to check `events.ndjson` lines 1-3. This is the template for adding a child subject, and it bears on the CI red: the watch report reads "events 3" and is missing the session-start record.

@history_item n=5 marker=2026-09-29-sideloaded-conpty
**2026-09-29-sideloaded-conpty** — (D-36 sideloaded ConPTY telemetry) added a closed `sideload_fallback` enum to `process-start{claude-child}` with a Log entry under §8 default-deny, using D-35 as the template. It shows the closed field-word procedure this chunk follows for emitted-kind words. Those words later left the schema with their emitter (see 2026-11-05-linux-only-code-and-ci).

@history_item n=6 marker=2026-09-29-t15-07-57-wrap
**2026-09-29-t15-07-57-wrap** — (registry migration U35) moved the obs-plan Decisions Log out of the body into the amendments archive. Its in-force items now stand in the body, including that `$defs.subject.enum` of `diag-line.v1.json` closes `subject` (D-35). So the "Decisions Log entries" this chunk owes are amendment records, not a §12 table in the body (2026-10-27-bounded-inputs-at-every-boundary confirms this: "that log lives in this file").

@history_item n=7 marker=2026-10-05-real-cli-verify-probes
**2026-10-05-real-cli-verify-probes** — (verify-pty-probe) added `verify-pty-probe` to the event table, the child-spawn set and `$defs.subject.enum` together, with its emitter landing in the same chunk. This is a precedent that a subject word enters with a writer.

@history_item n=8 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — (session-live, the agents-probe callers) gave a new spawn (Run B's agents read) the existing `agents-probe` subject, so the closed enum was unchanged. This is the precedent for this chunk's open question: whether the adapter child takes a new subject or reuses or sits beside `claude-child`.

@history_item n=9 marker=2026-10-16T14-58-10-wrap
**2026-10-16T14-58-10-wrap** — (the viola-ui entity leaves 0.1.0; the vocabulary stays reserved) kept `ObsProcess::Ui`, the ui role file and four events in the enums and the schema as «reserved: no emitter». This is the one precedent of vocabulary standing in the schema with no emitter. It was later undone (next item), and the rule in 2026-11-05-linux-only-code-and-ci now forbids it.

@history_item n=10 marker=2026-10-16-remove-the-browser-leg
**2026-10-16-remove-the-browser-leg** — (the `ui` process and four events leave) removed the reserved `ui` process role and four events with no emitter. `process` became `run|hook|mcp|cli` (`ObsProcess::ALL`, four), and role files, §1 counts and the Log-format copy moved with test-plan §3. This is the precedent for how a process-role change ripples: `ObsProcess::ALL`, the role-file list, the bound test-plan copy and §1's role count.

@history_item n=11 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** — (D-05 `parse-rejected` gains the `mcp-stdin` parser) added a parser word to the `parse-rejected.parser` enum, 9 to 10, with its emitter. The entry served as the D-05 extension's Decisions Log record, and the rule it states is "the parser list is the schema's enum". This is the direct template for this chunk's parser words (row contract/diag-line-fields/parse-rejected).

@history_item n=12 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — (the closed words that left `diag-line.v1.json` with their emitter) set the rule that a closed schema word no build can emit leaves the schema with its emitter. That is how `batch-script-child`, `sideload_fallback` and `os` windows/macos went. This is the source of decision/unemittable-schema-words-removed, which the scope says P3 must read whole before admitting any word ahead of its emitter. Trap: the `process-start` row edit was deferred because the store refuses cell pipes (done in 2026-11-06-version-done-check with escaped pipes).

@history_item n=13 marker=2026-11-14-hyprland-seam
**2026-11-14-hyprland-seam** — (6. Log Coverage: 5 rows; 1. Obs Scope Summary rows) added the subject `hyprctl-probe` and the parser `hyprctl-json` with their emitter. It edited contract/diag-line-fields/process-start, contract/diag-line-fields/parse-rejected and contract/parse-rejected-detail/oversize, added `+ contract/diag-subject/hyprctl-probe` and `+ contract/parse-rejected/hyprctl-json`, and gave parse-failures-unknown-counter and parse-failures-surface-as-unknown their except clauses. This is the most recent full precedent of the row set that a new subject plus a new parser touches.

@history_item n=14 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** — (1. Obs Scope Summary, 3. Observability Harness Contract, 6. Log Coverage: the additive-only rules narrowed) narrowed `~ decision/diag-schema-additive-only`, `~ decision/log-fields-additive-only`, `~ decision/log-schema-additive-only` and `~ decision/obs-aligns-to-tests-log-format` from "never remove" to "never remove a field the product still emits", on the operator's Q2 answer. These are the binding rules this chunk's schema additions sit under. Any rename of `claude-child` would need a Decisions Log entry and must not drop a word still emitted.

@history_item n=15 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** — (6. Log Coverage and others) removed the `statusline-shell` subject (`− contract/diag-subject/statusline-shell`), dropped `hook_event` from ten to nine, removed `shell_exit_status`, and dropped statusline from the span areas. This is the precedent for retiring a subject and enum words from the schema and the per-word rows together with their emitter.

@history_item n=16 marker=2026-11-15-api-error-turn-end
**2026-11-15-api-error-turn-end** — (6. Log Coverage: 1 row) added `stop-failure` to the schema's `hook_event` enum and moved contract/diag-line-fields/hook-events from nine to ten closed names, with "no ledger row" (later ratified). This is a precedent for a closed-enum count held in a row that must move with the schema.

@history_item n=17 marker=2026-11-16-granular-api-error-cause
**2026-11-16-granular-api-error-cause** — (6. Log Coverage; 1. Obs Scope Summary) added the `parse-rejected` detail `unknown-value` (`+ contract/parse-rejected-detail/unknown-value`, `+ contract/parse-rejected/hook-stdin-unknown-value`). It also extended the except of decision/parse-failures-unknown-counter and decision/parse-failures-surface-as-unknown (the picked rows' current text). The rule it follows is that the boundary's closed list holds one row per item.

@history_item n=18 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — (6. Log Coverage) added `+ contract/diag-line-fields/trust-record`: `trust-record` stands in the event enum of both `diag-line` and `diag-detail`. This is the precedent that a new event must enter both schemas' enums, which is what the scope's "event enum and schema kept equal" test has to hold against `ObsEvent`.

@history_item n=19 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — (6. Log Coverage: 2 rows) added the subject `auto-verify` with `+ contract/diag-subject/auto-verify` and the process-start subject list edit, on a delegate confirm later ratified. This is the subject-word template.

@history_item n=20 marker=2026-11-21-cross-session-prefix-ledger-row
**2026-11-21-cross-session-prefix-ledger-row** — (6. Log Coverage; 1. Obs Scope Summary) added `+ contract/diag-subject/verify-sender`. It changed `~ contract/diag-line-fields/process-start` to name "one word of the diag-line subject enum" instead of listing words, and `~ contract/process-log/child-and-probe-lifecycle` to list the new spawn. A new child subject therefore adds one per-word row and updates the lifecycle row, and the process-start row no longer needs editing.

@history_item n=21 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — (6. Log Coverage; 1. Obs Scope Summary) added the subject `terminal` (`+ contract/diag-subject/terminal`) and extended contract/process-log/child-and-probe-lifecycle with it. This is the latest subject-word precedent before the console.

@history_item n=22 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — (6. Log Coverage; 1. Obs Scope Summary) corrected `terminal` to a process-start alone with no process-exit, because it was disproved by measurement. A new subject's start/exit pairing must be stated as built, in contract/diag-subject/* and contract/process-log/child-and-probe-lifecycle.

@history_item n=23 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — (1. Obs Scope Summary: 5 + 3 rows; 3. Observability Harness Contract; 6. Log Coverage; 7; 10) added the fifth process role `console`, the only precedent for this chunk's new role. It changed `~ contract/diag-line/process`, `~ contract/log-line/process`, `~ contract/process-log/process`, `~ contract/process-log-line/process`, `~ contract/diagnostics-line/role-file-line-size`, `~ contract/diagnostics-files/paths`, `~ decision/log-file-basenames-follow-tests`, `~ decision/structured-json-process-logs`, `~ decision/zero-unlogged-panics` and `~ decision/no-error-reporter` (the stdout role count), and added `+ contract/diagnostics-files/console`, `+ contract/panic-outcome-by-role/console`, the `decision/no-process-log-without-instance` except, and the events console-frame and console-key. A new role must touch every one of these rows; all are in the picked rows.

@history_item n=24 marker=2026-11-28-console-actions
**2026-11-28-console-actions** — (6. Log Coverage) added the event `console-action` with `+ contract/diag-line-fields/console-action`. This is the latest event-enum addition: a new event needs its field arm and a catalog row (contract/process-log-line/event, decision/event-values-closed).

@history_item n=25 marker=2026-11-30T17-16-05Z-wrap
**2026-11-30T17-16-05Z-wrap** — (ratified amd-wfo7ogkh, amd-k6n2anto, amd-frnmhdpg, amd-q52x27cp, amd-ly2ltx4r, amd-mve4nf3f, amd-w5s5ntcs, amd-jmfk7fo6) ratified on the operator's own word the console role rows that had landed PROVISIONAL on a delegate's word. The role-list rows this chunk extends are standing, not provisional.

@history_item n=26 marker=2026-11-30-agent-adapter-seam
**2026-11-30-agent-adapter-seam** — (1. Obs Scope Summary: 1 row) added `+ decision/viola-agent-emits-no-telemetry`: the viola-agent crate is uninstrumented and the log targets are unchanged. The adapter seam this vocabulary serves emits nothing itself, so the new role and subject belong to the emitter and spawn sites, not to the crate.

@history_item n=27 marker=2026-12-01-agent-selection-and-kind
**2026-12-01-agent-selection-and-kind** — (4. Span / Trace Coverage; 1. Obs Scope Summary) made two changes. `~ decision/launch-line-untraced` now says the agent kind on the launch line reaches no process-log line, span or detail code. `~ decision/hook-lines-required` now says a hook given an agent word outside the closed set writes neither hook line. It also ratified viola-agent-emits-no-telemetry. Constraint: an agent-kind field on diag lines would contradict the launch-line rule unless that row is amended.

@history_item n=28 marker=2026-12-01-launch-profile-per-adapter
**2026-12-01-launch-profile-per-adapter** — (4. Span / Trace Coverage: 1 row) split `~ decision/claude-env-strip` in two: the CLAUDE* floor applies to every adapter's child, and `claude_env_keep` is honoured for a claude child alone. A non-Claude child subject's process-start therefore reports the strip differently from claude-child's env fields (contract/claude-child-process-start/env-*).

@history_item n=29 marker=2026-12-01-hook-delivery-waits-for-the-append
**2026-12-01-hook-delivery-waits-for-the-append** — (6. Log Coverage: 2 rows; 3. Observability Harness Contract: 2 rows) changed `~ contract/hook-decision-detail/channel-unreachable`, added `+ contract/hook-decision-detail/deadline` for spine and SessionEnd hooks, and changed `~ contract/corr-by-event/channel` and `~ contract/diagnostics-line/corr-on-channel-lines` so a spine-tier hook.event is a request carrying corr. This is the change the scope's hypothesis names for the CI red (missing session-start record): its hook-decision deadline and channel-unreachable lines in `hook-<name>.ndjson` are what the research must read for a fail-open.

@history_item n=30 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — (1. Obs Scope Summary; 4. Span / Trace Coverage) changed `~ contract/run-start-events/order` and `~ decision/product-order-from-events-log` to wheel, then lineage, then launch before session-start: four start records. The watch report's «events 3» in the CI red matches the three wrapper records with the hook's session-start missing.

@history_item n=31 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** — (the hook event and dialog paths' instance check before obs init) runs every hook arm's instance check before obs init. A refused or absent instance exits 0 with no line, no frame and no SessionEnd append (rows decision/hook-refused-instance-silent, decision/hook-silent-without-instance). Trap for the CI-red research: a SessionStart hook that refused its instance leaves no trace in `hook-<name>.ndjson`, so an absent hook line does not rule out the hook having run.
