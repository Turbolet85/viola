@history_item n=1 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (Surface: console: 2 row(s); Surface: cli: 4 row(s)). Added `+ decision/console-frame-floor`, the 80x24 floor and its one-line rule below it, and `+ decision/console-own-surface`, both PROVISIONAL on the delegate viola-overseer. It also added `+ contract/cli-verbs/console` and changed `~ decision/board-vs-strip` so that `console` names no strip. F2 extends the floor row: below the floor only `q`, Ctrl-C and a resize act, and an open prompt is kept. That row is where this chunk's word lands at wrap.

@history_item n=2 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Surface: console: 2 row(s) + 1 row(s); Surface: cli: 1 row(s)). Changed `~ decision/console-frame-floor` so the last row holds the whole key line (was `q quit`), then marked it `provisional` on the delegate overseer's word for the epoch batch. Added the editing-line exception to `~ decision/console-own-surface`: send, switch and open echo the typed text. Extended `~ decision/board-vs-strip` so the console runs strip verbs on its selected row. F2 rests on all three. The kept prompts are these actions' confirm, answer and editing modes. The floor row is still provisional, and this chunk's own-word change must take that mark into account. `v` is the strip verb that runs `viola up <name> --json`.

@history_item n=3 marker=2026-11-28-the-fleet-on-the-founder-s-host
**2026-11-28-the-fleet-on-the-founder-s-host** (Surface: console: 1 row(s)). Added `+ decision/console-key-line-fits-floor`: the key line was cut to 79 columns so every binding shows at the 80x24 floor. The why says the frame-floor row is "already near its bound". F2's wording for the floor row has to fit that bound, or go in a sibling row as this entry's did.

@history_item n=4 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (Surface: console: 2 + 1 row(s); Surface: cli: 1 + 1 row(s)). Added `+ decision/console-fleet-body-lines`, `+ decision/console-redraw-on-change` and `+ decision/console-agents-read-off-loop`. Changed `~ decision/no-prompt-or-pager`: the console, its own surface, is governed by no verb-output rule. All of these are PROVISIONAL on the delegate. This is where the console's redraw and loop rules come from. F2's key drop below the floor and the resize redraw sit inside that loop.

@history_item n=5 marker=2026-11-28-fleet-a11y-verification
**2026-11-28-fleet-a11y-verification** (Surface: console: 3 + 1 + 1 row(s); Surface: cli: 1 row(s)). This is the prior chunk, whose forks F2, F7 and F8 this chunk answers. Its console changes:
- `~ decision/console-redraw-on-change`: the board re-read moved off the key loop, and the row is marked `provisional`.
- `+ decision/console-board-read-off-loop`: a key lands while a board read is held.
- `~ decision/console-own-surface`: guard `console_run_frame_holds_no_sgr`.
- `~ decision/console-fleet-body-lines`: the gone rows are drawn by name before the unwrapped separator.

Its CLI change: `~ contract/cli-verbs/console` ends the console by the signal on a hangup, with no exit line (PROVISIONAL, F3).

The gone rows are where `v` reaches an instance ended this boot, which F8 now revives. The `run` loop F2 edits is the one these rows describe.

@history_item n=6 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Surface: cli: 3 row(s) (2 of 2)). Added `+ contract/cli-verbs/up`: `viola up [<NAME>...] [--dry-run] [--json]`, CLI-only. Changed `~ decision/board-vs-strip`: `viola up` re-opens the whole fleet or the instances it names. Changed `~ contract/cli-exit-codes/21` to add up's board refusal. These are the rows F8's named arm extends: a named `up` takes any gone instance, while the unnamed rule after a reboot is unchanged. They were PROVISIONAL on the delegate overseer.

@history_item n=7 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Surface: cli: 3 row(s) (1 of 2)). Changed `~ contract/viola-revive/no-window` with the hidden `--origin <cli|agent>` that up hands revive, which replays the recorded workspace. Changed `~ contract/viola-revive/usage` so that `--origin` conflicts with `--list`. It also added `up` to the `setup:` row. This is the revive path a named `up` drives for each instance it takes, `v`'s included.

@history_item n=8 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** (ratified: 2026-11-24-viola-up, both entries, amd-knq2hlrh and amd-lnsh5nlv). Lifted the PROVISIONAL delegate marks from `contract/cli-verbs/up`, `decision/board-vs-strip` and the revive rows on the operator's own word. F8 changes rows that now stand ratified, so the change needs his word, which F8 carries.

@history_item n=9 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive**. Created revive's output structure:
- The start prints nothing while the child holds the terminal.
- `--list` rows.
- Five exit-1 refusal pairs, among them run's collision pair, which became `contract/viola-revive-refusals/already-live`, and the two no-session pairs, which became `contract/viola-revive-refusals/no-logged-session`.

These are the refusals a named `up` reaches through revive on a gone instance. F8 widens which gone instances are taken. It does not change what revive refuses.

@history_item n=10 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board**. Added revive's fifth pair, `<name>'s session is open in another claude` (now `contract/viola-revive-refusals/session-open-elsewhere`). Fixed the start's preflight order: the holder, the logged session, session-live (skipped under `--fork`; a failed read passes), then the recorded directory (now `contract/viola-revive/preflight-order` and `contract/viola-revive/session-live-check`). A gone instance ended this boot that F8 now takes still meets this order. It is the founder's own wording.

@history_item n=11 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract**. Gave `viola revive` its `--json` form: one exit-1 document whose code is one of `strict-modes-failed`, `already-live`, `no-session`, `session-live` or `cwd-missing`. Made `--json` the machine view of every data verb, revive included (`decision/json-on-every-data-verb`). Up's per-instance outcome and `v`'s `viola up <name> --json` read revive through these codes.

@history_item n=12 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (a stale holder's code under `viola revive --json`). Split `already-live` (a live holder or a fresh replayed beat) from `stale-heartbeat` (a stale holder); these are now `contract/viola-revive-json/already-live` and `contract/viola-revive-json/stale-heartbeat`. F8 takes a gone instance "whatever its heartbeat", but revive's stale-heartbeat refusal of a stale holder still stands. Naming an instance must not be read as overriding it.

@history_item n=13 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** (Surface: cli: 3 row(s)). Changed `~ contract/cli-verbs/revive`: it resumes the newest logged session in the recorded directory, which also keys the trust record its start writes. The scope relies on this: revive resumes the newest logged id whatever the log's end (`pick_session`), so a named `up` of an instance ended this boot resumes cleanly.

@history_item n=14 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** (Surface: cli: 3 row(s)). Changed `~ contract/cli-exit-codes/21` so focus's strict-modes refusal prints the fixed state pair. viola-up widened the same row later. This is the picked exit-21 row's history: F8's named arm does not move up's board refusal or its exit code.

@history_item n=15 marker=2026-11-08T20-32-52-wrap
**2026-11-08T20-32-52-wrap** (version census 0.2.0). Kept the CLI ban on interactive prompts, scoped to verbs only. Gave the keyboard-driven terminal fleet console (matrix#v2-14) its own surface section. This is why the console's prompts, which F2 keeps across the stretch below the floor, are allowed at all: they are console-surface state, not a verb's interactive prompt.
