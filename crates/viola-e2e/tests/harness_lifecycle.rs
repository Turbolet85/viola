//! The harness lifecycle through the library, against the real built bins (boot step 1 skipped):
//! ready -> alive -> a diag line -> teardown proven -> idempotent cleanup, and the failure paths.

use std::path::Path;
use std::time::{Duration, Instant};

use viola_agent::AgentKind;
use viola_e2e::harness::boot::{
    AgentsMode, BootOptions, DEFAULT_CLI_VERSION, INSTANCE_DEADLINE, InstanceSpec, boot,
};
use viola_e2e::harness::cleanup::{Target, cleanup};
use viola_e2e::harness::logs::{Filter, logs};
use viola_e2e::harness::status::status;
use viola_e2e::harness::{
    ProcessId, SessionRecord, Workspace, bin_dir_from_exe, exe, read_json, write_json,
};

fn options(session: &str, names: &[&str], bin_dir: &Path) -> BootOptions {
    BootOptions {
        ws: Workspace::from_build(),
        bin_dir: bin_dir.to_path_buf(),
        session: session.to_owned(),
        instances: names
            .iter()
            .map(|n| InstanceSpec::parse(n).expect("valid name"))
            .collect(),
        cli_version: DEFAULT_CLI_VERSION.to_owned(),
        build: false,
        stamp: true,
        agents_mode: AgentsMode::Recorded,
        agent: AgentKind::Claude,
        tied: true,
        ready_deadline: INSTANCE_DEADLINE,
    }
}

/// The `list` item `status` nested for `name`.
fn listed<'a>(st: &'a serde_json::Value, name: &str) -> Option<&'a serde_json::Value> {
    st["list"]["ok"]["items"]
        .as_array()
        .and_then(|items| items.iter().find(|i| i["name"] == name))
}

/// The instance snapshot's `cli_verified`, as the wrapper's version gate recorded it.
fn cli_verified(home: &Path, name: &str) -> serde_json::Value {
    let snapshot: serde_json::Value =
        read_json(&home.join("instances").join(name).join("snapshot.json")).expect("snapshot");
    snapshot["data"]["cli_verified"].clone()
}

fn bins() -> std::path::PathBuf {
    bin_dir_from_exe(&std::env::current_exe().expect("test exe"))
}

fn session_id(label: &str) -> String {
    format!("harness_lifecycle-{label}-{}", std::process::id())
}

fn record(ws: &Workspace, session: &str) -> SessionRecord {
    read_json(&ws.session_dir(session).join("session.json")).expect("session record")
}

/// The root fixture chain's `keep_decision` without `AGENT_RUN_KEEP_HOMES`: only a failing test
/// under `AGENT_RUN_KEEP_FAILED=1` keeps its home, for the post-mortem.
fn keep_home(keep_failed: bool, panicking: bool) -> bool {
    keep_failed && panicking
}

/// A booted session, stopped when dropped even after a failed assertion (a leaked supervisor
/// would outlive the test); its home goes then too unless `keep_home` says otherwise.
struct Booted {
    ws: Workspace,
    session: String,
    home_parent: std::path::PathBuf,
}

impl Booted {
    fn new(ws: &Workspace, session: &str) -> Self {
        let home = record(ws, session).home;
        Self {
            ws: ws.clone(),
            session: session.to_owned(),
            home_parent: home.parent().expect("parent").to_path_buf(),
        }
    }
}

impl Drop for Booted {
    fn drop(&mut self) {
        let _ = cleanup(&self.ws, Target::Session(&self.session), true);
        let keep_failed = std::env::var("AGENT_RUN_KEEP_FAILED").is_ok_and(|v| v == "1");
        if !keep_home(keep_failed, std::thread::panicking()) {
            let _ = std::fs::remove_dir_all(&self.home_parent);
        }
    }
}

#[test]
fn keep_home_is_a_failed_test_under_keep_failed_only() {
    assert!(keep_home(true, true));
    assert!(!keep_home(true, false));
    assert!(!keep_home(false, true));
    assert!(!keep_home(false, false));
}

