//! The one place the root bin chooses an agent: every decision about the agent a session runs goes
//! through the adapter of its kind, [`adapter_of`]; [`adapter`] is the default kind's. Claude is
//! the only adapter built.

use viola_agent::{Agent, AgentKind};

/// The adapter a start reaches through when it names no agent.
pub(crate) fn adapter() -> &'static dyn Agent {
    adapter_of(AgentKind::Claude)
}

/// The adapter of `kind`: the one selection point.
pub(crate) fn adapter_of(kind: AgentKind) -> &'static dyn Agent {
    match kind {
        AgentKind::Claude => &viola_agent_claude::Claude,
    }
}

/// `--agent`'s value parser: a word of the closed set, else clap's usage refusal.
pub(crate) fn parse_agent(word: &str) -> Result<AgentKind, String> {
    AgentKind::from_word(word).ok_or_else(|| "an agent is one of claude".to_owned())
}
