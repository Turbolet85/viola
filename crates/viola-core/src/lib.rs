use std::time::{Duration, Instant};

use nutype::nutype;

pub mod obs;

pub const SERVICE_NAME: &str = "viola";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The byte cap on every external reader (`Read::take`) and on a channel frame.
pub const MAX_FRAME: u64 = 16 * 1024 * 1024;

/// The bound every spine hook process meets, read by the perf gate (test-plan §10 Spine deadline).
pub const SPINE_DEADLINE: Duration = Duration::from_secs(1);

/// How long the wrapper holds a pending dialog for a driver's answer when `config.json` names no
/// `dialog_hold_s`, before it leaves the dialog to the human (architecture [Hook Contract]).
/// PROVISIONAL.
pub const DIALOG_HOLD_DEFAULT: Duration = Duration::from_secs(60);

/// The shortest hold `config.json`'s `dialog_hold_s` may set. PROVISIONAL.
pub const DIALOG_HOLD_MIN: Duration = Duration::from_secs(60);

/// The longest hold any `dialog_hold_s` sets: the hook's own bound and the embedded `hooks.json`
/// dialog `timeout` exceed it, so viola, never Claude Code, ends the wait (architecture [Hook
/// Contract]). Measured live at the ceiling itself: a wrapper expiry after 3 600 013 ms on claude
/// 2.1.325, the hook still waiting.
pub const DIALOG_HOLD_MAX: Duration = Duration::from_secs(3600);

/// The injected time source: sync code takes its instants from here, so a test drives time
/// without the wall clock (test-plan §8 Time).
pub trait Clock: Send + Sync {
    fn now(&self) -> Instant;
}

/// The production clock.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Instant {
        Instant::now()
    }
}

/// An instance name: ASCII `[a-z0-9-]`, 1–32 characters, starting with a letter
/// (architecture §Conventions). The only way to build one is `ViolaName::try_new`,
/// so a name that reaches a path join has passed this check.
#[nutype(
    validate(predicate = is_valid_name),
    derive(Debug, Clone, PartialEq, Eq, AsRef, Display)
)]
pub struct ViolaName(String);

/// The closed set of normalised `events.ndjson` kinds; a kind is added here only, never under a
/// Claude-specific name (architecture §Standard Contracts).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    SessionStart,
    PromptSubmitted,
    TurnEnded,
    SessionEnd,
    Activity,
    Wheel,
    SendIssued,
    SendConfirmed,
    SendRefused,
    Question,
    Permission,
    Plan,
    Link,
    Unlink,
    DialogExpired,
    Lineage,
    Launch,
    Window,
    ChildExited,
}

impl EventKind {
    /// Every kind, in declaration order.
    pub const ALL: [Self; 19] = [
        Self::SessionStart,
        Self::PromptSubmitted,
        Self::TurnEnded,
        Self::SessionEnd,
        Self::Activity,
        Self::Wheel,
        Self::SendIssued,
        Self::SendConfirmed,
        Self::SendRefused,
        Self::Question,
        Self::Permission,
        Self::Plan,
        Self::Link,
        Self::Unlink,
        Self::DialogExpired,
        Self::Lineage,
        Self::Launch,
        Self::Window,
        Self::ChildExited,
    ];

    /// The kinds that end a `wait` (architecture §Standard Contracts); every other kind is
    /// log-only.
    pub const WAIT_WAKE: [Self; 6] = [
        Self::TurnEnded,
        Self::Question,
        Self::Permission,
        Self::Plan,
        Self::SessionEnd,
        Self::DialogExpired,
    ];

