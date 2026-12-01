//! The agent's own list of its live sessions, as the contract carries it: each session's pid, id
//! and status, and why a read gave no list.

/// A listed session's state, closed: anything the agent says but idle or busy is unknown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveStatus {
    Idle,
    Busy,
    Unknown,
}

/// One listed session. Its id is content, never a command, a path or a `ViolaName`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveSession {
    pub pid: Option<u32>,
    pub session_id: String,
    pub status: LiveStatus,
}

/// A parsed list: the sessions, the elements stepped over and the unknown keys tolerated.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LiveList {
    pub rows: Vec<LiveSession>,
    pub skipped: u64,
    pub tolerated: u64,
}

/// Why a read gave no list; each word is a closed `parse-rejected` `detail`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveFailure {
    Oversize,
    Malformed,
}

impl LiveFailure {
    pub const fn detail(self) -> &'static str {
        match self {
            Self::Oversize => "oversize",
            Self::Malformed => "malformed",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::oversize(LiveFailure::Oversize, "oversize")]
    #[case::malformed(LiveFailure::Malformed, "malformed")]
    fn live_failure_detail_is_its_closed_word(#[case] failure: LiveFailure, #[case] word: &str) {
        assert_eq!(failure.detail(), word);
    }
}
