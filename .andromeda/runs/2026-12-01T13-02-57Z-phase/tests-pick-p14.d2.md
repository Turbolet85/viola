@pick n=1 row=contract/schema-check-reason/schema-unreadable v=no
@pick n=2 row=contract/schema-check-reason/empty-scope v=no
@pick n=3 row=contract/schema-check-output/torn v=no
@pick n=4 row=contract/schema-check-output/skipped-non-file v=no
@pick n=5 row=contract/schema-check-output/failures v=no
@pick n=6 row=contract/schema-check-exit-codes/2 v=no
@pick n=7 row=contract/run-usage-detail/unknown-suite v=no
@pick n=8 row=contract/run-suite/local-live v=no
@pick n=9 row=contract/run-reason/tool-missing v=no
@pick n=10 row=contract/run-reason/package-refused v=no
@pick n=11 row=contract/run-reason/live-in-ci v=no
@pick n=12 row=contract/run-reason/fuzz-linux-only v=yes
@pick n=13 row=contract/run-reason/corpus-empty v=yes
@pick n=14 row=contract/run-document/suites v=no
@pick n=15 row=contract/run-document/reason v=no
@pick n=16 row=contract/run-document/mutants v=no standing=S5
@pick n=17 row=contract/run-document/host-excluded v=no standing=S5
@pick n=18 row=contract/run-document/archived v=no
@pick n=19 row=contract/pre-push-stage/tools v=no
@pick n=20 row=contract/pre-push-stage/linux-tests v=no
@pick n=21 row=contract/pre-push-stage/host v=no
@pick n=22 row=contract/pre-push-reason/tool-pin-mismatch v=no
@pick n=23 row=contract/pre-push-reason/tool-missing v=no
@pick n=24 row=contract/pre-push-reason/pre-push-linux-only v=no
@pick n=25 row=contract/pre-push-reason/linux-document-unreadable v=no
@pick n=26 row=contract/pre-push-output/paths v=no
@pick n=27 row=contract/pre-push-exit-codes/2 v=no
@pick n=28 row=contract/pre-push-exit-codes/1 v=no
@pick n=29 row=contract/pre-push-exit-codes/0 v=no
@pick n=30 row=contract/pre-push-detail/rustc v=no
@pick n=31 row=contract/pre-push-detail/run v=no
@pick n=32 row=contract/pre-push-detail/pins-unreadable v=no
@pick n=33 row=contract/pre-push-detail/passwd-home v=no
@pick n=34 row=contract/pre-push-detail/gate v=no
@pick n=35 row=contract/pre-push-detail/cc v=no
@pick n=36 row=contract/pre-push-detail/cargo-nextest v=no
@pick n=37 row=contract/pre-push-detail/cargo-mutants v=no
@pick n=38 row=contract/pre-push-detail/cargo-llvm-cov v=no
@pick n=39 row=contract/mutants-verdict/scoped v=no standing=S5
@pick n=40 row=contract/local-live-suite/pass v=no
@pick n=41 row=contract/local-live-suite/failure-codes v=no
@pick n=42 row=contract/local-live-failure/verify-exit-none v=no
@pick n=43 row=contract/local-live-failure/verify-exit-n v=no
@pick n=44 row=contract/local-live-failure/row-missing v=no
@pick n=45 row=contract/local-live-failure/build v=no
@pick n=46 row=contract/harness-session/session-id v=no standing=S3
@pick n=47 row=contract/harness-session/cleanup-report v=no
@pick n=48 row=contract/harness-run/tool-missing v=no
@pick n=49 row=contract/harness-run/package-refused v=no
@pick n=50 row=contract/harness-run/mutants-only-flags v=no
@pick n=51 row=contract/harness-run/mutants-exit-reason v=no standing=S5
@pick n=52 row=contract/harness-run/default-selection v=yes
@pick n=53 row=contract/harness-run-exit/non-zero v=no standing=S5
@pick n=54 row=contract/harness-run-exit/0 v=no standing=S5
@pick n=55 row=contract/harness-boot/timeout v=no
@pick n=56 row=contract/harness-boot/default-instances v=no
@pick n=57 row=contract/harness-boot/agents-mode v=no
@pick n=58 row=contract/harness-boot-reason/verify-failed v=no
@pick n=59 row=contract/harness-boot-reason/run-exited v=no
@pick n=60 row=contract/harness-boot-reason/readiness-timeout v=no
@pick n=61 row=contract/harness-boot-reason/build-failed v=no
@pick n=62 row=contract/harness-boot-exit/1 v=no
@pick n=63 row=contract/harness-boot-exit/0 v=no
@pick n=64 row=contract/gate-require/suites v=no
@pick n=65 row=contract/gate-output/detail v=no
@pick n=66 row=contract/gate-exit-codes/2 v=no
@pick n=67 row=contract/gate-exit-codes/1 v=no
@pick n=68 row=contract/gate-exit-codes/0 v=no
@pick n=69 row=contract/gate-breach/suite-skipped v=no
@pick n=70 row=contract/gate-breach/suite-missing v=no
@pick n=71 row=contract/gate-breach/suite-failed v=no
@pick n=72 row=contract/gate-breach/perf v=no
@pick n=73 row=contract/gate-breach/mutants v=no standing=S5
@pick n=74 row=contract/gate-breach/coverage v=no standing=S5
@pick n=75 row=contract/gate-breach/artifact-missing v=no
@pick n=76 row=contract/coverage-failure/llvm-cov-summary-missing v=no
@pick n=77 row=contract/coverage-failure/llvm-cov-exit v=no standing=S5
@pick n=78 row=contract/cleanup-exit-codes/1 v=no
@pick n=79 row=contract/cleanup-document/processes-gone v=no
@pick n=80 row=contract/cleanup-document/killed v=no
@pick n=81 row=contract/cleanup-document/home-removed v=no
@pick n=82 row=contract/cleanup-document/endpoint-gone v=no
@pick n=83 row=contract/boot-readiness/snapshot v=no
@pick n=84 row=contract/boot-readiness/process-start v=no
@pick n=85 row=contract/boot-readiness/heartbeat v=no
@pick n=86 row=contract/boot-readiness/events v=no
@pick n=87 row=contract/boot-readiness-missing/snapshot v=no
@pick n=88 row=contract/boot-readiness-missing/run-process-start v=no
@pick n=89 row=contract/boot-readiness-missing/heartbeat v=no
@pick n=90 row=contract/boot-readiness-missing/events v=no
@pick n=91 row=contract/boot-readiness-missing/endpoint v=no
@pick n=92 row=contract/boot-readiness-missing/child-process-start v=no
@pick n=93 row=contract/agent-run-status-polled-fields/wrapped v=no
@pick n=94 row=contract/agent-run-status-polled-fields/wheel v=no
@pick n=95 row=contract/agent-run-status-polled-fields/status v=no
@pick n=96 row=contract/agent-run-status-polled-fields/skipped v=no
@pick n=97 row=contract/agent-run-status-polled-fields/name v=no
@pick n=98 row=contract/agent-run-status-polled-fields/liveness v=no
@pick n=99 row=contract/agent-run-status-polled-fields/dialog-pending v=no
@pick n=100 row=contract/agent-run-status-polled-fields/cli-verified v=no
