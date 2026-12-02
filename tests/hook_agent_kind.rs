//! `viola hook --agent` (architecture [Hook Contract]): a word outside the closed set is clap's
//! error, which the hook keeps silent — exit 0, empty streams, nothing read and nothing written —
//! and `--agent claude` answers as a hook naming no agent does.

#[allow(dead_code)]
mod support;

use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::process::{Output, Stdio};

use rstest::rstest;
use serde_json::Value;
use support::events::{boot, events, wait_events};
use support::home::{StampedHome, stamped_home};

const START: &[u8] =
    br#"{"hook_event_name":"SessionStart","session_id":"s-9","source":"startup","canary":"canary-chain-value-5c1e"}"#;

/// `viola hook <args>` as the wrapped session `builder` at `dir`, `stdin` written whole.
fn hook(dir: &Path, args: &[&str], stdin: &[u8]) -> Output {
    let mut command = support::tied::viola();
    command
        .arg("hook")
        .args(args)
        .env("VIOLA_NAME", "builder")
        .env("VIOLA_DIR", dir)
        .env_remove("VIOLA_BIN")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().expect("viola hook");
    let mut input = child.stdin.take().expect("stdin");
    let _ = input.write_all(stdin);
    drop(input);
    child.wait_with_output().expect("viola hook exits")
}

fn len(path: &Path) -> u64 {
    fs::metadata(path).map_or(0, |m| m.len())
}

#[rstest]
fn hook_given_an_agent_word_outside_the_set_exits_silently_and_reads_nothing(
    stamped_home: StampedHome,
) {
    let wrapper = boot(stamped_home, None, &[]);
    let dir = wrapper.instance_dir();
    let log = dir.join("events.ndjson");
    let role = wrapper
        .home()
        .join("diagnostics")
        .join("hook-builder.ndjson");
    // The boot hook's last line lands after the session-start event `boot` waits on.
    support::fake::wait_for(&role, "the boot hook's hook-decision", |lines| {
        lines
            .iter()
            .any(|l| l["event"] == "hook-decision" && l["hook_event"] == "session-start")
    });
    let (log_before, role_before) = (len(&log), len(&role));

    let out = hook(
        &dir,
        &["stop", "--agent", "agy"],
        br#"{"last_assistant_message":"x"}"#,
    );
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stdout.is_empty(), "{:?}", out.stdout);
    assert!(out.stderr.is_empty(), "{:?}", out.stderr);
    assert_eq!(len(&log), log_before, "a line reached the events log");
    assert_eq!(
        len(&role),
        role_before,
        "a line reached the hook's role file"
    );
    assert_eq!(wrapper.stop().code(), Some(0));
}

#[rstest]
fn hook_given_agent_generic_exits_silently_without_writes(stamped_home: StampedHome) {
    let wrapper = boot(stamped_home, None, &[]);
    let dir = wrapper.instance_dir();
    let log = dir.join("events.ndjson");
    let role = wrapper
        .home()
        .join("diagnostics")
        .join("hook-builder.ndjson");
    support::fake::wait_for(&role, "the boot hook's hook-decision", |lines| {
        lines
            .iter()
            .any(|l| l["event"] == "hook-decision" && l["hook_event"] == "session-start")
    });
    let (log_before, role_before) = (len(&log), len(&role));

    let out = hook(
        &dir,
        &["stop", "--agent", "generic"],
        br#"{"last_assistant_message":"x"}"#,
    );
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stdout.is_empty(), "{:?}", out.stdout);
    assert!(out.stderr.is_empty(), "{:?}", out.stderr);
    assert_eq!(len(&log), log_before, "a line reached the events log");
    assert_eq!(
        len(&role),
        role_before,
        "a line reached the hook's role file"
    );
    assert_eq!(wrapper.stop().code(), Some(0));
}

/// The data of each `session-start` line of the log.
fn starts(lines: &[Value]) -> Vec<Value> {
    lines
        .iter()
        .filter(|l| l["kind"] == "session-start")
        .map(|l| l["data"].clone())
        .collect()
}

#[rstest]
fn hook_given_agent_claude_answers_as_with_none(stamped_home: StampedHome) {
    let wrapper = boot(stamped_home, None, &[]);
    let dir = wrapper.instance_dir();
    let booted = starts(&events(&dir)).len();

    let bare = hook(&dir, &["session-start"], START);
    let given = hook(&dir, &["session-start", "--agent", "claude"], START);
    for out in [&bare, &given] {
        assert_eq!(out.status.code(), Some(0));
        assert!(out.stdout.is_empty(), "{:?}", out.stdout);
        assert!(out.stderr.is_empty(), "{:?}", out.stderr);
    }
    let lines = wait_events(&dir, "the two session-start lines", |l| {
        starts(l).len() >= booted + 2
    });
    let added = &starts(&lines)[booted..];
    assert_eq!(added.len(), 2, "{added:?}");
    assert_eq!(added[0], added[1]);
    assert_eq!(wrapper.stop().code(), Some(0));
}
