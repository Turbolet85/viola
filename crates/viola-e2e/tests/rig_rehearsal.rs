//! The standing live rig, `viola-live-rig`, rehearsed over the fake agent: its screen reads, its
//! key grant, its isolation (the credentials copy, the token window, the user config, the records)
//! and its processes on every exit path. Each case owns a short root under `/tmp`, plants a canary
//! credentials file and a user config there, and kills the rig at a stated deadline. No live start.

use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::Value;
use viola_e2e::harness::bin_dir_from_exe;
use viola_state::pin::content_key;

const RIG: &str = env!("CARGO_BIN_EXE_viola-live-rig");
/// The canary token the planted credentials carry: no record and no tracked file but this one may
/// hold it.
const CANARY: &str = "AGENT_RUN_CANARY_7f3e";
const USER_CONFIG_TOKEN: &str = "rig-user-config-token-5d1c";
const WITHIN: Duration = Duration::from_secs(18);
const MIN: u128 = 60_000;

fn fake() -> PathBuf {
    bin_dir_from_exe(&std::env::current_exe().expect("test exe")).join("viola-fake-agent")
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/claude")
}

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_millis()
}

/// One case's short root under `/tmp`, its planted files and paths.
struct Case {
    root: tempfile::TempDir,
}

impl Case {
    fn new() -> Self {
        let root = tempfile::Builder::new()
            .prefix("vrig-")
            .tempdir_in("/tmp")
            .expect("a short root");
        let case = Self { root };
        case.plant_credentials(60 * MIN);
        fs::write(
            case.user_config(),
            format!(r#"{{"token":"{USER_CONFIG_TOKEN}"}}"#),
        )
        .expect("user config");
        case
    }

    fn path(&self, name: &str) -> PathBuf {
        self.root.path().join(name)
    }

    fn credentials(&self) -> PathBuf {
        self.path("creds.json")
    }

    fn user_config(&self) -> PathBuf {
        self.path("user.json")
    }

    fn scratch(&self) -> PathBuf {
        self.path("s")
    }

    fn out(&self) -> PathBuf {
        self.path("out")
    }

    fn receipt(&self) -> PathBuf {
        self.path("receipt.ndjson")
    }

    fn ledger(&self) -> PathBuf {
        self.path("ledger.ndjson")
    }

    fn plant_credentials(&self, left_ms: u128) {
        let expires = now_ms() + left_ms;
        fs::write(
            self.credentials(),
            format!(r#"{{"claudeAiOauth":{{"accessToken":"{CANARY}","expiresAt":{expires}}}}}"#),
        )
        .expect("credentials");
    }

    /// The shared options of a rehearsal: the planted files, the case's own scratch and out dirs.
    fn rig(&self, arm: &str, extra: &[&str], child: &[String]) -> Command {
        let mut cmd = Command::new(RIG);
        cmd.args(["rehearse", arm, "--program"])
            .arg(fake())
            .arg("--credentials")
            .arg(self.credentials())
            .arg("--user-config")
            .arg(self.user_config())
            .arg("--scratch-base")
            .arg(self.scratch())
            .arg("--out")
            .arg(self.out())
            .args(["--settle", "6", "--deadline", "15"])
            .args(extra)
            .arg("--")
            .args(child)
            .env_remove("CI")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        // Verify composes Run B's socket address from the runtime dir's name: where the host sets
        // none (`pre-push`'s `env -i`), the case's own short owner-only dir stands in, so the
        // stamp reads alike. Nothing binds in it: the fake sender resolves by the address alone.
        if std::env::var_os("XDG_RUNTIME_DIR").is_none() {
            cmd.env("XDG_RUNTIME_DIR", self.runtime_dir());
        }
        cmd
    }

    /// The case's own runtime dir, made owner-only on first use.
    fn runtime_dir(&self) -> PathBuf {
        use std::os::unix::fs::DirBuilderExt as _;
        let dir = self.path("rt");
        if !dir.is_dir() {
            fs::DirBuilder::new()
                .mode(0o700)
                .create(&dir)
                .expect("the case's runtime dir");
        }
        dir
    }

    /// The fake agent's arguments: screens over the committed fixtures, its receipt; `trusted`
    /// makes the start's own cwd trusted.
    fn child(&self, trusted: bool, extra: &[&str]) -> Vec<String> {
        let mut args = vec![
            "--screens".to_owned(),
            "--fixtures".to_owned(),
            fixtures().display().to_string(),
            "--receipt".to_owned(),
            self.receipt().display().to_string(),
        ];
        if trusted {
            args.extend(["--trusted-root".to_owned(), "{cwd}".to_owned()]);
        }
        args.extend(extra.iter().map(|s| (*s).to_owned()));
        args
    }

    fn receipt_lines(&self) -> Vec<Value> {
        fs::read_to_string(self.receipt())
            .unwrap_or_default()
            .lines()
            .filter_map(|l| serde_json::from_str(l).ok())
            .collect()
    }

    fn keys(&self) -> Vec<String> {
        self.receipt_lines()
            .iter()
            .filter(|l| l["kind"] == "key")
            .filter_map(|l| l["hex"].as_str().map(str::to_owned))
            .collect()
    }

    /// Whether the scratch base holds nothing (or never was made).
    fn scratch_empty(&self) -> bool {
        fs::read_dir(self.scratch()).map_or(true, |mut d| d.next().is_none())
    }

    /// Every live process whose command line names this case's root: what the rig started for it.
    fn live_processes(&self) -> Vec<u32> {
        let root = self.root.path().display().to_string();
        let me = std::process::id();
        fs::read_dir("/proc")
            .expect("proc")
            .filter_map(Result::ok)
            .filter_map(|e| e.file_name().to_str()?.parse::<u32>().ok())
            .filter(|&pid| pid != me)
            .filter(|pid| {
                let state = fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
                let zombie = state
                    .rsplit_once(") ")
                    .is_some_and(|(_, rest)| rest.starts_with('Z'));
                let cmdline = fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
                !zombie
                    && String::from_utf8_lossy(&cmdline).contains(&root)
                    && !String::from_utf8_lossy(&cmdline).contains(RIG)
            })
            .collect()
    }

    /// Waits until the rig's first frame is kept: it is past its first settle and holding.
    fn await_first_frame(&self, rig: &mut Child) {
        let until = Instant::now() + WITHIN;
        loop {
            let kept = fs::read_dir(self.out())
                .ok()
                .and_then(|mut d| d.next())
                .and_then(Result::ok)
                .is_some_and(|run| {
                    fs::read_to_string(run.path().join("frames.ndjson"))
                        .is_ok_and(|f| f.contains("\"start\""))
                });
            if kept {
                return;
            }
            if Instant::now() >= until || rig.try_wait().expect("try_wait").is_some() {
                let _ = rig.kill();
                let _ = rig.wait();
                panic!("the rig kept no first frame within {WITHIN:?}");
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

/// The rig's output once it exits, killed and failing the case past `WITHIN`.
fn finished(mut child: Child) -> Output {
    let until = Instant::now() + WITHIN;
    loop {
        if child.try_wait().expect("try_wait").is_some() {
            return child.wait_with_output().expect("output");
        }
        if Instant::now() >= until {
            let _ = child.kill();
            let _ = child.wait();
            panic!("the rig did not exit within {WITHIN:?}");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn run(mut cmd: Command) -> Output {
    finished(cmd.spawn().expect("spawn the rig"))
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// The summary's word for `key`.
fn word(out: &Output, key: &str) -> Option<String> {
    stdout(out)
        .lines()
        .find_map(|l| l.strip_prefix(&format!("{key}: ")).map(str::to_owned))
}

/// The text of the rig's kept frame named `label` under the case's `--out`, or why there is none.
fn kept_frame(case: &Case, label: &str) -> String {
    let suffix = format!("-{label}.txt");
    fs::read_dir(case.out())
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|run| fs::read_dir(run.path().join("screens")).ok())
        .flatten()
        .filter_map(Result::ok)
        .find(|f| f.file_name().to_string_lossy().ends_with(&suffix))
        .map_or_else(
            || format!("(no {label} frame kept)"),
            |f| fs::read_to_string(f.path()).unwrap_or_else(|_| "(unreadable)".to_owned()),
        )
}

fn signal(rig: &Child, sig: libc::c_int) {
    let pid = libc::pid_t::try_from(rig.id()).expect("pid");
    // SAFETY: a signal at the rig this case spawned and has not reaped.
    assert_eq!(unsafe { libc::kill(pid, sig) }, 0, "signal the rig");
}

/// One exit path: its name, its output, and the case it ran in.
struct Exited {
    path: &'static str,
    out: Output,
    case: Case,
}

/// The rig run once per exit path: a pass, a refusal after the copy (a spawn that fails), the
/// child's own exit 1, the rig's SIGINT and SIGTERM, and the watchdog deadline over a child that
/// leaves an `--exit-no-eof` holder outliving it.
fn every_exit_path() -> Vec<Exited> {
    let mut exits = Vec::new();

    let case = Case::new();
    let child = case.child(false, &[]);
    let out = run(case.rig("r1", &["--grant", "trust,box"], &child));
    exits.push(Exited {
        path: "pass",
        out,
        case,
    });

    let case = Case::new();
    let mut cmd = case.rig("hold", &[], &[]);
    let args: Vec<_> = cmd.get_args().map(ToOwned::to_owned).collect();
    let missing = case.path("no-such-program");
    cmd = Command::new(RIG);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        cmd.arg(&a);
        if a == "--program" {
            it.next();
            cmd.arg(&missing);
        }
    }
    cmd.env_remove("CI")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let out = run(cmd);
    exits.push(Exited {
        path: "refusal-after-copy",
        out,
        case,
    });

    let case = Case::new();
    let mut cmd = case.rig("hold", &[], &[]);
    let args: Vec<_> = cmd.get_args().map(ToOwned::to_owned).collect();
    cmd = Command::new(RIG);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        cmd.arg(&a);
        if a == "--program" {
            it.next();
            cmd.arg("/usr/bin/false");
        }
    }
    cmd.env_remove("CI")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let out = run(cmd);
    exits.push(Exited {
        path: "child-exit-1",
        out,
        case,
    });

    for (path, sig) in [("sigint", libc::SIGINT), ("sigterm", libc::SIGTERM)] {
        let case = Case::new();
        let child = case.child(true, &[]);
        let mut rig = case.rig("hold", &[], &child).spawn().expect("spawn");
        case.await_first_frame(&mut rig);
        signal(&rig, sig);
        let out = finished(rig);
        exits.push(Exited { path, out, case });
    }

    let case = Case::new();
    let child = case.child(true, &["--exit-no-eof"]);
    let mut cmd = case.rig("hold", &[], &child);
    let args: Vec<_> = cmd.get_args().map(ToOwned::to_owned).collect();
    cmd = Command::new(RIG);
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        if a == "--deadline" {
            it.next();
            cmd.args(["--deadline", "3"]);
            continue;
        }
        cmd.arg(&a);
    }
    cmd.env_remove("CI")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let out = run(cmd);
    exits.push(Exited {
        path: "deadline",
        out,
        case,
    });
    exits
}

#[test]
fn rig_rehearsal_reads_the_trust_dialog_and_passes_it() {
    let case = Case::new();
    let child = case.child(false, &[]);
    let out = run(case.rig("r1", &["--grant", "trust"], &child));
    assert_eq!(
        word(&out, "trust").as_deref(),
        Some("shown"),
        "{}",
        stdout(&out)
    );
    // The fake draws claude 2.1.325's form, as R1 read it live: the selector on «No, …» above.
    assert_eq!(word(&out, "selected-first").as_deref(), Some("other-row"));
    assert_eq!(word(&out, "trust-moves").as_deref(), Some("1"));
    assert_eq!(word(&out, "selected").as_deref(), Some("trust-yes"));
    assert_eq!(word(&out, "options").as_deref(), Some("2"));
    assert_eq!(word(&out, "box").as_deref(), Some("up"));
    assert_eq!(word(&out, "keys").as_deref(), Some("down 1, enter 1"));
    assert_eq!(
        case.keys(),
        ["1b", "5b", "42", "0d"],
        "one down-arrow, then the Enter on the trust row"
    );
    assert!(
        case.receipt_lines()
            .iter()
            .any(|l| l["kind"] == "hook" || l["kind"] == "start"),
        "the fake started"
    );
}

#[test]
fn rig_rehearsal_reads_the_box_empty_after_x_and_del() {
    let case = Case::new();
    let child = case.child(true, &[]);
    let out = run(case.rig("r1", &["--grant", "box"], &child));
    assert_eq!(
        word(&out, "trust").as_deref(),
        Some("absent"),
        "{}",
        stdout(&out)
    );
    assert_eq!(word(&out, "box").as_deref(), Some("up"));
    // A red keeps nothing once the case's root drops, so its message carries the summary and the
    // rig's own kept `after-del` frame.
    assert_eq!(
        word(&out, "box-text").as_deref(),
        Some("empty"),
        "summary:\n{}\nafter-del frame:\n{}",
        stdout(&out),
        kept_frame(&case, "after-del")
    );
    assert_eq!(word(&out, "keys").as_deref(), Some("x 1, del 1"));
    assert_eq!(case.keys(), ["78", "7f"]);
    assert!(
        !case
            .receipt_lines()
            .iter()
            .filter(|l| l["kind"] == "prompt")
            .any(|l| l["hex"].as_str().is_some_and(|h| h.contains("7f"))),
        "no submitted prompt holds the DEL"
    );
    assert_eq!(out.status.code(), Some(0));
}

#[test]
fn rig_types_no_key_outside_its_grant() {
    let case = Case::new();
    let child = case.child(false, &[]);
    let out = run(case.rig("r1", &[], &child));
    assert_eq!(
        word(&out, "trust").as_deref(),
        Some("shown"),
        "{}",
        stdout(&out)
    );
    assert_eq!(word(&out, "keys").as_deref(), Some("none"));
    assert_eq!(word(&out, "refused").as_deref(), Some("key-not-granted"));
    assert!(
        case.keys().is_empty(),
        "the fake read no key: {:?}",
        case.keys()
    );
}

#[test]
fn rig_leaves_no_credentials_copy_on_any_exit_path() {
    for exited in every_exit_path() {
        let summary = stdout(&exited.out);
        assert_eq!(
            word(&exited.out, "credentials").as_deref(),
            Some("removed"),
            "{}: {summary}",
            exited.path
        );
        assert_eq!(
            word(&exited.out, "scratch").as_deref(),
            Some("absent"),
            "{}: {summary}",
            exited.path
        );
        assert!(
            exited.case.scratch_empty(),
            "{}: the scratch root stands",
            exited.path
        );
    }
}

#[test]
fn rig_ends_what_it_starts_on_every_exit_path() {
    for exited in every_exit_path() {
        let summary = stdout(&exited.out);
        let want = if exited.path == "deadline" {
            "1 killed"
        } else {
            "0"
        };
        assert_eq!(
            word(&exited.out, "census").as_deref(),
            Some(want),
            "{}: {summary}",
            exited.path
        );
        assert!(
            exited.case.live_processes().is_empty(),
            "{}: a process the rig started outlived it",
            exited.path
        );
    }
}

#[test]
fn rig_refuses_a_start_under_twenty_minutes_of_token() {
    let case = Case::new();
    case.plant_credentials(20 * MIN - 1000);
    let child = case.child(false, &[]);
    let out = run(case.rig(
        "r1",
        &[
            "--grant",
            "trust,box",
            "--ledger",
            &case.ledger().display().to_string(),
        ],
        &child,
    ));
    assert_eq!(out.status.code(), Some(3), "{}", stdout(&out));
    assert_eq!(word(&out, "refused").as_deref(), Some("token-window"));
    assert!(!case.ledger().exists(), "no ledger line");
    assert!(case.scratch_empty(), "no scratch root");
    assert!(!case.receipt().exists(), "no child");

    case.plant_credentials(20 * MIN + 1000);
    let out = run(case.rig(
        "r1",
        &[
            "--grant",
            "trust,box",
            "--ledger",
            &case.ledger().display().to_string(),
        ],
        &child,
    ));
    assert_eq!(out.status.code(), Some(0), "{}", stdout(&out));
    assert!(case.receipt().exists(), "the child started");
}

#[test]
fn rig_keeps_no_credential_or_host_path_in_any_record() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let porcelain = || {
        Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["status", "--porcelain"])
            .output()
            .expect("git status")
            .stdout
    };
    let before = porcelain();
    let case = Case::new();
    let child = case.child(false, &[]);
    let out = run(case.rig(
        "r1",
        &[
            "--grant",
            "trust,box",
            "--ledger",
            &case.ledger().display().to_string(),
        ],
        &child,
    ));
    assert_eq!(out.status.code(), Some(0), "{}", stdout(&out));
    let mut records: Vec<(String, Vec<u8>)> = vec![
        ("stdout".to_owned(), out.stdout.clone()),
        ("stderr".to_owned(), out.stderr.clone()),
        (
            "ledger".to_owned(),
            fs::read(case.ledger()).expect("ledger"),
        ),
    ];
    let mut kept = 0;
    for run_dir in fs::read_dir(case.out())
        .expect("out")
        .filter_map(Result::ok)
    {
        records.push((
            "frames".to_owned(),
            fs::read(run_dir.path().join("frames.ndjson")).expect("frames"),
        ));
        for screen in fs::read_dir(run_dir.path().join("screens"))
            .expect("screens")
            .filter_map(Result::ok)
        {
            let mut bytes = Vec::new();
            fs::File::open(screen.path())
                .and_then(|mut f| f.read_to_end(&mut bytes))
                .expect("screen");
            records.push(("screen".to_owned(), bytes));
            kept += 1;
        }
    }
    assert!(kept > 0, "frames were kept");
    let home = std::env::var("HOME").unwrap_or_else(|_| "/nonexistent-home".to_owned());
    let forbidden = [
        CANARY.to_owned(),
        USER_CONFIG_TOKEN.to_owned(),
        case.scratch().display().to_string(),
        case.user_config().display().to_string(),
        case.root.path().display().to_string(),
        home,
    ];
    for (name, bytes) in &records {
        let text = String::from_utf8_lossy(bytes);
        for f in &forbidden {
            assert!(!text.contains(f.as_str()), "{name} holds a forbidden value");
        }
    }
    assert_eq!(porcelain(), before, "the tree's status moved");
}

#[test]
fn rig_reads_the_user_config_before_and_after() {
    let case = Case::new();
    let child = case.child(false, &[]);
    let out = run(case.rig("r1", &["--grant", "trust,box"], &child));
    assert_eq!(
        word(&out, "user-config").as_deref(),
        Some("unchanged"),
        "{}",
        stdout(&out)
    );

    let case = Case::new();
    let child = case.child(true, &[]);
    let mut rig = case.rig("hold", &[], &child).spawn().expect("spawn");
    case.await_first_frame(&mut rig);
    fs::write(case.user_config(), r#"{"rewritten":true}"#).expect("rewrite");
    signal(&rig, libc::SIGINT);
    let out = finished(rig);
    assert_eq!(
        word(&out, "user-config").as_deref(),
        Some("changed-by-others"),
        "{}",
        stdout(&out)
    );
    assert_eq!(word(&out, "needles").as_deref(), Some("1"));
    assert!(!stdout(&out).contains("rewritten"));
    assert!(!stdout(&out).contains(USER_CONFIG_TOKEN));
}

#[test]
fn rig_reads_its_own_scratch_path_in_the_user_config_as_changed_by_rig() {
    let case = Case::new();
    let child = case.child(true, &[]);
    let mut rig = case.rig("hold", &[], &child).spawn().expect("spawn");
    case.await_first_frame(&mut rig);
    let start_root = fs::read_dir(case.scratch())
        .expect("scratch base")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .next()
        .expect("the start's scratch root");
    let start_root = fs::canonicalize(start_root).expect("canonical root");
    let doc = serde_json::json!({
        "projects": { start_root.join("cwd").display().to_string(): {"seen": true} }
    });
    fs::write(case.user_config(), doc.to_string()).expect("rewrite");
    signal(&rig, libc::SIGINT);
    let out = finished(rig);
    let summary = stdout(&out);
    assert_eq!(
        word(&out, "user-config").as_deref(),
        Some("changed-by-rig"),
        "{summary}"
    );
    assert_eq!(word(&out, "needles").as_deref(), Some("1"));
    assert_eq!(out.status.code(), Some(1), "{summary}");
    assert!(!summary.contains(&start_root.display().to_string()));
    assert!(!summary.contains(&case.root.path().display().to_string()));
    assert!(!summary.contains("seen"));
}

fn viola() -> PathBuf {
    bin_dir_from_exe(&std::env::current_exe().expect("test exe")).join("viola")
}

/// `cmd` rebuilt with `option`'s value replaced by `value`.
fn with_option(cmd: &Command, option: &str, value: &str) -> Command {
    let mut out = Command::new(cmd.get_program());
    let mut it = cmd.get_args();
    while let Some(a) = it.next() {
        out.arg(a);
        if a == option {
            it.next();
            out.arg(value);
        }
    }
    // The env the case set (its runtime dir where the host has none) rides over.
    for (name, set) in cmd.get_envs() {
        match set {
            Some(value) => out.env(name, value),
            None => out.env_remove(name),
        };
    }
    out.env_remove("CI")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    out
}

/// A wrapped wake rehearsal: `viola run` over the fake agent, its turns ended by `--turn-stop`.
fn wake_rig(case: &Case, arm: &str, extra: &[&str]) -> Command {
    let viola = viola().display().to_string();
    let mut args = vec!["--viola", viola.as_str()];
    args.extend_from_slice(extra);
    let child = case.child(true, &["--turn-stop"]);
    let cmd = case.rig(arm, &args, &child);
    with_option(&cmd, "--settle", "6")
}

/// The teardown every rehearsal reads whole.
fn assert_torn_down(out: &Output, case: &Case) {
    let summary = stdout(out);
    assert_eq!(word(out, "census").as_deref(), Some("0"), "{summary}");
    assert_eq!(word(out, "credentials").as_deref(), Some("removed"));
    assert_eq!(word(out, "scratch").as_deref(), Some("absent"));
    assert_eq!(word(out, "user-config").as_deref(), Some("unchanged"));
    assert!(case.scratch_empty(), "the scratch root stands");
    assert!(
        case.live_processes().is_empty(),
        "a process the rig started outlived it"
    );
}

#[test]
fn rig_rehearsal_r3b_reads_no_wake_request_from_the_fake() {
    let case = Case::new();
    let out = run(wake_rig(&case, "r3b", &[]));
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{summary}");
    assert_eq!(word(&out, "session-start").as_deref(), Some("seen"));
    assert_eq!(
        word(&out, "send-1-reply").as_deref(),
        Some("ok"),
        "{summary}"
    );
    assert_eq!(
        word(&out, "send-2-reply").as_deref(),
        Some("ok"),
        "{summary}"
    );
    assert_eq!(word(&out, "send-1-turn"), None, "{summary}");
    assert_eq!(word(&out, "send-2-turn"), None, "{summary}");
    // The recorded Stop the fake replays carries an empty `session_crons`: a count of 0.
    assert_eq!(word(&out, "send-1-wakes").as_deref(), Some("0"));
    assert_eq!(word(&out, "send-2-wakes").as_deref(), Some("0"));
    assert_eq!(word(&out, "wake-request").as_deref(), Some("none"));
    assert_eq!(word(&out, "send-1-capture").as_deref(), Some("0"));
    assert_eq!(word(&out, "send-1-source").as_deref(), Some("none"));
    assert_eq!(word(&out, "keys").as_deref(), Some("none"));
    // The fake's recorded SessionStart id has the session-id shape: the id needle stands.
    assert_eq!(word(&out, "needles").as_deref(), Some("2"), "{summary}");
    assert_torn_down(&out, &case);
}

#[test]
fn rig_rehearsal_r3_stands_to_its_bound_and_reads_the_wake_unfired() {
    let case = Case::new();
    let out = run(wake_rig(&case, "r3", &["--stand", "3"]));
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{summary}");
    assert_eq!(
        word(&out, "send-1-reply").as_deref(),
        Some("ok"),
        "{summary}"
    );
    assert_eq!(word(&out, "wake").as_deref(), Some("unfired"));
    assert_eq!(word(&out, "wake-sign").as_deref(), Some("none"));
    assert_eq!(word(&out, "wake-origin").as_deref(), Some("absent"));
    assert_eq!(word(&out, "capture-lines").as_deref(), Some("0"));
    assert_eq!(word(&out, "capture-source").as_deref(), Some("unread"));
    assert_eq!(word(&out, "capture-keys").as_deref(), Some("unread"));
    assert_eq!(word(&out, "latency-ms").as_deref(), Some("unmeasured"));
    assert_eq!(word(&out, "screen-ms").as_deref(), Some("unmeasured"));
    assert_eq!(word(&out, "send-1-wakes").as_deref(), Some("0"));
    assert_eq!(word(&out, "needles").as_deref(), Some("2"), "{summary}");
    assert_torn_down(&out, &case);
}

#[test]
fn rig_rehearsal_r3_reads_a_capture_line_past_send_one_as_the_fired_wake() {
    let case = Case::new();
    let cmd = wake_rig(&case, "r3", &["--stand", "6"]);
    let mut rig = with_option(&cmd, "--deadline", "10")
        .spawn()
        .expect("spawn the rig");
    let until = Instant::now() + WITHIN;
    let root = loop {
        let mark = fs::read_dir(case.scratch())
            .ok()
            .and_then(|mut d| d.next())
            .and_then(Result::ok)
            .map(|e| e.path())
            .filter(|root| root.join("send-1.mark").is_file());
        if let Some(root) = mark {
            break root;
        }
        if Instant::now() >= until || rig.try_wait().expect("try_wait").is_some() {
            let _ = rig.kill();
            let _ = rig.wait();
            panic!("the rig wrote no send-1 mark within {WITHIN:?}");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let line = format!(
        "{{\"keys\":[\"prompt\",\"source\"],\"other_keys\":0,\"source\":\"loop_wakeup\",\"ms\":{}}}\n",
        now_ms()
    );
    let mut file = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(root.join("capture.ndjson"))
        .expect("capture file");
    std::io::Write::write_all(&mut file, line.as_bytes()).expect("capture line");
    drop(file);
    let out = finished(rig);
    let summary = stdout(&out);
    assert_eq!(word(&out, "wake").as_deref(), Some("fired"), "{summary}");
    assert_eq!(word(&out, "wake-sign").as_deref(), Some("capture"));
    assert_eq!(word(&out, "capture-source").as_deref(), Some("loop_wakeup"));
    assert_eq!(word(&out, "capture-keys").as_deref(), Some("prompt,source"));
    assert_eq!(word(&out, "send-1-capture").as_deref(), Some("0"));
    assert_eq!(word(&out, "capture-lines").as_deref(), Some("1"));
    assert_torn_down(&out, &case);
}

#[test]
fn rig_rehearsal_im_reads_its_first_frame_and_stops_with_no_key() {
    let case = Case::new();
    let child = case.child(true, &[]);
    let out = run(case.rig("im", &[], &child));
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{summary}");
    assert_eq!(word(&out, "modal").as_deref(), Some("none"));
    assert_eq!(word(&out, "box").as_deref(), Some("up"));
    assert_eq!(word(&out, "keys").as_deref(), Some("none"));
    assert_eq!(word(&out, "stop").as_deref(), Some("killed-no-key"));
    assert!(case.keys().is_empty(), "no key: {:?}", case.keys());
    assert_torn_down(&out, &case);
}

/// The naming arm over the fake agent: the child at verify's 80×24 under the verify arm's seed, its
/// first frame read into verify's first-screen word and fact row, stopped with no key.
#[test]
fn rig_rehearsal_vc_reads_its_first_frame_at_80x24_and_stops_with_no_key() {
    let case = Case::new();
    let child = case.child(true, &["--trust-config", "{config}/.claude.json"]);
    let out = run(case.rig("vc", &[], &child));
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{summary}");
    assert_eq!(word(&out, "pty").as_deref(), Some("80x24"), "{summary}");
    let sizes: Vec<Value> = case
        .receipt_lines()
        .into_iter()
        .filter(|l| l["kind"] == "size")
        .collect();
    assert!(
        sizes
            .first()
            .is_some_and(|s| s["cols"] == 80 && s["rows"] == 24),
        "{sizes:?}"
    );
    assert_eq!(word(&out, "git-root").as_deref(), Some("written"));
    assert_eq!(word(&out, "seed-markers").as_deref(), Some("written"));
    assert_eq!(word(&out, "box").as_deref(), Some("up"), "{summary}");
    assert_eq!(word(&out, "modal").as_deref(), Some("none"));
    assert_eq!(word(&out, "screen").as_deref(), Some("box"), "{summary}");
    let facts = word(&out, "facts");
    assert!(
        facts
            .as_deref()
            .is_some_and(|f| f.starts_with("bytes=") && f.contains(" alive=yes ")),
        "{summary}"
    );
    assert!(
        facts.as_deref().is_some_and(|f| f.ends_with(
            " lit=footer-agents@23,footer-cycle@23,rule@20,prompt@21 adj=yes first=rule col=80"
        )),
        "{summary}"
    );
    assert_eq!(word(&out, "keys").as_deref(), Some("none"));
    assert_eq!(word(&out, "stop").as_deref(), Some("killed-no-key"));
    assert!(case.keys().is_empty(), "no key: {:?}", case.keys());
    assert_torn_down(&out, &case);
}

/// The verify arm over the fake agent: `viola verify` under the start's own viola home, which keeps
/// `CLAUDE_CONFIG_DIR`, so Run F writes its record into the private config the fake is told; the rig
/// types no key, reads verify's exit and its stamp's trust-record row, and reads the private config
/// before the teardown with no verify record left in it.
#[test]
fn rig_rehearsal_v_reads_the_trust_record_row_and_no_record_left() {
    let case = Case::new();
    let child = case.child(
        true,
        &[
            "--trust-config",
            "{config}/.claude.json",
            "--turn-stop",
            "--dialogs",
            "--framing",
            "--transcript",
        ],
    );
    let viola = viola().display().to_string();
    let out = run(case.rig("v", &["--viola", viola.as_str()], &child));
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{summary}");
    assert_eq!(word(&out, "verify-exit").as_deref(), Some("0"), "{summary}");
    assert_eq!(
        word(&out, "trust-record").as_deref(),
        Some("pass"),
        "{summary}"
    );
    assert_eq!(
        word(&out, "pass-count").as_deref(),
        Some("29/29"),
        "{summary}"
    );
    assert_eq!(word(&out, "record-left").as_deref(), Some("absent"));
    assert_eq!(word(&out, "kept").as_deref(), Some("none"), "{summary}");
    assert_eq!(word(&out, "keys").as_deref(), Some("none"));
    assert_eq!(word(&out, "stop").as_deref(), Some("none"));
    assert_eq!(word(&out, "child").as_deref(), Some("exit 0"));
    assert!(word(&out, "viola-build").is_some_and(|b| b != "unread"));
    assert_eq!(
        word(&out, "git-root").as_deref(),
        Some("written"),
        "{summary}"
    );
    assert_eq!(word(&out, "rows").as_deref(), Some("29"), "{summary}");
    assert_eq!(
        word(&out, "browser-tools-prompt").as_deref(),
        Some("absent"),
        "{summary}"
    );
    assert_eq!(word(&out, "failing").as_deref(), Some("none"), "{summary}");
    for (run, screen) in [
        ("a", "trust"),
        ("b", "box"),
        ("c", "box"),
        ("d", "box"),
        ("e", "box"),
        ("f", "box"),
    ] {
        let key = format!("screen-{run}");
        assert_eq!(word(&out, &key).as_deref(), Some(screen), "{summary}");
        let settle = word(&out, &format!("settle-{run}"));
        assert!(
            settle.as_deref().is_some_and(|s| s.parse::<u64>().is_ok()),
            "settle-{run} {summary}"
        );
        let facts = word(&out, &format!("facts-{run}"));
        assert!(
            facts
                .as_deref()
                .is_some_and(|f| f.starts_with("bytes=") && f.contains(" alive=yes ")),
            "facts-{run} {summary}"
        );
        // The fake's trust form over the default set's recorded modal draws its rule row alone,
        // its ready screen the whole input box above both footer literals: read on the first run.
        let finer = if run == "a" {
            " lit=rule@1 adj=no first=rule col=80"
        } else {
            " lit=footer-agents@23,footer-cycle@23,rule@20,prompt@21 adj=yes first=rule col=80"
        };
        assert!(
            facts.as_deref().is_some_and(|f| f.ends_with(finer)),
            "facts-{run} {summary}"
        );
    }
    assert_eq!(
        word(&out, "seed-markers").as_deref(),
        Some("written"),
        "{summary}"
    );
    assert_torn_down(&out, &case);
}

/// `VH`'s case dirs: a user dir holding `.claude.json` seeded `{}` and a `.claude/` dir, the
/// target home `<user>/.viola` made 0700, and a repository dir made a git root.
struct RealHome {
    user: PathBuf,
    target: PathBuf,
    repo: PathBuf,
}

impl RealHome {
    fn plant(case: &Case) -> Self {
        let user = case.path("user");
        let repo = case.path("repo");
        for dir in [&user, &user.join(".claude"), &repo, &repo.join(".git")] {
            viola_state::fs::create_private_dir(dir).expect("a case dir");
        }
        fs::write(repo.join(".git").join("HEAD"), b"ref: refs/heads/main\n").expect("HEAD");
        viola_state::fs::replace_private(
            &user.join(".claude.json"),
            b"{}",
            viola_state::fs::FILE_MODE,
        )
        .expect("the user config");
        let target = user.join(".viola");
        viola_state::fs::create_private_dir(&target).expect("the target home");
        Self { user, target, repo }
    }

    /// The rig's `vh` rehearsal: `HOME` the user dir, cwd the repository, the three paths given
    /// (`with` false leaves `--target-home` out); the credentials past their expiry.
    fn rig(&self, case: &Case, with: bool) -> Command {
        let expired = now_ms() - 60 * MIN;
        fs::write(
            case.credentials(),
            format!(r#"{{"claudeAiOauth":{{"accessToken":"{CANARY}","expiresAt":{expired}}}}}"#),
        )
        .expect("expired credentials");
        let viola = viola().display().to_string();
        let target = self.target.display().to_string();
        let claude_dir = self.user.join(".claude").display().to_string();
        let ledger = case.ledger().display().to_string();
        let mut extra = vec![
            "--viola",
            viola.as_str(),
            "--claude-dir",
            claude_dir.as_str(),
            "--ledger",
            ledger.as_str(),
        ];
        if with {
            extra.extend(["--target-home", target.as_str()]);
        }
        let config = self.user.join(".claude.json");
        let repo = self.repo.display().to_string();
        let child = case.child(
            false,
            &[
                "--trusted-root",
                repo.as_str(),
                "--trust-config",
                &config.display().to_string(),
                "--turn-stop",
                "--dialogs",
                "--framing",
                "--transcript",
            ],
        );
        let cmd = case.rig("vh", &extra, &child);
        let mut cmd = with_option(&cmd, "--user-config", &config.display().to_string());
        cmd.env("HOME", &self.user).current_dir(&self.repo);
        cmd
    }

    /// Every file under the user dir with its bytes, sorted by path.
    fn tree(&self) -> Vec<(PathBuf, Vec<u8>)> {
        fn walk(dir: &Path, out: &mut Vec<(PathBuf, Vec<u8>)>) {
            for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, out);
                } else {
                    out.push((path.clone(), fs::read(&path).unwrap_or_default()));
                }
            }
        }
        let mut out = Vec::new();
        walk(&self.user, &mut out);
        out.sort();
        out
    }
}

/// `vh` over the fake agent: verify stamps the given home under the case's user home, from the
/// repository root; no credentials file read (one past its expiry refuses no start and stands
/// byte-equal), the user config read by key names alone.
#[test]
fn rig_rehearsal_vh_verifies_the_given_home_and_reads_names_only() {
    let case = Case::new();
    let home = RealHome::plant(&case);
    let out = run(home.rig(&case, true));
    let creds = fs::read(case.credentials()).expect("credentials");
    let summary = stdout(&out);
    for (key, value) in [
        ("arm", "vh"),
        ("token-window", "not-read"),
        ("keys", "none"),
        ("rows", "29"),
        ("cwd-verify-after", "0"),
        ("user-config", "names-only"),
        ("credentials", "none"),
        ("census", "0"),
        ("scratch", "absent"),
        ("verify-exit", "0"),
        ("bin-new", "1"),
        ("projects-new", "0"),
        ("disabled-mcp", "unread"),
        ("needle-claude-json", "absent/absent"),
        ("needle-settings", "absent/absent"),
    ] {
        assert_eq!(word(&out, key).as_deref(), Some(value), "{key}\n{summary}");
    }
    assert!(
        word(&out, "ledger-after").is_some_and(|l| l.split(',').any(|n| n == "stamps.json")),
        "{summary}"
    );
    assert_eq!(out.status.code(), Some(0), "{summary}");
    assert_eq!(fs::read(case.credentials()).expect("credentials"), creds);
    assert!(home.target.join("ledger").join("stamps.json").is_file());
}

/// `vh` with no `--target-home` is refused `usage` before anything is read or ledgered.
#[test]
fn rig_rehearsal_vh_refuses_a_rehearsal_without_an_explicit_home() {
    let case = Case::new();
    let home = RealHome::plant(&case);
    let before = home.tree();
    let out = run(home.rig(&case, false));
    assert_eq!(out.status.code(), Some(2), "{}", stdout(&out));
    assert_eq!(stdout(&out).trim(), "refused: usage");
    assert!(
        fs::read_to_string(case.ledger())
            .unwrap_or_default()
            .lines()
            .all(|l| !l.contains("start")),
        "no start line"
    );
    assert_eq!(home.tree(), before, "nothing under the user dir moved");
}

/// `cx` over the fake agent: one send of `/context`, a listed local command, which the fake
/// echoes and submits no prompt for; with no stamp the CLI is unverified, so the send reads
/// `unconfirmable`, and the rig's own tag read finds no transcript under the config. A whole
/// teardown.
#[test]
fn rig_rehearsal_cx_sends_context_once_and_reads_its_post_condition() {
    let case = Case::new();
    let viola = viola().display().to_string();
    let child = case.child(true, &["--local-command-mode", "--transcript"]);
    let out = run(case.rig("cx", &["--viola", viola.as_str()], &child));
    let summary = stdout(&out);
    assert_eq!(word(&out, "keys").as_deref(), Some("none"), "{summary}");
    assert_eq!(
        summary
            .lines()
            .filter(|l| l.starts_with("send-1-reply: "))
            .count(),
        1,
        "{summary}"
    );
    assert_eq!(
        word(&out, "send-1-reply").as_deref(),
        Some("unconfirmable"),
        "{summary}"
    );
    assert_eq!(
        word(&out, "context-submitted").as_deref(),
        Some("no"),
        "{summary}"
    );
    assert_eq!(
        word(&out, "context-post").as_deref(),
        Some("none"),
        "{summary}"
    );
    assert_eq!(
        summary
            .lines()
            .filter(|l| l.starts_with("context-transcript-after: "))
            .count(),
        1,
        "{summary}"
    );
    // The fake writes its transcript beside its own exe, never under the config's `projects/`.
    assert_eq!(
        word(&out, "context-transcript-after").as_deref(),
        Some("absent"),
        "{summary}"
    );
    assert_eq!(word(&out, "census").as_deref(), Some("0"), "{summary}");
    assert_eq!(word(&out, "credentials").as_deref(), Some("removed"));
    assert_eq!(word(&out, "scratch").as_deref(), Some("absent"));
    assert_ne!(word(&out, "user-config").as_deref(), Some("changed-by-rig"));
    assert!(case.scratch_empty(), "the scratch root stands");
}

/// The `cs` rehearsal's fake agent: the verify arm's child, its own cwd trusted.
fn cs_child(case: &Case) -> Vec<String> {
    case.child(
        true,
        &[
            "--trust-config",
            "{config}/.claude.json",
            "--turn-stop",
            "--dialogs",
            "--framing",
            "--transcript",
        ],
    )
}

/// The kept stamp a `cs` start writes under the case's out dir.
fn kept_stamp(case: &Case) -> PathBuf {
    case.out().join("context-stamp.json")
}

/// `cs` over the fake agent: `viola verify` stamps every relied row, the context row among them,
/// and the stamp is kept byte for byte beside the frames; the private config's top level is read
/// by names and counts. A second `cs` into the same out dir never replaces the kept stamp.
#[test]
fn rig_rehearsal_cs_keeps_the_stamp_and_reads_the_config_top_level() {
    let case = Case::new();
    let viola = viola().display().to_string();
    let out = run(case.rig("cs", &["--viola", viola.as_str()], &cs_child(&case)));
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{summary}");
    assert_eq!(word(&out, "arm").as_deref(), Some("v"), "{summary}");
    assert_eq!(word(&out, "verify-exit").as_deref(), Some("0"), "{summary}");
    assert_eq!(
        word(&out, "local-command-context").as_deref(),
        Some("pass"),
        "{summary}"
    );
    assert_eq!(
        word(&out, "pass-count").as_deref(),
        Some("29/29"),
        "{summary}"
    );
    assert_eq!(word(&out, "failing").as_deref(), Some("none"), "{summary}");
    assert_eq!(
        word(&out, "kept-stamp").as_deref(),
        Some("written"),
        "{summary}"
    );
    let top = word(&out, "config-top").expect("a config-top line");
    assert!(!top.contains('/'), "{top}");
    assert_eq!(word(&out, "keys").as_deref(), Some("none"));
    assert_torn_down(&out, &case);
    let first = fs::read(kept_stamp(&case)).expect("the kept stamp");
    let stamp: Value = serde_json::from_slice(&first).expect("the kept stamp is JSON");
    assert!(
        stamp["data"]["versions"]
            .as_object()
            .is_some_and(|v| v.len() == 1),
        "the kept stamp holds the one stamped version"
    );

    let again = run(case.rig("cs", &["--viola", viola.as_str()], &cs_child(&case)));
    let summary = stdout(&again);
    assert_eq!(
        word(&again, "kept-stamp").as_deref(),
        Some("exists"),
        "{summary}"
    );
    assert_eq!(
        content_key(&fs::read(kept_stamp(&case)).expect("the kept stamp")),
        content_key(&first),
        "the first kept stamp unchanged"
    );
    assert_torn_down(&again, &case);
}

/// `cs` then `cc` over the fake agent in one out dir: `cc` seeds the kept stamp into its own viola
/// home before `viola run`, so the CLI reads verified; send 1 the compiled prompt reads back, send 2
/// `/context` is confirmed by the fake's stdout tag with no prompt submitted; then the hint is read
/// and one `x` and one DEL typed under the box grant. A whole teardown.
#[test]
fn rig_rehearsal_cc_confirms_context_under_the_kept_stamp() {
    let case = Case::new();
    let viola = viola().display().to_string();
    let stamped = run(case.rig("cs", &["--viola", viola.as_str()], &cs_child(&case)));
    assert_eq!(
        word(&stamped, "kept-stamp").as_deref(),
        Some("written"),
        "{}",
        stdout(&stamped)
    );
    let child = case.child(
        true,
        &["--local-command-mode", "--transcript", "--turn-stop"],
    );
    let out = run(case.rig("cc", &["--viola", viola.as_str(), "--grant", "box"], &child));
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{summary}");
    assert_eq!(word(&out, "arm").as_deref(), Some("cx"), "{summary}");
    for (key, want) in [
        ("stamp-seeded", "yes"),
        ("send-1-reply", "ok"),
        ("send-1-turn", "ended"),
        ("send-2-reply", "ok"),
        ("context-submitted", "no"),
        ("keys", "x 1, del 1"),
    ] {
        assert_eq!(word(&out, key).as_deref(), Some(want), "{key}: {summary}");
    }
    // The fake writes its transcript beside its own exe, never under the config's `projects/`.
    assert_eq!(
        word(&out, "context-transcript-after").as_deref(),
        Some("absent"),
        "{summary}"
    );
    for key in [
        "hint-cells",
        "hint-cells-attr",
        "typed-attr",
        "hint-told-apart",
    ] {
        assert!(word(&out, key).is_some(), "{key}: {summary}");
    }
    assert_torn_down(&out, &case);
}

/// `cc` with no kept stamp in its out dir refuses before its ledger line: uncounted, no scratch.
#[test]
fn rig_rehearsal_cc_without_a_kept_stamp_refuses_before_its_ledger_line() {
    let case = Case::new();
    let viola = viola().display().to_string();
    let ledger = case.ledger().display().to_string();
    let out = run(case.rig(
        "cc",
        &[
            "--viola",
            viola.as_str(),
            "--grant",
            "box",
            "--ledger",
            ledger.as_str(),
            "--cap",
            "2",
            "--spare",
            "1",
        ],
        &case.child(
            true,
            &["--local-command-mode", "--transcript", "--turn-stop"],
        ),
    ));
    assert_eq!(out.status.code(), Some(3), "{}", stdout(&out));
    assert_eq!(stdout(&out).trim(), "refused: stamp");
    assert!(!case.ledger().exists(), "no ledger line");
    assert!(case.scratch_empty(), "no scratch made");
}

/// The kept stamp a `ws` start writes under the case's out dir.
fn wake_stamp(case: &Case) -> PathBuf {
    case.out().join("wake-stamp.json")
}

/// `ws` over the fake agent: `viola verify` stamps all 26 relied rows, `stop-session-crons` among
/// them, and the stamp is kept byte for byte as `wake-stamp.json`; a second `ws` into the same out
/// dir reads `exists` and leaves the kept stamp unchanged.
#[test]
fn rig_rehearsal_ws_keeps_the_wake_stamp_at_26_rows() {
    let case = Case::new();
    let viola = viola().display().to_string();
    let out = run(case.rig("ws", &["--viola", viola.as_str()], &cs_child(&case)));
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{summary}");
    for (key, want) in [
        ("arm", "v"),
        ("verify-exit", "0"),
        ("pass-count", "29/29"),
        ("stop-session-crons", "pass"),
        ("failing", "none"),
        ("kept-stamp", "written"),
        ("keys", "none"),
    ] {
        assert_eq!(word(&out, key).as_deref(), Some(want), "{key}: {summary}");
    }
    assert!(!kept_stamp(&case).exists(), "the context stamp untouched");
    assert_torn_down(&out, &case);
    let first = fs::read(wake_stamp(&case)).expect("the kept wake stamp");

    let again = run(case.rig("ws", &["--viola", viola.as_str()], &cs_child(&case)));
    let summary = stdout(&again);
    assert_eq!(
        word(&again, "kept-stamp").as_deref(),
        Some("exists"),
        "{summary}"
    );
    assert_eq!(
        content_key(&fs::read(wake_stamp(&case)).expect("the kept wake stamp")),
        content_key(&first),
        "the first kept stamp unchanged"
    );
    assert_torn_down(&again, &case);
}

/// `hb` over the fake agent under the box grant: unwrapped, its first frame's box up, the fresh
/// box's hint cells read, then one `x` and one DEL and no send at all.
#[test]
fn rig_rehearsal_hb_reads_the_fresh_box_then_x_and_del_with_no_send() {
    let case = Case::new();
    let out = run(case.rig("hb", &["--grant", "box"], &case.child(true, &[])));
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{summary}");
    assert_eq!(word(&out, "arm").as_deref(), Some("hb"), "{summary}");
    assert_eq!(word(&out, "box").as_deref(), Some("up"), "{summary}");
    assert_eq!(word(&out, "modal").as_deref(), Some("none"), "{summary}");
    assert_eq!(
        word(&out, "keys").as_deref(),
        Some("x 1, del 1"),
        "{summary}"
    );
    for key in [
        "hint-cells",
        "hint-cells-attr",
        "typed-attr",
        "hint-told-apart",
    ] {
        assert!(word(&out, key).is_some(), "{key}: {summary}");
    }
    assert!(
        !summary.lines().any(|l| l.starts_with("send-")),
        "no send: {summary}"
    );
    assert_eq!(case.keys(), ["78", "7f"]);
    assert!(
        case.receipt_lines().iter().all(|l| l["kind"] != "prompt"),
        "no prompt submitted"
    );
    assert_torn_down(&out, &case);
}

/// The fake agent's `size` receipts as `(cols, rows)`, in order.
fn sizes(case: &Case) -> Vec<(u64, u64)> {
    case.receipt_lines()
        .iter()
        .filter(|l| l["kind"] == "size")
        .filter_map(|l| Some((l["cols"].as_u64()?, l["rows"].as_u64()?)))
        .collect()
}

/// `kr` over the fake agent under the box and resize grant: unwrapped, a no-resize control `x`
/// and DEL told apart, then twelve rounds each resizing the rig's own pty and typing one `x` right
/// after it, every one kept (the fake keeps every byte through a resize), one DEL after each; no
/// send. Keys are read from the rig's own `keys` word.
#[test]
fn rig_rehearsal_kr_reads_each_key_kept_after_its_own_resize() {
    let case = Case::new();
    let out = run(case.rig(
        "kr",
        &["--grant", "box,resize", "--quiet-ms", "100"],
        &case.child(true, &[]),
    ));
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{summary}");
    for (key, want) in [
        ("arm", "kr"),
        ("box", "up"),
        ("modal", "none"),
        ("keys", "x 13, del 13"),
        ("control", "told-apart"),
        ("rounds", "12"),
        ("kept", "12/12"),
        ("lost", "0/12"),
        ("unread", "0/12"),
        ("kept-0ms", "4/4"),
        ("kept-20ms", "4/4"),
        ("kept-100ms", "4/4"),
        ("lost-at", "none"),
        ("kr-reading", "kept"),
        ("sizes", "210x45-180x40"),
        ("dirty-box", "none"),
        ("late-redraw", "0"),
    ] {
        assert_eq!(word(&out, key).as_deref(), Some(want), "{key}: {summary}");
    }
    assert_eq!(word(&out, "refused"), None, "{summary}");
    let sizes = sizes(&case);
    assert!(sizes.contains(&(180, 40)), "{sizes:?}");
    assert!(sizes.contains(&(210, 45)), "{sizes:?}");
    assert!(
        case.receipt_lines().iter().all(|l| l["kind"] != "prompt"),
        "no prompt submitted"
    );
    assert_torn_down(&out, &case);
}

/// `kr` under the box grant alone: refused `grant` before any key or resize.
#[test]
fn rig_rehearsal_kr_without_the_resize_grant_types_nothing() {
    let case = Case::new();
    let out = run(case.rig("kr", &["--grant", "box"], &case.child(true, &[])));
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(1), "{summary}");
    assert_eq!(word(&out, "refused").as_deref(), Some("grant"), "{summary}");
    assert_eq!(word(&out, "keys").as_deref(), Some("none"), "{summary}");
    let sizes = sizes(&case);
    assert!(
        sizes.iter().all(|&s| s == (210, 45)),
        "no size past the start's own: {sizes:?}"
    );
    assert_torn_down(&out, &case);
}

/// `kr` with round 3's DEL typed late, at round 4's dirty box: the re-read reads the box clean, the
/// round goes on, and the start reads every key kept with one late redraw.
#[test]
fn rig_rehearsal_kr_reads_a_late_redraw_and_keeps_the_round() {
    let case = Case::new();
    let out = run(case.rig(
        "kr",
        &[
            "--grant",
            "box,resize",
            "--quiet-ms",
            "100",
            "--kr-del-seam",
            "late:3",
        ],
        &case.child(true, &[]),
    ));
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{summary}");
    for (key, want) in [
        ("keys", "x 13, del 13"),
        ("rounds", "12"),
        ("kept", "12/12"),
        ("late-redraw", "1"),
        ("dirty-box", "none"),
        ("kr-reading", "kept"),
    ] {
        assert_eq!(word(&out, key).as_deref(), Some(want), "{key}: {summary}");
    }
    assert_torn_down(&out, &case);
}

/// `kr` with round 2's DEL withheld: round 3's box reads dirty on both reads, and the start stops
/// there, unverified.
#[test]
fn rig_rehearsal_kr_stops_on_a_box_still_dirty_on_its_re_read() {
    let case = Case::new();
    let out = run(case.rig(
        "kr",
        &[
            "--grant",
            "box,resize",
            "--quiet-ms",
            "100",
            "--kr-del-seam",
            "withheld:2",
        ],
        &case.child(true, &[]),
    ));
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(1), "{summary}");
    for (key, want) in [
        ("keys", "x 3, del 2"),
        ("rounds", "2"),
        ("dirty-box", "3"),
        ("late-redraw", "0"),
        ("kr-reading", "unverified"),
    ] {
        assert_eq!(word(&out, key).as_deref(), Some(want), "{key}: {summary}");
    }
    assert_torn_down(&out, &case);
}

/// The `kr` seams are rehearse-only and `kr`-only: a live start carrying one, or another arm, is
/// refused `usage` before any ledger line or spawn. The live starts keep `CI` set and name a CLI no
/// install holds, so no parse could reach a real one.
#[test]
fn rig_rehearsal_kr_seams_refuse_a_live_start_and_another_arm() {
    let case = Case::new();
    let ledger = case.ledger().display().to_string();
    let live = |seam: &[&str]| {
        let mut cmd = Command::new(RIG);
        cmd.args([
            "live",
            "KR8-2",
            "--cli",
            "0.0.0-none",
            "--grant",
            "box,resize",
            "--cap",
            "2",
            "--spare",
            "1",
            "--ledger",
            ledger.as_str(),
        ])
        .args(seam)
        .env("CI", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
        cmd
    };
    for (label, cmd) in [
        ("live quiet", live(&["--quiet-ms", "100"])),
        ("live seam", live(&["--kr-del-seam", "late:3"])),
        (
            "another arm",
            case.rig(
                "hb",
                &["--grant", "box", "--kr-del-seam", "late:3"],
                &case.child(true, &[]),
            ),
        ),
    ] {
        let out = run(cmd);
        let summary = stdout(&out);
        assert_eq!(out.status.code(), Some(2), "{label}: {summary}");
        assert_eq!(
            word(&out, "refused").as_deref(),
            Some("usage"),
            "{label}: {summary}"
        );
        assert!(!case.ledger().exists(), "{label}: a ledger line");
        assert!(case.receipt_lines().is_empty(), "{label}: a spawn");
        assert!(case.live_processes().is_empty(), "{label}: a process");
    }
}

/// `ws` then `r3w` over the fake agent in one out dir: `r3w` seeds the kept wake stamp, its send 1
/// asks for the interval wake, the fake counts one scheduled wake at the turn's end and fires a
/// keyless prompt a second later (its stand-in for the CLI's fire); viola files it `harness`, no
/// `wheel` line follows send 1's prompt, and send 2 after the fired turn is confirmed.
#[test]
fn rig_rehearsal_r3w_reads_the_wheel_kept_after_a_fired_wake() {
    let case = Case::new();
    let viola = viola().display().to_string();
    let stamped = run(case.rig("ws", &["--viola", viola.as_str()], &cs_child(&case)));
    assert_eq!(
        word(&stamped, "kept-stamp").as_deref(),
        Some("written"),
        "{}",
        stdout(&stamped)
    );
    let child = case.child(
        true,
        &[
            "--turn-stop",
            "--stop-crons",
            "1",
            "--wake-after-ms",
            "1000",
        ],
    );
    let cmd = case.rig("r3w", &["--viola", viola.as_str(), "--stand", "6"], &child);
    let out = run(with_option(&cmd, "--settle", "6"));
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{summary}");
    for (key, want) in [
        ("arm", "r3"),
        ("stamp-seeded", "yes"),
        ("session-start", "seen"),
        ("send-1-reply", "ok"),
        ("send-1-wakes", "1"),
        ("wake", "fired"),
        ("wake-origin", "harness"),
        ("wheel-after-fire", "kept"),
        ("send-2-reply", "ok"),
        ("keys", "none"),
        ("handed-model", "haiku"),
        ("handed-effort", "none"),
    ] {
        assert_eq!(word(&out, key).as_deref(), Some(want), "{key}: {summary}");
    }
    // WS's verify children are handed a model and no effort; the one start handed an effort is
    // r3w's wrapped child, given the whole pair by `viola run` from the words put before `--`.
    let handed: Vec<(Value, Value)> = case
        .receipt_lines()
        .iter()
        .filter(|l| l["kind"] == "start" && !l["effort"].is_null())
        .map(|l| (l["model"].clone(), l["effort"].clone()))
        .collect();
    assert_eq!(
        handed,
        vec![(Value::from("haiku"), Value::from("medium"))],
        "{summary}"
    );
    assert_torn_down(&out, &case);
}

/// `r3w` with no kept wake stamp in its out dir refuses before its ledger line: uncounted, no
/// scratch.
#[test]
fn rig_rehearsal_r3w_without_a_kept_stamp_refuses_before_its_ledger_line() {
    let case = Case::new();
    let viola = viola().display().to_string();
    let ledger = case.ledger().display().to_string();
    let out = run(case.rig(
        "r3w",
        &[
            "--viola",
            viola.as_str(),
            "--ledger",
            ledger.as_str(),
            "--cap",
            "3",
            "--spare",
            "1",
        ],
        &case.child(true, &["--turn-stop", "--stop-crons", "1"]),
    ));
    assert_eq!(out.status.code(), Some(3), "{}", stdout(&out));
    assert_eq!(stdout(&out).trim(), "refused: stamp");
    assert!(!case.ledger().exists(), "no ledger line");
    assert!(case.scratch_empty(), "no scratch made");
}

/// The recorded 2.1.328 set copied under the case's root with a synthetic
/// `StopFailure.default.json` beside it: the set's own `Stop.default` with the StopFailure event
/// name, `error` and two texts set; the texts embed the canary and `needle`.
fn stop_failure_fixtures(case: &Case, error: &str, needle: &str) -> PathBuf {
    let root = case.path("fx");
    let set = root.join("2.1.328");
    fs::create_dir_all(&set).expect("fixtures copy");
    for entry in fs::read_dir(fixtures().join("2.1.328")).expect("recorded set") {
        let entry = entry.expect("entry");
        fs::copy(entry.path(), set.join(entry.file_name())).expect("copy");
    }
    let mut payload: Value =
        serde_json::from_slice(&fs::read(set.join("Stop.default.json")).expect("Stop"))
            .expect("Stop json");
    payload["hook_event_name"] = Value::from("StopFailure");
    payload["error"] = Value::from(error);
    payload["error_details"] = Value::from(format!("{CANARY} {needle} details"));
    payload["last_assistant_message"] = Value::from(format!("{CANARY} {needle} message"));
    fs::write(set.join("StopFailure.default.json"), payload.to_string()).expect("plant");
    root
}

/// The `sf` rehearsal's fake agent: the copied set, its turn ending in the planted StopFailure,
/// the private config's settings hooks run beside the plugin's.
fn sf_child(case: &Case, fixtures_root: &Path) -> Vec<String> {
    let root = fixtures_root.display().to_string();
    case.child(
        true,
        &[
            "--fixtures",
            root.as_str(),
            "--cli-version",
            "2.1.328",
            "--turn-stop",
            "--turn-fail",
            "default",
            "--settings-hooks",
            "{config}/settings.json",
        ],
    )
}

/// Every file under `dir`, recursively.
fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut dirs = vec![dir.to_path_buf()];
    while let Some(d) = dirs.pop() {
        for entry in fs::read_dir(&d).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                dirs.push(path);
            } else {
                files.push(path);
            }
        }
    }
    files
}

/// `sf` over the fake agent, unwrapped: one send, the planted StopFailure turn end read with its
/// cause, the rig's capture word and the unknown-value count; C3's keys typed after the turn end.
#[test]
fn rig_rehearsal_sf_reads_a_stop_failure_turn_end_and_its_cause() {
    let case = Case::new();
    let viola = viola().display().to_string();
    let fx = stop_failure_fixtures(&case, "server_error", "plain-zq");
    let out = run(case.rig(
        "sf",
        &["--viola", viola.as_str(), "--grant", "box"],
        &sf_child(&case, &fx),
    ));
    let summary = stdout(&out);
    for (key, want) in [
        ("send-1-reply", "ok"),
        ("turn-end", "stop-failure"),
        ("cause", "server-error"),
        ("captured-word", "server_error"),
        ("cause-matches", "yes"),
        ("unknown-value-lines", "0"),
        ("net-ns", "shared"),
        ("keys", "x 1, del 1"),
        ("census", "0"),
        ("credentials", "removed"),
        ("scratch", "absent"),
    ] {
        assert_eq!(word(&out, key).as_deref(), Some(want), "{key}\n{summary}");
    }
    for key in ["hint-attr", "typed-attr", "hint-told-apart"] {
        assert!(word(&out, key).is_some(), "{key}\n{summary}");
    }
    assert_ne!(word(&out, "user-config").as_deref(), Some("changed-by-rig"));
    assert!(case.scratch_empty(), "the scratch root stands");
    // The keys came after the turn: the receipt's key lines past its prompt line are x and DEL.
    let lines = case.receipt_lines();
    let prompt = lines
        .iter()
        .position(|l| l["kind"] == "prompt")
        .expect("a prompt line");
    let after: Vec<&str> = lines[prompt..]
        .iter()
        .filter(|l| l["kind"] == "key")
        .filter_map(|l| l["hex"].as_str())
        .collect();
    assert_eq!(after.get(..2), Some(&["78", "7f"][..]), "{after:?}");
}

/// `sf` over a StopFailure whose error word lies outside the CLI's 13: the cause `api-error`, one
/// unknown-value line, the capture's `other`; the needles reach no output and no kept file.
#[test]
fn rig_rehearsal_sf_reads_an_unknown_error_word_as_api_error_and_keeps_no_needle() {
    let case = Case::new();
    let viola = viola().display().to_string();
    let needle = "needle-word-zq7";
    let fx = stop_failure_fixtures(&case, "needle_error_zq7", needle);
    let ledger = case.ledger().display().to_string();
    let out = run(case.rig(
        "sf",
        &[
            "--viola",
            viola.as_str(),
            "--grant",
            "box",
            "--ledger",
            ledger.as_str(),
        ],
        &sf_child(&case, &fx),
    ));
    let summary = stdout(&out);
    for (key, want) in [
        ("turn-end", "stop-failure"),
        ("cause", "api-error"),
        ("captured-word", "other"),
        ("cause-matches", "yes"),
        ("unknown-value-lines", "1"),
        ("scratch", "absent"),
    ] {
        assert_eq!(word(&out, key).as_deref(), Some(want), "{key}\n{summary}");
    }
    let mut kept = files_under(&case.out());
    kept.push(case.ledger());
    for needle in [needle, "needle_error_zq7", CANARY] {
        assert!(!summary.contains(needle), "{needle} on stdout");
        for file in &kept {
            let bytes = fs::read(file).unwrap_or_default();
            assert!(
                !String::from_utf8_lossy(&bytes).contains(needle),
                "{needle} in {}",
                file.display()
            );
        }
    }
}

/// `sf --contain` over the fake agent inside the sandbox: the network namespace its own, the
/// recorded Stop turn read through viola's hook and socket across it. Skipped only by its printed
/// probe, where the host cannot make the sandbox.
#[test]
fn rig_rehearsal_sf_contained_reads_its_own_network_namespace() {
    let probe = viola_e2e::rig::sandbox_probe(
        std::env::var_os("PATH").as_deref(),
        std::env::var_os("XDG_RUNTIME_DIR").as_deref(),
    );
    match probe {
        Ok(_) => println!("sandbox-probe: own"),
        Err(reason) => {
            println!("sandbox-probe: unavailable ({reason})");
            return;
        }
    }
    let case = Case::new();
    let viola = viola().display().to_string();
    let child = case.child(true, &["--turn-stop"]);
    let out = run(case.rig(
        "sf",
        &["--viola", viola.as_str(), "--grant", "box", "--contain"],
        &child,
    ));
    let summary = stdout(&out);
    for (key, want) in [
        ("sandbox-probe", "own"),
        ("net-ns", "own"),
        ("box", "up"),
        ("send-1-reply", "ok"),
        ("turn-end", "stop"),
        ("census", "0"),
        ("scratch", "absent"),
    ] {
        assert_eq!(word(&out, key).as_deref(), Some(want), "{key}\n{summary}");
    }
    assert!(case.scratch_empty(), "the scratch root stands");
}

/// `sf --contain` with no `bwrap` on the rig's `PATH`: refused `sandbox`, exit 3, before any
/// ledger line.
#[test]
fn rig_rehearsal_sf_refuses_contain_without_the_sandbox_before_its_ledger_line() {
    let case = Case::new();
    let viola = viola().display().to_string();
    let ledger = case.ledger().display().to_string();
    let empty = case.path("empty-bin");
    fs::create_dir_all(&empty).expect("empty bin");
    let mut cmd = case.rig(
        "sf",
        &[
            "--viola",
            viola.as_str(),
            "--contain",
            "--ledger",
            ledger.as_str(),
            "--cap",
            "1",
        ],
        &case.child(true, &["--turn-stop"]),
    );
    cmd.env("PATH", &empty);
    let out = run(cmd);
    assert_eq!(out.status.code(), Some(3), "{}", stdout(&out));
    assert_eq!(stdout(&out).trim(), "refused: sandbox");
    assert!(!case.ledger().exists(), "no ledger line");
    assert!(case.scratch_empty(), "no scratch made");
}

/// The verify arm over a fake agent told a config file verify never writes: Run F settles on its
/// trust dialog, `trust-record` fails, and the failed run's first screen, written by verify under
/// the rig's hidden option, is copied into the run's kept folder before the scratch is removed.
#[test]
fn rig_rehearsal_v_keeps_a_failed_runs_first_screen_locally() {
    let case = Case::new();
    let child = case.child(
        true,
        &[
            "--trust-config",
            "{config}/elsewhere.json",
            "--turn-stop",
            "--dialogs",
            "--framing",
            "--transcript",
        ],
    );
    let viola = viola().display().to_string();
    let out = run(case.rig("v", &["--viola", viola.as_str()], &child));
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{summary}");
    assert_eq!(word(&out, "verify-exit").as_deref(), Some("1"), "{summary}");
    assert_eq!(word(&out, "trust-record").as_deref(), Some("fail"));
    assert_eq!(word(&out, "failing").as_deref(), Some("trust-record"));
    assert_eq!(word(&out, "kept").as_deref(), Some("f"), "{summary}");
    assert_eq!(word(&out, "record-left").as_deref(), Some("absent"));
    assert_eq!(word(&out, "keys").as_deref(), Some("none"));
    let runs: Vec<PathBuf> = fs::read_dir(case.out())
        .expect("the out dir")
        .map(|e| e.expect("an entry").path())
        .collect();
    assert_eq!(runs.len(), 1, "{runs:?}");
    let firsts: Vec<String> = fs::read_dir(&runs[0])
        .expect("the run's kept folder")
        .map(|e| {
            e.expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|n| n.starts_with("FirstScreen."))
        .collect();
    assert_eq!(firsts, ["FirstScreen.f.json"]);
    let doc: Value = serde_json::from_slice(
        &fs::read(runs[0].join("FirstScreen.f.json")).expect("the kept screen"),
    )
    .expect("json");
    assert_eq!(doc["run"], "f");
    assert_eq!(doc["screen"], "trust");
    assert_torn_down(&out, &case);
}

/// A copy of the committed fixtures under the case's root, with a test-written browser-tools
/// screen beside the fake's default set: synthetic rows, the confirm row the compiled literal.
fn fixtures_with_the_browser_tools_screen(case: &Case) -> PathBuf {
    fn copy(src: &Path, dst: &Path) {
        fs::create_dir_all(dst).expect("a fixtures dir");
        for entry in fs::read_dir(src).expect("fixtures") {
            let entry = entry.expect("an entry");
            let to = dst.join(entry.file_name());
            if entry.file_type().expect("a type").is_dir() {
                copy(&entry.path(), &to);
            } else {
                fs::copy(entry.path(), &to).expect("a fixture copy");
            }
        }
    }
    let root = case.path("fixtures");
    copy(&fixtures(), &root);
    let rows = [
        " Claude in Chrome extension detected",
        "",
        "❯ No, keep browser tools off",
        "  Yes, use my browser",
        "",
        " Enter to confirm · Esc to keep browser tools off",
    ];
    fs::write(
        root.join("2.1.328").join("Screen.browser-tools.json"),
        serde_json::json!({ "rows": rows }).to_string(),
    )
    .expect("the browser-tools screen");
    root
}

/// The fake agent's arguments over `fixtures` in place of the committed root.
fn child_over(case: &Case, fixtures: &Path, extra: &[&str]) -> Vec<String> {
    let committed = self::fixtures().display().to_string();
    case.child(true, extra)
        .into_iter()
        .map(|a| {
            if a == committed {
                fixtures.display().to_string()
            } else {
                a
            }
        })
        .collect()
}

/// `vp` over the fake standing on the browser-tools offer at every trusted start: verify reads it
/// as a modal (`browser-tools-prompt: pass`), the rig types no key and stops with no Ctrl-C, the
/// seed holds the four kept markers and no browser-tools key, and `cache-a` reads `absent` (the
/// fake writes no extension cache).
#[test]
fn rig_rehearsal_vp_reads_the_browser_tools_prompt_and_types_nothing() {
    let case = Case::new();
    let fixtures = fixtures_with_the_browser_tools_screen(&case);
    let child = child_over(
        &case,
        &fixtures,
        &[
            "--trust-config",
            "{config}/.claude.json",
            "--turn-stop",
            "--dialogs",
            "--framing",
            "--transcript",
            "--start-screen",
            "browser-tools",
        ],
    );
    let viola = viola().display().to_string();
    let out = run(case.rig("vp", &["--viola", viola.as_str()], &child));
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{summary}");
    assert_eq!(word(&out, "arm").as_deref(), Some("vp"), "{summary}");
    assert_eq!(word(&out, "verify-exit").as_deref(), Some("1"), "{summary}");
    assert_eq!(
        word(&out, "browser-tools-prompt").as_deref(),
        Some("pass"),
        "{summary}"
    );
    assert_eq!(word(&out, "rows").as_deref(), Some("29"), "{summary}");
    assert_eq!(
        word(&out, "screen-a").as_deref(),
        Some("trust"),
        "{summary}"
    );
    for run in ["b", "f"] {
        assert_eq!(
            word(&out, &format!("screen-{run}")).as_deref(),
            Some("browser-tools"),
            "{summary}"
        );
    }
    assert_eq!(
        word(&out, "seed-markers").as_deref(),
        Some("written"),
        "{summary}"
    );
    assert_eq!(word(&out, "keys").as_deref(), Some("none"), "{summary}");
    let stop = word(&out, "stop").expect("a stop line");
    assert!(!stop.starts_with("ctrl-c"), "{summary}");
    assert_eq!(
        word(&out, "cache-a").as_deref(),
        Some("absent"),
        "{summary}"
    );
    assert_eq!(word(&out, "record-left").as_deref(), Some("absent"));
    assert!(case.keys().is_empty(), "a byte reached the fake: {summary}");
    assert_torn_down(&out, &case);
}

/// `vk`, `vp`'s control, over the plain fake: the seed holds the browser-tools key off, every run
/// after Run A opens on the box, and the stamp reads 24 rows, all counting, the 24th `absent`.
#[test]
fn rig_rehearsal_vk_reads_24_rows_with_the_browser_tools_row_absent() {
    let case = Case::new();
    let child = case.child(
        true,
        &[
            "--trust-config",
            "{config}/.claude.json",
            "--turn-stop",
            "--dialogs",
            "--framing",
            "--transcript",
        ],
    );
    let viola = viola().display().to_string();
    let out = run(case.rig("vk", &["--viola", viola.as_str()], &child));
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{summary}");
    assert_eq!(word(&out, "arm").as_deref(), Some("vk"), "{summary}");
    assert_eq!(word(&out, "verify-exit").as_deref(), Some("0"), "{summary}");
    assert_eq!(word(&out, "rows").as_deref(), Some("29"), "{summary}");
    assert_eq!(
        word(&out, "pass-count").as_deref(),
        Some("29/29"),
        "{summary}"
    );
    assert_eq!(word(&out, "failing").as_deref(), Some("none"), "{summary}");
    assert_eq!(
        word(&out, "browser-tools-prompt").as_deref(),
        Some("absent"),
        "{summary}"
    );
    for run in ["b", "c", "d", "e", "f"] {
        assert_eq!(
            word(&out, &format!("screen-{run}")).as_deref(),
            Some("box"),
            "{summary}"
        );
    }
    assert_eq!(
        word(&out, "seed-markers").as_deref(),
        Some("written"),
        "{summary}"
    );
    assert_eq!(word(&out, "keys").as_deref(), Some("none"), "{summary}");
    let stop = word(&out, "stop").expect("a stop line");
    assert!(!stop.starts_with("ctrl-c"), "{summary}");
    assert_eq!(
        word(&out, "cache-a").as_deref(),
        Some("absent"),
        "{summary}"
    );
    assert_torn_down(&out, &case);
}

/// `TS` over the fake agent: step 1 `viola verify` in the trusted git cwd stamps every relied row
/// `pass`; step 2 `viola run` in a fresh untrusted folder, where the fake is trusted only by a record
/// in the private config, opens at its box because the start wrote that record: the run log reads
/// `written`, the entry's flag `true`, the sentinel's entry its seeded bytes; no key, and the stop the
/// Ctrl-C into the rig's own pty with the box read.
#[test]
fn rig_rehearsal_ts_verifies_then_runs_and_reads_the_written_record() {
    let case = Case::new();
    let child = case.child(
        true,
        &[
            "--trust-config",
            "{config}/.claude.json",
            "--turn-stop",
            "--dialogs",
            "--framing",
            "--transcript",
        ],
    );
    let viola = viola().display().to_string();
    let out = run(case.rig("ts", &["--viola", viola.as_str()], &child));
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{summary}");
    assert_eq!(word(&out, "verify-exit").as_deref(), Some("0"), "{summary}");
    assert_eq!(word(&out, "trust-record").as_deref(), Some("pass"));
    assert_eq!(word(&out, "step1-floor").as_deref(), Some("held"));
    assert_eq!(word(&out, "step1-verified").as_deref(), Some("yes"));
    assert_eq!(word(&out, "step2").as_deref(), Some("started"));
    assert_eq!(
        word(&out, "first-screen").as_deref(),
        Some("box"),
        "{summary}"
    );
    assert_eq!(word(&out, "run-trust").as_deref(), Some("written"));
    assert_eq!(word(&out, "entry-flag").as_deref(), Some("true"));
    assert_eq!(word(&out, "sentinel").as_deref(), Some("equal"));
    assert_eq!(word(&out, "keys").as_deref(), Some("none"));
    assert!(
        word(&out, "stop").is_some_and(|s| s.starts_with("ctrl-c ")),
        "{summary}"
    );
    assert_eq!(word(&out, "child").as_deref(), Some("stopped"));
    assert!(word(&out, "viola-build").is_some_and(|b| b != "unread"));
    assert_eq!(word(&out, "seed-markers").as_deref(), Some("written"));
    assert_torn_down(&out, &case);
}

/// `TC` over the fake agent: a plain child in a fresh untrusted folder reads verify's `trust` word
/// at its first frame, no record is written for it, the sentinel's entry stands as seeded, and the
/// stop types no key.
#[test]
fn rig_rehearsal_tc_reads_the_trust_form_and_kills_with_no_key() {
    let case = Case::new();
    let child = case.child(false, &["--trust-config", "{config}/.claude.json"]);
    let out = run(case.rig("tc", &[], &child));
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{summary}");
    assert_eq!(
        word(&out, "first-screen").as_deref(),
        Some("trust"),
        "{summary}"
    );
    assert_eq!(word(&out, "entry-flag").as_deref(), Some("absent"));
    assert_eq!(word(&out, "sentinel").as_deref(), Some("equal"));
    assert_eq!(word(&out, "seed-markers").as_deref(), Some("written"));
    assert_eq!(word(&out, "keys").as_deref(), Some("none"));
    assert_eq!(word(&out, "stop").as_deref(), Some("killed-no-key"));
    assert!(case.keys().is_empty(), "no key: {:?}", case.keys());
    assert_torn_down(&out, &case);
}

/// The recording arm over the fake agent: a clean verify, and its record kept whole under the
/// case's `--out` beside the frames, the first screens left out, before the scratch is removed.
#[test]
fn rig_rehearsal_vr_keeps_the_clean_record_beside_its_frames() {
    let case = Case::new();
    let child = case.child(
        true,
        &[
            "--trust-config",
            "{config}/.claude.json",
            "--turn-stop",
            "--dialogs",
            "--framing",
            "--transcript",
        ],
    );
    let viola = viola().display().to_string();
    let out = run(case.rig("vr", &["--viola", viola.as_str()], &child));
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{summary}");
    assert_eq!(word(&out, "verify-exit").as_deref(), Some("0"), "{summary}");
    assert_eq!(word(&out, "failing").as_deref(), Some("none"), "{summary}");
    let count: usize = word(&out, "record")
        .and_then(|w| w.parse().ok())
        .unwrap_or_else(|| panic!("record: a count {summary}"));
    assert!(count > 0, "{summary}");
    let kept = case.out().join("rehearse-VR").join("record");
    let versions: Vec<PathBuf> = fs::read_dir(&kept)
        .expect("the kept record")
        .map(|e| e.expect("entry").path())
        .collect();
    assert_eq!(versions.len(), 1, "one version dir: {versions:?}");
    let names: Vec<String> = fs::read_dir(&versions[0])
        .expect("the version dir")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names.len(), count, "{names:?}");
    assert!(
        !names.iter().any(|n| n.starts_with("FirstScreen.")),
        "{names:?}"
    );
    assert_eq!(word(&out, "kept").as_deref(), Some("none"), "{summary}");
    assert_eq!(word(&out, "keys").as_deref(), Some("none"));
    assert_eq!(word(&out, "record-left").as_deref(), Some("absent"));
    assert_torn_down(&out, &case);
}

/// A scratch base holding a component named `home` is refused before the ledger line, uncounted.
#[test]
fn rig_rehearsal_vr_refuses_a_scratch_base_with_a_home_component() {
    let case = Case::new();
    let base = case.path("home").join("base");
    let viola = viola().display().to_string();
    let ledger = case.ledger().display().to_string();
    let cmd = case.rig(
        "vr",
        &["--viola", viola.as_str(), "--ledger", ledger.as_str()],
        &case.child(true, &[]),
    );
    let out = run(with_option(
        &cmd,
        "--scratch-base",
        &base.display().to_string(),
    ));
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(3), "{summary}");
    assert_eq!(
        word(&out, "refused").as_deref(),
        Some("record-home"),
        "{summary}"
    );
    let ledger = fs::read_to_string(case.ledger()).unwrap_or_default();
    assert!(!ledger.contains("\"start\""), "no start line: {ledger}");
    assert!(!base.exists(), "no scratch made");
    assert!(!case.receipt().exists(), "no child");
}

