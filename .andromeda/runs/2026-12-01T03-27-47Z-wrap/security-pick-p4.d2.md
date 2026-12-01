@pick n=1 row=decision/open-ancestor-walk-in-memory v=no
@pick n=2 row=decision/no-writes-under-claude-home v=no
@pick n=3 row=decision/no-tls-local-transport v=no
@pick n=4 row=decision/no-non-cryptographic-hash-fallback v=no
@pick n=5 row=decision/no-keys-at-rest v=no
@pick n=6 row=decision/no-handle-inheritance v=no
@pick n=7 row=decision/mcp-fixtures-via-test-only-tap v=no
@pick n=8 row=decision/marketplace-written-only-by-install v=no
@pick n=9 row=decision/lost-placement-rehash v=no
@pick n=10 row=decision/logs-owner-only v=no
@pick n=11 row=decision/log-rotation-keeps-permissions v=no
@pick n=12 row=decision/live-session-screens-kept-local v=no
@pick n=13 row=decision/live-rig-wake-arm-reads-own-wheel-lines v=no
@pick n=14 row=decision/live-rig-mcp-arm-keeps-no-output v=no
@pick n=15 row=decision/live-rig-mb-arm-keeps-no-output v=no
@pick n=16 row=decision/live-rig-kept-stamp-owner-only v=no
@pick n=17 row=decision/live-rig-context-arm-keeps-no-transcript v=no
@pick n=18 row=decision/live-rig-config-top-names-only v=no
@pick n=19 row=decision/live-plugin-install-round v=no
@pick n=20 row=decision/link-names-kept-out-of-process-log v=no
@pick n=21 row=decision/lineage-kept-to-snapshot-and-event-log v=no
@pick n=22 row=decision/launch-pair-kept-to-snapshot-and-event-log v=no
@pick n=23 row=decision/hyprland-reply-text-dropped v=no
@pick n=24 row=decision/hyprland-recorder-string-allowlist v=no
@pick n=25 row=decision/focus-ancestor-walk-in-memory v=no
@pick n=26 row=decision/fixtures-reviewed-before-commit v=no
@pick n=27 row=decision/fixture-scrub-and-refusal v=no
@pick n=28 row=decision/fixture-recording-scrubbed v=no
@pick n=29 row=decision/exec-commands-absolute-pinned-path v=no
@pick n=30 row=decision/events-rotation-keeps-modes-and-offsets v=no
@pick n=31 row=decision/event-log-growth-risk v=no
@pick n=32 row=decision/event-log-growth-availability-risk v=no
@pick n=33 row=decision/env-fixture-names-only v=no
@pick n=34 row=decision/drift-reports-diagnostics-only v=no
@pick n=35 row=decision/diagnostics-open-fails-to-sink v=no
@pick n=36 row=decision/data-protection-minimal-tier v=no
@pick n=37 row=decision/cross-session-fixture-keeps-runtime-path v=no
@pick n=38 row=decision/console-diagnostics-closed-words v=no
@pick n=39 row=decision/console-answer-reads-kind-and-id v=no
@pick n=40 row=decision/console-agents-child-outlives-quit v=no
@pick n=41 row=decision/console-action-child-outlives-quit v=no
@pick n=42 row=decision/code-bearing-files-rewritten-each-start v=no
@pick n=43 row=decision/api-error-turn-end-text-dropped v=yes mode=stale
@pick n=44 row=decision/api-error-classes-adapter-only v=no
@pick n=45 row=contract/send-refusal/empty-text v=no
@pick n=46 row=contract/send-refusal/control-character v=no
@pick n=47 row=contract/revive-refusal/no-session v=no
@pick n=48 row=contract/revive-list-json/document v=no
@pick n=49 row=contract/revive-json/strict-modes-failed v=no
@pick n=50 row=contract/revive-json/stale-heartbeat v=no
@pick n=51 row=contract/revive-json/squatted-name v=no
@pick n=52 row=contract/revive-json/socket-dir-refused v=no
@pick n=53 row=contract/revive-json/session-live v=no
@pick n=54 row=contract/revive-json/pinned-hash-mismatch v=no
@pick n=55 row=contract/revive-json/output-fields v=no
@pick n=56 row=contract/revive-json/no-session v=no
@pick n=57 row=contract/revive-json/internal-error v=no
@pick n=58 row=contract/revive-json/error-document v=no
@pick n=59 row=contract/revive-json/cwd-missing v=no
@pick n=60 row=contract/revive-json/already-live v=no
@pick n=61 row=contract/revive-arguments/id v=no
@pick n=62 row=contract/mcp-tool-inputs/unknown-tool v=no
@pick n=63 row=contract/mcp-tool-inputs/timeout-ms v=no
@pick n=64 row=contract/mcp-tool-inputs/invalid-params v=no
@pick n=65 row=contract/mcp-stdin/parse-rejected v=no
@pick n=66 row=contract/mcp-stdin/oversize-line v=no
@pick n=67 row=contract/mcp-errors/invalid-params v=no
@pick n=68 row=contract/hook-stdin/oversize v=no
@pick n=69 row=contract/hook-stdin/not-one-object v=no
@pick n=70 row=contract/config-json/dialog-hold-s v=no
@pick n=71 row=contract/config-json/diagnostics-level v=no
@pick n=72 row=contract/config-json/claude-env-keep v=no
@pick n=73 row=contract/cli-send-text/input v=no
@pick n=74 row=contract/cli-json-error/strict-modes-failed v=no
@pick n=75 row=contract/channel-response-log/detail v=no
@pick n=76 row=contract/channel-frames/wait-last-params v=no
@pick n=77 row=contract/channel-frames/version v=no
@pick n=78 row=contract/channel-frames/switch-params v=no
@pick n=79 row=contract/channel-frames/send-params v=no
@pick n=80 row=contract/channel-frames/release-params v=no
@pick n=81 row=contract/channel-frames/pause-params v=no
@pick n=82 row=contract/channel-frames/oversize-frame v=no
@pick n=83 row=contract/channel-frames/link-unlink-params v=no
@pick n=84 row=contract/channel-frames/hook-event-revalidation v=yes mode=add-to fact=F2
@pick n=85 row=contract/channel-frames/hook-dialog-params v=no
@pick n=86 row=contract/channel-frames/answer-params v=yes mode=stale
@pick n=87 row=contract/channel-errors/32602 v=no
@pick n=88 row=contract/channel-errors/32600 v=no
@pick n=89 row=contract/answer-refusal/control-character v=no
@pick n=90 row=decision/wrapper-checks-authoritatively v=no
@pick n=91 row=decision/vt100-feed-under-panic-catch v=yes mode=stale
@pick n=92 row=decision/vt100-feed-isolated v=yes mode=stale
@pick n=93 row=decision/vt100-feed-bounded-queue v=yes mode=stale
@pick n=94 row=decision/verify-stamp-first-screen-closed-words v=no
@pick n=95 row=decision/verify-run-e-resume-target v=no
@pick n=96 row=decision/verify-reads-only-signatures v=yes mode=stale
@pick n=97 row=decision/verify-pty-output-caught v=yes mode=stale
@pick n=98 row=decision/verify-home-tree-check v=no
@pick n=99 row=decision/unwrapped-session-name-not-target v=yes mode=add-to fact=F1
@pick n=100 row=decision/unwrapped-name-never-target v=yes mode=add-to fact=F1
