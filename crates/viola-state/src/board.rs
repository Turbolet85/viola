//! The board's read model (architecture §Standard Contracts, GUI list envelope): the home's
//! `instances/` read by the calling process itself, no wrapper contacted. The scan checks every
//! path before anything under the home is opened; the read then takes each instance's snapshot (or
//! its log replay), its liveness and the log's skip counts. No file on disk says whether a session
//! is idle or busy: every row reads `status` `unknown` until [`join`] takes the CLI's own list of
//! live sessions, which also adds the sessions viola does not wrap as read-only rows.

use std::io;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::Value;
use viola_core::obs::ObsEvent;
use viola_core::{EventKind, ORIGIN_WORDS, ViolaName, is_code_word, is_model_word, obs_event};

use crate::StateError;
use crate::events::{EVENTS, Skipped, read_from};
use crate::heartbeat::beat_age;
use crate::liveness::{Liveness, STALE_AFTER, beat_before, classify, same_process};
use crate::replay::{Recovered, Replayed, read_snapshot_or_replay};
use crate::snapshot::{InstanceSnapshot, Launch, Lineage, Wheel, Window};
use crate::strict::{Refused, check_instance, check_path, check_read};

const INSTANCES: &str = "instances";

/// What the scan refused, the first in its order: the home (the home itself or `instances/`), or
/// one instance, named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScanRefused {
    Home,
    Instance(ViolaName),
}

/// The instances the scan found and checked, in name order, and the entries it stepped over.
#[derive(Debug)]
pub struct Scan {
    instances: Vec<(ViolaName, PathBuf)>,
    links_ignored: u64,
    malformed: u64,
}

impl Scan {
    /// The checked instances, in name order, each with its directory.
    pub fn instances(&self) -> &[(ViolaName, PathBuf)] {
        &self.instances
    }
}

/// `check` on `path` when it exists; one that cannot be statted is refused.
fn check_if_present(path: &Path, check: fn(&Path) -> Result<(), Refused>) -> Result<(), Refused> {
    match std::fs::symlink_metadata(path) {
        Ok(_) => check(path),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(Refused::Unreadable),
    }
}

/// `home` (absolute) under the read rule, as a start and `check_instance` hold it, and its
/// `instances/` under the write rule, each that exists; then the entries of `instances/` sorted out
/// by their own type, never a followed link: a directory whose name is a `ViolaName` is an instance,
/// a link is ignored and anything else is malformed. Then every instance passes `check_instance`, in
/// name order. Nothing under the home is opened for reading or writing, and no path is joined from a
/// name that did not parse.
pub fn scan(home: &Path) -> Result<Result<Scan, ScanRefused>, StateError> {
    let instances_dir = home.join(INSTANCES);
    if check_if_present(home, check_read).is_err()
        || check_if_present(&instances_dir, check_path).is_err()
    {
        return Ok(Err(ScanRefused::Home));
    }
    let mut scan = Scan {
        instances: Vec::new(),
        links_ignored: 0,
        malformed: 0,
    };
    let entries = match std::fs::read_dir(&instances_dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Ok(scan)),
        Err(e) => return Err(e.into()),
    };
    for entry in entries {
        let entry = entry?;
        let kind = entry.file_type()?;
        if kind.is_symlink() {
            scan.links_ignored += 1;
            continue;
        }
        let name = entry
            .file_name()
            .into_string()
            .ok()
            .and_then(|name| ViolaName::try_new(name).ok());
        match name {
            Some(name) if kind.is_dir() => {
                let dir = instances_dir.join(AsRef::<str>::as_ref(&name));
                scan.instances.push((name, dir));
            }
            _ => scan.malformed += 1,
        }
    }
    scan.instances
        .sort_by(|(a, _), (b, _)| AsRef::<str>::as_ref(a).cmp(AsRef::<str>::as_ref(b)));
    for (name, dir) in &scan.instances {
        if check_instance(home, dir).is_err() {
            return Ok(Err(ScanRefused::Instance(name.clone())));
        }
    }
    Ok(Ok(scan))
}

/// A row's liveness: a gone instance has no row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum RowLiveness {
    Live,
    Stale,
}

impl RowLiveness {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Live => "live",
            Self::Stale => "stale",
        }
    }
}

/// Whether the session is idle or busy, as the CLI's list of live sessions says; `unknown` when no
/// listed session joins the row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SessionStatus {
    Idle,
    Busy,
    Unknown,
}

impl SessionStatus {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Busy => "busy",
            Self::Unknown => "unknown",
        }
    }
}

/// What a wrapped row is joined on: the snapshot's child pid and its session id (a replayed row has
/// the logged session id and no pid). No field of the document.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JoinKeys {
    pub child_pid: Option<u32>,
    pub agent_session_id: Option<String>,
}

/// One listed live session, as plain values: its pid when listed, its session id (content, never a
/// `ViolaName`) and its status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observation {
    pub pid: Option<u32>,
    pub session_id: String,
    pub status: SessionStatus,
}

impl Observation {
    fn joins(&self, keys: &JoinKeys) -> bool {
        let by_pid = self.pid.is_some() && self.pid == keys.child_pid;
        by_pid || keys.agent_session_id.as_deref() == Some(self.session_id.as_str())
    }
}

/// One session, in the contract's keys and order; an absent optional field is no key.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Item {
    pub name: String,
    pub wrapped: bool,
    pub liveness: RowLiveness,
    pub status: SessionStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wheel: Option<Wheel>,
    pub dialog_pending: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cli_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cli_verified: Option<bool>,
    /// The parent the instance's last `lineage` line declared, kept only when it is a `ViolaName`
    /// other than the row's own: a drawing label, never a link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    /// The model the instance's last `launch` line recorded, kept only when it re-parses as a
    /// model word.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effort: Option<String>,
    /// The window the instance's last `window` line recorded, kept only when its address re-parses
    /// as an address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window: Option<ItemWindow>,
    /// The origin word of that line: who asked for the window, self-reported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    /// The pending dialog's kind word, for the human row; no field of the document.
    #[serde(skip)]
    pub dialog_kind: Option<String>,
    /// The pending dialog's id, the one the console answers by; no field of the document.
    #[serde(skip)]
    pub dialog_id: Option<u64>,
    #[serde(skip)]
    pub join: JoinKeys,
    /// The `ts` of the newest whole line of the instance's log, for the console's row alone; no
    /// field of the document.
    #[serde(skip)]
    pub last_activity: Option<DateTime<Utc>>,
}

impl Item {
    /// A listed session no wrapped row joins: read-only, `live`, no dialog, and no wheel or CLI
    /// key (architecture §Standard Contracts, `list` payload). Its name is the session id.
    pub fn unwrapped(observation: Observation) -> Self {
        Self {
            name: observation.session_id,
            wrapped: false,
            liveness: RowLiveness::Live,
            status: observation.status,
            wheel: None,
            dialog_pending: false,
            cli_version: None,
            cli_verified: None,
            parent: None,
            role: None,
            model: None,
            effort: None,
            window: None,
            origin: None,
            dialog_kind: None,
            dialog_id: None,
            join: JoinKeys::default(),
            last_activity: None,
        }
    }
}

/// A row's window: its address and the workspace the compositor read it on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ItemWindow {
    pub address: String,
    pub workspace: Option<i32>,
}

/// The board's `skipped`: the reader's three counts summed over every scanned instance.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct SkippedTotal {
    pub unknown_kinds: u64,
    pub unknown_fields: u64,
    pub torn_lines: u64,
}

impl SkippedTotal {
    fn add(&mut self, skipped: Skipped) {
        self.unknown_kinds += skipped.unknown_kinds;
        self.unknown_fields += skipped.unknown_fields;
        self.torn_lines += skipped.torn_lines;
    }
}

/// One observed `driver -> driven` link, both names re-parsed as `ViolaName`s.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BoardLink {
    pub driver: String,
    pub driven: String,
    pub since: String,
}

/// The rows, in name order, the observed links of every listed wrapped instance, sorted by
/// `(driver, driven)` and deduplicated, and the summed counts.
#[derive(Debug, Clone, PartialEq)]
pub struct Board {
    pub items: Vec<Item>,
    pub links: Vec<BoardLink>,
    pub skipped: SkippedTotal,
}

