@task_prose part=chunk
Part 2 of the agent adapter seam: hook events, dialog answers, send gating and confirmation, and the live-session listing are reached through the agent contract instead of naming the Claude adapter directly.
The agent contract trait grows hook, dialog, readiness, send and listing methods; the Claude adapter implements them with its parse, screen-signature and ledger code unchanged in behaviour; Claude stays the only adapter.
The live-session listing is read through a neutral row type in place of the claude agents JSON row.
The census test's single allow-list names the Claude host half that stays where it is (verify, version gate, trust record, plugin marketplace, fake agent, tracing target list).
Re-measures the remaining session-path names of the Claude adapter, and re-reads the hook turn-end cause test whose order fork this chunk's phase decides.
@task_file n=1 path=crates/viola-agent/src/lib.rs mark=edits
what: the agent adapter contract, the one seam every agent-specific decision goes through — edits: the Agent trait (hook, dialog, readiness, send and listing methods), the neutral live-session row type
@task_file n=2 path=crates/viola-agent-claude/src/adapter.rs mark=edits
what: the Claude adapter behind the contract, the only adapter — edits: its implementation of the new hook, dialog, readiness, send and listing methods
@task_file n=3 path=src/cmd/hook.rs mark=edits
what: the viola hook verb, the hook event and dialog calls that parse Claude's hook payloads into normalised event kinds — edits: the hook payload parse and event dispatch
@task_file n=4 path=src/run/dialog.rs mark=edits
what: the dialog pending and answer path — edits: the dialog hold, the dialog mapping and the answer body
@task_file n=5 path=src/run/gate.rs mark=edits
what: send gating, the pre-send readiness predicate and the local-command list — edits: the readiness predicate, the local-command list
@task_file n=6 path=src/run/send.rs mark=edits
what: the confirmed send and its delivery confirmation — edits: the delivery confirmation and its post-conditions
@task_file n=7 path=src/run/send/slot.rs mark=edits
what: the send slot of the confirmed send path
@task_file n=8 path=src/run/send/classify.rs mark=edits
what: the send classifier of the confirmed send path
@task_file n=9 path=src/run/send/echo.rs mark=edits
what: the send echo readback of the confirmed send path
@task_file n=10 path=src/run/send/test_support.rs mark=edits
what: the send path's test support
@task_file n=11 path=src/run/agents.rs mark=edits
what: the live-session listing read of claude agents — edits: the listing read and its row type
@task_file n=12 path=src/cmd/list.rs mark=edits
what: the viola list verb's read of live sessions — edits: the live-session listing read
@task_file n=13 path=src/cmd/run.rs mark=edits
what: the viola run session path, its remaining names of the Claude adapter
@task_file n=14 path=tests/contract_agent_seam.rs mark=edits
what: the census test of the adapter seam — edits: its allow-list constant
@task_file n=15 path=tests/hook_events.rs mark=re-reads
what: the hook turn-end cause test, each cli error word's cause named in order
@task_item n=1 part=needs
Restructure invariant: the hook parse to event kinds, the dialog hold, mapping and answer body, the send readiness predicate and local-command list, the delivery confirmation and its post-conditions, and the live-session listing move behind the contract and do for claude sessions exactly what they did; the whole existing suite holds them green with no expectation edited, and a test whose place or expectation must move is named in the P3 block.
@task_item n=2 part=needs
Screen signatures and ledger rows stay compiled in the Claude adapter: the contract carries compiled shapes, never screen-content parsing beyond the adapter's signatures.
@task_item n=3 part=needs
The neutral live-session row type replaces the claude agents JSON row: the listing read through it still fails open when the claude agents read fails, and the board's live and unwrapped rows read from it unchanged.
@task_item n=4 part=needs
The hook turn-end cause fork: either the hook waits for the event append (a product behaviour change, naming the master rows and the latency bound it reaches, a bound that must fall on the driver and never on the human) or the test reads a set (an existing expectation moves, naming the order promise a master row makes, if any); a row promising ordered events makes it the operator's fork.
@task_item n=5 part=needs
The hook event and dialog calls keep their refusals (socket directory failure, strict-modes failure, server not the recorded wrapper) before any frame or write, now reached with the parse behind the contract.
@task_item n=6 part=needs
The dialog hold reached through the contract still bounds the driver only, from config dialog_hold_s, and its expiry still writes the dialog-expired event line.
@task_item n=7 part=needs
Send gating through the contract keeps the send refused while the human types and its input-not-ready and no-prompt-submitted refusals, with human keystrokes never blocked.
@task_item n=8 part=needs
Any error type the contract's new methods add carries a thiserror message that interpolates nothing and has a writer and a witness, its code word kebab-case beside a plain word.
@task_item n=9 part=needs
The internal contract and adapter crates are not assertable as a11y surfaces: the proof of the moved units stays the existing CLI and boundary tests, which keep their fixed strings pinned by literal.
@task_item n=10 part=needs
No live start: no real claude, no live arm of a script, no window; live readings never gate the proof.
@task_item n=11 part=needs
The census test's allow-list is the single named boundary for what outside the adapters may still name a Claude behaviour, read on the provisional reading of OF-1; v3-01 is claimed only if it holds there, with what it would not hold on the strict reading stated.
@task_standing n=1
convention: every new test runs inside the existing test suites and its failures are nextest failures; no separate driver or suite
home: bootstrap-phases-derive-for-route-setup-project
@task_standing n=2
convention: the CI test gate allows no skips and the gate requires coverage and doctest
home: 1-a11y-scope-summary · ci-integration
@task_standing n=3
convention: zero flakiness, no retries; a gate breach fails the build
home: 10-slo-invariants-a11y-budgets
@task_item n=1 part=not_needed
The viola revive refusals, revive --list and revive --json outputs: the chunk does not touch revive or start refusals.
@task_item n=2 part=not_needed
viola link and unlink, viola switch, viola up and viola open outputs and their time bounds: out of this chunk's session path.
@task_item n=3 part=not_needed
viola verify output, its step line and interrupted pair: the Claude host half stays where it is, unchanged.
@task_item n=4 part=not_needed
viola plugin install outputs and the viola --help rows: no verb or help row changes.
@task_item n=5 part=not_needed
MCP server frame tools and frame verb refusals: MCP moved behind the seam in Part 1; this chunk adds no frame tool.
@task_item n=6 part=not_needed
Manual screen-reader and keyboard passes and their test setups, screen-reader targets: no new output surface to read.
@task_item n=7 part=not_needed
The fleet console's keyboard reach, key labels, gutter selection and editing line: the console is not touched.
@task_item n=8 part=not_needed
Log identity tags and the compositor read and window-step bounds: no log line or window step is added.
@task_item n=9 part=not_needed
Absences of i18n, touch, web or graphical frontend and rendered page, and the WCAG and structured-violation sections: no web surface exists.
@task_item n=10 part=not_needed
The --agent selection, launch profiles, adapter diagnostics words and a second adapter: later entries.
