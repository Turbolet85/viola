@task_prose part=session
The session moved hook events, dialog classification and the dialog answer body, the input readiness gate, the send's local-command post-conditions, confirm windows and echo count, and the live-session listing behind the agent adapter contract.
It was a pure move: no CLI verb, flag, output line, exit code, refusal word, hint, JSON field, MCP tool, IPC method, event kind or log event was added or changed.
The agent contract gained hook tiers, a dialog and dialog tool shape, a screen model, send post-conditions and a live listing with Idle, Busy and Unknown statuses and the closed failure words oversize and malformed; the Claude adapter answers each.
The send's transcript echo read now reads the capped stretch whole up to the frame cap instead of in a sliding window; the same bytes are read, the same tags counted, only the count leaves.
The hook capture arm moved into its own module, its behaviour unchanged; the adapter census list shrank from 21 to 11 entries.
Nothing was retired; all gates, the full suite and CI read green.
@task_file n=1 path=crates/viola-agent/src/lib.rs
what: the agent adapter contract, the trait every agent adapter answers
@task_file n=2 path=crates/viola-agent/src/hook.rs
what: the contract's hook words and tiers, the normalised hook payload and the dialog with its tool shape
@task_file n=3 path=crates/viola-agent/src/screen.rs
what: the contract's readiness word, gate step and screen model the input readiness gate reads
@task_file n=4 path=crates/viola-agent/src/send.rs
what: the contract's send post-conditions for local commands
@task_file n=5 path=crates/viola-agent/src/live.rs
what: the contract's live-session listing, its session status words and its read failure words
@task_file n=6 path=crates/viola-agent-claude/src/adapter.rs
what: the Claude adapter's answers to the agent contract
@task_file n=7 path=crates/viola-agent-claude/src/dialog.rs
what: the Claude adapter's dialog classification and dialog tools
@task_file n=8 path=crates/viola-agent-claude/src/hook.rs
what: the Claude adapter's hook normalisation
@task_file n=9 path=crates/viola-agent-claude/src/ledger.rs
what: the Claude adapter's ledger of local commands and their post-conditions
@task_file n=10 path=crates/viola-agent-claude/src/lib.rs
what: the Claude adapter crate's root
@task_file n=11 path=crates/viola-agent-claude/src/screen.rs
what: the Claude adapter's screen model and readiness signatures
@task_file n=12 path=src/cmd/hook.rs
what: the hook entry the viola plugin's hooks call, delivering each hook event to the wrapper
@task_file n=13 path=src/cmd/hook/capture.rs
what: the hook capture arm that files hook payloads and answers dialogs from recorded answers
@task_file n=14 path=src/cmd/list.rs
what: the viola list verb, its board and its --json document
@task_file n=15 path=src/cmd/run.rs
what: the viola run verb and the wrapper's boot
@task_file n=16 path=src/run/agents.rs
what: the agents read, the live-session listing the board and the console take session status from
@task_file n=17 path=src/run/dialog.rs
what: the wrapper's dialog raise and answer
@task_file n=18 path=src/run/gate.rs
what: the wrapper's input readiness gate before a send
@task_file n=19 path=src/run/send.rs
what: the wrapper's send of typed text
@task_file n=20 path=src/run/send/classify.rs
what: the send's classification of typed text as a prompt or a local command
@task_file n=21 path=src/run/send/echo.rs
what: the send's transcript read-back counting a local command's echo
@task_file n=22 path=src/run/send/slot.rs
what: the send's confirm window
@task_file n=23 path=src/run/send/test_support.rs
what: the send tests' fixtures
@task_file n=24 path=tests/contract_agent_seam.rs
what: the census check of which files may name the Claude adapter
@task_file n=25 path=tests/contract_bounded_readers.rs
what: the census check of bounded readers
@task_item n=1 part=touches
The send read-back rows (read back, and read back for /clear, /compact, /context and /mcp): the echo count behind them now comes through the adapter contract and the transcript stretch is read whole up to the frame cap instead of in a sliding window; the same tags are counted and the output is unchanged, so a row holding only the cap and the count stands.
@task_item n=2 part=touches
The unconfirmable send output: the split between an unlisted text sent as a prompt and a listed local command with no post-condition now comes from the adapter contract; the words and behaviour are unchanged.
@task_item n=3 part=touches
The input-not-ready and paste-cut send hints: the readiness gate and the paste bound behind them now come through the contract's screen model; the hints are unchanged.
@task_item n=4 part=touches
The dialog rows (viola wait output dialog and dialog unknown, viola answer output, the MCP answer tool, a PermissionRequest question is answerable): dialog classification and the answer body now come through the adapter contract; nothing a user sees moved.
@task_item n=5 part=touches
The MCP invalid-params tool result: a dialog tool's kind is still re-checked against the dialog kind and a mismatch still answers invalid-params, now through the contract's dialog tool shape.
@task_item n=6 part=touches
The viola list board and --json rows that hold session status and the failed agents read (status join, agents-read failure, the columns): the live listing now comes through the contract with the statuses Idle, Busy and Unknown and the failure words oversize and malformed; the board and document are unchanged.
@task_item n=7 part=touches
The console's agents read off the key loop: it reads the same live listing, now carried by the contract; behaviour unchanged.
@task_item n=8 part=touches
The turn-ended rows (turn-ended is not a send outcome, viola wait turn-ended): the hook words behind them now pass through the contract's hook tiers; no word moved.
@task_item n=9 part=touches
The viola run passed start output and run start refusals: the wrapper's boot now builds its readiness gate from a verified flag through the contract; the start output is unchanged.
@task_item n=10 part=touches
A row naming the hook capture arm or the hook entry's behaviour (absolute directory, names only, exit 0 on an unknown word): the arm moved to its own module ahead of the contract's word lookup; behaviour unchanged.
@task_item n=11 part=untouched
The web surface absence: viola still renders no page.
@task_item n=12 part=untouched
The CLI token rendering, SGR styling, colour, banner, spinner, footer, pager and progress-glyph decisions: no styling changed.
@task_item n=13 part=untouched
The CLI exit codes, the internal error forms and the instance-unreachable details and frame verb hints: no code, detail word or hint moved.
@task_item n=14 part=untouched
The viola revive, viola verify, viola plugin install, viola link and unlink, viola switch, wheel verb and help output rows: none of those verbs was reached.
@task_item n=15 part=untouched
The console frame floor, key line and redraw decisions: the console's drawing and keys were not reached.
