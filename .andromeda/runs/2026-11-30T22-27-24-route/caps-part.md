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
