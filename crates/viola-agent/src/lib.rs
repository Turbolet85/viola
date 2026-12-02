//! The agent contract: what viola decides about the agent a session runs, as one trait any agent
//! adapter answers, and the agent-neutral types that cross it — the driver's answer vocabulary,
//! the environment strip plan, the program search, the agent error and viola's own typing rule.
//! Pure: no I/O.

mod hook;
mod live;
mod screen;
mod send;

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use veil::Redact;
use viola_core::EventKind;

pub use hook::{Dialog, DialogTool, Hook, HookTier, Normalised};
pub use live::{LiveFailure, LiveList, LiveSession, LiveStatus};
pub use screen::{GateStep, Readiness, ScreenModel};
pub use send::PostCondition;

/// The decisions viola makes about the agent a session runs: at the start, which program it runs,
/// how that program is found, which inherited names leave the child's environment, what the child
/// is handed to load viola's hooks, which model and effort it starts on, and how a session is
/// resumed; in the session, what its hooks mean, how a dialog is answered, when its input is ready,
/// what confirms a send, and which sessions it lists live. One adapter per agent answers them; the
/// caller holds it as `&'static dyn Agent`.
pub trait Agent: Send + Sync {
    /// The program a start runs when the caller names none.
    fn program(&self) -> &'static str;

    /// The file to spawn for `program`: a path is used as given, a bare name is searched on
    /// `search`, each candidate accepted only when `is_file` holds.
    fn resolve_program(
        &self,
        program: &OsStr,
        cwd: &Path,
        search: Search<'_>,
        is_file: &dyn Fn(&Path) -> bool,
    ) -> Result<PathBuf, AgentError>;

    /// Which of the `inherited` names leave the child's environment and which stay because the
    /// `persistent` environment defines them.
    fn strip(
        &self,
        inherited: &mut dyn Iterator<Item = OsString>,
        persistent: &[String],
    ) -> StripPlan;

    /// The child's arguments that hand it the per-start plugin folder `dir`.
    fn plugin_args(&self, dir: &Path) -> Vec<OsString>;

    /// The plugin folder's files, each as `(relative path, content)`, for the pinned binary at the
    /// forward-slash absolute path `pinned_bin_fwd`.
    fn plugin_files(&self, pinned_bin_fwd: &str) -> Vec<(&'static str, String)>;

    /// Whether `word` is an effort level the agent takes.
    fn is_effort_level(&self, word: &str) -> bool;

    /// The agent's model and effort flags and its default pair; `None` when the agent takes no
    /// model or effort on its command line, and then no pair is handed.
    fn launch_flags(&self) -> Option<LaunchFlags>;

    /// The flag word that reopens a session by its id.
    fn resume_flag(&self) -> &'static str;

    /// The child's arguments that resume the session `id`, under a new id when `fork`.
    fn resume_args(&self, id: &str, fork: bool) -> Vec<OsString>;

    /// Whether `id` has the agent's session-id shape; nothing else reaches the child's arguments.
    fn is_session_id(&self, id: &str) -> bool;

    /// The hook a `viola hook <word>` names; `None` for a word the agent registers no hook for.
    fn hook(&self, word: &str) -> Option<Hook>;

    /// A spine, activity or session-end hook's payload as its normalised event. A payload that is
    /// not one JSON object is `Malformed`; a dialog-tier hook is `NotAnEvent`.
    fn normalise(&self, hook: Hook, bytes: &[u8]) -> Result<Normalised, AgentError>;

    /// A dialog-tier hook's payload as its dialog. `Ok(None)` is a tool gate for a tool that raises
    /// no dialog; a spine hook is `NotAnEvent`.
    fn classify_dialog(&self, hook: Hook, bytes: &[u8]) -> Result<Option<Dialog>, AgentError>;

    /// The decision body the agent reads for `response` to the dialog `hook` raised over `input`;
    /// `None` where the answer maps to no decision.
    fn decision_body(&self, hook: Hook, input: &Value, response: &Response) -> Option<String>;

    /// The tool named `name` when its call raises a dialog.
    fn dialog_tool(&self, name: &str) -> Option<DialogTool>;

    /// Whether `path` is a transcript path the agent declared for `session_id`.
    fn transcript_path_ok(&self, path: &str, session_id: &str) -> bool;

    /// A fresh screen model of `rows` by `cols` fed at `now`. `verified` binds the agent's compiled
    /// signatures (the full gate); without them the gate is partial.
    fn screen(
        &self,
        rows: u16,
        cols: u16,
        now: Instant,
        verified: bool,
    ) -> Box<dyn ScreenModel + Send>;

    /// How long a send's bracketed paste may take before it is cut.
    fn paste_bound(&self) -> Duration;

    /// Whether `typed` is a local command by name: `None` when it is not, else the post-condition
    /// that confirms it, or none.
    fn local_command(&self, typed: &str) -> Option<Option<PostCondition>>;

    /// The delivery-confirmation window of a send that waits for `post`, or for its prompt.
    fn confirm_window(&self, post: Option<PostCondition>) -> Duration;

    /// Whether `submitted`, a submitted prompt's text, is the agent's submission of `typed`.
    fn is_submitted_form(&self, typed: &str, submitted: &str) -> bool;

    /// How many echo tags stand wholly in `bytes`, a stretch of the session transcript.
    fn count_echoes(&self, bytes: &[u8]) -> u64;

    /// The arguments that make the agent list its live sessions.
    fn live_args(&self) -> &'static [&'static str];

