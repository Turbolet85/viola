@row_add n=1 row=decision/viola-agent-emits-no-telemetry area=1-obs-scope-summary fact=F1 detector=D-obs-instrumentation
name: viola-agent emits no telemetry
rule: The viola-agent crate, the sync and Tokio-free agent adapter contract, emits no log line and no span and has no log target of its own.
why: A pure contract crate with no external input.
basis: fct-u2fxk2od, fct-yx6725bt
because: The chunk adds the viola-agent crate with instrumentation n/a and the log targets unchanged, so the obs scope must say this new crate emits nothing, as it says for viola-core.
@row_add n=2 row=decision/agent-reached-through-adapter-contract area=1-obs-scope-summary fact=F2 detector=none
name: Agent reached only through the adapter contract
rule: The root binary and the MCP server reach the wrapped agent only through the viola-agent adapter contract; the Claude adapter is its only implementation, and only an allow-listed set of files names it.
guard: only_the_named_files_name_the_claude_adapter; the_mcp_server_depends_on_the_contract_not_the_claude_adapter
basis: fct-yzmiiuaz, fct-yx6725bt, fct-o5qtvlad, fct-o5gfnafh
because: The chunk puts one adapter contract between the product and the Claude adapter and drops the MCP server's edge to the Claude adapter, a boundary no standing row of the scope summary states.
