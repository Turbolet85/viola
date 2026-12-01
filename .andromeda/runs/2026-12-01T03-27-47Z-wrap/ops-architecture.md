@row_add n=1 row=decision/session-paths-through-agent-contract area=established-decisions fact=F1 detector=D-arch-decisions
name: Session paths reach the adapter only through the contract
rule: The root bin's session paths (hook intake, dialog, readiness gate, send classification, echo and confirmation window, live listing) reach the Claude adapter only through the agent contract; only the root's Claude host half names the adapter crate.
guard: only_the_named_files_name_the_claude_adapter
except: The Claude host half: agent selection, verify, the version gate, auto-verify, the trust record, the marketplace, the fake agent, the tracing targets and the hook capture arm.
state: provisional
basis: fct-g2pxjnn4
because: The chunk moved every session path of the root onto the agent contract and narrowed the adapter census to the host half, a boundary the standing adapter-contract row cannot carry within its bound.
@row_add n=2 row=decision/live-failure-plain-closed-enum area=conventions fact=F2 detector=none
name: Live-listing failure as a plain closed enum
rule: The agent contract's live-listing failure is a plain closed enum outside the contract's one error enum, with no thiserror, its detail one of the closed words oversize and malformed.
state: provisional
basis: fct-zgdxnhyk
because: The chunk adds the contract's live-listing failure beside its one error enum as a plain enum with closed detail words, a convention no standing row states.
