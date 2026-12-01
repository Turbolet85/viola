# P5 card 1 — «Agent selection and kind» (`2026-12-01-agent-selection-and-kind`), viola-0.3.0

Written 2026-12-01T06:44:39Z (`date -u`), for the driving overseer (inputs#I1: the card comes to the overseer; the
operator at his desk, a further fork of his asked plainly and stopped on — none is raised here).

**The plan to read:** `.andromeda/cache/docs/2026-12-01-agent-selection-and-kind/plan.md` (plan rev 6, rendered from the
store). No plan stands in a chunk's folder; writing in that file changes no record until a `put`;
`python -X utf8 ~/.claude/skills/andromeda-tools/scripts/rec.py diff --root . 2026-12-01-agent-selection-and-kind` is a
diff of the chunk's records.

## The rulings it is written on (the operator's own word, relayed, inputs#I2)
- The boundary widening allowed: `--agent` joins `open`'s closed argument allowlist and `run`'s checked launch flags.
- K1: every start writes its kind, `claude` included; the directive's «no expectation edited» withdrawn for exactly
  the expectations named old beside new (eleven, below), and no other.
- K2: `--agent claude` alone; no refusal word; v3-02 not claimed.
- OF-1: the soft reading; v3-01 claimed by this chunk, with v3-04.
- For the wrap (not this plan's steps): OF-3 (the contract stays in `viola-agent`, `decision/second-agent-sibling-crate`
  re-written, the marks step), OF-2 (ratified), OF-4 (a chunk of its own, minted at this wrap).

## Goal
`viola run`, `viola open` and `viola hook` take `--agent <AGENT>`, its closed set the one word `claude`, the default;
any other word is clap's usage refusal on run and open (exit 2, before any home read) and a silent exit 0 on hook. The
closed `AgentKind` lives in `viola-agent`; viola-state keeps the word as a string. Every start (run, revive, adopt)
writes `"agent":"claude"` on its `launch` line and in the snapshot's `launch` member; a switch writes the recorded kind,
absent read `claude`; an older log or snapshot replays with `agent` absent and reads `claude`. No reader shows the
kind. The seam census file's stale module doc is mended to the soft reading.

## Touchpoints
New: `tests/cli_agent_kind.rs`, `tests/hook_agent_kind.rs`. Modified (21): `crates/viola-agent/src/lib.rs`,
`crates/viola-state/src/{snapshot,replay,board}.rs`, `crates/viola-state/tests/state_replay.rs`,
`crates/viola-core/src/lib.rs`, `src/cmd/{run,open,hook,revive,adopt}.rs`, `src/agent.rs`,
`src/run/{switch,launch,mod}.rs`, `src/cmd/run/{test_cases_start,test_cases}.rs`, `tests/path1_run_start.rs`,
`tests/chaos_snapshot_replay.rs`, `tests/cli_revive.rs`, `tests/contract_agent_seam.rs` (module doc only). Not touched:
`plugin/hooks/hooks.json`, `schemas/`, list, up, the console, MCP, the channel, the Hyprland seam, the Claude adapter.

