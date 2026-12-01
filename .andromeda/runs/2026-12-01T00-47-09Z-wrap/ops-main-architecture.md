@row_retire n=1 row=decision/claude-first-no-adapter-trait seen=8 heir=decision/claude-first-behind-adapter-contract detector=D-arch-decisions
why: An adapter contract now stands with Claude its one adapter, so a decision named for having no adapter trait no longer holds; its rule and its named exceptions pass whole to the heir.
basis: fct-yzmiiuaz, fct-u2ukdb3k
because: The chunk extracted the agent adapter contract with Claude as its only adapter (v3-01, the route the operator approved), so the no-adapter-trait decision is retired by its heir, which keeps the Claude-only rule and every named exception.
@row_add n=1 row=decision/claude-first-behind-adapter-contract area=established-decisions detector=D-arch-decisions
name: Claude-first, behind one agent adapter contract
rule: All Claude-specific logic (hook JSON parsing, dialog answer mapping, the identity strip, child program resolution, the Claude half of the CLI version gate) lives only in `viola-agent-claude`, which stays pure and is the one adapter of the agent contract; other layers speak normalised events.
why: The contract is drawn from the one built adapter; a second agent arrives as another adapter of it (v3-01).
guard: claude_adapter_answers_as_its_literals
except: Test-only rig seeds private config;UserPromptSubmit/StopFailure key names,source word,error word 13|other,2 lengths,cachedChromeExtensionInstalled name;VH key names,needle;fake agent/rig trust records
basis: fct-yzmiiuaz, fct-o6hq7sno
because: The chunk put agent behaviour behind one adapter contract with Claude its only adapter, the heir of the retired no-adapter-trait row; the contract's home crate is left unnamed here, since that is OF-3, the operator's own word owed.
@row_add n=2 row=name/crate/viola-agent area=occupied-resources detector=D-arch-resources
class: crate
name: viola-agent
basis: fct-yx6725bt
because: A new workspace member crate viola-agent landed and is registered nowhere in the occupied names; PROVISIONAL on the delegate's word (OF-3, viola-overseer 2026-12-01), the operator's own word owed on where the contract lives.
@row_add n=3 row=decision/agent-contract-crate-direction area=crate-dependency-direction detector=D-arch-resources
name: viola-agent depends on viola-core alone among viola crates
rule: viola-agent, the agent adapter contract crate, is sync and std-only and depends only on viola-core and third-party crates; the root bin, viola-agent-claude and viola-mcp depend on it.
state: provisional
basis: fct-yx6725bt, fct-ov3pckxh
because: The new contract crate takes its own place in the crate dependency direction; it rests on the delegate's word alone (OF-3), so it lands provisional.
@row_set n=1 row=decision/thiserror-one-enum-per-crate cell=except seen=1 detector=none
value: Ratified: viola-pty's hand-written PtyError; viola-mcp ServeError beside McpError; viola-state StampsError beside StateError; PinError, StampsReadError, Refused; viola-agent-claude declares none.
basis: fct-yzmiiuaz, fct-u2ukdb3k
because: AgentError moved to viola-agent and viola-agent-claude only re-exports it, so this rule's exceptions name that crate, as the two other one-enum rows do.
