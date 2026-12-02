//! End-to-end integration tests for `viola run/open --agent generic` (capability `v3-07`).
//! Every test runs with a test-scoped `PATH` holding only planted stand-ins (`claude`, `foot`,
//! `hyprctl`, and the generic stand-in program), never touching host binaries or host sessions.

#[allow(dead_code)]
mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Instant;

use serde_json::{Value, json};
use support::cli::{Running, viola_on};
use support::events::{events, wait_events};
use support::fake::FAKE;
use support::home::{
    SOCKET_ROOT_VAR, SocketRoot, TestHome, USER_HOME_VAR, private_dir, process_start,
    snapshot_data, workspace_path,
};
use support::hygiene::load_schema;
use support::ndjson::read_lines;
use support::piped::Piped;
use support::terminal::end_trees;
use support::verify::{seed_user_home, user_home_of};
use support::watch::{WITHIN, Watch};
use viola_state::replay::{Recovered, read_snapshot_or_replay};
use viola_state::snapshot::{Launch, Lineage, Wheel, Window};

const ADDRESS: &str = "0x555aa16bde50";

fn plant_fake(bin: &Path, name: &str) -> PathBuf {
    let dst = bin.join(name);
    if fs::hard_link(FAKE, &dst).is_err() {
        fs::copy(FAKE, &dst).expect("copy fake stand-in");
    }
    dst
}

fn plant_hyprctl(bin: &Path, mode: &str) {
    let set = bin.join("hyprctl-set");
    fs::create_dir_all(&set).expect("hyprctl set dir");
    for fixture in fs::read_dir(workspace_path("fixtures/hyprland/0.56.2")).expect("fixtures") {
        let fixture = fixture.expect("fixture").path();
        fs::copy(&fixture, set.join(fixture.file_name().expect("name"))).expect("copy fixture");
    }
    fs::write(bin.join("hyprctl-mode"), mode).expect("hyprctl mode");
    plant_fake(bin, "hyprctl");
}

fn write_script(path: &Path, body: &str) {
    fs::write(path, body).expect("write script");
    fs::set_permissions(path, fs::Permissions::from_mode(0o700)).expect("chmod script");
}

fn assert_diag_schema_valid(home: &Path) {
    let schema = load_schema(&workspace_path("schemas/diag-line.v1.json"));
    let validator = jsonschema::validator_for(&schema).expect("valid schema");
    let Ok(files) = fs::read_dir(home.join("diagnostics")) else {
        return;
    };
    for file in files {
        for line in read_lines(&file.expect("role file").path()) {
            assert!(validator.is_valid(&line), "invalid diag line: {line}");
        }
    }
}

struct TerminalGuard(PathBuf);

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let Some(pid) = fs::read_to_string(self.0.join("foot-pid"))
            .ok()
            .and_then(|text| text.trim().parse::<u32>().ok())
        else {
            return;
        };
        let Some(started) = process_start(pid) else {
            return;
        };
        end_trees(&[(pid, started)], &[("foot", pid)]);
    }
}

