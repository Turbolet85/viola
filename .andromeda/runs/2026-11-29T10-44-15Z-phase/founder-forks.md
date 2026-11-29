# Founder forks — 2026-11-29-up-after-a-graceful-shutdown (phase P3, written 2026-11-29T11:23:00Z)

Chunk «Up after a graceful shutdown» (`chk-jmsbdsjs`), taken up at `.andromeda/runs/2026-11-29T10-44-15Z-phase/`.
The phase STOPS here for the operator's word on F1–F3. The overseer answers the technical questions (T1–T4) and
the asked facts (Q1–Q2) at the end.

## What P3 measured (research rev 1, `doc:2026-11-29-up-after-a-graceful-shutdown/research`)
- **The CLI's SessionEnd payload has a `reason` field. viola keeps none of it today:** the `session-end` data is `{}`.
  The recorded fixtures hold two values only: `other` on 2.1.283 · .287 · .288 · .302 · .325 · .328, and `clear`
  (`/clear`) on .287 · .302 · .325 · .328.
- **`other` is the CLI's reason when its terminal hangs up (SIGHUP).** This is known by construction, not from a
  separate live reading. viola verify ends its runs with portable-pty's kill, which sends SIGHUP first.
- **No fixture holds the reason a host shutdown gives** (SIGTERM, sent to every process of the session), **nor the
  reason an `/exit` gives.** `prompt_input_exit` appears only in hand-written test cases.
- **Nothing the tree writes today tells this morning's two shutdown ends from the 09:11:59Z `/exit`.** All three are
  the same `session-end` line (source `hook`, data `{}`), and no wrapper line follows any of them.
  - The heartbeat stops within the same second on both paths.
  - The boot time tells them apart only by a time window, and an `/exit` typed just before a reboot would defeat it.
  - Who wrote the line (`channel-unreachable`, the direct append) is partial and racy.
- **The one clean signal is the wrapper's own end.** `viola run` handles neither SIGTERM nor SIGHUP: a signal kills
  it with no line. When its child exits by itself (`/exit`), the wrapper logs `child-exit` and `process-exit`, but
  only in its process log, which `up` never reads.

## F1 — what counts as «ended on purpose» (HIS)
Today an unnamed `viola up` leaves out every instance whose log ends in a `session-end`. On a real shutdown that
leaves out the whole fleet. Which ends should still keep an instance down?
1. **(Recommended) An end the human asked for in the session (an `/exit`, a quit) and a closed terminal window. A
   host shutdown, a logout and a signal from outside are NOT ends on purpose.**
   - *How:* the wrapper records in `events.ndjson` how it ended: its child exited by itself, it took a hangup (a
     closed window), or it took a terminate (a shutdown, a logout, a `kill`).
   - *Cost:* `viola run` gains SIGHUP and SIGTERM handlers that write that one line and then end as they do today. It
     also gains a new viola-core event kind and rows that move in architecture, obs and tests. The row read runs again
     for the new surface.
   - *Risk:* a closed window is told from a shutdown only by which signal reaches the wrapper first. On a shutdown,
     systemd sends SIGTERM and then SIGHUP to the session scope; closing foot sends SIGHUP alone. That order is
     unmeasured on his host. If the hangup wins the race on a shutdown, `up` would leave that instance out.
2. **Only an end the human asked for in the session (an `/exit`, a quit). A closed window counts like a shutdown:
   `up` brings it back.**
   - *How:* the wrapper records only "my child exited by itself". Any end with no such record is taken.
   - *Cost:* smaller, and it does not depend on which signal arrives first or on any CLI behaviour. A window he closed
     on purpose comes back at his next `viola up`, and he closes it again.
3. **Every `session-end` keeps an instance down, as today.** This is the red rule. It is listed only to be refused.

## F2 — what `up` does when it cannot tell (HIS)
Some instances leave no way to tell how they ended: a log written by today's binary before this change, a power
loss, a SIGKILL, a torn last line.
1. **(Recommended) It takes the instance.** A stray window he closes costs less than a fleet that does not come back.
   No new outcome word: the instance prints `live` like any other.
2. **It leaves the instance out.** This is the safe side for a session ended on purpose, but after the first reboot
   on the new binary every instance with an old log stays down until it is named.
3. **It takes the instance and prints a distinct word.** This needs a new outcome word, which amends the ratified
   up output rows (`contract/cli-verb-output/up`, `contract/viola-up-output/*`, `contract/viola-up-output/instance-line`).

## F3 — one capped live capture of the CLI's SessionEnd on a signalled end (HIS)
1. **(Recommended) No capture.** The rule rests on viola's own record from F1 alone, and the CLI's reason stays
   dropped at the parse. No real `claude` starts. No hook-payload field crosses into `events.ndjson`, so no boundary
   widening and no ledger row are needed.
2. **Grant one capture.** One real `claude` start on the standing rig, ended by SIGTERM (and, if he allows, a second
   ended by `/exit`), under the rig's private config. It keeps only the `reason` word and the key names, like the
   StopFailure arm of 2026-11-19. Only then can `session-end` keep a closed reason word.
   - *Cost:* one live reading or two, his to time.
   - *Cost:* a **boundary widening**: a hook-payload field crosses into `events.ndjson`, `wait --json` and MCP `wait`
     (playbook escalate rows `rul-r74hshif` and `rul-p2zl2kgl`; it needs his own word, and the wrap halts on it once).
   - *Cost:* a capability-ledger row with a verify probe, or a named exception like StopFailure's
     (`decision/capability-ledger-gate`, `decision/hook-payloads-recorded-by-verify`).
   - *Cost:* the except cells of `decision/claude-first-no-adapter-trait` and `decision/claude-shapes-in-one-crate`
     already stand at their 200-character bound.