    /// The kind `name` spells in kebab case; `None` for any other text.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == name)
    }

    /// The keys the kind's `data` may carry (architecture §Standard Contracts, Event `data` per
    /// kind); a reader counts any other key as unknown.
    pub const fn data_keys(self) -> &'static [&'static str] {
        match self {
            Self::SessionStart => &["cause", "agent_session_id"],
            Self::PromptSubmitted => &["text", "origin"],
            Self::TurnEnded => &[
                "last_assistant_message",
                "background_tasks",
                "scheduled_wakes",
                "cause",
            ],
            Self::SessionEnd => &[],
            Self::Activity => &["tool"],
            Self::Wheel => &["holder", "cause"],
            Self::SendIssued => &["cursor", "from"],
            Self::SendConfirmed => &["cursor", "confirmed"],
            Self::SendRefused => &["refusal", "detail", "cursor"],
            Self::Question => &["dialog_id", "questions"],
            Self::Permission => &["dialog_id", "tool", "input"],
            Self::Plan => &["dialog_id", "plan"],
            Self::Link | Self::Unlink => &["driver", "driven"],
            Self::DialogExpired => &["dialog_id", "dialog_kind"],
            Self::Lineage => &["parent", "role"],
            Self::Launch => &["model", "effort", "agent"],
            Self::Window => &["address", "workspace", "placement", "origin"],
            Self::ChildExited => &[],
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SessionStart => "session-start",
            Self::PromptSubmitted => "prompt-submitted",
            Self::TurnEnded => "turn-ended",
            Self::SessionEnd => "session-end",
            Self::Activity => "activity",
            Self::Wheel => "wheel",
            Self::SendIssued => "send-issued",
            Self::SendConfirmed => "send-confirmed",
            Self::SendRefused => "send-refused",
            Self::Question => "question",
            Self::Permission => "permission",
            Self::Plan => "plan",
            Self::Link => "link",
            Self::Unlink => "unlink",
            Self::DialogExpired => "dialog-expired",
            Self::Lineage => "lineage",
            Self::Launch => "launch",
            Self::Window => "window",
            Self::ChildExited => "child-exited",
        }
    }
}

/// The closed `placement` words of a `window` line: how the wrapper's window step ended. The
/// last five are the compositor seam's own error words.
pub const PLACEMENT_WORDS: [&str; 8] = [
    "placed",
    "unplaced",
    "window-unseen",
    "unsupported",
    "unreachable",
    "oversize",
    "malformed",
    "refused",
];

/// The closed `origin` words of a `window` line: who asked for the window, self-reported on the
/// started wrapper's argv; it authenticates nothing.
pub const ORIGIN_WORDS: [&str; 2] = ["cli", "agent"];

/// Why a request was refused: a normal outcome, never a protocol fault (architecture §Conventions).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RefusalReason {
    HumanTyping,
    UnverifiedCli,
    NotDelivered,
    #[serde(other)]
    Unknown,
}

impl RefusalReason {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::HumanTyping => "human-typing",
            Self::UnverifiedCli => "unverified-cli",
            Self::NotDelivered => "not-delivered",
            Self::Unknown => "unknown",
        }
    }
}

/// Why an instance is unreachable: the `detail` of exit 21's document and of MCP's
/// `instance-unreachable` result, never a new exit or `RefusalReason` (architecture §Conventions).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnreachableCause {
    StrictModes,
    InstanceDead,
    UnwrappedName,
    EndpointLost,
    ServerVerify,
    SocketDir,
    /// The MCP client's own call deadline passed before the frame's reply; written by the MCP
    /// frame tools alone, never by a CLI path.
    CallDeadline,
}

impl UnreachableCause {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::StrictModes => "strict-modes-failed",
            Self::InstanceDead => "instance-dead",
            Self::UnwrappedName => "unwrapped-name",
            Self::EndpointLost => "endpoint-lost",
            Self::ServerVerify => "server-verify-failed",
            Self::SocketDir => "socket-dir-refused",
            Self::CallDeadline => "call-deadline",
        }
    }
}

/// Why a turn ended other than ordinarily: the `cause` of a `turn-ended` line, absent on an
/// ordinary end (architecture §Standard Contracts). The words carry no Claude-specific name;
/// `api-error` is the cause of an unknown or unmapped error. A new member is an additive change
/// under the same key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnEndCause {
    RateLimited,
    Overloaded,
    AuthFailed,
    Billing,
    InvalidRequest,
    ModelNotFound,
    ServerError,
    OutputLimit,
    ApiError,
}

impl TurnEndCause {
    /// Every cause, in declaration order.
    pub const ALL: [Self; 9] = [
        Self::RateLimited,
        Self::Overloaded,
        Self::AuthFailed,
        Self::Billing,
        Self::InvalidRequest,
        Self::ModelNotFound,
        Self::ServerError,
        Self::OutputLimit,
        Self::ApiError,
    ];

