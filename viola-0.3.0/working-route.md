# Working Route — viola-0.3.0

### Epoch 1 — Foundation

[2026-11-30-agent-adapter-seam] Agent adapter seam — one adapter contract behind run, hook, revive, up and MCP; Claude first; new crates under deny, tokio ban, sync list, fake-agent (v3-01)
[2026-12-01-hook-and-readiness-seam] Hook parsing and readiness behind the seam — hook events, dialog answers, send gating and confirmation, the live-session listing through the adapter contract (v3-01)
[2026-12-01-agent-selection-and-kind] Agent selection and kind — `--agent claude|generic|agy` on run, open, hook, `claude` default; kind in snapshot and events log, older state read `claude` (v3-02, v3-04)
[2026-12-01-hook-delivery-waits-for-the-append] Hook delivery waits for the append — `viola hook` exits only after the wrapper's append, inside its deadline; five wire rows re-written; a fail-open detail past the deadline  CARRY: OF-4 arm A, the operator's own answer «Хук ждёт записи (Recommended)», relayed verbatim: `deliver` sends `hook.event` as a request bounded by the hook's 750 ms deadline and answered by the wrapper's existing null reply after the append — a boundary widening he was told of (a reply crosses back to the hook), five standing wire rows re-written, a new fail-open detail for a hook past its deadline, each spine hook slower inside its deadline; its subject is residual `res-wmwjrte7` (the product hook-order race; hypothesis: the awaited append orders the pair) and the case `hook_stop_failure_names_the_cause_of_each_cli_error_word` (tests/hook_events.rs), untouched until this entry, which read two of 15 causes swapped once (chunks/2026-11-30-agent-adapter-seam/evidence/operator-32-pre-push.txt) and green since — a red on that case alone is recorded beside this carry, never re-run for green; placed directly after «Agent selection and kind» by the overseer, technical (`viola emit` in Epoch 3 builds on the same delivery) (chunks/2026-12-01-agent-selection-and-kind/inputs/I2-relay-agent-kind-p3.md.txt)
Launch profile per adapter — declared model and effort defaults; adapter strip plus the CLAUDE floor, names only; closed model grammar with `/` `:` (v3-05, v3-06)
Diagnostics schema for adapters — new process role, child subject, emitted-kind and parser words through Decisions Log entries; event enum and schema kept equal
Harness boot per adapter — `--agent` on boot; readiness and status per adapter kind; unstamped sessions; a fake stand-in program on a test PATH
Claude default proved unchanged — every claude test, ledger row and stamp green over the seam; one live drive at the operator's cap (v3-03)

### Epoch 2 — The generic worker bridge

Generic worker start — `--agent generic -- <program>` on run and open: wheel, placement, focus, list; zero viola bytes; no Claude version; open's allowlist updated (v3-07)  CARRY: v3-02's remaining part — the agent word `generic` on run, open and hook, with its adapter, toward the acceptance «each accept the three agent choices»; «Agent selection and kind» accepted `--agent claude` alone on the operator's own K2 answer «По слову на адаптер» (chunks/2026-12-01-agent-selection-and-kind/inputs/I2-relay-agent-kind-p3.md.txt)
Generic send — validated text pasted, then a separate submit after a driver-side settle; human refusals kept; `unconfirmable` readback without an emitter (v3-08)
Generic output tail — bounded escape-stripped output since the last send, controls escaped, never logged; stripper under proptest and fuzz; served by `last` (v3-09)

### Epoch 3 — The normalised hook seam

`viola emit` lifecycle kinds — hidden verb; closed schema on bounded stdin, wrapper re-validates; hook's fail-open and perf contract; fuzzed; frame-verb rows, `.lock` owner (v3-10)
Emitted session and last message — closed-shape session id, replaced on reset; last message and cause before the tail; nested children ignored; emitted submit confirms (v3-11)
Emitted blocking dialogs — question, permission, plan held to the dialog hold, answered on CLI and MCP with closed answers; codes-only lines; empty on expiry (v3-12)

### Epoch 4 — The agy profile

`agy` declarative profile — generic bridge, program `agy` with a fake stand-in; own strip; closed-shape session-id resume as one argument; session-start readiness; project untouched (v3-13)  CARRY: v3-02's remaining part — the agent word `agy` on run, open and hook, with its adapter, toward the acceptance «each accept the three agent choices»; «Agent selection and kind» accepted `--agent claude` alone on the operator's own K2 answer «По слову на адаптер» (chunks/2026-12-01-agent-selection-and-kind/inputs/I2-relay-agent-kind-p3.md.txt)
`agy` hook shim — hand-installed repository plugin calling `viola emit` by absolute path; unwrapped no-op; subagent filter; scrubbed fixtures, drift and shim suites (v3-14)

### Epoch 5 — The mixed fleet

Mixed-fleet board and console — agent kind, a re-parsed word, on `list`, `--json`, MCP, console, captions re-pinned; gone child under parent; console tests split (v3-16)
Revive and up per adapter — by recorded adapter: `claude` as today, `agy` by session id; new closed `up` word and `revive` pair without resume (v3-17)

### Epoch 6 — Polish & ship

Mixed-fleet E2E and a11y over fakes — an overseer driving generic and agy, every surface asserted in CI; console keyboard reach; SC 1.3.2, 1.4.1, 3.3.1, 3.3.3
Live Overseer to visible agy loop — standing rig, rehearsed over fakes in CI; open, send, watch, wait, last, reset, takeover, up; operator's live cap (v3-15)
Version done-check — every v3 capability verified or deferred by name; zero-panic, schema and secret-scan budgets at zero across adapters; residuals re-read
