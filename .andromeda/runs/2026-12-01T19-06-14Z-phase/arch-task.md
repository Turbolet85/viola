@task_prose part=chunk
First, the carry: a hook's frame write ends within 500 ms in TOTAL from the write's start, written whole or cut and read send-deadline, whatever the reader's pace, replacing today's bound that cuts only each blocked send moving no byte.
Its witness is a slow steady reader case, red on today's tree for that cause and deterministic by a bounded reading; at the wrap the hook-deadline rows are amended again on a new card.
Then the entry: the test harness's boot takes the agent choice (--agent), its readiness wait and its status document go by the booted adapter's kind, and a session whose adapter takes no verify stamp is booted and reported unstamped.
A fake stand-in program goes first on a test PATH so no test reaches a real CLI through PATH; only the claude adapter exists in code today.
@task_file n=1 path=crates/viola-channel/src/client.rs mark=edits
what: the channel client the hook writes its frame through, holding the hook frame send bound (SEND_DEADLINE, 500 ms) set as the socket's send timeout — edits: the SEND_DEADLINE bound and the send-timeout setting on the hook's frame write
@task_file n=2 path=crates/viola-e2e mark=edits
what: the test-only end-to-end crate holding the viola-harness binary — edits: viola-harness's boot, status and cleanup and their JSON documents
@task_item n=1 part=needs
The hook frame write bound: the whole write, from its start, ends within 500 ms, cut and read as the send-deadline detail when not written whole; the bound is total, not per blocked send, and stays a send bound distinct from the hook connect deadline.
@task_item n=2 part=needs
The sync spine and the spine deadline of 1 s: the hook's total frame-write bound must sit inside the spine hook's deadline so a spine hook loses the event and never delays the turn, and the sync spine and SessionEnd hooks still wait for the append within it.
@task_item n=3 part=needs
Hooks fail open toward the human: a frame write cut by the bound ends the hook with exit 0 and no body on the sync tiers, logging only to diagnostics, never to stderr; the send-deadline word stays one of the diag-line literals actually emitted.
@task_item n=4 part=needs
The channel client stays std-thread and tokio-free without its feature, and the total bound is built without polling the channel: blocking calls under a deadline, never a poll loop.
@task_item n=5 part=needs
The slow steady reader witness: a test channel endpoint taking a few bytes at a time and never stalling 500 ms, fails on today's tree for the per-send cause, and is made deterministic by a bounded reading rather than a sleep-timed race; its endpoint sits outside the product namespace under the short test socket root, admitted as a same-user peer.
@task_item n=6 part=needs
viola-harness boot takes the agent choice as --agent, naming an adapter kind as viola run --agent does; a kind no code holds yet is named and refused or deferred as P3 decides, never silently booted as claude.
@task_item n=7 part=needs
The booted adapter's kind decides boot's readiness wait and status's document read, reached through the one agent adapter contract with claude-specific shapes kept in the claude adapter crate and a second agent as a sibling crate.
@task_item n=8 part=needs
Unstamped sessions: a booted session whose adapter takes no viola verify stamp reads as unverified for the stamp gate; the harness replaces the stamp with another reading and its status says what an unstamped session then promises, without the harness writing stamps (verify is the one stamps writer).
@task_item n=9 part=needs
The fake stand-in program on a test PATH: a test-only program placed first on the test PATH so viola's own child program resolution finds it and never a real claude, agy, pi or hermes; it stays out of release builds and product builds, and no live CLI runs in CI.
@task_item n=10 part=needs
The harness's boot, status and cleanup JSON documents: the fields they gain for the adapter kind and the stamp state keep declared key order, snake_case names, kebab-case enum values, and missing optional fields omitted.
@task_item n=11 part=needs
The harness stays test-only plumbing: its knobs carry the AGENT_RUN_ prefix and are never read by viola, the agent-run shim keeps its contract unchanged, and test seams are no configuration channel.
@task_item n=12 part=needs
The fake agent and its seams: the fake agent is named after --, viola-e2e keeps its no-op fake-agent feature, and the child's environment (PATH, VIOLA_BIN, VIOLA_DIR, VIOLA_NAME, CLAUDE names stripped) is what the booted child sees.
@task_item n=13 part=needs
No window and no compositor call in boot; no live arm of the real-CLI rigs; real CLI probes stay local-only and are not run by this chunk.
@task_standing n=1
convention: each new test runs in its own viola home, cleaned by its owner record only, its evidence surviving a killed test
home: established-decisions · occupied-resources
@task_standing n=2
convention: each new root test wait shares the one root wait bound, and a frozen wrapper goes through the one SIGSTOP guard
home: occupied-resources
@task_standing n=3
convention: each new OS-gated test names its reason and no test gate names another OS
home: cross-cutting-patterns
@task_standing n=4
convention: each new end-to-end run leaves zero panic lines, and insta snapshots run in check mode only
home: project-directory-structure
@task_standing n=5
convention: each new log line is codes-only, emitted through obs_event!, with no print macros and no tracing level macros
home: occupied-resources · build-system
@task_standing n=6
convention: each new error variant stays in its crate's one thiserror enum, its message interpolating nothing
home: cross-cutting-patterns
@task_standing n=7
convention: each new test fixture is scrubbed and hygiene-walked before it is kept
home: occupied-resources
@task_item n=1 part=not_needed
The MCP server, its tools, its stdin reader and its list results: no MCP behaviour changes.
@task_item n=2 part=not_needed
The wheel, human interrupt and the human-only controls (release, pause, link, switch): the chunk touches no wheel state.
@task_item n=3 part=not_needed
Send, paste and the product's vt100 readiness gate, the confirmation windows and local commands: the harness's readiness wait is no product send path.
@task_item n=4 part=not_needed
Dialog holds, answers and the dialog hook rows: the carry bounds the frame write, not the dialog wait.
@task_item n=5 part=not_needed
Revive, adopt and up, and the instance snapshot's replay: no session is revived or re-opened.
@task_item n=6 part=not_needed
Hyprland, window features, open and focus: the boundaries start no window.
@task_item n=7 part=not_needed
Plugin install, the marketplace tree and the plugin's .mcp.json: nothing installed changes.
@task_item n=8 part=not_needed
config.json keys and configuration precedence: no configuration key is added.
@task_item n=9 part=not_needed
Release tooling, dist and the release workflow, and mutation testing at the epoch boundary: no release is cut and no mutation run happens.
@task_item n=10 part=not_needed
The links, the event-data kinds and the board's list payload: no event kind or board field is added.
