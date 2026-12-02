//! The `run` wrapper's process side: its role lines, the persistent-environment read behind the
//! R8 strip, where the child's program is looked up, the version gate, and the wheel.

pub(crate) mod agents;
pub(crate) mod auto_verify;
pub(crate) mod dialog;
mod env;
pub(crate) mod gate;
pub(crate) mod launch;
pub(crate) mod links;
pub(crate) mod send;
pub(crate) mod snapshot;
pub(crate) mod switch;
pub(crate) mod version_gate;
pub(crate) mod wait;
pub(crate) mod wheel;
pub(crate) mod window;

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use viola_agent::{Agent, AgentError, LaunchFlags, Search, StripPlan};
use viola_core::obs::ObsEvent;
use viola_core::{SERVICE_NAME, VERSION, ViolaName, obs_event};
use viola_pty::Exit;
use viola_state::pin::Pinned;

pub(crate) use env::persistent_names;

/// The first snapshot the `links` and `snapshot` test modules start from.
#[cfg(test)]
pub(crate) fn first() -> viola_state::snapshot::InstanceSnapshot {
    viola_state::snapshot::InstanceSnapshot {
        endpoint: None,
        pid: 1,
        started_at: "s".to_owned(),
        pinned_bin: "b".to_owned(),
        cli_verified: true,
        cli_version: None,
        wheel: viola_state::snapshot::Wheel::Driver,
        links: Vec::new(),
        child_pid: None,
        pending_dialog: None,
        cwd: None,
        agent_session_id: None,
        lineage: None,
        launch: None,
        window: None,
    }
}

pub(crate) fn log_self_start() {
    obs_event!(
        INFO,
        ObsEvent::ProcessStart,
        subject = "self",
        service_name = SERVICE_NAME,
        version = VERSION,
        os = std::env::consts::OS,
        pid = std::process::id(),
        endpoint_kind = viola_channel::ENDPOINT_KIND,
    );
}

/// Names only: the stripped and kept `CLAUDE*` names, never a value (obs-plan D-14); the version
/// gate's reading beside them.
pub(crate) fn log_child_start(
    subject: &'static str,
    child_pid: Option<u32>,
    strip: &StripPlan,
    cli_version: Option<&str>,
    cli_verified: bool,
) {
    let stripped = strip.removed_names();
    let kept = strip.kept_names();
    obs_event!(
        INFO,
        ObsEvent::ProcessStart,
        subject = subject,
        child_pid = child_pid,
        pty_backend = viola_pty::pty_backend(),
        env_stripped_count = strip.count(),
        env_stripped_known = Some(stripped.as_str()).filter(|s| !s.is_empty()),
        env_kept = Some(kept.as_str()).filter(|s| !s.is_empty()),
        cli_version = cli_version,
        cli_verified = cli_verified,
    );
}

pub(crate) fn log_child_exit(subject: &'static str, exit: Exit) {
    obs_event!(
        INFO,
        ObsEvent::ProcessExit,
        subject = subject,
        child_exit_status = exit.code,
        exit_source = exit.source.as_str(),
    );
}

pub(crate) fn log_self_exit(exit_code: u8, detail: Option<&'static str>) {
    let duration_ms = crate::obs::duration_ms();
    match detail {
        Some(detail) => obs_event!(
            ERROR,
            ObsEvent::ProcessExit,
            subject = "self",
            exit_code = exit_code,
            detail = detail,
            duration_ms = duration_ms,
        ),
        None => obs_event!(
            INFO,
            ObsEvent::ProcessExit,
            subject = "self",
            exit_code = exit_code,
            duration_ms = duration_ms,
        ),
    }
}

/// What the child is started with beyond the inherited environment: the `VIOLA_*` names, the
/// pinned dir first on `PATH`, and the plugin folder and the pair ahead of the caller's arguments
/// (architecture §Occupied Resources → Environment variables).
pub(crate) struct ChildLaunch {
    pub(crate) env_set: Vec<(OsString, OsString)>,
    pub(crate) args: Vec<OsString>,
}

