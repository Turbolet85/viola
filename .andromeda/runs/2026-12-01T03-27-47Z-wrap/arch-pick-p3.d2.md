@pick n=1 row=contract/send-refusals/empty-text v=no
@pick n=2 row=contract/send-refusal/order v=no
@pick n=3 row=contract/send-refusal/manual-pause v=no
@pick n=4 row=contract/process-log/link-channel-lines v=no
@pick n=5 row=contract/probe-capture/payload-file v=no
@pick n=6 row=contract/plugin-mcp-json/viola v=no
@pick n=7 row=contract/parse-rejected-event/vt100-feed v=no
@pick n=8 row=contract/not-delivered-details/paste-cut v=no
@pick n=9 row=contract/not-delivered-details/no-prompt-submitted v=no
@pick n=10 row=contract/not-delivered-details/input-not-ready v=no
@pick n=11 row=contract/not-delivered-details/empty-text v=no
@pick n=12 row=contract/mcp-tools/wait v=no
@pick n=13 row=contract/mcp-tools/send v=no
@pick n=14 row=contract/mcp-tools/refusal v=no
@pick n=15 row=contract/mcp-tools/list v=no
@pick n=16 row=contract/mcp-tools/last v=no
@pick n=17 row=contract/mcp-tools/from v=no
@pick n=18 row=contract/mcp-tools/answer v=no
@pick n=19 row=contract/mcp-tool-result/refusal v=no
@pick n=20 row=contract/mcp-tool-errors/invalid-params v=no
@pick n=21 row=contract/mcp-tool-errors/-32603 v=no
@pick n=22 row=contract/mcp-stdin-oversize/parse-rejected v=no
@pick n=23 row=contract/list-json/skipped v=no
@pick n=24 row=contract/human-hint-lines/paste-cut v=no
@pick n=25 row=contract/human-hint-lines/input-not-ready v=no
@pick n=26 row=contract/hook-tiers/sync-with-decision v=yes mode=add-to fact=F1
@pick n=27 row=contract/hook-tiers/sync-spine v=yes mode=add-to fact=F1
@pick n=28 row=contract/hook-tiers/session-end v=yes mode=add-to fact=F1
@pick n=29 row=contract/hook-tiers/ordering-spine v=yes mode=add-to fact=F1
@pick n=30 row=contract/hook-tiers/async v=yes mode=add-to fact=F1
@pick n=31 row=contract/hook-exit/2 v=no
@pick n=32 row=contract/hook-exit/0-with-body v=yes mode=add-to fact=F1
@pick n=33 row=contract/hook-exit/0-no-body v=yes mode=add-to fact=F1
@pick n=34 row=contract/hook-diagnostics/socket-dir-refused v=no
@pick n=35 row=contract/hook-diagnostics/server-verify-failed v=no
@pick n=36 row=contract/events-ndjson/send-confirmed-order v=no
@pick n=37 row=contract/event-line/unlink v=no
@pick n=38 row=contract/event-line/link v=no
@pick n=39 row=contract/event-line/dialog-expired v=no
@pick n=40 row=contract/dialog-hold-end/null-reply v=yes mode=add-to fact=F1
@pick n=41 row=contract/dialog-events/dialog-id v=no
@pick n=42 row=contract/claude-cli-version-output/first-line v=no
@pick n=43 row=contract/child-exit-record/exit-source v=no
@pick n=44 row=contract/channel-wait/timeout-ms v=no
@pick n=45 row=contract/channel-wait/pending-dialog v=no
@pick n=46 row=contract/channel-wait/driver-relevant-events v=no
@pick n=47 row=contract/channel-wait/after v=no
@pick n=48 row=contract/channel-results/cursor v=no
@pick n=49 row=contract/channel-release/release-from-driver v=no
@pick n=50 row=contract/channel-link/-32603 v=no
@pick n=51 row=contract/channel-last/last-assistant-message v=no
@pick n=52 row=contract/channel-answer/unknown-dialog v=no
@pick n=53 row=decision/window-features-target-hyprland v=no
@pick n=54 row=decision/wheel-starts-with-driver v=no
@pick n=55 row=decision/wheel-returns-only-through-release v=no
@pick n=56 row=decision/wheel-in-wrapper-memory v=no
@pick n=57 row=decision/wheel-classifier-only-observes v=no
@pick n=58 row=decision/wheel-byte-source-claim v=no
@pick n=59 row=decision/wait-blocks-nothing-polls v=no
@pick n=60 row=decision/vt100-readiness-gate v=yes mode=add-to fact=F1
@pick n=61 row=decision/viola-name-prefix v=no
@pick n=62 row=decision/viola-ends-the-dialog-wait v=yes mode=add-to fact=F1
@pick n=63 row=decision/versioned-tolerant-own-formats v=no
@pick n=64 row=decision/verify-types-nothing-into-dialogs v=no
@pick n=65 row=decision/verify-transcripts-accepted-residual v=no
@pick n=66 row=decision/verify-server-before-first-frame v=no
@pick n=67 row=decision/verify-refuses-untrusted-home-or-stamps v=no
@pick n=68 row=decision/verify-refuses-untrusted-folder v=no
@pick n=69 row=decision/verify-record-only-clean v=no
@pick n=70 row=decision/verify-plan-files-in-run-dir v=no
@pick n=71 row=decision/verify-own-trust-record v=no
@pick n=72 row=decision/verify-never-types-into-dialog v=no
@pick n=73 row=decision/verify-child-set v=no
@pick n=74 row=decision/verify-box-wait-for-literal v=no
@pick n=75 row=decision/up-selection-rule v=no
@pick n=76 row=decision/up-parents-first v=no
@pick n=77 row=decision/unverified-cli-transport-only v=yes mode=add-to fact=F1
@pick n=78 row=decision/typed-text-normalisation v=no
@pick n=79 row=decision/trust-record-ledger-row v=no
@pick n=80 row=decision/torn-last-line-healed v=no
@pick n=81 row=decision/tolerant-external-payloads v=yes mode=add-to fact=F1
@pick n=82 row=decision/tokio-only-in-mcp-crate v=no
@pick n=83 row=decision/thiserror-per-crate-anyhow-in-bin v=no
@pick n=84 row=decision/thiserror-one-enum-per-crate v=no
@pick n=85 row=decision/test-isolated-viola-home v=no
@pick n=86 row=decision/terminal-fleet-console v=no
@pick n=87 row=decision/tempfile-snapshot-writer v=no
@pick n=88 row=decision/sync-core-tokio-only-in-mcp v=no
@pick n=89 row=decision/switch-writes-no-user-settings v=no
@pick n=90 row=decision/switch-in-place v=no
@pick n=91 row=decision/switch-cli-only v=no
@pick n=92 row=decision/submitted-form-prompt-match v=yes mode=add-to fact=F1
@pick n=93 row=decision/start-verifies-new-cli-version v=no
@pick n=94 row=decision/start-pins-the-bytes-it-checked v=no
@pick n=95 row=decision/sqlite-index-upgrade-path v=no
@pick n=96 row=decision/spine-hook-loses-event-not-turn v=no
@pick n=97 row=decision/spine-deadline v=no
@pick n=98 row=decision/socket-dir-refused-covers-create-and-check v=no
@pick n=99 row=decision/socket-dir-check-verdicts v=no
@pick n=100 row=decision/socket-dir-check-at-channel-callers v=no