/// The MCP re-record arm over the fake agent, which starts no MCP server: its config written, the
/// one print-mode child run and torn down, no capture and so no fixture.
#[test]
fn rig_rehearsal_mt_writes_its_mcp_config_and_tears_down() {
    let case = Case::new();
    let viola = viola().display().to_string();
    let tap = env!("CARGO_BIN_EXE_viola-mcp-tap");
    let out = run(case.rig(
        "mt",
        &["--viola", viola.as_str(), "--tap", tap],
        &case.child(false, &[]),
    ));
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{summary}");
    assert_eq!(word(&out, "keys").as_deref(), Some("none"));
    assert_eq!(
        word(&out, "mcp-child").as_deref(),
        Some("exit 0"),
        "{summary}"
    );
    assert_eq!(
        word(&out, "capture-lines").as_deref(),
        Some("0"),
        "{summary}"
    );
    assert_eq!(
        word(&out, "tap-fixture").as_deref(),
        Some("none"),
        "{summary}"
    );
    assert!(!case.out().join("rehearse-MT").exists(), "no record kept");
    assert_torn_down(&out, &case);
}

/// `mb` over the fake agent as both halves: `viola run` wraps it and its first `session-start`
/// stands, then the print-mode half starts no MCP server, so no call is read.
#[test]
fn rig_rehearsal_mb_starts_the_wrapped_fake_and_tears_down() {
    let case = Case::new();
    let viola = viola().display().to_string();
    let out = run(case.rig("mb", &["--viola", viola.as_str()], &case.child(false, &[])));
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{summary}");
    for (key, want) in [
        ("arm", "mb"),
        ("keys", "none"),
        ("wrapped", "ready"),
        ("mcp-timeout", "none"),
        ("client", "exit 0"),
        ("call-error", "unread"),
        ("timed-out", "unread"),
        ("elapsed-band", "unread"),
        ("cut-word", "none"),
    ] {
        assert_eq!(word(&out, key).as_deref(), Some(want), "{key}: {summary}");
    }
    assert_eq!(word(&out, "outlived"), None, "{summary}");
    assert!(word(&out, "viola-build").is_some(), "{summary}");
    assert_torn_down(&out, &case);
}

