@pick n=1 row=contract/session-id/shape v=yes
@pick n=2 row=contract/profraw-census-exit-codes/2 v=no
@pick n=3 row=contract/profraw-census-exit-codes/1 v=no
@pick n=4 row=contract/profraw-census-exit-codes/0 v=no
@pick n=5 row=contract/process-start-claude-child/env-stripped-known v=yes
@pick n=6 row=contract/process-start-claude-child/env-kept v=yes
@pick n=7 row=contract/process-exit-detail/window-not-found v=no
@pick n=8 row=contract/process-exit-detail/untrusted-folder v=yes
@pick n=9 row=contract/process-exit-detail/unsupported v=no
@pick n=10 row=contract/process-exit-detail/unreachable v=no
@pick n=11 row=contract/process-exit-detail/terminal-not-found v=no
@pick n=12 row=contract/process-exit-detail/stale-heartbeat v=no
@pick n=13 row=contract/process-exit-detail/refused v=no
@pick n=14 row=contract/process-exit-detail/oversize v=no
@pick n=15 row=contract/process-exit-detail/not-live v=no
@pick n=16 row=contract/process-exit-detail/malformed v=no
@pick n=17 row=contract/process-exit-detail/boot-time-unread v=no
@pick n=18 row=contract/instance-unreachable-detail/strict-modes-failed v=no
@pick n=19 row=contract/instance-unreachable-detail/socket-dir-refused v=no
@pick n=20 row=contract/instance-unreachable-detail/server-verify-failed v=no
@pick n=21 row=contract/human-output-colour-env/term v=no
@pick n=22 row=contract/human-output-colour-env/no-color v=no
@pick n=23 row=contract/human-output-colour-env/colorterm v=no
@pick n=24 row=contract/hook-decision-detail/socket-dir-refused v=yes
@pick n=25 row=contract/hook-capture-arm/payload-file v=yes
@pick n=26 row=contract/hook-capture-arm/names-only v=yes
@pick n=27 row=contract/hook-capture-arm/exit v=yes
@pick n=28 row=contract/hook-capture-arm/env-names-file v=yes
@pick n=29 row=contract/harness-environment/agent-run-keep-homes v=no standing=S1
@pick n=30 row=contract/harness-environment/agent-run-keep-failed v=no standing=S1
@pick n=31 row=contract/harness-environment/agent-run-chunk-base v=no
@pick n=32 row=contract/frame-verb-exit-detail/wrapper-fault v=no
@pick n=33 row=contract/frame-verb-exit-detail/unwrapped-name v=no
@pick n=34 row=contract/frame-verb-exit-detail/socket-dir-refused v=no
@pick n=35 row=contract/frame-verb-exit-detail/server-verify-failed v=no
@pick n=36 row=contract/frame-verb-exit-detail/instance-dead v=no
@pick n=37 row=contract/frame-verb-exit-detail/endpoint-lost v=no
@pick n=38 row=contract/frame-verb-exit-codes/21 v=no
@pick n=39 row=contract/events-ndjson/byte-offsets v=no
@pick n=40 row=contract/e2e-home-refusal/headroom-message v=no
@pick n=41 row=contract/diagnostics-role-files/run-name v=yes
@pick n=42 row=contract/diagnostics-role-files/mcp v=no
@pick n=43 row=contract/diagnostics-role-files/hook-name v=yes
@pick n=44 row=contract/diagnostics-role-files/cli-name v=no
@pick n=45 row=contract/diagnostics-lines/process-log-line v=yes
@pick n=46 row=contract/diagnostics-lines/detail-line v=no
@pick n=47 row=contract/diag-line/state-recovered v=no
@pick n=48 row=contract/diag-line/format v=yes
@pick n=49 row=contract/config-json/verify-new-cli v=yes
@pick n=50 row=contract/config-json/v v=yes
@pick n=51 row=contract/config-json/dialog-hold-s v=no
@pick n=52 row=contract/config-json/diagnostics-level v=no
@pick n=53 row=contract/config-json/default-model v=yes
@pick n=54 row=contract/config-json/default-effort v=yes
@pick n=55 row=contract/config-json/claude-env-keep v=yes
@pick n=56 row=contract/claude-child-argv/resume v=yes
@pick n=57 row=contract/claude-child-argv/plugin-dir v=yes
@pick n=58 row=contract/claude-child-argv/fork-session v=yes
@pick n=59 row=contract/child-environment/viola-name v=yes
@pick n=60 row=contract/child-environment/viola-dir v=yes
@pick n=61 row=contract/child-environment/viola-bin v=no
@pick n=62 row=contract/child-environment/path v=no
@pick n=63 row=contract/child-argv/resume v=yes
@pick n=64 row=contract/child-argv/plugin-dir v=yes
@pick n=65 row=contract/child-argv/launch-pair v=yes
@pick n=66 row=contract/child-argv/fork-session v=yes
@pick n=67 row=contract/child-argv/caller-arguments v=yes
@pick n=68 row=contract/channel-response-detail/unsupported-version v=yes
@pick n=69 row=contract/channel-response-detail/release-from-driver v=no
@pick n=70 row=contract/channel-response-detail/invalid-params v=yes
@pick n=71 row=decision/wait-report-kept-on-failure v=no
@pick n=72 row=decision/viola-env-namespace-product-only v=no standing=S5
@pick n=73 row=decision/viola-channel-tokio-free-by-default v=no
@pick n=74 row=decision/version-gate-strict-stamps-read v=yes
@pick n=75 row=decision/verify-sole-stamps-writer v=yes
@pick n=76 row=decision/verify-run-e-resumes-run-b-first-session v=yes
@pick n=77 row=decision/verify-removes-only-own-dirs v=yes
@pick n=78 row=decision/verify-probe-dirs-drop-guarded v=yes
@pick n=79 row=decision/test-support-never-in-product v=no
@pick n=80 row=decision/test-sockets-under-short-tmp-root v=no standing=S1
@pick n=81 row=decision/test-side-removal-outside-workdir v=no standing=S1
@pick n=82 row=decision/test-seams-not-configuration v=no standing=S5
@pick n=83 row=decision/test-homes-cleaned-by-owner v=no standing=S1
@pick n=84 row=decision/test-home-owner-sweep v=no standing=S1
@pick n=85 row=decision/test-evidence-survives-kill v=no
@pick n=86 row=decision/test-endpoints-outside-namespace v=no standing=S1
@pick n=87 row=decision/test-binaries-never-released v=no
@pick n=88 row=decision/strict-read-rule v=yes
@pick n=89 row=decision/strict-modes-check-before-log v=yes
@pick n=90 row=decision/strict-check-before-log-open v=yes
@pick n=91 row=decision/stamps-single-writer v=yes
@pick n=92 row=decision/stale-socket-file-left v=no
@pick n=93 row=decision/socket-in-per-user-dir v=yes
@pick n=94 row=decision/socket-file-owner-only v=no
@pick n=95 row=decision/socket-dir-owner-only v=yes
@pick n=96 row=decision/session-home-from-viola-dir v=yes
@pick n=97 row=decision/secret-scan-skips-only-chunk-diff v=yes