    /// The live-session list from the agent's output.
    fn parse_live(&self, bytes: &[u8]) -> Result<LiveList, LiveFailure>;

    /// The diagnostics `subject` word logged for this adapter's child process.
    fn child_subject(&self) -> &'static str;

    /// Whether this adapter probes the child CLI's version, verifies stamps, and records folder
    /// trust before spawning.
    fn verifies_cli(&self) -> bool;
}

/// An agent's launch profile: the flag words that name the model and the effort on the child's
/// command line, and the pair a start hands when nothing names a half.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LaunchFlags {
    pub model_flag: &'static str,
    pub effort_flag: &'static str,
    pub default_model: &'static str,
    pub default_effort: &'static str,
}

impl LaunchFlags {
    /// The child's arguments that name `model` and `effort`, each word one element.
    pub fn args(&self, model: &str, effort: &str) -> Vec<OsString> {
        vec![
            OsString::from(self.model_flag),
            OsString::from(model),
            OsString::from(self.effort_flag),
            OsString::from(effort),
        ]
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct StripPlan {
    /// Names to remove from the child's environment, as inherited.
    pub remove: Vec<OsString>,
    /// Names left in place because the persistent environment defines them.
    pub kept: Vec<String>,
}

impl StripPlan {
    pub fn count(&self) -> usize {
        self.remove.len()
    }

    /// The removed names, sorted and comma-joined; names only, never values.
    pub fn removed_names(&self) -> String {
        joined(self.remove.iter().map(|n| n.to_string_lossy().into_owned()))
    }

    pub fn kept_names(&self) -> String {
        joined(self.kept.iter().cloned())
    }
}

fn joined(names: impl Iterator<Item = String>) -> String {
    let mut names: Vec<String> = names.collect();
    names.sort();
    names.join(",")
}

/// The crate's one error: fixed messages only, so no payload or stamp byte reaches a `Display`
/// (security-plan §Error Handling).
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum AgentError {
    #[error("the hook payload is not one JSON object")]
    Malformed,
    #[error("the capability stamps are malformed")]
    StampsMalformed,
    #[error("a dialog hook payload is not a hook event")]
    NotAnEvent,
    #[error("the dialog hook payload lacks a field it needs")]
    DialogMalformed,
    #[error("the dialog answer has the wrong shape")]
    ResponseMalformed,
    #[error("the command was not found")]
    ProgramNotFound,
}

/// Where a bare program name is looked up.
#[derive(Debug, Clone, Copy)]
pub struct Search<'a> {
    pub path: Option<&'a OsStr>,
}

/// The three dialog kinds an `answer` normalises to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogKind {
    Question,
    Permission,
    Plan,
}

