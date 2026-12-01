# P5 review card 1 — «Diagnostics schema for adapters» (`2026-12-01-diagnostics-schema-for-adapters`)

The plan stands in the store at `doc:2026-12-01-diagnostics-schema-for-adapters/plan`, rev 3 — `landed
2026-12-01-diagnostics-schema-for-adapters/plan rev 3 · 1 new · 0 revised · 0 retired · 90 kept · tx 6419`. Its render,
to open in an editor: `.andromeda/cache/docs/2026-12-01-diagnostics-schema-for-adapters/plan.md`. No plan stands in a
chunk's folder; writing in that file changes no record until a `put`. A diff of the chunk's records:
`python -X utf8 ~/.claude/skills/andromeda-tools/scripts/rec.py diff --root . 2026-12-01-diagnostics-schema-for-adapters`.

## Goal
1. **Vocabulary kept to what a build emits** (`inputs#I2` fork 1): the four not-yet-emitted words (the `viola emit`
   role, its parser word, emitted-kind diag words, a non-Claude child subject) are NOT admitted — each is a Decisions
   Log entry naming its emitting entry; `prompt-submitted` and `paste-text` leave the `parser` enum (no build emits
   them); the enum-equals-schema rule grows from `event` to `process` and `parser`, the parser enum held to the emitted
   set by a census.
2. **The folded red mended at its cause** (`inputs#I2` fork 2, the operator's own answer): `Client::request_until`
   writes its frame on the calling thread before its bounded reply wait, so a connected spine hook always sends; the
   detail `deadline` means «sent, no reply».

## What the route line's «new process role, child subject» reads as for the later entries
«`viola emit` lifecycle kinds» brings the process role of the `viola emit` verb, its parser word and any emitted-kind
diag word into both schemas and their rows with its emitter; «Generic worker start» brings the child subject of a
non-Claude child. This chunk records the four as Decisions Log entries and admits none.

## Touchpoints (4, no new file)
`crates/viola-channel/src/client.rs` · `src/cmd/hook.rs` (tests only) · `schemas/diag-line.v1.json` ·
`tests/contract_diag_schema.rs`. Graph impact: `request_until` @ `src/cmd/hook.rs:476` (`deliver`), `:340` (`ask`).

## Acceptance criteria — each with its must-fail reading
| Criterion | Entry | Must-fail reading |
|---|---|---|
| a frame is written before `request_until` returns, whatever its deadline (`client_request_until_writes_its_frame_before_it_returns_even_past_its_deadline`) | 4 | today's tree: the calling-thread capture holds 0 `channel-request` lines (logged on the helper thread) — the `write-first` control, deterministic, no seam (check 8 read: `crates/viola-channel/src/lib.rs` `capture` is `with_default`, thread-local) |
| a spine hook past its deadline sends one frame and reads `deadline`; SessionEnd no direct append | 5 | `deadline-word` control (the `Deadline` arm removed → `channel-unreachable`); not red on today's tree by construction (in-process the helper thread outlives the call) — step 2 carries the red |
| the two `request_until` cases and the dialog cases unchanged | 4, 5 | existing guards, seen green |
| the `parser` enum = the nine emitted words; census both ways | 7 | `parser-census` control (`paste-text` planted back) |
| both schemas' `process` enum = `PROCESS_ROLES` | 7 | `process-literal` control (`console` dropped, array length moved with it) |
| every test home line validates against the edited schema | 14, 15, CI G4 | the existing schema gate (G4), seen green; not this chunk's instrument |
| `wait_human_lines_are_linear` green; a red recorded with its kept home | 8, 14 | not reproducible without load (forbidden, `inputs#I1`); the client case is the red for its cause |
| guard clean · perf under `SPINE_DEADLINE` · layers `"ok":true` · CI green | 9-15, 19 | guard: must-pass and must-fail in a clone (`.andromeda/runs/2026-12-01T15-54-24Z-phase/controls-p5.md`); perf gate existing |

## Controls (ids ≤ 16, each edit compiles)
`write-first` (client.rs: the calling-thread write moved back into the helper) · `deadline-word` (hook.rs: the
`Deadline` arm removed, the wildcard takes it) · `parser-census` (schema: `paste-text` re-added) · `process-literal`
(contract test: `console` dropped with its array length). Each implement's one-shot `gate.py control`, `--timeout 900`.

## Baselines (P5, on the untouched tree `e5f2f668`)
4 green 0.86 s, 172/172 · 6 green 12.7 s, 136/136 · 7 green 4.01 s, 127/127 · 8 green 1.91 s, 13/13 · 9 green, both
sides controlled · 10 green 10.33 s (session-start mean 12.3 ms against 2.2-2.3 for the other four — recorded, far
under 1 s) · 11 green · 12 recorded, QUIET · 14 green 85.18 s, 726/726. Seen green at the last wrap: 1, 2, 3, 5, 13, 15.

## Lists from a pattern, each checked against its printed hits read whole
- census suites: `grep -n -E 'request_until|request_frame|recv_timeout|write_frame|read_frame|"paste-text"|prompt-submitted|parser|client\.rs|hook\.rs|diag-line' tests/contract_*.rs` — every hit read; no needle spells a call or literal a step changes (plan §Test Commands)
- parser sites: `parser *[:=] *"` over `src` and `crates` — 9 product sites, one per kept word (research §Sweeps)
- unemitted words: `"paste-text"` and parser-adjacent `prompt-submitted` — 1 hit, the schema line
- subjects: the ten words over `src` and three crates — 27 product sites, every word emitted
- hook timings: 358 SessionStart pairs of ci#46679644114's artifact (Implementation notes (a))

## Refusals met in this phase, each with its letter line
- bash guard: «xargs executes a program and command is a shell builtin it cannot run (exit 127, nothing on stdout): name the binary, xargs /usr/bin/grep ...» — re-issued with `/usr/bin/grep`
- bash guard: «cd … moves the session cwd for every later call - keep it: absolute paths, git -C DIR, a tool dir flag, or a subshell» — re-issued with absolute paths
- bash guard (×3): «a pipeline tool's output piped into a filter - run it bare and read what it prints» — each re-issued bare
- `gh api` without `--allow-escape-sequences`: «the response contains terminal escape sequences» — re-issued with the flag `ci.py` printed
- fanout `[ABSENT]`: `tests-pick-p13` — re-spawned once, passed

## Masters read
obs rows whole and arch rows and history whole; security, test-plan, design-system, layout-templates and a11y rows and
the security and test-plan histories BY SEARCH (hook, deadline, spine, schema, parser, subject, role, event enum),
though the rows files' sum (228 803 B) is under the 250 000 B whole-read line — a departure from the letter, named
here. No escalate pattern reached (4 rows, all boundary widening; the frame, its crossing and its checks are unchanged).

## Capabilities
None claimed: no pooled acceptance (v3-02 … v3-17) is proven by this chunk; v3-10 is «`viola emit` lifecycle kinds»'s.

## Beyond the plan
- Route: a CARRY on «`viola emit` lifecycle kinds» — it brings the process role of the `viola emit` verb, its parser
  word and any emitted-kind diag word into both schemas and their obs rows with its emitter (the Decisions Log entries
  this chunk's wrap records).
- Route: a CARRY on «Generic worker start» — it brings the child subject of a non-Claude child into the schema with its
  `process-start` fields.
- Route: `cry-m2xcrnxk` (on «`viola emit` lifecycle kinds») stays OPEN; its text gains this chunk's reading as the
  hypothesis its next red tests (the kept home's `hook-decision` detail: `deadline` with no `channel-request` before
  this chunk, none after). `cry-4a26bi2q` is not joined.