#[test]
fn harness_session_boots_reports_logs_and_tears_down() {
    let session = session_id("main");
    let opts = options(&session, &["builder", "overseer"], &bins());
    let ws = opts.ws.clone();

    let booted = boot(&opts);
    assert_eq!(booted.code, 0, "{}", booted.doc);
    let guard = Booted::new(&ws, &session);
    assert_eq!(booted.doc["cmd"], "boot");
    assert_eq!(booted.doc["instances"].as_array().map(Vec::len), Some(2));

    let again = boot(&opts);
    assert_eq!(again.code, 2);
    assert_eq!(again.doc["detail"], "session-exists");

    let st = status(&ws, &session);
    assert_eq!(st.code, 0, "{}", st.doc);
    assert_eq!(st.doc["state"], "ready");
    assert!(st.doc["last_error"].is_null());
    for name in ["builder", "overseer"] {
        let item = listed(&st.doc, name).unwrap_or_else(|| panic!("{name} in {}", st.doc));
        assert_eq!(item["wrapped"], true, "{name}");
        assert_eq!(item["liveness"], "live", "{name}");
        assert!(
            item.get("parent").is_none(),
            "{name}: a harness wrapper inherits no launching session as its parent: {item}"
        );
        assert!(
            item["status"] == "idle" || item["status"] == "busy",
            "{name}: the session claude answers the join under the recorded mode: {item}"
        );
    }

    let only_builder = Filter {
        instance: Some("builder"),
        process: Some("run"),
    };
    let lines = logs(&ws, &session, &only_builder).expect("known session");
    assert!(lines.iter().any(|l| l["src"] == "diag"
        && l["file"] == "run-builder.ndjson"
        && l["record"]["event"] == "process-start"
        && l["record"].get("corr").is_none()));
    assert!(lines.iter().all(|l| l["record"]["instance"] == "builder"));

    let rec = record(&ws, &session);
    let home_parent = rec.home.parent().expect("parent").to_path_buf();
    assert!(home_parent.starts_with(ws.e2e_home()));
    assert!(rec.home.join("ledger").join("stamps.json").is_file());
    for name in ["builder", "overseer"] {
        assert_eq!(
            cli_verified(&rec.home, name),
            true,
            "{name} stamped by boot"
        );
    }

    let first = cleanup(&ws, Target::Session(&session), true);
    assert_eq!(first.code, 0, "{}", first.doc);
    assert_eq!(first.doc["processes_gone"], true);
    assert_eq!(first.doc["home_removed"], "kept");
    assert_eq!(first.doc["killed"], serde_json::json!([]));
    assert_eq!(first.doc["endpoint_gone"], true);
    assert!(home_parent.exists(), "kept for the guard");
    for inst in &rec.instances {
        assert!(!inst.wrapper().alive());
        assert!(!inst.child().alive());
    }
    assert!(!rec.supervisor().alive());

    let second = cleanup(&ws, Target::Session(&session), true);
    assert_eq!(second.code, 0);
    assert_eq!(second.doc["cleaned"], serde_json::json!([]));
    drop(guard);
    assert!(!home_parent.exists(), "a passing test's home is removed");
}

#[test]
fn harness_session_with_a_dead_wrapper_reads_degraded() {
    let session = session_id("dead");
    let opts = options(&session, &["builder"], &bins());
    let ws = opts.ws.clone();
    let booted = boot(&opts);
    assert_eq!(booted.code, 0, "{}", booted.doc);
    let _guard = Booted::new(&ws, &session);

    let rec = record(&ws, &session);
    let child = rec.instances[0].child();
    assert!(child.kill());
    assert!(child.wait_gone(Instant::now() + Duration::from_secs(10)));
    assert!(
        rec.instances[0]
            .wrapper()
            .wait_gone(Instant::now() + Duration::from_secs(10))
    );

    let st = status(&ws, &session);
    assert_eq!(st.code, 1);
    assert_eq!(st.doc["state"], "degraded");
    assert!(st.doc["last_error"].is_null());
    assert!(st.doc["list"]["ok"]["items"].is_array(), "{}", st.doc);
    assert!(
        listed(&st.doc, "builder").is_none(),
        "a gone instance is absent from the board"
    );
    assert_eq!(st.doc["instances"][0]["alive"], false);

    let out = cleanup(&ws, Target::Session(&session), true);
    assert_eq!(out.code, 0, "{}", out.doc);
}

