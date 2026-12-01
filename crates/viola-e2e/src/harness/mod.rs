pub mod boot;
pub mod cleanup;
pub mod gate;
pub mod logs;
pub mod pre_push;
pub mod run;
pub mod schema_check;
pub mod secret_scan;
pub mod session;
pub mod status;
pub mod supervise;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sysinfo::{Pid, ProcessStatus, ProcessesToUpdate, System};

/// The bounded file-state / pid probe interval (test-plan §3 readiness signal).
pub const POLL: Duration = Duration::from_millis(100);

#[derive(Debug, thiserror::Error)]
pub enum HarnessError {
    #[error("harness file i/o failed")]
    Io(#[from] io::Error),
    #[error("harness record is malformed")]
    Json(#[from] serde_json::Error),
}

/// One command's result: the single JSON document it prints and its exit code (0 · 1 · 2).
#[derive(Debug)]
pub struct Outcome {
    pub doc: Value,
    pub code: u8,
}

impl Outcome {
    pub fn new(doc: Value, ok: bool) -> Self {
        Self {
            doc,
            code: if ok { 0 } else { 1 },
        }
    }

    pub fn usage(cmd: Option<&str>, detail: &str) -> Self {
        Self {
            doc: json!({"v": 1, "cmd": cmd, "ok": false, "reason": "usage", "detail": detail}),
            code: 2,
        }
    }
}

/// The repository the harness was built from; every harness path hangs off it.
#[derive(Debug, Clone)]
pub struct Workspace {
    pub root: PathBuf,
}

impl Workspace {
    pub fn from_build() -> Self {
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = manifest
            .parent()
            .and_then(Path::parent)
            .unwrap_or(manifest)
            .to_path_buf();
        Self { root }
    }

    pub fn agent_run(&self) -> PathBuf {
        self.root.join("target").join("agent-run")
    }

    pub fn session_dir(&self, session: &str) -> PathBuf {
        self.agent_run().join(session)
    }

    pub fn artifacts(&self) -> PathBuf {
        self.agent_run().join("artifacts")
    }

    pub fn e2e_home(&self) -> PathBuf {
        self.root.join("target").join("e2e-home")
    }

    /// Prepares `e2e_home` before a home is created under it. A plain base is created as a
    /// directory. On Unix a base that is a link is a host's own backing (test-plan §5 Setup /
    /// teardown lifecycle): its target must be absolute, is made again with mode 0700 when it is
    /// gone (a reboot clears a tmpfs one), and is refused unless it is a real directory with no
    /// group or other bit. Nothing is removed and no `home` is created.
    pub fn ensure_e2e_home(&self) -> io::Result<()> {
        self.ensure_e2e_home_with(free_bytes)
    }

    /// `ensure_e2e_home` with the linked backing's free bytes read by `free`.
    fn ensure_e2e_home_with(&self, free: impl Fn(&Path) -> io::Result<u64>) -> io::Result<()> {
        let base = self.e2e_home();
        #[cfg(unix)]
        {
            use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};
            if fs::symlink_metadata(&base).is_ok_and(|m| m.file_type().is_symlink()) {
                let refused =
                    |check: &'static str| io::Error::new(io::ErrorKind::InvalidInput, check);
                let target = fs::read_link(&base)?;
                if !target.is_absolute() {
                    return Err(refused("e2e-home backing: the link's target is relative"));
                }
                // A target that is there answers already-exists and stays as it is: the read
                // below is the verdict either way.
                let _ = fs::DirBuilder::new().mode(0o700).create(&target);
                let meta = fs::symlink_metadata(&target)?;
                if !meta.is_dir() {
                    return Err(refused(
                        "e2e-home backing: the link's target is not a real directory",
                    ));
                }
                if meta.permissions().mode() & 0o077 != 0 {
                    return Err(refused(
                        "e2e-home backing: the link's target is not owner-only",
                    ));
                }
                if let Some(low) = headroom_refusal(free(&target)?, HEADROOM_FLOOR_MIB) {
                    return Err(io::Error::new(io::ErrorKind::InvalidInput, low));
                }
                return Ok(());
            }
        }
        fs::create_dir_all(base)
    }

    /// The harness builds and tests in its own target dir, apart from the `target/debug` that
    /// `viola-harness` itself runs from.
    pub fn cargo_target(&self) -> PathBuf {
        self.root.join("target").join("harness")
    }

    /// Where `boot` step 1 puts the binaries a CLI-driven session runs.
    pub fn harness_bins(&self) -> PathBuf {
        self.cargo_target().join("debug")
    }
}

/// The least a linked backing must have free when a home is made under it. The dev host's tmpfs
/// struck EDQUOT on its per-user quota at about 8 GiB free by `df` (24 G used of 32 G, a run's
/// homes in place), and the quota itself is unreadable from the session's shell, so the
/// filesystem's free bytes stand in for it: a home is refused below 9 GiB, one GiB (about ten
/// pinned 101 163 992 B debug `viola` copies) above that reading. Equal to the root keeper's.
pub const HEADROOM_FLOOR_MIB: u64 = 9 * 1024;

/// Why a backing with `free` bytes is refused under a floor of `floor_mib` MiB, or `None`.
pub fn headroom_refusal(free: u64, floor_mib: u64) -> Option<String> {
    let free_mib = free / (1024 * 1024);
    (free_mib < floor_mib)
        .then(|| format!("e2e-home backing: {free_mib} MiB free, below the {floor_mib} MiB floor"))
}

/// The bytes an unprivileged writer may still take on the filesystem under `path`. The conversions
/// are identities where `fsblkcnt_t` is 64 bits.
#[cfg(unix)]
#[allow(clippy::useless_conversion)]
fn free_bytes(path: &Path) -> io::Result<u64> {
    use std::os::unix::ffi::OsStrExt as _;
    let path = std::ffi::CString::new(path.as_os_str().as_bytes())
        .map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?;
    // SAFETY: statvfs fills a struct owned here from a NUL-terminated path that outlives the call.
    let stat = unsafe {
        let mut stat: libc::statvfs = std::mem::zeroed();
        if libc::statvfs(path.as_ptr(), &mut stat) != 0 {
            return Err(io::Error::last_os_error());
        }
        stat
    };
    Ok(writable_bytes(
        u64::from(stat.f_bavail),
        u64::from(stat.f_frsize),
    ))
}

/// The bytes `bavail` free blocks of `frsize` bytes each hold.
fn writable_bytes(bavail: u64, frsize: u64) -> u64 {
    bavail * frsize
}

/// A session id becomes a directory name, so it is held to a path-safe charset.
pub fn valid_session_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && !id.starts_with('.')
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

pub fn exe(dir: &Path, name: &str) -> PathBuf {
    dir.join(name)
}

/// The directory holding the workspace binaries, found from a harness or test executable: a test
/// binary lives one level down, in `deps/` (test-plan §3 `run` step 2).
pub fn bin_dir_from_exe(exe: &Path) -> PathBuf {
    let parent = exe.parent().unwrap_or(exe);
    match parent.file_name() {
        Some(name) if name == "deps" => parent.parent().unwrap_or(parent).to_path_buf(),
        _ => parent.to_path_buf(),
    }
}

pub fn expired(deadline: Instant) -> bool {
    Instant::now().checked_duration_since(deadline).is_some()
}

pub fn write_json(path: &Path, value: &impl Serialize) -> Result<(), HarnessError> {
    let mut text = serde_json::to_string_pretty(value)?;
    text.push('\n');
    fs::write(path, text)?;
    Ok(())
}

pub fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, HarnessError> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

/// A process named by pid AND start time, so a reused pid is never mistaken for it (test-plan §3 PID file).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcessId {
    pub pid: u32,
    pub started_at: u64,
}

