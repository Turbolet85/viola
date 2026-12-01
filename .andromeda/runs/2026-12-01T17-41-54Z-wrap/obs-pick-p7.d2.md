@pick n=1 row=contract/verify-process-exit/child-exit-status-and-duration v=no
@pick n=2 row=contract/send-refused-detail/refusal-reason-words v=no
@pick n=3 row=contract/send-refused-detail/empty-text v=no
@pick n=4 row=contract/process-exit-detail/verify-refusal v=no
@pick n=5 row=contract/process-exit-detail/server-verify-failed v=no
@pick n=6 row=contract/process-exit-detail/interrupted v=no
@pick n=7 row=contract/process-exit-detail/exit-21 v=no
@pick n=8 row=contract/process-exit-detail/exit-20 v=no
@pick n=9 row=contract/process-exit-detail/exit-1-adopt v=no
@pick n=10 row=contract/process-exit-detail/exit-1 v=no
@pick n=11 row=contract/process-exit-detail/boot-time-unread v=no
@pick n=12 row=contract/parse-rejected/mcp-stdin-oversize v=no
@pick n=13 row=contract/parse-rejected/hyprctl-json v=no
@pick n=14 row=contract/parse-rejected/hook-stdin-unknown-value v=no
@pick n=15 row=contract/parse-rejected/claude-agents-json v=no
@pick n=16 row=contract/parse-rejected-detail/unreadable v=no
@pick n=17 row=contract/parse-rejected-detail/unknown-value v=no
@pick n=18 row=contract/parse-rejected-detail/unknown-keys v=no
@pick n=19 row=contract/parse-rejected-detail/symlink-ignored v=no
@pick n=20 row=contract/parse-rejected-detail/strict-modes-failed v=no
@pick n=21 row=contract/parse-rejected-detail/panicked v=no
@pick n=22 row=contract/parse-rejected-detail/oversize v=no
@pick n=23 row=contract/parse-rejected-detail/malformed v=no
@pick n=24 row=contract/parse-rejected-detail/control-character v=yes mode=contradict
@pick n=25 row=contract/hook-decision-detail/server-verify-failed v=no
@pick n=26 row=contract/hook-decision-detail/fail-open-codes v=yes mode=stale
@pick n=27 row=contract/hook-decision-detail/deadline v=yes mode=add-to fact=F3
@pick n=28 row=contract/hook-decision-detail/channel-unreachable v=yes mode=add-to fact=F1
@pick n=29 row=contract/diag-subject/version-probe v=no
@pick n=30 row=contract/diag-subject/verify-sender v=no
@pick n=31 row=contract/diag-subject/verify-pty-probe v=no
@pick n=32 row=contract/diag-subject/verify-probe v=no
@pick n=33 row=contract/diag-subject/terminal v=no
@pick n=34 row=contract/diag-subject/self v=no
@pick n=35 row=contract/diag-subject/hyprctl-probe v=no
@pick n=36 row=contract/diag-subject/claude-child v=yes mode=add-to fact=F5
@pick n=37 row=contract/diag-subject/auto-verify v=no
@pick n=38 row=contract/diag-subject/agents-probe v=no
@pick n=39 row=contract/diag-line-fields/trust-record v=no
@pick n=40 row=contract/diag-line-fields/state-recovered v=no
@pick n=41 row=contract/diag-line-fields/send-events v=no
@pick n=42 row=contract/diag-line-fields/release-from-driver v=no
@pick n=43 row=contract/diag-line-fields/process-start v=yes mode=add-to fact=F5
@pick n=44 row=contract/diag-line-fields/process-exit v=no
@pick n=45 row=contract/diag-line-fields/parse-rejected v=yes mode=add-to fact=F4
@pick n=46 row=contract/diag-line-fields/panic v=no
@pick n=47 row=contract/diag-line-fields/hook-events v=yes mode=add-to fact=F1
@pick n=48 row=contract/diag-line-fields/dialog-events v=no
@pick n=49 row=contract/diag-line-fields/channel-response v=no
@pick n=50 row=contract/diag-line-fields/channel-request v=no
@pick n=51 row=contract/diag-detail/strict-modes-failed v=no
@pick n=52 row=contract/diag-detail/socket-dir-refused v=no
@pick n=53 row=contract/diag-detail/pinned-hash-mismatch v=no
@pick n=54 row=decision/unemittable-schema-words-removed v=yes mode=stale
@pick n=55 row=decision/symlink-skip-logged-as-count v=no
@pick n=56 row=decision/session-live-check-fails-open v=no
@pick n=57 row=decision/revive-preflight-order v=no
@pick n=58 row=decision/console-agents-probe-volume v=no
@pick n=59 row=contract/start-trust-log/trust-record v=no
@pick n=60 row=contract/pty-seam-log/spawn v=no
@pick n=61 row=contract/pty-seam-log/paste v=no
@pick n=62 row=contract/pty-seam-log/kill-fallback v=no
@pick n=63 row=contract/process-start-line/service-name v=no
@pick n=64 row=contract/process-exit-detail/exit-1-up v=no
@pick n=65 row=contract/process-exit-detail/exit-1-focus v=no
@pick n=66 row=contract/log-line/timestamp v=no
@pick n=67 row=contract/log-line/target v=no
@pick n=68 row=contract/log-line/message v=no
@pick n=69 row=contract/log-line/level v=no
@pick n=70 row=contract/log-line/instance v=no
@pick n=71 row=contract/log-line/event v=no
@pick n=72 row=contract/log-line/corr v=no
@pick n=73 row=contract/log-levels/warn v=no
@pick n=74 row=contract/log-levels/trace v=no
@pick n=75 row=contract/log-levels/info v=no
@pick n=76 row=contract/log-levels/error v=no
@pick n=77 row=contract/log-levels/debug v=no
@pick n=78 row=contract/ipc-invocation-log/fields v=no
@pick n=79 row=contract/diag-line-fields/console-key v=no
@pick n=80 row=contract/diag-line-fields/console-frame v=no
@pick n=81 row=contract/diag-line-fields/console-action v=no
@pick n=82 row=contract/child-spawn-log/subject v=yes mode=add-to fact=F5
@pick n=83 row=contract/child-spawn-log/claude-agents-json-parse-failure v=no
@pick n=84 row=decision/viola-crates-log-at-info v=no
@pick n=85 row=decision/unlisted-targets-log-off v=no
@pick n=86 row=decision/third-party-crate-logs-off v=no
@pick n=87 row=decision/skipped-symlink-never-logged v=no
@pick n=88 row=decision/no-event-type-field v=no
@pick n=89 row=decision/log-schema-additive-only v=yes mode=stale
@pick n=90 row=decision/json-to-file-only-log-mode v=no
@pick n=91 row=decision/ipc-calls-logged-without-arguments v=no
@pick n=92 row=decision/file-only-per-role-log-sinks v=no
@pick n=93 row=decision/euid-refused-peer-writes-no-line v=no
@pick n=94 row=decision/debug-level-by-config-only v=no
@pick n=95 row=decision/content-detail-in-instance-file v=no
@pick n=96 row=decision/additive-field-naming v=no
