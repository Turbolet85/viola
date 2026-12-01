@pick n=1 row=decision/veil-toggle-feature-banned v=yes mode=stale
@pick n=2 row=decision/veil-redact-second-layer v=yes mode=stale
@pick n=3 row=decision/upload-members-scanned-or-dropped v=no
@pick n=4 row=decision/source-allow-list-logging v=no
@pick n=5 row=decision/secrets-never-logged v=yes mode=stale
@pick n=6 row=decision/secret-scan-before-upload v=no
@pick n=7 row=decision/schema-top-level-unevaluated-properties v=no
@pick n=8 row=decision/scan-failure-uploads-hit-report-only v=no
@pick n=9 row=decision/redact-crate-not-adopted v=no
@pick n=10 row=decision/payload-types-derive-redact v=yes mode=stale
@pick n=11 row=decision/no-regex-scrubbers v=no
@pick n=12 row=decision/no-allow-list-widening v=no
@pick n=13 row=decision/low-class-metadata-as-typed-fields v=no
@pick n=14 row=decision/local-run-outputs-never-uploaded v=no
@pick n=15 row=decision/home-level-lines-path-free v=no
@pick n=16 row=decision/hit-report-never-matched-bytes v=no
@pick n=17 row=decision/fuzz-artifacts-synthetic-seeds-only v=no
@pick n=18 row=decision/fixed-error-messages v=yes mode=stale
@pick n=19 row=decision/endpoint-and-pinned-bin-never-logged v=no
@pick n=20 row=decision/detail-upload-synthetic-inputs-only v=no
@pick n=21 row=decision/detail-schema-self-contained v=no
@pick n=22 row=decision/default-deny-log-fields v=no
@pick n=23 row=decision/conversation-text-only-in-detail-file v=yes mode=stale
@pick n=24 row=decision/content-only-in-detail-file v=no
@pick n=25 row=decision/content-canary-never-home-level v=no
@pick n=26 row=decision/claude-agents-rows-never-logged v=yes mode=stale
@pick n=27 row=decision/ci-secrets-not-in-artifacts v=no
@pick n=28 row=contract/mcp-stdin/oversize-line v=no
@pick n=29 row=contract/mcp-frame-tools/strict-modes-failed v=no
@pick n=30 row=contract/mcp-frame-tools/socket-dir-refused v=no
@pick n=31 row=contract/exit-21-document/shape v=no
@pick n=32 row=contract/exit-21-document/detail v=no
@pick n=33 row=contract/cli-internal-error/json-document v=no
@pick n=34 row=contract/cli-internal-error/human-line v=no
@pick n=35 row=contract/answer-send-exit-2/stderr-line v=no
@pick n=36 row=decision/vt100-feed-panic-contained v=no
@pick n=37 row=decision/single-sanitising-fault-reader v=no
@pick n=38 row=decision/run-worker-panic-ends-run v=no
@pick n=39 row=decision/role-classified-before-clap v=no
@pick n=40 row=decision/refused-diagnostics-path-is-a-failed-open v=no
@pick n=41 row=decision/raw-unsymbolised-backtrace v=no
@pick n=42 row=decision/pre-log-strict-refusals-write-no-line v=no
@pick n=43 row=decision/peer-replies-screened-as-code-words v=no
@pick n=44 row=decision/not-a-directory-refusal-message-fixed v=no
@pick n=45 row=decision/mcp-unreachable-carries-one-cause-word v=no
@pick n=46 row=decision/exit-decided-at-catch-site v=no
@pick n=47 row=decision/env-vars-not-config-channel v=no
@pick n=48 row=decision/channel-connection-panic-contained v=no
@pick n=49 row=contract/panic-outcome-by-role/run v=no
@pick n=50 row=contract/panic-outcome-by-role/mcp-task-panic v=no
@pick n=51 row=contract/panic-outcome-by-role/mcp-main-thread-panic v=no
@pick n=52 row=contract/panic-outcome-by-role/hook v=no
@pick n=53 row=contract/panic-outcome-by-role/console v=no
@pick n=54 row=contract/panic-outcome-by-role/cli-json v=no
@pick n=55 row=contract/panic-outcome-by-role/cli v=no
@pick n=56 row=contract/panic-line/keys v=no
@pick n=57 row=contract/panic-line/instance v=no
@pick n=58 row=contract/panic-line/corr v=no
@pick n=59 row=contract/detail-file-line/correlation-keys v=no
@pick n=60 row=decision/vt100-panics-contained v=no
@pick n=61 row=decision/unhandled-panics-always-captured v=no
@pick n=62 row=decision/typed-errors-fixed-display v=yes mode=stale
@pick n=63 row=decision/tracing-panic-rejected v=no
@pick n=64 row=decision/serde-errors-become-internal-error v=no
@pick n=65 row=decision/sentry-not-admissible v=no
@pick n=66 row=decision/scrubbing-at-source v=no
@pick n=67 row=decision/run-threads-inside-catch-unwind v=no
@pick n=68 row=decision/panic-unwind-in-all-profiles v=no
@pick n=69 row=decision/panic-line-bypasses-tracing v=no
@pick n=70 row=decision/panic-hook-silent-on-stderr v=no
@pick n=71 row=decision/panic-exit-decided-at-catch-site v=no
@pick n=72 row=decision/panic-before-role-file-leaves-no-record v=no
@pick n=73 row=decision/panic-backtrace-in-detail-file v=no
@pick n=74 row=decision/no-sentry-or-otel-bridge v=no
@pick n=75 row=decision/mcp-rejects-codes-only v=no
@pick n=76 row=decision/local-error-capture-only v=no
@pick n=77 row=decision/instance-unreachable-not-logged v=no
@pick n=78 row=decision/human-panic-rejected v=no
@pick n=79 row=decision/hand-written-panic-capture v=no
@pick n=80 row=decision/future-reporter-ureq-rustls v=no
@pick n=81 row=decision/future-reporter-off-by-default v=no
@pick n=82 row=decision/future-reporter-not-env-enabled v=no
@pick n=83 row=decision/future-reporter-never-log-floor v=no
@pick n=84 row=decision/future-reporter-needs-egress-entry v=no
@pick n=85 row=decision/full-error-chain-in-detail-file-only v=no
@pick n=86 row=decision/error-correlation-without-trace-ids v=no
@pick n=87 row=decision/boundary-errors-end-in-logged-line v=no
@pick n=88 row=decision/anyhow-at-dispatch-edge-only v=no
