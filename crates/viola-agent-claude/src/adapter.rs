//! The Claude adapter: the agent contract answered by this crate's own items.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::Value;
use viola_agent::{
    Agent, AgentError, Dialog, DialogTool, Hook, HookTier, LaunchFlags, LiveFailure, LiveList,
    LiveSession, LiveStatus, Normalised, PostCondition, Response, ScreenModel, Search, StripPlan,
};

use crate::agents::{self, AgentStatus, AgentsFailure};
use crate::dialog;
use crate::hook::HookEvent;
use crate::ledger;
use crate::screen::{self, BoundScreen};

/// The tier each Claude hook event stands in.
const fn tier(event: HookEvent) -> HookTier {
    match event {
        HookEvent::SessionEnd => HookTier::SessionEnd,
        HookEvent::Notification | HookEvent::PostToolUse | HookEvent::PostToolUseFailure => {
            HookTier::Activity
        }
        HookEvent::PreToolUse => HookTier::ToolGate,
        HookEvent::PermissionRequest => HookTier::PermissionAsk,
        // SessionStart, UserPromptSubmit, Stop and StopFailure.
        _ => HookTier::Spine,
    }
}

fn hook_of(event: HookEvent) -> Hook {
    Hook::new(event.as_str(), tier(event))
}

/// The Claude event a contract hook names; only this adapter's own hooks name one.
fn event_of(hook: Hook) -> Option<HookEvent> {
    HookEvent::from_arg(hook.as_str()).filter(|event| hook_of(*event) == hook)
}

fn live_status(status: AgentStatus) -> LiveStatus {
    match status {
        AgentStatus::Idle => LiveStatus::Idle,
        AgentStatus::Busy => LiveStatus::Busy,
        _ => LiveStatus::Unknown,
    }
}

/// The `claude` CLI as viola's agent.
#[derive(Debug, Clone, Copy, Default)]
pub struct Claude;

