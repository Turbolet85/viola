# Gotchas

_Known issues, non-obvious constraints, and things that have broken before. Extracted from `doc:architecture` and the specialist plans (measured facts and research findings) by `/andromeda-setup-project`._

Rendered by `/andromeda-setup-project` on the first run and kept current by wrap's cascade; a setup re-run preserves it. Learnings discovered during work sessions go to `session-learnings.md` (curated by `/andromeda-wrap-session`) — this file is for **documented architectural traps**, not runtime discoveries.

## Format

```
## {Short title}
**What breaks:** … **How to avoid:** … **Fix if broken:** … **References:** …
```

## Gotchas

## ConPTY never closes the output stream
**What breaks:** waiting for reader EOF to detect child exit breaks the rule that child exit is detected on the process handle, never on EOF (`pty_backend()` is `openpty`; the ConPTY that never closed its output stream left with the Windows code, recoverable at the tag `multi-os-final`).
**How to avoid:** detect exit only on the process handle, polled on main (never a dedicated handle-wait thread); tests use `child.wait()`, never master EOF.
**Fix if broken:** move exit detection to the handle; log `process-exit{exit_source:"handle-wait"}`.
**References:** arch [PTY]; brief §4.1 Windows details; test-plan §11 E2E.

## portable-pty 0.9.0 garbage reads on Windows
**What breaks:** 0.9.0's Windows garbage-read bug (wezterm#6783) does not bear on a Linux-only build; the pin is `=0.9.0`, and `viola-pty` builds and passes its tests on it unchanged.
**How to avoid:** keep `=0.9.0` (pinned) behind the `pty` seam; 0.9.0's graph holds neither `pin-utils` (RUSTSEC-2026-0441) nor the `serial` crate family.
**References:** arch [PTY]; security §Data Protection (handle inheritance).

## `claude` on PATH is an npm shim
**What breaks:** spawning `claude` by name on Windows hit the npm `.cmd` shim; that case left with the Windows code, recoverable at the tag `multi-os-final`.
**How to avoid:** viola resolves the child program to an absolute path itself (`resolve_program`: a given path as given, a bare name on `PATH`) and spawns that; its one refusal is `ProgramNotFound`.
**References:** brief §4.1; security §Input Validation (child executable resolution).

