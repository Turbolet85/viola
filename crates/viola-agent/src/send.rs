//! The send side of the contract: what confirms a local command's delivery.

/// What confirms that a local command was delivered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PostCondition {
    /// A session start with cause `clear` and a new session id.
    NewSession,
    /// A session start with cause `compact` and the session's own id.
    CompactedSession,
    /// One more echo tag in the session's transcript after the send's own pre-paste end.
    CommandStdout,
}
