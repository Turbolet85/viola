//! The generic interactive worker adapter: runs any program in a PTY with zero viola flags,
//! zero plugin files, zero hooks, zero version probes, and an inert screen model.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::Value;
use viola_agent::{
    Agent, AgentError, Dialog, DialogTool, GateStep, Hook, LaunchFlags, LiveFailure, LiveList,
    Normalised, PostCondition, Readiness, Response, ScreenModel, Search, StripPlan,
};

/// Any interactive program wrapped without agent-specific flags, plugins, hooks, or stamps.
#[derive(Debug, Clone, Copy, Default)]
pub struct Generic;

struct InertScreen {
    rows: u16,
    cols: u16,
    poisoned: bool,
}

impl ScreenModel for InertScreen {
    fn feed(&mut self, _bytes: &[u8], _now: Instant) {}

    fn resize(&mut self, rows: u16, cols: u16, _now: Instant) {
        self.rows = rows;
        self.cols = cols;
        self.poisoned = false;
    }

    fn poison(&mut self) {
        self.poisoned = true;
    }

    fn is_poisoned(&self) -> bool {
        self.poisoned
    }

    fn size(&self) -> (u16, u16) {
        (self.rows, self.cols)
    }

    fn rows(&self) -> Option<Vec<String>> {
        (!self.poisoned).then(Vec::new)
    }

    fn verdict(&self, _waiting_since: Instant, _now: Instant) -> GateStep {
        GateStep::Done(Readiness::InputNotReady)
    }
}

fn find_on_path(
    program: &OsStr,
    search: Search<'_>,
    is_file: &dyn Fn(&Path) -> bool,
) -> Option<PathBuf> {
    std::env::split_paths(search.path?)
        .map(|dir| dir.join(program))
        .find(|candidate| is_file(candidate))
}

