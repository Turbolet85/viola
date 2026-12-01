@row_set n=1 row=decision/open-closed-argument-allowlist cell=rule seen=2 detector=D-security-input
value: viola open takes only the name and the flags --parent, --role overseer|builder|worker, --cwd, --workspace, --model, --effort, --agent claude and --json, and the one word claude after the dashes; any other word, or a parent equal to the name, is exit 2 before any home read, log, pin or spawn.
basis: fct-ysitfoto
because: viola open now takes an optional --agent from the closed set holding claude, so the closed argument allowlist must name it.
@row_set n=2 row=decision/cli-input-trust-boundary cell=rule seen=2 detector=D-security-input
value: CLI arguments, flags and environment are trusted as same-user invocation and checked by clap parsing, the ViolaName nutype, the closed model-word, effort-word and agent-kind checks and tolerant config.json parsing.
basis: fct-ysitfoto
because: run, open and hook now check --agent through the closed agent kind, a check the trust boundary's list of CLI checks must include.
@row_set n=3 row=decision/hook-unknown-event-silent-exit cell=rule seen=3 fact=F2 detector=D-security-input
value: The hook event argument maps into a closed set of ten events and no other word; an unknown event, an --agent word outside the closed agent set, any other usage error or an absent or invalid VIOLA_NAME exits 0 with nothing read or written anywhere.
basis: fct-ysitfoto
because: viola hook now takes --agent, and a word outside the set is an unparsed call that exits 0 with empty streams and no line, which the silent-exit rule must name.
@row_set n=4 row=decision/agent-contract-shared-validators cell=rule seen=1 detector=D-security-input
value: Dialog response parsing, the closed dialog kind, answer behaviour and agent kind enums and the typed-text line-ending normalisation live in the agent contract crate viola-agent, and adapters re-export them rather than declare their own.
basis: fct-ysitfoto
because: the closed agent kind with its word check and its reading of a recorded kind now lives in viola-agent beside the other contract validators.
@row_add n=1 row=decision/agent-flag-closed-set area=input-validation fact=F1 detector=D-security-input
name: Agent flag from a closed set
rule: viola run, viola open and viola hook take --agent only from a closed set holding the one word claude, checked by one shared value parser before any home read, log, pin, spawn or frame; run and hook default to claude, and run and open refuse any other word with exit 2.
basis: fct-ysitfoto
because: the chunk adds --agent as a new external-input surface on three verbs, validated as a closed enum by one shared parser, and no row holds it.
@row_add n=2 row=decision/recorded-agent-kind-re-parsed area=input-validation fact=F5 detector=D-security-input
name: Recorded agent kind re-parsed on read
rule: A recorded agent kind is read back through the closed agent kind, an absent kind reading claude; the replay keeps a logged kind only when it is a string, and a switch carries an unrecognised recorded word as recorded, which selects no adapter.
basis: fct-ysitfoto
because: the snapshot and the launch line gain a deserialized agent field, and its validation on read is a closed-enum rule no row states.
@row_add n=3 row=decision/agent-kind-authenticates-nothing area=authentication-authorization fact=F3 detector=D-security-auth
name: Recorded agent kind authenticates nothing
rule: The recorded agent kind is a self-recorded word in the snapshot and the event log, re-parsed through the closed kind on read; it authenticates nothing, grants no access and gates no frame.
basis: fct-ysitfoto
because: the chunk records a new self-reported word beside the launch pair, and the master must say it carries no identity as it says of the pair.
@row_add n=4 row=decision/agent-kind-kept-to-snapshot-and-event-log area=data-protection fact=F4 detector=none
name: Agent kind kept to the snapshot and the event log
rule: An instance's agent kind is kept only in the snapshot's launch member and the events log's launch lines; no reader shows it, and viola list, list --json, the MCP list item and the switch reply carry no kind.
basis: fct-xncztw4k
because: the kind is a new recorded field whose keeping and exposure the launch-pair row cannot take within its bound, so it stands as a row of its own.