## Append + exclusive lock fails on Windows
**What breaks:** locking the file you append to breaks the kept layout: lock files are separate, a layout chosen while Windows (where append + exclusive lock fails, rust-lang/rust#54118) was a target, and kept.
**How to avoid:** every guarded file has its own `<name>.lock` sibling; lock that, append to the data file with one `write` per line.
**References:** arch [Database / State Store].

## Git Bash rewrites leading-slash arguments
**What breaks:** `/andromeda-new-session` passed as an argument from Git Bash arrives as `C:/Program Files/Git/andromeda-new-session`. [retired 2026-11-08, census C-556 of doc:viola-0.2.0/census: the Git Bash rewrite and its rewritten-path warning left with the Windows code (`multi-os-final`); the stdin / `--file` and exec-form rule below stands on arch [CLI Conventions] (census C-557)]
**How to avoid:** prompt text only from stdin or `--file`; ~~warn on a rewritten-path prefix~~ (retired 2026-11-08, census C-556); hooks and MCP use exec-form commands (no shell).
**References:** brief §6; arch [CLI Conventions]; design cli Platform notes.

## `DefaultHasher` is not stable across Rust releases
**What breaks:** two viola binaries built by different toolchains compute different endpoint names and cannot find each other.
**How to avoid:** the endpoint hash is hand-written FNV-1a 64 in `viola-channel`; the pinned-binary `<hash>` is truncated SHA-256 (never FNV or `DefaultHasher`).
**References:** arch Data model conventions; security Decisions Log amendment 8.

## macOS caps Unix socket paths at ~104 bytes
**What breaks:** the macOS socket-path cap left with the macOS code; on Linux the endpoint is `<socket dir>/viola-<h12>.sock` in a per-user 0700 directory (`$XDG_RUNTIME_DIR/viola/` or `/tmp/viola-<uid>/`), never the `/tmp` root.
**How to avoid:** short hashed names in a per-user 0700 dir; `run` records the resolved `endpoint` in the snapshot and every other process connects to the recorded path (a child may see a different `TMPDIR`).
**References:** arch Occupied Resources (IPC endpoints); security amendment 2.

## tracing-subscriber writes to stdout and `eprintln`s its own errors by default
**What breaks:** the default writer is stdout (breaks `--json`, hook decision bodies, MCP frames, the child's screen) and `log_internal_errors(true)` falls back to `eprintln` (breaks the hook's no-stderr contract).
**How to avoid:** always `.with_writer(..)` explicitly and `.log_internal_errors(false)`; also `.with_span_list(false)`, `.with_ansi(false)`, the `MillisUtc` timer (the default writes microseconds; `ChronoUtc` writes `+00:00`).
**References:** obs-plan §3 Logging stack (research findings 1–4).

## `panic = "abort"` silently defeats `catch_unwind`
**What breaks:** with an abort strategy a hook panic dies by SIGABRT instead of exiting 0, and the Claude session sees a hook failure.
**How to avoid:** every profile keeps `panic = "unwind"`; gate G3 greps Cargo.toml / cargo config / workflows for every spelling.
**References:** obs-plan §7, §9 G3.

## `jq -s` aborts on a torn line
**What breaks:** slurping ndjson with a torn last line exits 2 and a gate reads garbage as a pass/fail.
**How to avoid:** `awk 1 files… | jq -R -n '[inputs|fromjson?|…]'` (skip torn lines, count them).
**References:** obs-plan §5, §9 G2, D-30.

## `std::env::set_var` is `unsafe` in edition 2024
**What breaks:** tests that mutate the process environment race across threads and fail to compile safely.
**How to avoid:** pass env per child with `Command::env`; `.env_clear()` must re-add `LLVM_PROFILE_FILE` or that run drops out of coverage.
**References:** test-plan §7, §11 Integration.

## ExitPlanMode ignores PermissionRequest `allow`
**What breaks:** approving a plan through a PermissionRequest `allow` leaves the dialog rendered (measured twice).
**How to avoid:** approve a plan only through PreToolUse `permissionDecision: allow` with `updatedInput` set to the tool's own input, unchanged — a bare `allow` left the plan dialog up on live 2.1.288 (the founder's STOP 7 ruling, 2026-10-05); revise via PermissionRequest `deny` + a message saying what to change. Two identical revise messages in a row made the model stop re-presenting the plan.
**References:** brief §4.1 S7; arch ledger rows (S7 is gated by the `plan-approve-revise` row since chunk 2026-10-05-dialog-rows-and-re-probe); requirements v1-15.

## CLI-native modals bypass every hook
**What breaks:** a paste typed while a CLI-native modal is up ("Teach auto mode…") is swallowed; the screen also lags the hooks.
**How to avoid:** the vt100 readiness gate (quiet period + no standing modal + the input box: a footer literal, or the box's own rows — a rule row of the compiled rule char alone, at least 40, above a row opening the compiled prompt char) before any send — the full gate on the compiled `SIGNATURES` only on a verified CLI version (a standing modal refuses at once, while a modal literal's row that is not option-shaped with the box's own rows below it is a quote and does not, save a quote alone on its own line or a code-block line holding only the label, which still refuses; a quiet screen with no input box, as under the CLI's 8.0 s paste hint, waits up to 8.5 s for one), partial otherwise on an unverified Claude CLI (a poisoned model or a screen not quiet within 8.5 s refuses; no row is read), while a generic worker's `InertScreen` always refuses `not-delivered` / `input-not-ready` with no PTY bytes written; every send confirmed after the fact; otherwise `not-delivered` / `input-not-ready`.
**References:** arch [Screen Model], [Delivery Confirmation].