/// `mc`: the cut call's rehearsal label writes the private config's `timeout`.
#[test]
fn rig_rehearsal_mb_cut_label_takes_the_server_timeout() {
    let case = Case::new();
    let viola = viola().display().to_string();
    let fake = fake().display().to_string();
    let out = run(case.rig(
        "mc",
        &["--viola", viola.as_str(), "--fake", fake.as_str()],
        &case.child(false, &[]),
    ));
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{summary}");
    assert_eq!(word(&out, "label").as_deref(), Some("rehearse-MC"));
    assert_eq!(word(&out, "arm").as_deref(), Some("mb"));
    assert_eq!(word(&out, "mcp-timeout").as_deref(), Some("5000"));
    assert_eq!(word(&out, "client").as_deref(), Some("exit 0"));
    assert_eq!(word(&out, "outlived").as_deref(), Some("unread"));
    assert_torn_down(&out, &case);
}

/// A live `MB` start with no fake agent given is refused before its ledger line.
#[test]
fn rig_rehearsal_mb_live_without_a_fake_refuses_before_its_ledger_line() {
    let case = Case::new();
    let mut cmd = Command::new(RIG);
    cmd.args(["live", "MB", "--cli", "0.0.0", "--cap", "1", "--spare", "1"])
        .arg("--ledger")
        .arg(case.ledger())
        .arg("--credentials")
        .arg(case.credentials())
        .arg("--user-config")
        .arg(case.user_config())
        .arg("--scratch-base")
        .arg(case.scratch())
        .arg("--out")
        .arg(case.out())
        .env_remove("CI")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let out = run(cmd);
    assert_eq!(out.status.code(), Some(3), "{}", stdout(&out));
    assert_eq!(word(&out, "refused").as_deref(), Some("fake"));
    assert!(!case.ledger().exists(), "no ledger line");
    assert!(case.scratch_empty(), "no scratch root");
}

