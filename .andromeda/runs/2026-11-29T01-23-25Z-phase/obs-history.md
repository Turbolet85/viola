@history_item n=1 marker=2026-11-28-console-actions
**2026-11-28-console-actions** — (6. Log Coverage, amd-jskjmrhg) reshaped contract/diag-line-fields/console-key: one line per key read with a word of its closed set; on the editing line one read's keys fold into at most one line a class (text, backspace, unbound) with a count; no key bytes or typed text ever reach a line; and added contract/diag-line-fields/console-action. F2's floor drops every key but q, Ctrl-C and a resize. A dropped key is still read, so the plan has to say which console-key word it logs below the floor. That word has to fit this closed set and the fold-per-class rule, and the kept editing-line text must never reach a line.

@history_item n=2 marker=2026-11-28-console-actions
**2026-11-28-console-actions** — (1. Obs Scope Summary, amd-psl5w2fd) widened decision/no-interactive-terminal-interface's except to the console's row selection, confirm, answer prompt and one editing line. These are the very prompts F2 keeps open across the stretch below the floor, so keeping them adds no new interactive surface beyond this named exception. Still PROVISIONAL on the delegate's confirm for the epoch batch.

@history_item n=3 marker=2026-11-28-console-actions
**2026-11-28-console-actions** — (3. Observability Harness Contract, amd-sesxcnjm) contract/console-output/stdout: the screen is plain ASCII with no colour, bar the editing line, which echoes typed text with every control escaped. When F2 redraws a kept prompt or editing line once the frame fits again, it must redraw under this same stdout rule.

@history_item n=4 marker=2026-11-28-console-actions
**2026-11-28-console-actions** — (6. Log Coverage, amd-oyksspav) decision/console-agents-probe-volume: other console lines are written only on a real change, a key read or a finished action child. A key dropped below the floor is still a key read, so its console-key line falls inside this accepted volume. Adding any other per-key or per-resize line would widen it.

@history_item n=5 marker=2026-11-28-console-actions
**2026-11-28-console-actions** — (4. Span / Trace Coverage, amd-43fhjdgg) added decision/console-action-untraced: a console action runs its verb as a child of the console's own executable. It is observed by one console-action line plus the child's own cli log, with no span. F8 makes `v` on a gone row ended this boot revive it through `viola up <name> --json`. That revive is traced exactly this way, so the named up's cli log is the action's trace. PROVISIONAL.

@history_item n=6 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** — (6. Log Coverage, amd-p2pmnng3) contract/diag-line-fields/console-frame: logged on the first draw, then only when one of cols, rows, shown, hidden or fits changes. An unread size logs 0x0, not fitting. Crossing the 80x24 floor flips `fits`, so each crossing writes one console-frame line. The plan should rely on that line rather than add a floor-specific one. PROVISIONAL.

@history_item n=7 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** — (6. Log Coverage, amd-7dzr3jv7) added decision/console-agents-probe-volume, the console's accepted log volume into a never-rotated console.ndjson. It also set decision/symlink-skip-logged-as-count's except so that the console writes parse-rejected state-entry only when the scan's counts change. Both rows bind any new console line F2 might add.

@history_item n=8 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** — (1. Obs Scope Summary, amd-4ce54kxv; 2. Telemetry Strategy, amd-ircxsbaq) made viola console's board scan refused mid-run a third carrier of process-exit detail strict-modes-failed with exit 1, beside verify and up's home tree. The picked rows contract/process-exit-detail/strict-modes-failed and decision/strict-modes-failure-lines rest on it. F2's key-dispatch change must leave the loop's exit path intact.

@history_item n=9 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — (1. Obs Scope Summary, amd-wfo7ogkh and amd-k6n2anto) made console the fifth process role: contract/diag-line/process, contract/log-line/process and contract/diagnostics-files/console. It added the console to decision/distinct-detail-code-per-exit-cause's except (its terminal check writes no line) and to decision/no-process-log-without-instance's except (console.ndjson, no instance). It also added console to decision/log-file-basenames-follow-tests. Together these define the console's log, which F2's key handling writes into.

