@row_set n=1 row=decision/sync-crates-tokio-free cell=rule seen=1 detector=none
value: Tokio is banned anywhere, direct or transitive, in the normal dependency graph of viola-core, viola-pty, viola-state, viola-agent-claude, viola-hyprland and viola-agent, checked once per crate as the sole root.
basis: fct-xmee6i3g, fct-xlngc7za
because: The sync-crate list now holds viola-agent beside viola-hyprland, so the rule's own list of banned roots must name both.
@row_set n=2 row=decision/fake-agent-feature-on-named-members cell=rule seen=1 detector=none
value: The sync crates viola-pty, viola-agent, viola-agent-claude and viola-state, and viola-mcp and viola-e2e, each declare a code-free fake-agent feature, so a package-scoped fake-agent build of any of them resolves.
basis: fct-yx6725bt
because: The new crate viola-agent declares a code-free fake-agent feature, so the rule's list of members carrying it must name it.
@row_set n=3 row=decision/mcp-dependencies cell=rule seen=1 fact=F4 detector=none
value: viola-mcp depends on viola-channel with its tokio feature, on tokio and on the agent contract crate viola-agent, has no normal dependency on the Claude adapter crate viola-agent-claude, and takes no serde.
basis: fct-yx6725bt, fct-o5gfnafh
because: viola-mcp dropped its normal edge to viola-agent-claude and took viola-agent, so the row stating its dependencies must say so.
@row_set n=4 row=decision/one-error-enum-per-crate cell=except seen=1 detector=none
value: Ratified exceptions: `ServeError` beside `McpError`, `StampsError` beside `StateError`, `PinError`, `StampsReadError` and `Refused`. `viola-agent-claude` declares none of its own.
basis: fct-yzmiiuaz, fct-u2ukdb3k
because: AgentError moved to viola-agent and viola-agent-claude now only re-exports it, so the one-enum-per-crate rule gains that crate as an exception.
@row_set n=5 row=decision/thiserror-per-crate-anyhow-in-bin cell=except seen=1 detector=none
value: Ratified: `viola-pty`'s hand-written `PtyError`; `viola-mcp`'s `ServeError`; `viola-state`'s `StampsError`, `PinError`, `StampsReadError` and `Refused`. `viola-agent-claude` declares none of its own.
basis: fct-yzmiiuaz, fct-u2ukdb3k
because: AgentError moved to viola-agent and viola-agent-claude now only re-exports it, so the one-enum-per-crate rule gains that crate as an exception.
@row_retire n=1 row=decision/claude-first-no-adapter-trait seen=8 heir=decision/agent-adapter-contract detector=D-arch-decisions
why: An adapter trait now stands in viola-agent with Claude its one implementation, so a decision named for having no adapter trait no longer holds.
basis: fct-yzmiiuaz, fct-yx6725bt, fct-u2ukdb3k
because: The chunk extracted the trait Agent into the new contract crate, contradicting the locked no-adapter-trait decision, which the plan's expected amendment retires on v3-01.
@row_add n=1 row=name/crate/viola-agent area=occupied-resources fact=F1 detector=D-arch-resources
class: crate
name: viola-agent
basis: fct-yx6725bt
because: A new workspace member crate viola-agent landed and is registered nowhere in the occupied names.
@row_add n=2 row=decision/agent-adapter-contract area=established-decisions fact=F2 detector=D-arch-decisions
name: One agent adapter contract, Claude the only adapter
rule: Agent behaviour sits behind one adapter contract, the trait Agent in viola-agent, held as a static trait object; Claude is the only adapter, and the root bin reaches it only through one adapter handle.
guard: claude_adapter_answers_as_its_literals
basis: fct-yzmiiuaz, fct-o6hq7sno
because: The chunk put agent behaviour behind the trait Agent with one Claude implementation and one root-bin handle, the decision that replaces the retired no-adapter-trait row.
@row_add n=3 row=decision/agent-contract-crate-direction area=crate-dependency-direction fact=F3 detector=D-arch-resources
name: viola-agent depends on viola-core alone among viola crates
rule: viola-agent, the agent adapter contract crate, is sync and std-only and depends only on viola-core and third-party crates; the root bin, viola-agent-claude and viola-mcp depend on it.
basis: fct-yx6725bt, fct-ov3pckxh
because: The new contract crate brings its own place in the crate dependency direction, which no standing row states.
@row_add n=4 row=decision/claude-adapter-namers-allow-list area=conventions fact=F5 detector=none
name: Named allow-list of Claude adapter namers
rule: Only a named allow-list of files outside the Claude adapter crate and the e2e crate may name the Claude adapter crate; any other namer is fixed, never listed.
guard: only_the_named_files_name_the_claude_adapter
basis: fct-yzmiiuaz, fct-seafaqi2, fct-o5qtvlad
because: The chunk set a census that holds who may name the Claude adapter crate, a convention future work must respect and no row states.
@row_add n=5 row=decision/agent-neutral-types-in-contract area=crate-dependency-direction fact=F6 detector=none
name: Agent-neutral types live in the contract crate
rule: The agent-neutral types (strip plan, agent error, search, dialog kinds, permit and plan verdicts, the answer response, typed text) live in viola-agent; viola-agent-claude re-exports them at their old paths and declares no error enum of its own.
basis: fct-yzmiiuaz, fct-txy7enbg, fct-u2ukdb3k
because: The chunk moved the agent-neutral types and AgentError into viola-agent, and the error-enum row whose exception cell is full cannot carry it.