/// `plugin_args` are the adapter's words that hand it the plugin folder; `pair` is the adapter's
/// declared flags with the pair it names, `None` for an adapter that declares none, which is then
/// handed no pair.
pub(crate) fn child_launch(
    name: &ViolaName,
    instance_dir: &Path,
    pinned: &Pinned,
    plugin_args: Vec<OsString>,
    inherited_path: Option<OsString>,
    pair: Option<(&LaunchFlags, &launch::Pair)>,
    user_args: &[OsString],
) -> ChildLaunch {
    let pinned_dir = pinned.path.parent().unwrap_or(&pinned.path).to_path_buf();
    let path = match inherited_path.filter(|p| !p.is_empty()) {
        Some(inherited) => {
            let dirs = std::iter::once(pinned_dir).chain(std::env::split_paths(&inherited));
            std::env::join_paths(dirs).unwrap_or(inherited)
        }
        None => pinned_dir.into_os_string(),
    };
    let env_set = vec![
        ("VIOLA_NAME".into(), OsString::from(name.as_ref())),
        ("VIOLA_DIR".into(), instance_dir.as_os_str().to_owned()),
        ("VIOLA_BIN".into(), OsString::from(&pinned.path_fwd)),
        ("PATH".into(), path),
    ];
    let mut args = plugin_args;
    if let Some((flags, pair)) = pair
        && let (Some(model), Some(effort)) = (pair.model.as_deref(), pair.effort.as_deref())
    {
        args.extend(flags.args(model, effort));
    }
    args.extend_from_slice(user_args);
    ChildLaunch { env_set, args }
}

/// The program after `--`, looked up by viola itself (never by portable-pty's own search) against
/// this process's `PATH`, using `agent`'s resolution rule.
pub(crate) fn resolve_program_for(
    agent: &dyn Agent,
    program: &OsStr,
    cwd: &Path,
) -> Result<PathBuf, AgentError> {
    let path = std::env::var_os("PATH");
    let search = Search {
        path: path.as_deref(),
    };
    agent.resolve_program(program, cwd, search, &|p: &Path| p.is_file())
}

