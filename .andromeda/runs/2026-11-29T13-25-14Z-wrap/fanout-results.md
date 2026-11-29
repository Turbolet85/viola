# Fan-out results — 2026-11-29-up-after-a-graceful-shutdown (wrap 2026-11-29T13-25-14Z-wrap)

architecture: add 3 · set 4 · retire 0 · none 0 · ops-architecture.md
security-plan: add 3 · set 1 · retire 0 · none 2 · ops-security-plan.md
design-system: none · ops-design-system.md — no CLI wording, token or human surface changed
layout-templates: none · ops-layout-templates.md — no output wording, refusal, hint, verb or flag changed
test-plan: add 4 · set 3 · retire 0 · none 0 · ops-test-plan.md
obs-plan: add 1 · set 0 · retire 0 · none 0 · ops-obs-plan.md
a11y-plan: none · ops-a11y-plan.md — no interactive element or output line added
main: ops-main-obs-plan.md (one state set)

No fix removed anything: no file took a scripted fix.

ops-architecture.md
decision/up-selection-rule · apply — check 1: routine (Accurate this-chunk addition), the expected amendment; the unnamed half now reads the wrapper's child-exited after the newest start, a log that cannot tell is taken · word: relayed verbatim by viola-overseer, 2026-11-29, his own dialog of 2026-11-29T11:26Z, F1 «Только /exit и выход из сессии (Recommended)» and F2 «Поднимает (Recommended)», confirmed by the overseer, inputs#I3
decision/wrapper-events-log-only · apply — check 1: routine (Accurate this-chunk addition), the expected amendment; the wrapper appends the log-only child-exited
decision/one-gone-reader · apply — check 1: routine (Accurate this-chunk addition); the one gone reader decides on child-exited alone, session-end decides no reading · word: relayed verbatim by viola-overseer, 2026-11-29, his own dialog of 2026-11-29T11:26Z, F1 «Только /exit и выход из сессии (Recommended)» and F2 «Поднимает (Recommended)», confirmed by the overseer, inputs#I3
contract/hook-event/kind · apply — check 1: routine (Accurate this-chunk addition); a hook.event of kind child-exited is not appended, the five hook kinds unchanged
contract/normalised-event-kinds/child-exited · apply — check 1: routine (Accurate this-chunk addition), the expected amendment; EventKind::ALL 18 to 19 · word: operator, 2026-11-29, inputs#I4
contract/event-data/child-exited · apply — check 1: routine (Accurate this-chunk addition), the expected amendment; data {} · word: delegate viola-overseer, 2026-11-29, technical answer T1, inputs#I3 — PROVISIONAL
contract/wrapper-event-appends/child-exited · apply — check 1: routine (Accurate this-chunk addition), the expected amendment; one line only for a clean exit on the child's own handle · word: delegate viola-overseer, 2026-11-29, technical answer T3, inputs#I3 — PROVISIONAL

ops-security-plan.md
contract/channel-frames/hook-event-revalidation · apply — check 1: routine (Accurate this-chunk addition); the wrapper re-validates a hook.event and refuses the kind child-exited
decision/gone-reading-from-wrapper-exit-only · reject — check 2: the fact's home is architecture decision/up-selection-rule (with decision/one-gone-reader): which line decides a gone reading is the selection rule's, stated there
decision/child-exited-line-untraced · reject — check 2: the fact's home is obs-plan decision/child-exited-line-untraced (the untraced line), and its empty data is architecture contract/event-data/child-exited
decision/r4-up-script-ends-own-processes · apply — check 1: routine (Accurate this-chunk addition); the R4 script now ends the recorded stand-in after its wrapper, beside the standing R5 and R7 script rows

ops-test-plan.md
contract/fake-agent-exit/exit-triggers · apply — check 1: routine (Accurate this-chunk addition), the expected amendment; the SIGTERM exit under --session-end-on-term
contract/viola-wait/non-waking-records · apply — check 1: routine (Accurate this-chunk addition), the expected amendment; child-exited is outside WAIT_WAKE
decision/killed-wrapper-endpoint-wait · apply — check 1: routine (Accurate this-chunk addition); the operator pass measured a killed wrapper's pid reading gone while its listener still accepts (After implement, 734f53d36)
contract/fake-agent-cli/session-end-on-term · apply — check 1: routine (Accurate this-chunk addition), the expected amendment; the test-only argv option
decision/r4b-rehearsal-ends-as-a-shutdown · reject — check 7: not_master type 4 — the ending order is the r4-up.sh script's own build, which the script holds; nothing follows an add
decision/events-read-after-stop-keeps-the-home · apply — check 1: routine (Accurate this-chunk addition); measured by the block's first firing (Decisions & corrections)
decision/child-exited-written-by-the-wrapper-alone · reject — check 2: the fact's home is architecture contract/hook-event/kind (and security-plan contract/channel-frames/hook-event-revalidation): a hook.event of kind child-exited is refused

ops-obs-plan.md
decision/child-exited-line-untraced · apply — check 1: routine (Accurate this-chunk addition), the expected amendment; the write opens no span and writes no process-log line

ops-main-obs-plan.md
decision/child-exited-line-untraced · apply — check 1: the add rests on the delegate's technical word T1 (inputs#I3, viola-overseer), so the decision carries its provisional mark · word: delegate viola-overseer, 2026-11-29