    /// The cause `name` spells; `None` for any other text.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|cause| cause.as_str() == name)
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RateLimited => "rate-limited",
            Self::Overloaded => "overloaded",
            Self::AuthFailed => "auth-failed",
            Self::Billing => "billing",
            Self::InvalidRequest => "invalid-request",
            Self::ModelNotFound => "model-not-found",
            Self::ServerError => "server-error",
            Self::OutputLimit => "output-limit",
            Self::ApiError => "api-error",
        }
    }
}

/// The closed `not-delivered` details of a `send`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NotDelivered {
    InputNotReady,
    NoPromptSubmitted,
    TurnRunning,
    UnknownDialog,
    ControlCharacter,
    EmptyText,
    PasteCut,
}

impl NotDelivered {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InputNotReady => "input-not-ready",
            Self::NoPromptSubmitted => "no-prompt-submitted",
            Self::TurnRunning => "turn-running",
            Self::UnknownDialog => "unknown-dialog",
            Self::ControlCharacter => "control-character",
            Self::EmptyText => "empty-text",
            Self::PasteCut => "paste-cut",
        }
    }
}

/// The closed `human-typing` details besides `null` (a human key took the wheel): the wheel was
/// taken by `viola pause`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HumanTyping {
    ManualPause,
}

impl HumanTyping {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ManualPause => "manual-pause",
        }
    }
}

/// How long the wrapper holds a dialog for a driver, in whole seconds from `DIALOG_HOLD_MIN` to
/// `DIALOG_HOLD_MAX` (architecture §Cross-cutting Patterns, Config management). The only way to
/// build one is `DialogHold::try_new`, so no value makes the hold zero or unbounded.
#[nutype(
    validate(greater_or_equal = 60, less_or_equal = 3600),
    derive(Debug, Clone, Copy, PartialEq, Eq)
)]
pub struct DialogHold(u16);

impl DialogHold {
    pub fn duration(self) -> Duration {
        Duration::from_secs(u64::from(self.into_inner()))
    }
}

impl Default for DialogHold {
    fn default() -> Self {
        u16::try_from(DIALOG_HOLD_DEFAULT.as_secs())
            .ok()
            .and_then(|secs| Self::try_new(secs).ok())
            .expect("the compiled default is a hold")
    }
}

/// Why the wheel holder last changed: the `cause` of a `wheel` event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WheelCause {
    Start,
    HumanInput,
    ManualPause,
    Release,
}

impl WheelCause {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::HumanInput => "human-input",
            Self::ManualPause => "manual-pause",
            Self::Release => "release",
        }
    }
}

/// Paste text admits LF, CR and TAB; every other C0, DEL and C1 is refused, never stripped
/// (security-plan §Input Validation, "Paste text").
pub fn validate_paste_text(text: &str) -> Result<(), NotDelivered> {
    if text.chars().any(is_refused_control) {
        Err(NotDelivered::ControlCharacter)
    } else {
        Ok(())
    }
}

fn is_refused_control(c: char) -> bool {
    match c {
        '\n' | '\r' | '\t' => false,
        '\u{0}'..='\u{1f}' | '\u{7f}'..='\u{9f}' => true,
        _ => false,
    }
}

/// A closed reason's or detail's shape: 1 to 64 characters of `[a-z0-9-]`, a letter first
/// (architecture §Conventions, Naming patterns). A reader screens what a peer sent with it, so no
/// path or free text reaches a machine reader's error body (security-plan §Error Handling).
pub fn is_code_word(word: &str) -> bool {
    let bytes = word.as_bytes();
    bytes.len() <= 64
        && bytes.first().is_some_and(u8::is_ascii_lowercase)
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
}

/// A model word's shape: 1 to 64 bytes, a lowercase letter first, then lowercase letters, digits,
/// `.`, `-`, `/` and `:` only, so an alias, a full model name or a provider-qualified one
/// (`ollama/qwen2.5:7b`) passes and no control byte or space reaches a child's arguments. The word
/// is handed as one argument and never read as a path.
pub fn is_model_word(word: &str) -> bool {
    let bytes = word.as_bytes();
    bytes.len() <= 64
        && bytes.first().is_some_and(u8::is_ascii_lowercase)
        && bytes.iter().copied().all(is_model_byte)
}