/// The program after `--`, looked up through the default adapter against this process's `PATH`.
pub(crate) fn resolve_program(program: &OsStr, cwd: &Path) -> Result<PathBuf, AgentError> {
    resolve_program_for(crate::agent::adapter(), program, cwd)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pinned(exe: &Path) -> Pinned {
        Pinned {
            key: "0.1.0-0123456789abcdef".to_owned(),
            path_fwd: exe.to_string_lossy().replace('\\', "/"),
            path: exe.to_path_buf(),
        }
    }

    fn pair() -> launch::Pair {
        launch::Pair {
            model: Some("haiku".to_owned()),
            effort: Some("low".to_owned()),
            agent: None,
        }
    }

    fn plugin(dir: &Path) -> Vec<OsString> {
        crate::agent::adapter().plugin_args(dir)
    }

    fn flags() -> LaunchFlags {
        crate::agent::adapter()
            .launch_flags()
            .expect("claude declares its flags")
    }

    fn pair_words() -> [OsString; 4] {
        ["--model", "haiku", "--effort", "low"].map(OsString::from)
    }

    fn env(launch: &ChildLaunch, key: &str) -> OsString {
        launch
            .env_set
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
            .expect(key)
    }

    #[test]
    fn spawn_env_sets_viola_names_and_prefixes_path() {
        let home = std::env::temp_dir().join("viola-home");
        let instance_dir = home.join("instances").join("builder");
        let pin_dir = home.join("bin").join("0.1.0-0123456789abcdef");
        let exe = pin_dir.join("viola.exe");
        let plugin_dir = home.join("plugin").join("0.1.0-0123456789abcdef");
        let elsewhere = std::env::temp_dir().join("elsewhere");
        let inherited = std::env::join_paths([&elsewhere]).expect("path");
        let name = ViolaName::try_new("builder".to_owned()).expect("valid");
        let user_args = [OsString::from("--receipt"), OsString::from("r")];

        let launch = child_launch(
            &name,
            &instance_dir,
            &pinned(&exe),
            plugin(&plugin_dir),
            Some(inherited),
            Some((&flags(), &pair())),
            &user_args,
        );
        assert_eq!(env(&launch, "VIOLA_NAME"), "builder");
        let dir = PathBuf::from(env(&launch, "VIOLA_DIR"));
        assert_eq!(dir, instance_dir);
        assert_eq!(dir.parent().and_then(Path::parent), Some(home.as_path()));
        let bin = env(&launch, "VIOLA_BIN").into_string().expect("utf-8");
        assert!(!bin.contains('\\'));
        assert!(bin.ends_with("/bin/0.1.0-0123456789abcdef/viola.exe"));
        let path: Vec<PathBuf> = std::env::split_paths(&env(&launch, "PATH")).collect();
        assert_eq!(path, [pin_dir, elsewhere]);
        assert_eq!(launch.env_set.len(), 4);
        assert_eq!(
            launch.args,
            [
                OsString::from("--plugin-dir"),
                plugin_dir.into_os_string(),
                OsString::from("--model"),
                OsString::from("haiku"),
                OsString::from("--effort"),
                OsString::from("low"),
                OsString::from("--receipt"),
                OsString::from("r"),
            ]
        );
    }

    #[test]
    fn spawn_env_without_an_inherited_path_puts_only_the_pinned_dir() {
        let pin_dir = std::env::temp_dir().join("bin").join("k");
        let name = ViolaName::try_new("builder".to_owned()).expect("valid");
        for inherited in [None, Some(OsString::new())] {
            let launch = child_launch(
                &name,
                Path::new("d"),
                &pinned(&pin_dir.join("viola")),
                plugin(Path::new("p")),
                inherited,
                Some((&flags(), &pair())),
                &[],
            );
            assert_eq!(env(&launch, "PATH"), pin_dir.as_os_str());
            let mut expected = vec![OsString::from("--plugin-dir"), OsString::from("p")];
            expected.extend(pair_words());
            assert_eq!(launch.args, expected);
        }
    }

    /// A revived start's `--resume` words are the caller's arguments: they follow the plugin dir,
    /// and no settings file is handed to the child.
    #[test]
    fn child_launch_passes_no_settings_flag() {
        let name = ViolaName::try_new("builder".to_owned()).expect("valid");
        let exe = std::env::temp_dir().join("bin").join("k").join("viola");
        for user_args in [
            vec![OsString::from("--resume"), OsString::from("id")],
            Vec::new(),
        ] {
            let args = child_launch(
                &name,
                Path::new("d"),
                &pinned(&exe),
                plugin(Path::new("p")),
                None,
                Some((&flags(), &pair())),
                &user_args,
            )
            .args;
            let mut expected = vec![OsString::from("--plugin-dir"), OsString::from("p")];
            expected.extend(pair_words());
            expected.extend(user_args.iter().cloned());
            assert_eq!(args, expected);
            assert!(!args.iter().any(|a| a == "--settings"));
        }
    }

    /// The pair stands right after the plugin flag, ahead of every caller's word, a revive's
    /// `--resume` among them.
    #[test]
    fn child_launch_hands_the_pair_after_the_plugin_flag() {
        let name = ViolaName::try_new("builder".to_owned()).expect("valid");
        let exe = std::env::temp_dir().join("bin").join("k").join("viola");
        let user_args = [
            OsString::from("--resume"),
            OsString::from("id"),
            OsString::from("--fork-session"),
        ];
        let args = child_launch(
            &name,
            Path::new("d"),
            &pinned(&exe),
            plugin(Path::new("p")),
            None,
            Some((
                &flags(),
                &launch::Pair {
                    model: Some("claude-opus-5-5".to_owned()),
                    effort: Some("xhigh".to_owned()),
                    agent: None,
                },
            )),
            &user_args,
        )
        .args;
        assert_eq!(
            args,
            [
                "--plugin-dir",
                "p",
                "--model",
                "claude-opus-5-5",
                "--effort",
                "xhigh",
                "--resume",
                "id",
                "--fork-session",
            ]
            .map(OsString::from)
        );
    }

    /// An adapter that declares no model or effort flags is handed the plugin words and the
    /// caller's words alone.
    #[test]
    fn child_launch_with_no_declared_flags_hands_no_pair() {
        let name = ViolaName::try_new("builder".to_owned()).expect("valid");
        let exe = std::env::temp_dir().join("bin").join("k").join("viola");
        let args = child_launch(
            &name,
            Path::new("d"),
            &pinned(&exe),
            plugin(Path::new("p")),
            None,
            None,
            &[OsString::from("--model"), OsString::from("x")],
        )
        .args;
        assert_eq!(
            args,
            ["--plugin-dir", "p", "--model", "x"].map(OsString::from)
        );
    }

    #[test]
    fn child_launch_for_generic_passes_zero_plugin_or_pair_flags() {
        let name = ViolaName::try_new("worker".to_owned()).expect("valid");
        let exe = std::env::temp_dir().join("bin").join("k").join("viola");
        let args = child_launch(
            &name,
            Path::new("d"),
            &pinned(&exe),
            viola_agent_generic::Generic.plugin_args(Path::new("p")),
            None,
            None,
            &[
                OsString::from("--model"),
                OsString::from("x"),
                OsString::from("--effort"),
                OsString::from("high"),
            ],
        )
        .args;
        assert_eq!(
            args,
            ["--model", "x", "--effort", "high"].map(OsString::from)
        );
    }
}
