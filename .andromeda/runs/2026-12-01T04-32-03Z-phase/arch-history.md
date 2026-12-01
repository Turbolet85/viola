@history_item n=1 marker=2026-11-30-agent-adapter-seam
**2026-11-30-agent-adapter-seam** (Established Decisions: 3 row(s)) — retired decision/claude-first-no-adapter-trait for decision/claude-first-behind-adapter-contract: Claude is the one adapter of the agent contract, and other layers speak normalised events. The contract's home crate was deliberately left unnamed as OF-3, the operator's word owed. This is the row the agent-kind type and `--agent claude|generic|agy` sit on, and it is why OF-3 must stay "a path change either way". A Claude-specific kind name must not leak outside viola-agent-claude.

@history_item n=2 marker=2026-11-30-agent-adapter-seam
**2026-11-30-agent-adapter-seam** (Occupied Resources: name/crate/viola-agent; Infrastructure Patterns: decision/agent-contract-crate-direction) — registered the viola-agent crate and its direction: it depends on viola-core alone among viola crates, and the root bin, viola-agent-claude and viola-mcp depend on it. Both are PROVISIONAL on the delegate's OF-3 word. Placing the kind type in viola-agent or in viola-core decides who can name it: the snapshot and replay live in viola-state, and the board read model must stay Claude-free.

@history_item n=3 marker=2026-11-30-agent-adapter-seam
**2026-11-30-agent-adapter-seam** (Infrastructure Patterns: sync-crates-tokio-free, mcp-dependencies; Occupied Resources: fake-agent-feature-on-named-members) — added viola-agent to the tokio-free sole-root sync crates and to the crates carrying a code-free fake-agent feature. It also re-pointed viola-mcp onto viola-agent with no normal edge to viola-agent-claude. A kind type or parse helper added to viola-agent must keep that crate sync and std-only, and must give viola-mcp no reason to take viola-agent-claude back.

@history_item n=4 marker=2026-11-30-agent-adapter-seam
**2026-11-30-agent-adapter-seam** (Conventions / Established Decisions: one-error-enum rows) — AgentError moved to viola-agent, and viola-agent-claude now declares no error enum of its own. If refusing an unknown agent word needs a typed error, it belongs in viola-agent's AgentError or viola-core's closed sets, never as a new enum in viola-agent-claude.

@history_item n=5 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** (Standard Contracts: 4 row(s) + 6 row(s)) — this is the closest precedent for recording a per-start fact in both the snapshot and the events log. It added the wrapper-appended, log-only `launch` kind after `lineage` at every start, the optional snapshot `launch?` field with no `v` move, and the replay's last-line rule (decision/snapshot-replay-log-fields-only, contract/snapshot-envelope/unreadable-snapshot). It also added list items `model?`/`effort?`. The kind's snapshot field, its log line and the replay of an older log with none (read as `claude`) follow this shape.

@history_item n=6 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** (Occupied Resources: 5 + 6 row(s); Conventions: 3 row(s); Established Decisions: 2 + 1 row(s)) — added run `--model`/`--effort` (a bad value is a usage error, exit 2), revive's override, then record, then default for the pair (decision/revive-pair-from-record), and revive-in-place keeping the recorded pair. It also added the flag literals in the agent crate and contract/child-argv/launch-pair. This is the precedent for a new run flag with a closed value set refused as clap exit 2, and for revive replaying a recorded start fact.

@history_item n=7 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** (Standard Contracts: 4 + 4 + 3 row(s); Conventions: 2 row(s)) — added the `lineage` kind, which is wrapper-appended and log-only. It added the snapshot `lineage?`, lineage recovered by replay, the list item `parent?`/`role?` and the `links?` payload member, all additive with no `v` move. Every snapshot and replay field list this chunk extends (contract/instance-snapshot/data, unreadable-snapshot, wrapper-events-log-only) was last widened here and in the model/effort chunk.

@history_item n=8 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** (Established Decisions: 2 row(s); Occupied Resources: run --parent / run --role) — added decision/lineage-label-only, so no wheel, link, send or answer path reads the declared lineage, held by a source census. It also made revive keep the recorded parent and role. It is a reminder that a recorded label must state who reads it. This chunk's kind is the first recorded fact meant to steer later behaviour (the revive and up per adapter), so its readers must be named.

@history_item n=9 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** (Standard Contracts: 4 + 7 row(s); Conventions: 3 row(s); Occupied Resources: 5 row(s)) — landed `viola open`: contract/cli-verbs/open, its exit codes (2: a clap error, any word after `--` but `claude` alone, or a parent equal to the name), and the hidden run `--origin`/`--place`. It also added the `window` kind and snapshot field, with its replay rule. `--agent` on open must thread into open's closed argv to the `viola run` it spawns. The "only `claude` after `--`" usage rule is the one that `generic`/`agy` would collide with.

