@pick n=1 row=decision/child-argv-read-from-proc v=no standing=S3
@pick n=2 row=decision/cleanup-removes-home-record-and-supervisor v=no
@pick n=3 row=decision/test-homes-made-private v=no standing=S5
@pick n=4 row=contract/fake-agent-input/compact v=yes
@pick n=5 row=contract/fake-agent-receipt/kind v=no
@pick n=6 row=decision/tempfile-test-dirs v=no standing=S5
@pick n=7 row=decision/proptest-strategies v=no
@pick n=8 row=decision/screen-fixture-scrub-as-detector v=yes
@pick n=9 row=contract/fake-agent-cli/trust-config v=no
@pick n=10 row=decision/fake-agent-children-own-process-group v=no
@pick n=11 row=decision/private-fake-for-no-transcript v=no standing=S4
@pick n=12 row=contract/fake-agent-cli/start-screen v=yes
@pick n=13 row=decision/fake-agent-on-test-path v=yes
@pick n=14 row=contract/viola-wait/turn-ended v=yes
@pick n=15 row=decision/mcp-exchange-recorded-by-tap v=no
@pick n=16 row=decision/rstest-fixtures v=no standing=S2
@pick n=17 row=decision/env-per-child v=no standing=S4
@pick n=18 row=contract/viola-wait/already-past v=no
@pick n=19 row=contract/fake-agent-cli/settings-hooks v=no
@pick n=20 row=decision/stamps-written-only-by-verify v=no standing=S5
@pick n=21 row=decision/decision-bodies-snapshotted v=yes
@pick n=22 row=decision/human-output-as-literals v=no standing=S3
@pick n=23 row=contract/fake-agent-screens/trust-dialog v=no
@pick n=24 row=decision/harness-boot-creates-stamps-and-starts v=no
@pick n=25 row=decision/injected-clock v=no
@pick n=26 row=decision/synthetic-fixture-text v=no
@pick n=27 row=decision/human-output-expected-as-literals v=no standing=S3
@pick n=28 row=contract/viola-send/records v=yes
@pick n=29 row=decision/insta-snapshots v=yes
@pick n=30 row=decision/fake-agent-copies-planted-first v=no standing=S4
@pick n=31 row=decision/decision-bodies-as-insta-snapshots v=yes
@pick n=32 row=contract/fake-agent-cli/turn-fail v=yes
@pick n=33 row=contract/viola-send/turn-running v=yes
@pick n=34 row=contract/fake-agent-cli/trust-record-blank v=no
@pick n=35 row=contract/fake-agent-cli/script v=yes
@pick n=36 row=contract/fake-agent-exit/exit-triggers v=yes
@pick n=37 row=contract/fake-script/gated-step v=no
@pick n=38 row=decision/agents-stub-from-files-no-env v=yes
@pick n=39 row=decision/error-body-check-reports-place-and-class v=no
@pick n=40 row=contract/fake-agent-cli/cli-version v=yes
@pick n=41 row=contract/fake-agent-cli/unknown-arguments v=no
@pick n=42 row=decision/hook-payloads-recorded-by-verify v=yes
@pick n=43 row=decision/fixtures-walked-for-hygiene v=yes
@pick n=44 row=contract/fake-agent-cli/session-end-on-term v=yes
@pick n=45 row=contract/fake-agent-input/framing-paste v=no
@pick n=46 row=contract/fake-agent-cli/stop-reading v=no
@pick n=47 row=contract/viola-send/off-list-slash-text v=yes
@pick n=48 row=contract/fake-agent-cli/wake-after-ms v=no
@pick n=49 row=decision/per-test-home v=no standing=S5
@pick n=50 row=decision/fake-agent-replays-recorded-bytes v=yes
@pick n=51 row=contract/fake-agent-input/clear v=yes
@pick n=52 row=decision/fake-agent-exit-ignores-sighup v=no
@pick n=53 row=contract/fake-agent-cli/stop-crons v=no
@pick n=54 row=decision/fixture-hygiene-walk v=yes
@pick n=55 row=decision/fake-transcripts-compared-to-recordings v=yes
@pick n=56 row=decision/recorder-scrub v=no
@pick n=57 row=contract/viola-wait/timeout v=no
@pick n=58 row=contract/fake-script/unreadable-exit v=no
@pick n=59 row=contract/claude-fixtures/env-names v=no
@pick n=60 row=contract/viola-send/trailing-newlines v=yes
@pick n=61 row=contract/fake-agent-receipt/env v=no
@pick n=62 row=contract/viola-send/no-prompt-submitted v=yes
@pick n=63 row=decision/planted-hygiene-violations v=no
@pick n=64 row=decision/time-as-argument v=no
@pick n=65 row=contract/fake-agent-cli/settings v=no
@pick n=66 row=decision/product-state-from-real-runs v=no standing=S5
@pick n=67 row=contract/fake-agent-cli/argv-only-options v=no
@pick n=68 row=decision/proptest-persisted-seeds v=no
@pick n=69 row=contract/fake-agent-hooks/command-spawn v=no
@pick n=70 row=decision/hygiene-reports-class-only v=no
@pick n=71 row=decision/dirty-payload-refuses-recording v=no
@pick n=72 row=decision/ci-homes-kept-until-gates v=no standing=S5
@pick n=73 row=contract/viola-send/paste-framing v=yes
@pick n=74 row=contract/fake-agent-events/session-start v=no
@pick n=75 row=decision/fixtures-per-cli-version v=yes
@pick n=76 row=contract/fake-agent-cli/transcript v=no
@pick n=77 row=contract/fake-agent-cli/control v=no
@pick n=78 row=decision/foreign-owner-by-injected-uid v=no
@pick n=79 row=decision/control-file-gating v=no standing=S4
@pick n=80 row=contract/fake-agent-receipt/line v=no
@pick n=81 row=decision/record-only-at-zero-failing-rows v=no
@pick n=82 row=contract/fake-agent-input/echo-command v=yes
@pick n=83 row=decision/mcp-tap-refuses-dirty-exchange v=no
@pick n=84 row=decision/harness-cli-version-matches-fake v=no
@pick n=85 row=decision/trust-start-folders-outside-repository v=no standing=S5
@pick n=86 row=decision/link-since-asserted-by-shape v=no
@pick n=87 row=contract/fake-agent-input/bracketed-paste v=yes
@pick n=88 row=decision/tests-seed-own-data v=no standing=S5
@pick n=89 row=contract/fake-agent-hooks/stdin-payload v=yes
@pick n=90 row=decision/fake-agent-argv-only v=no
@pick n=91 row=contract/verify-recording-refusal/unable-message v=no
@pick n=92 row=decision/hook-payloads-recorded-locally v=yes
@pick n=93 row=contract/viola-send/ok-document v=yes
@pick n=94 row=contract/fake-script/format v=no
@pick n=95 row=decision/fake-agent-cross-session-by-uds-address v=no
@pick n=96 row=contract/viola-wait/non-waking-records v=no
@pick n=97 row=contract/fake-agent-cli/resume-absent v=no
@pick n=98 row=contract/fake-agent-input/keystroke v=no
@pick n=99 row=contract/viola-send/unconfirmable-local-command v=yes
@pick n=100 row=decision/product-state-never-hand-written v=no standing=S5
