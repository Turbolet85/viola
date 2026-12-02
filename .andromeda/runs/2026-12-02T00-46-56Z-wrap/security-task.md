@task_prose part=session
The session proved the claude adapter's default behaviour unchanged across the seam: every claude test, the 29 ledger ids, the byte-equal claude fixtures and a live verify stamp read green, and CI read green 7 of 7.
It changed only the test-only live rig (the viola-e2e crate); no product file, IPC method, endpoint, socket, port, env var, dependency, schema or config moved.
The rig's wrapped arms (R2, R3B, R3, CX, SF, AV) now hand viola run the launch pair --model haiku before the dashes, built by one shared run_pair; the MB arm and every unwrapped arm hand none. Before, the pair was built on the live branch alone and placed after the dashes, the form viola run refuses.
It added a live label R3WB: a base start of the R3 wake arm that seeds the same kept wake stamp into its own scratch home. It ran once live against the real claude CLI 2.1.333 on haiku, by the operator's grant of a third base start; the spare went unused.
The rig's summary gains two closed words, handed-model (haiku or none) and handed-effort (none). A plan premise was measured false: viola verify's typed runs hand their children --model haiku with no effort.
@task_file n=1 path=crates/viola-e2e/src/bin/viola-live-rig.rs
what: edited — the live rig's binary: the live-round rig that drives the real claude CLI arm by arm in its own scratch home and pty, prints closed words, seeds the kept stamp, and lists its live labels in its usage (now R3WB)
@task_file n=2 path=crates/viola-e2e/src/rig/mod.rs
what: edited — the live rig's arms and plan: the wrapped argv each arm hands viola run (the launch pair before the dashes), the kept-stamp seeding labels and their stamp shapes (R3WB seeding the wake stamp), and the summary's closed words (handed-model, handed-effort)
@task_file n=3 path=crates/viola-e2e/tests/rig_rehearsal.rs
what: edited — the live rig's rehearsal against the fake agent: the R3W wake arm's rehearsal reading the wheel kept after a fired wake, now asserting the launch pair the wrapped arm hands and the fake agent's receipt of it
@task_item n=1 part=touches
decision/stamps-written-only-by-verify: its exception lets the rig seed the kept stamp only into its own CC or R3W scratch home; R3WB, a base start of the same R3 arm, now seeds the same kept wake stamp into its own scratch home and is unnamed there, so the exception reads stale.
@task_item n=2 part=touches
decision/live-rig-kept-stamp-owner-only: the kept stamp is seeded to the rig's own home; a new seeding label R3WB joins the labels that seed it (stamp-seeded yes, the real stamps file read byte-equal after).
@task_item n=3 part=touches
decision/live-rig-wake-arm-reads-own-wheel-lines: the R3W arm's rule now also covers R3WB, a base start of the same R3 arm reading viola's own wheel lines (wake fired, wake-origin harness, wheel-after-fire kept).
@task_item n=4 part=touches
decision/launch-flags-refused-after-dashes and decision/launch-pair-argv-crossing: the rig's wrapped arms now hand the launch pair before the dashes, respecting the product's refusal of a pair after them; the product rule is unchanged, its rig-side caller moved.
@task_item n=5 part=touches
decision/live-rig-isolated-child and decision/live-rig-credentials-copy: the wrapped child's argv changed and one more live drive ran; the R3WB summary read credentials removed, scratch absent, user-config changed-by-others with no changed-by-rig, census 0.
@task_item n=6 part=touches
decision/live-round-rig-keys-own-pty: R3WB keyed into its own pty only (keys none), under the rule over the live-round rig.
@task_item n=7 part=touches
Rows holding the live rig to closed words only (decision/live-rig-prompt-capture-closed, decision/live-rig-mb-arm-keeps-no-output): the rig's summary gains handed-model (haiku or none) and handed-effort (none), both closed words; the MB arm hands no pair.
@task_item n=8 part=touches
decision/real-cli-local-only: one live session of the real claude CLI ran locally (R3WB, one of three base starts under the operator's cap, the spare unspent); CI ran no real claude.
@task_item n=9 part=touches
decision/live-rig-sf-arm-network-closed: the SF arm is among the wrapped arms whose argv now carries the launch pair before the dashes; its network rule is not changed.
@task_fact n=1 slug=data-protection
fact: The live rig's summary reports the launch pair it handed as closed words only: handed-model is haiku or none and handed-effort is none; no model output or launch line is kept.
@task_item n=1 part=untouched
The wrapper channel methods, channel frames, channel errors and refusal contracts: no IPC method, frame or code moved.
@task_item n=2 part=untouched
The MCP server, its tool list, stdin cap and isError contracts, and the hook contract and its decision details: unchanged.
@task_item n=3 part=untouched
Strict-modes, socket-directory and peer-euid checks and their refusal contracts: no product check moved.
@task_item n=4 part=untouched
Dependency security: no crate, feature, pin, toolchain, advisory or workflow changed; cargo-deny, zizmor and the MSRV rows stand.
@task_item n=5 part=untouched
viola verify's own rows (direct spawn, signature reads, compiled literals, dialogs never answered, refusal codes): verify was only measured, not changed; that it hands --model haiku with no effort was already its behaviour.
@task_item n=6 part=untouched
The absences (hosting, outbound network, model API calls of viola's own, secrets, public listener, release stage): the live drive went through the unmodified claude CLI and nothing was added.
@task_item n=7 part=untouched
The CI artifact canary scan, the pre-push gate's hermetic environment and tool pins: run green, unchanged.
