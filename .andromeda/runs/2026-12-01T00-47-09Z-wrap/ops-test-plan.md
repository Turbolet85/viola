@row_add n=1 row=decision/claude-adapter-namers-census area=integration-test-strategy fact=F1 detector=none
name: Census of the files naming the Claude adapter
rule: Outside the Claude adapter crate and the E2E crate, only an allow-listed set of files may name the Claude adapter; a census walks the product sources and fails on an unlisted namer or a stale entry.
guard: only_the_named_files_name_the_claude_adapter
basis: fct-pvknnw7g, fct-o5qtvlad
because: The chunk puts the Claude adapter behind the agent contract and holds that seam by an integration census, a test-strategy decision no test-plan row states.
@row_add n=2 row=decision/mcp-depends-on-agent-contract area=integration-test-strategy fact=F2 detector=none
name: MCP server depends on the agent contract only
rule: The MCP server's normal dependency graph holds no edge to the Claude adapter crate, only to the agent contract crate, and an integration test asserts it.
guard: the_mcp_server_depends_on_the_contract_not_the_claude_adapter
basis: fct-yx6725bt, fct-o5gfnafh
because: The chunk replaces the MCP server's edge to the Claude adapter by the contract crate and guards the direction with an integration test that no test-plan row names.
@row_add n=3 row=decision/claude-adapter-literal-oracle area=unit-test-strategy fact=F3 detector=none
name: Claude adapter answers pinned by a literal oracle
rule: The Claude adapter's answers to the agent contract (program, flags, argv, strip, plugin files, default pair, effort and session-id checks) are pinned by a unit test against the adapter's own literals.
guard: claude_adapter_answers_as_its_literals
basis: fct-o6hq7sno, fct-yx42yjr5
because: The chunk adds the agent contract with the Claude adapter as its one implementation and holds its answers by a literal-oracle unit test, which no unit-strategy row states.