/// `(parent, role)` as a display row may show them: a parent only when it parses as a `ViolaName`
/// and is not the row's own name, a role only when it is a code word.
fn shown_lineage(name: &ViolaName, lineage: Option<&Lineage>) -> (Option<String>, Option<String>) {
    let Some(lineage) = lineage else {
        return (None, None);
    };
    let parent = lineage
        .parent
        .as_ref()
        .filter(|parent| parent.as_str() != name.as_ref())
        .filter(|parent| ViolaName::try_new((*parent).clone()).is_ok())
        .cloned();
    let role = lineage
        .role
        .as_ref()
        .filter(|role| is_code_word(role))
        .cloned();
    (parent, role)
}

/// `(model, effort)` as a row may show them: the model only when it is a model word, the effort
/// only when it is a code word.
fn shown_launch(launch: Option<&Launch>) -> (Option<String>, Option<String>) {
    let Some(launch) = launch else {
        return (None, None);
    };
    let model = launch
        .model
        .as_ref()
        .filter(|model| is_model_word(model))
        .cloned();
    let effort = launch
        .effort
        .as_ref()
        .filter(|effort| is_code_word(effort))
        .cloned();
    (model, effort)
}

/// `(window, origin)` as a row may show them: the window only when its address is an address's
/// closed form, the origin only when it is an origin word.
fn shown_window(window: Option<&Window>) -> (Option<ItemWindow>, Option<String>) {
    let Some(window) = window else {
        return (None, None);
    };
    let shown = window
        .address
        .as_ref()
        .filter(|address| viola_hyprland::is_address(address))
        .map(|address| ItemWindow {
            address: address.clone(),
            workspace: window.workspace,
        });
    let origin = Some(&window.origin)
        .filter(|origin| ORIGIN_WORDS.contains(&origin.as_str()))
        .cloned();
    (shown, origin)
}

/// The held links a listed row adds to the board: a pair whose `driver` or `driven` is no
/// `ViolaName` is dropped, counted nowhere.
fn add_links(board: &mut Vec<BoardLink>, links: &[Value]) {
    for link in links {
        let (Some(driver), Some(driven)) = (link["driver"].as_str(), link["driven"].as_str())
        else {
            continue;
        };
        if ViolaName::try_new(driver.to_owned()).is_err()
            || ViolaName::try_new(driven.to_owned()).is_err()
        {
            continue;
        }
        board.push(BoardLink {
            driver: driver.to_owned(),
            driven: driven.to_owned(),
            since: link["since"].as_str().unwrap_or("unknown").to_owned(),
        });
    }
}

fn snapshot_item(
    name: &ViolaName,
    snapshot: &InstanceSnapshot,
    liveness: RowLiveness,
    last_activity: Option<DateTime<Utc>>,
) -> Item {
    let (parent, role) = shown_lineage(name, snapshot.lineage.as_ref());
    let (model, effort) = shown_launch(snapshot.launch.as_ref());
    let (window, origin) = shown_window(snapshot.window.as_ref());
    Item {
        name: name.as_ref().to_owned(),
        wrapped: true,
        liveness,
        status: SessionStatus::Unknown,
        wheel: Some(snapshot.wheel),
        dialog_pending: snapshot.pending_dialog.is_some(),
        cli_version: snapshot.cli_version.clone(),
        cli_verified: Some(snapshot.cli_verified),
        parent,
        role,
        model,
        effort,
        window,
        origin,
        dialog_kind: snapshot.pending_dialog.as_ref().map(|d| d.kind.clone()),
        dialog_id: snapshot.pending_dialog.as_ref().map(|d| d.dialog_id),
        join: JoinKeys {
            child_pid: snapshot.child_pid,
            agent_session_id: snapshot.agent_session_id.clone(),
        },
        last_activity,
    }
}

fn replayed_item(name: &ViolaName, state: &Replayed, last_activity: Option<DateTime<Utc>>) -> Item {
    let (parent, role) = shown_lineage(name, state.lineage.as_ref());
    let (model, effort) = shown_launch(state.launch.as_ref());
    let (window, origin) = shown_window(state.window.as_ref());
    Item {
        name: name.as_ref().to_owned(),
        wrapped: true,
        liveness: RowLiveness::Live,
        status: SessionStatus::Unknown,
        wheel: state.wheel,
        dialog_pending: false,
        cli_version: None,
        cli_verified: None,
        parent,
        role,
        model,
        effort,
        window,
        origin,
        dialog_kind: None,
        dialog_id: None,
        join: JoinKeys {
            child_pid: None,
            agent_session_id: state.agent_session_id.clone(),
        },
        last_activity,
    }
}

/// What the passes over a log found since the one from offset 0: its skip counts, the `ts` of its
/// newest whole line that parses as RFC 3339, whether the wrapper's `child-exited` record stands
/// after the newest `session-start`, the offset the last pass ended at (an unterminated tail left to the next pass,
/// its torn count held meanwhile), the bytes the last pass read and the log's inode.
#[derive(Debug, Clone, Copy, Default)]
struct LogPass {
    skipped: Skipped,
    newest: Option<DateTime<Utc>>,
    exited: bool,
    end: u64,
    torn_tail: bool,
    read: u64,
    ino: Option<u64>,
}

/// One pass over the log from `from`, its findings added to `kept`'s (the pass that ended at
/// `from`; none for a pass from 0). A log that cannot be read counts what it gave, and a pass that
/// fails part way reads no `child-exited` as standing.
fn log_pass(instance_dir: &Path, from: u64, kept: Option<&LogPass>) -> LogPass {
    let mut pass = kept.copied().unwrap_or_default();
    if pass.torn_tail {
        // The tail the kept pass counted is read again, from its start, by this one.
        pass.skipped.torn_lines = pass.skipped.torn_lines.saturating_sub(1);
    }
    pass.ino = std::fs::metadata(instance_dir.join(EVENTS))
        .ok()
        .map(|meta| meta.ino());
    pass.end = from;
    pass.read = 0;
    pass.torn_tail = false;
    let Ok(mut lines) = read_from(instance_dir, from) else {
        return pass;
    };
    let mut failed = false;
    for line in lines.by_ref() {
        let Ok(line) = line else {
            failed = true;
            break;
        };
        if let Some(at) = line.value["ts"]
            .as_str()
            .and_then(|ts| DateTime::parse_from_rfc3339(ts).ok())
        {
            pass.newest = Some(at.with_timezone(&Utc));
        }
        match line.value["kind"].as_str() {
            Some(kind) if kind == EventKind::SessionStart.as_str() => pass.exited = false,
            Some(kind) if kind == EventKind::ChildExited.as_str() => pass.exited = true,
            _ => {}
        }
    }
    let skipped = lines.skipped();
    pass.skipped.unknown_kinds += skipped.unknown_kinds;
    pass.skipped.unknown_fields += skipped.unknown_fields;
    pass.skipped.torn_lines += skipped.torn_lines;
    pass.exited &= !failed;
    pass.end = lines.position();
    pass.read = pass.end.saturating_sub(from);
    pass.torn_tail = lines.torn_tail();
    pass
}

/// What one instance's read found on disk: its snapshot, its replayed state, or neither.
#[derive(Debug, Clone)]
enum Found {
    Snapshot(Box<InstanceSnapshot>),
    Replayed(Box<Replayed>),
    Absent,
}

/// One scanned instance's read: what it found, its row as of the read's instant, its log's skip
/// counts and the time of its newest line.
#[derive(Debug, Clone)]
pub struct InstanceRead {
    name: ViolaName,
    found: Found,
    item: Option<Item>,
    skipped: Skipped,
    last_activity: Option<DateTime<Utc>>,
    log: LogPass,
}

impl InstanceRead {
    /// The row as of the read's instant: none for a gone, an absent or an old replayed instance.
    pub fn item(&self) -> Option<&Item> {
        self.item.as_ref()
    }

    /// The bytes of the log the read's last pass took.
    pub fn log_bytes_read(&self) -> u64 {
        self.log.read
    }

    /// The instance read again at `now` after its log alone moved, `len` and `ino` the log's
    /// present length and inode: a log of the same inode at least as long as the kept read's end is
    /// read from that end, its counts added to the kept ones; a shrunk or replaced log, or a
    /// replayed snapshot (whose state the whole log gives), is read whole by [`read_one`].
    pub fn read_on(&self, dir: &Path, now: SystemTime, len: u64, ino: u64) -> Self {
        let grown = self.log.ino == Some(ino) && len >= self.log.end;
        if !grown || matches!(self.found, Found::Replayed(_)) {
            return read_one(&self.name, dir, now);
        }
        let log = log_pass(dir, self.log.end, Some(&self.log));
        let last_activity = match self.found {
            Found::Snapshot(_) => log.newest,
            Found::Replayed(_) | Found::Absent => None,
        };
        let mut read = Self {
            name: self.name.clone(),
            found: self.found.clone(),
            item: None,
            skipped: log.skipped,
            last_activity,
            log,
        };
        read.item = relive(&read, dir, now);
        read
    }

