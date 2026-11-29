@history_item n=1 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (amd-hskjgrmk, 1. A11y Scope Summary) — `+ contract/viola-up-output/instance-line`: `viola up` prints one plain-ASCII line per instance, `<name>  <word>` or `<name>  live  <placement>`, no SGR, one write; ratified at 2026-11-27T19-07-11Z-wrap (amd-vzgtqw4f). This chunk changes what `up` reads (the recorded workspace) and which placement word a hand-started root comes back with, so every new or changed placement word must stay inside this line's form and its literal pin.

@history_item n=2 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (amd-2slcezqa, 8. Cognitive Accessibility) — `+ decision/open-live-wait-bound`, `+ decision/window-wait-bound`, `+ decision/hyprctl-read-deadline`: open's 30 s live wait, the window step's 5 s wait and the seam's 5 s per-read deadline each took a row of their own, by the operator's F1 option 1 (three rows; a later bound gets a row only where it is new on a new bearer). If `viola run` starts reading the compositor for its own window, the work has to decide whether that is the existing window step and hyprctl read (bearer already named: viola's own start) or a new bound on a new bearer that needs its own row.

@history_item n=3 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (amd-562ap5xd, amd-y6gxuewh, amd-2pexwipi, amd-qlqty6ip) — `~ decision/time-bounds-never-on-human` and `~ decision/time-bounds-fall-on-the-driver`: both leads became «Eight time bounds» because the lists are full at their bound and no longer name every bound. Ratified as the operator's at 2026-11-24-viola-adopt (amd-k2c3cma2, amd-p2adyjzy, amd-y3t2lind, amd-vgckgjq7, amd-og4oiikm, amd-el2hj6zz). The trap: a new window read or wait must never be added to these two lists. It goes in a row of its own, or is covered by window-wait-bound and hyprctl-read-deadline.

@history_item n=4 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (amd-aw7jxlya, 8. Cognitive Accessibility) — `~ contract/cli-exit-codes/21`: `viola up` exits 21 with no line on the board's strict-modes refusal. This is a precedent for any refusal `up` gains when the recorded workspace is missing or the read fails (fork «What `up` does when the recorded workspace no longer exists»).

@history_item n=5 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** (amd-x2vhdms7, ratified by amd-chrwe53y) — `~ decision/strict-modes-refusal-before-any-write` and `~ contract/cli-exit-codes/21`: `viola focus` refuses with exit 21 before any compositor (hyprctl) read. The ratification records that focus's 5 s compositor read is no new bound, because `decision/hyprctl-read-deadline` already names it. That is the exact test to apply if `run` gains a compositor read for its own window.

@history_item n=6 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** (amd-5s4as3gs, 1. A11y Scope Summary) — `~ decision/run-diagnostics-off-terminal`: the start's trust step reports its word in one `trust-record` line in `diagnostics/`, never as a refusal, exit code or hint. This is the precedent for a new step on `run`'s start (a window read at start): its outcome stays off the terminal and moves no exit code.

@history_item n=7 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** (amd-sobg3z7r, amd-avf5o2uj, 8. Cognitive Accessibility) — the two time-bound rows gained «viola's own start» as a bearer for the start's Claude config lock wait. This shows how a wait on a start is classified: it falls on viola's own start, never on a key. A window read added to `run`'s start falls the same way.

@history_item n=8 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** (amd-o2edema5, amd-okhtl4vb; ratified by 2026-11-22T17-29-41Z-wrap amd-j27p7xpb, amd-hxjgyhjn) — `~ contract/tui-passthrough/human-keystrokes`, `~ contract/tui-passthrough/viola-terminal-bytes`, `~ decision/human-keystrokes-never-blocked` (except): zero viola bytes and never-blocked keys hold from the child's start. The one window before it is the keyed start's automatic verify. A window read added to `run`'s start before the spawn must write no byte to the terminal. If it delays the child, it sits in that same pre-child window, and the window's exception names only verify.

@history_item n=9 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (amd-refwghjv, amd-mnayni5d, amd-dnp5wv3m) — `~ contract/tui-passthrough/own-bytes`, `~ decision/zero-viola-bytes-on-the-terminal` (except), `~ decision/wheel-ignores-terminal-events` (except), `~ decision/portable-pty-outer-pty-driver` (except): each names the keyed start's automatic-verify lines as the only viola bytes before the child. Any new start-time output from the window step would need a new named exception on all of these rows, so the window step must stay silent on the terminal.

@history_item n=10 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (amd-qz4yruua, amd-vs6xk4ua) — the two time-bound lists gained «paste write». The verify stop grace was put in its own row because the lists are at their bound. Together with 2026-11-22-epoch-4-cleanup, this is the precedent that a new bound lands as its own row.

@history_item n=11 marker=2026-11-22-epoch-4-cleanup
**2026-11-22-epoch-4-cleanup** (amd-uyv2jriq, 8. Cognitive Accessibility) — `+ decision/start-verify-stop-grace-off-the-human`: by the operator's ruling for full lists, a new time bound on the start lands as a row of its own beside the two lists. This is the rule that would apply to any new window-read bound on `run`'s start.

@history_item n=12 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** (amd-y32tu2ob; standing by 2026-11-27T19-07-11Z-wrap amd-yevijrhn) — `+ decision/respawn-reap-bound`: a new bounded wait took its own row beside the other bounded waits. This is the latest precedent for the shape a new bound takes.

@history_item n=13 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** (amd-l6dqgcim, amd-ffaj6zcz) — `~ contract/tui-passthrough/human-keystrokes` and `~ decision/human-keystrokes-never-blocked`: the current form of both rows. Keys are queued with the paste and wait behind at most its in-flight chunk and closing marker. Nothing on the window path may add a delay to a key once the child holds the terminal.

@history_item n=14 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (amd-5iloyke2, 1. A11y Scope Summary) — `~ contract/start-refusal/home-strict-modes`, `~ contract/start-refusal/socket-dir`, `~ contract/log-identity/process`: adopt's start joined run's shared start in the start refusals and logs as `process:"run"`. Adopt is one of the start paths that must now record a workspace. Any window line it writes is written under `process:"run"`, through the same shared start.

@history_item n=15 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (amd-t56hv7r7, amd-tfsofqpx) — `~ decision/strict-modes-refusal-before-any-write`, `~ contract/json-fault/internal-error`, `~ decision/socket-dir-refusal-before-any-frame`, `~ contract/tui-passthrough/entry`: adopt's start is silent at the internal-error catch site and refuses before any write, like run and revive. The passthrough is also entered by a passed adopt. A window step added to the shared start inherits these silences and refusal orders.

@history_item n=16 marker=2026-11-24-adopt-s-resume-folder
**2026-11-24-adopt-s-resume-folder** (amd-gnbjzc2t; ratified by 2026-11-27T19-07-11Z-wrap amd-j3j6jpwu) — `~ decision/wheel-ignores-terminal-events` (except): the second named exception to zero originated bytes is a not-resumed adopt's refusal after the child ends. This shows that every terminal byte viola originates outside the child's span is a named exception. A window step that wrote at start or exit would need one.

@history_item n=17 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (amd-gb4zpgld, amd-dqq4etdo, amd-6lueixiq) — `~ decision/static-linear-output` (except: the console's own redraw), `~ contract/log-identity/process` (`process:"console"` with no instance), `~ decision/strict-modes-refusal-before-any-write` (console added). The console's `o` and `v` are start paths in scope: a window record written from the console's actions must keep these log identity tags and the console's named exception.

@history_item n=18 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (amd-pchaa2vn, amd-6tq6husi) — `~ decision/static-linear-output` (except: the console also redraws when the fleet changes), `~ decision/strict-modes-refusal-before-any-write` (except: the console's mid-run refusal restores the terminal first). Both bound how the console's `o` / `v` may surface a placement change.

@history_item n=19 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (amd-erzophjz, amd-yu3xdkvy) — `~ decision/static-linear-output` (except: the console also redraws on a moved selection or an opened prompt), `+ decision/console-no-key-trap`. These are the console actions (`o`, `v`) whose start path this chunk makes record a workspace. Its exceptions stand unchanged unless the console prints the placement.

@history_item n=20 marker=2026-11-28-fleet-a11y-verification
**2026-11-28-fleet-a11y-verification** (amd-nqhbz52k) — `~ decision/tui-terminal-belongs-to-child` gains the guard `tui_revive_start_adds_no_viola_bytes`, and `~ decision/console-no-key-trap` becomes standing. That guard is the witness a changed revive or run start must keep green.

@history_item n=21 marker=2026-11-29-console-floor-keys-and-a-named-up
**2026-11-29-console-floor-keys-and-a-named-up** (amd-njo7a5a3) — `~ decision/console-no-key-trap` now applies at or above the 80x24 frame floor, and `~ decision/console-editing-line-exception` likewise. This is the latest change to the console row in the picked set, from the chunk that also gave `up` a name. It bears on the console's `o` / `v` and on how a named `up` behaves.

@history_item n=22 marker=2026-11-25-placing-without-moving-the-view
**2026-11-25-placing-without-moving-the-view** (amd-rv4x7y4q) — `~ contract/cli-fixed-message/form` gains verify's untrusted-folder refusal. This is the placement chunk this one extends. Its only a11y change was a fixed-message refusal, so window placement itself has so far added no a11y row besides the bound rows.

@history_item n=23 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (amd-hcbqnaev) — the Linux-only platform line is the source of `decision/linux-only`: the 0.2.0 window features target Hyprland. The workspace record and its restore are Hyprland-only, with no other compositor arm.

@history_item n=24 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (amd-t4neqrve, amd-ob6ilhui) — the tui boundary runs on openpty alone. The zero-viola-bytes case compares the outer-PTY stream byte for byte with an unwrapped fake-agent run, and each boundary clause is its own nextest case in the `coverage` suite on `ubuntu-latest`. A changed `run` start must keep these cases green.

@history_item n=25 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (amd-wojncy7h, amd-xfp5zvcf, amd-7iu65p4v, amd-dhjwvlu4) — the outer-PTY driver moves to portable-pty `=0.9.0`, which a11y never re-pins (`decision/tui-boundary-driver-pin`). CLI checks use `std::process::Command` with literal pins (`decision/cli-a11y-by-literal-tests`). Every fixed CLI string is pinned by literal (`decision/fixed-cli-strings-pinned`). Any new or changed `up` line or placement word needs its literal pin.

@history_item n=26 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (amd-muk7fxfb) — a `pump_child` error under `viola revive --json` prints no document, because the child has held the terminal (`contract/viola-revive-json/pump-child-error`, `contract/tui-passthrough/pump-child-error`). Any window-record write after the child ends must stay off the terminal.

@history_item n=27 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (amd-r5zwekpk) — the `cli` catch site's `internal-error` document under `--json`, with `run` and revive's start staying silent there (`contract/json-fault/internal-error`). A failed compositor read on a start must not become a terminal fault line.

@history_item n=28 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (amd-ty5ro7y6, amd-ahrrqlje) — the census of error writers, `thiserror_messages_interpolate_nothing` (`decision/thiserror-messages-interpolate-nothing`), and the code-word screen (`contract/code-word/format`, 1 to 64 bytes of `[a-z0-9-]`, a lower-case letter first). Any new error type in the window or up path must interpolate nothing and be named in the census. Any new placement or refusal word must be a code word.

@history_item n=29 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (amd-hv7cbqdf) — a refused socket directory on `run` and revive's start exits 1 before any snapshot, bind or child (`decision/socket-dir-refusal-before-any-frame`). The refusal order on the shared start that a window step joins: no window record is written before these refusals.

@history_item n=30 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (amd-nx5xxktu, amd-rkig7nsy) — `viola run`, a revive start and `verify` over a home failing strict modes refuse before any log opens, with no line and no child (`contract/start-refusal/home-strict-modes`, `decision/strict-modes-refusal-before-any-write`). A window line in the events log comes after this check, never before.

@history_item n=31 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** (amd-mj3eoy5f) — a passed `viola revive` enters the TUI passthrough boundary and writes no line of its own while the child holds the terminal. The zero-SGR list names it (`decision/no-sgr-in-plain-modes`, `decision/no-sgr-without-tty`). revive is one of the start paths that must record a workspace.

@history_item n=32 marker=2026-10-04-the-wheel
**2026-10-04-the-wheel** (amd-qsik7n3f) — the origin of `decision/wheel-ignores-terminal-events`: focus, mouse and resize never move the wheel. Moving or placing a window, and a compositor read of it, must not move the wheel either, as the window-wait and hyprctl rows also say.

@history_item n=33 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** (amd-mgxi75yc) — the colour decision reads `NO_COLOR`, `TERM`, `COLORTERM` and the TTY state, with no SGR under `--json` or a passthrough role (`decision/no-sgr-off-terminal`, `decision/no-sgr-in-plain-modes`). The `up` instance line stays plain ASCII with no SGR in every mode.

@history_item n=34 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** (amd-yuipwrxy) — names read from outside are printed through `escape_row` (C0/C1, `\n`, `\t` → `\xHH`) (`decision/control-bytes-escaped`, `contract/cli-output/control-characters`). A workspace name or placement taken from the compositor and printed by `up` falls under the same escape rule.

@history_item n=35 marker=2026-10-07-send-waits-out-the-paste-hint
**2026-10-07-send-waits-out-the-paste-hint** (amd-kfy5w7r3) — outer-PTY cases are sequenced on log records (a `channel-request` line, a `wheel` record), never on a timer (`decision/boundary-tests-sequenced-on-records`). Tests of the start's window step and of up's restore should be sequenced on the `window` line, not on a sleep.

@history_item n=36 marker=2026-10-08-first-live-test-and-self-drive
**2026-10-08-first-live-test-and-self-drive** (amd-it5ecplj), with **2026-10-19-overseer-switch-to-viola** (amd-2fp7yqxh) — live readings of the takeover clause are recorded as supplemental and never gating (`decision/live-readings-never-gate`). The R4b reboot reading is a live reading of the same kind: the rehearsal over the fakes gates, the founder's next live reboot does not.

@history_item n=37 marker=2026-11-08T20-32-52-wrap
**2026-11-08T20-32-52-wrap** — the 0.2.0 version census: viola has no web or graphical frontend. The terminal fleet console's a11y scope goes to the route entry «Fleet a11y verification», which is the source of the §5, §6 and §7 N/A lines and the absence rows. The window and workspace features add no graphical a11y surface.

@history_item n=38 marker=2026-11-12T03-23-49-rows
**2026-11-12T03-23-49-rows** — the master became rows (decision · contract · absence), each verified against the code. Every change this chunk makes to the a11y plan lands as a row operation (`+` / `~` / `−`) on the handles picked here.

@history_item n=39 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** (amd-7g3eel46, amd-jz6fccbp) — `viola open`'s exit-2 refusal is one fixed stderr line with no document. `open` is one of the start paths whose window record this chunk relies on. Its output forms stand as precedent for what a refusal on the window path looks like.
