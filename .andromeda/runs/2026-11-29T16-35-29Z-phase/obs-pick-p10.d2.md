@pick n=1 row=contract/diagnostics-files/paths v=yes
@pick n=2 row=contract/diagnostics-files/home-resolution v=yes
@pick n=3 row=decision/tracing-appender-rejected v=no
@pick n=4 row=decision/no-log-rotation-in-v1 v=no
@pick n=5 row=decision/log-files-owner-only v=no
@pick n=6 row=contract/list-liveness/stale-threshold v=no
@pick n=7 row=contract/list-json/liveness v=no
@pick n=8 row=contract/agent-run-status/state-degraded v=no
@pick n=9 row=decision/heartbeat-file-not-logged v=no
@pick n=10 row=decision/veil-redact-payload-types v=no
@pick n=11 row=decision/subscriber-only-in-root-bin v=no
@pick n=12 row=decision/single-service-identity-source v=no
@pick n=13 row=decision/sha-pinned-ci-actions v=no
@pick n=14 row=decision/raw-tracing-ban v=no standing=S2
@pick n=15 row=decision/obs-event-single-macro v=no standing=S2
@pick n=16 row=decision/no-opentelemetry-in-v1 v=no
@pick n=17 row=decision/liveness-transitions-not-logged v=no
@pick n=18 row=decision/instrument-skip-all-everywhere v=no standing=S3
@pick n=19 row=decision/fixed-error-display v=no
@pick n=20 row=decision/direct-chrono-dependency v=no
@pick n=21 row=decision/diag-schema-matches-event-enum v=yes
@pick n=22 row=decision/content-only-in-instance-detail-file v=yes
@pick n=23 row=decision/conn-in-params-joins-cross-process-logs v=no
@pick n=24 row=contract/stdout-by-role/run v=yes
@pick n=25 row=contract/stdout-by-role/mcp v=no
@pick n=26 row=contract/stdout-by-role/hook v=no
@pick n=27 row=contract/stdout-by-role/cli v=no
@pick n=28 row=decision/verbosity-changes-volume-only v=no
@pick n=29 row=decision/veil-toggle-banned v=no
@pick n=30 row=decision/upload-only-after-secret-scan v=no
@pick n=31 row=decision/transcripts-not-a-contract v=no
@pick n=32 row=decision/service-identity-from-constants v=no
@pick n=33 row=decision/sensitive-content-detail-file-only v=no
@pick n=34 row=decision/scrub-before-bytes-leave-process v=no
@pick n=35 row=decision/rerun-no-substitute v=no
@pick n=36 row=decision/reporter-ureq-rustls v=no
@pick n=37 row=decision/reporter-opt-in-only v=no
@pick n=38 row=decision/reporter-never-log-floor v=no
@pick n=39 row=decision/product-is-not-a-telemetry-collector v=no
@pick n=40 row=decision/pinned-actions v=no
@pick n=41 row=decision/paths-only-in-instance-detail-files v=yes
@pick n=42 row=decision/one-line-panics v=no
@pick n=43 row=decision/obs-event-macro-only v=no standing=S2
@pick n=44 row=decision/no-telemetry-on-stdout v=yes
@pick n=45 row=decision/no-telemetry-from-screen-content v=no
@pick n=46 row=decision/no-telemetry-endpoint v=no
@pick n=47 row=decision/no-stringified-corr v=no standing=S2
@pick n=48 row=decision/no-serde-source-in-error-output v=yes
@pick n=49 row=decision/no-retry-once v=no
@pick n=50 row=decision/no-proprietary-apm-only v=no
@pick n=51 row=decision/no-print-macros v=no standing=S2
@pick n=52 row=decision/no-pii-in-span-fields v=yes
@pick n=53 row=decision/no-per-heartbeat-logging v=no
@pick n=54 row=decision/no-paths-or-pids-in-detail-codes v=yes
@pick n=55 row=decision/no-otel-without-decisions-log v=no
@pick n=56 row=decision/no-otel-stdout-exporter v=no
@pick n=57 row=decision/no-non-blocking-appender v=no
@pick n=58 row=decision/no-log-bridge v=no
@pick n=59 row=decision/no-instrument-err-ret-on-sensitive v=yes
@pick n=60 row=decision/no-info-in-hot-loops v=no
@pick n=61 row=decision/no-in-process-metrics v=no
@pick n=62 row=decision/no-hot-path-instrumentation v=no
@pick n=63 row=decision/no-error-reporter-in-v1 v=no
@pick n=64 row=decision/no-env-log-level v=no
@pick n=65 row=decision/no-dashboards-only-obs v=no
@pick n=66 row=decision/no-ci-env-metadata-in-logs v=no
@pick n=67 row=decision/no-bare-instrument v=no standing=S3
@pick n=68 row=decision/must-trace-paths-always-traced v=yes
@pick n=69 row=decision/machine-asserted-telemetry-verdicts v=yes
@pick n=70 row=decision/low-cardinality-span-names v=no standing=S3
@pick n=71 row=decision/log-internal-errors-off v=no
@pick n=72 row=decision/log-field-names-frozen v=no
@pick n=73 row=decision/latency-with-gate-statistic v=no
@pick n=74 row=decision/hyperfine-max-is-enforced v=no
@pick n=75 row=decision/file-sink-only-error-sink v=yes
@pick n=76 row=decision/field-allow-list-default-deny v=no standing=S2
@pick n=77 row=decision/failing-job-diagnostics-kept v=no
@pick n=78 row=decision/failed-scan-uploads-hit-report v=no
@pick n=79 row=decision/explicit-subscriber-writer v=no
@pick n=80 row=decision/explicit-corr-conn-instance v=no standing=S2
@pick n=81 row=decision/event-values-closed v=no standing=S2
@pick n=82 row=decision/derived-metrics-by-closed-enums v=no
@pick n=83 row=decision/default-panic-hook-never-runs v=no
@pick n=84 row=decision/corr-set-explicitly-by-caller v=no standing=S2
@pick n=85 row=decision/closed-event-and-corr-on-every-line v=no standing=S2
@pick n=86 row=decision/claude-env-and-cookie-never-logged v=no
@pick n=87 row=decision/budgets-asserted-by-exit-code v=no
@pick n=88 row=decision/backtraces-in-instance-detail-only v=no
@pick n=89 row=decision/allow-list-not-widenable v=no
@pick n=90 row=contract/hook-decision/channel-unreachable v=no
@pick n=91 row=decision/spine-hook-perf-gate v=no
@pick n=92 row=decision/session-end-perf-gate v=no
@pick n=93 row=decision/perf-job-runs-g2 v=no
@pick n=94 row=decision/panic-count-home-level-only v=no
@pick n=95 row=decision/no-retry-on-panic v=no
@pick n=96 row=decision/hook-benchmark-on-passing-instance v=no
@pick n=97 row=decision/heartbeat-staleness-flip v=no
@pick n=98 row=decision/zero-unlogged-panics v=no
@pick n=99 row=decision/surviving-obs-mutant-fails v=no
@pick n=100 row=decision/spine-hook-budget v=no