    /// The held links of the snapshot or the replay, as recorded.
    fn links(&self) -> &[Value] {
        match &self.found {
            Found::Snapshot(snapshot) => &snapshot.links,
            Found::Replayed(state) => &state.links,
            Found::Absent => &[],
        }
    }
}

/// The row of `read`'s snapshot or replay at `now`, from the heartbeat and the snapshot's pid and
/// start time alone: a snapshot gives a row unless the instance is gone; a replay gives a `live`
/// row only on a beat at most `STALE_AFTER` old, never a `stale` one. No log is opened.
pub fn relive(read: &InstanceRead, dir: &Path, now: SystemTime) -> Option<Item> {
    match &read.found {
        Found::Snapshot(snapshot) => {
            let liveness = match classify(beat_age(dir, now), same_process(snapshot)) {
                Liveness::Live => RowLiveness::Live,
                Liveness::Stale => RowLiveness::Stale,
                Liveness::Gone => return None,
            };
            Some(snapshot_item(
                &read.name,
                snapshot,
                liveness,
                read.last_activity,
            ))
        }
        Found::Replayed(state) => beat_age(dir, now)
            .is_some_and(|age| age <= STALE_AFTER)
            .then(|| replayed_item(&read.name, state, read.last_activity)),
        Found::Absent => None,
    }
}

/// One scanned instance read at `now`: its snapshot, or its replay (with that replay's one
/// `state-recovered` line), and one pass over its log; an absent snapshot gives no row.
pub fn read_one(name: &ViolaName, dir: &Path, now: SystemTime) -> InstanceRead {
    let (found, skipped, last_activity, log) = match read_snapshot_or_replay(dir) {
        Ok(Recovered::Snapshot(snapshot)) => {
            let log = log_pass(dir, 0, None);
            (Found::Snapshot(snapshot), log.skipped, log.newest, log)
        }
        Ok(Recovered::Replayed { state, .. }) => {
            let skipped = state.skipped;
            let log = log_pass(dir, 0, None);
            (Found::Replayed(state), skipped, log.newest, log)
        }
        Ok(Recovered::Absent) | Err(_) => {
            let log = log_pass(dir, 0, None);
            (Found::Absent, log.skipped, None, log)
        }
    };
    let mut read = InstanceRead {
        name: name.clone(),
        found,
        item: None,
        skipped,
        last_activity,
        log,
    };
    read.item = relive(&read, dir, now);
    read
}

/// A scanned instance with no row: its wrapper gone (a dead or reused pid), its snapshot absent,
/// or a replayed snapshot's beat older than `STALE_AFTER`; what its read holds of it, and whether
/// its heartbeat was last touched before the boot given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoneInstance {
    pub name: ViolaName,
    pub dir: PathBuf,
    pub beat_before: bool,
    /// The wrapper recorded its child's own clean exit after the newest `session-start`.
    pub exited: bool,
    pub last_activity: Option<DateTime<Utc>>,
    /// The CLI version a real snapshot records.
    pub cli_version: Option<String>,
    /// The parent the snapshot or the replay records, unchecked.
    pub parent: Option<String>,
    /// The working directory a real snapshot records, unchecked.
    pub cwd: Option<String>,
}

/// Every read whose instance gives no row at `now`, in the order given, each from what its read
/// holds and its heartbeat's time against `boot`: the one reader of which scanned instances are
/// gone, the console's gone rows and `viola up`'s selection alike.
pub fn gone_instances<'a>(
    reads: impl IntoIterator<Item = (&'a InstanceRead, &'a Path)>,
    now: SystemTime,
    boot: SystemTime,
) -> Vec<GoneInstance> {
    reads
        .into_iter()
        .filter(|(read, dir)| relive(read, dir, now).is_none())
        .map(|(read, dir)| {
            let (cli_version, lineage, cwd) = match &read.found {
                Found::Snapshot(snapshot) => (
                    snapshot.cli_version.clone(),
                    snapshot.lineage.as_ref(),
                    snapshot.cwd.clone(),
                ),
                Found::Replayed(state) => (None, state.lineage.as_ref(), None),
                Found::Absent => (None, None, None),
            };
            GoneInstance {
                name: read.name.clone(),
                dir: dir.to_owned(),
                beat_before: beat_before(dir, boot),
                exited: read.log.exited,
                last_activity: read.log.newest,
                cli_version,
                parent: lineage.and_then(|lineage| lineage.parent.clone()),
                cwd,
            }
        })
        .collect()
}

/// The board of the instances' reads, each with its row as of the caller's instant: the rows in
/// the reads' order, the held links of every row's instance sorted by `(driver, driven)` and
/// deduplicated, and the skip counts of every read summed.
pub fn assemble<'a>(rows: impl IntoIterator<Item = (&'a InstanceRead, Option<Item>)>) -> Board {
    let mut board = Board {
        items: Vec::new(),
        links: Vec::new(),
        skipped: SkippedTotal::default(),
    };
    for (read, item) in rows {
        if let Some(item) = item {
            board.items.push(item);
            add_links(&mut board.links, read.links());
        }
        board.skipped.add(read.skipped);
    }
    board
        .links
        .sort_by(|a, b| (&a.driver, &a.driven).cmp(&(&b.driver, &b.driven)));
    board
        .links
        .dedup_by(|a, b| a.driver == b.driver && a.driven == b.driven);
    board
}

/// The entries the scan stepped over, as `(symlink-ignored, malformed)`.
pub fn scan_skips(scan: &Scan) -> (u64, u64) {
    (scan.links_ignored, scan.malformed)
}

/// One `parse-rejected` line per nonzero count of entries the scan stepped over, naming no entry.
pub fn log_skips(scan: &Scan) {
    for (detail, count) in [
        ("symlink-ignored", scan.links_ignored),
        ("malformed", scan.malformed),
    ] {
        if count > 0 {
            obs_event!(
                WARN,
                ObsEvent::ParseRejected,
                parser = "state-entry",
                detail = detail,
                count = count,
            );
        }
    }
}

/// Each scanned instance read at `now` ([`read_one`]), the board assembled ([`assemble`]), then
/// the scan's skip lines ([`log_skips`]).
pub fn read(scan: &Scan, now: SystemTime) -> Board {
    let reads: Vec<InstanceRead> = scan
        .instances
        .iter()
        .map(|(name, dir)| read_one(name, dir, now))
        .collect();
    let board = assemble(reads.iter().map(|read| (read, read.item.clone())));
    log_skips(scan);
    board
}