impl DialogKind {
    pub const ALL: [Self; 3] = [Self::Question, Self::Permission, Self::Plan];

    pub const fn as_str(self) -> &'static str {
        self.event_kind().as_str()
    }

    pub const fn event_kind(self) -> EventKind {
        match self {
            Self::Question => EventKind::Question,
            Self::Permission => EventKind::Permission,
            Self::Plan => EventKind::Plan,
        }
    }

    pub fn from_name(kind: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.as_str() == kind)
    }
}

/// The agent a start runs, by its closed wire word; the set grows one word per adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentKind {
    Claude,
    Generic,
}

impl AgentKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Generic => "generic",
        }
    }

    /// The kind a word names, none for a word outside the set.
    pub fn from_word(word: &str) -> Option<Self> {
        match word {
            "claude" => Some(Self::Claude),
            "generic" => Some(Self::Generic),
            _ => None,
        }
    }

    /// The kind a recorded word names: state written before the kind was recorded holds none and
    /// reads as `claude`.
    pub fn of_recorded(word: Option<&str>) -> Option<Self> {
        match word.map(Self::from_word) {
            None => Some(Self::Claude),
            Some(Some(kind)) => Some(kind),
            _ => None,
        }
    }
}

/// A permission's `behavior`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permit {
    Allow,
    Deny,
}

/// A plan's `behavior`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Approve,
    Revise,
}

/// An `answer`'s `response`, normalised per dialog kind (architecture §Standard Contracts `answer`).
/// No permission suggestion is carried: a deliberate v1 limit. The answers, annotations and
/// messages are content: their `Debug` is redacted.
#[derive(Clone, PartialEq, Redact)]
pub enum Response {
    Question {
        #[redact]
        answers: BTreeMap<String, String>,
        #[redact]
        annotations: Option<Map<String, Value>>,
    },
    Permission {
        behavior: Permit,
        #[redact]
        message: Option<String>,
    },
    Plan {
        behavior: Verdict,
        #[redact]
        message: Option<String>,
    },
}

impl Response {
    pub const fn kind(&self) -> DialogKind {
        match self {
            Self::Question { .. } => DialogKind::Question,
            Self::Permission { .. } => DialogKind::Permission,
            Self::Plan { .. } => DialogKind::Plan,
        }
    }

    /// `response` as one of the three shapes, the shape decided by its own fields: `answers` makes a
    /// question, `allow` / `deny` a permission, `approve` / `revise` a plan. Unknown fields are
    /// skipped; a field of the wrong type, or a shape that is none of the three, is
    /// `ResponseMalformed`.
    pub fn parse(response: &Value) -> Result<Self, AgentError> {
        let object = response.as_object().ok_or(AgentError::ResponseMalformed)?;
        if let Some(answers) = object.get("answers") {
            return question_response(answers, object.get("annotations"));
        }
        let message = match object.get("message") {
            None | Some(Value::Null) => None,
            Some(Value::String(m)) => Some(m.clone()),
            Some(_) => return Err(AgentError::ResponseMalformed),
        };
        match object.get("behavior").and_then(Value::as_str) {
            Some("allow") => Ok(Self::Permission {
                behavior: Permit::Allow,
                message,
            }),
            Some("deny") => Ok(Self::Permission {
                behavior: Permit::Deny,
                message,
            }),
            Some("approve") => Ok(Self::Plan {
                behavior: Verdict::Approve,
                message,
            }),
            Some("revise") => Ok(Self::Plan {
                behavior: Verdict::Revise,
                message,
            }),
            _ => Err(AgentError::ResponseMalformed),
        }
    }

