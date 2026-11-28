@history_item n=1 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (1. Obs Scope Summary: 5 row(s), amd-wfo7ogkh) — added the console role (`process` enum five words, `contract/diagnostics-files/console`) and set `~ decision/distinct-detail-code-per-exit-cause` so viola console's terminal check writes no line, its cause only the fixed stderr pair; a no-terminal / below-floor reading in this chunk's mode tests must expect no log line there, PROVISIONAL on the delegate (inputs#I2 Q3).

@history_item n=2 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (1. Obs Scope Summary: 3 row(s), amd-k6n2anto) — `~ decision/no-process-log-without-instance` gained the console exception (home-level console.ndjson, no instance) and `~ decision/log-file-basenames-follow-tests` names console.ndjson; the PTY-driven console tests read that one file under the test-owned home.

@history_item n=3 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (3. Observability Harness Contract, amd-frnmhdpg · amd-q52x27cp · amd-6efu3ipl) — `contract/process-log-line/process`, `contract/diagnostics-line/role-file-line-size` and `contract/diagnostics-files/paths` gained console (codes-only, under 4 KiB, no instance key); any witness this chunk adds over console.ndjson asserts against these.

@history_item n=4 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (6. Log Coverage: 2 row(s), amd-ly2ltx4r) — `+ contract/diag-line-fields/console-frame` and `+ contract/diag-line-fields/console-key`: the frame line (cols, rows, fits; 0x0 not fitting below the floor) and the per-key line whose bytes never reach a line; the one-line below-80×24 mode and per-mode key traces of SC 2.1.1 / 2.1.2 read through them, PROVISIONAL (inputs#I5).

@history_item n=5 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (7. Error Capture & Reporting, amd-mve4nf3f) — `+ contract/panic-outcome-by-role/console`: a dispatch error or caught panic restores the terminal first, then logs internal-error and exits 1; the «no trap» reading that the terminal is always left (raw mode undone) rests on this row, PROVISIONAL (inputs#I4).

@history_item n=6 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (3. Observability Harness Contract, amd-3lyz52xg) — `+ contract/console-output/stdout`: console stdout is its screen alone, refusals and internal error to stderr; the TUI-boundary and «no colour» clauses measure against it.

@history_item n=7 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (1. Obs Scope Summary: 3 row(s), amd-jmfk7fo6) — `− absence/interactive-terminal-interface → decision/no-interactive-terminal-interface`, the console its one named exception, the operator's own answer «Именное исключение»; this is the TUI boundary row the fleet starts (`open`, `up`, `revive`) must stay outside of — no prompt, TUI or pager of their own.

@history_item n=8 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (10. SLO Invariants & Telemetry Budgets, amd-w5s5ntcs) — `~ decision/zero-unlogged-panics` gained console, so G2 counts console.ndjson panic lines; a PTY-driven console test home must sit under `target/e2e-home/` to be covered.

@history_item n=9 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (6. Log Coverage: 1 row(s), amd-p2pmnng3) — `~ contract/diag-line-fields/console-frame`: logged on the first draw then only on a change, with shown and hidden counts; a redraw test (SC 2.4.7 selection surviving a redraw) must not expect a frame line per draw, PROVISIONAL (inputs#I4).

@history_item n=10 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (6. Log Coverage: 3 row(s), amd-7dzr3jv7) — the console's agents thread writes agents-probe pairs (`~ contract/diag-subject/agents-probe`), parse-rejected state-entry only on a count change (`~ decision/symlink-skip-logged-as-count`) and `+ decision/console-agents-probe-volume`; a test reading console.ndjson meets these background lines between key lines, PROVISIONAL.

@history_item n=11 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (4. Span / Trace Coverage, amd-yblm2qmw) — `~ contract/state-recovered/scanned`: the console writes state-recovered into console.ndjson with no instance; a fixture with an unreadable snapshot yields that line, PROVISIONAL.

@history_item n=12 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (1. Obs Scope Summary · 2. Telemetry Strategy, amd-4ce54kxv · amd-ircxsbaq) — a board scan refused mid-run ends the console exit 1 with process-exit strict-modes-failed (`~ contract/process-exit-detail/strict-modes-failed`, `~ contract/strict-modes-refusal-exit/1`); one of the console's exits a no-trap mode map must name, PROVISIONAL (inputs#I5).

@history_item n=13 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (6. Log Coverage: 2 row(s), amd-jskjmrhg) — `~ contract/diag-line-fields/console-key` (closed key word set; editing line folds a read into one line a class with a count, no typed text) and `+ contract/diag-line-fields/console-action` (verb, exit_code per finished child); key-reach tests read the key word, never bytes, and must respect `decision/typed-keys-never-logged`, PROVISIONAL (inputs#I5, inputs#I7).

@history_item n=14 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (1. Obs Scope Summary: 1 row(s), amd-psl5w2fd) — `~ decision/no-interactive-terminal-interface` except now names the row selection, a confirm, an answer prompt and one editing line: the modes this chunk's SC 2.1.2 map covers; a new mode or key is outside the row and a product fork, PROVISIONAL for the epoch batch.

@history_item n=15 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (3. Observability Harness Contract: 1 row(s), amd-sesxcnjm) — `~ contract/console-output/stdout`: no colour and plain ASCII bar the editing line, which echoes as typed with every control escaped (his Q9 «Показывать как набрано»); the SC 1.4.1 «states by word, no colour» reading and `decision/controls-escaped-in-terminal-output` measure against this, PROVISIONAL.

@history_item n=16 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (6. Log Coverage: 1 row(s), amd-oyksspav) — `~ decision/console-agents-probe-volume`: other lines only on a real change, a key read or a finished action child; nothing is logged while an action runs, so «no spinner» has no log trace beyond the final console-action line.

@history_item n=17 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (4. Span / Trace Coverage: 1 row(s), amd-43fhjdgg) — `+ decision/console-action-untraced`: an action is the child verb run one at a time, observed by console-action and the child's cli log, no span; the «no spinner» clause (what the console draws during the up-to-53.5 s child) reads against this row, PROVISIONAL (inputs#I7).

@history_item n=18 marker=2026-11-08T20-32-52-wrap
**2026-11-08T20-32-52-wrap** (version census 0.2.0, amd-prscbdsh) — no frontend scenario; the terminal fleet console's scenarios owed by «Console scaffold» (census C-312); the console is the only graphical-free UI surface the a11y reading may address.

@history_item n=19 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** (6. Log Coverage: 2 row(s), amd-6d2oxlhy) — exit-1 details terminal-not-found and not-live from viola open and `+ contract/diag-subject/terminal`; the TUI-boundary reading of open's terminal output rests on these codes and the spawned terminal's subject.

@history_item n=20 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** (4. Span / Trace Coverage: 4 row(s), amd-qne6ykzo) — run.window under --origin, `+ contract/cli-log-file/open` (open logs as cli into the opened name's file inside cli.open) and `+ decision/window-line-untraced`; what open writes vs. what the spawned terminal holds is bounded here.

@history_item n=21 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** (1. Obs Scope Summary · 2. Telemetry Strategy, amd-lmjqnkhr · amd-4hcnuf6k) — the terminal spawn joined `contract/process-log/child-and-probe-lifecycle`, a window line joined the start order, and open exits 1 on a strict-modes refusal with the strict-modes-failed document under --json.

@history_item n=22 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (6. Log Coverage: 4 row(s), amd-nohbky3m) — measured and ruled: open and up write the terminal's process-start alone (the terminal outlives the verb); up writes strict-modes-failed on its exit 1, no parse-rejected state-entry, and `+ contract/process-exit-detail/boot-time-unread`; trap: never expect a terminal process-exit; ratified 2026-11-27 (amd-o3ixp7o4).

@history_item n=23 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (1. Obs Scope Summary: 1 row(s) · 2 row(s), amd-4ohqryia · amd-zigefsdw) — `~ contract/process-log/child-and-probe-lifecycle` (terminal a process-start alone) and `~ decision/strict-modes-failure-lines` / `~ contract/process-exit-detail/strict-modes-failed` (up's home tree refused after its scan logs a line), the rows this chunk's fleet-start reading cites.

@history_item n=24 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (2. Telemetry Strategy · 3. Observability Harness Contract, amd-dntl63mx · amd-ilggz2ka) — up's board scan exits 21 and its home-tree check exits 1 on a strict-modes refusal; `~ decision/strict-modes-before-diagnostics` gained up's exception (its later refusal ends an already-open log).

@history_item n=25 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (4. Span / Trace Coverage · 6. Log Coverage, amd-szmte3sh · amd-otyhke6a) — `+ contract/cli-log-file/up` (cli-<VIOLA_NAME>.ndjson only under a parsed name, one process-start{subject:"terminal"} per spawn) and `+ contract/process-exit-detail/exit-1-up` (not-live, else no detail); R4b's rehearsal reads up's outcomes through these, ratified 2026-11-27 (amd-nnehuuuq, amd-hmlr6dgt).

@history_item n=26 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (3. Observability Harness Contract: 1 row(s), amd-u2v2pm5c) — `~ contract/run-terminal-output/child-output`: before the child, a keyed start's automatic-verify lines and the verify child's output may reach the terminal, none under revive --json; while the child runs nothing of run's own — the TUI-boundary clause for revive's start reads against this, the operator's «Привести к построенному».

@history_item n=27 marker=2026-09-28-cli-output-tokens
**2026-09-28-cli-output-tokens** — run's one pre-spawn terminal exception is every start refusal as two fixed stderr lines through `src/human.rs` `refuse` → `write_refusal`; the origin of `contract/run-terminal-output/start-refusal`, what revive's start may write before any child.

@history_item n=28 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (every refusal of `revive --json`'s start prints its document, amd-lyzkv6h4) — `refused_with` prints the document in place of the pair before `spawn_child`, and a `pump_child` error prints nothing: the child has held the terminal and viola writes nothing past it — the revive half of the TUI boundary.

@history_item n=29 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** (revive --list logs as cli, amd-wje27bqn) — `viola revive <name> --list` is role cli under a parsed VIOLA_NAME, its refusals the --json document; the source of `contract/revive-list-stderr/refusal-pair` and `decision/revive-start-logs-as-run` this chunk's revive reading cites.

@history_item n=30 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** — the `list` colour layer adds no stderr writer and its `unable` / `hint:` pair carries no SGR (`contract/list-stderr/unable-hint-pair`); a precedent for SC 1.4.1 that no refusal conveys state by colour.

@history_item n=31 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (the socket-directory refusal's human pair, amd-3cepzjzu) — the pair is plain ASCII, `hint:` last, no SGR, naming only the parsed ViolaName, by pointer to design-system §Surface: cli (`contract/refusal-stderr-pair/socket-dir-refused`); wording kept out of obs, so a SC 3.2.4 label reading belongs to design-system.

@history_item n=32 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** (4. Span / Trace Coverage (2 of 2), amd-n7rc6pgf) — `+ contract/cli-log-file/switch` and turn-running while a switch stands; the console's switch action is that child verb, observed by its own cli log; ratified 2026-11-27 (amd-ef3endhz).

@history_item n=33 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** (4. Span / Trace Coverage: 1 row(s), amd-wxawu3fk) — `+ contract/cli-log-file/focus` under cli.focus, a command for the human only (F-A arm 1, ratified amd-oc3xjzdq); the console's focus action runs this child, and a reach test must not dispatch to the real compositor.

@history_item n=34 marker=2026-10-17-end-to-end-path-binary-and-harness-legs
**2026-10-17-end-to-end-path-binary-and-harness-legs** (amd-qik2pru5) — `agent-run status` reads degraded for a stale or absent item, a gone instance being omitted from `list`; the same board omission that makes R4b's `gone=0` blind, the reason R4b-2 reads `instances/` instead.

@history_item n=35 marker=2026-11-15-live-round-on-the-trimmed-product
**2026-11-15-live-round-on-the-trimmed-product** (2. Telemetry Strategy · 4. Span / Trace Coverage, amd-b3kn6ucj · amd-ls7lyzkg) — events.ndjson is never rewritten, a reused name keeps earlier starts' lines at its head, and a start's order is read from that start's own lines; R4b-1's «two newest session-start lines, the newer after this boot» must read from the tail, not the head.

@history_item n=36 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** (1. Obs Scope Summary: 2 row(s), amd-6fxc5tvh) — `~ contract/run-start-events/order`: wheel, lineage, launch before session-start, the four start records R4b-1's parent-edge reading sits among.

@history_item n=37 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** (8. PII Scrubbing & Compliance, amd-5hbrnpfv) — `+ decision/lineage-names-confined`: parent and role reach only product surfaces, never a process-log or detail line; R4b-1's parent-edge check prints words only and must not copy a name or id into a log, ratified 2026-11-27 (amd-wuwlztdk).