fn is_model_byte(b: u8) -> bool {
    b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'.' | b'-' | b'/' | b':')
}

fn is_valid_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    let Some(first) = bytes.first() else {
        return false;
    };
    bytes.len() <= 32
        && first.is_ascii_lowercase()
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use proptest::test_runner::FileFailurePersistence;

    fn valid(name: &str) -> bool {
        ViolaName::try_new(name.to_owned()).is_ok()
    }

    /// The literal oracle `^[a-z][a-z0-9-]{0,31}$`, written out independently of the product check.
    fn oracle(name: &str) -> bool {
        let mut chars = name.chars();
        let Some(first) = chars.next() else {
            return false;
        };
        name.chars().count() <= 32
            && first.is_ascii_lowercase()
            && chars.all(|c| matches!(c, 'a'..='z' | '0'..='9' | '-'))
    }

    fn config() -> ProptestConfig {
        ProptestConfig {
            cases: 512,
            failure_persistence: Some(Box::new(FileFailurePersistence::SourceParallel(
                "proptest-regressions",
            ))),
            ..ProptestConfig::default()
        }
    }

    proptest! {
        #![proptest_config(config())]

        #[test]
        fn viola_name_prop_agrees_with_the_oracle(
            name in prop_oneof!["(?s).{0,40}", "[a-zA-Z0-9_./ -]{0,40}"],
        ) {
            prop_assert_eq!(valid(&name), oracle(&name));
        }

        #[test]
        fn viola_name_prop_accepts_every_valid_shape(name in "[a-z][a-z0-9-]{0,31}") {
            prop_assert!(valid(&name));
        }

        #[test]
        fn viola_name_prop_rejects_hostile_neighbours(
            stem in "[a-z][a-z0-9-]{0,20}",
            bad in prop::sample::select(vec!["..", "/", "\\", "A", "_", ".", " ", "\u{0}", "\u{1b}", "\u{85}", "é"]),
        ) {
            let (before, after) = (stem.clone() + bad, bad.to_owned() + &stem);
            prop_assert!(!valid(&before));
            prop_assert!(!valid(&after));
        }

        #[test]
        fn viola_name_prop_rejects_over_32_chars(name in "[a-z][a-z0-9-]{32,40}") {
            prop_assert!(!valid(&name));
        }
    }

    #[test]
    fn viola_name_plain_words_accepted() {
        assert!(valid("builder"));
        assert!(valid("overseer"));
        assert!(valid("a"));
        assert!(valid("b2-x9"));
    }

    #[test]
    fn viola_name_empty_rejected() {
        assert!(!valid(""));
    }

    #[test]
    fn viola_name_length_boundary_holds() {
        assert!(valid(&"a".repeat(32)));
        assert!(!valid(&"a".repeat(33)));
    }

    #[test]
    fn viola_name_leading_non_letter_rejected() {
        assert!(!valid("1abc"));
        assert!(!valid("-abc"));
    }

    #[test]
    fn viola_name_outside_charset_rejected() {
        for bad in ["Builder", "a_b", "a/b", "..", "a.b", "a b", "é", "a\\b"] {
            assert!(!valid(bad), "{bad:?} must be rejected");
        }
    }

    #[test]
    fn viola_name_digits_and_hyphen_after_first_accepted() {
        assert!(valid("a1"));
        assert!(valid("a-"));
    }

    #[test]
    fn viola_name_displays_its_value() {
        let name = ViolaName::try_new("builder".to_owned()).expect("valid");
        assert_eq!(name.to_string(), "builder");
        assert_eq!(name.as_ref(), "builder");
    }

    #[test]
    fn max_frame_is_sixteen_mib() {
        assert_eq!(MAX_FRAME, 16_777_216);
    }

    #[test]
    fn spine_deadline_is_one_second() {
        assert_eq!(SPINE_DEADLINE.as_millis(), 1000);
    }

    #[test]
    fn dialog_hold_bounds_are_sixty_and_thirty_six_hundred_seconds() {
        assert_eq!(DIALOG_HOLD_DEFAULT.as_secs(), 60);
        assert_eq!(DIALOG_HOLD_MIN.as_secs(), 60);
        assert_eq!(DIALOG_HOLD_MAX.as_secs(), 3600);
        assert_eq!(DialogHold::default().duration().as_secs(), 60);
    }

    #[test]
    fn dialog_hold_takes_whole_seconds_from_sixty_to_thirty_six_hundred() {
        for ok in [60u16, 61, 3599, 3600] {
            let hold = DialogHold::try_new(ok).expect("in range");
            assert_eq!(hold.duration().as_secs(), u64::from(ok));
        }
        for bad in [0u16, 59, 3601, u16::MAX] {
            assert!(DialogHold::try_new(bad).is_err(), "{bad} must be rejected");
        }
    }

    #[test]
    fn system_clock_readings_never_go_backwards() {
        let first = SystemClock.now();
        let second = SystemClock.now();
        assert!(second >= first);
    }

    #[test]
    fn event_kind_as_str_is_kebab_case() {
        assert_eq!(EventKind::SessionStart.as_str(), "session-start");
        assert_eq!(EventKind::PromptSubmitted.as_str(), "prompt-submitted");
        assert_eq!(EventKind::TurnEnded.as_str(), "turn-ended");
        assert_eq!(EventKind::SessionEnd.as_str(), "session-end");
        assert_eq!(EventKind::Activity.as_str(), "activity");
        assert_eq!(EventKind::Wheel.as_str(), "wheel");
        assert_eq!(EventKind::SendIssued.as_str(), "send-issued");
        assert_eq!(EventKind::SendConfirmed.as_str(), "send-confirmed");
        assert_eq!(EventKind::SendRefused.as_str(), "send-refused");
        assert_eq!(EventKind::Question.as_str(), "question");
        assert_eq!(EventKind::Permission.as_str(), "permission");
        assert_eq!(EventKind::Plan.as_str(), "plan");
    }

    #[test]
    fn event_kind_wait_wake_is_the_six_driver_relevant_kinds() {
        let wake: Vec<&str> = EventKind::WAIT_WAKE.iter().map(|k| k.as_str()).collect();
        assert_eq!(
            wake,
            [
                "turn-ended",
                "question",
                "permission",
                "plan",
                "session-end",
                "dialog-expired"
            ]
        );
        assert!(!EventKind::WAIT_WAKE.contains(&EventKind::Lineage));
        assert!(!EventKind::WAIT_WAKE.contains(&EventKind::Launch));
        assert!(!EventKind::WAIT_WAKE.contains(&EventKind::Window));
        assert!(!EventKind::WAIT_WAKE.contains(&EventKind::ChildExited));
    }

    #[test]
    fn placement_and_origin_words_are_the_closed_lists() {
        assert_eq!(
            PLACEMENT_WORDS,
            [
                "placed",
                "unplaced",
                "window-unseen",
                "unsupported",
                "unreachable",
                "oversize",
                "malformed",
                "refused",
            ]
        );
        assert_eq!(ORIGIN_WORDS, ["cli", "agent"]);
        assert!(
            PLACEMENT_WORDS
                .iter()
                .chain(ORIGIN_WORDS.iter())
                .all(|w| is_code_word(w))
        );
    }

    /// Architecture's per-kind `data` list, written out as the oracle, in declaration order.
    const KIND_TABLE: [(EventKind, &str, &[&str]); 19] = [
        (
            EventKind::SessionStart,
            "session-start",
            &["cause", "agent_session_id"],
        ),
        (
            EventKind::PromptSubmitted,
            "prompt-submitted",
            &["text", "origin"],
        ),
        (
            EventKind::TurnEnded,
            "turn-ended",
            &[
                "last_assistant_message",
                "background_tasks",
                "scheduled_wakes",
                "cause",
            ],
        ),
        (EventKind::SessionEnd, "session-end", &[]),
        (EventKind::Activity, "activity", &["tool"]),
        (EventKind::Wheel, "wheel", &["holder", "cause"]),
        (EventKind::SendIssued, "send-issued", &["cursor", "from"]),
        (
            EventKind::SendConfirmed,
            "send-confirmed",
            &["cursor", "confirmed"],
        ),
        (
            EventKind::SendRefused,
            "send-refused",
            &["refusal", "detail", "cursor"],
        ),
        (EventKind::Question, "question", &["dialog_id", "questions"]),
        (
            EventKind::Permission,
            "permission",
            &["dialog_id", "tool", "input"],
        ),
        (EventKind::Plan, "plan", &["dialog_id", "plan"]),
        (EventKind::Link, "link", &["driver", "driven"]),
        (EventKind::Unlink, "unlink", &["driver", "driven"]),
        (
            EventKind::DialogExpired,
            "dialog-expired",
            &["dialog_id", "dialog_kind"],
        ),
        (EventKind::Lineage, "lineage", &["parent", "role"]),
        (EventKind::Launch, "launch", &["model", "effort", "agent"]),
        (
            EventKind::Window,
            "window",
            &["address", "workspace", "placement", "origin"],
        ),
        (EventKind::ChildExited, "child-exited", &[]),
    ];

    #[test]
    fn kind_table_every_name_parses_back_to_its_variant() {
        for (kind, name, _) in KIND_TABLE {
            assert_eq!(EventKind::from_name(name), Some(kind), "{name}");
        }
    }

    #[test]
    fn kind_table_a_text_that_is_no_kind_parses_to_nothing() {
        for text in [
            "",
            "Wheel",
            "wheel ",
            " wheel",
            "session_start",
            "plans",
            "pla",
        ] {
            assert_eq!(EventKind::from_name(text), None, "{text:?}");
        }
    }

    #[test]
    fn kind_table_all_is_the_nineteen_kinds_in_declaration_order() {
        let all: Vec<&str> = EventKind::ALL.iter().map(|k| k.as_str()).collect();
        assert_eq!(
            all,
            [
                "session-start",
                "prompt-submitted",
                "turn-ended",
                "session-end",
                "activity",
                "wheel",
                "send-issued",
                "send-confirmed",
                "send-refused",
                "question",
                "permission",
                "plan",
                "link",
                "unlink",
                "dialog-expired",
                "lineage",
                "launch",
                "window",
                "child-exited",
            ]
        );
    }

    #[test]
    fn model_word_takes_the_closed_shape() {
        let sixty_four = "m".repeat(64);
        let sixty_five = "m".repeat(65);
        let sixty_four_qualified = format!("o/{}:7b", "q".repeat(59));
        for (word, accepted) in [
            ("opus", true),
            ("claude-opus-5-5", true),
            ("claude-haiku-4.5", true),
            (sixty_four.as_str(), true),
            ("ollama/qwen2.5:7b", true),
            ("openrouter/anthropic/claude-sonnet-4", true),
            ("a/b", true),
            ("m:1", true),
            (sixty_four_qualified.as_str(), true),
            ("", false),
            (sixty_five.as_str(), false),
            ("Opus", false),
            ("Ollama/x", false),
            ("a_b", false),
            ("a@b", false),
            ("a b", false),
            ("a\tb", false),
            ("a\u{7}b", false),
            ("a\u{7f}", false),
            ("9x", false),
            ("-x", false),
            ("/x", false),
            (":x", false),
        ] {
            assert_eq!(is_model_word(word), accepted, "{word:?}");
        }
    }

    fn outside_the_model_class() -> impl Strategy<Value = char> {
        any::<char>().prop_filter(
            "inside the class",
            |c| !matches!(c, 'a'..='z' | '0'..='9' | '.' | '-' | '/' | ':'),
        )
    }

    proptest! {
        #![proptest_config(config())]

        #[test]
        fn model_word_prop_takes_exactly_the_closed_class(
            word in "[a-z][a-z0-9.:/-]{0,63}",
            bad in outside_the_model_class(),
            at in any::<prop::sample::Index>(),
        ) {
            prop_assert!(is_model_word(&word));
            let mut chars: Vec<char> = word.chars().collect();
            let i = at.index(chars.len() + 1);
            chars.insert(i, bad);
            let injected: String = chars.into_iter().collect();
            prop_assert!(!is_model_word(&injected));
        }
    }

    #[test]
    fn kind_table_data_keys_are_the_contract_rows() {
        for (kind, name, keys) in KIND_TABLE {
            assert_eq!(kind.data_keys(), keys, "{name}");
        }
    }

    #[test]
    fn refusal_reason_round_trips_kebab_case() {
        let table = [
            (RefusalReason::HumanTyping, "human-typing"),
            (RefusalReason::UnverifiedCli, "unverified-cli"),
            (RefusalReason::NotDelivered, "not-delivered"),
            (RefusalReason::Unknown, "unknown"),
        ];
        for (reason, text) in table {
            assert_eq!(reason.as_str(), text);
            let json = serde_json::to_string(&reason).expect("serialize");
            assert_eq!(json, format!("\"{text}\""));
            let back: RefusalReason = serde_json::from_str(&json).expect("deserialize");
            assert_eq!(back, reason);
        }
    }

    #[test]
    fn unreachable_cause_is_each_its_own_code_word() {
        for (cause, word) in [
            (UnreachableCause::StrictModes, "strict-modes-failed"),
            (UnreachableCause::InstanceDead, "instance-dead"),
            (UnreachableCause::UnwrappedName, "unwrapped-name"),
            (UnreachableCause::EndpointLost, "endpoint-lost"),
            (UnreachableCause::ServerVerify, "server-verify-failed"),
            (UnreachableCause::SocketDir, "socket-dir-refused"),
            (UnreachableCause::CallDeadline, "call-deadline"),
        ] {
            assert_eq!(cause.as_str(), word);
            assert!(is_code_word(word), "{word}");
        }
    }

    #[test]
    fn turn_end_cause_is_each_its_own_code_word() {
        let words: Vec<&str> = TurnEndCause::ALL.iter().map(|c| c.as_str()).collect();
        assert_eq!(
            words,
            [
                "rate-limited",
                "overloaded",
                "auth-failed",
                "billing",
                "invalid-request",
                "model-not-found",
                "server-error",
                "output-limit",
                "api-error",
            ]
        );
        for cause in TurnEndCause::ALL {
            assert!(is_code_word(cause.as_str()), "{cause:?}");
            assert_eq!(TurnEndCause::from_name(cause.as_str()), Some(cause));
        }
        for outside in ["server_error", "rate_limit", "completed", "API Error", ""] {
            assert_eq!(TurnEndCause::from_name(outside), None, "{outside:?}");
        }
    }

    #[test]
    fn refusal_reason_unlisted_string_reads_unknown() {
        let read: RefusalReason = serde_json::from_str("\"wheel-held\"").expect("deserialize");
        assert_eq!(read, RefusalReason::Unknown);
    }

    #[test]
    fn refusal_reason_not_delivered_details_round_trip_kebab_case() {
        let table = [
            (NotDelivered::InputNotReady, "input-not-ready"),
            (NotDelivered::NoPromptSubmitted, "no-prompt-submitted"),
            (NotDelivered::TurnRunning, "turn-running"),
            (NotDelivered::UnknownDialog, "unknown-dialog"),
            (NotDelivered::ControlCharacter, "control-character"),
            (NotDelivered::EmptyText, "empty-text"),
            (NotDelivered::PasteCut, "paste-cut"),
        ];
        for (detail, text) in table {
            assert_eq!(detail.as_str(), text);
            let json = serde_json::to_string(&detail).expect("serialize");
            assert_eq!(json, format!("\"{text}\""));
            let back: NotDelivered = serde_json::from_str(&json).expect("deserialize");
            assert_eq!(back, detail);
        }
    }

    #[test]
    fn human_typing_details_round_trip_kebab_case() {
        let detail = HumanTyping::ManualPause;
        assert_eq!(detail.as_str(), "manual-pause");
        let json = serde_json::to_string(&detail).expect("serialize");
        assert_eq!(json, "\"manual-pause\"");
        let back: HumanTyping = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, detail);
        assert!(serde_json::from_str::<HumanTyping>("\"human-input\"").is_err());
    }

    #[test]
    fn wheel_causes_round_trip_kebab_case() {
        let table = [
            (WheelCause::Start, "start"),
            (WheelCause::HumanInput, "human-input"),
            (WheelCause::ManualPause, "manual-pause"),
            (WheelCause::Release, "release"),
        ];
        for (cause, text) in table {
            assert_eq!(cause.as_str(), text);
            let json = serde_json::to_string(&cause).expect("serialize");
            assert_eq!(json, format!("\"{text}\""));
            let back: WheelCause = serde_json::from_str(&json).expect("deserialize");
            assert_eq!(back, cause);
        }
        assert!(serde_json::from_str::<WheelCause>("\"human-key\"").is_err());
    }

    #[test]
    fn paste_text_literal_table() {
        for ok in ["\n", "\r", "\t", "é", "中", "🙂", "line one\nline two", ""] {
            assert_eq!(validate_paste_text(ok), Ok(()), "{ok:?} must pass");
        }
        for bad in [
            "\u{1b}",
            "\u{0}",
            "\u{7}",
            "\u{7f}",
            "\u{85}",
            "\u{9f}",
            "ok\u{1b}[201~",
        ] {
            assert_eq!(
                validate_paste_text(bad),
                Err(NotDelivered::ControlCharacter),
                "{bad:?} must be refused"
            );
        }
    }

    #[test]
    fn paste_text_boundaries_of_each_class() {
        assert!(validate_paste_text("\u{1f}").is_err());
        assert!(validate_paste_text(" ").is_ok());
        assert!(validate_paste_text("~").is_ok());
        assert!(validate_paste_text("\u{80}").is_err());
        assert!(validate_paste_text("\u{a0}").is_ok());
    }

    #[test]
    fn code_word_literal_table() {
        for word in [
            "human-typing",
            "unverified-cli",
            "not-delivered",
            "unknown",
            "input-not-ready",
            "no-prompt-submitted",
            "turn-running",
            "unknown-dialog",
            "control-character",
            "empty-text",
            "paste-cut",
            "manual-pause",
            "a",
            "a1",
            "a-",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        ] {
            assert!(is_code_word(word), "{word:?} must read true");
        }
        for text in [
            "",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "Unknown",
            "human-Typing",
            "a b",
            " a",
            "a ",
            "/home/x",
            "C:/x",
            "1a",
            "-a",
            "a_b",
            "a.b",
            "a\u{1b}",
            "\u{0}",
            "é",
        ] {
            assert!(!is_code_word(text), "{text:?} must read false");
        }
    }

    fn refused_char() -> impl Strategy<Value = char> {
        prop_oneof![
            (0u32..=0x1f)
                .prop_filter("allowed C0", |c| ![0x09, 0x0a, 0x0d].contains(c))
                .prop_map(|c| char::from_u32(c).expect("C0")),
            Just('\u{7f}'),
            (0x80u32..=0x9f).prop_map(|c| char::from_u32(c).expect("C1")),
        ]
    }

    fn allowed_char() -> impl Strategy<Value = char> {
        any::<char>().prop_filter("refused control", |c| !is_refused_control(*c))
    }

    proptest! {
        #![proptest_config(config())]

        #[test]
        fn paste_text_prop_refuses_any_injected_control(
            text in any::<String>(),
            bad in refused_char(),
            at in any::<prop::sample::Index>(),
        ) {
            let mut chars: Vec<char> = text.chars().collect();
            let i = at.index(chars.len() + 1);
            chars.insert(i, bad);
            let injected: String = chars.into_iter().collect();
            prop_assert_eq!(validate_paste_text(&injected), Err(NotDelivered::ControlCharacter));
        }

        #[test]
        fn paste_text_prop_passes_only_allowed_chars(
            chars in prop::collection::vec(allowed_char(), 0..64),
        ) {
            let text: String = chars.into_iter().collect();
            prop_assert_eq!(validate_paste_text(&text), Ok(()));
        }
    }

    #[test]
    fn version_is_the_package_version() {
        assert_eq!(VERSION, "0.1.0");
        assert_eq!(SERVICE_NAME, "viola");
    }
}
