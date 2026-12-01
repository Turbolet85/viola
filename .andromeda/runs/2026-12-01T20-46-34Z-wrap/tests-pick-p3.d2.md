@pick n=1 row=contract/wrapper-channel/unlink v=yes mode=stale
@pick n=2 row=contract/wrapper-channel/success v=yes mode=stale
@pick n=3 row=contract/wrapper-channel/refusal v=yes mode=stale
@pick n=4 row=contract/wrapper-channel/protocol-fault v=yes mode=stale
@pick n=5 row=contract/wrapper-channel/max-frame v=yes mode=stale
@pick n=6 row=contract/wrapper-channel/link v=yes mode=stale
@pick n=7 row=contract/wrapper-channel/-32603 v=yes mode=stale
@pick n=8 row=contract/send-result/unconfirmable v=no
@pick n=9 row=contract/send-event-log/send-issued v=no
@pick n=10 row=contract/send-confirmation/prompt-submitted-driver v=no
@pick n=11 row=contract/run-start-events/order v=no
@pick n=12 row=contract/run-refusal/stale-heartbeat v=no
@pick n=13 row=contract/run-refusal/socket-dir-refused v=no
@pick n=14 row=contract/run-refusal/already-live v=no
@pick n=15 row=contract/revive-refusal-code/strict-modes-failed v=no
@pick n=16 row=contract/revive-refusal-code/stale-heartbeat v=no
@pick n=17 row=contract/revive-refusal-code/squatted-name v=no
@pick n=18 row=contract/revive-refusal-code/socket-dir-refused v=no
@pick n=19 row=contract/revive-refusal-code/session-live v=no
@pick n=20 row=contract/revive-refusal-code/pinned-hash-mismatch v=no
@pick n=21 row=contract/revive-refusal-code/no-session v=no
@pick n=22 row=contract/revive-refusal-code/internal-error v=no
@pick n=23 row=contract/revive-refusal-code/cwd-missing v=no
@pick n=24 row=contract/revive-refusal-code/already-live v=no
@pick n=25 row=contract/revive-json/pump-child-error v=no
@pick n=26 row=contract/revive-json/list-document v=no
@pick n=27 row=contract/revive-human/refusal v=no
@pick n=28 row=contract/revive-human/list-row v=no
@pick n=29 row=contract/revive-exit-codes/2 v=no
@pick n=30 row=contract/revive-exit-codes/1 v=no
@pick n=31 row=contract/revive-exit-codes/0 v=no
@pick n=32 row=contract/mcp-tool-result/wrapper-fault v=no
@pick n=33 row=contract/mcp-tool-result/refusal v=no
@pick n=34 row=contract/mcp-tool-result/ok v=no
@pick n=35 row=contract/mcp-tool-result/invalid-params v=no
@pick n=36 row=contract/mcp-tool-result/instance-unreachable v=no
@pick n=37 row=contract/mcp-stdin/oversize-before-initialize v=no
@pick n=38 row=contract/mcp-server/unknown-tool v=no
@pick n=39 row=contract/mcp-server/tools-list v=no
@pick n=40 row=contract/mcp-server/internal-fault v=no