    /// Every free-text value the response carries — each answer, every string inside
    /// `annotations`, the message — for `validate_paste_text`.
    pub fn free_text(&self) -> Vec<&str> {
        match self {
            Self::Question {
                answers,
                annotations,
            } => {
                let mut texts: Vec<&str> = answers.values().map(String::as_str).collect();
                if let Some(annotations) = annotations {
                    for (key, value) in annotations {
                        texts.push(key);
                        strings(value, &mut texts);
                    }
                }
                texts
            }
            Self::Permission { message, .. } | Self::Plan { message, .. } => {
                message.iter().map(String::as_str).collect()
            }
        }
    }

    /// The response as the channel carries it.
    pub fn to_value(&self) -> Value {
        match self {
            Self::Question {
                answers,
                annotations,
            } => {
                let mut value = json!({"answers": answers});
                if let Some(annotations) = annotations {
                    value["annotations"] = Value::Object(annotations.clone());
                }
                value
            }
            Self::Permission { behavior, message } => {
                let behavior = match behavior {
                    Permit::Allow => "allow",
                    Permit::Deny => "deny",
                };
                with_message(behavior, message.as_deref())
            }
            Self::Plan { behavior, message } => {
                let behavior = match behavior {
                    Verdict::Approve => "approve",
                    Verdict::Revise => "revise",
                };
                with_message(behavior, message.as_deref())
            }
        }
    }
}

fn with_message(behavior: &str, message: Option<&str>) -> Value {
    let mut value = json!({"behavior": behavior});
    if let Some(message) = message {
        value["message"] = json!(message);
    }
    value
}

fn question_response(answers: &Value, annotations: Option<&Value>) -> Result<Response, AgentError> {
    let answers = answers
        .as_object()
        .ok_or(AgentError::ResponseMalformed)?
        .iter()
        .map(|(q, a)| {
            a.as_str()
                .map(|a| (q.clone(), a.to_owned()))
                .ok_or(AgentError::ResponseMalformed)
        })
        .collect::<Result<_, _>>()?;
    let annotations = match annotations {
        None | Some(Value::Null) => None,
        Some(Value::Object(map)) => Some(map.clone()),
        Some(_) => return Err(AgentError::ResponseMalformed),
    };
    Ok(Response::Question {
        answers,
        annotations,
    })
}

fn strings<'a>(value: &'a Value, out: &mut Vec<&'a str>) {
    match value {
        Value::String(s) => out.push(s),
        Value::Array(items) => items.iter().for_each(|v| strings(v, out)),
        Value::Object(map) => map.iter().for_each(|(k, v)| {
            out.push(k);
            strings(v, out);
        }),
        _ => {}
    }
}