/// A malformed agents answer leaves the board as read: `status` stays `ready`, the item's STATUS
/// `unknown`, and the mode is the file beside the session `claude` and in both records.
#[test]
fn harness_session_with_a_malformed_agents_mode_reads_ready_and_unknown() {
    let session = session_id("malformed");
    let opts = BootOptions {
        agents_mode: AgentsMode::Malformed,
        ..options(&session, &["builder"], &bins())
    };
    let ws = opts.ws.clone();
    let booted = boot(&opts);
    assert_eq!(booted.code, 0, "{}", booted.doc);
    let _guard = Booted::new(&ws, &session);

    let dir = ws.session_dir(&session);
    let mode = std::fs::read_to_string(dir.join("bin").join("agents-mode")).expect("agents-mode");
    assert_eq!(mode, "malformed");
    for file in ["session.json", "supervise.json"] {
        let doc: serde_json::Value = read_json(&dir.join(file)).expect(file);
        assert_eq!(doc["agents_mode"], "malformed", "{file}");
    }

    let st = status(&ws, &session);
    assert_eq!(st.code, 0, "{}", st.doc);
    assert_eq!(st.doc["state"], "ready");
    let item = listed(&st.doc, "builder").expect("builder listed");
    assert_eq!(item["liveness"], "live");
    assert_eq!(item["status"], "unknown");

    let out = cleanup(&ws, Target::Session(&session), true);
    assert_eq!(out.code, 0, "{}", out.doc);
}

/// A recorded process that ignores the supervisor's stop (here: one the supervisor never owned)
/// is killed by cleanup, verified by pid + start time, and reported by instance name.
#[test]
fn cleanup_force_kills_a_recorded_process_that_outlives_the_stop() {
    let session = session_id("orphan");
    let opts = options(&session, &["builder"], &bins());
    let ws = opts.ws.clone();
    let booted = boot(&opts);
    assert_eq!(booted.code, 0, "{}", booted.doc);
    let _guard = Booted::new(&ws, &session);

    let mut stray = std::process::Command::new(exe(&bins(), "viola-fake-agent"))
        .stdin(std::process::Stdio::piped())
        .spawn()
        .expect("fake agent");
    let stray_id = ProcessId::of(stray.id()).expect("running");
    let mut rec = record(&ws, &session);
    rec.instances[0].child_pid = stray_id.pid;
    rec.instances[0].child_started_at = stray_id.started_at;
    write_json(&ws.session_dir(&session).join("session.json"), &rec).expect("rewrite");

    let out = cleanup(&ws, Target::Session(&session), true);
    let _ = stray.wait();
    assert_eq!(out.code, 0, "{}", out.doc);
    assert_eq!(out.doc["killed"], serde_json::json!(["builder"]));
    assert_eq!(out.doc["processes_gone"], true);
    assert!(!stray_id.alive());
    assert!(!rec.instances[0].wrapper().alive());
}

/// A wrapper killed with no chance to clean up leaves its socket file: `cleanup` reads what a client
/// meets, a connect refused, so the endpoint is gone and the session ends `ok:true`. The kill names
/// only the pid this session recorded.
#[cfg(unix)]
#[test]
fn cleanup_after_a_force_killed_wrapper_reads_the_endpoint_gone() {
    let session = session_id("killed");
    let opts = options(&session, &["builder"], &bins());
    let ws = opts.ws.clone();
    let booted = boot(&opts);
    assert_eq!(booted.code, 0, "{}", booted.doc);
    let _guard = Booted::new(&ws, &session);

    let rec = record(&ws, &session);
    let endpoint =
        viola_e2e::harness::boot::snapshot_endpoint(&rec.home.join("instances").join("builder"))
            .expect("the recorded endpoint");
    let wrapper = rec.instances[0].wrapper();
    assert!(wrapper.kill());
    assert!(wrapper.wait_gone(Instant::now() + Duration::from_secs(10)));
    assert!(
        Path::new(&endpoint).exists(),
        "a killed wrapper removes nothing"
    );

    let out = cleanup(&ws, Target::Session(&session), true);
    assert_eq!(out.code, 0, "{}", out.doc);
    assert_eq!(out.doc["ok"], true, "{}", out.doc);
    assert_eq!(out.doc["endpoint_gone"], true, "{}", out.doc);
    assert_eq!(out.doc["processes_gone"], true, "{}", out.doc);
    assert!(Path::new(&endpoint).exists(), "cleanup removes no leftover");
}

#[test]
fn boot_without_the_fake_agent_binary_is_build_failed() {
    let session = session_id("nobin");
    let empty = tempfile::tempdir().expect("tempdir");
    let opts = options(&session, &["builder"], empty.path());
    let out = boot(&opts);
    assert_eq!(out.code, 1);
    assert_eq!(out.doc["reason"], "build-failed");
    assert!(!opts.ws.session_dir(&session).join("session.json").exists());
}

