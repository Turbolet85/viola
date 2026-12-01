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