/// A sent text as `send` types it: every CR LF pair as one LF, every other CR as one LF, and
/// without its trailing CR and LF characters, every one of them in any order. It holds no CR, and
/// nothing else changes (no TAB or space goes, and no LF that is not at the very end).
///
/// The ending. Measured on 2.1.287: the CLI drops a pasted text's newline ending before
/// UserPromptSubmit, so a text typed with it comes back short of the text `send` matches. One LF,
/// on a verified and an unverified home (chunk
/// 2026-10-07-live-rows-and-paste-shapes-on-the-dev-host: `evidence/hint-window.md` step 7,
/// `scratch-session.md`, `live-shape-red-green.md`); one CR (chunk
/// 2026-10-08-first-live-test-and-self-drive: `evidence/live-readings.ndjson`, `trailing-cr`); one
/// CRLF and two CRs (chunk 2026-10-09-epoch-3-cleanup: `evidence/live-readings.ndjson`,
/// `trailing-crlf` and `trailing-cr-cr`). The width is every trailing CR and LF, so the typed text
/// never ends in one and what the CLI does with a longer run is not leaned on.
///
/// Inside the text. Measured on 2.1.287 before the rule (chunk 2026-10-09-epoch-3-cleanup:
/// `evidence/live-readings.ndjson`, `after-inner-crlf` and `after-inner-cr`): the CLI submits a
/// pasted text's inner CR LF as one LF and its lone inner CR as one LF, so a text typed with the
/// CR comes back unequal to the text `send` matches. The typed text carries that LF itself: no
/// `send` types a CR, and none leans on what the CLI does with one. Confirmed with the rule (chunk
/// 2026-10-09-inner-cr-and-crlf-in-a-sent-text, the same file: `rule-inner-crlf`, `rule-inner-cr`,
/// `rule-inner-cr-cr`, `rule-inner-lf-cr`, `rule-crlf-lines`, and `rule-inner-lf` for a typed LF).
/// The founder's rulings, live, the options shown each time: 2026-10-07T15:21Z for a trailing LF,
/// 2026-10-09 for a trailing CR, 2026-10-09T16:51Z, relayed, for a CR inside (architecture.md
/// [Delivery Confirmation]).
pub fn typed_text(text: &str) -> Cow<'_, str> {
    let text = text.trim_end_matches(['\r', '\n']);
    if text.contains('\r') {
        Cow::Owned(text.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        Cow::Borrowed(text)
    }
}

