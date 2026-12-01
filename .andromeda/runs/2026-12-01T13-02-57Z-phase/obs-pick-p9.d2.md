@pick n=1 row=decision/session-end-hook-budget v=no
@pick n=2 row=decision/secret-scan-hit-fails v=no
@pick n=3 row=decision/schema-conformance-failure-fails v=no standing=S2
@pick n=4 row=decision/print-and-macro-lint-failure-fails v=no
@pick n=5 row=decision/perf-gate-max-sample v=no
@pick n=6 row=decision/nonzero-count-blocks-chunk v=no
@pick n=7 row=decision/no-sleep-based-log-waits v=no
@pick n=8 row=decision/no-retry-policies v=no
@pick n=9 row=decision/no-request-ratio-slo v=no
@pick n=10 row=decision/module-boundary-error-logging v=yes
@pick n=11 row=decision/lint-probes-failure-fails v=no standing=S1
@pick n=12 row=decision/hyperfine-max-regression-fails v=no
@pick n=13 row=decision/hook-perf-budgets-timed v=no
@pick n=14 row=decision/hook-panic-without-name-unobservable v=no
@pick n=15 row=decision/hook-obs-overhead-budget v=no
@pick n=16 row=decision/heartbeat-liveness v=no
@pick n=17 row=decision/grep-gates-fail-closed v=no
@pick n=18 row=decision/g3-panic-abort-gate v=no
@pick n=19 row=decision/error-budget-zero-tolerance v=no
@pick n=20 row=decision/error-budget-measured-by-gate-exits v=no
@pick n=21 row=decision/diagnostics-files-mode-0600 v=no
@pick n=22 row=decision/deterministic-emission v=no
@pick n=23 row=decision/correlation-propagation v=no
@pick n=24 row=decision/cargo-deny-failure-fails v=no
@pick n=25 row=decision/build-fails-on-any-panic v=no
@pick n=26 row=decision/artifact-panic-count-excludes-detail v=no
@pick n=27 row=decision/zero-panics-gate v=no
@pick n=28 row=decision/test-homes-under-scan-root v=no standing=S3
@pick n=29 row=decision/test-homes-kept-until-gates v=no standing=S3
@pick n=30 row=decision/sync-crates-without-tokio v=no
@pick n=31 row=decision/schema-conformance-gate v=no standing=S2
@pick n=32 row=decision/perf-budget-asserted-on-max v=no
@pick n=33 row=decision/panic-unwind-required v=no
@pick n=34 row=decision/os-gated-test-census v=no
@pick n=35 row=decision/obs-code-mutation-tested v=no
@pick n=36 row=decision/no-raw-tracing-macros v=no standing=S1
@pick n=37 row=decision/instrument-requires-skip-all v=no standing=S1
@pick n=38 row=decision/harness-logs-captured-before-scan v=no
@pick n=39 row=decision/gates-run-after-failed-tests v=no
@pick n=40 row=decision/gate-output-omits-line-content v=no
@pick n=41 row=decision/diag-lines-schema-checked-in-unit-tests v=no standing=S2
@pick n=42 row=decision/ci-gates-fail-closed v=no
@pick n=43 row=decision/ci-artifacts-gated-on-secret-scan v=no
@pick n=44 row=decision/banned-telemetry-dependencies v=no
@pick n=45 row=decision/uploads-gated-on-secret-scan v=no
@pick n=46 row=decision/test-homes-under-e2e-home v=no standing=S3
@pick n=47 row=decision/secret-scan-scope v=no
@pick n=48 row=decision/secret-scan-always-runs v=no
@pick n=49 row=decision/perf-gates-own-job v=no
@pick n=50 row=decision/panic-and-schema-gates-always-run v=no
@pick n=51 row=decision/no-ci-attributes-in-log-lines v=no
@pick n=52 row=decision/no-abort-panic-strategy v=no
@pick n=53 row=decision/homes-kept-until-gates-run v=no standing=S3
@pick n=54 row=decision/gate-output-never-line-content v=no
@pick n=55 row=decision/g4-schema-conformance-gate v=no standing=S2
@pick n=56 row=decision/g2-zero-panics-gate v=no
@pick n=57 row=decision/g1-bare-instrument-gate v=no standing=S1
@pick n=58 row=decision/ci-on-github-actions v=no
@pick n=59 row=decision/artifact-retention-seven-days v=no
@pick n=60 row=decision/veil-redaction v=yes
@pick n=61 row=decision/unscanned-uploads-admissible-by-content v=no
@pick n=62 row=decision/typed-ids-never-in-detail v=no
@pick n=63 row=decision/socket-dir-refusal-names-nothing v=no
@pick n=64 row=decision/signing-credentials-never-logged v=no
@pick n=65 row=decision/server-verify-refusal-names-nothing v=no
@pick n=66 row=decision/scan-failure-blocks-upload v=no
@pick n=67 row=decision/prompt-and-output-never-in-home-logs v=no
@pick n=68 row=decision/pre-push-document-path-free v=no
@pick n=69 row=decision/mutation-diff-never-uploaded v=no
@pick n=70 row=decision/mutants-out-never-uploaded v=no
@pick n=71 row=decision/link-names-never-in-process-log v=no
@pick n=72 row=decision/lineage-names-confined v=no
@pick n=73 row=decision/fuzz-artifacts-need-synthetic-corpus v=no
@pick n=74 row=decision/fixtures-not-a-telemetry-source v=no
@pick n=75 row=decision/error-messages-interpolate-nothing v=yes
@pick n=76 row=decision/error-bodies-clean v=yes
@pick n=77 row=decision/endpoint-paths-never-logged v=yes
@pick n=78 row=decision/detail-upload-needs-synthetic-input v=no
@pick n=79 row=decision/content-sink-behind-strict-check v=no
@pick n=80 row=decision/closed-protocol-codes v=yes
@pick n=81 row=decision/canary-only-in-detail-files v=no
@pick n=82 row=decision/agent-rows-never-verbatim v=no
@pick n=83 row=decision/adopt-session-id-never-logged v=yes
@pick n=84 row=contract/secret-scan-hit-report/pattern-class v=no
@pick n=85 row=contract/secret-scan-hit-report/line v=no
@pick n=86 row=contract/secret-scan-hit-report/file v=no
@pick n=87 row=contract/secret-scan-hit-report/byte-offset v=no
@pick n=88 row=contract/detail-line/timestamp v=no standing=S1
@pick n=89 row=contract/detail-line/thread v=no
@pick n=90 row=contract/detail-line/target v=no standing=S1
@pick n=91 row=contract/detail-line/process v=no standing=S1
@pick n=92 row=contract/detail-line/panic-payload v=no
@pick n=93 row=contract/detail-line/panic-location v=no
@pick n=94 row=contract/detail-line/message v=no standing=S1
@pick n=95 row=contract/detail-line/level v=no standing=S1
@pick n=96 row=contract/detail-line/instance v=no standing=S1
@pick n=97 row=contract/detail-line/event v=no standing=S1
@pick n=98 row=contract/detail-line/drift-report v=no
@pick n=99 row=contract/detail-line/chain v=no
@pick n=100 row=contract/detail-line/backtrace v=no
