@row_set n=1 row=decision/claude-env-strip cell=rule seen=1 fact=F1 detector=none
value: Every adapter's child loses every inherited CLAUDE* name, matched exactly; the persistent set kept in the claude_env_keep config key is kept for a claude child alone.
basis: fct-ze4ridjy (`child_strip`: the adapter's own strip joined with the floor, `keeps` true for `claude` alone); fct-rd2looei; fct-yhrpd2at (obs-plan `decision/claude-env-strip` stale)
because: The child env strip is now two tiers, the CLAUDE* floor for every adapter's child and the claude_env_keep list honoured for a claude child only, so a row keeping the keep list for any child no longer holds.
@row_add n=1 row=decision/no-flags-adapter-refused-internal-error area=error-capture-reporting fact=F2 detector=none
name: No-flags adapter refused as an internal error
rule: A start whose adapter declares no model or effort launch flags is refused with the existing internal-error before any snapshot, child or bind, and a switch to such an adapter answers -32603 before its flight guard.
why: Only the claude kind exists and it declares its flags; the launch line of an adapter that declares none is not yet decided.
basis: fct-ze4ridjy (the start refuses `internal-error` right after program resolution; the switch answers `-32603` before the flight guard); fct-nwgu2wdk; fct-y5sj3vjm
because: The chunk adds a refusal arm for an adapter declaring no launch flags, carried on the existing internal-error and -32603 codes, and no row of error capture says how that case ends.
