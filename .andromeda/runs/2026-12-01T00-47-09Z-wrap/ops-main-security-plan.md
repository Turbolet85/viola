@row_add n=1 row=decision/agent-contract-shared-validators area=input-validation detector=D-security-input
name: Dialog and typed-text validators in the contract crate
rule: Dialog response parsing, the closed dialog kind and answer behaviour enums and the typed-text line-ending normalisation live in the agent contract crate viola-agent, and adapters re-export them rather than declare their own.
why: An exception to shared validators living in the core crate.
state: provisional
basis: fct-yzmiiuaz, fct-yx6725bt, fct-u2ukdb3k
because: The chunk moved the response parsing, the closed DialogKind, Permit and Verdict enums and typed_text into the new contract crate, re-exported by the Claude adapter; the contract's home rests on the delegate's word alone (OF-3), so it lands provisional.
