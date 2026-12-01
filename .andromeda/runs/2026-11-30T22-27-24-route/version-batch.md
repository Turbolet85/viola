@version key=viola-0.3.0 source=intent id_scheme=v3-NN
# Viola 0.3.0 — requirements

_Capabilities this version delivers, derived from the operator's intent file `~/viola-0.3.0-intent.md` (the
intent-file path; findings F-01…F-05). Ids are version-scoped (`v3-NN`), opened at 01 by route's ID rule after
0.2.0's `v2-NN`. Each line carries its finding's EXPECT; the matching OBSERVED clause travels into the ledger as
`observed_gap`. A line marked «named widening» widens a standing master row on the operator's own word of 2026-11-30
(`doc:viola-0.3.0/vision` §Boundary widenings); its claiming chunk amends the rows with a Decisions Log entry. A
residual a line absorbs is cited by its `res-…` id._

## (a) The adapter seam

- **v3-01** · The agent adapter seam — every agent-specific behaviour (default program, environment strip, launch arguments, optional plugin, hook parsing, readiness mode, resume arguments) stands behind one adapter seam, apart from the wrapper, the CLI, state, channel, MCP and Hyprland crates; the MCP server's own dependence on the Claude adapter included (per intent F-01; corrected: 36 files and 87 lines of the Claude adapter under `src/`, and `viola-mcp` depends on it).
- **v3-02** · The agent chosen at launch, `claude` by default — `viola run`, `viola open` and `viola hook` take `--agent claude|generic|agy`, defaulting to `claude`, so every existing script and test works as before (per intent F-01).
- **v3-03** · `claude` unchanged under the default — with the default adapter every existing `claude` behaviour, test, `viola verify` ledger row and live drive stays green and unchanged (per intent §Definition of done item 1).
- **v3-04** · The agent kind recorded per instance — each instance records its agent kind in its event log and snapshot, and an older log or snapshot without one replays as `claude` (per intent F-01).
- **v3-05** · Launch defaults and environment hygiene per adapter — the default model and effort apply only to an adapter that declares model and effort launch flags; a non-Claude adapter passes the user's arguments with no Claude flag injected; the environment strip is the adapter's own (`CLAUDE*` for `claude`, `ANTIGRAVITY_*` for `agy`), and the user's own program resolution is kept so shimmed CLIs start under Hyprland and `viola up` (per intent F-01).
- **v3-06** · Provider-prefixed model identifiers — a model identifier of lowercase ASCII letters, digits, `.`, `-`, `/` and `:`, bounded in length with no whitespace or control character, is accepted, so provider-prefixed and local model tags pass; a named widening of the model word that crosses onto the child's command line (per intent F-01).

## (b) The generic worker bridge

- **v3-07** · Any interactive CLI wrapped as a visible worker — `viola run --agent generic <name> -- <program> [args…]` and `viola open --agent generic …` wrap any executable in a visible terminal under the human-wins wheel, Hyprland placement, `focus`, `pause` / `release`, `list` and crash-safe state, with no Claude flag injected, no Claude environment strip forced and no verify stamp required; a named widening of `viola open`'s one-word argv and of v2-08's closed launch allowlist (per intent F-02).
- **v3-08** · A generic send typed and submitted separately — `viola send` to a generic worker types the validated text as a paste followed by a separate submit after a short settle, while the driver holds the wheel and under the human-typing and manual-pause refusals, delivering multi-line prompts and slash commands such as `/clear` and `/compact`; it is confirmed by an emitted prompt-submitted when a shim reports one, else answered ok and unconfirmed — a named widening of the confirmed-send rows (per intent F-02).
- **v3-09** · A generic worker's last output read back — the wrapper keeps a bounded, escape-stripped tail of the worker's output since the last send, with no screen model, and `viola last` serves it whenever no emitted last message was reported (per intent F-02).

## (c) The normalised hook seam

