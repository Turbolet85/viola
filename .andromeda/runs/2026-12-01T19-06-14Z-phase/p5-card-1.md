# P5 review card 1 — `2026-12-01-harness-boot-per-adapter` («Harness boot per adapter», viola-0.3.0)

The plan: `doc:2026-12-01-harness-boot-per-adapter/plan`, rev 2 (`landed 2026-12-01-harness-boot-per-adapter/plan rev 2
· 0 new · 14 revised · 0 retired · 87 kept · tx 6481`), rendered for an editor at
`.andromeda/cache/docs/2026-12-01-harness-boot-per-adapter/plan.md`. No plan stands in a chunk's folder; writing in that
file changes no record until a `put`. `python -X utf8 ~/.claude/skills/andromeda-tools/scripts/rec.py diff --root .
2026-12-01-harness-boot-per-adapter` is a diff of the chunk's records. Inputs: `inputs#I1` (the phase directive),
`inputs#I2` (the overseer's technical answers to the P3 forks).

## Goal
- **Part 1, the carry `cry-upsirxev`, first (steps 1-4).** One deadline-bounded frame write,
  `write_frame_until`, beside `write_frame` (which the server and `Client::request` keep). A hook's write ends at
  `min(write start + 500 ms, the write cap)`. The cap is the spine deadline from the hook's start for the spine,
  SessionEnd and async tiers, and is unset for a dialog hook.
- **Always attempt.** A connected hook still always attempts its frame. Past its cap it makes ONE attempt that does
  not wait: a frame the socket takes whole is sent, anything else is cut `send-deadline`.
- **The async tier.** `notify` takes the same bound, and an async-tier cut writes `send-deadline`.
- **Part 2 (steps 5-10).** `boot --agent <AGENT>` takes the closed `AgentKind` word (`claude` alone) and passes it to
  each wrapper. The stamp step, the stand-in planting, readiness and status are dispatched by kind, each `claude` arm
  today's. A census holds that every program name of every kind of the closed set resolves to its stand-in in the
  session bin before the inherited `PATH`. The list is paired with an exhaustive `match`, so a new kind fails to
  compile until it is listed.

## What each bound bounds
- **`write_frame_until` arm (a)** (time left at the write's start): the WHOLE write, ending by its cut plus one
  attempt's own return.
- **Arm (b)** (no time left): ONE attempt, which never waits.
- **The cap** is `deadline − CONNECT_DEADLINE + SPINE_DEADLINE`, which is `started + 1 s`.
- **Each `recv_timeout` of 3 s** bounds one case's wait for its call.
- **The 1.5 s and 400 ms assertions** bound one call's return.
- **Each entry's `timeout`** bounds that one entry.
- **`--timeout 900`** bounds each control's firing.

## Top acceptance criteria, each with its must-fail reading
| Criterion | Its must-fail reading |
|---|---|
| A slow steady reader's write ends `send-deadline` within 1.5 s, the reader short of the frame (`client_request_until_bounds_its_write_to_a_slow_steady_reader`, `handle_whose_wrapper_reads_slowly_but_steadily_fails_open_with_send_deadline`) | Red by implement's red-before-green run over today's `request_until`. The reader's 4096 B per ≥20 ms caps it at 204 800 B/s, so 4 MiB needs over 15 s, five times the 3 s `recv_timeout`. |
| Arm (a) bounds the whole write, arm (b) makes one attempt that never waits (four `write_frame_until_*` cases over the injected clock) | Control `cut-loop` (the recheck removed: the loop writes to the end). |
| Past its cap a frame the socket takes whole arrives; a blocking one is cut at once | Controls `one-attempt` and `spine-cap`. |
| The async tier is bounded and writes `send-deadline` | Red by red-before-green over today's `notify`; controls `notify-bound` and `async-word`. |
| `boot --agent claude` passes `--agent claude` to each wrapper; `generic` and `agy` are usage exit 2, detail `arguments`, before any build | Control `agent-arg`. |
| Every program name of every kind resolves to its stand-in first | Control `stand-in` (the planting loop removed: the name resolves to the planted inherited stub). |
| The perf rows stay below `SPINE_DEADLINE`; the unit, integration and e2e layers read `"ok":true`; the guard reads `guard: clean` | — |

## Touchpoints (13, all modify, no new file)
- **Part 1:** `crates/viola-channel/src/frame.rs`, `crates/viola-channel/src/client.rs`, `src/cmd/hook.rs`.
- **Part 2:** `crates/viola-e2e/Cargo.toml`, `Cargo.lock`, `crates/viola-e2e/src/bin/viola-harness.rs`,
  `crates/viola-e2e/src/harness/{boot,supervise,status,mod,session}.rs`, `crates/viola-e2e/tests/{cli,harness_lifecycle}.rs`.
- **Beyond the scope's pinned files:** the viola-e2e manifest and the lockfile. `AgentKind` is not re-exported by
  `viola-agent-claude`, so `viola-e2e` takes a `viola-agent` path dependency (no new crate in the graph). No product
  crate changes in Part 2.

## Test commands — 21 entries, baselines on the untouched tree
1. `cargo fmt --all --check` (seen green).
2. clippy (seen green).
3. The sync-crates check (seen green).
4. `cargo deny check` — green, 0.81 s.
5. The channel units — green, 175/175.
6. The root bins units — green, 1626/1626.
7. The hook and channel integration binaries — green, 136/136.
8. The census suites — green, 97/97.
9. The `viola-e2e` lib and bins units — green, 388/388.
10. The `viola-e2e` `cli`, `harness_lifecycle` and `harness_tied` binaries — green, 26/26.
11. The guard — green. In a clone, must-pass read green (allowed 2) and must-fail read red (`guard: outside 2
    files`); the record is `.andromeda/runs/2026-12-01T19-06-14Z-phase/controls-p5.md`.
12. The perf rows — green. Max in ms: session-start 12.6, user-prompt-submit 2.5, stop 2.7, session-end 2.7,
    pre-tool-use 2.8.
13. The perf gate — green.
14. The host read — recorded QUIET.
15. `run --unit` (seen green).
16. `run --integration` — green, 726/726.
17. `run --e2e` (seen green).
18-21. The operator's pre-push, hygiene, the clean-tree push and the CI read (`--wait 1800`, timeout 1980).

The test cases this chunk writes are absent at baseline, so they ran zero cases there. Their red is implement's
red-before-green run.

## The controls (implement's one-shot `gate.py control` runs; every id at most 16 characters, every edit still compiles)
- `cut-loop` — `frame.rs`
- `one-attempt` — `frame.rs`
- `notify-bound` — `client.rs`
- `spine-cap` — `hook.rs`
- `async-word` — `hook.rs`
- `stand-in` — `boot.rs`
- `agent-arg` — `supervise.rs`

Each is fired filtered to its case with `--timeout 900`. Each case fails on its own assertion, never on the kill, so
a `timeout` reading would not read the guard as held.

## The preservation guard
Written «none outside this list»: `gate.py guard --base a1e98080…` over `src crates schemas plugin fixtures scripts
tests fuzz Cargo.toml Cargo.lock`. The thirteen touchpoints are allowed by one whole-path pattern; any other changed,
added or untracked file counts `outside`.

## Pattern-derived lists, each checked against its printed hits read whole
- **The census sweep** over the 14 `tests/contract_*.rs`: 3 hits, all in `contract_hyprland_seam`.
  - `:314` is the support home's plant line, untouched.
  - `:319` is `function: "session_path"`; the inherited-`PATH` read stays in `session_path`.
  - `:322` is the `plant_compositor` line, kept byte-identical.
  - No census needle spells a call or literal a step changes.
- **Research's `set_send_timeout` sweep:** 1 hit, `client.rs:106`, changed.
- **The graph's `write_frame` callers:** 5, of which 0 changed.

## The rows read
The rows files total 267 953 B (the union's seven `… B`), past the 250 000 B line. Per the letter (`inputs#I2`) they
were read BY SEARCH, never whole: each step's and criterion's terms were searched in each rows file, and the six carry
rows were read whole by `rec.py get`. No row outside the pick was met, so no fork was raised for one.

## Refusals met in this run, each with its letter line
- **One Bash-guard refusal:** «Blocked: a pipeline tool's output piped into a filter». It hit a `gate.py run`
  piped into `grep` while the guard controls were read. The letter's line is SKILL.md Setup 1: «A tool's stdout is
  never sent to a file and its output never through a filter: the Bash guard refuses a redirect, a `tee`, and a pipe
  into head, tail, grep…». It was re-issued once, bare, and ran.

## Wrap amendments the plan expects (all on the overseer's technical answers, `inputs#I2`; no playbook escalate pattern reached)
**Return to their wording before the exception:**
- architecture `decision/spine-deadline` (the `except` removed);
- architecture `contract/hook-tiers/sync-spine` (the excepted clause removed);
- test-plan `contract/viola-hook/deadline` and `decision/hook-deadline-timing`: true again with no text change (never
  amended since tx 803).

**Keep a changed text:**
- architecture `decision/hook-frame-send-bound`: the total bound, the cap, every tier, the one non-waiting attempt;
- security-plan `contract/hook-decision-detail/send-deadline`: the total bound, the async tier among its writers;
- obs-plan `contract/hook-decision-detail/send-deadline`: an async-tier hook writes it. This row is beyond the carry's
  list and is reached by fork 2.

**Test-plan §3:** a `boot --agent` row, a session-record `agent` row, `decision/harness-boot-creates-stamps-and-starts`
changed (the stamp step is the adapter's), and a stand-in census row.

## Capabilities
None claimed. None of the 14 `planned, unclaimed` ids names this entry or is provable by it: v3-02's surfaces are run,
open and hook, and v3-07's is the generic worker.

## Beyond the plan
- The `generic` kind's boot arms (readiness, status, stamp-free start, its stand-in program name) → owned by the
  existing entry «Generic worker start».
- The `agy` kind's boot arms (readiness on its session start, status, its stand-in program name) → owned by the
  existing entry «`agy` declarative profile».

Apply? (yes / review / cancel)