3. **Use the recorded reasons without a capture.** Keep `other` and `clear` as recorded, and read any other word as
   unknown. This rests on what SIGTERM and `/exit` give being unmeasured, so a shutdown and an `/exit` might both read
   `other`. Listed for completeness, not recommended.

## Rows reached (inputs#I1 item 4), searched in all seven masters
- **Terms searched** (`rec.py find --doc all`): `session-end` · `SessionEnd` · `on purpose` · `shutdown` (0 hits) ·
  `up-selection` · `\bboot` · `\bended\b` · `heartbeat…(boot|older|before)` · `reason…(payload|hook|SessionEnd|cli)`.
  The picked rows files were also searched by `sighup|sigterm|hangup|signal|reboot|r4b|capability-ledger|…`.
- **Reached under every option:**
  - architecture `decision/up-selection-rule` (ratified 2026-11-27, needs his word: F1/F2 ARE that word) and
    `contract/cli-verbs/up`, unnamed half only.
  - architecture `decision/one-gone-reader` (the reading lands in `viola-state`).
  - tests `decision/window-reopen-proven-live` and the R4 rows, for the rehearsal's new ending (no re-word).
  - tests `contract/fake-agent-exit/exit-triggers`, `decision/fake-agent-exit-ignores-sighup` and
    `decision/fake-agent-replays-recorded-bytes`: the stand-in fires its recorded SessionEnd on a signal, so a new
    `contract/fake-agent-cli/*` row is needed.
  - security `decision/r5-adopt-script-ends-own-processes`: the script ends only its own processes.
- **Reached under F1 option 1 or 2 (the wrapper's own end record):**
  - architecture `contract/normalised-event-kinds/*` and `decision/event-kinds-agent-neutral` (a new kind).
  - obs `contract/run-start-events/order`, `decision/product-order-from-events-log` and the untraced-line precedent
    (`decision/lineage-line-untraced`).
  - obs `decision/heartbeat-liveness` (no per-tick line).
  - tests `contract/event-line/round-trip` and `decision/unknown-events-counted-skipped`.
  - Not a boundary widening: viola's own fact, no upstream content.
- **Reached only under F3 option 2 or 3 (the CLI's reason kept):**
  - architecture `contract/event-data/session-end` (`{}`), `contract/hook-to-kind-map/sessionend`,
    `decision/capability-ledger`, `decision/cli-capability-ledger`, `decision/capability-ledger-gate`,
    `decision/tolerant-external-payloads` and `decision/unparseable-external-values-unknown`.
  - security `contract/channel-frames/hook-event-revalidation`.
  - tests `decision/hook-payloads-recorded-by-verify` and the drift contract.
  - obs `decision/session-end-hook-budget` and `decision/session-end-perf-gate`.
  - design `decision/api-error-turn-end-shown-as-turn-end` (the precedent).
  - THE BOUNDARY ROW: a hook-payload field into `events.ndjson`. His word is needed; the escalate patterns
    `rul-r74hshif` and `rul-p2zl2kgl` apply.
- **Read, not reached:**
  - `wait`'s wake rows (`contract/channel-wait/wake-kinds`, `contract/viola-wait-output/event-form`): it wakes by
    kind alone.
  - `revive`'s rows: it reads no `session-end`.
  - The board and list rows (`contract/viola-list-board/*`): no gone row reaches `list`.
  - The console gone row (`contract/fleet-console-view/gone-row`): it prints `gone` whatever `ended` reads.
  - a11y `contract/viola-up-output/instance-line` under F2 option 1 (no new word).
  - The named-up rows (his F8).

## For the overseer — technical forks (T) and asked facts (Q)
- **T1** the new kind's name and its closed cause words, if F1 is option 1 or 2 (lean: one wrapper-written kind with
  the causes `child-exit` · `hangup` · `terminate`).
- **T2** where the rule lives (lean: `viola-state` `board.rs` `log_pass`, which reads the newest start's lines only;
  `up.rs` `pick` consumes it; the unused `replay::ended_after_last_start` is retired or rewritten with it).
- **T3** the tests' shape (lean: board unit cases over planted logs, `tests/cli_up.rs` cases over the fakes for a
  shutdown-shaped end and an on-purpose end, and the rehearsal's FAIL side measured red under the old rule first).
- **T4** the rehearsal's ending (lean: a fake-agent option that makes the stand-in fire its recorded SessionEnd on
  SIGTERM, and the script TERMs the stand-in and its wrapper together before it back-dates the beats).
- **Q1** what the wrapper's process logs (`~/.viola/diagnostics/`) hold for `viola-builder` and `child-a` at
  10:11:35Z and 09:11:59Z: a `child-exit` / `process-exit` pair, or none. This is the one signal research names,
  and the directive keeps those files from this phase.
- **Q2** whether viola-builder's shutdown `session-end` (10:11:35.876Z) came by the channel or by the direct append
  (its hook-decision line).