## Local commands fire no UserPromptSubmit
**What breaks:** `/remote-control` (and other built-in local commands) never produce `prompt-submitted`, so a naive confirmation reports `not-delivered`.
**How to avoid:** the ledger lists local commands with their post-condition (`/clear` → SessionStart `clear` + new `session_id`) or "none" → `ok` with `confirmed:false, detail:"unconfirmable"`. The list and the `/clear` row are compiled (`ledger::LOCAL_COMMANDS`, row `local-command-clear`), and `send` classifies a typed text as one of them only when it is exactly a listed name, or that name, one space and a non-empty rest not starting with a space; the typed text (the sent text with every CR LF pair and every other CR as one LF and without its trailing CR and LF characters; nothing else trimmed, no case folding, never a leading-slash test), so `/clear` and a newline, a CR or a CRLF is `/clear`. A listed command with no post-condition, a stdout-echo command with no readable session transcript, or any listed command on an unverified CLI version, is typed and answered `unconfirmable` at once, with no window. `/clear` on a verified version waits the window for a `session-start` with cause `clear` and a new session id, and no `prompt-submitted` claims it; a missed post-condition is `not-delivered` / `no-prompt-submitted`. The `/clear` confirmation is proven on the recorded 2.1.287 variants replayed by the fake agent; against a live CLI it is as measured on 2.1.287 at chunk 2026-10-08-first-live-test-and-self-drive (a `/clear` confirmed by a new session, the next send landing in it). `/compact` is listed with the post-condition a SessionStart with source `compact` and the session's own `session_id` (row `local-command-compact`, probed by Run B's `/compact` paste and stamped on 2.1.287 on the Linux dev host at chunk 2026-10-18-compact-post-condition-ledger-row, its answer read 21 413 ms after the paste): on a verified version a `send` of it waits its own `COMPACT_CONFIRM_WINDOW` (40 s, compiled) for a `session-start` of cause `compact` whose id equals the remembered one, no `prompt-submitted` claims it, and a missed post-condition expires at 40 s as `not-delivered` / `no-prompt-submitted`; on an unverified CLI it is `unconfirmable` at once. No live driver `send` of `/compact` has been made. `/mcp`, alone or with arguments, is confirmed on a verified version by a new `<local-command-stdout>` tag in the session transcript past its end recorded before the paste (only a count crosses, the read bounded by `MAX_FRAME`; row `local-command-echo`, probed by Run B's seventh paste `/mcp disable viola-probe-absent`), with no hook awaited; a missed one is `not-delivered` / `no-prompt-submitted`. `/context` is confirmed the same way on a verified version, by a new `<local-command-stdout>` tag past the transcript's pre-paste end with no prompt submitted (row `local-command-context`, probed by Run B's eighth paste `/context`); on an unverified CLI or before its transcript exists it is `unconfirmable`. Skills are not local commands.
**References:** arch [Delivery Confirmation], [CLI Version Compatibility].

## Long pastes arrive wrapped and escaped
**What breaks:** exact-match delivery confirmation fails on long pastes (wrapped in `<pasted_content id=…>` above ~981 bytes on 2.1.280) and on tag-like text (`<` becomes `<\`).
**How to avoid:** `viola-agent-claude` classifies `harness` on the raw prefix first, then removes the wrapper with its frame, then reverses tag escaping, before emitting `prompt-submitted`.
**References:** arch Ledger rows; test-plan Path 2 step 3.

## The parent session's identity leaks into the child
**What breaks:** started from inside a Claude session, the child inherits `CLAUDECODE`, `CLAUDE_CODE_SESSION_ID`, the Remote Control bridge and the messaging socket/token (the identity-floor names).
**How to avoid:** the R8 rule: every adapter's child loses every inherited `CLAUDE*` name matched exactly (a floor joined with the adapter's own strip), except a name in `config.json` `claude_env_keep`, which a `claude` child alone honours, and always every `IDENTITY_FLOOR` name (beside the floor stands a compiled list of known non-identity hook names, which the floor never strips); log names only (`env_stripped_count` / `env_stripped_known` / `env_kept`), never values.
**References:** brief §4.1 S6; arch Occupied Resources → Environment variables; security Decisions Log 2026-09-25; obs D-34.

## The docs lag the installed CLI
**What breaks:** designing against docs misses real flags (`stream-json` input, `claude attach`) and real behaviours.
**How to avoid:** design against the installed CLI, measured; every relied-on behaviour is a ledger row with a `viola verify` probe (StopFailure excepted: registered with no ledger row and no verify probe).
**References:** brief §4; arch [CLI Version Compatibility].

## A resize before the pump's first look was lost
**What breaks:** a host resize landing between the PTY's spawn sizing and the pump's first size read never reached the child, because the pump took a second `host_size()` read as its baseline (as measured at chunk 2026-09-26-local-linux-pre-push-gate: `spawn` 80×24 → resize +23.7 ms → pump baseline 100×30 at +990 ms; 6/6 red under a forced window).
**How to avoid:** `viola_pty::pump(…, spawned, host_size)` takes the size the PTY was spawned with as its baseline. The forced-window test reaches the window through the `fake-agent`-only `FAKE_AGENT_PUMP_DELAY_MS` seam rather than sampling the race.
**References:** test-plan §5 Module ↔ PTY, §12 `2026-09-27`; arch §Occupied Resources → Environment variables.

## A key written right after a ConPTY resize can fail to reach a test child (H2)
**What breaks:** on the retired Windows runner (its code out of the tree, recoverable at the tag `multi-os-final`) a key written into ConPTY right after `ResizePseudoConsole` returned was never read by the Rust test child, which was blocked in its console read (`ReadConsoleW` through Rust's stdin): measured 13 losses in 200 isolated iterations (6.5 %) of `spawn_runs_a_raw_child_that_sees_its_size_a_resize_and_its_own_exit_code` under `cargo llvm-cov nextest` on `windows-2025-vs2026` 20260922.246.2 (ci#36527891850, job 109274838484). Every loss was class K: the child's size watcher saw the new size with no key, viola's writer had written and flushed the key, and ConPTY wrote no cursor-position request (`dsr-cpr 0`). The loss lies between the ConPTY input-pipe write and that test child's read; **where inside that span, and why, is not established** — an overseer read of microsoft/terminal's current source (relayed at the wrap, not verified here) found no input-buffer flush on the resize path and no reported resize input loss, so this is not recorded as a ConPTY defect. This host's conhost 10.0.26100.8875 read 20/20. [retired 2026-11-08, census C-560 of doc:viola-0.2.0/census: a Windows measurement, history; the product window and the test rule below stand]
**The product window — read on Linux for `claude`:** viola forwards resizes and keys as they come and never holds, queues or reorders a human key behind a resize (a11y-plan §1), so nothing in viola closes this window. Whether the real `claude` (Node/libuv, reading with `ReadConsoleInputW`) loses a key typed right after a resize in `viola run` is **unmeasured**; the rate above is the Rust test child's. On Linux the real `claude` on Linux, run unwrapped in the live rig's own pty (its `KR` arm) on two versions, read `kr-reading: kept`: no key typed right after a resize at the delays the arm measures was lost — no loss at those delays on those versions, never «never loses»; the reading is of the CLI unwrapped, not of viola's own poll lag or the driver's paste, so viola adds no wait (route entry «Key after a resize», 0.2.0, Epoch 4; its chunk's `evidence/live-round.md`). The founder's product question on H2 reads answered on Linux by that reading; the Windows window above left the tree with its code.
**How to avoid (tests only):** a test that writes a key after a resize waits for the child to observe the new size first — the red test now waits for its watcher's `size 120x40` line, and read 200/200 under the same loop (ci#36529038462). That reshaped test does NOT cover the product window: it proves the key arrives once the resize has landed, not that a key racing a resize arrives, and it reads with the Rust child, never `claude`.
**Fix if broken:** read the kept reports in `<temp dir>/viola-pty-watch/` (`<test>.<pid>.report`, `<test>.<pid>.test.report`, `<pid>` the test process's id) by the chunk's localisation rule — class R (no `size` line), K (size seen, key flushed, key lost) or E (key before size) — before changing any wait; never raise `CHILD_WITHIN` or retry the test.
**With the sideloaded ConPTY** (removed with the Windows code, recoverable at the tag `multi-os-final`) (chunk `2026-09-29-sideloaded-conpty`, one windows-2025 run, image `windows-2025-vs2026` 20260828.587, ci#36563868040, the measurement-only race): sideloaded `OpenConsole.exe` 1.24.260710001 lost 0 of 200, the inbox ConPTY 14 of 200 — no rate claimed, and the product window above stays unmeasured for `claude`. [retired 2026-11-08, census C-563 of doc:viola-0.2.0/census: history]
**References:** arch [PTY]; test-plan §5 Module ↔ PTY, §10 Zero-flakiness budget; chunk `2026-09-29-h2-conpty-resize-probe` `evidence/h2-reproduction.md`; chunk `2026-09-29-sideloaded-conpty` `evidence/h2-with-without.md`; microsoft/terminal PR #19535 (post-resize CPR — not seen on either build).

## The sideloaded ConPTY holds the child's start for a DA1 answer
**Retired 2026-11-08** (census C-564 of doc:viola-0.2.0/census): no Windows or macOS target — Linux only since chunk 2026-11-05-linux-only-code-and-ci, the code recoverable at the tag `multi-os-final`; the sideloaded ConPTY's DA1 stall is a Windows-only finding, while the `Piped` DA1 answer under How to avoid still stands in `tests/support/piped.rs` (census C-565 held); this entry is history, not a step.
**What breaks:** on Windows x64 (code out of the tree, recoverable at the tag `multi-os-final`) the sideloaded `OpenConsole.exe` wrote `ESC[1t ESC[c ESC[?1004h ESC[?9001h` at spawn, and the child's start waits until the DA1 query `ESC[c` is answered. A real terminal answers at once; a `viola run` whose stdio is pipes (or any host that never answers) holds the child ~3 s (measured on the dev host: 3.54 s unanswered vs 0.54 s answered, 0.48 s on the inbox host). The answer travels through viola's pump, so the child's start now also waits for the pump.
**How to avoid:** a test that drives `viola run` on pipes answers DA1 the way a terminal would (`tests/support/piped.rs` `Piped` answers `ESC[?1;0c`); viola itself stays silent and never answers. A test timing a window around the child's start keys on the wrapper's child `process-start` line (`claude-child` or `generic-child`), not the child's `start` receipt.
**Open:** the stall of a headless `viola run` is a product finding, a Windows-only finding, left with the Windows code, recoverable at the tag `multi-os-final`.
**References:** arch [PTY]; test-plan §5 Module ↔ PTY; chunk `2026-09-29-sideloaded-conpty` `evidence/da1-stall.md`.

## A stopped wrapper's pipe can still take a hook on Windows
**Retired 2026-11-08** (census C-566 of doc:viola-0.2.0/census): no Windows or macOS target — Linux only since chunk 2026-11-05-linux-only-code-and-ci, the code recoverable at the tag `multi-os-final`; the Windows pipe finding is history, while the stop and kill waits under How to avoid (`wait_endpoint_gone`, `holder_gone`) are Unix rules this row does not retire; this entry is history, not a step.
**What breaks:** on the retired Windows build (its code out of the tree, recoverable at the tag `multi-os-final`) a `viola hook` fired within milliseconds of the wrapper's exit could still reach the exiting wrapper's own `\\.\pipe\viola-<h12>`: measured at ci#36532038635 (`test (windows-2025)`), where the test's hook connected and wrote its `hook.event` 25 ms after the wrapper's `process-exit` line, after the test had seen the wrapper's exit code. `viola hook` still exits 0 silently (fail-open holds), but the notification reads as delivered, so `SessionEnd`'s direct-append fallback is skipped in that window. **Why the pipe outlives the observed exit is not established** — Microsoft's documented `ExitProcess` order closes handles before the exit status is set, which argues against the obvious reading. A pipe-name collision with another home is ruled out: the endpoint name carries the home.
**How to avoid (tests):** "stopped" means the endpoint is gone — a client connect reads NotFound, on Unix refused or NotFound (the harness `endpoint_gone` rule, on Unix through `unconnectable`) — never the exit code alone: the root fixture's `Wrapper::stop` / `stop_keep` wait for it (`wait_endpoint_gone`). After a kill the rule differs: a killed wrapper removes nothing, so on Unix its socket file stays and a wait on the file being absent never ends; `Wrapper::kill` waits on `holder_gone` (a connect to the path refused or the path absent).
**References:** test-plan §10 Zero-flakiness budget; obs-plan §6 fail-open `detail` codes; chunk `2026-09-29-verify-stamped-test-homes-and-harness` research.md §Item 8.

## A dependency's source is not under `~/.cargo`
**What breaks:** on this host `CARGO_HOME` sits on another drive (the registry is not under `~/.cargo`), so a path to a crate's source built from `~/.cargo/registry/src/…` or a guessed `CARGO_HOME` reads nothing, and a search over it reads as "not found".
**How to avoid:** locate a crate's source through `cargo metadata --format-version 1`: the package's `manifest_path` is its `Cargo.toml`, and its parent is the source root at the exact version the lockfile resolved.
**References:** Epoch 2b evolve diagnosis §L4 (its run folder no longer in the tree).

## `cargo clean` removes the dev host's test-home link
**What breaks:** on the Linux dev host `target/e2e-home` is a link to an owner-only tmpfs directory, so a start's pinned copy does not wait behind other builders' writes. `cargo clean` removes the link with `target/`, and the next start makes a plain directory on the shared volume with no signal: the stalled-start reds can return.
**How to avoid:** after a `cargo clean`, re-make the link from the repository root: `ln -s /tmp/viola-e2e-home-<uid> target/e2e-home` (the keepers make the target, and refuse a start whose linked base's filesystem reads less than the 9 GiB `HEADROOM_FLOOR_MIB` free, with the fixed message `e2e-home backing: {free} MiB free, below the {floor} MiB floor`). `test -L target/e2e-home && findmnt -n -o FSTYPE -T target/e2e-home/` reads `tmpfs` when it is in force. `find` over the link needs a trailing slash on the start point.
**Fix if broken:** a stalled-start red is first a question about the backing: read that check before anything else, and report it; never re-run for a green.
**References:** arch §Occupied Resources (Repository, Filesystem); test-plan §3 Test data bootstrap; chunk 2026-10-07-test-homes-off-the-contended-volume `evidence/backing.md`.

## The `mutants` profile kills a root test at 15 s
**What breaks:** under the nextest `mutants` profile a root test is killed at 15 s (5 s × 3), 5 s above `CONFIRM_WINDOW_FALLBACK`; a harness test (`package(viola-e2e)`) at 30 s. A test that waits out a designed floor (verify's waits of the gate's 8.5 s maximum, about 43 s; the product's 10 s confirmation window or a send under a held paste hint, 8.7–9.9 s, within a few seconds of the kill under host load) passes under profile `ci` and can be killed there, and a mutation run then ends before any mutant is graded. The first matching override wins, so a class override listed after a broader filter that also matches the test never applies.
**How to avoid:** a test that waits out a designed floor carries `send_window_`, `send_under_the_paste_hint_` or `verify_window_` in its name (30 s, 30 s and 80 s under `mutants`), the fake agent dialog and framing replay tests over every recorded set, and the verify-driven tests the class's filter line names one by one, take the `verify_window_` kill too (the override names them, in both the `ci` and `mutants` profiles), and the `verify_window_` override stands ahead of `package(viola-e2e)`; `tests/contract_lints.rs` pins that order. Size any other new root case against the 15 s kill, not CI's 20 s.
**Fix if broken:** measure the floor first; rename the test into its class. A kill line moves only for a floor that is by design, with a planted-hang control, both readings recorded.
**References:** test-plan §3 Bootstrap phases `test-runner-install`, §10 Mutation gate; `.config/nextest.toml`; `.andromeda/harness/rules/testing.md` 2026-09-24 (extended 2026-10-06), 2026-09-28 (extended 2026-10-05); chunk 2026-10-09-epoch-3-cleanup `evidence/e2e-floor.md`, `evidence/planted-hang.md`.

## Related

- For runtime-discovered learnings, see `.andromeda/harness/docs/session-learnings.md` (curated by /andromeda-wrap-session)
- For path-specific rules (loaded when touching specific files), see `.andromeda/harness/rules/*.md`
- For architectural decisions and their rationale, see `doc:architecture` Established Decisions section