@history_item n=10 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Established Decisions / Conventions / Occupied Resources) — landed `viola up` re-opening gone instances through `viola revive` in a new terminal. It added revive's hidden `--origin` and made lineage-label-only name up as the parent's one reader. Up and revive are among the readers whose output must stay unchanged for a `claude` instance. Making them act per kind is the later "Revive and up per adapter" entry.

@history_item n=11 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (Established Decisions / Standard Contracts / Conventions / Occupied Resources) — added adopt as a third start through run's start path. It hands and records the launch pair, refuses a live or stale name, and its start is silent at the catch site. Adopt starts an instance too, so every recorded-at-start field (now the kind) must land on its start the same way, or say why not.

@history_item n=12 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** (Standard Contracts: 4 + 2 row(s); Established Decisions: 5 row(s)) — made a switch respawn the child in place. It re-appends `launch` (and `window`) after the reap, rewrites the snapshot's `launch` and `child_pid`, and resumes the same session id. A per-kind record written once at start has to survive a switch's respawn and its snapshot rewrite unchanged.

@history_item n=13 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** (Established Decisions: decision/run-start-order) — moved the start order to: resolve the program, collision, pin, version gate, bind, any automatic verify, the trust record on a verified verdict, the first snapshot, heartbeat and start events, then spawn. Where the kind enters the start (before the first snapshot and its start events) is placed against this order. Version gate, verify and trust are all Claude-specific steps that a non-claude kind would later skip.

@history_item n=14 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (the home-tree check before the start's and verify's log) — every start runs check_home_tree before its wrapper log opens. A refusal is exit 1, no log and no line, because opening a log narrows the home. This is the trap for placing the unknown-agent refusal: it must come before any home read or log, like the existing clap exit-2 refusals, so it is never mistaken for a post-check exit-1 refusal.

@history_item n=15 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (the hook's instance check before anything under the home) — the hook takes its instance only after canonical/trusted. Otherwise it exits 0 at once, with no config or stdin read and no line or frame, and the `--capture` arm runs ahead of the check. `--agent` on `viola hook` must keep this order, and it can never refuse with exit 2: hooks fail open and always exit 0 (contract/viola-hook-exit-codes/0). An unknown agent word on hook therefore needs a fail-open reading, not a usage error.

@history_item n=16 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** (Conventions: 2 row(s)) — widened decision/protocol-version-bump-rule's exception: removing fields kept every own-format `v` at 1. It also set contract/hook-to-kind-map/hook-statusline: a retired hook word takes the unknown-event exit 0 and reads and writes nothing. Adding the kind is additive (no `v` bump). The unknown-word-on-hook precedent is exit 0 doing nothing, which bears on how `viola hook --agent <unknown>` must behave.

@history_item n=17 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** (Cross-cutting Patterns: decision/mixed-version-tolerance; Conventions: retired-exit-codes-never-reused) — set the rule that an older writer's snapshot and log read whole, with unknown and removed keys skipped. It also fixed that a retired exit code is never reused. "An older snapshot or log without a kind replays as `claude`" rests on mixed-version tolerance. Any new refusal code for an unsupported agent must not reuse exit 11.

@history_item n=18 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (the snapshot readers moved onto the replay: six product readers) — every product snapshot reader goes through read_snapshot_or_replay. A replayed snapshot carries only the log-derived fields. The kind is read back through these replay readers: it must be recoverable from the events log (or default to `claude`) so a replayed snapshot does not lose it.

@history_item n=19 marker=2026-11-28-fleet-a11y-verification
**2026-11-28-fleet-a11y-verification** (Infrastructure Patterns: board-read-model-shape, one-gone-reader) — the board read model stays sync, std-only and Claude-free. One gone reader serves up and the console, and its type carries cwd as the named exception. Whether list --json, MCP list or the console board shows the kind is P3's reading. Any kind the board carries must be agent-neutral, and showing it per kind is the later "Mixed-fleet board and console" entry.

@history_item n=20 marker=2026-11-15-api-error-turn-end
**2026-11-15-api-error-turn-end** (Conventions: contract/turn-end-cause/cause-set) — placed a new closed word set (TurnEndCause) in viola-core beside UnreachableCause, with no Claude-specific name. This is the precedent if the agent kind becomes a closed set in viola-core rather than in viola-agent: kebab-case wire words from a closed set, added only in viola-core (decision/event-kinds-agent-neutral, decision/wire-enum-values-kebab-case).

@history_item n=21 marker=2026-09-27-hooks-to-normalised-events
**2026-09-27-hooks-to-normalised-events** — hooks.json registers exec-form entries (`"command": "@@VIOLA_BIN@@"`, `"args": ["hook", "<kebab event>"]`), and the pinned plugin is rewritten at every start. If `--agent` reaches `viola hook` through the plugin's argv, the rendered hooks.json changes. Its byte-stability across starts, and the default `claude` with no flag behaving exactly as before, must both hold.
