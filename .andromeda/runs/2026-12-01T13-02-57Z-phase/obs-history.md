@history_item n=1 marker=2026-09-25-pty-wrapper-on-windows
**2026-09-25-pty-wrapper-on-windows** — `process-start{subject:"claude-child"}` gained `env_kept`; D-34 superseded D-14: every stripped and kept name is logged, names only, values never read. `batch-script-child` was decided by program resolution before the strip plan and `pty.spawn`. This is where the names-only strip telemetry (`env_stripped_count` / `env_stripped_known` / `env_kept`) comes from. When the strip splits into an adapter tier and a viola floor, the fields must still list every stripped and kept name, and program resolution must still come before the strip.

@history_item n=2 marker=2026-09-29-t15-07-57-wrap
**2026-09-29-t15-07-57-wrap** (registry migration) — lifted §4 E2 into the body: the R8 strip's removed / persistent set and the 11-name `IDENTITY_FLOOR`, both name lists comma-joined, no value read (D-34). This is the origin of the floor and persistent-set wording that this chunk's two-tier strip (adapter set plus the `CLAUDE*` floor) rewrites.

@history_item n=3 marker=2026-10-07-live-rows-and-paste-shapes-on-the-dev-host
**2026-10-07-live-rows-and-paste-shapes-on-the-dev-host** — corrected the E2 floor sentence. The strip always REMOVES the identity-floor names whatever the persistent set says (it had wrongly read "keeps"), and "beyond the floor there is no compile-time list". The trap: the floor's verb must keep reading "removes" in architecture, security-plan and obs-plan alike when the floor becomes viola's own tier.

@history_item n=4 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the env strip and the agent entity) — the strip matches `CLAUDE*` names exactly, and its persistent set is `config.json` `claude_env_keep`. The Windows case-insensitive and registry arms are retired. The `viola-agent-claude` entity reads "child program resolution" (was npm-shim resolution), and `AgentError`'s named variant is `ProgramNotFound` alone. This is the current baseline of the strip and of the program resolution that this chunk keeps on `run` / `open` / `up`.

@history_item n=5 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (closed words) — §6 gained the rule that a closed word of `schemas/diag-line.v1.json` which no build can emit leaves the schema with its emitter. `process-start`'s `os` is closed to `linux`. Any closed word this chunk adds or retires (for example adapter or strip vocabulary) follows that rule.

@history_item n=6 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — the `process-exit` `detail` enum gained `program-not-found` and `version-unreadable`, among others. `refused_with` prints the `internal-error` document for a program not found, before `spawn_child`. Program resolution's failure already has its code and its `--json` shape, and keeping the user's own resolution must leave both as they are.

@history_item n=7 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — the thiserror census: 9 derives, and `AgentError` (with `ProgramNotFound`) carries fixed messages that interpolate nothing (`thiserror_messages_interpolate_nothing`). A model-grammar or declaration error added in `viola-agent` / `viola-agent-claude` must keep a fixed Display and move the census by its rule.

@history_item n=8 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** — the thiserror census was re-worded to the product sources (`src` and `crates` outside `crates/viola-e2e`), still 9. The `process-start` row was rewritten to Linux only: `pty_backend` reads `openpty`, and `sideload_fallback` is gone. This is the current form of the claude-child `process-start` row that the strip fields ride on.

