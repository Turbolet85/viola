//! The one place the root bin chooses an agent: every start-side decision about the agent a
//! session runs goes through [`adapter`]. Claude is the only adapter built; a closed kind enum and
//! its selection belong to «Agent selection and kind».

use viola_agent::Agent;

/// The agent adapter every start reaches through.
pub(crate) fn adapter() -> &'static dyn Agent {
    &viola_agent_claude::Claude
}
