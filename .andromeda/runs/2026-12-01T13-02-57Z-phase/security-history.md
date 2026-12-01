@history_item n=1 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** (Input Validation 5+1 rows, Data Protection, Authentication & Authorization, Threat Model Summary) — added + decision/launch-flags-checked (model word 1–64 bytes, a lowercase letter, then lowercase letters, digits, dots and dashes), + decision/launch-pair-argv-crossing (four separate argv elements after --plugin-dir and before the caller's words; revive's recorded pair a second ratified crossing), + decision/launch-flags-refused-after-dashes, + decision/board-launch-pair-re-parsed, + decision/effort-word-check-in-agent-crate (kept out of shared-validators-in-core because that row's except was at its cell bound), + decision/launch-pair-kept-to-snapshot-and-event-log, + decision/launch-pair-authenticates-nothing, and ~ decision/cli-input-trust-boundary. This is the origin of every launch-pair row this chunk moves behind the adapter declaration. Widening the model grammar with `/` and `:` amends launch-flags-checked, and every re-parse reader (board, revive's recorded pair) inherits the new grammar. These rows landed PROVISIONAL on a delegate's word: a new crossing needs the operator's own answer, not a delegate's.

@history_item n=2 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** (Input Validation, Authentication & Authorization, Data Protection; ratifications) — set standing on the operator's own word: decision/board-launch-pair-re-parsed, effort-word-check-in-agent-crate, launch-flags-refused-after-dashes, open-closed-argument-allowlist, open-terminal-direct-spawn, launch-pair-authenticates-nothing, launch-pair-kept-to-snapshot-and-event-log, switch-ends-only-its-own-child and switch-refusal-order. It also ratified the delegate words of the model-and-effort entries. These rows are now ratified, so this chunk's changes to the grammar, the flag placement and the default-pair injection are new amendments that need their own word, not a re-reading of ratified text.

@history_item n=3 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (Input Validation, Secret Management, Data Protection, Authentication & Authorization) — ~ decision/launch-flags-checked (adopt's --model and --effort through run's own parsers), ~ decision/claude-agents-resolved-from-path (adopt's live-elsewhere check), ~ decision/r8-claude-env-strip, credential-strip-by-name-only, env-not-config-channel and no-stored-secrets (the start of run, revive and adopt reads CLAUDE_CONFIG_DIR's value when kept), and ~ decision/start-checks-home-tree-before-log-opens. Precedent: a start sharing run's start inherits every launch, strip and check row. The adapter-declared defaults and the two-tier strip must stay true for adopt's start too. The W5 answer was ratified in the 2026-11-25 entries.

@history_item n=4 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** (Authentication & Authorization, Threat Model Summary, Input Validation, Data Protection, Error Handling, Anti-Patterns) — added decision/switch-ends-only-its-own-child, switch-refusal-order, contract/wrapper-channel-methods/switch, decision/switch-method-behind-ipc-controls and contract/channel-frames/switch-params (model and effort each passing its check, -32602 data null otherwise). It also ~ decision/launch-flags-checked (switch's --model and --effort), ~ launch-pair-kept-to-snapshot-and-event-log (one launch line per switch, never in the user's Claude settings) and ~ cli-frame-verbs-strict-modes-first. The switch's wrapper-side re-check and its resumed child's argv also take the model word, so the grown grammar and the adapter flag declaration must reach switch's params check and its resume crossing.