@history_item n=10 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — (3. Observability Harness Contract, amd-frnmhdpg, amd-q52x27cp and amd-6efu3ipl) contract/process-log-line/process now names console as writing console.ndjson with no instance. contract/diagnostics-line/role-file-line-size keeps console lines codes-only and under 4 KiB, and contract/diagnostics-files/paths gains console.ndjson. Any console line this chunk touches stays codes-only.

@history_item n=11 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — (6. Log Coverage, amd-ly2ltx4r) added contract/diag-line-fields/console-frame and console-key. These are the console's frame and key lines, with the frame's fits flag and the key's closed class, and F2's floor rule is observed through them.

@history_item n=12 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — (3. Observability Harness Contract, amd-3lyz52xg) added contract/console-output/stdout, which gives the console's stdout to its screen alone. (1. Obs Scope Summary, amd-jmfk7fo6) replaced absence/interactive-terminal-interface with decision/no-interactive-terminal-interface, the console its one named exception, on the operator's own answer «Именное исключение». F2's below-floor behaviour lives inside that exception.

@history_item n=13 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — (4. Span / Trace Coverage, amd-szmte3sh) added contract/cli-log-file/up: under a parsed VIOLA_NAME, after its strict board scan and inside cli.up, the log holds up's process-start and process-exit, one process-start{subject:"terminal"} per spawn and state-recovered. A refused scan writes no line. F8's named arm changes only `pick`, so a named up taking any gone instance must log exactly this shape.

@history_item n=14 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — (6. Log Coverage, amd-otyhke6a) added contract/process-exit-detail/exit-1-up: exit 1 carries detail not-live when any instance reads not-live, and no detail when the exit 1 comes from no-session, cwd-missing, session-live or not-taken alone. F8 keeps `not-taken` for a name the scan does not hold. A named gone instance ended this boot moves from not-taken to taken, which changes which exit and detail `tests/cli_up.rs` reads.

@history_item n=15 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — (6. Log Coverage, amd-nohbky3m) contract/diag-subject/terminal: one process-start, with no process-exit, per terminal open or up spawns. It also named up as a writer of strict-modes-failed and gave decision/symlink-skip-logged-as-count its except: up never takes the strict board read and writes no parse-rejected state-entry line. contract/process-exit-detail/boot-time-unread was added too. The named arm must keep the no-strict-read board path and the terminal-start-only shape.

@history_item n=16 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — (1. Obs Scope Summary, amd-4ohqryia and amd-zigefsdw) contract/process-log/child-and-probe-lifecycle now gives the terminal viola up spawns a process-start alone. decision/strict-modes-failure-lines and contract/process-exit-detail/strict-modes-failed now name up's own process-exit for a home tree refused after its board scan. These are rows this chunk rests on and must leave unchanged.

@history_item n=17 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — (2. Telemetry Strategy, amd-dntl63mx) named up's board scan in contract/strict-modes-refusal-exit/21 and up's home-tree check in contract/strict-modes-refusal-exit/1. (3. Observability Harness Contract, amd-ilggz2ka) gave decision/strict-modes-before-diagnostics its except: up's home-tree check runs after its board scan opened the log. The refusal order of a named up must stay as built.

@history_item n=18 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** — (amd-o3ixp7o4, amd-nnehuuuq, amd-hmlr6dgt) ratified on the operator's own word the PROVISIONAL viola-up rows: boot-time-unread, exit-1-up and cli-log-file/up. They now stand. A change to their wording in this chunk would be a real amendment, not a cleanup of a delegate mark.

@history_item n=19 marker=2026-09-27-instance-state-and-start-order
**2026-09-27-instance-state-and-start-order** — `already-live` was logged for a live and a stale holder, and a `gone` holder was taken over with no exit-1 line (`run.collision_check` outcome `free`). This is the precedent for what "gone" means and why reviving a gone instance writes no refusal line, which is the class F8's named up now takes whatever its heartbeat.

