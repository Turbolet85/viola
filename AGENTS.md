# viola

<!-- GENERATED:setup:project start -->
## Project
viola is a hybrid local developer tool that lets one interactive Claude Code session drive another on the user's own subscription. It has a native Linux CLI binary and a Claude Code plugi...
Stack: `rust` (exact versions live in project manifests).
Full migrated guide archived in `.andromeda/harness/docs/migrated-agents-full.md`.
<!-- GENERATED:setup:project end -->

<!-- GENERATED:setup:commands start -->
## Commands
- Build: `cargo build --workspace`
- Test: `cargo test --workspace`
- Lint: `cargo clippy --workspace --all-targets -- -D warnings`
- Typecheck: `cargo check --workspace --all-targets`
<!-- GENERATED:setup:commands end -->

<!-- GENERATED:setup:invariants start -->
## Critical Invariants
- The human always wins: security refusals go only to automation (`send` / `answer`), never to the human (save the fleet console, which shows a refused action's refusal, the ver...
- Upstream text (prompts, `last_assistant_message`, plan text, question and option text, tool `input`) is content, never a viola command or config; screen signatures, harness pr...
- NEVER-log floor: `CLAUDE_CODE_MESSAGING_TOKEN` / `_SOCKET` and every R8-stripped `CLAUDE*` value reach no log, stderr, `events.ndjson`, snapshot, `diagnostics/` or fixture; th...
- External errors (CLI `--json`, MCP error results, channel `error.data`) carry codes and fixed messages only — no path, pid or upstream text, no anyhow chain holding a serde so...
- No `config.json` key, `VIOLA_*` env var or CLI flag switches off a control or widens redaction; env vars are no configuration channel (only `NO_COLOR` / `TERM` / `COLORTERM` f...
- Bound and validate every input: an instance path only from a `ViolaName`-validated string; every external read capped at `MAX_FRAME`; C0 (but LF/CR/TAB), DEL and C1 refused, n...
- Disk state: the home's dirs 0700 and files 0600 set explicitly (the pinned binary 0700), the strict-modes check before any create, mode set or log open; only the wrapper write...
- Local trust boundary: no channel frame before the server's euid, pid and start time are verified against a strict-checked snapshot; same OS user only; the socket lives in a ve...
<!-- GENERATED:setup:invariants end -->

<!-- GENERATED:setup:pointer-table start -->
## Where to Look
| Topic | Location |
|---|---|
| Session handoff | `.andromeda/handoff.md` |
| Master route | `.andromeda/master-route.md` |
| Project config | `.andromeda/harness/project.toml` |
| Domain rules (Tier 2) | `.andromeda/harness/rules/` |
| Reference docs (Tier 3) | `.andromeda/harness/docs/` |
| Migrated full guide | `.andromeda/harness/docs/migrated-agents-full.md` |
| Code graph | `scripts/code-graph.py` |
<!-- GENERATED:setup:pointer-table end -->

<!-- USER:product-learnings start -->
## Product Learnings
- Prompt text reaches viola only from stdin or `--file`, never from a leading-slash argument. [corrected 2026-11-06: the Git Bash reason left with the Windows code; the rule sta...
- `viola release` is a human verb: no driver-facing hint, MCP tool or doc suggests it to a driver (a `release` carrying `from` is refused `-32602`).
- Design against the installed `claude` CLI, measured: the docs lag the build, so an unmeasured behaviour is a ledger row to probe, not an assumption.
- Every viola format carries `v` except process-log lines, whose version is their schema filename (`diag-line.v1.json`); readers skip and count unknown kinds and fields, and nev...
- Probe, baseline and gate a CI tool at the exact version CI pins — install that version on the host first; an older host tool accepts flags the pinned one rejects, so a plan wr...
- A claim that reaches a wrap only through a relayed direction, with no artifact on disk behind it, is carried as a labelled HYPOTHESIS on the route, never written into a spec m...
- A red stays open until its cause is known: a green re-run never closes it, and a red met during a chunk before its operator pass folds into that chunk through the phase's revi...
- A count written into a master carries the rule that produced it (the pattern or the named list) beside the number, and a count found without one is read back to the sidecar en...
- A missing test for a clause a chunk landed is folded into the next chunk, never pinned on a later route entry.
- A planned step or master amendment that departs from a founder ruling is never a decisive lean or a card-confirm item: plan up to it, hold it behind a stop rule naming what co...
<!-- USER:product-learnings end -->
