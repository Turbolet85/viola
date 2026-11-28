@task_prose part=session
The session shortened the fleet console's key line so every binding fits the 80x24 floor (98 to 79 columns), pinned by a new unit test and a renamed 80-column run case.
It added an after phase to the standing R4 live rig for R4b (the real fleet re-open after a reboot): a live arm that reads the real fleet read-only only with an explicit grant, and a rehearsal that plants, ends and restores a fleet under a test-owned home and the test-scoped PATH.
The live arm refuses r4b-not-granted as its first act, then locked on a locked desktop before any home read; new refusal words no-jq and no-home; its verdict line carries words and counts only (live, placed, parent order, gone).
It measured that R4b's gone counts stale board items only, since the board omits gone instances, so an instance left unrestored reads green; and that a remove-one fail side on a heartbeat-liveness board measures nothing, because a wrapper left running stays live.
The gated live readings (v2-12 window re-open, v2-28) stay GATED: the live arm was never fired, no gated entry voided; no CI step, dependency, schema or master changed.
@task_file n=1 path=src/human/console.rs
what: the fleet console's key line (the bindings shown on the console frame) and its unit tests
@task_file n=2 path=src/console/mod.rs
what: the fleet console's run loop and frame draw, with its run case on q that draws the whole key line at 80 columns and quits restored
@task_file n=3 path=scripts/r4-up.sh
what: the standing committed live rig R4 (R4a windows phase, R4b after phase), its rehearsal, its grant and lock refusals and its verdict line
@task_item n=1 part=touches
decision/window-reopen-proven-live goes stale: its R4b phases refuse first until granted no longer holds for the after phase, whose live arm reads the real fleet read-only once on the grant and whose rehearsal plants, ends and restores a fleet; the re-open itself stays proven only by the gated live reading
@task_item n=2 part=touches
decision/standing-live-rig: the one standing committed live rig gained a phase (after) with its own usage, refusals and verdict line
@task_item n=3 part=touches
decision/refusal-rehearsal-reads-own-effects and decision/kr-seams-rehearse-only: the R4b rehearsal reads its own planted fleet and prints that it is not a live reading; the grant control was fired by hand in a scratch copy over a stand-in compositor answer, not through the control tool
@task_item n=4 part=touches
decision/live-failing-reading-not-verification: the R4b rehearsal's green is recorded as rehearsed, not a live reading, and no gated criterion was cleared by it
@task_item n=5 part=touches
decision/bounded-remove-the-guard-witness: the grant and lock guards of the live arm were each witnessed by removal; the lock control's tool word is indeterminate for a script entry (no result line) while its removed firing read red
@task_item n=6 part=touches
decision/r2-refuses-before-anything-starts as a sibling rule: R4b's live arm likewise refuses an ungranted run first and a locked desktop before any home read
@task_item n=7 part=touches
decision/tests-never-read-host-sessions and decision/live-rig-clean-start: the R4b live arm reads the host's real fleet (the board and the window lines) read-only, only on the explicit grant; its rehearsal runs under a test-owned home and the test-scoped PATH and reads no env var beyond PATH and HOME
@task_item n=8 part=touches
decision/harness-scoped-path and decision/fake-agent-on-test-path: the rehearsal's stand-ins come first on a test-scoped PATH
@task_item n=9 part=touches
decision/jq-runner-provided and decision/log-assertions-via-jq-or-jaq: the rig's after phase reads the board through jq and refuses no-jq where it is absent
@task_item n=10 part=touches
contract/instance-liveness/gone and contract/list-json/liveness-stale: R4b's gone count rests on the board's liveness, which omits gone instances, so gone counts stale items only; the contract itself is unchanged, its misreading is the rig's
@task_item n=11 part=touches
decision/console-actions-proven-live: the console's key line changed over the fakes; the real console actions stay proven only by the gated live reading v2-15
@task_item n=12 part=touches
rows speaking of the console's key line or a console-key line (in the e2e and test-scope areas): none states its words or width, so the 98 to 79 column change is expected no-change, but a picker should confirm
@task_item n=13 part=touches
decision/console-restore-read-on-own-terminal: the console run case that draws the frame then quits restored was renamed to say it draws the whole key line at 80 columns
@task_item n=14 part=touches
decision/test-function-naming: one unit test renamed and one added under the console's key line
@task_item n=15 part=touches
decision/human-never-blocked: security-plan's expected amendment naming the console as the exception to refusals never blocking the human was not carried this session; no code changed it, so a picker checks only that no test-plan row now claims the exception
@task_item n=16 part=touches
decision/adopt-proven-live, decision/window-placement-proven-live and decision/window-raise-proven-live as siblings of the gated live-reading rule: none fired, none cleared
@task_item n=17 part=touches
decision/no-human-in-loop-verification and decision/no-manual-smoke-step: the R4 after phase is an operator rig read at his host on his word, not an agent-run verb or a CI step
@task_fact n=1 slug=6-e2e-test-strategy
fact: R4b's after phase has a live arm that refuses r4b-not-granted as its first act without the explicit grant, then refuses locked on a locked desktop before any home read, and reads only the board and the window lines read-only; its rehearsal plants, ends and restores a fleet under a test-owned home and the test-scoped PATH and prints that it is not a live reading
@task_fact n=2 slug=6-e2e-test-strategy
fact: R4b's verdict line names live count, placed over expected windows, parent order (parents-first, child-first or unread) and gone in words and counts only, never a name, pid, workspace number, path or session id; its refusal words are r4b-not-granted, root-present, no-hyprctl, locked, no-jq and no-home
@task_fact n=3 slug=test-strategy
fact: A fail-side control on a heartbeat-liveness board must remove a restored instance, not end one wrapper fewer, since a wrapper left running stays live; and a board that omits gone instances cannot show an unrestored one by counting not-live items, so R4b's gone counts stale items only and cannot see an instance never restored
@task_item n=1 part=untouched
CI integration rows: workflows, artifacts, action pinning, the CI matrix and its jobs are unchanged; no CI step was added
@task_item n=2 part=untouched
quality gates: coverage floors, mutation thresholds, perf budgets and their gate verdicts hold no count this session moved
@task_item n=3 part=untouched
supply chain and dependency rows: no crate, feature or dependency was added
@task_item n=4 part=untouched
MCP, wrapper channel, hook, dialog and send contracts and their refusal or exit codes: no surface of the product's IPC or CLI verbs changed
@task_item n=5 part=untouched
run and revive start refusals, revive preflight and their exit codes: the restore path was found already built and was not edited
@task_item n=6 part=untouched
fake-agent command line, receipt and fixture rows, fixture hygiene and recording: no fixture or fake-agent option changed
@task_item n=7 part=untouched
log format, log event corr and diagnostics schema rows: no log line or field changed
@task_item n=8 part=untouched
the agent-run harness contract (boot, run, status, cleanup, pre-push, gate, secret scan): no harness verb or document changed