- **v3-10** · `viola emit` lifecycle events — `viola emit <kind>` takes a bounded payload of a closed schema per normalised event kind (session-start, prompt-submitted, turn-ended, session-end, activity) on stdin; a session id is recorded for `revive` / `up` and replaced cleanly when an in-window reset starts a fresh conversation; a turn end's bounded last message and closed cause feed `viola last` ahead of the output tail; it resolves the instance, runs the strict-modes and server checks before any frame, fails open silently, and logs no secret or upstream text — a named widening (a new stdin trust boundary) with its security-plan Decisions Log entry; the frame-verb master rows that count or list the verbs are reconciled, and who removes a socket directory's `.lock` sibling is ruled (per intent F-03; res-7d4qlbcp, res-rno4bx4v).
- **v3-11** · A nested child never speaks for its root session — a subagent that inherits its parent's instance never replaces the parent's recorded session id nor ends the parent's turn, while a fresh root session after a reset is accepted (per intent F-03).
- **v3-12** · Blocking dialogs through `viola emit` — a question, permission or plan emitted parks on the wrapper up to the dialog hold, shows to `viola wait` and is answered by `viola answer` (CLI and MCP), and the normalised decision is written back, empty on expiry or a wheel takeover; a non-Claude adapter's dialog is answerable with no verify stamp, a named widening (per intent F-03).

## (d) The `agy` profile