@history_item n=5 marker=2026-11-30-version-done-check
**2026-11-30-version-done-check** — ~ decision/switch-refusal-order (the running-turn rung reads another switch busy only from its request to the new child's session-start) and held it PROVISIONAL. It also dropped decision/frame-verb-check-order's why, which counted verbs, because inventories belong to the test file, not the master. Trap: a row's count of callers goes stale when a verb is added.

@history_item n=6 marker=2026-11-30-agent-adapter-seam
**2026-11-30-agent-adapter-seam** (Input Validation; Authentication & Authorization) — + decision/agent-contract-shared-validators: response parsing, the closed dialog kind and behaviour enums and typed_text live in the contract crate viola-agent, and adapters re-export them. Landed PROVISIONAL on OF-3. It also ratified the switch-refusal-order rung. This is the precedent for where an adapter-agnostic declaration (the launch profile's shape) lives: in viola-agent, beside the other contract validators.

@history_item n=7 marker=2026-12-01-agent-selection-and-kind
**2026-12-01-agent-selection-and-kind** (Input Validation, Threat Model Summary, Authentication & Authorization, Data Protection) — ~ decision/open-closed-argument-allowlist (--agent claude), ~ hook-unknown-event-silent-exit (an --agent word outside the set exits 0 silently), ~ agent-contract-shared-validators (the agent kind enum is in viola-agent; the row was set standing on OF-3), ~ cli-input-trust-boundary (agent-kind check), ~ launch-flags-checked (run's --agent a closed agent word), + agent-kind-authenticates-nothing, + agent-kind-kept-to-snapshot-and-event-log. These are the rows of the one-adapter world this chunk declares a profile for: only claude is accepted, so the second-adapter clauses wait. A new cli-input-trust-boundary check (the model grammar) must be added beside the agent-kind check.

@history_item n=8 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** (Input Validation, Threat Model Summary, Authentication & Authorization, Data Protection) — + decision/open-closed-argument-allowlist, + open-terminal-direct-spawn (the terminal resolved on the caller's PATH, a direct spawn, a closed argv one element per value), and ~ decision/hyprctl-read-deadline (hyprctl resolved on PATH, the R8 strip's names removed on the wrapper's read). This is where open's terminal argv and its PATH resolution are fixed. Scope clause 4 keeps the user's program resolution on open and up. A model word carrying `/` or `:` must stay one argv element on open's terminal argv. The hyprctl child already reuses the R8 strip's names, so the strip's split into two tiers must say which tier that read takes.

@history_item n=9 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Input Validation, Threat Model Summary, Authentication & Authorization) — ~ decision/open-terminal-direct-spawn (up spawns its terminal through open's shared direct spawn, starting only the pinned viola revive <name> --origin in the recorded cwd), ~ run-window-flags-checked, ~ contract/revive-arguments/id, and the cwd-on-argv crossing (a widening held as a fork of its own, ratified 2026-11-24). Precedent: a new value crossing onto a terminal's argv was asked as its own fork. The up path's revive re-reads the recorded launch pair under the grown grammar (scope premise (e)).

@history_item n=10 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (child program resolution; the R8 strip) — viola run resolves a given path as given and a bare name on PATH and hands portable-pty an absolute path, with ProgramNotFound the one refusal (decision/run-resolves-absolute-program; the .cmd/.bat refusal retired). Separately, every inherited CLAUDE* name, matched exactly, is removed except a claude_env_keep name, with the identity floor always stripped and the Windows registry reader retired. This is today's resolution and strip, which scope premises (b) and (c) must state before the strip becomes two tiers. Removing a name from the child's environment must not break the user's own resolution of claude on PATH.

@history_item n=11 marker=2026-09-25-pty-wrapper-on-windows
**2026-09-25-pty-wrapper-on-windows** — the origin of contract/config-json/claude-env-keep (at most 32 names matching ^CLAUDE[A-Z0-9_]*$, rejected whole when bad, an identity-floor name ineffective) and of R8 as a prefix rule plus the identity floor, names only. It was ratified as a boundary widening. Splitting the strip into the adapter's set and viola's CLAUDE floor keeps claude_env_keep's pattern CLAUDE-only. Any change to what the keep list can admit is the same widening class.

@history_item n=12 marker=2026-10-07-live-rows-and-paste-shapes-on-the-dev-host
**2026-10-07-live-rows-and-paste-shapes-on-the-dev-host** (Secret Management, the identity floor) — a Linux dev-host reading of the CLAUDE names the CLI hands a hook (12 names, four outside the floor: CLAUDE_ENV_FILE, CLAUDE_PLUGIN_DATA, CLAUDE_PLUGIN_ROOT, CLAUDE_PROJECT_DIR). The floor stayed as it was because those names are not identity names, and the prefix rule already removes them. Standing rule: another names probe needs its own showing. This is the founder's ruling on what the CLAUDE floor is and why, which scope premise (b) must close.

@history_item n=13 marker=2026-11-20-harness-prefix-and-identity-floor-ledger-rows
**2026-11-20-harness-prefix-and-identity-floor-ledger-rows** (Secret Management, Input Validation, Data Protection) — − decision/identity-floor-eleven-names → + decision/non-identity-hook-names (the floor grew to thirteen names; the four hook names stand off the floor), + decision/env-probe-names-and-counts-only, ~ contract/artifact-canary-scan-classes/claude-stripped (no needle count), ~ capture-arms-isolated (names-only env read). Trap: a row that counts the floor's names goes false when the floor moves. The floor tier this chunk declares must keep the four non-identity names off it and keep every probe names-only.

@history_item n=14 marker=2026-11-17-trust-record-ledger-row
**2026-11-17-trust-record-ledger-row** (Secret Management) — ~ decision/r8-claude-env-strip, credential-strip-by-name-only, env-not-config-channel and no-stored-secrets, each gaining one exception: verify reads CLAUDE_CONFIG_DIR's value, and only when claude_env_keep keeps that name. This is the one place the strip reads a value, a ratified bounded exception. The two-tier strip must keep reading names only and keep that exception the only value read.

@history_item n=15 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** (Secret Management, Data Protection, Input Validation) — extended the CLAUDE_CONFIG_DIR value-read exception of r8-claude-env-strip, credential-strip-by-name-only, env-not-config-channel and no-stored-secrets from verify to the start of run and revive, which share the config resolution. Ratified 2026-11-22. The start this chunk reworks is the site of that read, so the adapter's strip tier and the floor must leave it exactly as ruled.

@history_item n=16 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** (Input Validation, Secret Management, Anti-Patterns Universal) — NO_COLOR, TERM and COLORTERM joined the admitted env set as a ratified widening. Standing NEVER: another seam or environment read without its own Decisions Log entry (decision/new-env-read-needs-log-entry). The scope bars any env var read as configuration. Any env read the adapter profile adds, such as a default pair from the environment, would be this ban's widening.

@history_item n=17 marker=2026-09-26-local-linux-pre-push-gate
**2026-09-26-local-linux-pre-push-gate** (Input Validation, Anti-Patterns Universal) — the FAKE_AGENT_PUMP_DELAY_MS seam: fake-agent only, compiled out of release, switching off no control. It also added the NEVER on another seam without a Decisions Log entry. This is the origin of decision/test-seams-fake-agent-only and no-control-switch-off: no adapter declaration may introduce a seam or a switch that loosens the strip or the floor.

@history_item n=18 marker=2026-09-28-hook-perf-gate
**2026-09-28-hook-perf-gate** — the second test seam, FAKE_AGENT_HOOK_PANIC, under the same fake-agent-only rule, so the env carve-outs became two. Together with the colour facts these are the only standing environment carve-outs (decision/controls-not-switchable except).

@history_item n=19 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** (Input Validation, Threat Model Summary) — revive launches the fixed program claude by name on its own PATH in the recorded cwd. The session id crosses onto the child's argv as one element built only by viola_agent_claude::resume_args, after --plugin-dir and before the words after --. That crossing was ratified separately on 2026-10-10. This is the precedent for the launch-pair crossing's position and builder, and for revive re-reading a recorded value onto argv. The recorded launch pair crossing onto a resumed child must keep that order under the adapter declaration.

@history_item n=20 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — the claude agents --json child of list, revive's preflight and verify Run B: a direct spawn under the R8 strip, stdout bounded, killed at 5 s, parsed into rows or the closed AgentsFailure. claude is resolved by run::resolve_program from the caller's current directory. This is the origin of decision/claude-agents-read-fail-open and claude-agents-resolved-from-path, a further child that takes the strip. The strip's split into tiers must say which tier this child takes.

@history_item n=21 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** (the mcp process spawns claude agents --json) — the MCP list tool makes one claude agents read per call through list's board path, its output untrusted and bounded by MAX_FRAME. Ratified as a widening: a new process spawning claude. This adds a caller of decision/claude-agents-resolved-from-path, so the resolution must hold for this caller as well.

@history_item n=22 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (Input Validation) — ~ decision/claude-agents-resolved-from-path: viola console joins the callers that resolve claude for claude agents --json on the caller's PATH. The callers list is now list, revive, adopt, MCP list and console. Any change to how the adapter declares its program reaches each of them.

@history_item n=23 marker=2026-12-01-hook-and-readiness-seam
**2026-12-01-hook-and-readiness-seam** (Input Validation) — ~ decision/claude-agents-read-fail-open: the live listing crosses the agent contract as a closed list whose failure is the words oversize or malformed alone, with no upstream text crossing. Precedent from the adapter seam: what crosses the contract is closed words. The launch profile's declaration should cross the contract in the same closed form.

@history_item n=24 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Input Validation, Threat Model Summary) — + decision/console-typed-text-as-data (switch's words only as --effort= or --model= values, never as flags, and open's typed name as one argv element), and ~ decision/child-path-trust except (the console's action children are viola's own executable, never a PATH lookup). A typed model word with `/` or `:` reaches switch as an --model= value. The grown grammar must still be checked by the verb, and the console must not strip or rewrite the word.

@history_item n=25 marker=2026-11-14-hyprland-seam
**2026-11-14-hyprland-seam** (Input Validation) — ~ decision/shared-validators-in-core except (the Hyprland window Address validator lives in the seam crate), ~ parser-fuzz-scope (adds the hyprctl reply parsers), + decision/hyprctl-read-deadline. This is the first named exception to validators living in viola-core. The model-word validator's home, viola-core or the Claude adapter crate (scope "Surfaces touched"), must be either the core or a named exception.

@history_item n=26 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** (Input Validation) — ~ decision/shared-validators-in-core except (adds the Claude transcript path shape check in the Claude adapter crate, which the hook and the wrapper both call). The row's except grew to its cell bound, which is why the effort-word check took a sibling row. Trap: putting the model-word check in an adapter crate needs a sibling row, not more text in this except.

@history_item n=27 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (Error Handling, Input Validation) — viola_agent_claude::Refusal was folded into AgentError (resolve_program's refusals are fixed-message AgentError variants), the error-bodies census was added (product_error_writers_are_each_named, thiserror_messages_interpolate_nothing), and viola_core::is_code_word was introduced. A refusal for a bad model word, or a new adapter error, must have a fixed Display with no interpolation and must be named in the census. Trap for later sweeps: a bare `Refusal` token also matches other types, so search by the backticked name.

@history_item n=28 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** (Input Validation) — the bounded-reader census tests/contract_bounded_readers.rs (product_readers_are_each_bounded_or_named), with reads of viola's own executable named as not external input. It also banned serde_json's unbounded_depth. Any new read the profile adds, such as a recorded launch line or config read under the new grammar, must be bounded in its statement or named.

@history_item n=29 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (Input Validation; ratifications) — ~ decision/config-cannot-disable-controls: no configuration value makes the dialog hold zero or unbounded or lifts the unverified CLI gate, and an identity-floor name in claude_env_keep has no effect. It also ratified every Epoch 4 mark, the strip's CLAUDE_CONFIG_DIR exceptions among them. The scope adds no config key. A declared default pair must not become a configuration channel that weakens a control, and the floor stays unconfigurable.

@history_item n=30 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** (Input Validation) — ~ decision/config-cannot-disable-controls (the budget clause left with the gate), and five_hour and seven_day dropped from config.json. This shows the row's current wording and that config keys are retired, not left inert. Neither this chunk nor the profile adds a config key.

@history_item n=31 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (the home tree checked at run and revive's start; the snapshot readers on read_snapshot_or_replay) — check_home_tree runs before the wrapper log opens, and a refusal is exit 1 with no log, line or child. The classified snapshot read and the replay are the only product snapshot reads. These are the origins of decision/home-tree-strict-modes-before-log and classified-snapshot-read-only. The reworked start must keep these checks first, and any reading of a recorded launch pair (scope premise (e)) goes through the classified read or the replay.

@history_item n=32 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (a refused socket directory at a hook and at a start) — socket_dir_ready runs before any snapshot, child or bind, and run and revive's start exit 1 socket-dir-refused (decision/run-refuses-socket-dir-before-start). The start's order of checks is fixed. Injecting the adapter's flags and defaults must happen after these checks, never before.

@history_item n=33 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** (Error Handling) — ~ decision/cli-frame-verbs-strict-modes-first (adds focus; later switch joined it), and a correction: a row listing verbs went false when focus was put in the home-tree list instead of the instance-check list. Trap: put switch's grammar change only in the rows of the check it actually runs.

@history_item n=34 marker=2026-10-05-real-cli-verify-probes
**2026-10-05-real-cli-verify-probes** (Threat Model Summary, child spawning) — verify's interactive claude PTY children are direct spawns under the R8 strip at 80×24 and paste only compiled literals. This is the origin of decision/verify-children-direct-spawn. verify's children are another site of the strip, so the two-tier strip must state the tier each verify child takes.

@history_item n=35 marker=2026-11-21-cross-session-prefix-ledger-row
**2026-11-21-cross-session-prefix-ledger-row** (Threat Model Summary) — ~ decision/verify-children-direct-spawn: Run B's settings take a compiled accept literal, and the sender's prompt holds compiled literals and the composed uds address alone. Ratified. This is the current text of a picked row the strip split touches.

@history_item n=36 marker=2026-11-28-the-fleet-on-the-founder-s-host
**2026-11-28-the-fleet-on-the-founder-s-host** (Anti-Patterns) — ~ decision/refusals-never-block-human except: the fleet console shows a refused action's own refusal lines to the human who typed it, with no origin change. Ratified on the F-R answer. A bad model word typed in the console reaches the human only as the verb's own refusal line.

@history_item n=37 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** (Input Validation, revive --json) — revive's machine documents are closed codes, never a path or pid, and --list prints only session-shaped ids. This is the origin of decision/refusals-hold-no-paths-pids-ids. Because the grown model grammar admits `/` and `:`, a path-shaped model word must never be echoed in a refusal line or hint; the after-dashes refusal already echoes none of the caller's words.

@history_item n=38 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** (Anti-Patterns, Input Validation) — ~ decision/snapshot-written-only-by-wrapper why (the endpoint in it decides where clients connect), ~ max-frame-shared-cap, and the statusline shell-out removed, so viola runs no shell at all. This is the current text of picked rows. The launch flags must keep crossing only through direct spawns, never a shell, with only the wrapper writing the snapshot's launch field.

@history_item n=39 marker=2026-10-09-inner-cr-and-crlf-in-a-sent-text
**2026-10-09-inner-cr-and-crlf-in-a-sent-text** (Input Validation, Anti-Patterns Input) — after validation the typed text rewrites CR and CR LF as LF, with "reject, don't strip" standing. Standing rule: typing any character the received text did not hold, other than this LF, is a new class that needs its own ruling. This is the governing precedent for decision/refused-text-never-stripped and reject-dont-strip-paste-text: a model word holding a refused character is refused whole, never normalised.

@history_item n=40 marker=2026-10-07-a-send-ending-in-a-newline-is-confirmed
**2026-10-07-a-send-ending-in-a-newline-is-confirmed** (Input Validation, Anti-Patterns Input) — "reject, don't strip" is kept for refused characters, with the trailing-LF removal ruled not to be that stripping. Standing rule: any other removal from a sent text needs its own ruling. This is the origin of the reject-don't-strip rows among the picked anti-patterns.
