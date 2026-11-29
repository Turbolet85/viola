# Answer card — 2026-11-29-session-workspace-restored-by-up (wrap 2026-11-29T18-16-53Z, written 2026-11-29T18:46:18Z)

## The answers it covers (his own, relayed verbatim by viola-overseer, inputs#I3)
His dialog in the overseer's session, read back at 2026-11-29T17:15:22Z:
- **F1 «Стол, где окно было при старте (Recommended)»** — a session's own workspace is the one its window was on when
  its wrapper started (for a session `up` brought back, the one `up` put it on); a later move is not followed.
- **F2 «Да, только чтение (Recommended)»** — every start with no window step (a plain `viola run`, a hand `viola
  revive`, `viola adopt`) makes ONE read-only `clients` read for its own window at start, nothing moved or dispatched,
  its terminal found by the bounded ancestor walk in memory. His own answer to the boundary widening, given after he
  saw it with its rows named: this dialog IS the card's word (inputs#I4 item 1).
- **F3 «Как сейчас (Recommended)»** — an unreachable recorded workspace: the window opens where `up` was typed, its
  line the failure word or `unplaced`; the next start records its new workspace. No new code.
The overseer's technical answers T1 (the line only on a read), T3 (the bound), T4 (the origin word) shape a row's
words where named below; they are a delegate's, PROVISIONAL in the entry where a row rests on them.

## The escalated operations lying wholly inside them (14)
- ops-architecture.md · contract/wrapper-event-appends/window · standard-contracts · fit: fits type 3 — the line under --origin or when a start's read found its window (F2; T1)
- ops-architecture.md · contract/viola-cli-arguments/revive-origin · standard-contracts · fit: fits type 3 — a flag-less revive records, unplaced, the window its start reads (F2)
- ops-security-plan.md · decision/start-ancestor-walk-in-memory · data-protection · fit: fits type 1 — the third ancestor walk, at most 8 pids, in memory (F2)
- ops-security-plan.md · decision/start-reads-own-window-only · authentication-authorization · fit: fits type 1 — one clients read, nearest pid of the ancestry, moves nothing (F2)
- ops-design-system.md · contract/placement-word/unplaced · surface-cli · fit: fits type 3 — «or the start read its window and moved none» (F1, F2)
- ops-design-system.md · contract/origin-word/agent · surface-cli · fit: fits type 3 — a start's own read from inside a wrapped session (F2; T4)
- ops-design-system.md · contract/origin-word/cli · surface-cli · fit: fits type 3 — a start's own read from a human shell (F2; T4)
- ops-layout-templates.md · contract/cli-verbs/adopt · surface-cli · fit: fits type 3 — adopt reads its window once, unplaced (F2)
- ops-layout-templates.md · contract/viola-revive/no-window · surface-cli · fit: fits type 3 — without --origin, the read window recorded, none moved (F2)
- ops-layout-templates.md · contract/cli-verbs/up · surface-cli · fit: fits type 3 — each instance back at its recorded workspace (F1, F3)
- ops-test-plan.md · contract/run-start-events/order · test-scope-summary · fit: fits type 3 — a window line under --origin or on a read (F2; T1)
- ops-obs-plan.md · contract/run-start-events/window-line · obs-scope-summary · fit: fits type 3 — the line on a read, none when nothing read (F2; T1)
- ops-obs-plan.md · decision/window-line-untraced · span-trace-coverage · fit: fits type 1 — covers the read's line too (F2)
- ops-obs-plan.md · contract/run-start-spans/start-read-window · span-trace-coverage · fit: fits type 3 — run.window on a start with no window step, the seam's one deadline, no poll (F2; T3)

## Named beside the card, not asked (fit read not_master)
- ops-architecture.md · decision/start-reads-own-window — not_master type 4 (the code holds it)
- ops-a11y-plan.md · decision/hyprctl-read-deadline — not_master type 5 (a call-site inventory)

## The confirm
The overseer's answer to the card's one question, as given in this session's dialog (2026-11-29):
«Confirm all 14 (Recommended)» — notes: «delegate viola-overseer: all 14 lie inside his own answers F1, F2, F3 of this day's dialog (the card's own words read against them); the two not_master rows stay out.»
Authority: delegate viola-overseer, 2026-11-29 — the confirm PROVISIONAL; the ratification stays his own answers F1–F3 (inputs#I3).