#[test]
fn rig_live_arm_refuses_under_ci() {
    let case = Case::new();
    let live = |label: &str, spare: &str, ci: bool| {
        let mut cmd = Command::new(RIG);
        cmd.args([
            "live",
            label,
            "--cli",
            "0.0.0",
            "--cap",
            "2",
            "--spare",
            spare,
            "--grant",
            "trust,box",
        ])
        .arg("--ledger")
        .arg(case.ledger())
        .arg("--credentials")
        .arg(case.credentials())
        .arg("--user-config")
        .arg(case.user_config())
        .arg("--scratch-base")
        .arg(case.scratch())
        .arg("--out")
        .arg(case.out())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
        if ci {
            cmd.env("CI", "true");
        } else {
            cmd.env_remove("CI");
        }
        run(cmd)
    };
    let out = live("R1", "1", true);
    assert_eq!(out.status.code(), Some(3), "{}", stdout(&out));
    assert_eq!(word(&out, "refused").as_deref(), Some("ci"));
    assert!(!case.ledger().exists(), "no ledger line");
    assert!(case.scratch_empty(), "no scratch root");

    fs::write(
        case.ledger(),
        "{\"v\":1,\"kind\":\"start\",\"label\":\"R1\",\"ts\":\"2026-11-17T00:00:00Z\"}\n",
    )
    .expect("ledger");
    let spent = live("R1", "1", false);
    assert_eq!(spent.status.code(), Some(3), "{}", stdout(&spent));
    assert_eq!(word(&spent, "refused").as_deref(), Some("spent"));

    fs::write(
        case.ledger(),
        "{\"v\":1,\"kind\":\"start\",\"label\":\"R1\",\"ts\":\"2026-11-17T00:00:00Z\"}\n\
         {\"v\":1,\"kind\":\"start\",\"label\":\"R2\",\"ts\":\"2026-11-17T00:00:01Z\"}\n",
    )
    .expect("ledger");
    let ledgered = fs::read(case.ledger()).expect("ledger");
    let capped = live("R1-2", "0", false);
    assert_eq!(capped.status.code(), Some(3), "{}", stdout(&capped));
    assert_eq!(word(&capped, "refused").as_deref(), Some("cap"));
    assert_eq!(
        fs::read(case.ledger()).expect("ledger"),
        ledgered,
        "uncounted"
    );
    assert!(case.scratch_empty(), "no scratch root");
    assert!(!case.receipt().exists(), "no child");
}