impl Agent for Claude {
    fn program(&self) -> &'static str {
        crate::PROGRAM
    }

    fn resolve_program(
        &self,
        program: &OsStr,
        cwd: &Path,
        search: Search<'_>,
        is_file: &dyn Fn(&Path) -> bool,
    ) -> Result<PathBuf, AgentError> {
        crate::resolve_program(program, cwd, search, is_file)
    }

    fn strip(
        &self,
        inherited: &mut dyn Iterator<Item = OsString>,
        persistent: &[String],
    ) -> StripPlan {
        crate::plan_strip(inherited, persistent)
    }

    fn plugin_args(&self, dir: &Path) -> Vec<OsString> {
        vec![
            OsString::from(crate::PLUGIN_DIR_FLAG),
            dir.as_os_str().to_owned(),
        ]
    }

    fn plugin_files(&self, pinned_bin_fwd: &str) -> Vec<(&'static str, String)> {
        crate::plugin_files(pinned_bin_fwd).into()
    }

    fn is_effort_level(&self, word: &str) -> bool {
        crate::is_effort_level(word)
    }

    fn launch_flags(&self) -> Option<LaunchFlags> {
        Some(LaunchFlags {
            model_flag: crate::MODEL_FLAG,
            effort_flag: crate::EFFORT_FLAG,
            default_model: crate::DEFAULT_PAIR.0,
            default_effort: crate::DEFAULT_PAIR.1,
        })
    }

    fn resume_flag(&self) -> &'static str {
        crate::RESUME_FLAG
    }

    fn resume_args(&self, id: &str, fork: bool) -> Vec<OsString> {
        crate::resume_args(id, fork)
    }

    fn is_session_id(&self, id: &str) -> bool {
        crate::is_session_id(id)
    }

    fn hook(&self, word: &str) -> Option<Hook> {
        HookEvent::from_arg(word).map(hook_of)
    }

    fn normalise(&self, hook: Hook, bytes: &[u8]) -> Result<Normalised, AgentError> {
        let event = event_of(hook).ok_or(AgentError::NotAnEvent)?;
        crate::hook::normalise(event, bytes)
    }

    fn classify_dialog(&self, hook: Hook, bytes: &[u8]) -> Result<Option<Dialog>, AgentError> {
        let event = event_of(hook).ok_or(AgentError::NotAnEvent)?;
        let dialog = dialog::classify(event, bytes)?;
        Ok(dialog.map(|d| {
            let raised = hook_of(d.hook);
            d.contract(raised)
        }))
    }

    fn decision_body(&self, hook: Hook, input: &Value, response: &Response) -> Option<String> {
        dialog::decision_body(event_of(hook)?, input, response)
    }

    fn dialog_tool(&self, name: &str) -> Option<DialogTool> {
        dialog::DialogTool::from_name(name).map(dialog::DialogTool::contract)
    }

    fn transcript_path_ok(&self, path: &str, session_id: &str) -> bool {
        ledger::transcript_path_ok(path, session_id)
    }

    fn screen(
        &self,
        rows: u16,
        cols: u16,
        now: Instant,
        verified: bool,
    ) -> Box<dyn ScreenModel + Send> {
        Box::new(BoundScreen::new(rows, cols, now, verified))
    }

    fn paste_bound(&self) -> Duration {
        screen::PASTE_BOUND
    }

    fn local_command(&self, typed: &str) -> Option<Option<PostCondition>> {
        ledger::local_command_of(typed).map(|(_, post)| *post)
    }

    fn confirm_window(&self, post: Option<PostCondition>) -> Duration {
        match post {
            Some(PostCondition::CompactedSession) => screen::COMPACT_CONFIRM_WINDOW,
            _ => screen::CONFIRM_WINDOW_FALLBACK,
        }
    }

    fn is_submitted_form(&self, typed: &str, submitted: &str) -> bool {
        crate::hook::is_submitted_form(typed, submitted)
    }

    fn count_echoes(&self, bytes: &[u8]) -> u64 {
        let tag = ledger::ECHO_TAG.as_bytes();
        let mut count = 0;
        let mut at = 0;
        while let Some(found) = bytes[at..].windows(tag.len()).position(|w| w == tag) {
            count += 1;
            at += found + tag.len();
        }
        count
    }

    fn live_args(&self) -> &'static [&'static str] {
        &agents::ARGS
    }

    fn parse_live(&self, bytes: &[u8]) -> Result<LiveList, LiveFailure> {
        let list = agents::parse(bytes).map_err(|failure| match failure {
            AgentsFailure::Oversize => LiveFailure::Oversize,
            AgentsFailure::Malformed => LiveFailure::Malformed,
        })?;
        Ok(LiveList {
            rows: list
                .rows
                .into_iter()
                .map(|row| LiveSession {
                    pid: row.pid,
                    session_id: row.session_id,
                    status: live_status(row.status),
                })
                .collect(),
            skipped: list.skipped,
            tolerated: list.tolerated,
        })
    }

    fn child_subject(&self) -> &'static str {
        "claude-child"
    }

    fn verifies_cli(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn os(words: &[&str]) -> Vec<OsString> {
        words.iter().map(OsString::from).collect()
    }

    #[test]
    fn claude_adapter_answers_as_its_literals() {
        let agent: &dyn Agent = &Claude;
        assert_eq!(agent.program(), "claude");
        assert_eq!(
            agent.plugin_args(Path::new("/p/plugin")),
            os(&["--plugin-dir", "/p/plugin"])
        );
        assert_eq!(
            agent.launch_flags(),
            Some(LaunchFlags {
                model_flag: "--model",
                effort_flag: "--effort",
                default_model: "opus",
                default_effort: "medium",
            })
        );
        let id = "0123abcd-4567-89ef-ABCD-0123456789ab";
        assert_eq!(agent.resume_flag(), "--resume");
        assert_eq!(agent.resume_args(id, false), os(&["--resume", id]));
        assert_eq!(
            agent.resume_args(id, true),
            os(&["--resume", id, "--fork-session"])
        );
        for word in ["low", "medium", "high", "xhigh", "max"] {
            assert!(agent.is_effort_level(word), "{word}");
        }
        assert!(!agent.is_effort_level("turbo"));
        assert!(agent.is_session_id(id));
        assert!(!agent.is_session_id(&id[..35]));
        let plan = agent.strip(
            &mut os(&["PATH", "CLAUDECODE", "CLAUDE_X"]).into_iter(),
            &["CLAUDE_X".to_owned()],
        );
        assert_eq!(plan.removed_names(), "CLAUDECODE");
        assert_eq!(plan.kept_names(), "CLAUDE_X");
        let files: Vec<&str> = agent.plugin_files("/b/viola").iter().map(|f| f.0).collect();
        assert_eq!(
            files,
            [
                ".claude-plugin/plugin.json",
                "hooks/hooks.json",
                ".mcp.json"
            ]
        );
        let found = agent.resolve_program(
            OsStr::new("claude"),
            Path::new("/w"),
            Search {
                path: Some(OsStr::new("/a:/b")),
            },
            &|p: &Path| p == Path::new("/b/claude"),
        );
        assert_eq!(found, Ok(PathBuf::from("/b/claude")));
        for (word, tier) in [
            ("session-start", HookTier::Spine),
            ("user-prompt-submit", HookTier::Spine),
            ("stop", HookTier::Spine),
            ("stop-failure", HookTier::Spine),
            ("session-end", HookTier::SessionEnd),
            ("notification", HookTier::Activity),
            ("post-tool-use", HookTier::Activity),
            ("post-tool-use-failure", HookTier::Activity),
            ("pre-tool-use", HookTier::ToolGate),
            ("permission-request", HookTier::PermissionAsk),
        ] {
            let hook = agent.hook(word).expect(word);
            assert_eq!((hook.as_str(), hook.tier()), (word, tier));
        }
        assert_eq!(agent.hook("statusline"), None);
        assert_eq!(agent.live_args(), ["agents", "--json"]);
        assert_eq!(agent.paste_bound(), Duration::from_secs(5));
        assert_eq!(
            agent.confirm_window(Some(PostCondition::CompactedSession)),
            Duration::from_secs(40)
        );
        assert_eq!(agent.confirm_window(None), Duration::from_secs(10));
        assert_eq!(agent.child_subject(), "claude-child");
        assert!(agent.verifies_cli());
    }

    #[rstest::rstest]
    #[case::idle("idle", LiveStatus::Idle)]
    #[case::busy("busy", LiveStatus::Busy)]
    #[case::unknown("unknown", LiveStatus::Unknown)]
    #[case::another_word("later", LiveStatus::Unknown)]
    fn claude_live_rows_keep_pid_session_and_status(
        #[case] word: &str,
        #[case] status: LiveStatus,
    ) {
        let agent: &dyn Agent = &Claude;
        let bytes = format!(
            r#"[{{"pid":7,"sessionId":"s-1","status":"{word}","name":"a title","cwd":"/w","kind":"interactive"}},{{"sessionId":"s-2"}},3]"#
        );
        assert_eq!(
            agent.parse_live(bytes.as_bytes()),
            Ok(LiveList {
                rows: vec![
                    LiveSession {
                        pid: Some(7),
                        session_id: "s-1".to_owned(),
                        status,
                    },
                    LiveSession {
                        pid: None,
                        session_id: "s-2".to_owned(),
                        status: LiveStatus::Unknown,
                    },
                ],
                skipped: 1,
                tolerated: 0,
            })
        );
        assert_eq!(agent.parse_live(b"{}"), Err(LiveFailure::Malformed));
    }
}