impl Agent for Generic {
    fn program(&self) -> &'static str {
        ""
    }

    fn resolve_program(
        &self,
        program: &OsStr,
        cwd: &Path,
        search: Search<'_>,
        is_file: &dyn Fn(&Path) -> bool,
    ) -> Result<PathBuf, AgentError> {
        if program.is_empty() {
            return Err(AgentError::ProgramNotFound);
        }
        let given = Path::new(program);
        if given.is_absolute()
            || given.components().count() > 1
            || program.as_encoded_bytes().contains(&b'/')
        {
            Ok(cwd.join(given))
        } else {
            find_on_path(program, search, is_file).ok_or(AgentError::ProgramNotFound)
        }
    }

    fn strip(
        &self,
        _inherited: &mut dyn Iterator<Item = OsString>,
        _persistent: &[String],
    ) -> StripPlan {
        StripPlan::default()
    }

    fn plugin_args(&self, _dir: &Path) -> Vec<OsString> {
        Vec::new()
    }

    fn plugin_files(&self, _pinned_bin_fwd: &str) -> Vec<(&'static str, String)> {
        Vec::new()
    }

    fn is_effort_level(&self, _word: &str) -> bool {
        false
    }

    fn launch_flags(&self) -> Option<LaunchFlags> {
        None
    }

    fn resume_flag(&self) -> &'static str {
        ""
    }

    fn resume_args(&self, _id: &str, _fork: bool) -> Vec<OsString> {
        Vec::new()
    }

    fn is_session_id(&self, _id: &str) -> bool {
        false
    }

    fn hook(&self, _word: &str) -> Option<Hook> {
        None
    }

    fn normalise(&self, _hook: Hook, _bytes: &[u8]) -> Result<Normalised, AgentError> {
        Err(AgentError::NotAnEvent)
    }

    fn classify_dialog(&self, _hook: Hook, _bytes: &[u8]) -> Result<Option<Dialog>, AgentError> {
        Err(AgentError::NotAnEvent)
    }

    fn decision_body(&self, _hook: Hook, _input: &Value, _response: &Response) -> Option<String> {
        None
    }

    fn dialog_tool(&self, _name: &str) -> Option<DialogTool> {
        None
    }

    fn transcript_path_ok(&self, _path: &str, _session_id: &str) -> bool {
        false
    }

    fn screen(
        &self,
        rows: u16,
        cols: u16,
        _now: Instant,
        _verified: bool,
    ) -> Box<dyn ScreenModel + Send> {
        Box::new(InertScreen {
            rows,
            cols,
            poisoned: false,
        })
    }

    fn paste_bound(&self) -> Duration {
        Duration::from_secs(5)
    }

    fn local_command(&self, _typed: &str) -> Option<Option<PostCondition>> {
        None
    }

    fn confirm_window(&self, _post: Option<PostCondition>) -> Duration {
        Duration::from_secs(10)
    }

    fn is_submitted_form(&self, _typed: &str, _submitted: &str) -> bool {
        false
    }

    fn count_echoes(&self, _bytes: &[u8]) -> u64 {
        0
    }

    fn live_args(&self) -> &'static [&'static str] {
        &[]
    }

    fn parse_live(&self, _bytes: &[u8]) -> Result<LiveList, LiveFailure> {
        Err(LiveFailure::Malformed)
    }

    fn child_subject(&self) -> &'static str {
        "generic-child"
    }

    fn verifies_cli(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use viola_agent::HookTier;

    #[test]
    fn generic_adapter_answers_every_method_without_agent_specifics() {
        let agent: &dyn Agent = &Generic;
        assert_eq!(agent.program(), "");
        assert_eq!(agent.child_subject(), "generic-child");
        assert!(!agent.verifies_cli());
        assert_eq!(agent.launch_flags(), None);
        assert!(agent.plugin_args(Path::new("/p/plugin")).is_empty());
        assert!(agent.plugin_files("/b/viola").is_empty());
        assert_eq!(agent.resume_flag(), "");
        assert!(agent.resume_args("id-1", false).is_empty());
        assert!(agent.resume_args("id-1", true).is_empty());
        assert!(!agent.is_effort_level("medium"));
        assert!(!agent.is_session_id("0123abcd-4567-89ef-ABCD-0123456789ab"));
        let plan = agent.strip(
            &mut [OsString::from("PATH"), OsString::from("CLAUDECODE")].into_iter(),
            &["CLAUDE_X".to_owned()],
        );
        assert_eq!(plan, StripPlan::default());
        assert_eq!(agent.hook("stop"), None);
        assert_eq!(agent.hook("session-start"), None);
        let dummy_hook = Hook::new("stop", HookTier::Spine);
        assert_eq!(
            agent.normalise(dummy_hook, b"{}"),
            Err(AgentError::NotAnEvent)
        );
        assert_eq!(
            agent.classify_dialog(dummy_hook, b"{}"),
            Err(AgentError::NotAnEvent)
        );
        let response = Response::parse(&json!({"behavior": "allow"})).expect("allow");
        assert_eq!(agent.decision_body(dummy_hook, &json!({}), &response), None);
        assert_eq!(agent.dialog_tool("AskUserQuestion"), None);
        assert!(!agent.transcript_path_ok("/tmp/t.jsonl", "s-1"));
        assert_eq!(agent.paste_bound(), Duration::from_secs(5));
        assert_eq!(agent.local_command("/compact"), None);
        assert_eq!(agent.confirm_window(None), Duration::from_secs(10));
        assert_eq!(
            agent.confirm_window(Some(PostCondition::CompactedSession)),
            Duration::from_secs(10)
        );
        assert!(!agent.is_submitted_form("hi", "hi"));
        assert_eq!(agent.count_echoes(b"anything"), 0);
        assert!(agent.live_args().is_empty());
        assert_eq!(agent.parse_live(b"[]"), Err(LiveFailure::Malformed));
    }

    #[test]
    fn resolve_program_handles_explicit_paths_path_lookup_and_missing() {
        let agent: &dyn Agent = &Generic;
        let cwd = Path::new("/work");
        let search = Search {
            path: Some(OsStr::new("/a:/b")),
        };

        assert_eq!(
            agent.resolve_program(OsStr::new("/bin/sh"), cwd, search, &|_| false),
            Ok(PathBuf::from("/bin/sh"))
        );
        assert_eq!(
            agent.resolve_program(OsStr::new("./tool"), cwd, search, &|_| false),
            Ok(PathBuf::from("/work/./tool"))
        );
        assert_eq!(
            agent.resolve_program(OsStr::new("sub/tool"), cwd, search, &|_| false),
            Ok(PathBuf::from("/work/sub/tool"))
        );
        assert_eq!(
            agent.resolve_program(OsStr::new("tool"), cwd, search, &|p| {
                p == Path::new("/b/tool")
            }),
            Ok(PathBuf::from("/b/tool"))
        );
        assert_eq!(
            agent.resolve_program(OsStr::new("missing"), cwd, search, &|_| false),
            Err(AgentError::ProgramNotFound)
        );
        assert_eq!(
            agent.resolve_program(OsStr::new("tool"), cwd, Search { path: None }, &|_| true),
            Err(AgentError::ProgramNotFound)
        );
        assert_eq!(
            agent.resolve_program(OsStr::new(""), cwd, search, &|_| true),
            Err(AgentError::ProgramNotFound)
        );
    }

    #[test]
    fn inert_screen_tracks_size_and_poison_and_reports_input_not_ready() {
        let now = Instant::now();
        let mut screen = Generic.screen(24, 80, now, false);
        assert_eq!(screen.size(), (24, 80));
        assert!(!screen.is_poisoned());
        assert_eq!(screen.rows(), Some(Vec::new()));
        assert_eq!(
            screen.verdict(now, now),
            GateStep::Done(Readiness::InputNotReady)
        );

        screen.feed(b"hello world\r\n", now);
        assert_eq!(screen.rows(), Some(Vec::new()));
        assert_eq!(
            screen.verdict(now, now),
            GateStep::Done(Readiness::InputNotReady)
        );

        screen.poison();
        assert!(screen.is_poisoned());
        assert_eq!(screen.rows(), None);
        assert_eq!(
            screen.verdict(now, now),
            GateStep::Done(Readiness::InputNotReady)
        );

        screen.resize(30, 120, now);
        assert_eq!(screen.size(), (30, 120));
        assert!(!screen.is_poisoned());
        assert_eq!(screen.rows(), Some(Vec::new()));
    }
}
