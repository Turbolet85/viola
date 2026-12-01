# Working Route — viola-0.3.0

### Epoch 1 — Foundation

[2026-11-30-agent-adapter-seam] Agent adapter seam — one adapter contract behind run, hook, revive, up and MCP; Claude first; new crates under deny, tokio ban, sync list, fake-agent (v3-01)
[2026-12-01-hook-and-readiness-seam] Hook parsing and readiness behind the seam — hook events, dialog answers, send gating and confirmation, the live-session listing through the adapter contract (v3-01)
[2026-12-01-agent-selection-and-kind] Agent selection and kind — `--agent claude|generic|agy` on run, open, hook, `claude` default; kind in snapshot and events log, older state read `claude` (v3-02, v3-04)  CARRY: v3-01 is claimed by the entry that follows the operator's OF-1 answer (this entry, once he answers), never before it; «Hook parsing and readiness behind the seam» moved every session path behind the agent contract and claimed nothing. The five points the strict reading would still fail: (1) the root `viola` crate names `viola_agent_claude` in the 11 host-half files (`src/agent.rs`, verify, the version gate, auto-verify, the trust record, the marketplace, the fake agent, the tracing target list, the hook capture arm) and depends on it normally in the root `Cargo.toml`; (2) 10 files under `tests/` name it; (3) the test-only `viola-e2e` names it; (4) `plugin/hooks/hooks.json` and the diagnostics `hook_event` enum carry Claude's ten hook words (owed to «Diagnostics schema for adapters»); (5) the root log words `claude-agents-json` and `agents-probe` stay. The census line: the census in `tests/contract_agent_seam.rs` walks neither `tests/` nor the root manifest, by construction; adding `rs_files(&root().join("tests"), &mut sources);` to `walked()` makes it walk `tests/`, red at once (10 test files name the adapter, and the census file spells both crate names), and the root manifest needs `manifests.push(root().join("Cargo.toml"))` beside it; that file's module doc still says the list holds «the session paths the second part of the seam still owes», stale since this chunk (chunks/2026-12-01-hook-and-readiness-seam/inputs/I3-relay-1.md.txt)  CARRY: the hook-order red (OF-4, re-pinned from «Hook parsing and readiness behind the seam», which took neither arm on the overseer's ruling) — `hook_stop_failure_names_the_cause_of_each_cli_error_word` (tests/hook_events.rs) read two of 15 turn-end causes swapped at «Agent adapter seam»'s pre-push (chunks/2026-11-30-agent-adapter-seam/evidence/operator-32-pre-push.txt); green in this chunk's pre-push and CI. Until the operator answers it stands on this entry, both arms named: arm A — `deliver` sends `hook.event` as a request bounded by the hook's 750 ms deadline and the wrapper's existing null reply after the append, five standing wire rows rewritten, a new fail-open detail for a hook past its deadline, and it may read as a boundary widening; arm B — the test reads its 15 causes as counts per cause, one expectation moved, the product race left standing. It moves to the entry that takes his answer; a red on that one case alone is recorded beside this carry, never re-run for green (chunks/2026-12-01-hook-and-readiness-seam/inputs/I2-relay-hook-seam-p3.md.txt)  CARRY: the operator's word owed on OF-1 (how v3-01's «no crate outside the adapters names a Claude behaviour» reads — it decides this entry's claim above) and OF-3 (the contract in `viola-agent` against `decision/second-agent-sibling-crate`, which stands unamended, the contradiction named); four rows landed provisional on OF-3, and the expected amendment of `decision/claude-first-behind-adapter-contract` naming the paths that cross the contract was not landed (fit read it `not_master`; the delegate's approval waits for his word) (.andromeda/runs/2026-11-30T23-13-25Z-phase/founder-forks.md)  CARRY: placement PROVISIONAL of «Hook parsing and readiness behind the seam» (OF-2, the split and its slot) — built and completed in the slot the delegate gave it, directly after «Agent adapter seam»; the operator's own word owed as a ratification of that split (chunks/2026-11-30-agent-adapter-seam/inputs/I7-wrap-adapter-seam-directive.md.txt)
Launch profile per adapter — declared model and effort defaults; adapter strip plus the CLAUDE floor, names only; closed model grammar with `/` `:` (v3-05, v3-06)
Diagnostics schema for adapters — new process role, child subject, emitted-kind and parser words through Decisions Log entries; event enum and schema kept equal
Harness boot per adapter — `--agent` on boot; readiness and status per adapter kind; unstamped sessions; a fake stand-in program on a test PATH
Claude default proved unchanged — every claude test, ledger row and stamp green over the seam; one live drive at the operator's cap (v3-03)

### Epoch 2 — The generic worker bridge

Generic worker start — `--agent generic -- <program>` on run and open: wheel, placement, focus, list; zero viola bytes; no Claude version; open's allowlist updated (v3-07)
Generic send — validated text pasted, then a separate submit after a driver-side settle; human refusals kept; `unconfirmable` readback without an emitter (v3-08)
Generic output tail — bounded escape-stripped output since the last send, controls escaped, never logged; stripper under proptest and fuzz; served by `last` (v3-09)

### Epoch 3 — The normalised hook seam

`viola emit` lifecycle kinds — hidden verb; closed schema on bounded stdin, wrapper re-validates; hook's fail-open and perf contract; fuzzed; frame-verb rows, `.lock` owner (v3-10)
Emitted session and last message — closed-shape session id, replaced on reset; last message and cause before the tail; nested children ignored; emitted submit confirms (v3-11)
Emitted blocking dialogs — question, permission, plan held to the dialog hold, answered on CLI and MCP with closed answers; codes-only lines; empty on expiry (v3-12)

### Epoch 4 — The agy profile

`agy` declarative profile — generic bridge, program `agy` with a fake stand-in; own strip; closed-shape session-id resume as one argument; session-start readiness; project untouched (v3-13)
`agy` hook shim — hand-installed repository plugin calling `viola emit` by absolute path; unwrapped no-op; subagent filter; scrubbed fixtures, drift and shim suites (v3-14)

### Epoch 5 — The mixed fleet

Mixed-fleet board and console — agent kind, a re-parsed word, on `list`, `--json`, MCP, console, captions re-pinned; gone child under parent; console tests split (v3-16)
Revive and up per adapter — by recorded adapter: `claude` as today, `agy` by session id; new closed `up` word and `revive` pair without resume (v3-17)

### Epoch 6 — Polish & ship

Mixed-fleet E2E and a11y over fakes — an overseer driving generic and agy, every surface asserted in CI; console keyboard reach; SC 1.3.2, 1.4.1, 3.3.1, 3.3.3
Live Overseer to visible agy loop — standing rig, rehearsed over fakes in CI; open, send, watch, wait, last, reset, takeover, up; operator's live cap (v3-15)
Version done-check — every v3 capability verified or deferred by name; zero-panic, schema and secret-scan budgets at zero across adapters; residuals re-read