/// A private copy of the fake agent as `claude` with `fake-args` beside it: the start's own verify
/// passes its child no argument, so its stamping flags come from there. Runs B to E are trusted
/// by the case's scratch base, Run A's temp folder outside it is not, and Run F reads its trust
/// record through `<case>/cfg`, a link the case points at the start's private config once the rig
/// has made it. `transcript` false leaves the echo row to fail.
fn av_program(case: &Case, transcript: bool) -> PathBuf {
    let dir = case.path("av-bin");
    fs::create_dir(&dir).expect("the bin dir");
    let claude = dir.join("claude");
    fs::copy(fake(), &claude).expect("the fake copy");
    let mut args = vec![
        "--screens".to_owned(),
        "--fixtures".to_owned(),
        fixtures().display().to_string(),
        "--trusted-root".to_owned(),
        case.scratch().display().to_string(),
        "--trust-config".to_owned(),
        case.path("cfg").join(".claude.json").display().to_string(),
        "--turn-stop".to_owned(),
        "--dialogs".to_owned(),
        "--framing".to_owned(),
    ];
    if transcript {
        args.push("--transcript".to_owned());
    }
    fs::write(dir.join("fake-args"), args.join("\n") + "\n").expect("the fake args");
    claude
}

/// `av` over `program`: the case links `<case>/cfg` to the start's private config as soon as the
/// rig has made it, before the start's verify reaches Run F, then waits the rig out.
fn av_rehearsal(case: &Case, program: &Path) -> Output {
    let viola = viola().display().to_string();
    let cmd = case.rig("av", &["--viola", viola.as_str()], &case.child(true, &[]));
    let mut cmd = with_option(&cmd, "--program", &program.display().to_string());
    let mut rig = cmd.spawn().expect("spawn the rig");
    let until = Instant::now() + WITHIN;
    let config = loop {
        let made = fs::read_dir(case.scratch())
            .ok()
            .and_then(|mut d| d.next())
            .and_then(Result::ok)
            .map(|run| run.path().join("config"))
            .filter(|c| c.is_dir());
        if let Some(config) = made {
            break config;
        }
        if Instant::now() >= until || rig.try_wait().expect("try_wait").is_some() {
            let _ = rig.kill();
            let _ = rig.wait();
            panic!("the rig made no scratch config within {WITHIN:?}");
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    std::os::unix::fs::symlink(&config, case.path("cfg")).expect("the config link");
    finished(rig)
}

/// `av` over a stamping fake: the start's own verify runs once, stamps every relied row, and the
/// snapshot's verdict matches the entry; no key, the stop TERM, the teardown whole.
#[test]
fn verify_window_rig_rehearsal_av_verifies_once_and_reads_the_stamp() {
    let case = Case::new();
    let program = av_program(&case, true);
    let out = av_rehearsal(&case, &program);
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{summary}");
    for (key, value) in [
        ("av-key", "on"),
        ("auto-verify-pairs", "1"),
        ("stamp-ids", "all"),
        ("stamp-verdict", "verified"),
        ("failing", "none"),
        ("verdict-match", "yes"),
        ("snapshot", "read"),
        ("keys", "none"),
        ("stop", "term"),
        ("child", "stopped"),
        ("record-left", "absent"),
    ] {
        assert_eq!(word(&out, key).as_deref(), Some(value), "{key}: {summary}");
    }
    assert!(word(&out, "viola-build").is_some_and(|b| b != "unread"));
    assert_torn_down(&out, &case);
}

/// `av` over a fake whose verify goes red: the reading reads `unverified` and the atoms still
/// read whole, the snapshot's verdict matching the red entry; the rig exits 0 on both readings.
#[test]
fn verify_window_rig_rehearsal_av_reads_a_red_stamp_as_a_matching_unverified_reading() {
    let case = Case::new();
    let program = av_program(&case, false);
    let out = av_rehearsal(&case, &program);
    let summary = stdout(&out);
    assert_eq!(out.status.code(), Some(0), "{summary}");
    for (key, value) in [
        ("auto-verify-pairs", "1"),
        ("stamp-ids", "all"),
        ("stamp-verdict", "unverified"),
        ("verdict-match", "yes"),
        ("snapshot", "read"),
        ("keys", "none"),
    ] {
        assert_eq!(word(&out, key).as_deref(), Some(value), "{key}: {summary}");
    }
    assert!(
        word(&out, "failing").is_some_and(|f| f.split(',').any(|id| id == "local-command-echo")),
        "{summary}"
    );
    assert_torn_down(&out, &case);
}
