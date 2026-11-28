@pick n=1 row=contract/cli-log-file/revive-start v=yes mode=stale
@pick n=2 row=contract/cli-log-file/revive-list v=yes mode=stale
@pick n=3 row=contract/cli-log-file/link-unlink v=no
@pick n=4 row=contract/cli-json-error/strict-modes-failed v=no
@pick n=5 row=contract/cli-internal-error/stderr-line v=no
@pick n=6 row=contract/cli-frame-verbs/strict-modes-failed v=no
@pick n=7 row=contract/channel-response/invalid-params-causes v=no
@pick n=8 row=contract/channel-response/internal-error v=no
@pick n=9 row=contract/channel-response/detail v=no
@pick n=10 row=contract/channel-params/sender v=no
@pick n=11 row=decision/version-rejections-counted-by-detail v=no
@pick n=12 row=decision/tracing-subscriber-version-floor v=no
@pick n=13 row=decision/tracing-subscriber-logger v=no
@pick n=14 row=decision/tracing-json-logging-pipeline v=no
@pick n=15 row=decision/tests-event-list-adopted v=no
@pick n=16 row=decision/sync-instrumentation-no-tokio v=no
@pick n=17 row=decision/subscriber-explicit-writer v=no
@pick n=18 row=decision/structured-json-process-logs v=yes mode=stale
@pick n=19 row=decision/stripped-claude-values-never-logged v=no
@pick n=20 row=decision/strict-modes-refusal-writes-no-line v=no
@pick n=21 row=decision/state-crate-sync-instrumentation v=no
@pick n=22 row=decision/socket-dir-one-code v=no
@pick n=23 row=decision/skipped-counters v=no
@pick n=24 row=decision/single-line-log-records v=no
@pick n=25 row=decision/server-check-peer-credentials v=no
@pick n=26 row=decision/serde-errors-become-fixed-message v=no
@pick n=27 row=decision/serde-chain-fixed-message v=no
@pick n=28 row=decision/send-refused-by-each-deciding-side v=no
@pick n=29 row=decision/run-silent-on-terminal v=no
@pick n=30 row=decision/refused-peer-dropped-without-line v=no
@pick n=31 row=decision/redaction-cannot-be-disabled v=no
@pick n=32 row=decision/r8-strip-logged-as-names-only v=no
@pick n=33 row=decision/process-logs-file-sink-only v=no
@pick n=34 row=decision/process-init-order v=no
@pick n=35 row=decision/pinned-copy-race-adds-no-line v=no
@pick n=36 row=decision/per-parser-parse-failure-counts v=yes mode=stale
@pick n=37 row=decision/parse-failures-surface-as-unknown v=yes mode=stale
@pick n=38 row=decision/panic-hook-replaced v=no
@pick n=39 row=decision/one-linux-log-sink v=no
@pick n=40 row=decision/obs-deps-pass-cargo-deny v=no
@pick n=41 row=decision/obs-deps-no-c-building-crates v=no
@pick n=42 row=decision/no-telemetry-from-screen v=yes mode=stale
@pick n=43 row=decision/no-secrets-in-log-lines v=no
@pick n=44 row=decision/no-process-log-without-instance v=yes mode=stale
@pick n=45 row=decision/no-otel-exporter v=no
@pick n=46 row=decision/no-log-rotation-v1 v=no
@pick n=47 row=decision/no-interactive-terminal-interface v=yes mode=stale
@pick n=48 row=decision/no-formal-slo v=no
@pick n=49 row=decision/messaging-secrets-never-logged v=no
@pick n=50 row=decision/mcp-results-codes-only v=no
@pick n=51 row=decision/mcp-no-telemetry-on-stdout v=no
@pick n=52 row=decision/mcp-log-sink v=no
@pick n=53 row=decision/log-level-not-from-env v=yes mode=stale
@pick n=54 row=decision/log-file-basenames-follow-tests v=yes mode=stale
@pick n=55 row=decision/log-fields-additive-only v=no
@pick n=56 row=decision/log-append-atomicity v=no
@pick n=57 row=decision/linux-only-os-target v=no
@pick n=58 row=decision/latency-aggregation-outside-process v=no
@pick n=59 row=decision/json-to-file-only-mode v=no
@pick n=60 row=decision/ipc-crate-sync-instrumentation v=no
@pick n=61 row=decision/instrument-call-sites-not-os-internals v=no
@pick n=62 row=decision/instance-from-name-not-cwd v=no
@pick n=63 row=decision/hook-silent-without-trusted-instance v=no
@pick n=64 row=decision/hook-panic-one-line v=no
@pick n=65 row=decision/hook-never-writes-stderr v=no
@pick n=66 row=decision/hook-mcp-instrumented-at-boundary v=no
@pick n=67 row=decision/hook-log-failure-swallowed v=no
@pick n=68 row=decision/hook-lines-required v=no
@pick n=69 row=decision/hook-latency-budget v=no
@pick n=70 row=decision/hook-instance-check-before-obs-init v=no
@pick n=71 row=decision/hook-fail-open-logged-to-hook-file v=no
@pick n=72 row=decision/home-level-mcp-log-no-user-content v=no
@pick n=73 row=decision/heartbeat-staleness-threshold v=yes mode=stale
@pick n=74 row=decision/from-not-authenticated v=no
@pick n=75 row=decision/fixtures-not-telemetry v=no
@pick n=76 row=decision/fixed-stderr-messages v=yes mode=stale
@pick n=77 row=decision/fault-telemetry-per-class v=yes mode=stale
@pick n=78 row=decision/exit-code-log-field v=yes mode=stale
@pick n=79 row=decision/drift-reports-detail-only v=no
@pick n=80 row=decision/diagnostics-owner-only-permissions v=no
@pick n=81 row=decision/diagnostics-file-modes v=no
@pick n=82 row=decision/diagnostics-checked-at-open v=no
@pick n=83 row=decision/deterministic-event-emission v=no
@pick n=84 row=decision/detail-codes-no-paths v=yes mode=stale
@pick n=85 row=decision/correlation-in-corr-field v=no
@pick n=86 row=decision/controls-escaped-in-terminal-output v=no
@pick n=87 row=decision/config-observed-at-load v=no
@pick n=88 row=decision/claude-exit-on-process-handle v=no
@pick n=89 row=decision/claude-boundary-only-instrumentation v=no
@pick n=90 row=decision/child-exit-from-handle-wait v=no
@pick n=91 row=decision/channel-log-scrub-rule v=no
@pick n=92 row=decision/anyhow-error-capture-boundary v=no
@pick n=93 row=decision/agents-cli-parse-failure-unknown v=no
@pick n=94 row=decision/agents-cli-output-untrusted v=no
@pick n=95 row=decision/agents-cli-instrumented-at-boundary v=no
@pick n=96 row=contract/viola-mcp-tools/wait v=no
@pick n=97 row=contract/viola-mcp-tools/send v=no
@pick n=98 row=contract/viola-mcp-tools/list v=no
@pick n=99 row=contract/viola-mcp-tools/last v=no
@pick n=100 row=contract/viola-mcp-tools/answer v=no
