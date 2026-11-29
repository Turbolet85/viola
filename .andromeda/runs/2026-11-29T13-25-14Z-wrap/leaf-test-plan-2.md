@leaf_group group=test-plan-2
@leaf_read leaf=.claude/rules/verification-harness.md lines=81
last: - 2026-11-24: A live-reading script prints verdict words from
@leaf_edit n=1 leaf=.claude/rules/verification-harness.md line=41 class=omission
leaf-text: Exits on `\x03` or at stdin EOF, and exits 1 on Enter on the trust form's No, first waiting for a hook still running and starting no other;
source: ctr-iujs54sa «The fake agent exits on \x03 or at stdin EOF, exits 1 on Enter on the trust form's No, and under --session-end-on-term exits 0 on SIGTERM after firing its recorded SessionEnd; before it exits it wai»
replace-with: Exits on `\x03` or at stdin EOF, exits 1 on Enter on the trust form's No, and under `--session-end-on-term` exits 0 on SIGTERM after firing its recorded SessionEnd, first waiting for a hook still running and starting no other;
@leaf_edit n=2 leaf=.claude/rules/verification-harness.md line=41 class=omission
leaf-text: the argv-only `--stop-reading` (never reads stdin, parked forever with its terminal left raw, so a paste into it blocks),
source: ctr-6dsh7jwa «The argv-only --session-end-on-term makes the fake agent ignore SIGHUP and block SIGTERM from its first step; on SIGTERM it fires the recorded SessionEnd, waits for its hook, closes its hooks, drops»
replace-with: the argv-only `--stop-reading` (never reads stdin, parked forever with its terminal left raw, so a paste into it blocks), the argv-only `--session-end-on-term` (ignores SIGHUP and blocks SIGTERM from its first step; on SIGTERM it fires the recorded SessionEnd, waits for its hook, closes its hooks, drops its registry row and exits 0; an ended input waits up to `TERM_WAIT` for it),
@leaf_edit n=3 leaf=.claude/rules/verification-harness.md line=42 class=omission
leaf-text: `Wrapper::stop` waits for the endpoint to be unconnectable, not only the exit;
source: dec-fahij6p3 «After a stop or a kill the endpoint is gone when a connect is refused or the path is absent, never by waiting for the file to vanish; an exit code is not the endpoint gone, nor is a killed wrapper's p»
replace-with: `Wrapper::stop` waits for the endpoint to be unconnectable, not only the exit, and a test acting on a killed wrapper's endpoint being gone first waits until the endpoint's holder is gone, never on the wrapper's pid reading gone;
@leaf_edit n=4 leaf=.claude/rules/verification-harness.md line=42 class=omission
leaf-text: `StampedHome::unstamped` for the unverified path;
source: dec-mjdu2dzr «A case that reads an instance's events log after stopping its wrapper stops it by the stop that keeps the test home.»
replace-with: `StampedHome::unstamped` for the unverified path; a case that reads an instance's events log after stopping its wrapper stops it by the stop that keeps the test home (a plain stop drops the stamped home, the log with it);