impl ProcessId {
    /// Identifies a running process now; `None` when it is gone or a zombie.
    pub fn of(pid: u32) -> Option<Self> {
        let mut sys = System::new();
        let key = Pid::from_u32(pid);
        sys.refresh_processes(ProcessesToUpdate::Some(&[key]), true);
        sys.process(key)
            .filter(|p| p.status() != ProcessStatus::Zombie)
            .map(|p| Self {
                pid,
                started_at: p.start_time(),
            })
    }

    pub fn alive(&self) -> bool {
        Self::of(self.pid) == Some(*self)
    }

    /// Kills the process only if it is still this same, live process: an exited-but-unreaped
    /// Unix child (a zombie) is already gone and is never reported as killed.
    pub fn kill(&self) -> bool {
        let mut sys = System::new();
        let key = Pid::from_u32(self.pid);
        sys.refresh_processes(ProcessesToUpdate::Some(&[key]), true);
        sys.process(key)
            .filter(|p| p.status() != ProcessStatus::Zombie && p.start_time() == self.started_at)
            .is_some_and(|p| p.kill())
    }

    /// Polls until the process is gone or the deadline passes; true when gone.
    pub fn wait_gone(&self, deadline: Instant) -> bool {
        loop {
            if !self.alive() {
                return true;
            }
            if expired(deadline) {
                return false;
            }
            std::thread::sleep(POLL);
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InstanceRecord {
    pub name: String,
    pub wrapper_pid: u32,
    pub started_at: u64,
    pub child_pid: u32,
    pub child_started_at: u64,
    pub fake_args: Vec<String>,
}

impl InstanceRecord {
    pub fn wrapper(&self) -> ProcessId {
        ProcessId {
            pid: self.wrapper_pid,
            started_at: self.started_at,
        }
    }

    pub fn child(&self) -> ProcessId {
        ProcessId {
            pid: self.child_pid,
            started_at: self.child_started_at,
        }
    }
}

/// `target/agent-run/<session>/session.json`, written by `boot` once readiness passes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SessionRecord {
    pub v: u32,
    pub session: String,
    pub home: PathBuf,
    pub instances: Vec<InstanceRecord>,
    pub supervisor_pid: u32,
    pub supervisor_started_at: u64,
    #[serde(default)]
    pub agents_mode: boot::AgentsMode,
    #[serde(default = "boot::agent_word::claude", with = "boot::agent_word")]
    pub agent: viola_agent::AgentKind,
}

impl SessionRecord {
    pub fn supervisor(&self) -> ProcessId {
        ProcessId {
            pid: self.supervisor_pid,
            started_at: self.supervisor_started_at,
        }
    }
}

pub fn session_record_path(ws: &Workspace, session: &str) -> PathBuf {
    ws.session_dir(session).join("session.json")
}

/// The session record, or the one usage answer every reader gives for an unknown session.
pub fn load_session(ws: &Workspace, cmd: &str, session: &str) -> Result<SessionRecord, Outcome> {
    if !valid_session_id(session) {
        return Err(Outcome::usage(Some(cmd), "invalid-session-id"));
    }
    read_json(&session_record_path(ws, session)).map_err(|_| Outcome {
        doc: json!({"v": 1, "cmd": cmd, "ok": false, "reason": "unknown-session"}),
        code: 2,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_session_id_accepts_test_style_ids() {
        assert!(valid_session_id("default"));
        assert!(valid_session_id("path2_send-p2-1234"));
        assert!(valid_session_id("a.b"));
        assert!(valid_session_id(&"a".repeat(128)));
    }

    #[test]
    fn valid_session_id_rejects_path_escapes() {
        for bad in ["", ".", "..", ".hidden", "a/b", "a\\b", "a b", "é"] {
            assert!(!valid_session_id(bad), "{bad:?}");
        }
        assert!(!valid_session_id(&"a".repeat(129)));
    }

    #[test]
    fn bin_dir_from_test_exe_skips_deps() {
        let base = std::env::temp_dir().join("target").join("debug");
        assert_eq!(bin_dir_from_exe(&base.join("deps").join("t-123")), base);
        assert_eq!(bin_dir_from_exe(&base.join("viola-harness")), base);
    }

    #[test]
    fn exe_is_the_plain_name_in_the_dir() {
        let dir = Path::new("bin");
        assert_eq!(exe(dir, "viola"), dir.join("viola"));
    }

    #[test]
    fn expired_tracks_the_deadline() {
        assert!(expired(Instant::now()));
        assert!(!expired(Instant::now() + Duration::from_secs(60)));
    }

    #[test]
    fn workspace_root_holds_the_root_manifest() {
        let ws = Workspace::from_build();
        assert!(ws.root.join("Cargo.toml").is_file());
        assert!(ws.root.join("crates").join("viola-e2e").is_dir());
        assert_eq!(ws.session_dir("s"), ws.root.join("target/agent-run/s"));
        assert_eq!(ws.artifacts(), ws.root.join("target/agent-run/artifacts"));
        assert_eq!(ws.e2e_home(), ws.root.join("target/e2e-home"));
        assert_eq!(ws.harness_bins(), ws.root.join("target/harness/debug"));
    }

    /// A linked backing's free bytes below the floor refuse a home with both counts in MiB and no
    /// path; at or above it nothing is refused.
    #[test]
    fn e2e_home_headroom_refuses_below_the_floor_and_passes_at_or_above_it() {
        const MIB: u64 = 1024 * 1024;
        let cases: [(&str, u64, u64, Option<&str>); 6] = [
            (
                "one byte short",
                9216 * MIB - 1,
                9216,
                Some("e2e-home backing: 9215 MiB free, below the 9216 MiB floor"),
            ),
            (
                "empty",
                0,
                9216,
                Some("e2e-home backing: 0 MiB free, below the 9216 MiB floor"),
            ),
            (
                "a small floor",
                3 * MIB + 7,
                4,
                Some("e2e-home backing: 3 MiB free, below the 4 MiB floor"),
            ),
            ("at the floor", 9216 * MIB, 9216, None),
            ("a fresh reading", 14_593_085_440, 9216, None),
            ("the most", u64::MAX, 9216, None),
        ];
        for (label, free, floor, refused) in cases {
            assert_eq!(headroom_refusal(free, floor).as_deref(), refused, "{label}");
        }
        assert_eq!(HEADROOM_FLOOR_MIB, 9216);
    }

    /// The free bytes are the free blocks times the block size, read on literal figures.
    #[test]
    fn e2e_home_writable_bytes_are_blocks_times_their_size() {
        let cases: [(&str, u64, u64, u64); 4] = [
            ("one block", 1, 4096, 4096),
            ("three blocks", 3, 4096, 12_288),
            ("no block free", 0, 4096, 0),
            ("a tmpfs reading", 3_562_765, 4096, 14_593_085_440),
        ];
        for (label, bavail, frsize, bytes) in cases {
            assert_eq!(writable_bytes(bavail, frsize), bytes, "{label}");
        }
    }

    /// The keeper's reader takes a real filesystem's free bytes and returns a missing path's error.
    #[cfg(unix)]
    #[test]
    fn e2e_home_headroom_reads_a_real_filesystem() {
        let tmp = tempfile::tempdir().expect("tempdir");
        assert!(free_bytes(tmp.path()).expect("statvfs") > 0);
        assert_eq!(
            free_bytes(&tmp.path().join("missing"))
                .expect_err("no such path")
                .kind(),
            io::ErrorKind::NotFound
        );
    }

    #[test]
    fn e2e_home_backing_plain_base_is_created_and_kept() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let ws = Workspace {
            root: tmp.path().to_path_buf(),
        };
        ws.ensure_e2e_home().expect("created");
        assert!(ws.e2e_home().is_dir());
        fs::write(ws.e2e_home().join("kept"), "x").expect("entry");
        ws.ensure_e2e_home().expect("kept");
        assert_eq!(
            fs::read(ws.e2e_home().join("kept")).expect("entry kept"),
            b"x"
        );
    }

    /// A workspace under a temp dir whose `target/` exists and whose `e2e-home` is a link to
    /// `target`, taken relative to the temp dir when it is relative.
    #[cfg(unix)]
    fn linked(target: &str) -> (tempfile::TempDir, Workspace, PathBuf) {
        let tmp = tempfile::tempdir().expect("tempdir");
        let ws = Workspace {
            root: tmp.path().to_path_buf(),
        };
        fs::create_dir(tmp.path().join("target")).expect("target dir");
        let target = tmp.path().join(target);
        std::os::unix::fs::symlink(&target, ws.e2e_home()).expect("link");
        (tmp, ws, target)
    }

    /// A directory with exactly `mode`, whatever the umask.
    #[cfg(unix)]
    fn dir_with_mode(path: &Path, mode: u32) {
        use std::os::unix::fs::PermissionsExt as _;
        fs::create_dir(path).expect("dir");
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("mode");
    }

    #[cfg(unix)]
    fn mode_of(path: &Path) -> u32 {
        use std::os::unix::fs::PermissionsExt as _;
        fs::symlink_metadata(path)
            .expect("metadata")
            .permissions()
            .mode()
            & 0o7777
    }

    #[cfg(unix)]
    fn refusal(ws: &Workspace) -> String {
        ws.ensure_e2e_home().expect_err("refused").to_string()
    }

    /// A free-bytes reader that reads `mib` MiB whatever the path, so the host's disk decides
    /// nothing.
    #[cfg(unix)]
    fn reads_free(mib: u64) -> impl Fn(&Path) -> io::Result<u64> {
        move |_| Ok(mib * 1024 * 1024)
    }

    /// A reboot clears a tmpfs backing: the next start makes the link's target again, owner-only.
    #[cfg(unix)]
    #[test]
    fn e2e_home_backing_gone_target_is_made_again_owner_only() {
        let (_tmp, ws, target) = linked("backing");
        ws.ensure_e2e_home_with(reads_free(HEADROOM_FLOOR_MIB))
            .expect("made again");
        assert!(
            fs::symlink_metadata(&target)
                .expect("the target is back")
                .is_dir()
        );
        assert_eq!(mode_of(&target), 0o700);
        assert!(
            fs::symlink_metadata(ws.e2e_home())
                .expect("the base")
                .file_type()
                .is_symlink(),
            "the link was replaced"
        );
    }

    #[cfg(unix)]
    #[test]
    fn e2e_home_backing_owner_only_target_is_kept_untouched() {
        let (_tmp, ws, target) = linked("backing");
        dir_with_mode(&target, 0o700);
        fs::write(target.join("kept"), "x").expect("entry");
        ws.ensure_e2e_home_with(reads_free(HEADROOM_FLOOR_MIB))
            .expect("kept");
        assert_eq!(fs::read(target.join("kept")).expect("entry kept"), b"x");
        assert_eq!(mode_of(&target), 0o700);
    }

    #[cfg(unix)]
    #[test]
    fn e2e_home_backing_below_the_floor_is_refused_and_left_as_found() {
        let (_tmp, ws, target) = linked("backing");
        dir_with_mode(&target, 0o700);
        fs::write(target.join("kept"), "x").expect("entry");
        let refused = ws
            .ensure_e2e_home_with(reads_free(HEADROOM_FLOOR_MIB - 1))
            .expect_err("below the floor");
        assert_eq!(refused.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(
            refused.to_string(),
            "e2e-home backing: 9215 MiB free, below the 9216 MiB floor"
        );
        assert_eq!(fs::read(target.join("kept")).expect("entry kept"), b"x");
        assert_eq!(mode_of(&target), 0o700);
    }

    #[cfg(unix)]
    #[test]
    fn e2e_home_backing_group_or_other_bit_is_refused() {
        for mode in [0o750, 0o705] {
            let (_tmp, ws, target) = linked("backing");
            dir_with_mode(&target, mode);
            assert_eq!(
                refusal(&ws),
                "e2e-home backing: the link's target is not owner-only",
                "{mode:o}"
            );
            assert_eq!(mode_of(&target), mode, "the refused target was changed");
        }
    }

    #[cfg(unix)]
    #[test]
    fn e2e_home_backing_target_that_is_a_link_is_refused() {
        let (tmp, ws, middle) = linked("middle");
        let real = tmp.path().join("real");
        dir_with_mode(&real, 0o700);
        std::os::unix::fs::symlink(&real, &middle).expect("middle link");
        assert_eq!(
            refusal(&ws),
            "e2e-home backing: the link's target is not a real directory"
        );
    }

    /// The relative target resolves to an owner-only directory, so only its being relative
    /// refuses it.
    #[cfg(unix)]
    #[test]
    fn e2e_home_backing_relative_target_is_refused() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let ws = Workspace {
            root: tmp.path().to_path_buf(),
        };
        dir_with_mode(&tmp.path().join("target"), 0o700);
        dir_with_mode(&tmp.path().join("target").join("backing"), 0o700);
        std::os::unix::fs::symlink("backing", ws.e2e_home()).expect("link");
        assert_eq!(
            refusal(&ws),
            "e2e-home backing: the link's target is relative"
        );
    }

    #[test]
    fn process_id_sees_itself_alive_and_a_wrong_start_time_dead() {
        let me = ProcessId::of(std::process::id()).expect("this process");
        assert!(me.alive());
        let other = ProcessId {
            pid: me.pid,
            started_at: me.started_at + 1,
        };
        assert!(!other.alive());
        assert!(!other.kill());
        assert!(other.wait_gone(Instant::now()));
    }

    #[test]
    fn process_id_kill_stops_a_child_and_wait_gone_sees_it() {
        let mut child = std::process::Command::new(exe(
            &bin_dir_from_exe(&std::env::current_exe().expect("exe")),
            "viola-fake-agent",
        ))
        .stdin(std::process::Stdio::piped())
        .spawn()
        .expect("fake agent built with the workspace");
        let id = ProcessId::of(child.id()).expect("running");
        assert!(!id.wait_gone(Instant::now() + Duration::from_millis(300)));
        assert!(id.kill());
        let _ = child.wait();
        assert!(id.wait_gone(Instant::now() + Duration::from_secs(10)));
    }

    #[test]
    fn load_session_unknown_is_exit_2() {
        let ws = Workspace::from_build();
        let out = load_session(&ws, "status", "no-such-session-x9").expect_err("unknown");
        assert_eq!(out.code, 2);
        assert_eq!(out.doc["reason"], "unknown-session");
        let bad = load_session(&ws, "status", "../x").expect_err("invalid");
        assert_eq!(bad.code, 2);
        assert_eq!(bad.doc["reason"], "usage");
    }

    #[test]
    fn json_round_trips_through_files() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = tmp.path().join("r.json");
        let rec = ProcessId {
            pid: 7,
            started_at: 9,
        };
        write_json(&path, &rec).expect("write");
        let back: ProcessId = read_json(&path).expect("read");
        assert_eq!(back, rec);
        assert!(read_json::<ProcessId>(&tmp.path().join("missing.json")).is_err());
    }

    #[test]
    fn outcome_codes_follow_ok() {
        assert_eq!(Outcome::new(json!({}), true).code, 0);
        assert_eq!(Outcome::new(json!({}), false).code, 1);
        let usage = Outcome::usage(Some("run"), "x");
        assert_eq!(usage.code, 2);
        assert_eq!(usage.doc["cmd"], "run");
    }
}
