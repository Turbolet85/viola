//! The Claude adapter: the agent contract answered by this crate's own items.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use viola_agent::{Agent, AgentError, Search, StripPlan};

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

    fn default_pair(&self) -> (&'static str, &'static str) {
        crate::DEFAULT_PAIR
    }

    fn is_effort_level(&self, word: &str) -> bool {
        crate::is_effort_level(word)
    }

    fn launch_flags(&self) -> (&'static str, &'static str) {
        (crate::MODEL_FLAG, crate::EFFORT_FLAG)
    }

    fn launch_args(&self, model: &str, effort: &str) -> Vec<OsString> {
        crate::launch_args(model, effort)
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
        assert_eq!(agent.default_pair(), ("opus", "medium"));
        assert_eq!(agent.launch_flags(), ("--model", "--effort"));
        assert_eq!(
            agent.launch_args("opus", "medium"),
            os(&["--model", "opus", "--effort", "medium"])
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
    }
}
