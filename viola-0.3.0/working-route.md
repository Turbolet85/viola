# Working Route — viola-0.3.0

### Epoch 1 — Foundation

[2026-11-30-agent-adapter-seam] Agent adapter seam — one adapter contract behind run, hook, revive, up and MCP; Claude first; new crates under deny, tokio ban, sync list, fake-agent (v3-01)
[2026-12-01-hook-and-readiness-seam] Hook parsing and readiness behind the seam — hook events, dialog answers, send gating and confirmation, the live-session listing through the adapter contract (v3-01)
[2026-12-01-agent-selection-and-kind] Agent selection and kind — `--agent claude|generic|agy` on run, open, hook, `claude` default; kind in snapshot and events log, older state read `claude` (v3-02, v3-04)
[2026-12-01-hook-delivery-waits-for-the-append] Hook delivery waits for the append — `viola hook` exits only after the wrapper's append, inside its deadline; five wire rows re-written; a fail-open detail past the deadline
[2026-12-01-launch-profile-per-adapter] Launch profile per adapter — declared model and effort defaults; adapter strip plus the CLAUDE floor, names only; closed model grammar with `/` `:` (v3-05, v3-06)
[2026-12-01-diagnostics-schema-for-adapters] Diagnostics schema for adapters — new process role, child subject, emitted-kind and parser words through Decisions Log entries; event enum and schema kept equal
Harness boot per adapter — `--agent` on boot; readiness and status per adapter kind; unstamped sessions; a fake stand-in program on a test PATH
Claude default proved unchanged — every claude test, ledger row and stamp green over the seam; one live drive at the operator's cap (v3-03)

### Epoch 2 — The generic worker bridge

Generic worker start — `--agent generic -- <program>` on run and open: wheel, placement, focus, list; zero viola bytes; no Claude version; open's allowlist updated (v3-07)  CARRY: v3-02's remaining part — the agent word `generic` on run, open and hook, with its adapter, toward the acceptance «each accept the three agent choices»; «Agent selection and kind» accepted `--agent claude` alone on the operator's own K2 answer «По слову на адаптер» (chunks/2026-12-01-agent-selection-and-kind/inputs/I2-relay-agent-kind-p3.md.txt)  CARRY: the `launch` line and pair of an adapter that declares no model and effort flags — «Launch profile per adapter» built only the refusal arm no kind reaches (a start `internal-error`, a switch `-32603`), on the operator's wrap directive (chunks/2026-12-01-launch-profile-per-adapter/inputs/I5-wrap-launch-profile-directive.md.txt; the P5 card's «Beyond the plan» row 1)  CARRY: a switch of a session whose RECORDED agent word is outside the closed set takes the default (Claude) adapter's plugin, resume words, flags and default pair and keeps the start's strip, so the keep list and Claude's flags would reach a child of an unknown kind; no test case holds that arm (measured at the «Launch profile per adapter» wrap: src/run/switch.rs `adapter_of_recorded`; revive and up read no recorded word and start `claude`) — decide it with the generic kind (chunks/2026-12-01-launch-profile-per-adapter/inputs/I5-wrap-launch-profile-directive.md.txt, item 3)
Generic send — validated text pasted, then a separate submit after a driver-side settle; human refusals kept; `unconfirmable` readback without an emitter (v3-08)
Generic output tail — bounded escape-stripped output since the last send, controls escaped, never logged; stripper under proptest and fuzz; served by `last` (v3-09)

### Epoch 3 — The normalised hook seam

`viola emit` lifecycle kinds — hidden verb; closed schema on bounded stdin, wrapper re-validates; hook's fail-open and perf contract; fuzzed; frame-verb rows, `.lock` owner (v3-10)  CARRY: the intermittent red of `hook_events` `hook_every_registered_event_lands_as_one_line_of_its_kind` («a hook failed open», the assertion that no `hook-decision` line carries a `detail`), read once under a loaded parallel run at «Hook delivery waits for the append» (implement run 2026-12-01T10-00-30Z, its hook entry); five instrumented runs green since, the slowest reply 131 ms of 750; the failing hook and its detail word UNMEASURED — it stays OPEN and is never closed by a green; at its next red the case's kept home and its role file's `hook-decision` `detail` are read before any mend, and an entry that fires that case keeps a failed home (chunks/2026-12-01-hook-delivery-waits-for-the-append/evidence/measure-red-entry-6.md; chunks/2026-12-01-hook-delivery-waits-for-the-append/inputs/I13-wrap-hook-delivery-directive.md.txt)  CARRY: «Channel debug case reads input-not-ready under a loaded run» — `channel_endpoint` `channel_debug_level_keeps_request_content_out_of_the_role_files` read red once at the baseline of «Hook delivery waits for the append» under a loaded run and green alone in its kept home (0.851 s); its cause unmeasured; placed on this entry by the overseer because it reads the same channel under load, no route entry minted for it; at its next red the kept home is read before any mend (chunks/2026-12-01-hook-delivery-waits-for-the-append/evidence/baseline-red.md; chunks/2026-12-01-hook-delivery-waits-for-the-append/inputs/I13-wrap-hook-delivery-directive.md.txt)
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