- **v3-13** · `agy` as a thin declarative profile — `--agent agy` reuses the generic bridge with `agy` as its program, its own environment strip on a nested spawn, resume by session id, readiness on session-start when hooks report it, no plugin directory, no model or effort injected, no screen scraping, and no file written into the target project (per intent F-04).
- **v3-14** · The `agy` hook shim — an external, fail-open, user-level `agy` plugin shipped in the repository and installed by the human (viola writes nothing under the user's `agy` config, a named widening) maps `agy`'s lifecycle hooks onto `viola emit`, does nothing on an unwrapped session, filters nested subagent conversations, takes a fresh root session after a reset, keeps permission forwarding opt-in, and is proved by a deterministic fake-agent and shim suite in CI (per intent F-04).
- **v3-15** · The Overseer → visible `agy` worker loop, live — on the founder's host `agy` is driven through open, send, live watch in Hyprland, wait and last, a reset, the next task, a human takeover and an `up` revive, in a mixed fleet beside `claude` or `generic`; real readings are recorded for what the fakes stand in for (per intent F-04 and §Definition of done item 4; res-6yqcjqse).

## (e) The mixed fleet

- **v3-16** · The mixed fleet on the board and console — `viola list` (human table, `--json`, MCP `list`) and the fleet console show each wrapped session's agent kind as a printed word in a new caption, re-pinned by the operator's ruling, with every existing field and the plain-output discipline kept; a gone child is drawn under its parent, and the console's inline tests stand in a sibling file (per intent F-05; res-oullecbc, res-adge2q2y).
- **v3-17** · `revive` and `up` per adapter — each instance is revived through its own recorded adapter: `claude` as today, `agy` by its session id, and an adapter with no session resume answered with a closed outcome word instead of a `claude --resume`, the user's program resolution kept across non-interactive starts (per intent F-05).

## Carried residuals (NOT 0.3.0 capabilities — deliberately unnumbered, no matrix entry)

- res-cf6jzvtd — the owed mutation tier: scored once at 0.3.0's first boundary audit over the code as it then stands, never an entry (the operator's own word 2026-11-30: the version re-cuts the code, so mutants before it are spent work).
- res-xdygsppp — the intermittent `rig_rehearsal_reads_the_box_empty_after_x_and_del` red: its cause is read at its next red, then mended; no entry can schedule a red.
- res-ha2bqp5g — the intermittent `open_with_no_window_of_its_terminal_is_window_unseen` red: its cause is read at its next red, then mended; no entry can schedule a red.
- res-kpv3g7z7 — focus after the window step's switch back, and a failed read or restore, read live: rides v3-15's live round when it places a window; no start spent on it alone.
- res-kfjx73kc — v2-33's start-side trust reading past claude 2.1.325: waits on a live `claude` start the operator caps.
- res-gfwact76 — the browser-tools-prompt literal past claude 2.1.325: waits on a live start on a host where the prompt appears.
- res-gcl7gqdd — verify's `/mcp disable` probe and the real config's `projects` entry: read by the next live start that reads a real config by key names.
- res-g37o6tm4 — the dynamic scheduled-wake form and a mouse-only submit, live: whether either gets a start is the operator's.
- res-g22xj6we — the cold `claude agents --json` read under a stalled host: waits on a measured live start the operator caps.
- res-eeweaarg — the CLI's own `projects` entries for verify's probe folders: waits on a live reading; nobody reads or edits the operator's real config.
- res-d5fj2tpv — a late `session-end` after a second switch, past claude 2.1.332: waits on a later CLI and a live reading.
@epoch number=1 as=e1
Foundation
@chunk in=@e1 as=c1
Agent adapter seam — one adapter contract behind run, hook, revive, up and MCP; Claude first; new crates under deny, tokio ban, sync list, fake-agent (v3-01)
@chunk in=@e1 as=c2
Agent selection and kind — `--agent claude|generic|agy` on run, open, hook, `claude` default; kind in snapshot and events log, older state read `claude` (v3-02, v3-04)
@chunk in=@e1 as=c3
Launch profile per adapter — declared model and effort defaults; adapter strip plus the CLAUDE floor, names only; closed model grammar with `/` `:` (v3-05, v3-06)
@chunk in=@e1 as=c4
Diagnostics schema for adapters — new process role, child subject, emitted-kind and parser words through Decisions Log entries; event enum and schema kept equal
@chunk in=@e1 as=c5
Harness boot per adapter — `--agent` on boot; readiness and status per adapter kind; unstamped sessions; a fake stand-in program on a test PATH
@chunk in=@e1 as=c6
Claude default proved unchanged — every claude test, ledger row and stamp green over the seam; one live drive at the operator's cap (v3-03)
@epoch number=2 as=e2
The generic worker bridge
@chunk in=@e2 as=c7
Generic worker start — `--agent generic -- <program>` on run and open: wheel, placement, focus, list; zero viola bytes; no Claude version; open's allowlist updated (v3-07)
@chunk in=@e2 as=c8
Generic send — validated text pasted, then a separate submit after a driver-side settle; human refusals kept; `unconfirmable` readback without an emitter (v3-08)
@chunk in=@e2 as=c9
Generic output tail — bounded escape-stripped output since the last send, controls escaped, never logged; stripper under proptest and fuzz; served by `last` (v3-09)
@epoch number=3 as=e3
The normalised hook seam
@chunk in=@e3 as=c10
`viola emit` lifecycle kinds — hidden verb; closed schema on bounded stdin, wrapper re-validates; hook's fail-open and perf contract; fuzzed; frame-verb rows, `.lock` owner (v3-10)
@chunk in=@e3 as=c11
Emitted session and last message — closed-shape session id, replaced on reset; last message and cause before the tail; nested children ignored; emitted submit confirms (v3-11)
@chunk in=@e3 as=c12
Emitted blocking dialogs — question, permission, plan held to the dialog hold, answered on CLI and MCP with closed answers; codes-only lines; empty on expiry (v3-12)
@epoch number=4 as=e4
The agy profile
@chunk in=@e4 as=c13
`agy` declarative profile — generic bridge, program `agy` with a fake stand-in; own strip; closed-shape session-id resume as one argument; session-start readiness; project untouched (v3-13)
@chunk in=@e4 as=c14
`agy` hook shim — hand-installed repository plugin calling `viola emit` by absolute path; unwrapped no-op; subagent filter; scrubbed fixtures, drift and shim suites (v3-14)
@epoch number=5 as=e5
The mixed fleet
@chunk in=@e5 as=c15
Mixed-fleet board and console — agent kind, a re-parsed word, on `list`, `--json`, MCP, console, captions re-pinned; gone child under parent; console tests split (v3-16)
@chunk in=@e5 as=c16
Revive and up per adapter — by recorded adapter: `claude` as today, `agy` by session id; new closed `up` word and `revive` pair without resume (v3-17)
@epoch number=6 as=e6
Polish & ship
@chunk in=@e6 as=c17
Mixed-fleet E2E and a11y over fakes — an overseer driving generic and agy, every surface asserted in CI; console keyboard reach; SC 1.3.2, 1.4.1, 3.3.1, 3.3.3
@chunk in=@e6 as=c18
Live Overseer to visible agy loop — standing rig, rehearsed over fakes in CI; open, send, watch, wait, last, reset, takeover, up; operator's live cap (v3-15)
@chunk in=@e6 as=c19
Version done-check — every v3 capability verified or deferred by name; zero-panic, schema and secret-scan budgets at zero across adapters; residuals re-read
@capability key=v3-01
title: The agent adapter seam
requirement: every agent-specific behaviour (default program, environment strip, launch arguments, optional plugin, hook parsing, readiness mode, resume arguments) stands behind one adapter seam, apart from the wrapper, the CLI, state, channel, MCP and Hyprland crates, the MCP server's own dependence on the Claude adapter included
observed_gap: The root binary reaches the Claude adapter directly with no seam between them (measured 2026-11-30: 36 files and 87 lines under the root binary's sources, where the intent estimated about 60 sites), and the MCP server depends on the Claude adapter too; every start forces Claude's flags, environment strip and version gate.
method: integration
acceptance: Every agent-specific decision a wrapped session makes is reached through the one adapter seam: no crate outside the adapters names a Claude behaviour, the MCP server included, and the Claude adapter alone answers for claude sessions.
@capability key=v3-02
title: The agent chosen at launch, claude by default
requirement: viola run, viola open and viola hook take an agent choice of claude, generic or agy, defaulting to claude, so every existing script and test works as before
observed_gap: Starting any non-Claude CLI under viola run fails because viola injects Claude-only flags, runs verify against Claude's ledger and expects Claude's screen before accepting a send.
method: integration
acceptance: Run, open and hook each accept the three agent choices; a start that names none behaves exactly as a claude start did before the version, and an unknown choice is refused before anything starts.
@capability key=v3-03
title: claude unchanged under the default
requirement: with the default adapter every existing claude behaviour, test, viola verify ledger row and live drive stays green and unchanged
method: integration
acceptance: Under the default adapter the whole pre-existing claude test suite and every relied ledger row read as before the version, and one live wrapped claude drive on the founder's host reads as it did, within the operator's live cap.
@capability key=v3-04
title: The agent kind recorded per instance
requirement: each instance records its agent kind in its event log and snapshot, and an older log or snapshot without one replays as claude
observed_gap: The board, revive and up assume every wrapped session is a claude instance; no instance records which agent it runs.
method: integration
acceptance: A started instance's log and snapshot name its agent kind; replaying a log or snapshot written before the version reads the kind as claude with nothing else changed.
@capability key=v3-05
title: Launch defaults and environment hygiene per adapter
requirement: the default model and effort apply only to an adapter that declares model and effort launch flags; a non-Claude adapter passes the user's arguments with no Claude flag injected; the environment strip is the adapter's own, Claude's for claude and Antigravity's for agy, and the user's own program resolution is kept so shimmed CLIs start under Hyprland and viola up
observed_gap: Every viola run forces the plugin directory, model and effort flags (opus and medium by default) and the Claude environment strip onto whatever it starts.
method: integration
acceptance: A claude start carries its model and effort as before; a generic or agy start carries only the user's own arguments; each child's environment loses exactly its adapter's strip set and never the parent session's identity; a shimmed CLI resolves and starts under Hyprland and after an up.
@capability key=v3-06
title: Provider-prefixed model identifiers
requirement: a model identifier of lowercase ASCII letters, digits, dot, hyphen, slash and colon, bounded in length with no whitespace or control character, is accepted, so provider-prefixed and local model tags pass; a named widening of the model word that crosses onto the child's command line
observed_gap: The model-word check rejects slash and colon, blocking OpenRouter and Ollama model identifiers.
method: unit
acceptance: A provider-prefixed tag and a local tag with a colon are accepted and reach the session as one argument; an identifier with whitespace, a control character, an uppercase letter or past the length bound is refused.
@capability key=v3-07
title: Any interactive CLI wrapped as a visible worker
requirement: viola run and viola open with the generic agent wrap any executable in a visible terminal under the human-wins wheel, Hyprland placement, focus, pause and release, list and crash-safe state, with no Claude flag injected, no Claude environment strip forced and no verify stamp required; a named widening of viola open's one-word argument list and of v2-08's closed launch allowlist
observed_gap: Starting any non-Claude CLI under viola run fails: Claude-only flags are injected, verify runs against Claude's ledger, and Claude's screen is expected before a send is accepted.
method: integration
acceptance: An arbitrary interactive program opened as a generic worker shows in its own placed window with its screen untouched by viola, keeps the human-wins wheel, answers focus, pause, release and list, survives a crash with its state readable, and starts with no Claude flag and no stamp.
@capability key=v3-08
title: A generic send typed and submitted separately
requirement: viola send to a generic worker types the validated text as a paste followed by a separate submit after a short settle, while the driver holds the wheel and under the human-typing and manual-pause refusals, delivering multi-line prompts and slash commands such as clear and compact; it is confirmed by an emitted prompt-submitted when a shim reports one, else answered ok and unconfirmed, a named widening of the confirmed-send rows
observed_gap: Modern TUIs often swallow a submit written together with the end of a bracketed paste, so a send typed as one write is not submitted.
method: integration
acceptance: A multi-line prompt and a slash command sent to a generic worker are each submitted once; a send while the human types or holds a pause is refused; with no emitter the send reads ok but unconfirmed, never a confirmation, and with an emitter it reads confirmed only on the emitted submit.
@capability key=v3-09
title: A generic worker's last output read back
requirement: the wrapper keeps a bounded, escape-stripped tail of the worker's output since the last send, with no screen model, and viola last serves it whenever no emitted last message was reported
observed_gap: A hookless PTY session has no way to return its recent output through viola last.
method: integration
acceptance: After a send to a hookless worker, last returns that worker's output since the send, with terminal escapes removed, control characters escaped and its length bounded; output before the send is not returned, and none of it reaches a log.
@capability key=v3-10
title: viola emit lifecycle events
requirement: viola emit takes a bounded payload of a closed schema per normalised event kind (session-start, prompt-submitted, turn-ended, session-end, activity) on stdin; a session id is recorded for revive and up and replaced cleanly when an in-window reset starts a fresh conversation; a turn end's bounded last message and closed cause feed viola last ahead of the output tail; it resolves the instance, runs the strict-modes and server checks before any frame, fails open silently, and logs no secret or upstream text, a named widening (a new stdin trust boundary) with its security-plan Decisions Log entry; the frame-verb master rows that count or list the verbs are reconciled, and who removes a socket directory's lock sibling is ruled
observed_gap: viola hook parses only Claude Code's own hook payloads, so no other harness can report turn boundaries, session ids, final messages or dialogs without a harness-specific parser in viola.
method: integration
acceptance: Each lifecycle kind emitted for a wrapped instance reaches its log once; a malformed, oversize or unwrapped emit changes nothing and stays silent; an emit to an instance that fails the trust checks sends nothing; the recorded session id follows a reset; a turn end's message and cause are what last returns; the frame-verb rows agree with the verbs served, and who removes a socket directory's leftover lock files stands ruled.
@capability key=v3-11
title: A nested child never speaks for its root session
requirement: a subagent that inherits its parent's instance never replaces the parent's recorded session id nor ends the parent's turn, while a fresh root session after a reset is accepted
observed_gap: A nested subagent inheriting the parent's instance would report its own session and turn end as the parent's.
method: integration
acceptance: Lifecycle events from a subagent leave the parent's recorded session id and turn state unchanged, while a new root session after a reset replaces the recorded id.
@capability key=v3-12
title: Blocking dialogs through viola emit
requirement: a question, permission or plan emitted parks on the wrapper up to the dialog hold, shows to viola wait and is answered by viola answer (CLI and MCP), and the normalised decision is written back, empty on expiry or a wheel takeover; a non-Claude adapter's dialog is answerable with no verify stamp, a named widening
observed_gap: No harness other than Claude Code can raise a blocking dialog to the driver and receive an answer.
method: integration
acceptance: An emitted question, permission and plan each show to wait and take a closed answer from the CLI and from MCP, which the emitter receives; one left unanswered past the hold, or taken over by the human, returns an empty decision; dialog text reaches no log.
@capability key=v3-13
title: agy as a thin declarative profile
requirement: the agy agent reuses the generic bridge with agy as its program, its own environment strip on a nested spawn, resume by session id, readiness on session-start when hooks report it, no plugin directory, no model or effort injected, no screen scraping, and no file written into the target project
observed_gap: agy lacks a plugin-directory flag and cannot be driven reliably through viola with confirmed turn boundaries, clean resets, last or resume; a hooks file written inside a project would dirty its tree.
method: integration
acceptance: An agy worker starts through the generic bridge with only its own arguments, waits for its session start when hooks report one, resumes by its recorded session id, and leaves the project's tree exactly as it was.
@capability key=v3-14
title: The agy hook shim
requirement: an external, fail-open, user-level agy plugin shipped in the repository and installed by the human (viola writes nothing under the user's agy config, a named widening) maps agy's lifecycle hooks onto viola emit, does nothing on an unwrapped session, filters nested subagent conversations, takes a fresh root session after a reset, keeps permission forwarding opt-in, and is proved by a deterministic fake-agent and shim suite in CI
observed_gap: agy exposes six lifecycle hooks and no answer-returning question or plan hook; nothing translates them into viola's events.
method: integration
acceptance: Over recorded agy hook payloads in CI, the shim turns each lifecycle hook into its normalised event, emits nothing for an unwrapped session or a subagent's conversation, accepts a new root session after a reset, forwards a permission only when opted in, and never blocks agy on its own failure.
@capability key=v3-15
title: The Overseer to visible agy worker loop, live
requirement: on the founder's host agy is driven through open, send, live watch in Hyprland, wait and last, a reset, the next task, a human takeover and an up revive, in a mixed fleet beside claude or generic; real readings are recorded for what the fakes stand in for
observed_gap: agy cannot be driven through the Overseer to visible Worker loop today, and the fakes' stand-ins for host events have no recorded real reading.
method: manual
acceptance: The operator reads, live on his host within his cap, an overseer opening an agy worker beside it, sending a task, watching it in its window, reading its turn end and last output, resetting it, sending the next task, losing the wheel to his keys and reviving it after an up, beside a claude or generic session; each fake stand-in named at the previous version's last boundary has a recorded real reading or stays named as a stand-in.
@capability key=v3-16
title: The mixed fleet on the board and console
requirement: viola list (human table, JSON and the MCP list item) and the fleet console show each wrapped session's agent kind as a printed word in a new caption, re-pinned by the operator's ruling, with every existing field and the plain-output discipline kept; a gone child is drawn under its parent, and the console's inline tests stand in a sibling file
observed_gap: viola list, the fleet console, revive and up assume every wrapped session is a claude instance; the console draws a gone child after every wrapped row, not under its parent.
method: integration
acceptance: The board, its JSON, the MCP list item and the console show each session's agent kind as a word under a new caption while every earlier field reads as before; a recorded kind that is not a known word is not shown; a gone child sits under its parent; the console stays whole at its frame floor.
@capability key=v3-17
title: revive and up per adapter
requirement: each instance is revived through its own recorded adapter: claude as today, agy by its session id, and an adapter with no session resume answered with a closed outcome word instead of a claude resume, the user's program resolution kept across non-interactive starts
observed_gap: viola revive and viola up resume every instance with a claude resume.
method: integration
acceptance: After a reboot, up brings back a claude, an agy and a generic instance, each through its own adapter: claude resumed as before, agy resumed on its recorded session, and the generic one reported by a closed word instead of a resume attempt.