/// The listed sessions joined to the board: each wrapped row takes the status of the first
/// observation joining it by child pid or session id, and every observation that joins no row is an
/// unwrapped row, sorted by name after every wrapped row. No liveness changes and no row is added
/// for a gone instance.
pub fn join(board: &mut Board, observations: Vec<Observation>) {
    let mut joined = vec![false; observations.len()];
    for item in board.items.iter_mut().filter(|item| item.wrapped) {
        if let Some(at) = observations.iter().position(|o| o.joins(&item.join)) {
            item.status = observations[at].status;
        }
        for (at, observation) in observations.iter().enumerate() {
            joined[at] |= observation.joins(&item.join);
        }
    }
    let mut unwrapped: Vec<Item> = observations
        .into_iter()
        .zip(joined)
        .filter(|(_, joined)| !joined)
        .map(|(observation, _)| Item::unwrapped(observation))
        .collect();
    unwrapped.sort_by(|a, b| a.name.cmp(&b.name));
    board.items.extend(unwrapped);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::{EventLine, Source, append_event};
    use crate::fs::create_private_dir;
    use crate::heartbeat::touch_heartbeat;
    use crate::liveness::own_start;
    use crate::snapshot::{PendingDialog, write_snapshot};
    use crate::test_capture::capture;
    use chrono::{TimeZone as _, Utc};
    use serde_json::{Value, json};
    use std::fs;
    use std::time::Duration;
    use viola_core::EventKind;

    fn name(text: &str) -> ViolaName {
        ViolaName::try_new(text.to_owned()).expect("valid")
    }

    fn home(tmp: &tempfile::TempDir) -> PathBuf {
        let home = tmp.path().join("vhome");
        create_private_dir(&home.join(INSTANCES)).expect("instances");
        home
    }

    fn instance(home: &Path, text: &str) -> PathBuf {
        let dir = home.join(INSTANCES).join(text);
        create_private_dir(&dir).expect("instance dir");
        dir
    }

    /// This process as the snapshot's wrapper, so its pid and start time read as the same process.
    fn own_snapshot() -> InstanceSnapshot {
        let pid = std::process::id();
        InstanceSnapshot {
            endpoint: Some("/run/secret-endpoint.sock".to_owned()),
            pid,
            started_at: own_start(pid).expect("own start"),
            pinned_bin: "/h/bin/0.1.0-0123456789abcdef/viola".to_owned(),
            cli_verified: true,
            cli_version: Some("2.1.287".to_owned()),
            wheel: Wheel::Driver,
            links: Vec::new(),
            child_pid: Some(pid),
            pending_dialog: None,
            cwd: Some("/work/secret-cwd".to_owned()),
            agent_session_id: None,
            lineage: None,
            launch: None,
            window: None,
        }
    }

    /// The instant every line [`log`] appends carries.
    fn logged_at() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 10, 11, 1, 2, 3)
            .single()
            .expect("valid date")
    }

    fn log(dir: &Path, lines: &[(EventKind, Value)]) {
        let at = logged_at();
        for (kind, data) in lines {
            let line = EventLine::new(&name("builder"), *kind, Source::Wrapper, data.clone(), at);
            append_event(dir, &line).expect("append");
        }
    }

    fn start_log(dir: &Path) {
        log(
            dir,
            &[(
                EventKind::Wheel,
                json!({"holder": "human", "cause": "human-input"}),
            )],
        );
    }

    /// A booted instance: its snapshot, its log and a beat touched now.
    fn booted(home: &Path, text: &str, snapshot: &InstanceSnapshot) -> PathBuf {
        let dir = instance(home, text);
        write_snapshot(&dir, snapshot).expect("snapshot");
        start_log(&dir);
        touch_heartbeat(&dir).expect("beat");
        dir
    }

    fn scanned(home: &Path) -> Scan {
        scan(home).expect("read").expect("passed")
    }

    fn beat_time(dir: &Path) -> SystemTime {
        fs::metadata(dir.join("heartbeat"))
            .and_then(|m| m.modified())
            .expect("beat mtime")
    }

    fn names(scan: &Scan) -> Vec<&str> {
        scan.instances.iter().map(|(n, _)| n.as_ref()).collect()
    }

    #[test]
    fn board_scan_of_an_absent_home_passes_with_no_instance_and_creates_nothing() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = tmp.path().join("vhome");
        let scan = scanned(&home);
        assert!(scan.instances.is_empty());
        assert_eq!((scan.links_ignored, scan.malformed), (0, 0));
        assert!(!home.exists());
        let board = read(&scan, SystemTime::now());
        assert_eq!(
            board,
            Board {
                items: Vec::new(),
                skipped: SkippedTotal::default(),
                links: Vec::new(),
            }
        );
        assert!(!home.exists());
    }

    #[test]
    fn board_scan_takes_instances_in_name_order() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        for text in ["tester", "builder", "overseer"] {
            instance(&home, text);
        }
        assert_eq!(names(&scanned(&home)), ["builder", "overseer", "tester"]);
    }

    #[test]
    fn scan_instances_lists_the_checked_instances_in_name_order() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        let tester = instance(&home, "tester");
        let builder = instance(&home, "builder");
        let scan = scanned(&home);
        let listed: Vec<(&str, &Path)> = scan
            .instances()
            .iter()
            .map(|(n, dir)| (n.as_ref(), dir.as_path()))
            .collect();
        assert_eq!(
            listed,
            [("builder", builder.as_path()), ("tester", tester.as_path())]
        );
    }

    #[test]
    fn board_scan_counts_a_plain_file_and_a_name_that_is_no_name_as_malformed() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        instance(&home, "builder");
        fs::write(home.join(INSTANCES).join("tester"), b"x").expect("a plain file");
        create_private_dir(&home.join(INSTANCES).join("Not-A-Name")).expect("bad name");
        let scan = scanned(&home);
        assert_eq!(names(&scan), ["builder"]);
        assert_eq!((scan.links_ignored, scan.malformed), (0, 2));
        let ((), lines) = capture(|| {
            read(&scan, SystemTime::now());
        });
        assert_eq!(
            lines,
            [json!({
                "event": "parse-rejected",
                "parser": "state-entry",
                "detail": "malformed",
                "count": 2,
                "message": "parse-rejected",
                "level": "WARN",
            })]
        );
    }

    /// A link is ignored whatever it points at, its target never read as an instance.
    #[cfg(unix)]
    #[test]
    fn board_scan_ignores_a_link_and_counts_it() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        let real = instance(&home, "builder");
        std::os::unix::fs::symlink(&real, home.join(INSTANCES).join("tester")).expect("link");
        let scan = scanned(&home);
        assert_eq!(names(&scan), ["builder"]);
        assert_eq!((scan.links_ignored, scan.malformed), (1, 0));
        let ((), lines) = capture(|| {
            read(&scan, SystemTime::now());
        });
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert_eq!(lines[0]["detail"], "symlink-ignored");
        assert_eq!(lines[0]["count"], 1);
    }

    #[cfg(unix)]
    fn widen(path: &Path) {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(path, fs::Permissions::from_mode(0o770)).expect("chmod");
    }

    #[cfg(unix)]
    fn mode_of(path: &Path) -> u32 {
        use std::os::unix::fs::PermissionsExt as _;
        fs::metadata(path).expect("meta").permissions().mode() & 0o777
    }

    #[cfg(unix)]
    #[test]
    fn board_scan_refuses_a_widened_home_or_instances_dir_and_leaves_its_mode() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        instance(&home, "builder");
        for widened in [home.clone(), home.join(INSTANCES)] {
            widen(&widened);
            assert_eq!(scan(&home).expect("read").err(), Some(ScanRefused::Home));
            assert_eq!(mode_of(&widened), 0o770);
            crate::fs::create_private_dir(&widened).expect("narrowed again");
        }
        assert_eq!(names(&scanned(&home)), ["builder"]);
    }

    #[cfg(unix)]
    fn set_mode(path: &Path, mode: u32) {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).expect("chmod");
    }

    /// One rule whatever the home holds: at 0750 the home itself is refused, with no instance and
    /// with one, never the instance; `instances/` at 0750 stays under the write rule, and passes.
    #[test]
    fn board_scan_holds_the_home_to_the_read_rule_with_and_without_an_instance() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        set_mode(&home, 0o750);
        assert_eq!(scan(&home).expect("read").err(), Some(ScanRefused::Home));
        instance(&home, "builder");
        assert_eq!(scan(&home).expect("read").err(), Some(ScanRefused::Home));
        assert_eq!(mode_of(&home), 0o750);
        set_mode(&home, 0o700);
        assert_eq!(names(&scanned(&home)), ["builder"]);
        set_mode(&home.join(INSTANCES), 0o750);
        assert_eq!(names(&scanned(&home)), ["builder"]);
    }

    /// The home's parent at mode 000: the home cannot be statted, which is not its absence.
    #[cfg(unix)]
    #[test]
    fn board_scan_refuses_a_home_that_cannot_be_statted_and_writes_no_line() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        instance(&home, "builder");
        set_mode(tmp.path(), 0o000);
        let (refused, lines) = capture(|| scan(&home).map(|s| s.err()));
        set_mode(tmp.path(), 0o700);
        assert!(
            matches!(refused, Ok(Some(ScanRefused::Home))),
            "{refused:?}"
        );
        assert_eq!(lines, Vec::<Value>::new());
    }

    /// `instances/` at mode 000 widens nothing, so it passes its check, and its listing then fails:
    /// an error, never an empty board.
    #[cfg(unix)]
    #[test]
    fn board_scan_of_an_instances_dir_that_cannot_be_listed_is_an_error() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        instance(&home, "builder");
        let instances = home.join(INSTANCES);
        set_mode(&instances, 0o000);
        let (listed, lines) = capture(|| scan(&home).map(|s| s.map(|s| names(&s).len())));
        set_mode(&instances, 0o700);
        assert!(listed.is_err(), "{listed:?}");
        assert_eq!(lines, Vec::<Value>::new());
        assert_eq!(names(&scanned(&home)), ["builder"]);
    }

    /// Two widened instances: the refusal names the first in name order.
    #[cfg(unix)]
    #[test]
    fn board_scan_refuses_the_first_widened_instance_in_name_order() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        instance(&home, "alpha");
        let tester = instance(&home, "tester");
        let builder = instance(&home, "builder");
        widen(&tester);
        assert_eq!(
            scan(&home).expect("read").err(),
            Some(ScanRefused::Instance(name("tester")))
        );
        widen(&builder);
        assert_eq!(
            scan(&home).expect("read").err(),
            Some(ScanRefused::Instance(name("builder")))
        );
        assert_eq!(mode_of(&builder), 0o770);
    }

    #[test]
    fn board_read_this_process_with_a_fresh_beat_is_live() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        let dir = booted(&home, "builder", &own_snapshot());
        let board = read(&scanned(&home), beat_time(&dir));
        assert_eq!(board.items.len(), 1);
        let item = &board.items[0];
        assert_eq!(item.liveness, RowLiveness::Live);
        assert_eq!(item.wheel, Some(Wheel::Driver));
        assert!(!item.dialog_pending);
        assert_eq!(item.cli_version.as_deref(), Some("2.1.287"));
        assert_eq!(item.cli_verified, Some(true));
        assert_eq!(board.skipped, SkippedTotal::default());
    }

    #[test]
    fn board_read_six_seconds_past_the_beat_is_stale() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        let dir = booted(&home, "builder", &own_snapshot());
        let at = beat_time(&dir);
        let scan = scanned(&home);
        let at_the_bound = read(&scan, at + STALE_AFTER);
        assert_eq!(at_the_bound.items[0].liveness, RowLiveness::Live);
        let board = read(&scan, at + Duration::from_secs(6));
        assert_eq!(board.items.len(), 1);
        assert_eq!(board.items[0].liveness, RowLiveness::Stale);
    }

    #[test]
    fn board_read_omits_a_snapshot_whose_start_time_is_another_process() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        let mut snapshot = own_snapshot();
        snapshot.started_at = "2001-01-01T00:00:00.000Z".to_owned();
        let dir = booted(&home, "builder", &snapshot);
        let board = read(&scanned(&home), beat_time(&dir));
        assert_eq!(board.items, Vec::new());
    }

    #[test]
    fn board_read_takes_a_pending_dialog_and_its_kind() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        let mut snapshot = own_snapshot();
        snapshot.pending_dialog = Some(PendingDialog {
            dialog_id: 7,
            kind: "permission".to_owned(),
        });
        let dir = booted(&home, "builder", &snapshot);
        let board = read(&scanned(&home), beat_time(&dir));
        assert!(board.items[0].dialog_pending);
        assert_eq!(board.items[0].dialog_kind.as_deref(), Some("permission"));
        assert_eq!(board.items[0].dialog_id, Some(7));
    }

    /// The snapshot cut mid-object, then re-versioned past this build: each reads through the
    /// replay, `live` on a fresh beat with the logged wheel and pause, gone on an old one.
    #[test]
    fn board_read_an_unreadable_or_newer_snapshot_takes_the_replay() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        let dir = booted(&home, "builder", &own_snapshot());
        let path = dir.join("snapshot.json");
        let written = fs::read_to_string(&path).expect("snapshot");
        let cut = written[..written.len() / 2].to_owned();
        let newer = written.replacen(r#"{"v":1,"#, r#"{"v":99,"#, 1);
        assert_ne!(newer, written);
        for (bytes, detail) in [
            (cut, "snapshot-replayed"),
            (newer, "snapshot-unsupported-v"),
        ] {
            fs::write(&path, &bytes).expect("altered");
            let at = beat_time(&dir);
            let (board, lines) = capture(|| read(&scanned(&home), at));
            assert_eq!(
                board.items,
                [Item {
                    name: "builder".to_owned(),
                    wrapped: true,
                    liveness: RowLiveness::Live,
                    status: SessionStatus::Unknown,
                    wheel: Some(Wheel::Human),
                    dialog_pending: false,
                    cli_version: None,
                    cli_verified: None,
                    dialog_kind: None,
                    dialog_id: None,
                    join: JoinKeys::default(),
                    parent: None,
                    role: None,
                    model: None,
                    effort: None,
                    window: None,
                    origin: None,
                    last_activity: Some(logged_at()),
                }],
                "{detail}"
            );
            assert_eq!(lines.len(), 1, "{lines:?}");
            assert_eq!(lines[0]["detail"], detail);
            let old = read(&scanned(&home), at + Duration::from_secs(6));
            assert_eq!(old.items, Vec::new(), "never stale: {detail}");
            assert_eq!(fs::read_to_string(&path).expect("snapshot"), bytes);
        }
    }

    #[test]
    fn board_read_an_absent_snapshot_gives_no_row() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        let dir = instance(&home, "builder");
        start_log(&dir);
        touch_heartbeat(&dir).expect("beat");
        let board = read(&scanned(&home), beat_time(&dir));
        assert_eq!(board.items, Vec::new());
    }

    /// One instance live, one gone (another start time): both torn tails count, and so does the
    /// unlisted key planted in each log's first line.
    #[test]
    fn board_read_sums_the_skip_counts_over_every_instance() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        let live = booted(&home, "builder", &own_snapshot());
        let mut gone = own_snapshot();
        gone.started_at = "2001-01-01T00:00:00.000Z".to_owned();
        let other = booted(&home, "tester", &gone);
        for dir in [&live, &other] {
            let written = fs::read_to_string(dir.join("events.ndjson")).expect("log");
            let planted = written.replacen(r#"{"v":1,"#, r#"{"v":1,"later":1,"#, 1);
            assert_ne!(planted, written);
            let mut bytes = planted.into_bytes();
            bytes.extend_from_slice(b"{\"kind\":\"whe");
            fs::write(dir.join("events.ndjson"), bytes).expect("torn");
        }
        let mut bytes = fs::read(live.join("events.ndjson")).expect("log");
        bytes.extend_from_slice(b"\n{\"kind\":\"later-kind\"}\n");
        fs::write(live.join("events.ndjson"), bytes).expect("unknown kind");
        let board = read(&scanned(&home), beat_time(&live));
        assert_eq!(board.items.len(), 1);
        assert_eq!(
            board.skipped,
            SkippedTotal {
                unknown_kinds: 1,
                unknown_fields: 2,
                torn_lines: 2,
            }
        );
    }

    #[test]
    fn board_read_item_serialises_to_the_contract_literal() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        let mut snapshot = own_snapshot();
        snapshot.pending_dialog = Some(PendingDialog {
            dialog_id: 3,
            kind: "question".to_owned(),
        });
        let dir = booted(&home, "builder", &snapshot);
        let board = read(&scanned(&home), beat_time(&dir));
        let every = serde_json::to_string(&board.items[0]).expect("serialise");
        assert_eq!(
            every,
            r#"{"name":"builder","wrapped":true,"liveness":"live","status":"unknown","wheel":"driver","dialog_pending":true,"cli_version":"2.1.287","cli_verified":true}"#
        );
        for secret in ["secret", "endpoint", "pinned_bin", "cwd", "links"] {
            assert!(!every.contains(secret), "{secret}");
        }
        let none = Item {
            name: "builder".to_owned(),
            wrapped: true,
            liveness: RowLiveness::Stale,
            status: SessionStatus::Unknown,
            wheel: None,
            dialog_pending: false,
            cli_version: None,
            cli_verified: None,
            dialog_kind: Some("plan".to_owned()),
            dialog_id: None,
            join: JoinKeys::default(),
            parent: None,
            role: None,
            model: None,
            effort: None,
            window: None,
            origin: None,
            last_activity: None,
        };
        assert_eq!(
            serde_json::to_string(&none).expect("serialise"),
            r#"{"name":"builder","wrapped":true,"liveness":"stale","status":"unknown","dialog_pending":false}"#
        );
        assert_eq!(
            serde_json::to_string(&SkippedTotal {
                unknown_kinds: 1,
                unknown_fields: 2,
                torn_lines: 3,
            })
            .expect("serialise"),
            r#"{"unknown_kinds":1,"unknown_fields":2,"torn_lines":3}"#
        );
    }

    fn with_lineage(parent: Option<&str>, role: Option<&str>) -> InstanceSnapshot {
        InstanceSnapshot {
            lineage: Some(Lineage {
                parent: parent.map(str::to_owned),
                role: role.map(str::to_owned),
            }),
            ..own_snapshot()
        }
    }

    #[test]
    fn board_read_item_with_a_parent_and_role_serialises_both() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        let dir = booted(
            &home,
            "builder",
            &with_lineage(Some("overseer"), Some("builder")),
        );
        let board = read(&scanned(&home), beat_time(&dir));
        assert_eq!(
            serde_json::to_string(&board.items[0]).expect("serialise"),
            r#"{"name":"builder","wrapped":true,"liveness":"live","status":"unknown","wheel":"driver","dialog_pending":false,"cli_version":"2.1.287","cli_verified":true,"parent":"overseer","role":"builder"}"#
        );
        let parent_only = tmp.path().join("other");
        let home = {
            create_private_dir(&parent_only.join(INSTANCES)).expect("instances");
            parent_only
        };
        let dir = booted(&home, "builder", &with_lineage(Some("overseer"), None));
        let board = read(&scanned(&home), beat_time(&dir));
        assert_eq!(board.items[0].parent.as_deref(), Some("overseer"));
        let every = serde_json::to_string(&board.items[0]).expect("serialise");
        assert!(
            every.ends_with(r#""cli_verified":true,"parent":"overseer"}"#),
            "{every}"
        );
    }

    fn with_launch(model: &str, effort: &str) -> InstanceSnapshot {
        InstanceSnapshot {
            launch: Some(Launch {
                model: Some(model.to_owned()),
                effort: Some(effort.to_owned()),
                agent: None,
            }),
            ..with_lineage(None, Some("builder"))
        }
    }

    #[test]
    fn board_read_item_with_a_launch_pair_serialises_both() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        let dir = booted(&home, "builder", &with_launch("claude-haiku-4.5", "low"));
        let board = read(&scanned(&home), beat_time(&dir));
        assert_eq!(
            serde_json::to_string(&board.items[0]).expect("serialise"),
            r#"{"name":"builder","wrapped":true,"liveness":"live","status":"unknown","wheel":"driver","dialog_pending":false,"cli_version":"2.1.287","cli_verified":true,"role":"builder","model":"claude-haiku-4.5","effort":"low"}"#
        );
    }

    #[test]
    fn board_read_item_with_a_generic_launch_omits_model_and_effort() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        let generic = InstanceSnapshot {
            cli_verified: false,
            cli_version: None,
            launch: Some(Launch {
                model: None,
                effort: None,
                agent: Some("generic".to_owned()),
            }),
            ..own_snapshot()
        };
        let dir = booted(&home, "worker", &generic);
        let board = read(&scanned(&home), beat_time(&dir));
        assert_eq!(
            serde_json::to_string(&board.items[0]).expect("serialise"),
            r#"{"name":"worker","wrapped":true,"liveness":"live","status":"unknown","wheel":"driver","dialog_pending":false,"cli_verified":false}"#
        );
    }

    fn with_window(address: Option<&str>, origin: &str) -> InstanceSnapshot {
        InstanceSnapshot {
            window: Some(Window {
                address: address.map(str::to_owned),
                workspace: Some(2),
                placement: "placed".to_owned(),
                origin: origin.to_owned(),
            }),
            ..own_snapshot()
        }
    }

    #[test]
    fn board_read_item_with_a_window_serialises_it() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        let dir = booted(
            &home,
            "builder",
            &with_window(Some("0x555aa16bde50"), "agent"),
        );
        let board = read(&scanned(&home), beat_time(&dir));
        assert_eq!(
            serde_json::to_string(&board.items[0]).expect("serialise"),
            r#"{"name":"builder","wrapped":true,"liveness":"live","status":"unknown","wheel":"driver","dialog_pending":false,"cli_version":"2.1.287","cli_verified":true,"window":{"address":"0x555aa16bde50","workspace":2},"origin":"agent"}"#
        );
    }

    /// An address that is not an address's closed form drops the window, and a word that is no
    /// origin word drops the origin; an absent address drops the window alone.
    #[test]
    fn board_read_drops_a_window_address_that_does_not_parse() {
        for (label, address, origin, shown) in [
            ("bad-address", Some("0xZZ; rm"), "cli", (false, Some("cli"))),
            ("no-address", None, "agent", (false, Some("agent"))),
            ("bad-origin", Some("0x1f"), "human", (true, None)),
        ] {
            let tmp = tempfile::tempdir().expect("tempdir");
            let home = home(&tmp);
            let dir = booted(&home, "builder", &with_window(address, origin));
            let board = read(&scanned(&home), beat_time(&dir));
            let item = &board.items[0];
            assert_eq!(
                (item.window.is_some(), item.origin.as_deref()),
                shown,
                "{label}"
            );
        }
    }

    /// A model that is no model word and an effort that is no code word are each dropped from the
    /// row; the other half stands.
    #[test]
    fn board_read_drops_a_launch_word_that_does_not_parse() {
        for (label, model, effort, shown) in [
            ("bad-model", "Opus 5", "low", (None, Some("low"))),
            ("bad-effort", "haiku", "Not A Word", (Some("haiku"), None)),
            ("both-bad", "A/b", "", (None, None)),
            ("good", "haiku", "max", (Some("haiku"), Some("max"))),
        ] {
            let tmp = tempfile::tempdir().expect("tempdir");
            let home = home(&tmp);
            let dir = booted(&home, "builder", &with_launch(model, effort));
            let board = read(&scanned(&home), beat_time(&dir));
            let item = &board.items[0];
            assert_eq!(
                (item.model.as_deref(), item.effort.as_deref()),
                shown,
                "{label}"
            );
        }
    }

    /// A parent that is no `ViolaName`, or the row's own name, and a role that is no code word,
    /// are each dropped from the row; the rest of the lineage stands.
    #[test]
    fn board_read_drops_a_parent_that_is_no_name_or_its_own() {
        for (label, parent, role, shown) in [
            (
                "bad-name",
                Some("BAD NAME"),
                Some("builder"),
                (None, Some("builder")),
            ),
            (
                "own-name",
                Some("builder"),
                Some("builder"),
                (None, Some("builder")),
            ),
            ("empty", Some(""), None, (None, None)),
            (
                "bad-role",
                Some("overseer"),
                Some("Not A Word"),
                (Some("overseer"), None),
            ),
            (
                "good",
                Some("overseer"),
                Some("tester"),
                (Some("overseer"), Some("tester")),
            ),
        ] {
            let tmp = tempfile::tempdir().expect("tempdir");
            let home = home(&tmp);
            let dir = booted(&home, "builder", &with_lineage(parent, role));
            let board = read(&scanned(&home), beat_time(&dir));
            let item = &board.items[0];
            assert_eq!(
                (item.parent.as_deref(), item.role.as_deref()),
                shown,
                "{label}"
            );
        }
    }

    fn held(driver: &str, driven: &str, since: &str) -> Value {
        json!({"driver": driver, "driven": driven, "since": since})
    }

    fn shown(driver: &str, driven: &str, since: &str) -> BoardLink {
        BoardLink {
            driver: driver.to_owned(),
            driven: driven.to_owned(),
            since: since.to_owned(),
        }
    }

    /// Two snapshots' link sets, written by the crate's own snapshot writer, one pair held by both
    /// and one whose driver is no name; a third instance read through the replay of its own
    /// appended `link` lines, one of them `BAD NAME`'s.
    #[test]
    fn board_read_links_are_sorted_deduplicated_and_name_checked() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        let mut builder = own_snapshot();
        builder.links = vec![
            held("tester", "builder", "2026-10-11T01:02:04.000Z"),
            held("BAD NAME", "builder", "2026-10-11T01:02:05.000Z"),
            held("overseer", "builder", "2026-10-11T01:02:03.000Z"),
        ];
        let dir = booted(&home, "builder", &builder);
        let mut overseer = own_snapshot();
        overseer.links = vec![
            held("overseer", "builder", "2026-10-11T01:02:03.000Z"),
            held("overseer", "BAD NAME", "2026-10-11T01:02:06.000Z"),
        ];
        booted(&home, "overseer", &overseer);
        let replayed = booted(&home, "tester", &own_snapshot());
        log(
            &replayed,
            &[
                (
                    EventKind::Link,
                    json!({"driver": "BAD NAME", "driven": "tester"}),
                ),
                (
                    EventKind::Link,
                    json!({"driver": "builder", "driven": "tester"}),
                ),
            ],
        );
        let path = replayed.join("snapshot.json");
        let written = fs::read_to_string(&path).expect("snapshot");
        fs::write(&path, &written[..written.len() / 2]).expect("cut");
        let board = read(&scanned(&home), beat_time(&dir));
        assert_eq!(board.items.len(), 3);
        assert_eq!(
            board.links,
            [
                shown("builder", "tester", "2026-10-11T01:02:03.000Z"),
                shown("overseer", "builder", "2026-10-11T01:02:03.000Z"),
                shown("tester", "builder", "2026-10-11T01:02:04.000Z"),
            ]
        );
    }

    #[test]
    fn board_read_a_gone_instance_gives_no_links() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        let mut gone = own_snapshot();
        gone.started_at = "2001-01-01T00:00:00.000Z".to_owned();
        gone.links = vec![held("overseer", "tester", "2026-10-11T01:02:03.000Z")];
        let dir = booted(&home, "tester", &gone);
        let board = read(&scanned(&home), beat_time(&dir));
        assert_eq!(board.items, Vec::new());
        assert_eq!(board.links, Vec::new());
    }

    fn appended_at(dir: &Path, at: DateTime<Utc>) {
        let line = EventLine::new(
            &name("builder"),
            EventKind::Wheel,
            Source::Wrapper,
            json!({"holder": "driver", "cause": "send"}),
            at,
        );
        append_event(dir, &line).expect("append");
    }

    /// The newest whole line's `ts` is the row's time: a later line moves it, a torn tail after it
    /// does not, and a log of no line gives none.
    #[rstest::rstest]
    #[case::one_line(false, false, Some(0))]
    #[case::a_later_line(true, false, Some(90))]
    #[case::a_torn_tail_after_it(true, true, Some(90))]
    fn board_read_takes_the_newest_line_time_as_last_activity(
        #[case] later: bool,
        #[case] torn: bool,
        #[case] seconds_after: Option<i64>,
    ) {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        let dir = booted(&home, "builder", &own_snapshot());
        if later {
            appended_at(&dir, logged_at() + chrono::Duration::seconds(90));
        }
        if torn {
            let mut bytes = fs::read(dir.join("events.ndjson")).expect("log");
            bytes.extend_from_slice(b"{\"v\":1,\"ts\":\"2030-01-01T00:00:00.000Z\"");
            fs::write(dir.join("events.ndjson"), bytes).expect("torn");
        }
        let board = read(&scanned(&home), beat_time(&dir));
        assert_eq!(
            board.items[0].last_activity,
            seconds_after.map(|s| logged_at() + chrono::Duration::seconds(s))
        );
    }

    #[test]
    fn board_read_of_an_instance_with_no_log_line_has_no_last_activity() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        let dir = instance(&home, "builder");
        write_snapshot(&dir, &own_snapshot()).expect("snapshot");
        touch_heartbeat(&dir).expect("beat");
        let board = read(&scanned(&home), beat_time(&dir));
        assert_eq!(board.items[0].last_activity, None);
        let unwrapped = Item::unwrapped(seen(Some(7), "s-1", SessionStatus::Idle));
        assert_eq!(unwrapped.last_activity, None);
    }

    #[test]
    fn board_read_item_never_serialises_last_activity() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        let dir = booted(&home, "builder", &own_snapshot());
        let board = read(&scanned(&home), beat_time(&dir));
        assert_eq!(board.items[0].last_activity, Some(logged_at()));
        assert_eq!(
            serde_json::to_string(&board.items[0]).expect("serialise"),
            r#"{"name":"builder","wrapped":true,"liveness":"live","status":"unknown","wheel":"driver","dialog_pending":false,"cli_version":"2.1.287","cli_verified":true}"#
        );
    }

    /// A live, a stale and a replayed instance: each reads the same through `read_one` then
    /// `relive` as through `read`, and `relive` writes no line.
    #[test]
    fn board_read_one_then_relive_matches_the_read() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        let live = booted(&home, "builder", &own_snapshot());
        let replayed = booted(&home, "tester", &own_snapshot());
        let path = replayed.join("snapshot.json");
        let written = fs::read_to_string(&path).expect("snapshot");
        fs::write(&path, &written[..written.len() / 2]).expect("cut");
        let scan = scanned(&home);
        let at = beat_time(&live).max(beat_time(&replayed));
        for now in [at, at + Duration::from_secs(6)] {
            let (whole, whole_lines) = capture(|| read(&scan, now));
            let (reads, read_lines) = capture(|| {
                scan.instances()
                    .iter()
                    .map(|(n, dir)| (read_one(n, dir, at), dir.clone()))
                    .collect::<Vec<_>>()
            });
            assert_eq!(
                whole_lines, read_lines,
                "the replay's one line, as read writes it"
            );
            let (relived, relive_lines) = capture(|| {
                reads
                    .iter()
                    .map(|(read, dir)| relive(read, dir, now))
                    .collect::<Vec<_>>()
            });
            assert_eq!(relive_lines, Vec::<Value>::new());
            let assembled = assemble(reads.iter().map(|(read, _)| read).zip(relived));
            assert_eq!(assembled, whole);
        }
        let stale = read(&scan, at + Duration::from_secs(6));
        assert_eq!(
            stale
                .items
                .iter()
                .map(|item| (item.name.as_str(), item.liveness))
                .collect::<Vec<_>>(),
            [("builder", RowLiveness::Stale)]
        );
    }
    #[test]
    fn board_read_words_are_their_serde_values() {
        for (word, text) in [(RowLiveness::Live, "live"), (RowLiveness::Stale, "stale")] {
            assert_eq!(word.as_str(), text);
            assert_eq!(serde_json::to_value(word).expect("serialise"), json!(text));
        }
        for (word, text) in [
            (SessionStatus::Idle, "idle"),
            (SessionStatus::Busy, "busy"),
            (SessionStatus::Unknown, "unknown"),
        ] {
            assert_eq!(word.as_str(), text);
            assert_eq!(serde_json::to_value(word).expect("serialise"), json!(text));
        }
    }

    fn seen(pid: Option<u32>, session_id: &str, status: SessionStatus) -> Observation {
        Observation {
            pid,
            session_id: session_id.to_owned(),
            status,
        }
    }

    /// `builder` booted with this process as its child and session id `s-1`.
    fn joinable(tmp: &tempfile::TempDir) -> (Board, SystemTime) {
        let home = home(tmp);
        let mut snapshot = own_snapshot();
        snapshot.agent_session_id = Some("s-1".to_owned());
        let dir = booted(&home, "builder", &snapshot);
        let at = beat_time(&dir);
        (read(&scanned(&home), at), at)
    }

    fn statuses(board: &Board) -> Vec<(&str, bool, &str)> {
        board
            .items
            .iter()
            .map(|i| (i.name.as_str(), i.wrapped, i.status.as_str()))
            .collect()
    }

    #[test]
    fn board_read_takes_the_join_keys_from_the_snapshot() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (board, _) = joinable(&tmp);
        assert_eq!(
            board.items[0].join,
            JoinKeys {
                child_pid: Some(std::process::id()),
                agent_session_id: Some("s-1".to_owned()),
            }
        );
    }

    #[test]
    fn board_join_by_child_pid_sets_the_status() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (mut board, _) = joinable(&tmp);
        join(
            &mut board,
            vec![seen(
                Some(std::process::id()),
                "s-other",
                SessionStatus::Busy,
            )],
        );
        assert_eq!(statuses(&board), [("builder", true, "busy")]);
    }

    #[test]
    fn board_join_by_session_id_sets_the_status() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (mut board, _) = joinable(&tmp);
        join(&mut board, vec![seen(None, "s-1", SessionStatus::Idle)]);
        assert_eq!(statuses(&board), [("builder", true, "idle")]);
    }

    /// A row matching neither key is an unwrapped row; the wrapped row stays `unknown`. Unwrapped
    /// rows sort by name, after every wrapped row.
    #[test]
    fn board_join_of_a_row_matching_neither_key_is_an_unwrapped_row() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (mut board, _) = joinable(&tmp);
        join(
            &mut board,
            vec![
                seen(Some(1), "s-zz", SessionStatus::Busy),
                seen(None, "s-aa", SessionStatus::Unknown),
            ],
        );
        assert_eq!(
            statuses(&board),
            [
                ("builder", true, "unknown"),
                ("s-aa", false, "unknown"),
                ("s-zz", false, "busy"),
            ]
        );
    }

    #[test]
    fn board_join_of_one_row_matching_both_keys_is_one_join_and_no_unwrapped_row() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (mut board, _) = joinable(&tmp);
        join(
            &mut board,
            vec![seen(Some(std::process::id()), "s-1", SessionStatus::Idle)],
        );
        assert_eq!(statuses(&board), [("builder", true, "idle")]);
    }

    #[test]
    fn board_join_of_a_stale_row_keeps_it_stale() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        let mut snapshot = own_snapshot();
        snapshot.agent_session_id = Some("s-1".to_owned());
        let dir = booted(&home, "builder", &snapshot);
        let mut board = read(&scanned(&home), beat_time(&dir) + Duration::from_secs(6));
        join(&mut board, vec![seen(None, "s-1", SessionStatus::Busy)]);
        assert_eq!(board.items.len(), 1);
        assert_eq!(board.items[0].liveness, RowLiveness::Stale);
        assert_eq!(board.items[0].status, SessionStatus::Busy);
    }

    /// A gone instance has no row to join, so its session lists as unwrapped: no row is brought
    /// back.
    #[test]
    fn board_join_never_brings_back_a_gone_instance() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        let mut snapshot = own_snapshot();
        snapshot.agent_session_id = Some("s-1".to_owned());
        snapshot.started_at = "2001-01-01T00:00:00.000Z".to_owned();
        let dir = booted(&home, "builder", &snapshot);
        let mut board = read(&scanned(&home), beat_time(&dir));
        join(&mut board, vec![seen(None, "s-1", SessionStatus::Idle)]);
        assert_eq!(statuses(&board), [("s-1", false, "idle")]);
    }

    #[test]
    fn board_unwrapped_item_serialises_to_the_contract_literal() {
        let item = Item::unwrapped(seen(Some(4242), "0b7c9f4e-1d2a", SessionStatus::Busy));
        assert_eq!(
            serde_json::to_string(&item).expect("serialise"),
            r#"{"name":"0b7c9f4e-1d2a","wrapped":false,"liveness":"live","status":"busy","dialog_pending":false}"#
        );
        assert_eq!(item.join, JoinKeys::default());
    }

    fn log_len(dir: &Path) -> u64 {
        fs::metadata(dir.join(EVENTS)).expect("log").len()
    }

    fn log_ino(dir: &Path) -> u64 {
        fs::metadata(dir.join(EVENTS)).expect("log").ino()
    }

    fn wheel_line(at: DateTime<Utc>, cause: &str) -> EventLine {
        EventLine::new(
            &name("builder"),
            EventKind::Wheel,
            Source::Wrapper,
            json!({"holder": "human", "cause": cause}),
            at,
        )
    }

    /// Only the wrapper's `child-exited` record after the newest `session-start` reads as exited; a
    /// `session-end` alone (a host shutdown's shape) never does.
    #[rstest::rstest]
    #[case::a_session_end_alone(&["session-start", "session-end"], false)]
    #[case::an_exit_after_the_start(&["session-start", "child-exited"], true)]
    #[case::a_later_start(&["session-start", "child-exited", "session-start"], false)]
    #[case::no_start_and_an_exit(&["child-exited"], true)]
    #[case::the_exit_shape(&["session-start", "session-end", "child-exited"], true)]
    #[case::the_shutdown_shape(&["session-start", "prompt-submitted", "session-end"], false)]
    #[case::no_line(&[], false)]
    fn log_pass_reads_a_child_exit_after_the_newest_start(
        #[case] kinds: &[&str],
        #[case] exited: bool,
    ) {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        let dir = instance(&home, "builder");
        let data = |kind: EventKind| match kind {
            EventKind::SessionStart => json!({"cause": "startup", "agent_session_id": "s-1"}),
            EventKind::PromptSubmitted => json!({"text": "hi", "origin": "human"}),
            _ => json!({}),
        };
        let lines: Vec<(EventKind, Value)> = kinds
            .iter()
            .map(|word| {
                let kind = EventKind::from_name(word).expect("a kind");
                (kind, data(kind))
            })
            .collect();
        log(&dir, &lines);
        assert_eq!(log_pass(&dir, 0, None).exited, exited, "{kinds:?}");
    }

    #[test]
    fn log_pass_from_a_kept_offset_reads_only_the_grown_line() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        let dir = instance(&home, "builder");
        write_snapshot(&dir, &own_snapshot()).expect("snapshot");
        touch_heartbeat(&dir).expect("beat");
        let wide = "x".repeat(1_000_000);
        start_log(&dir);
        while log_len(&dir) <= 30_000_000 {
            append_event(&dir, &wheel_line(logged_at(), &wide)).expect("append");
        }
        let now = beat_time(&dir);
        let first = read_one(&name("builder"), &dir, now);
        assert_eq!(first.log_bytes_read(), log_len(&dir));
        let before = log_len(&dir);
        let grown_at = logged_at() + chrono::Duration::seconds(5);
        append_event(&dir, &wheel_line(grown_at, "human-input")).expect("append");
        let line = log_len(&dir) - before;
        let second = first.read_on(&dir, now, log_len(&dir), log_ino(&dir));
        assert_eq!(second.log_bytes_read(), line);
        assert_eq!(second.last_activity, Some(grown_at));
        assert_eq!(second.skipped, first.skipped);
        assert_eq!(
            second.item().map(|item| item.liveness),
            Some(RowLiveness::Live)
        );
    }

    #[test]
    fn log_pass_of_a_replaced_log_reads_it_whole() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        let dir = booted(&home, "builder", &own_snapshot());
        let now = beat_time(&dir);
        let first = read_one(&name("builder"), &dir, now);
        let other = instance(&home, "other");
        let replaced_at = logged_at() + chrono::Duration::seconds(9);
        for at in [logged_at(), replaced_at] {
            append_event(&other, &wheel_line(at, "human-input")).expect("append");
        }
        fs::rename(other.join(EVENTS), dir.join(EVENTS)).expect("replaced");
        let second = first.read_on(&dir, now, log_len(&dir), log_ino(&dir));
        assert_eq!(second.log_bytes_read(), log_len(&dir));
        assert_eq!(second.last_activity, Some(replaced_at));
        let shrunk = second.read_on(&dir, now, 1, log_ino(&dir));
        assert_eq!(shrunk.log_bytes_read(), log_len(&dir));
    }

    fn set_beat(dir: &Path, at: SystemTime) {
        fs::File::options()
            .write(true)
            .open(dir.join("heartbeat"))
            .and_then(|file| file.set_modified(at))
            .expect("beat set");
    }

    #[test]
    fn gone_instances_lists_each_scanned_instance_with_no_row() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let home = home(&tmp);
        booted(&home, "alive", &own_snapshot());
        let stale = booted(&home, "stale", &own_snapshot());
        let now = SystemTime::now();
        set_beat(&stale, now - Duration::from_secs(10));
        let mut gone = own_snapshot();
        gone.started_at = "2001-01-01T00:00:00.000Z".to_owned();
        gone.cli_version = Some("2.1.332".to_owned());
        let start = (
            EventKind::SessionStart,
            json!({"cause": "startup", "agent_session_id": "s-1"}),
        );
        let exited = booted(&home, "exited", &gone);
        log(
            &exited,
            &[
                start.clone(),
                (EventKind::SessionEnd, json!({})),
                (EventKind::ChildExited, json!({})),
            ],
        );
        set_beat(&exited, SystemTime::UNIX_EPOCH + Duration::from_secs(1_000));
        let open = booted(&home, "open", &gone);
        log(&open, std::slice::from_ref(&start));
        let scan = scanned(&home);
        let reads: Vec<InstanceRead> = scan
            .instances()
            .iter()
            .map(|(name, dir)| read_one(name, dir, now))
            .collect();
        let boot = now - Duration::from_secs(3_600);
        let listed = gone_instances(
            reads
                .iter()
                .zip(scan.instances().iter().map(|(_, dir)| dir.as_path())),
            now,
            boot,
        );
        let flags: Vec<(&str, bool, bool)> = listed
            .iter()
            .map(|gone| (gone.name.as_ref(), gone.beat_before, gone.exited))
            .collect();
        assert_eq!(flags, [("exited", true, true), ("open", false, false)]);
        assert_eq!(listed[0].dir, exited);
        assert_eq!(listed[0].cli_version.as_deref(), Some("2.1.332"));
        assert_eq!(listed[0].last_activity, Some(logged_at()));
        assert_eq!(listed[1].cwd.as_deref(), Some("/work/secret-cwd"));
    }
}