/// A bin dir whose `viola` never writes a role file: readiness times out, and boot must stop the
/// supervisor it started rather than leave it running.
#[test]
fn boot_that_never_gets_ready_times_out_and_stops_its_supervisor() {
    let session = session_id("stuck");
    let real = bins();
    // Beside the build directory, on its filesystem: a hard link cannot cross into a tmpfs.
    let fake_bins = tempfile::Builder::new()
        .prefix("boot-stuck-")
        .tempdir_in(real.parent().expect("build dir parent"))
        .expect("tempdir");
    for (from, to) in [
        ("viola-harness", "viola-harness"),
        ("viola-fake-agent", "viola-fake-agent"),
        ("viola-fake-agent", "viola"),
    ] {
        std::fs::hard_link(exe(&real, from), exe(fake_bins.path(), to)).expect("hard link");
    }
    let opts = BootOptions {
        stamp: false,
        ready_deadline: Duration::from_secs(2),
        ..options(&session, &["builder"], fake_bins.path())
    };
    let ws = opts.ws.clone();
    let began = Instant::now();
    let out = boot(&opts);
    let wall = began.elapsed();
    assert_eq!(out.code, 1, "{}", out.doc);
    assert_eq!(out.doc["reason"], "readiness-timeout");
    assert!(
        wall < Duration::from_secs(10),
        "the boot waited its own 2 s deadline, not the 20 s default: {wall:?}"
    );
    assert_eq!(
        out.doc["missing"],
        serde_json::json!(["builder:run-process-start", "builder:child-process-start"])
    );
    let dir = ws.session_dir(&session);
    assert!(dir.join("supervisor-exit.json").is_file());
    assert!(!dir.join("session.json").exists());
    let spec: serde_json::Value = read_json(&dir.join("supervise.json")).expect("spec");
    if let Some(home) = spec["home"].as_str() {
        let _ = std::fs::remove_dir_all(Path::new(home).parent().expect("parent"));
    }
    let _ = std::fs::remove_dir_all(dir);
}

/// Boot step 4 over a version the recorded set does not hold: every probe row fails, `verify`
/// exits 1, and boot stops there, before any supervisor. The workspace is a scratch root, so its
/// session dir and home go with it.
#[test]
fn verify_window_boot_with_an_unknown_cli_version_is_verify_failed() {
    let session = session_id("unverified");
    let scratch = tempfile::tempdir().expect("tempdir");
    let opts = BootOptions {
        ws: Workspace {
            root: scratch.path().to_path_buf(),
        },
        cli_version: "9.9.9".to_owned(),
        ..options(&session, &["builder"], &bins())
    };
    let out = boot(&opts);
    assert_eq!(out.code, 1, "{}", out.doc);
    assert_eq!(out.doc["reason"], "verify-failed");
    assert_eq!(out.doc["exit_code"], 1);
    let dir = opts.ws.session_dir(&session);
    assert!(
        !dir.join("supervise.json").exists(),
        "no supervisor spawned"
    );
    assert!(!dir.join("session.json").exists());
}

#[test]
fn boot_unstamped_writes_no_stamps() {
    let session = session_id("unstamped");
    let opts = BootOptions {
        stamp: false,
        ..options(&session, &["builder"], &bins())
    };
    let ws = opts.ws.clone();
    let booted = boot(&opts);
    assert_eq!(booted.code, 0, "{}", booted.doc);
    let _guard = Booted::new(&ws, &session);
    let home = record(&ws, &session).home;
    assert!(!home.join("ledger").join("stamps.json").exists());
    assert_eq!(cli_verified(&home, "builder"), false);
    let st = status(&ws, &session);
    assert_eq!(st.code, 0, "{}", st.doc);
    assert_eq!(st.doc["state"], "ready");
    let item = listed(&st.doc, "builder").expect("builder listed");
    assert_eq!(item["cli_verified"], false, "{item}");
    let out = cleanup(&ws, Target::Session(&session), true);
    assert_eq!(out.code, 0, "{}", out.doc);
}

