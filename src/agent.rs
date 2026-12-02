//! The one place the root bin chooses an agent: every decision about the agent a session runs goes
//! through the adapter of its kind, [`adapter_of`]; [`adapter`] is the default kind's.

use std::ffi::OsString;

use viola_agent::{Agent, AgentKind, StripPlan};

/// The adapter a start reaches through when it names no agent.
pub(crate) fn adapter() -> &'static dyn Agent {
    adapter_of(AgentKind::Claude)
}

/// The adapter of `kind`: the one selection point.
pub(crate) fn adapter_of(kind: AgentKind) -> &'static dyn Agent {
    match kind {
        AgentKind::Claude => &viola_agent_claude::Claude,
        AgentKind::Generic => &viola_agent_generic::Generic,
    }
}

/// `--agent`'s value parser: a word of the closed set, else clap's usage refusal.
pub(crate) fn parse_agent(word: &str) -> Result<AgentKind, String> {
    AgentKind::from_word(word).ok_or_else(|| "an agent is one of claude, generic".to_owned())
}

/// What a child of `kind` loses from its environment, by name: its adapter's own strip joined with
/// viola's every-adapter floor, every inherited `CLAUDE*` name, so no child inherits the parent
/// session's identity. The `claude_env_keep` list is Claude's own: a child of another kind loses
/// a kept name too.
pub(crate) fn child_strip(
    kind: AgentKind,
    inherited: &[OsString],
    persistent: &[String],
) -> StripPlan {
    let keeps = matches!(kind, AgentKind::Claude);
    let own = adapter_of(kind).strip(&mut inherited.iter().cloned(), persistent);
    with_floor(own, inherited, persistent, keeps)
}

fn with_floor(
    own: StripPlan,
    inherited: &[OsString],
    persistent: &[String],
    keeps: bool,
) -> StripPlan {
    let mut plan = own;
    plan = joined(inherited, plan, floor(inherited, persistent, keeps));
    plan
}

/// The every-adapter floor: every inherited `CLAUDE*` name, the persistent ones kept only when
/// `keeps` (the identity names never).
fn floor(inherited: &[OsString], persistent: &[String], keeps: bool) -> StripPlan {
    let mut kept: &[String] = persistent;
    kept = if keeps { kept } else { &[] };
    viola_agent_claude::plan_strip(inherited.iter().cloned(), kept)
}

/// Every name either plan removes, once, in inherited order; a name kept by either and removed by
/// neither stays kept.
fn joined(inherited: &[OsString], own: StripPlan, floor: StripPlan) -> StripPlan {
    let removes = |name: &OsString| own.remove.contains(name) || floor.remove.contains(name);
    let mut plan = StripPlan::default();
    for name in inherited {
        if removes(name) && !plan.remove.contains(name) {
            plan.remove.push(name.clone());
        }
    }
    for name in own.kept.iter().chain(&floor.kept) {
        if !removes(&OsString::from(name)) && !plan.kept.contains(name) {
            plan.kept.push(name.clone());
        }
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(list: &[&str]) -> Vec<OsString> {
        list.iter().map(OsString::from).collect()
    }

    fn owned(list: &[&str]) -> Vec<String> {
        list.iter().map(|name| (*name).to_owned()).collect()
    }

    /// The thirteen identity names, a literal copy.
    const FLOOR: [&str; 13] = [
        "CLAUDECODE",
        "CLAUDE_CODE_BRIDGE_SESSION_ID",
        "CLAUDE_CODE_CHILD_NOTES_DIR",
        "CLAUDE_CODE_CHILD_SESSION",
        "CLAUDE_CODE_ENTRYPOINT",
        "CLAUDE_CODE_EXECPATH",
        "CLAUDE_CODE_LAUNCHED_BY_SESSION_IDS",
        "CLAUDE_CODE_MESSAGING_SOCKET",
        "CLAUDE_CODE_MESSAGING_TOKEN",
        "CLAUDE_CODE_SESSION_ATTENDED",
        "CLAUDE_CODE_SESSION_ID",
        "CLAUDE_EFFORT",
        "CLAUDE_PID",
    ];

    #[test]
    fn child_strip_of_claude_removes_the_claude_set_and_keeps_a_kept_name() {
        let mut inherited = names(&["PATH", "CLAUDE_KEPT", "CLAUDE_X", "HOME"]);
        inherited.extend(names(&FLOOR));
        let plan = child_strip(
            AgentKind::Claude,
            &inherited,
            &owned(&["CLAUDE_KEPT", "CLAUDE_PID", "CLAUDE_CODE_SESSION_ID"]),
        );
        let mut removed = names(&["CLAUDE_X"]);
        removed.extend(names(&FLOOR));
        assert_eq!(plan.remove, removed);
        assert_eq!(plan.kept, owned(&["CLAUDE_KEPT"]));
    }

    #[test]
    fn floor_without_the_keep_list_removes_every_claude_name_kept_or_not() {
        let inherited = names(&["CLAUDE_KEPT", "PATH", "CLAUDE_X", "CLAUDE_PID"]);
        let plan = floor(&inherited, &owned(&["CLAUDE_KEPT", "CLAUDE_PID"]), false);
        assert_eq!(
            plan.remove,
            names(&["CLAUDE_KEPT", "CLAUDE_X", "CLAUDE_PID"])
        );
        assert!(plan.kept.is_empty(), "{:?}", plan.kept);
    }

    #[test]
    fn floor_leaves_every_name_outside_the_claude_prefix() {
        let inherited = names(&["PATH", "HOME", "VIOLA_NAME", "ANTIGRAVITY_X"]);
        for keeps in [true, false] {
            let plan = floor(&inherited, &owned(&["PATH"]), keeps);
            assert_eq!(plan, StripPlan::default(), "{keeps}");
        }
    }

    #[test]
    fn child_strip_joins_the_adapter_set_and_the_floor_once_each() {
        let inherited = names(&[
            "PATH",
            "ANTIGRAVITY_X",
            "CLAUDE_PID",
            "CLAUDE_CODE_SESSION_ID",
            "CLAUDE_X",
            "HOME",
        ]);
        let own = StripPlan {
            remove: names(&["ANTIGRAVITY_X", "CLAUDE_PID"]),
            kept: Vec::new(),
        };
        let plan = with_floor(own, &inherited, &owned(&["CLAUDE_X"]), false);
        assert_eq!(
            plan.remove,
            names(&[
                "ANTIGRAVITY_X",
                "CLAUDE_PID",
                "CLAUDE_CODE_SESSION_ID",
                "CLAUDE_X",
            ])
        );
        assert!(plan.kept.is_empty(), "{:?}", plan.kept);
    }

    #[test]
    fn child_strip_of_generic_removes_every_claude_name_ignoring_keep_list() {
        let mut inherited = names(&["PATH", "CLAUDE_KEPT", "CLAUDE_X", "HOME"]);
        inherited.extend(names(&FLOOR));
        let plan = child_strip(
            AgentKind::Generic,
            &inherited,
            &owned(&["CLAUDE_KEPT", "CLAUDE_X", "CLAUDE_PID"]),
        );
        let mut removed = names(&["CLAUDE_KEPT", "CLAUDE_X"]);
        removed.extend(names(&FLOOR));
        assert_eq!(plan.remove, removed);
        assert!(plan.kept.is_empty(), "{:?}", plan.kept);
    }
}
