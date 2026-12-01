@row_set n=1 row=decision/switch-refusal-order cell=state seen=4 detector=none
value: standing
basis: fct-xlngc7za, fct-wxc7zc2w
because: The operator's own recorded word on the switch refusal order lands at this wrap, so the decision is no longer applied ahead of its ratification and its provisional mark ends.
@row_add n=1 row=decision/agent-contract-shared-validators area=input-validation fact=F1 detector=D-security-input
name: Dialog and typed-text validators in the contract crate
rule: Dialog response parsing, the closed dialog kind and answer behaviour enums and the typed-text line-ending normalisation live in the agent contract crate viola-agent, and adapters re-export them rather than declare their own.
why: An exception to shared validators living in the core crate.
basis: fct-yzmiiuaz, fct-yx6725bt, fct-u2ukdb3k
because: The chunk moved the response parsing, the closed DialogKind, Permit and Verdict enums and typed_text into the new contract crate with the Claude adapter re-exporting them, an exception the core-crate validators row cannot take within its except bound.
@row_add n=2 row=decision/agent-adapter-in-process-only area=threat-model-summary fact=F2 detector=none
name: Agent adapter contract in-process only
rule: The agent adapter contract is in-process only, adding no IPC method, endpoint, socket, env var, CLI flag or output wording, and the binary reaches the agent through one adapter handle.
basis: fct-yzmiiuaz, fct-u2fxk2od
because: The chunk put the agent behind an in-process trait with one adapter handle and no new external surface, which the threat model must hold so a later adapter widens no boundary unnoticed.