#[test]
fn generic_run_injects_zero_viola_bytes_flags_plugins_probes_or_stamps() {
    let home = TestHome::new();
    let root = SocketRoot::new();
    let bin = home.scratch().join("bin");
    fs::create_dir_all(&bin).expect("bin dir");
    plant_fake(&bin, "claude");
    plant_hyprctl(&bin, "absent");

    // Usage refusal for --model / --effort before `--` happens before home creation.
    for bad in [
        &[
            "run",
            "worker",
            "--agent",
            "generic",
            "--model",
            "opus",
            "--",
            "worker-prog",
        ][..],
        &[
            "run",
            "worker",
            "--agent",
            "generic",
            "--effort",
            "high",
            "--",
            "worker-prog",
        ],
    ] {
        let ran = viola_on(&bin, home.path(), bad, None, None);
        assert_eq!(ran.code, Some(2), "{bad:?}: {}", ran.stderr);
        assert!(ran.stdout.is_empty());
        assert!(!ran.stderr.contains("opus"), "{}", ran.stderr);
        assert!(!home.path().exists(), "home created on usage refusal");
    }

    let argv_dump = home.scratch().join("argv.txt");
    let worker_bin = bin.join("worker-prog");
    write_script(
        &worker_bin,
        &format!(
            "#!/bin/sh\nfor a in \"$@\"; do printf '%s\\n' \"$a\"; done > \"{}\"\nprintf 'EXACT_WORKER_OUTPUT\\n'\n",
            argv_dump.display()
        ),
    );

    let mut cmd = support::tied::viola();
    cmd.arg("--home")
        .arg(home.path())
        .args([
            "run",
            "worker",
            "--agent",
            "generic",
            "--",
            "worker-prog",
            "--model",
            "child-model",
            "--effort=child-effort",
        ])
        .env("PATH", &bin)
        .env(USER_HOME_VAR, support::home::unmade_user_home(home.path()))
        .env(SOCKET_ROOT_VAR, root.path());
    let output = Piped::spawn(&mut cmd).finish();
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout).replace('\r', "");
    assert_eq!(stdout, "EXACT_WORKER_OUTPUT\n");
    assert!(output.stderr.is_empty(), "{:?}", output.stderr);

    let received: Vec<String> = fs::read_to_string(&argv_dump)
        .expect("argv dump")
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(
        received,
        ["--model", "child-model", "--effort=child-effort"]
    );
    assert!(
        !received.iter().any(|a| a == "--plugin-dir"),
        "unexpected plugin flag: {received:?}"
    );
    assert!(
        !home.path().join("plugin").exists(),
        "generic must write zero plugin files"
    );
    assert!(
        !home.path().join("ledger").join("stamps.json").exists(),
        "generic must write zero stamps"
    );

    let lines = read_lines(&home.path().join("diagnostics").join("run-worker.ndjson"));
    assert!(lines.iter().any(|l| {
        l["event"] == "process-start"
            && l["subject"] == "generic-child"
            && l["cli_verified"] == false
            && l.get("cli_version").is_none()
    }));
    assert!(
        lines
            .iter()
            .any(|l| l["event"] == "process-exit" && l["subject"] == "generic-child")
    );
    assert!(
        !lines
            .iter()
            .any(|l| l["subject"] == "version-probe" || l["event"] == "trust-record"),
        "unexpected Claude probes/trust lines: {lines:?}"
    );
    assert_diag_schema_valid(home.path());
}

#[test]
fn generic_run_strips_all_claude_env_ignoring_claude_env_keep() {
    let home = TestHome::new();
    let root = SocketRoot::new();
    let bin = home.scratch().join("bin");
    fs::create_dir_all(&bin).expect("bin dir");
    plant_fake(&bin, "claude");
    plant_hyprctl(&bin, "absent");

    private_dir(home.path(), "home");
    fs::write(
        home.path().join("config.json"),
        r#"{"v":1,"claude_env_keep":["CLAUDE_KEPT","CLAUDE_X"]}"#,
    )
    .expect("config");

    let env_dump = home.scratch().join("env.txt");
    let worker_bin = bin.join("env-worker");
    write_script(
        &worker_bin,
        &format!(
            "#!/bin/sh\nprintf 'CLAUDECODE=%s\\nCLAUDE_PID=%s\\nCLAUDE_KEPT=%s\\nCLAUDE_X=%s\\nOTHER_KEEP=%s\\n' \
             \"${{CLAUDECODE:-}}\" \"${{CLAUDE_PID:-}}\" \"${{CLAUDE_KEPT:-}}\" \"${{CLAUDE_X:-}}\" \"${{OTHER_KEEP:-}}\" > \"{}\"\n",
            env_dump.display()
        ),
    );

    let mut cmd = support::tied::viola();
    cmd.arg("--home")
        .arg(home.path())
        .args(["run", "worker", "--agent", "generic", "--", "env-worker"])
        .env("PATH", &bin)
        .env(USER_HOME_VAR, support::home::unmade_user_home(home.path()))
        .env(SOCKET_ROOT_VAR, root.path())
        .env("CLAUDECODE", "1")
        .env("CLAUDE_PID", "99999")
        .env("CLAUDE_KEPT", "should-be-stripped")
        .env("CLAUDE_X", "also-stripped")
        .env("OTHER_KEEP", "preserved");
    let output = Piped::spawn(&mut cmd).finish();
    assert_eq!(output.status.code(), Some(0));

    let dumped = fs::read_to_string(&env_dump).expect("env dump");
    assert_eq!(
        dumped,
        "CLAUDECODE=\nCLAUDE_PID=\nCLAUDE_KEPT=\nCLAUDE_X=\nOTHER_KEEP=preserved\n"
    );
}