## The eleven expectations edited (K1) — old beside new in the plan's table
E1 `src/cmd/run/test_cases_start.rs:108` · E2 `:121` · E3 `tests/path1_run_start.rs:193` · E4 `:210` · E5 `:218` ·
E6 `tests/chaos_snapshot_replay.rs:208` · E7 `tests/cli_revive.rs:887` · E8 `:904` · E9 `:942` ·
E10 `crates/viola-core/src/lib.rs:690` (the `KIND_TABLE` launch row) · E11 `src/run/switch.rs:550`. Each gains
`agent` `claude` (E10 the key `agent`). **He was told «about six»; the read counts eleven** (nine compare the launch
data or member, one is the catalog row, one the switch's snapshot) — derived by
`command grep -rn -e '"effort": *[a-z"]' -e 'launch, Some' --include=*.rs tests src crates`, every hit read. A red on any
other existing expectation is a stop for his word, never an edit.

## Capabilities — claimed, with each concretised line beside the ledger's
- **v3-04** — ledger: «A started instance's log and snapshot name its agent kind; replaying a log or snapshot written
  before the version reads the kind as claude with nothing else changed.»
  → proposed: «Every start — `viola run` (with `--agent claude` or none), `viola revive` and `viola adopt` — writes
  `"agent":"claude"` in its `launch` line's data and in the snapshot's `launch` member, and a switch writes the kind the
  snapshot records, an absent one as `"claude"`; a log or snapshot written before the version (a `launch` with no
  `agent`) parses and replays with its pair and every other recovered field as before and `agent` absent, and reads as
  `claude` through `viola_agent` `of_recorded` and through a switch over it. Witnessed by the path1 start cases (E3-E5),
  `run_given_agent_claude_records_claude_as_a_start_without_it_does`, the revive cases (E7-E9), the chaos replay case
  (E6), the two new `state_replay_` cases, `start_state_writes_the_launch_line_after_the_lineage_line` (E2),
  `switch_appends_launch_before_the_spawn` (E11) and `agent_kind_of_recorded_reads_an_absent_kind_as_claude`.»
  Not narrowed: «names its kind» is met by the written word, not by absence.
- **v3-01** — ledger: «Every agent-specific decision a wrapped session makes is reached through the one adapter seam: no
  crate outside the adapters names a Claude behaviour, the MCP server included, and the Claude adapter alone answers
  for claude sessions.»
  → proposed, on the operator's soft reading (OF-1, inputs#I2): «Every session path (hook events, dialog classification
  and answer body, readiness, send confirmation, the live listing) reaches the agent through the `viola-agent`
  contract; outside `crates/viola-agent-claude/` and the test-only `crates/viola-e2e/`, the only product sources and
  crate manifests naming the Claude adapter are the eleven entries of `CLAUDE_ADAPTER_NAMERS` in
  `tests/contract_agent_seam.rs` — the root bin's Claude host half — a new namer or a stale entry reading red; and
  `viola-mcp` depends on `viola-agent`, never on `viola-agent-claude`. Witnessed by
  `only_the_named_files_name_the_claude_adapter` and `the_mcp_server_depends_on_the_contract_not_the_claude_adapter`.»
  **What it does NOT promise** (the strict reading, declined): (1) the root crate's manifest and the 11 host-half files
  name the adapter; (2) 10 files under `tests/` name it; (3) the test-only `viola-e2e` names it; (4)
  `plugin/hooks/hooks.json` and the diagnostics `hook_event` enum carry Claude's ten hook words; (5) the root log words
  `claude-agents-json` and `agents-probe` stay; and the census walks neither `tests/` nor the root manifest.
  This is a narrowing of the ledger's «no crate outside the adapters names a Claude behaviour», and it is claimed
  because the operator ruled that reading himself (inputs#I2) — shown here for the never-weaken checkpoint.
- **v3-02 — not claimed** (K2): this entry accepts `--agent claude` alone. After the word, P5's ledger step writes its
  dated note; its remaining parts are owned below.

## Acceptance — each criterion's must-fail reading
| criterion | reads red when |
|---|---|
| run/open take `--agent claude`, refuse other words before any home | `generic`, `agy` or `bogus` exits other than 2, prints a document, or creates the given home; or a start with no `--agent` differs |
| hook takes `--agent claude`, silent on others | a word outside the set writes a stream byte, a line or a frame, or exits non-zero; or `--agent claude` appends other than the one `session-start` line a bare hook does; or `hooks.json` moves (entry 15) |
| v3-04 | a start's launch data or snapshot `launch` lacks `"agent":"claude"`; an older line or snapshot fails to parse, loses its pair or another recovered field, or reads other than `claude`; a switch over an older snapshot writes no kind (controls line-agent, replay-agent, switch-agent, agent-absent) |
| v3-01 | a product source or crate manifest outside the two crates names the adapter while not on the list, or a list entry names nothing (control `seam-allow` of the last chunk stands as the census's own proof), or `viola-mcp` takes the adapter |
| exactly E1-E11 edited | the pure test files remove other than 9 lines (entry 10), viola-core other than 2 (entry 11), a tracked test outside the five is modified (entry 13), or a test is added, deleted or renamed beyond the two new files (entry 14) |
| the three harness layers | any of `run --unit`, `--integration`, `--e2e` prints `"ok":false` |

## The preservation guards (`--diff-filter=M` and the untracked files)
- Entry 13 — `git diff --name-only --diff-filter=M 1d55228767ac… -- tests fuzz crates/viola-e2e crates/viola-mcp/tests
  crates/viola-state/tests crates/viola-core/tests crates/viola-agent-claude`, last line exactly the five named files.
- Entry 14 — the `ADRC` diff and `git ls-files --others --exclude-standard` over the same trees, last line exactly
  `tests/cli_agent_kind.rs,tests/hook_agent_kind.rs`.
- Entry 15 — the readers, the plugin and the schemas unchanged, untracked files included.
Base: 1d55228767acb7f00eb0c8700311cbb4fed1302c (HEAD when P4 wrote them). Readings below.

## Controls — implement's one-shot `gate.py control` runs (ids ≤ 16 chars; each removal still compiles)
| id | removes | case |
|---|---|---|
| `agent-word` | the `claude` arm of the word parser (a wildcard arm reads none) | `agent_kind_word_parses_claude_alone` |
| `agent-absent` | the absent-reads-claude arm of `of_recorded` (wildcard none) | `agent_kind_of_recorded_reads_an_absent_kind_as_claude` |
| `replay-agent` | the one assignment reading the line's `agent` | `state_replay_a_snapshot_cut_short_is_replayed_with_the_logged_agent` |
| `line-agent` | the `agent` member of the launch line's `json!` | `start_state_writes_the_launch_line_after_the_lineage_line` |
| `switch-agent` | the one assignment setting the switch's kind | `switch_appends_launch_before_the_spawn` |
| `open-agent` | the `pair("--agent", …)` call | `open_argv_passes_a_given_agent_and_none_by_default` |
Each `--timeout 900`, failing on its own assertion, so a `timeout` reading would not read the guard as held; the shape
that keeps each removal compiling is the plan's (test-plan · decision/control-edit-still-compiles).

## Mechanical checks — read
- Sections present; the 21 modify paths exist; no master in the modify-set; no placeholder.
- The fence parses (30 entries); planlint 0 hits; its six «unchanged» claims read and held (step 4's reworded so the
  launch line's data change reads beside the unchanged kinds).
- Baselines (11 new entries, run on the untouched tree): 5 green (6.57 s) · 6 green (3.65 s) · 8 red, exit 94 — nextest
  refuses the two not-yet-written binaries, the subject this chunk builds · 9 green (12.21 s) · 10 red, last line 0 ·
  11 red, last line 0 · 12 green · 13 red, empty · 14 red, empty · 15 green · 20 recorded. Must-pass and must-fail
  over a scratch clone: `.andromeda/runs/2026-12-01T04-32-03Z-phase/controls-p5.md` — 10 green at 9 / red at 10, 11 green at 2 / red
  at 3, 12 red at a 12-entry list, 13 green on the five / red with `tests/hook_events.rs`, 14 green on the two / red
  with a third and with a deletion, 15 red on `hooks.json` and on an untracked MCP file.
- Citations: I1 and I2 unchanged, none uncited. Research lists parse (23 items). Graph trace present (2 queries).
- Size: 532 lines, 230 of them the fence; about 300 of prose, within 150-400.
- Rows read by search, never whole: the seven rows files sum 323 874 B, past the 250 000 B bound; every row cited is
  present in its rows file (searched by its handle).
- Aggregate B: no master read `picked 0`.
- **Validation-1:** intent-incomplete, amended — the scope still named `--agent claude|generic|agy` and the open
  forks; it now carries the operator's K1, K2, OF-1 and widening words (scope rev 4, `[intent-amended at
  validation-1]`); then aligned.

## Refusals met in this run, each with its letter line
- The bash guard refused `cd` into the run dir (P2): «a cd that would move the cwd» (host-linux.md §Paths); re-issued
  with absolute paths.
- `gate.py scope --lists-only`: `UNPARSED: research.md:57 — too broad a glob — its literal prefix names no directory`
  (gate-contract.md §Scope's list grammar); the files named one by one, `parsed`.
- planlint check 2 HIT: a `matrix#v3-02 notes` amendment on a capability not verified (validation.md check 2: the
  ledger-note form is for an already-verified capability); moved to P5's ledger step.
- My own baseline writer stopped on its assertion (an apostrophe in a TOML literal) before writing; re-written in
  the basic-string form (validation.md check 4 (9)).
- Control 13's first must-pass read red on my control's own edit placed on the wrong line; re-fired, green.

## Landed
- `promoted 2026-12-01-agent-selection-and-kind · chk-xio2n4bj · Agent selection and kind · tx 6166`
- `snapped I1` (the directive), `snapped I2` (the relay)
- `landed 2026-12-01-agent-selection-and-kind/scope rev 4 … tx 6181`
- `landed 2026-12-01-agent-selection-and-kind/research rev 3 … tx 6177`
- `landed 2026-12-01-agent-selection-and-kind/plan rev 6 … tx 6184`
- The run's answers (`rec.py outputs land`) land after the word, before the report (P5 step 5).

## Expected amendments (wrap), with the escalate pattern and who answered
- security-plan `decision/open-closed-argument-allowlist`, `decision/launch-flags-checked` gain `--agent` — pattern
  Boundary widening (rul-r74hshif, rul-bznresq5), answered by the operator's own word, relayed verbatim by
  viola-overseer (inputs#I2); rows he ratified 2026-11-27, amended with a Decisions Log entry. Beside them
  `decision/launch-pair-kept-to-snapshot-and-event-log` and a row that the kind authenticates nothing.
- architecture `contract/event-data/launch`, `contract/instance-snapshot/launch`, `contract/wrapper-event-appends/launch`,
  `contract/cli-verbs/open`, a new `contract/viola-cli-arguments/run-agent`; layout-templates `contract/cli-verbs/run`
  and open's row; design-system `decision/fixed-phraseology-vocabulary`.
- architecture `decision/second-agent-sibling-crate` re-written (OF-3, his word); the provisional rows set standing by
  the marks step; `decision/claude-first-behind-adapter-contract` only if fit reads it a master's.

## Beyond the plan
| # | proposal |
|---|---|
| 1 | v3-02's remaining parts owned by «Generic worker start» (`generic` with its adapter) — a carry proposed at the wrap (K2, inputs#I2) |
| 2 | v3-02's remaining parts owned by «`agy` declarative profile» (`agy` with its adapter) — a carry proposed at the wrap (K2, inputs#I2) |
| 3 | a route insertion «Hook delivery waits for the append», minted at this wrap directly after this chunk, carrying `cry-qpcgfjtt` and residual `res-wmwjrte7` (open, origin 2026-12-01-hook-and-readiness-seam) — OF-4, inputs#I2 |
| 4 | carry `cry-3ctjnwal` met at the wrap by the operator's OF-2 ratification (inputs#I2) |
| 5 | carry `cry-d3qkeorx` met at the wrap: OF-1 answered (v3-01 claimed here) and OF-3 answered (inputs#I2) |
| 6 | carry `cry-ykuvtygj` met by this chunk's v3-01 claim and the module-doc mend (step 9) |

Apply? (yes / review / cancel)