/// Each supervised wrapper is started with the booted kind's word: `--agent claude`, before the
/// `--` that hands the rest to the child (read from the live wrapper's own `/proc` cmdline).
#[test]
fn harness_session_passes_the_agent_word_to_each_wrapper() {
    let session = session_id("agent-word");
    let opts = BootOptions {
        stamp: false,
        ..options(&session, &["overseer", "builder"], &bins())
    };
    let ws = opts.ws.clone();
    let booted = boot(&opts);
    assert_eq!(booted.code, 0, "{}", booted.doc);
    let _guard = Booted::new(&ws, &session);
    let rec = record(&ws, &session);
    assert_eq!(rec.agent, AgentKind::Claude);
    let spec: serde_json::Value =
        read_json(&ws.session_dir(&session).join("supervise.json")).expect("spec");
    assert_eq!(spec["agent"], "claude");
    assert_eq!(rec.instances.len(), 2);
    for inst in &rec.instances {
        let raw = std::fs::read(format!("/proc/{}/cmdline", inst.wrapper_pid)).expect("cmdline");
        let argv: Vec<String> = raw
            .split(|b| *b == 0)
            .filter(|a| !a.is_empty())
            .map(|a| String::from_utf8_lossy(a).into_owned())
            .collect();
        let dashes = argv.iter().position(|a| a == "--").expect("the dashes");
        let agent = argv.iter().position(|a| a == "--agent").expect("--agent");
        assert!(agent < dashes, "{}: {argv:?}", inst.name);
        assert_eq!(argv[agent + 1], "claude", "{}: {argv:?}", inst.name);
        let child = std::path::Path::new(&argv[dashes + 1]);
        assert_eq!(child.file_name().and_then(|n| n.to_str()), Some("claude"));
    }
    let out = cleanup(&ws, Target::Session(&session), true);
    assert_eq!(out.code, 0, "{}", out.doc);
}

#[test]
fn harness_boot_generic_starts_stamp_free_and_reports_ready() {
    let session = session_id("generic");
    let opts = BootOptions {
        agent: AgentKind::Generic,
        stamp: true,
        ..options(&session, &["worker"], &bins())
    };
    let ws = opts.ws.clone();
    let booted = boot(&opts);
    assert_eq!(booted.code, 0, "{}", booted.doc);
    let _guard = Booted::new(&ws, &session);

    let rec = record(&ws, &session);
    assert_eq!(rec.agent, AgentKind::Generic);
    assert!(
        !rec.home.join("ledger").join("stamps.json").exists(),
        "generic boots stamp-free even when stamp is true"
    );
    assert_eq!(cli_verified(&rec.home, "worker"), false);

    let inst = &rec.instances[0];
    let raw = std::fs::read(format!("/proc/{}/cmdline", inst.wrapper_pid)).expect("cmdline");
    let argv: Vec<String> = raw
        .split(|b| *b == 0)
        .filter(|a| !a.is_empty())
        .map(|a| String::from_utf8_lossy(a).into_owned())
        .collect();
    let dashes = argv.iter().position(|a| a == "--").expect("the dashes");
    let agent = argv.iter().position(|a| a == "--agent").expect("--agent");
    assert!(agent < dashes, "{argv:?}");
    assert_eq!(argv[agent + 1], "generic", "{argv:?}");
    let child = std::path::Path::new(&argv[dashes + 1]);
    assert_eq!(
        child.file_name().and_then(|n| n.to_str()),
        Some("viola-generic-stand-in")
    );
    let child_args = &argv[dashes + 2..];
    for claude_flag in ["--cli-version", "--fixtures", "--screens", "--trusted-root"] {
        assert!(
            !child_args.iter().any(|a| a == claude_flag),
            "unexpected Claude flag {claude_flag} in {child_args:?}"
        );
    }

    let st = status(&ws, &session);
    assert_eq!(st.code, 0, "{}", st.doc);
    assert_eq!(st.doc["state"], "ready");
    let item = listed(&st.doc, "worker").expect("worker listed");
    assert_eq!(item["wrapped"], true);
    assert_eq!(item["liveness"], "live");
    assert_eq!(item["cli_verified"], false);
    assert!(item.get("cli_version").is_none());
    assert!(item.get("model").is_none());
    assert!(item.get("effort").is_none());

    let only_worker = Filter {
        instance: Some("worker"),
        process: Some("run"),
    };
    let lines = logs(&ws, &session, &only_worker).expect("known session");
    assert!(
        lines.iter().any(|l| l["record"]["event"] == "process-start"
            && l["record"]["subject"] == "generic-child"),
        "expected generic-child process-start: {lines:?}"
    );
    assert!(
        !lines
            .iter()
            .any(|l| l["record"]["subject"] == "version-probe"
                || l["record"]["event"] == "trust-record"),
        "unexpected Claude probe/trust lines: {lines:?}"
    );

    let first = cleanup(&ws, Target::Session(&session), true);
    assert_eq!(first.code, 0, "{}", first.doc);
    assert_eq!(first.doc["processes_gone"], true);
    let second = cleanup(&ws, Target::Session(&session), true);
    assert_eq!(second.code, 0, "{}", second.doc);
    assert_eq!(second.doc["cleaned"], serde_json::json!([]));
}
