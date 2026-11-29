# Founder forks — 2026-11-29-session-workspace-restored-by-up (phase P3, 2026-11-29T17:12:21Z)

The phase stops here (directive `inputs#I1`): the three forks below are the operator's, for the overseer to bring to
him. Every fact is from this chunk's research (`doc:2026-11-29-session-workspace-restored-by-up/research`, M1–M5).
No live start was made, no real `claude` ran, no window was opened, moved or closed, nothing was dispatched to a
compositor and no compositor state was queried (not even read-only) in this phase.

## The operator's block

**What was measured first.** Every plain `viola run` start writes a fresh snapshot whose window record is empty and
writes no `window` line (`src/cmd/run.rs:304-307`, `:766`, `:782-793`). `viola adopt` and a hand `viola revive` are the
same. `viola up` brings an instance back to a workspace only when its last start recorded one
(`src/cmd/revive.rs:248-255`). `viola-builder`'s 08:52 and 14:25 starts were plain runs, so each later `up` had no
workspace to return it to and opened it where `up` was typed: on 4 at 10:16 and on 11 at 15:50. `child-a` always
had a workspace, because `viola open` reads its parent's live window by pid ancestry (`src/cmd/open.rs:217-258`).
Today's R4b rehearsal over the fakes reads `r4: green phase=after live=3 placed=2/2 order=parents-first gone=0
resumed=3/3`. Its hand-started root comes back `unplaced` but falls outside the `placed` count, so the rehearsal
cannot fail on it. The rehearsal will count every live instance, so today's tree reads red there. That is a test
change and not one of your forks.

**F1 — When you move a session's window after it started, which workspace is its own?**
1. **The workspace where the window was when its wrapper started** (for a session `up` brought back, the workspace
   `up` put it on). Cost: the smallest — one read at start (F2) and nothing more. A window you move later goes back
   to where it started at the next `up`. It fixes today's case, where you never moved `viola-builder`.
2. **The workspace where viola last saw the window, by a read the product already makes, else where it started**
   (the overseer's lean). Cost, measured: two reads exist today, `viola focus` and `viola open`'s lookup of the
   parent's window. Both run in other processes and record nothing. Only the wrapper writes the instance's
   snapshot, and the event log takes only wrapper and hook lines. Recording what `focus` or `open` saw needs a new
   writer of the instance's record, or a new channel method to the wrapper. Either one is a further boundary
   widening, for your word, and makes the chunk larger. It also updates only when you happen to focus the session
   or open a child from it.
3. **The workspace where the wrapper last saw its own window, re-read by the wrapper itself** (for example at each
   turn end). Cost: a recurring `hyprctl` spawn in every wrapper (a new read path, beyond F2's one read at start),
   one more `window` line each time the workspace changes, and more tests. It follows your moves, except a move in
   the last minutes before a reboot.
**Recommendation: 1.** It is the measured gap, the one R4b reads, and the cheapest. If you want moves followed,
option 3 can be its own later entry.

**F2 — May `viola run` read the compositor for its own window at start?** This is a boundary widening
(`rul-r74hshif` and `rul-p2zl2kgl`). It needs your own answer to this question, given after you have seen it. The
wrap then halts on it once, as its answer card (`rul-bznresq5`).
1. **Yes, read-only.** Every start with no window step today (a plain `viola run`, a hand `viola revive`,
   `viola adopt`) makes one read: the same `clients` read the window step already makes. It moves nothing and
   dispatches nothing. Its terminal is found by walking at most 8 ancestor pids in memory, as `viola open` and
   `viola focus` do. The walk is needed because in a terminal the host launcher opened, the wrapper's parent is the
   shell and not the terminal, so the step's parent-pid match finds nothing. The workspace is recorded as an
   `unplaced` window line, which `up` then returns the window to. Cost: off Hyprland nothing is spawned
   (`unsupported` at once). On Hyprland, a start whose window is not among its ancestors (under tmux or ssh) waits
   up to the step's 5 s bound before claude starts, unless that bound is shortened for this read (a technical
   choice). Rows widened, each now standing on your word of 2026-11-27:
   - security `decision/window-step-moves-own-terminal-window` («found by its parent pid»)
   - security `decision/run-window-flags-checked` (the step runs only under the hidden `--origin`)
   - security `decision/hyprctl-read-deadline` (a new caller: every start)
   - a third sanctioned ancestor walk beside `decision/open-ancestor-walk-in-memory` and
     `decision/focus-ancestor-walk-in-memory`
   - architecture `contract/wrapper-event-appends/window`
   - obs-plan `contract/run-start-events/window-line`, `contract/run-start-spans/span-chain` («under --origin,
     run.window …») and `decision/window-line-untraced`
   - test-plan `contract/run-start-events/order`
   - a11y `decision/window-wait-bound`
   Read and not reached: `decision/window-record-kept-to-snapshot-and-event-log` (it holds, with more starts writing
   it) and `decision/hyprland-reply-text-dropped` (it holds: windows stay matched by pid, never by app-id). The seam
   gains no request.
2. **No.** Only `viola open` and `up` record a workspace. A root you start yourself in a terminal stays `unplaced`
   after every reboot. Cost: no code, but the entry's promise narrows to «every session `viola open` started». That
   narrowing is for your word, and `viola-builder` as you start it today keeps coming back where `up` is typed.
**Recommendation: 1.** It is the only option that brings back a root you started yourself.

**F3 — What does `up` do when the recorded workspace cannot be reached?** That is, the compositor read or the move
fails, or the workspace is gone. Whether Hyprland 0.56.2 creates a numbered workspace when a window is moved to one
that does not exist is not measured in this tree.
1. **As today:** the window opens where `up` was typed, its line carries the failure word (`refused`,
   `unreachable`, …) or `unplaced`, and the next start records its new workspace. Cost: none.
2. **Fall back to the parent's workspace for a child, then to where `up` was typed.** Cost: `revive` would read
   the parent's window as `viola open` does (more of F2's walk, run inside `up`'s revive), and a new placement
   reading to name.
**Recommendation: 1** (the overseer's lean too).

## Technical forks, for the overseer's relay (not the operator's)
- T1: whether a start's read writes a `window` line when nothing was read (off Hyprland `unsupported`, or
  `window-unseen`). Every CI start would then write one, which moves `contract/run-start-events/order` and every
  test that pins a start's lines. The alternative is to write the line only when a workspace was read.
- T2: whether a start that read nothing keeps the previous snapshot's window record, so that one start under tmux
  does not erase the workspace the last start recorded.
- T3: the read's wait bound: the step's 5 s, or a shorter one for a read that moves nothing.
- T4: the `origin` word on a plain run's line: `cli`, or `agent` under a parsed `VIOLA_NAME`, as `open` and `up`
  choose it.
- T5: the tests' shape. The fake compositor's `terminal` mode lists the stand-in foot's pid, and the rehearsal's
  hand-started root runs as foot's direct child, so the fakes cannot show the shell-in-between case. A unit test
  over an injected ancestry would prove the walk; the live proof stays R4b at the operator's next reboot.