@history_item n=9 marker=2026-11-20-harness-prefix-and-identity-floor-ledger-rows
**2026-11-20-harness-prefix-and-identity-floor-ledger-rows** — `~ decision/identity-floor-always-stripped`: was "the 11 names … beyond the floor there is no compile-time list"; now every identity-floor name is always removed, and beside the floor stands the compile-time `NON_IDENTITY_HOOK_NAMES` list, which the floor never strips. `~ decision/env-names-only` now also covers the capture arm's env-names file and verify's stamp and record. These are the rows that the two-tier strip (adapter set against viola's `CLAUDE*` floor) re-states directly.

@history_item n=10 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** — the founder ratified `decision/identity-floor-always-stripped` and `decision/env-names-only` (amd-gj6fs4ah, amd-dlasggsf). It also set `contract/run-terminal-output/child-output` so that a keyed start's automatic-verify lines may precede the child. The floor and names-only rows are founder-ratified, so moving them is a founder-word matter and not a routine amendment.

@history_item n=11 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — the closest precedent. The start order gained one launch line after lineage. `+ decision/launch-line-untraced` (no span, process-log line or terminal byte). `~ decision/config-observed-at-load`: one `parse-rejected` config-json malformed line per refused key, `default_model` / `default_effort` included. `~ contract/config-json/known-keys` went from 5 to 7 keys. This chunk moves those defaults behind the adapter declaration and widens the model grammar these malformed lines judge, with no new config key.

@history_item n=12 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** — `decision/launch-line-untraced` (and its lineage and window siblings) moved from provisional to standing on the operator's word. The model-and-effort-at-launch row (amd-xp7a45vz) was ratified. The launch line that carries the model word stays untraced under a ratified rule.

@history_item n=13 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — the launch line is also written at every switch. `contract/claude-child-process-log/handle-wait-exit` covers a respawned child's `process-start` (so the strip fields are logged per respawn). `+ contract/cli-log-file/switch`. Switch is a reader and placer of the model word that the grown grammar (`/`, `:`) and the adapter's declared flags must cover.

@history_item n=14 marker=2026-12-01-agent-selection-and-kind
**2026-12-01-agent-selection-and-kind** — `~ decision/launch-line-untraced`: the agent kind on the launch line reaches no process-log line, span or detail code. `~ decision/hook-lines-required`: an agent word outside the closed set writes no hook line. `decision/viola-agent-emits-no-telemetry` was ratified (OF-3). This chunk's declaration of model and effort flags rides the same untraced launch line and the telemetry-free `viola-agent` crate.

@history_item n=15 marker=2026-11-30-agent-adapter-seam
**2026-11-30-agent-adapter-seam** — `+ decision/viola-agent-emits-no-telemetry`: the sync, Tokio-free contract crate emits no line and no span and has no log target. Putting the launch-profile declaration (flags, default pair, strip set) in `viola-agent` must add no log target or emitter there. Any logging stays in the start or in `viola-agent-claude`'s call sites.

@history_item n=16 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — `decision/launch-line-untraced` and `lineage-line-untraced` were widened to adopt's start. `+ decision/adopt-start-logs-as-run`. `decision/r8-strip-logged-as-names-only` and `decision/env-vars-not-configuration` were widened to the adopt start's `CLAUDE_CONFIG_DIR` read, later ratified (W5). The start that injects the default pair and runs the strip is shared by `run` / `revive` / `adopt`, so every rule naming those starts must keep naming all three.

@history_item n=17 marker=2026-11-17-trust-record-ledger-row
**2026-11-17-trust-record-ledger-row** — `~ decision/r8-strip-logged-as-names-only`: no value is read, bar the kept `CLAUDE_CONFIG_DIR` value that verify reads. `~ decision/env-vars-not-configuration` and `~ decision/claude-internals-not-a-contract` (verify's trust record) changed with it. Splitting the strip into tiers must keep `CLAUDE_CONFIG_DIR` keepable and keep its one bounded value read.

@history_item n=18 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — `CLAUDE_CONFIG_DIR`'s value is also read by the run and revive start (r8-strip and env-vars rows). `~ decision/claude-boundary-only-instrumentation` added the start's one trust-record line. `+ contract/start-trust-log/trust-record`. The two-tier strip must not strip `CLAUDE_CONFIG_DIR` under the floor while the start's trust step still reads it.

@history_item n=19 marker=2026-11-21-mcp-calls-bounded
**2026-11-21-mcp-calls-bounded** — `~ decision/claude-internals-not-a-contract`: claude's internal state, transcripts and bundle strings are never read as a contract. A per-adapter flag declaration (Claude's `--model` / `--effort` names) is viola's own declaration, not a reading of claude internals.

@history_item n=20 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** — `run` no longer passes `--settings` to its child. `decision/child-settings-never-logged` keeps the settings argument out of logs. This is the most recent change to the claude child's argv on the default path, and the scope requires no argv change beyond what v3-06's grammar admits.

@history_item n=21 marker=2026-10-10-budget-governor
**2026-10-10-budget-governor** (run.budget_eval) — init step 5: `run` reads `config.json` again at the wrapper's start. Step 6: one `parse-rejected{parser:"config-json", detail:"malformed", count}` per bad key, with `CONFIG_KEYS` in `src/obs.rs`. This is the precedent for per-key malformed lines at the start's config read, which a widened model grammar changes for `default_model`.

@history_item n=22 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** — the start reads `config.json` a third time for `dialog_hold_s`, writing exactly one `parse-rejected{config-json, malformed}` on a bad value, and `CONFIG_KEYS` grew. This sets the pattern a start-time config value read follows: one malformed line, the default used, nothing refused.

@history_item n=23 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — `~ contract/config-json/known-keys` went from 4 to 5 (`verify_new_cli`). `+ contract/diag-subject/auto-verify`. This is part of the known-keys row's lineage, which this chunk must leave at seven keys ("no new config key").

@history_item n=24 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** — `~ contract/config-json/known-keys` / `~ contract/config-json/v`: a retired key reads as an unknown key in one unknown-keys line, and nothing refuses. The schema's additive-only rules were narrowed to "remove only a field no build emits" (`decision/log-schema-additive-only` and its twins). This governs how an older recorded value or a retired key reads after the grammar or declaration change.

@history_item n=25 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** — `+ decision/lineage-line-untraced` and the start product order "wheel then lineage". This is the sibling precedent the launch line was modelled on: start product lines stay log-only with no process-log copy, which constrains where the declared pair and the model word may be recorded.

@history_item n=26 marker=2026-11-21-cross-session-prefix-ledger-row
**2026-11-21-cross-session-prefix-ledger-row** — `~ contract/diag-line-fields/process-start`: the subject list was replaced by "one word of the diag-line subject enum". `~ contract/process-log/child-and-probe-lifecycle` added verify's sender. Both are the current forms of picked rows that the claude-child spawn line, with its strip fields, rides on.

@history_item n=27 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — `+ contract/cli-log-file/open` (the `cli.open` span) and `+ contract/run-span-attributes/run-window`. The terminal `viola open` spawns is logged with subject `terminal`. `open`'s terminal argv is one of the places the model word with `/` and `:` meets (premise d), and the user's program resolution on `open` is kept.

@history_item n=28 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — `~ contract/diag-subject/terminal` (a `process-start` alone per spawned terminal). `+ contract/cli-log-file/up`. `decision/symlink-skip-logged-as-count` gained an exception for up. `up`'s spawn argv and program resolution are in this chunk's kept set.

@history_item n=29 marker=2026-11-13-epoch-8-cleanup
**2026-11-13-epoch-8-cleanup** — the Cookie clauses were dropped from `decision/no-secrets-in-log-lines`, `decision/secrets-never-logged` and `decision/claude-env-and-cookie-never-logged` (now "CLAUDE* values never logged"). These picked never-log rows now rest on the `CLAUDE*` values alone, which this chunk's floor tier must keep stripping and never logging.

@history_item n=30 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** — `run` and revive's start run `checked_exe` / `check_home_tree` before the wrapper log, so a refusal writes no line (the source of `decision/home-tree-check-before-start-log`). Any launch-profile read that the start adds must sit after that check and add no pre-log line.

@history_item n=31 marker=2026-11-14-hyprland-seam
**2026-11-14-hyprland-seam** — `~ decision/parse-failures-surface-as-unknown` / `~ decision/per-parser-parse-failure-counts`: a hyprctl reply that fails its parse reads oversize or malformed with one `parse-rejected` line, never unknown. This is a precedent for how a value outside a closed grammar is surfaced (premise e: an older recorded model word under the grown grammar).

@history_item n=32 marker=2026-11-16-granular-api-error-cause
**2026-11-16-granular-api-error-cause** — the `decision/parse-failures-surface-as-unknown` except gained a second named case: an outside StopFailure word reads `api-error` with one `parse-rejected` `unknown-value` line. This is the second precedent for naming an exception when a closed-word reader meets an out-of-set value.

@history_item n=33 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — `~ decision/distinct-detail-code-per-exit-cause` (the console terminal check writes no line) and `~ decision/no-process-log-without-instance` (the console exception). These are the current excepts of picked rows that any new start or `open` / `up` refusal cause must respect: a distinct code, or a named no-line exception.

@history_item n=34 marker=2026-09-24-diagnostics-plane
**2026-09-24-diagnostics-plane** — default-deny is enforced by a top-level `unevaluatedProperties: false` in `diag-line.v1.json` (the picked `decision/schema-top-level-unevaluated-properties`). Any field the declaration or the two-tier strip adds to `process-start{claude-child}` must be declared in the schema, or G4 fails.