@history_item n=20 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — (amd-nen7xeyv, a stale holder's code is `stale-heartbeat`) a stale holder now reads stale-heartbeat, already-live reads a live holder or a fresh replayed beat, and a gone holder is still taken over with no exit-1 line. These are the picked rows contract/run-start-failure-detail/already-live and stale-heartbeat. A named up taking a gone instance whose heartbeat is recent must still land on the gone side of these readings.

@history_item n=21 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — (amd-mrniytom, exit 21's logged causes) `without_endpoint` reads a no-endpoint directory as instance-dead and anything else as unwrapped-name, writing no line, with the instance check first. This is the picked row contract/no-endpoint-instance/classification, which the board's reading of gone instances rests on.

@history_item n=22 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — (amd-tnjfck73, Founder Direction 4's codes) named the distinct exit-21 and exit-1 detail codes and the strict-modes-before-log carve-out, the source of decision/distinct-detail-code-per-exit-cause. An exit cause the named arm adds or moves needs its own code, with no path or pid.

@history_item n=23 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** — (amd-zxm2sqyg, the snapshot readers over a replayed snapshot) `run.collision_check` over a replayed snapshot: a beat no older than STALE_AFTER is already-live and an older one free; an absent snapshot or failed read is free. This is the picked row contract/run-span-attributes/run-collision-check. A named up reviving an instance whose heartbeat is not yet stale meets this check at the revived start.

@history_item n=24 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** — (amd-xd42ni3x, the refusal-telemetry record) a strict-modes check refused before any log opens carries no logged detail code, only its exit code, stderr pair or --json document. This is the except of decision/distinct-detail-code-per-exit-cause and the base of decision/pre-log-strict-refusals-write-no-line.

@history_item n=25 marker=2026-10-16-remove-the-browser-leg
**2026-10-16-remove-the-browser-leg** — (amd-sa64rbtw) no process logs a liveness transition: run touches heartbeat every 1 s, `list --json` exposes liveness, and the flip is a heartbeat older than 5 s. These are the picked heartbeat rows (decision/liveness-transitions-not-logged, contract/list-liveness/stale-threshold). F8's named pick must not log a liveness reading of its own.

@history_item n=26 marker=2026-10-11-the-board-viola-list
**2026-10-11-the-board-viola-list** — the board read's call site writes one parse-rejected{parser:"state-entry"} line per nonzero scan count, naming no entry, and `board::scan` logs nothing. This is where decision/symlink-skip-logged-as-count began, the row whose up and console exceptions bind both halves of this chunk.

@history_item n=27 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** — (amd-wje27bqn) revive --list logs as cli only under a parsed VIOLA_NAME after its check, and with no name there is no log. This is the precedent for decision/cli-log-only-under-viola-name, which contract/cli-log-file/up follows. A named `viola up <name>` still logs under the caller's VIOLA_NAME, never the target's name.

@history_item n=28 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — (amd-6d2oxlhy and amd-lmjqnkhr) added not-live and terminal-not-found to contract/process-exit-detail/exit-1 and added the terminal spawn to contract/process-log/child-and-probe-lifecycle. The not-live detail is what exit-1-up reuses, and the terminal subject is what up's spawns log.

@history_item n=29 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** — (amd-eutneckp, amd-vzibbx6o and amd-rg4iquwi) decision/exit-code-log-field retires exit 11, never reused. decision/diag-schema-additive-only and decision/log-fields-additive-only were narrowed, on the operator's «Сузить правило», to forbid removing only a field the product still emits. A new up or console outcome must not reuse exit 11 and may only add to the diag-line schema.

@history_item n=30 marker=2026-11-15-live-round-on-the-trimmed-product
**2026-11-15-live-round-on-the-trimmed-product** — (amd-b3kn6ucj) decision/events-stream-never-rotated: a reused instance name keeps earlier starts' lines at the head of events.ndjson, and a start's own lines are read from where that start begins. A named up reviving an instance ended this boot reuses its name, so the chunk's tests must read the revived start's lines from its own offset.
