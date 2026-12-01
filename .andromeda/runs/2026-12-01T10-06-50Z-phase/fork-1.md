# Fork — «Hook delivery waits for the append», revision 2 (for the driving overseer)

Basis: `.andromeda/cache/chunks/2026-12-01-hook-delivery-waits-for-the-append/evidence/measure-red-entry-6.md` ·
word inputs#I7, inputs#I8 · no plan revised, nothing committed, the tree as the stopped run left it.

## What the reading says
- **The red is unmeasured.** Five runs of entry 6, homes kept, read no fail-open (184/184 each). The worst reply in
  40 hooks was 131 ms, against the 750 ms deadline. The red needed a reply about 6× slower than any reading, so it
  sits in a tail these runs did not reach. It remains this chunk's own red until a reading says otherwise.
- **The flight guard is not the cause of that red.** The case makes no driver send. The slow replies (106 ms, 130 ms)
  are spent inside the wrapper's own `dispatch`: the snapshot write, the event log's file lock and the append, under
  the host's load.
- **(a) Does a hook wait on the flight guard?** Yes, but only while a paste is being written (up to its 5 s bound).
  The guard is released before the Enter, and the confirm window releases it too. A hook that lands mid-paste can now
  fail open `deadline`. Under the old notification it simply queued.
- **(b) Is the confirm window blocked behind the hook's own append?** No. A driven send's UserPromptSubmit measured
  2 ms (reply 0 ms), with `send-confirmed` in the same millisecond.
- **(c) The session-start row's 2.11 → 12.3 ms** is the snapshot write (lock, temp write, `sync_all`, rename). The
  hook now waits for it. It reads 12 ms unloaded and 15–109 ms under the entry's load.
- **Seen in the reading, not in the plan's words:** the async tier (Notification, PostToolUse, PostToolUseFailure)
  also waits for its reply now, so it can also fail open `deadline` (131 ms was one of these). The plan says «the
  spine path».

## The arms, priced

**A — Nothing to the product; instrument the next red (Recommended).**
- Entries 6 and 16 gain `AGENT_RUN_KEEP_FAILED=1`, so a recurrence keeps its home and names its hook and word.
- The red is pinned open on a named owner, with the five-run reading as its basis. It is never re-run for green.
- Price: one plan edit (two entries' env), then implement re-enters at step 7's block: about 3 min of gates, the
  controls standing.
- Risk: the red recurs at pre-push or CI with its cause still unknown. That run would at least measure it.
- Not his: what the operator was told stands as written.

**B — A narrower wait: only the spine tier waits; the async tier keeps the notification.**
- The CLI does not await the async tier, and the plan's residual already leaves its order open.
- B removes three of the eight hooks from `deadline` exposure, one of them the 131 ms reading.
- Price:
  - `Client::notify` comes back (step 5 partly undone, `crates/viola-channel/src/client.rs` restored for that part);
  - a tier branch in `deliver`;
  - one new witness and one new control;
  - the plan's `.notify(` probe moves from 0 to 1;
  - the wire rows say that `hook.event` is a request for the spine tier and a notification for the async tier.
- About one revision and an implement pass. It does not touch the spine red's tail (session-start's 109 ms).
- Technical. B keeps the operator's words, which name the spine hooks.

**C — The wrapper answers before it takes the guard or makes the append.**
- The reading shows the guard is not the red's cause. An answer before the append gives up the order this chunk
  exists for (it reverses OF-4 arm A).
- **HIS** — the operator's own arm.

**D — A longer or a tier-specific deadline** (the reply bounded past 750 ms, or the async tier given no bound).
- The 750 ms is `decision/hook-connect-deadline`, on his word. A longer bound changes «each spine hook slower inside
  its 750 ms deadline».
- Price: small in code, but it needs a master row re-worded.
- **HIS**.

**E — The test's reading.** The case would read only the spine tier's details, or tolerate `deadline`.
- That weakens a standing assertion («a hook failed open») over an unmeasured cause. The plan's constraints already
  refuse moving an expectation to get past a red.
- Not recommended.
- Technical, but it changes what the case proves.

**Recommendation: A, and B as its follow-up if the instrumented run names an async hook.** C and D are the operator's
to take.

STOP: no plan revision until the word comes back.