#[test]
fn generic_worker_wheel_list_and_refusals() {
    let home = TestHome::new();
    let root = SocketRoot::new();
    let bin = home.scratch().join("bin");
    fs::create_dir_all(&bin).expect("bin dir");
    plant_fake(&bin, "claude");
    plant_fake(&bin, "viola-generic-stand-in");
    plant_hyprctl(&bin, "absent");

    let receipt = home.scratch().join("worker.receipt.ndjson");
    let mut cmd = support::tied::viola();
    cmd.arg("--home")
        .arg(home.path())
        .args([
            "run",
            "worker",
            "--agent",
            "generic",
            "--",
            "viola-generic-stand-in",
            "--receipt",
        ])
        .arg(&receipt)
        .env("PATH", &bin)
        .env(USER_HOME_VAR, support::home::unmade_user_home(home.path()))
        .env(SOCKET_ROOT_VAR, root.path());
    let mut piped = Piped::spawn(&mut cmd);

    let instance_dir = home.path().join("instances").join("worker");
    let watch = Watch::start("generic-start");
    let deadline = Instant::now() + WITHIN;
    while !fs::read_to_string(&receipt)
        .unwrap_or_default()
        .contains("\"kind\":\"start\"")
        || snapshot_data(&instance_dir)
            .and_then(|d| d["child_pid"].as_u64())
            .is_none()
    {
        watch.note("waiting for generic stand-in start");
        watch.deadline_check(deadline, "generic stand-in never started");
        std::thread::yield_now();
    }

    // `viola list` (plain + JSON) on isolated stand-in PATH.
    let list_json = viola_on(&bin, home.path(), &["list", "--json"], None, None);
    assert_eq!(list_json.code, Some(0), "{}", list_json.stderr);
    let doc: Value = serde_json::from_str(&list_json.stdout).expect("list json");
    let item = &doc["ok"]["items"][0];
    assert_eq!(item["name"], "worker");
    assert_eq!(item["wrapped"], true);
    assert_eq!(item["liveness"], "live");
    assert_eq!(item["wheel"], "driver");
    assert_eq!(item["cli_verified"], false);
    assert!(item.get("cli_version").is_none());
    assert!(item.get("model").is_none());
    assert!(item.get("effort").is_none());

    let list_plain = viola_on(&bin, home.path(), &["list"], None, None);
    assert_eq!(list_plain.code, Some(0), "{}", list_plain.stderr);
    assert!(
        list_plain.stdout.contains("worker"),
        "{}",
        list_plain.stdout
    );

    // Human-wins wheel: pause, driver-release refusal, human release, human keystroke, release.
    let paused = viola_on(
        &bin,
        home.path(),
        &["pause", "worker", "--json"],
        None,
        None,
    );
    assert_eq!(paused.code, Some(0), "{}", paused.stderr);
    assert_eq!(
        snapshot_data(&instance_dir).expect("snap")["wheel"],
        "human"
    );

    let driver_release = viola_on(
        &bin,
        home.path(),
        &["release", "worker", "--json"],
        None,
        Some("overseer"),
    );
    assert_eq!(driver_release.code, Some(20), "{}", driver_release.stdout);
    let rel_doc: Value = serde_json::from_str(&driver_release.stdout).expect("release fault");
    assert_eq!(rel_doc["error"], "wrapper-fault");
    assert_eq!(rel_doc["detail"]["data"]["reason"], "release-from-driver");
    assert_eq!(
        snapshot_data(&instance_dir).expect("snap")["wheel"],
        "human"
    );

    let human_release = viola_on(
        &bin,
        home.path(),
        &["release", "worker", "--json"],
        None,
        None,
    );
    assert_eq!(human_release.code, Some(0), "{}", human_release.stderr);
    assert_eq!(
        snapshot_data(&instance_dir).expect("snap")["wheel"],
        "driver"
    );

    // Human keystroke takes the wheel back.
    piped.write(b"x");
    wait_events(&instance_dir, "human-input wheel", |lines| {
        lines
            .iter()
            .any(|e| e["kind"] == "wheel" && e["data"]["cause"] == "human-input")
    });
    let watch = Watch::start("wheel-human-snapshot");
    let deadline = Instant::now() + WITHIN;
    while snapshot_data(&instance_dir).is_none_or(|snap| snap["wheel"] != "human") {
        watch.note("waiting for snapshot wheel=human");
        watch.deadline_check(deadline, "snapshot never updated wheel to human");
        std::thread::yield_now();
    }
    let released_again = viola_on(
        &bin,
        home.path(),
        &["release", "worker", "--json"],
        None,
        None,
    );
    assert_eq!(released_again.code, Some(0), "{}", released_again.stderr);

    // `send` refuses exit 13 / input-not-ready with zero bytes written to the child PTY.
    let sent = viola_on(
        &bin,
        home.path(),
        &["send", "worker", "--json"],
        Some("never-deliver-this-canary"),
        None,
    );
    assert_eq!(sent.code, Some(13), "{}", sent.stdout);
    let send_doc: Value = serde_json::from_str(&sent.stdout).expect("send json");
    assert_eq!(
        send_doc,
        json!({"v": 1, "refusal": "not-delivered", "detail": "input-not-ready"})
    );
    let receipt_text = fs::read_to_string(&receipt).expect("receipt");
    assert!(
        !receipt_text.contains("never-deliver-this-canary"),
        "send wrote bytes to generic child PTY: {receipt_text}"
    );

    // `answer` refuses exit 12 / unverified-cli.
    let answered = viola_on(
        &bin,
        home.path(),
        &["answer", "worker", "1", "--json"],
        Some(r#"{"behavior":"allow"}"#),
        None,
    );
    assert_eq!(answered.code, Some(12), "{}", answered.stdout);
    let ans_doc: Value = serde_json::from_str(&answered.stdout).expect("answer json");
    assert_eq!(
        ans_doc,
        json!({"v": 1, "refusal": "unverified-cli", "detail": null})
    );

    // `switch` returns exit 20 / -32603 without respawning or appending launch lines.
    let pid_before = snapshot_data(&instance_dir).expect("snap")["child_pid"]
        .as_u64()
        .expect("child pid");
    let launches_before = events(&instance_dir)
        .iter()
        .filter(|e| e["kind"] == "launch")
        .count();
    let switched = viola_on(
        &bin,
        home.path(),
        &["switch", "worker", "--model", "opus", "--json"],
        None,
        None,
    );
    assert_eq!(switched.code, Some(20), "{}", switched.stdout);
    let sw_doc: Value = serde_json::from_str(&switched.stdout).expect("switch json");
    assert_eq!(sw_doc["error"], "wrapper-fault");
    assert_eq!(sw_doc["detail"]["code"], -32603);
    assert_eq!(
        snapshot_data(&instance_dir).expect("snap")["child_pid"].as_u64(),
        Some(pid_before)
    );
    assert_eq!(
        events(&instance_dir)
            .iter()
            .filter(|e| e["kind"] == "launch")
            .count(),
        launches_before
    );

    // Stop cleanly, then confirm `revive` refuses exit 1 / no-session without spawning claude.
    piped.write(b"\x03");
    assert_eq!(piped.wait().code(), Some(0));

    let empty_bin = support::fake::empty_bin(home.scratch());
    let revived = viola_on(
        &empty_bin,
        home.path(),
        &["revive", "worker", "--json"],
        None,
        None,
    );
    assert_eq!(revived.code, Some(1), "{}", revived.stdout);
    assert_eq!(
        revived.stdout,
        "{\"v\":1,\"error\":\"no-session\",\"detail\":null}\n"
    );
    assert_diag_schema_valid(home.path());
}

#[test]
fn generic_open_survives_wrapper_kill_and_snapshot_corruption_with_window() {
    let home = TestHome::new();
    seed_user_home(home.path(), Some(&json!({})));
    let root = SocketRoot::new();
    let work = home.scratch().join("work");
    fs::create_dir_all(&work).expect("work dir");
    let bin = home.scratch().join("bin");
    fs::create_dir_all(&bin).expect("bin dir");
    plant_fake(&bin, "claude");
    plant_fake(&bin, "foot");
    plant_hyprctl(&bin, "terminal");

    let worker_bin = bin.join("hold-worker");
    write_script(
        &worker_bin,
        "#!/bin/sh\nwhile IFS= read -r _line; do :; done\n",
    );

    let mut command = support::tied::viola();
    command
        .arg("--home")
        .arg(home.path())
        .args([
            "open",
            "worker",
            "--agent",
            "generic",
            "--role",
            "worker",
            "--workspace",
            "1",
            "--",
            "hold-worker",
        ])
        .current_dir(&work)
        .env_remove("VIOLA_NAME")
        .env_remove("VIOLA_DIR")
        .env_remove("VIOLA_BIN")
        .env("PATH", &bin)
        .env(USER_HOME_VAR, user_home_of(home.path()))
        .env(SOCKET_ROOT_VAR, root.path())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let ran = Running::over(command.spawn().expect("viola open")).finish();
    let _terminal = TerminalGuard(bin.clone());
    assert_eq!(ran.code, Some(0), "stderr {}", ran.stderr);
    assert_eq!(ran.stdout, "worker  live  placed\n");

    let instance_dir = home.path().join("instances").join("worker");
    wait_events(&instance_dir, "open window line", |lines| {
        lines.iter().any(|e| e["kind"] == "window")
    });

    // `viola focus` against isolated stand-in hyprctl.
    let focused = viola_on(&bin, home.path(), &["focus", "worker"], None, None);
    assert_eq!(focused.code, Some(0), "{}", focused.stderr);

    let snap = snapshot_data(&instance_dir).expect("snapshot before kill");
    let wrapper_pid = u32::try_from(snap["pid"].as_u64().expect("pid")).expect("u32 pid");
    assert_eq!(snap["launch"], json!({"agent": "generic"}));
    assert_eq!(
        snap["window"],
        json!({"address": ADDRESS, "workspace": 1, "placement": "placed", "origin": "cli"})
    );

    // Kill the wrapper with SIGKILL and corrupt snapshot.json.
    // SAFETY: wrapper_pid is the test's own live wrapper process read from our isolated snapshot.
    let rc = unsafe {
        libc::kill(
            libc::pid_t::try_from(wrapper_pid).expect("pid_t"),
            libc::SIGKILL,
        )
    };
    assert_eq!(rc, 0, "SIGKILL wrapper");
    let watch = Watch::start("wrapper-dead");
    let deadline = Instant::now() + WITHIN;
    while process_start(wrapper_pid).is_some() {
        watch.note("waiting for killed wrapper to exit");
        watch.deadline_check(deadline, "wrapper survived SIGKILL");
        std::thread::yield_now();
    }

    let snap_path = instance_dir.join("snapshot.json");
    let bytes = fs::read(&snap_path).expect("read snapshot");
    fs::write(&snap_path, &bytes[..bytes.len() / 2]).expect("corrupt snapshot");

    let recovered = read_snapshot_or_replay(&instance_dir).expect("replay");
    let Recovered::Replayed { state, .. } = recovered else {
        panic!("expected replayed state, got {recovered:?}");
    };
    assert_eq!(
        state.launch,
        Some(Launch {
            model: None,
            effort: None,
            agent: Some("generic".to_owned()),
        })
    );
    assert_eq!(state.wheel, Some(Wheel::Driver));
    assert_eq!(
        state.lineage,
        Some(Lineage {
            parent: None,
            role: Some("worker".to_owned()),
        })
    );
    assert_eq!(
        state.window,
        Some(Window {
            address: Some(ADDRESS.to_owned()),
            workspace: Some(1),
            placement: "placed".to_owned(),
            origin: "cli".to_owned(),
        })
    );

    // Fresh heartbeat lets `viola list --json` expose the replayed state without fabricating defaults.
    viola_state::heartbeat::touch_heartbeat(&instance_dir).expect("fresh beat");
    let listed = viola_on(&bin, home.path(), &["list", "--json"], None, None);
    assert_eq!(listed.code, Some(0), "{}", listed.stderr);
    let doc: Value = serde_json::from_str(&listed.stdout).expect("list json");
    let item = &doc["ok"]["items"][0];
    assert_eq!(item["name"], "worker");
    assert_eq!(item["wrapped"], true);
    assert_eq!(item["liveness"], "live");
    assert_eq!(item["role"], "worker");
    assert_eq!(item["window"], json!({"address": ADDRESS, "workspace": 1}));
    assert_eq!(item["origin"], "cli");
    assert!(item.get("model").is_none());
    assert!(item.get("effort").is_none());
    assert_diag_schema_valid(home.path());
}