/// The characters a submitted prompt may have lost at its end: ASCII space, TAB, CR and LF.
pub const SUBMIT_TRIM: [char; 4] = [' ', '\t', '\r', '\n'];

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use proptest::test_runner::FileFailurePersistence;
    use rstest::rstest;

    const CANARY: &str = "canary-chain-value-5c1e";

    #[test]
    fn launch_flags_args_are_the_model_then_the_effort() {
        let flags = LaunchFlags {
            model_flag: "--m",
            effort_flag: "--e",
            default_model: "dm",
            default_effort: "de",
        };
        assert_eq!(
            flags.args("ollama/qwen2.5:7b", "high"),
            ["--m", "ollama/qwen2.5:7b", "--e", "high"].map(OsString::from)
        );
    }

    #[test]
    fn agent_kind_word_parses_closed_set() {
        assert_eq!(AgentKind::from_word("claude"), Some(AgentKind::Claude));
        assert_eq!(AgentKind::Claude.as_str(), "claude");
        assert_eq!(AgentKind::from_word("generic"), Some(AgentKind::Generic));
        assert_eq!(AgentKind::Generic.as_str(), "generic");
        for word in ["agy", "Claude", "Generic", ""] {
            assert_eq!(AgentKind::from_word(word), None, "{word}");
        }
    }

    #[test]
    fn agent_kind_of_recorded_reads_an_absent_kind_as_claude() {
        assert_eq!(AgentKind::of_recorded(None), Some(AgentKind::Claude));
        assert_eq!(
            AgentKind::of_recorded(Some("claude")),
            Some(AgentKind::Claude)
        );
        assert_eq!(
            AgentKind::of_recorded(Some("generic")),
            Some(AgentKind::Generic)
        );
        assert_eq!(AgentKind::of_recorded(Some("agy")), None);
        assert_eq!(AgentKind::of_recorded(Some("")), None);
    }

    fn question(annotations: Option<Value>) -> Response {
        let mut response = json!({"answers": {"Which color?": format!("{CANARY} red")}});
        if let Some(annotations) = annotations {
            response["annotations"] = annotations;
        }
        Response::parse(&response).expect("a question")
    }

    #[rstest]
    #[case::question(json!({"answers": {"q": "a"}}), DialogKind::Question)]
    #[case::question_annotated(json!({"answers": {}, "annotations": {"q": {"notes": "n"}}}), DialogKind::Question)]
    #[case::allow(json!({"behavior": "allow"}), DialogKind::Permission)]
    #[case::deny(json!({"behavior": "deny", "message": "no"}), DialogKind::Permission)]
    #[case::approve(json!({"behavior": "approve", "later": 1}), DialogKind::Plan)]
    #[case::revise(json!({"behavior": "revise", "message": null}), DialogKind::Plan)]
    fn response_parse_reads_each_shape(#[case] response: Value, #[case] kind: DialogKind) {
        assert_eq!(Response::parse(&response).map(|r| r.kind()), Ok(kind));
    }

    #[rstest]
    #[case::not_object(json!("allow"))]
    #[case::no_behavior(json!({"message": "m"}))]
    #[case::unknown_behavior(json!({"behavior": "maybe"}))]
    #[case::behavior_not_string(json!({"behavior": 1}))]
    #[case::message_not_string(json!({"behavior": "deny", "message": 3}))]
    #[case::answers_not_object(json!({"answers": ["a"]}))]
    #[case::answer_not_string(json!({"answers": {"q": 1}}))]
    #[case::annotations_not_object(json!({"answers": {}, "annotations": "n"}))]
    fn response_parse_refuses_a_shape_it_cannot_take(#[case] response: Value) {
        assert_eq!(
            Response::parse(&response),
            Err(AgentError::ResponseMalformed)
        );
    }

    #[test]
    fn response_round_trips_through_its_value() {
        for response in [
            json!({"answers": {"q": "a"}, "annotations": {"q": {"notes": "n"}}}),
            json!({"answers": {"q": "a"}}),
            json!({"behavior": "allow"}),
            json!({"behavior": "deny", "message": "no"}),
            json!({"behavior": "approve"}),
            json!({"behavior": "revise", "message": "rename it"}),
        ] {
            let parsed = Response::parse(&response).expect("parsed");
            assert_eq!(parsed.to_value(), response);
            assert_eq!(Response::parse(&parsed.to_value()), Ok(parsed));
        }
    }

    #[test]
    fn response_free_text_is_every_answer_annotation_and_message() {
        let annotated = question(Some(
            json!({"Which color?": {"notes": ["n1", {"k": "n2"}], "x": 1}}),
        ));
        let mut texts = annotated.free_text();
        texts.sort_unstable();
        assert_eq!(
            texts,
            [
                "Which color?",
                "canary-chain-value-5c1e red",
                "k",
                "n1",
                "n2",
                "notes",
                "x"
            ]
        );
        let revise = Response::parse(&json!({"behavior": "revise", "message": "m"})).expect("plan");
        assert_eq!(revise.free_text(), ["m"]);
        let allow = Response::parse(&json!({"behavior": "allow"})).expect("permission");
        assert!(allow.free_text().is_empty());
    }

    /// The CR and LF characters at the very end go, every one of them in any order; an LF, a TAB
    /// or a space that is not at the very end stays where it is. The `measured` labels name the
    /// chunk whose live reading on 2.1.287 found the CLI submitting that ending's text without it.
    #[rstest]
    #[case::one("x\n", "x")]
    #[case::three("x\n\n\n", "x")]
    #[case::one_cr_measured_2026_10_08_first_live_test_and_self_drive("x\r", "x")]
    #[case::one_crlf_measured_2026_10_09_epoch_3_cleanup("x\r\n", "x")]
    #[case::two_crs_measured_2026_10_09_epoch_3_cleanup("x\r\r", "x")]
    #[case::crlf_twice("x\r\n\r\n", "x")]
    #[case::an_lf_before_a_cr("x\n\r", "x")]
    #[case::only_newlines("\n\n", "")]
    #[case::only_crs_and_lfs("\r\n\r\r\n", "")]
    #[case::an_inner_newline("x\ny", "x\ny")]
    #[case::a_space_after_it("x\n ", "x\n ")]
    #[case::a_tab_after_it("x\n\t", "x\n\t")]
    #[case::none("x", "x")]
    #[case::empty("", "")]
    fn typed_text_drops_every_trailing_newline(#[case] sent: &str, #[case] typed: &str) {
        assert_eq!(super::typed_text(sent), typed);
    }

    /// A CR LF pair inside the text is one LF and every other CR is one LF, wherever it stands;
    /// an LF before a CR is not a pair, so it stays beside that CR's LF. The `measured` labels
    /// name the chunk whose live reading on 2.1.287 found the CLI submitting that shape as one LF.
    #[rstest]
    #[case::one_crlf_inside_measured_2026_10_09_epoch_3_cleanup("x\r\ny", "x\ny")]
    #[case::one_lone_cr_inside_measured_2026_10_09_epoch_3_cleanup("x\ry", "x\ny")]
    #[case::two_crs_in_a_row("x\r\ry", "x\n\ny")]
    #[case::an_lf_before_a_cr("x\n\ry", "x\n\ny")]
    #[case::a_cr_before_a_crlf("x\r\r\ny", "x\n\ny")]
    #[case::crlf_on_every_line_with_a_crlf_ending("a\r\nb\r\nc\r\n", "a\nb\nc")]
    #[case::a_tab_after_a_crlf("x\r\n\t", "x\n\t")]
    #[case::a_cr_as_the_first_character("\rx", "\nx")]
    #[case::an_inner_cr_with_a_trailing_cr("x\ry\r", "x\ny")]
    #[case::no_cr("x\ny z", "x\ny z")]
    fn typed_text_every_inner_cr_is_one_lf(#[case] sent: &str, #[case] typed: &str) {
        assert_eq!(super::typed_text(sent), typed);
    }

    /// A text with no CR left inside it once its ending is gone is typed as a slice of the
    /// received text; only a text with an inner CR is copied.
    #[test]
    fn typed_text_copies_only_a_text_with_an_inner_cr() {
        assert!(matches!(
            super::typed_text("x\ny\r\n"),
            Cow::Borrowed("x\ny")
        ));
        assert!(matches!(super::typed_text("x\ry"), Cow::Owned(_)));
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

    /// A received text built from the pieces that matter to the typed text: short words, TAB,
    /// LF, CR and CR LF.
    fn received_text() -> impl Strategy<Value = String> {
        let piece = prop_oneof![
            "[a-z ]{0,4}",
            Just("\t".to_owned()),
            Just("\n".to_owned()),
            Just("\r".to_owned()),
            Just("\r\n".to_owned()),
        ];
        prop::collection::vec(piece, 0..12).prop_map(|pieces| pieces.concat())
    }

    /// The typed text's rule as the test's own walk over the received characters: a CR is an LF,
    /// an LF right after a CR is that CR's own and adds nothing, and the LFs left at the end go.
    fn every_cr_as_one_lf(received: &str) -> String {
        let mut out = String::with_capacity(received.len());
        let mut after_cr = false;
        for c in received.chars() {
            match c {
                '\r' => out.push('\n'),
                '\n' if after_cr => {}
                other => out.push(other),
            }
            after_cr = c == '\r';
        }
        while out.ends_with('\n') {
            out.pop();
        }
        out
    }

    proptest! {
        #![proptest_config(config())]

        /// The typed text holds no CR and no LF ending, holds nothing the received text did not
        /// hold except an LF, equals the walk's reading, and passes the paste validation whenever
        /// the received text does.
        #[test]
        fn typed_text_prop_holds_no_cr_and_every_inner_cr_is_one_lf(received in received_text()) {
            let typed = super::typed_text(&received);
            let typed: &str = &typed;
            prop_assert!(!typed.contains('\r'));
            prop_assert!(!typed.ends_with('\n'));
            prop_assert!(typed.chars().all(|c| c == '\n' || received.contains(c)));
            let walked = every_cr_as_one_lf(&received);
            prop_assert_eq!(typed, walked.as_str());
            if viola_core::validate_paste_text(&received).is_ok() {
                prop_assert!(viola_core::validate_paste_text(typed).is_ok());
            }
        }
    }
}
