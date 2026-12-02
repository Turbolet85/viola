//! The standing live rig: one start of a child (`claude`, `viola run … -- claude`, or the fake
//! agent) on a pty the rig owns, read through its own screen model into closed words, its keys
//! only those granted, its frames kept locally, its isolation and its processes its own.
//!
//! A start's order: `ci` (live) → the cap (`spent` · `cap`) → the CLI version by path → a
//! contained start's sandbox probe (`sandbox`) → the token window → `leftover` (an earlier rig's orphans) → the ledger line → the scratch root and the
//! credentials copy → the spawn → the arm → the stop → the teardown (census, credentials, root) →
//! the user config read again → the summary. Every refusal before the ledger line is uncounted.
//! `MB` wraps the fake agent with `viola run` and starts a print-mode `claude` as `viola mcp`'s
//! MCP client: one `wait` call, read from its stream-json into closed words by [`mcpcall`].
//! `KR` runs a plain `claude` whose own pty the rig resizes `KR_ROUNDS` times, one `x` and one DEL
//! typed after each resize, no send: whether each key is kept is read from the box row's cell
//! attributes against a no-resize control's, never its text.

pub mod capture;
pub mod isolate;
pub mod keys;
pub mod ledger;
pub mod mcpcall;
pub mod procs;
pub mod screen;
pub mod wake;

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{Read as _, Seek as _, SeekFrom, Write};
use std::os::unix::ffi::OsStrExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::time::{Duration, Instant};

use serde_json::Value;
use viola_agent_claude::hook::typed_text;
use viola_agent_claude::ledger::{LedgerRow, counts};
use viola_agent_claude::screen::{BOX_LITERAL_IDS, RowFamily, SIGNATURES};
use viola_pty::{PortablePty, Pty as _, Size, SpawnSpec};
use viola_state::pin::content_key;

use isolate::Scratch;
use keys::{Grant, Key, Keys};
use ledger::{Frames, Ledger};
use procs::Scope;
use screen::{Model, Reading};

/// How long a frame must show no new byte before it is read.
const QUIET: Duration = Duration::from_millis(400);
/// The stop presses Ctrl-C this often, and kills the group after `STOP_KILL_AFTER`.
const STOP_PRESS: Duration = Duration::from_millis(500);
const STOP_KILL_AFTER: Duration = Duration::from_secs(10);
/// The wrapped instance R2 starts.
const R2_NAME: &str = "rig-r2";
/// R2's three texts: leading spaces; trailing spaces then a TAB; an inner run and an inner LF.
const R2_TEXTS: [&str; 3] = [
    "   Reply with the single word ok.",
    "Reply with the single word ok.   \t",
    "Reply with   the single word ok.\nNothing else.",
];
const SEND_BOUND: Duration = Duration::from_secs(90);
const SUBMIT_BOUND: Duration = Duration::from_secs(20);
const TURN_BOUND: Duration = Duration::from_secs(180);
/// The wrapped instance `TS`'s step 2 starts.
const S1_NAME: &str = "rig-s1";
/// The wrapped instance `CX` starts, and the one text it sends.
const CX_NAME: &str = "rig-cx";
const CX_TEXT: &str = "/context";
/// The wrapped instance `AV` starts.
const AV_NAME: &str = "rig-av";

const MB_NAME: &str = "rig-mb";
/// The `SF` arm's wrapped instance.
const SF_NAME: &str = "sf-probe";
/// How long `SF` waits past its send for the turn's end: the CLI's retries on a lost connection
/// (one to three minutes expected on 2.1.328, read statically, never measured) with room.
const SF_TURN_BOUND: Duration = Duration::from_secs(480);
/// How long `SF` waits past the turn's end for the capture hook's line.
const SF_CAPTURE_BOUND: Duration = Duration::from_secs(10);
/// The opening of the CLI's local-command stdout tag in a session transcript.
const STDOUT_TAG: &[u8] = b"<local-command-stdout>";
/// The needle `VH` reads around its start: verify's echo probe's absent server name.
const PROBE_NEEDLE: &str = "viola-probe-absent";
/// The relied rows of verify's floor: every relied row but `trust-record`, `browser-tools-prompt`,
/// `local-command-echo` and `local-command-context`, the last two needing a readable transcript a
/// floor read does not assume; `stop-session-crons` reads the same Stop capture `stop-message` does.
const FLOOR_ROWS: [&str; 25] = [
    "shim-resolution",
    "spine-hooks",
    "session-start-fields",
    "prompt-verbatim",
    "stop-message",
    "largest-hook-payload",
    "modal-signature",
    "input-box-signature",
    "quiet-period",
    "confirm-window",
    "question-answer",
    "plan-approve-revise",
    "question-notes",
    "dialog-concurrency",
    "long-paste-wrapper",
    "tag-escaping",
    "local-command-clear",
    "paste-newline",
    "resume-session",
    "agents-join",
    "local-command-compact",
    "stop-session-crons",
    "permission-request-question",
    "identity-floor",
    "cross-session-prefix",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arm {
    /// The trust dialog read and passed by the granted keys, then `x` and DEL in the box.
    R1,
    /// `viola run` wrapping the child, three sends read back from `prompt-submitted`; no key.
    R2,
    /// The child held until it exits or the stop comes (the exit-path rehearsals).
    Hold,
    /// Wrapped, two sends asking for a scheduled wake; `turn-ended`'s `scheduled_wakes` read.
    R3B,
    /// Wrapped, one send asking for a short wake, then standing until it fires; no key.
    R3,
    /// Unwrapped in a cwd whose `CLAUDE.md` imports a file outside it; stopped with no key.
    IM,
    /// `viola verify` over the child under the start's own viola home, held to its exit; no key.
    V,
    /// `V` with the browser-tools key left out of the seed, so the CLI's prompt can stand; the
    /// stop the no-key group kill, `cache-a` read at verify's end.
    VP,
    /// `V`'s seed with the browser-tools key off: `VP`'s control, its stop the no-key group kill.
    VK,
    /// Unwrapped at verify's 80×24 under the verify arm's seed: its first frame read into verify's
    /// first-screen word and facts; stopped with no key.
    VC,
    /// Step 1 `viola verify` in the trusted git cwd; on a fully verified stamp step 2 `viola run`
    /// in a fresh untrusted folder, its first frame, the start's trust word and the config's entries
    /// read; no key, the stop Ctrl-C only with the box read.
    TS,
    /// A plain child in a fresh untrusted folder of `TS`'s shape: its first frame read; stopped
    /// with no key.
    TC,
    /// `V` whose record is kept, byte for byte, beside its frames before the teardown.
    VR,
    /// One print-mode child, no pty, whose one MCP server is `viola-mcp-tap record` in front of
    /// `viola mcp`; the tap's `fixture` verb writes the exchange into the kept record.
    MT,
    /// `viola verify` of a given viola home under the user's own home and Claude config, from the
    /// rig's current directory; no credentials read, the user config read by key names alone.
    VH,
    /// Wrapped, one send of `/context`; its `prompt-submitted` and transcript tag read; no key.
    CX,
    /// Wrapped inside a network-closed `bwrap` sandbox (every live start; a rehearsal under
    /// `--contain`), one send of a compiled prompt: the StopFailure turn end, its cause and the
    /// rig's capture read, then the box row's cell attributes around one `x` and one DEL.
    SF,
    /// Unwrapped, no send: the fresh box's drawn hint cells read, then one `x` and one DEL.
    HB,
    /// Unwrapped, no send: a no-resize control `x` and DEL, then `KR_ROUNDS` rounds each resizing
    /// the rig's own pty and typing one `x` a set delay after it, kept or lost read from the box
    /// row's cell attributes, and one DEL.
    KR,
    /// Wrapped, the scratch home's `config.json` keyed `verify_new_cli: true` and no stamp; the
    /// start's own verify, then the session; no send, no key; the stop TERM.
    AV,
    /// Wrapped over the fake agent, then a print-mode child whose one MCP server is `viola mcp` on
    /// the scratch home: one `wait` read from its stream-json; no key, no dialog.
    MB,
}

impl Arm {
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "r1" => Some(Self::R1),
            "r2" => Some(Self::R2),
            "hold" => Some(Self::Hold),
            "r3b" => Some(Self::R3B),
            "r3" => Some(Self::R3),
            "im" => Some(Self::IM),
            "v" => Some(Self::V),
            "vp" => Some(Self::VP),
            "vk" => Some(Self::VK),
            "vc" => Some(Self::VC),
            "ts" => Some(Self::TS),
            "tc" => Some(Self::TC),
            "vr" => Some(Self::VR),
            "mt" => Some(Self::MT),
            "vh" => Some(Self::VH),
            "cx" => Some(Self::CX),
            "sf" => Some(Self::SF),
            "hb" => Some(Self::HB),
            "kr" => Some(Self::KR),
            "av" => Some(Self::AV),
            "mb" => Some(Self::MB),
            _ => None,
        }
    }

    /// A live label's arm: `R1` / `R1-2`, `R2` / `R2-2`, `R3B` / `R3B-2`, `R3` / `R3-2` / `R3-326`
    /// / `R3D`, `IM` / `IM-2`, `S0` / `S0-2`, `S0R` with its two spares `S0R-2` / `S0R-3`, `S0B`
    /// with its spare `S0B-2`, `S0C` alone (no spare), `S1` with its spare `S1-2`, `S2` alone,
    /// `BP` with its spare `BP-2`, `BK` alone, the recording `R4` with its spare `R4-2`, and the
    /// MCP re-record `R4M` alone, the real-home verify `L1` with its spare `L1-2`, the
    /// `/context` reading `L2` alone, the contained StopFailure reading `SF` with its spare
    /// `SF-2`, the context stamp `CS` with its spare `CS-2` and the context send `CC` with its
    /// spare `CC-2`, the wake stamp `WS` alone, the fresh-box hint reading `HB` with its spare
    /// `HB-2`, the fired wake under the kept stamp `R3W`, its third base start `R3WB` and its spare
    /// `R3W-2`, and the
    /// permission-question recording `PQ` with its spare `PQ-2`, the floor recording `HF` with its
    /// spare `HF-2` and its conditional second base start `HG`, the cross-session recording `XS`
    /// with its second base start `XS-2`, the start's own verify `AV` with its spare `AV-2`, and the
    /// MCP client's bound, the long calls `MB` and `MB8` and the cut call `MC`, each with its spare
    /// (`MB-2`, `MB8-2`, `MC-2`), and the key after a resize, `KR` and `KR8`, each with its spare
    /// (`KR-2`, `KR8-2`).
    pub fn of_label(label: &str) -> Option<Self> {
        match label {
            "R1" | "R1-2" => Some(Self::R1),
            "R2" | "R2-2" => Some(Self::R2),
            "R3B" | "R3B-2" => Some(Self::R3B),
            "R3" | "R3-2" | "R3-326" | "R3D" | "R3W" | "R3WB" | "R3W-2" => Some(Self::R3),
            "IM" | "IM-2" => Some(Self::IM),
            "S0" | "S0-2" | "S0R" | "S0R-2" | "S0R-3" | "S0B" | "S0B-2" | "CS" | "CS-2" | "WS" => {
                Some(Self::V)
            }
            "S0C" => Some(Self::VC),
            "S1" | "S1-2" => Some(Self::TS),
            "S2" => Some(Self::TC),
            "BP" | "BP-2" => Some(Self::VP),
            "BK" => Some(Self::VK),
            "R4" | "R4-2" | "PQ" | "PQ-2" | "HF" | "HF-2" | "HG" | "XS" | "XS-2" => Some(Self::VR),
            "R4M" => Some(Self::MT),
            "L1" | "L1-2" => Some(Self::VH),
            "L2" | "CC" | "CC-2" => Some(Self::CX),
            "SF" | "SF-2" => Some(Self::SF),
            "HB" | "HB-2" => Some(Self::HB),
            "KR" | "KR-2" | "KR8" | "KR8-2" => Some(Self::KR),
            "AV" | "AV-2" => Some(Self::AV),
            "MB" | "MB-2" | "MB8" | "MB8-2" | "MC" | "MC-2" => Some(Self::MB),
            _ => None,
        }
    }

    /// The words `viola run` takes before `--` for a start of this arm, the rehearsal's and the
    /// live start's alike: the model pair for every arm `run_child` wraps, none for `MB` (its
    /// wrapped child is the fake agent) and every unwrapped arm.
    pub fn run_pair(self) -> Vec<String> {
        if self.wrapped().is_some() && self != Self::MB {
            vec!["--model".to_owned(), RUN_MODEL.to_owned()]
        } else {
            Vec::new()
        }
    }

    /// Whether the start makes a viola home of its own: every wrapped arm, the verify arms, and
    /// `MT`, whose `viola mcp` takes it.
    pub fn has_vhome(self) -> bool {
        self.wrapped().is_some() || self.verifies() || matches!(self, Self::TS | Self::MT)
    }

    /// The `viola verify` arms: `V`, its two browser-tools twins and its recording `VR`.
    const fn verifies(self) -> bool {
        matches!(self, Self::V | Self::VP | Self::VK | Self::VR)
    }

    /// Whether the seed holds the browser-tools key: every marker-seeded arm but `VP`.
    fn browser_tools_seed(self) -> bool {
        self != Self::VP
    }

    const fn word(self) -> &'static str {
        match self {
            Self::R1 => "r1",
            Self::R2 => "r2",
            Self::Hold => "hold",
            Self::R3B => "r3b",
            Self::R3 => "r3",
            Self::IM => "im",
            Self::V => "v",
            Self::VP => "vp",
            Self::VK => "vk",
            Self::VC => "vc",
            Self::TS => "ts",
            Self::TC => "tc",
            Self::VR => "vr",
            Self::MT => "mt",
            Self::VH => "vh",
            Self::CX => "cx",
            Self::SF => "sf",
            Self::HB => "hb",
            Self::KR => "kr",
            Self::AV => "av",
            Self::MB => "mb",
        }
    }

    /// Whether the start's cwd is made a git root, as the verify arm's: `AV`'s start runs verify
    /// there.
    fn verify_seed(self) -> bool {
        self.verifies() || matches!(self, Self::VC | Self::TS | Self::MT | Self::AV)
    }

    /// Whether the private config takes the used-config markers and the browser-tools key.
    fn marker_seed(self) -> bool {
        self.verifies()
            || matches!(
                self,
                Self::VC
                    | Self::TS
                    | Self::TC
                    | Self::CX
                    | Self::SF
                    | Self::HB
                    | Self::KR
                    | Self::AV
            )
    }

    /// Whether the private config takes another folder's sentinel entry.
    fn sentinel_seed(self) -> bool {
        matches!(self, Self::TS | Self::TC)
    }

    /// The wrapped instance's name, for an arm that starts `viola run`.
    pub const fn wrapped(self) -> Option<&'static str> {
        match self {
            Self::R2 => Some(R2_NAME),
            Self::R3B | Self::R3 => Some(wake::WAKE_NAME),
            Self::CX => Some(CX_NAME),
            Self::SF => Some(SF_NAME),
            Self::AV => Some(AV_NAME),
            Self::MB => Some(MB_NAME),
            Self::R1
            | Self::Hold
            | Self::IM
            | Self::V
            | Self::VP
            | Self::VK
            | Self::VC
            | Self::TS
            | Self::TC
            | Self::VR
            | Self::MT
            | Self::VH
            | Self::HB
            | Self::KR => None,
        }
    }

    /// Whether the start's cwd is trusted in its private config.
    const fn trusted(self) -> bool {
        matches!(
            self,
            Self::R2
                | Self::R3B
                | Self::R3
                | Self::IM
                | Self::V
                | Self::VP
                | Self::VK
                | Self::VC
                | Self::TS
                | Self::VR
                | Self::CX
                | Self::SF
                | Self::HB
                | Self::KR
                | Self::AV
                | Self::MB
        )
    }

    /// The child's pty: verify's own 80×24 for `VC`, the rig's size for every other arm.
    fn pty_size(self) -> Size {
        if self == Self::VC {
            Size::DEFAULT
        } else {
            Size {
                cols: screen::COLS,
                rows: screen::ROWS,
            }
        }
    }
}

/// The kept-stamp shape, by label, with the file under the out dir it carries: `CS`, `WS`, `PQ`,
/// `HF` (its spare `HF-2` the same file), `HG`, `XS` and `XS-2` (each a file of its own) keep their verify's stamp (`CS` also reads its config's top level); `CC` seeds `CS`'s kept stamp and
/// sends a prompt, then `/context`, then reads the hint; `R3W` (and `R3WB`) seeds `WS`'s and reads
/// its fired wake.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StampShape {
    Keep(&'static str),
    Seed(&'static str),
}

impl StampShape {
    /// The shape a label takes: the live labels and their spares, and the rehearsal labels.
    fn of(label: &str) -> Option<Self> {
        match label {
            "CS" | "CS-2" | REHEARSE_CS => Some(Self::Keep(CONTEXT_STAMP)),
            "CC" | "CC-2" | REHEARSE_CC => Some(Self::Seed(CONTEXT_STAMP)),
            "WS" | REHEARSE_WS => Some(Self::Keep(WAKE_STAMP)),
            "PQ" | "PQ-2" => Some(Self::Keep(QUESTION_STAMP)),
            "HF" | "HF-2" => Some(Self::Keep(FLOOR_STAMP)),
            "HG" => Some(Self::Keep(FLOOR_STAMP_2)),
            "XS" => Some(Self::Keep(CROSS_STAMP)),
            "XS-2" => Some(Self::Keep(CROSS_STAMP_2)),
            "R3W" | "R3WB" | "R3W-2" | REHEARSE_R3W => Some(Self::Seed(WAKE_STAMP)),
            _ => None,
        }
    }

    /// The file a label's start keeps its stamp in.
    fn keeps(label: &str) -> Option<&'static str> {
        match Self::of(label) {
            Some(Self::Keep(file)) => Some(file),
            _ => None,
        }
    }

    /// The file a label's start seeds its viola home's stamp from.
    fn seeds(label: &str) -> Option<&'static str> {
        match Self::of(label) {
            Some(Self::Seed(file)) => Some(file),
            _ => None,
        }
    }
}

/// Whether a label's start seeds a kept stamp: `CC`, `R3W` and `R3WB`.
pub(super) fn seeds_stamp(label: &str) -> bool {
    StampShape::seeds(label).is_some()
}

/// The model a wrapped arm's `viola run` is handed before `--`.
const RUN_MODEL: &str = "haiku";

/// The labels a `cs`, `cc`, `ws` and `r3w` rehearsal take.
pub const REHEARSE_CS: &str = "rehearse-CS";
pub const REHEARSE_CC: &str = "rehearse-CC";
pub const REHEARSE_WS: &str = "rehearse-WS";
pub const REHEARSE_R3W: &str = "rehearse-R3W";
/// The labels an `mb` and an `mc` rehearsal take: `MB`'s long shape and `MC`'s cut shape.
pub const REHEARSE_MB: &str = "rehearse-MB";
pub const REHEARSE_MC: &str = "rehearse-MC";
/// The file `CS` keeps its stamp in, under the out dir, and `CC` seeds from.
const CONTEXT_STAMP: &str = "context-stamp.json";
/// The file `WS` keeps its stamp in, under the out dir, and `R3W` seeds from.
const WAKE_STAMP: &str = "wake-stamp.json";
/// The file `PQ` keeps its stamp in, under the out dir.
const QUESTION_STAMP: &str = "question-stamp.json";
/// The file `HF` (and its spare `HF-2`) keeps its stamp in, under the out dir.
const FLOOR_STAMP: &str = "floor-stamp.json";
/// The file `HG`, the floor's second base start, keeps its stamp in, under the out dir.
const FLOOR_STAMP_2: &str = "floor-stamp-2.json";
/// The file `XS` keeps its stamp in, under the out dir.
const CROSS_STAMP: &str = "cross-stamp.json";
/// The file `XS-2`, `XS`'s second base start, keeps its stamp in: never `XS`'s file.
const CROSS_STAMP_2: &str = "cross-stamp-2.json";

/// One start, as the entry parsed it.
#[derive(Debug, Clone)]
pub struct Plan {
    pub label: String,
    pub arm: Arm,
    pub live: bool,
    /// R1 / hold: the child itself. R2: the child `viola run` wraps.
    pub program: PathBuf,
    /// The child's arguments; `{cwd}` stands for the start's scratch cwd.
    pub child_args: Vec<String>,
    /// `TS`'s step 2 only: arguments after `child_args` for the wrapped child.
    pub run_args: Vec<String>,
    /// The words `viola run` takes before `--` (`Arm::run_pair`), for every arm `run_child` wraps.
    pub run_pair: Vec<String>,
    pub viola: Option<PathBuf>,
    /// `MT`: the `viola-mcp-tap` its MCP server runs.
    pub tap: Option<PathBuf>,
    /// The stamped CLI's install dir (live): its `claude` is read by path, and it leads `PATH`.
    pub cli_dir: Option<PathBuf>,
    pub cli_version: Option<String>,
    pub grant: Grant,
    pub ledger: Option<PathBuf>,
    pub cap: Option<usize>,
    pub spare: usize,
    pub credentials: PathBuf,
    pub user_config: PathBuf,
    pub scratch_base: PathBuf,
    pub out: PathBuf,
    pub deadline: Duration,
    pub settle: Duration,
    /// R3: the wake form its one send asks for.
    pub wake: wake::Wake,
    /// R3: how long the start stands after send 1 for the wake to fire.
    pub stand: Duration,
    /// The rig's own binary, which a wake start's capture hook runs.
    pub rig: Option<PathBuf>,
    /// `VH`: the viola home verify stamps, given whole, never a scratch one.
    pub target_home: Option<PathBuf>,
    /// `VH`: the Claude dir whose `settings*.json` are read by key names.
    pub claude_dir: Option<PathBuf>,
    /// `VH`: verify's cwd, the rig's current directory, a git root.
    pub cwd: Option<PathBuf>,
    /// `SF`: the child runs inside the network-closed sandbox (every live start).
    pub contain: bool,
    /// `MB`: the fake agent its `viola run` wraps (a live start requires it).
    pub fake: Option<PathBuf>,
    /// `KR`: the quiet its after-key settles wait for (`--quiet-ms`, rehearse only).
    pub quiet: Duration,
    /// `KR`: the rehearse-only DEL stand-in (`--kr-del-seam`); never on a live start.
    pub kr_seam: Option<KrSeam>,
}

/// The summary, `key: word` pairs in the order they were read.
#[derive(Default)]
struct Summary(Vec<(String, String)>);

impl Summary {
    fn put(&mut self, key: &str, value: impl Into<String>) {
        let value = value.into();
        match self.0.iter_mut().find(|(k, _)| k == key) {
            Some((_, v)) => *v = value,
            None => self.0.push((key.to_owned(), value)),
        }
    }

    fn get(&self, key: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }
}

/// A refusal before the ledger line: printed, uncounted, exit 3.
fn refused(word: &str) -> u8 {
    ledger::print_summary(&[("refused".to_owned(), word.to_owned())]);
    3
}

/// Runs one start and returns the rig's exit code: 0 a whole start, 1 a start that read red
/// somewhere, 3 a refusal before the ledger line.
pub fn start(plan: &Plan) -> u8 {
    procs::install_stop_handlers();
    if plan.live && std::env::var_os("CI").is_some() {
        return refused("ci");
    }
    if let Some(file) = StampShape::seeds(&plan.label)
        && !fs::symlink_metadata(plan.out.join(file)).is_ok_and(|m| m.is_file())
    {
        return refused("stamp");
    }
    if plan.arm == Arm::MB && plan.live && !plan.fake.as_deref().is_some_and(Path::is_file) {
        return refused("fake");
    }
    let ledger = plan.ledger.clone().map(Ledger::new);
    if let (Some(ledger), Some(cap)) = (&ledger, plan.cap)
        && let Err(word) = ledger::admit(&ledger.starts(), &plan.label, cap, plan.spare)
    {
        return refused(word);
    }
    let mut summary = Summary::default();
    summary.put("label", plan.label.clone());
    summary.put("arm", plan.arm.word());
    if let Some(want) = &plan.cli_version {
        let Some(dir) = &plan.cli_dir else {
            return refused("version");
        };
        match cli_version(&dir.join("claude"), None)
            .as_deref()
            .and_then(version_token)
        {
            Some(read) if read == want => summary.put("cli", read),
            _ => return refused("version"),
        }
    }
    // A contained start makes its sandbox's probe first: refused, uncounted, before any read of
    // the credentials or the ledger line.
    let sandbox = if plan.arm == Arm::SF && plan.contain {
        match sandbox_probe(
            std::env::var_os("PATH").as_deref(),
            std::env::var_os("XDG_RUNTIME_DIR").as_deref(),
        ) {
            Ok(bwrap) => {
                summary.put("sandbox-probe", "own");
                Some(bwrap)
            }
            Err(_) => return refused("sandbox"),
        }
    } else {
        None
    };
    if plan.arm == Arm::VR
        && (isolate::names_home_component(&plan.scratch_base)
            || fs::canonicalize(&plan.scratch_base)
                .is_ok_and(|base| isolate::names_home_component(&base)))
    {
        return refused("record-home");
    }
    let real_home = plan.arm == Arm::VH;
    // `VH` reads no credentials and checks no token window: its child holds the user's own login
    // file, refreshed by the CLI as in any of the user's sessions, never a copy.
    let credentials = if real_home {
        summary.put("token-window", "not-read");
        Vec::new()
    } else {
        let Ok(credentials) = isolate::read_credentials(&plan.credentials) else {
            return refused("token-window");
        };
        if !isolate::token_window_open(&credentials, isolate::now_ms()) {
            return refused("token-window");
        }
        credentials
    };
    if real_home {
        if !plan.target_home.as_deref().is_some_and(Path::is_dir) {
            return refused("home");
        }
        if !plan.cwd.as_deref().is_some_and(|c| c.join(".git").exists()) {
            return refused("cwd");
        }
    }
    if !procs::census(Scope::Orphans).is_empty() {
        return refused("leftover");
    }
    // `VH` takes no whole-file stamp of the user config: its hash reads values, and only key
    // names are read there.
    let before = if real_home {
        None
    } else {
        isolate::stamp(&plan.user_config)
    };
    if let Some(ledger) = &ledger {
        match ledger.start(&plan.label) {
            Ok(ts) => summary.put("ledgered", ts),
            Err(_) => return refused("ledger"),
        }
    }
    let home_before = real_home.then(|| HomeNames::read(plan));
    if let Some(names) = &home_before {
        names.put_before(&mut summary);
    }
    let run = procs::run_id();
    procs::watchdog(plan.deadline);
    let mut needles = vec![plan.scratch_base.join(&run).as_os_str().as_bytes().to_vec()];
    let mut scratch = match Scratch::create(&plan.scratch_base, &run, plan.arm.has_vhome()) {
        Ok(scratch) => scratch,
        Err(_) => {
            summary.put("refused", "scratch");
            return finish(plan, ledger.as_ref(), summary, &before, None, &needles);
        }
    };
    // The path needle: the canonical scratch root, under which every path the child names lies.
    if let Ok(root) = fs::canonicalize(&scratch.root) {
        needles[0] = root.as_os_str().as_bytes().to_vec();
    }
    // The verify arm's cwd stands as a git root, seeded at its key (the cwd's canonical spelling):
    // Runs B to E read the repository key rule, Run F outside any repository the other. `VC`
    // takes the same seed, so its child meets what verify's children met.
    let rooted = !plan.arm.verify_seed() || scratch.make_git_root().is_ok();
    if plan.arm.verify_seed() {
        summary.put("git-root", scratch.git_root_word());
    }
    let placed = real_home
        || (scratch.place_credentials(&credentials).is_ok()
            && scratch.seed_config(plan.arm.trusted()).is_ok());
    drop(credentials);
    // The verify arm's private config takes a used config's markers and the browser-tools key
    // (`claudeInChromeDefaultEnabled` off, so no browser-tools prompt is raised), at the version
    // the child program answers by path; every other arm keeps meeting its first-run screens.
    let marked = !plan.arm.marker_seed() || !placed || {
        let version = cli_version(&plan.program, Some(&scratch.root))
            .as_deref()
            .and_then(version_token)
            .map(str::to_owned);
        let written = version.as_deref().is_some_and(|v| {
            scratch
                .seed_used_markers(v, plan.arm.browser_tools_seed())
                .is_ok()
        });
        summary.put(
            "seed-markers",
            scratch.seed_markers_word(version.as_deref(), plan.arm.browser_tools_seed()),
        );
        written
    };
    let sentinel = (plan.arm.sentinel_seed() && placed && marked)
        .then(|| scratch.seed_sentinel().ok())
        .flatten();
    let seeded = rooted
        && marked
        && (!plan.arm.sentinel_seed() || sentinel.is_some())
        && match plan.arm {
            Arm::R3B | Arm::R3 => plan
                .rig
                .as_deref()
                .is_some_and(|rig| scratch.seed_capture(rig).is_ok()),
            Arm::IM => scratch.seed_imports().is_ok(),
            Arm::SF => plan
                .rig
                .as_deref()
                .is_some_and(|rig| scratch.seed_stop_failure_capture(rig).is_ok()),
            Arm::AV => scratch.key_verify_new_cli().is_ok(),
            Arm::R1
            | Arm::R2
            | Arm::Hold
            | Arm::V
            | Arm::VP
            | Arm::VK
            | Arm::VC
            | Arm::TS
            | Arm::TC
            | Arm::VR
            | Arm::MT
            | Arm::VH
            | Arm::CX
            | Arm::HB
            | Arm::KR
            | Arm::MB => true,
        };
    if !placed {
        summary.put("refused", "credentials");
    } else if !seeded {
        summary.put("refused", "seed");
    } else if let (Arm::TS, Some(sentinel)) = (plan.arm, &sentinel) {
        if let Some(id) = run_ts(plan, &run, &scratch, sentinel, &mut summary) {
            needles.push(id.into_bytes());
        }
    } else if let Some(id) = run_child(
        plan,
        &run,
        &scratch,
        sentinel.as_ref(),
        sandbox.as_deref(),
        &mut summary,
    ) {
        needles.push(id.into_bytes());
    }
    if matches!(plan.arm, Arm::VP | Arm::VK) {
        // Read at verify's end, before the teardown: whether the CLI's own extension cache stands
        // in the private config, by its key name alone.
        summary.put("cache-a", scratch.cache_word());
    }
    if let Some(file) = StampShape::keeps(&plan.label) {
        summary.put("kept-stamp", keep_stamp(&scratch, &plan.out, file));
        summary.put("config-top", config_top(&scratch.config));
    }
    if plan.arm == Arm::AV {
        // The start's own verify writes and removes a trust record inside its Run F, as `V`'s.
        summary.put(
            "record-left",
            scratch.record_left(&isolate::child_temp_root()),
        );
    }
    if plan.arm.verifies() || plan.arm == Arm::TS {
        // A failed verify's first screens, copied into the run's kept folder beside its frames
        // before the teardown removes the scratch; their content reaches no summary line.
        summary.put("kept", scratch.keep_first_screens(&plan.out.join(&run)));
        if plan.arm == Arm::VR {
            // The record kept whole, its bytes as the recorder wrote them, local and gitignored
            // with the frames; the landing copies it into the tree by hand.
            summary.put(
                "record",
                scratch.keep_record(&plan.out.join(&plan.label).join("record")),
            );
        }
        summary.put(
            "record-left",
            scratch.record_left(&isolate::child_temp_root()),
        );
    }
    if let Some(before) = &home_before {
        HomeNames::read(plan).put_after(before, plan, &mut summary);
    }
    let teardown = scratch.teardown();
    finish(
        plan,
        ledger.as_ref(),
        summary,
        &before,
        Some(teardown),
        &needles,
    )
}

/// The teardown's words, the user config's second read and the summary; the exit code.
fn finish(
    plan: &Plan,
    ledger: Option<&Ledger>,
    mut summary: Summary,
    before: &isolate::Stamp,
    teardown: Option<isolate::Teardown>,
    needles: &[Vec<u8>],
) -> u8 {
    if let Some(t) = &teardown {
        summary.put("census", t.census.clone());
        summary.put("credentials", t.credentials);
        summary.put("scratch", t.scratch);
    }
    let real_home = plan.arm == Arm::VH;
    let user_config = if real_home {
        "names-only"
    } else {
        let after = isolate::stamp(&plan.user_config);
        let read = (isolate::compare(before, &after) == "changed").then(|| {
            let home = std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_default();
            isolate::read_moved(&plan.user_config, &home)
        });
        let marks: Vec<&[u8]> = needles.iter().map(Vec::as_slice).collect();
        isolate::witness(before, &after, read.flatten().as_deref(), &marks)
    };
    summary.put("user-config", user_config);
    summary.put("needles", needles.len().to_string());
    ledger::print_summary(&summary.0);
    if let Some(ledger) = ledger {
        let _ = ledger.summary(&plan.label, &summary.0);
    }
    let credentials_whole = if real_home { "none" } else { "removed" };
    let whole = teardown.is_some_and(|t| {
        t.census == "0" && t.credentials == credentials_whole && t.scratch == "absent"
    }) && summary.get("refused").is_none()
        && summary.get("stopped-by").is_none()
        && summary.get("step2") != Some("not-started")
        && user_config != "changed-by-rig"
        && (plan.arm != Arm::KR || kr_whole(&summary))
        && summary.get("mcp-child").is_none_or(|c| c == "exit 0")
        && summary.get("client").is_none_or(|c| c == "exit 0")
        && summary.get("child").is_none_or(|c| {
            c == "stopped" || c == "exit 0" || ((plan.arm.verifies() || real_home) && c == "exit 1")
        });
    if whole { 0 } else { 1 }
}

/// `claude --version` read by path, bounded, under an empty environment but `PATH`, in `cwd`
/// when given: a child an instrumented build left with no profile path writes its profile into
/// its cwd, so a probe of a test's program runs inside the scratch the teardown removes.
fn cli_version(program: &Path, cwd: Option<&Path>) -> Option<String> {
    let mut command = Command::new(program);
    command
        .arg("--version")
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .stdin(Stdio::null());
    if let Some(cwd) = cwd {
        command.current_dir(cwd);
    }
    let output = bounded(command, Duration::from_secs(20))?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// The `x.y.z` token of a `--version` line, digits and dots alone.
fn version_token(line: &str) -> Option<&str> {
    line.split_whitespace().find(|word| {
        let parts: Vec<&str> = word.split('.').collect();
        parts.len() == 3
            && parts
                .iter()
                .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
    })
}

/// A child's output, killed past `bound` (then `None`).
fn bounded(mut command: Command, bound: Duration) -> Option<Output> {
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;
    let until = Instant::now() + bound;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => return child.wait_with_output().ok(),
            Ok(None) if Instant::now() < until && procs::stop_requested().is_none() => {
                std::thread::sleep(Duration::from_millis(20));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

/// The child on the rig's pty: its drained bytes fed into the model.
struct Session {
    pty: PortablePty,
    writer: Box<dyn Write + Send>,
    rx: Receiver<Vec<u8>>,
    model: Model,
    spawned: Instant,
    last_byte: Instant,
    /// The bytes fed into the model since the spawn.
    bytes: u64,
    exit: Option<u32>,
    frames: Option<Frames>,
    settles: Vec<u128>,
    /// The child's session id, from a wrapped arm's first `session-start`, of the session-id shape.
    session_id: Option<String>,
    /// The quiet `settle_since` waits for; `settle` keeps `QUIET`.
    quiet: Duration,
}

impl Session {
    fn spawn(spec: &SpawnSpec) -> Option<Self> {
        let mut pty = viola_pty::spawn(spec).ok()?;
        let mut reader = pty.reader().ok()?;
        let writer = pty.writer().ok()?;
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let mut buf = [0u8; 8192];
            while let Ok(n) = reader.read(&mut buf) {
                if n == 0 || tx.send(buf[..n].to_vec()).is_err() {
                    break;
                }
            }
        });
        let spawned = Instant::now();
        Some(Self {
            pty,
            writer,
            rx,
            model: Model::sized(spec.size.rows, spec.size.cols),
            spawned,
            last_byte: spawned,
            bytes: 0,
            exit: None,
            frames: None,
            settles: Vec::new(),
            session_id: None,
            quiet: QUIET,
        })
    }

    /// Drains what came within `wait`, and reads the child's exit.
    fn pump(&mut self, wait: Duration) {
        match self.rx.recv_timeout(wait) {
            Ok(bytes) => {
                self.model.feed(&bytes);
                self.bytes += bytes.len() as u64;
                while let Ok(more) = self.rx.try_recv() {
                    self.model.feed(&more);
                    self.bytes += more.len() as u64;
                }
                self.last_byte = Instant::now();
            }
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => {}
        }
        if self.exit.is_none() {
            self.exit = self.pty.try_wait().ok().flatten();
        }
    }

    /// Drains the child's output for `span` (none at zero): a bound on reading, never a wait on
    /// the child.
    fn pump_for(&mut self, span: Duration) {
        let until = Instant::now() + span;
        loop {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            self.pump(left);
        }
    }

    /// The rig's own pty resized, then its model; false when the pty refused the size.
    fn resize(&mut self, size: Size) -> bool {
        if self.pty.resize(size).is_err() {
            return false;
        }
        self.model.resize(size.rows, size.cols);
        true
    }

    /// Waits for a quiet frame that `until` admits, up to `bound`; true when one stood.
    fn settle(&mut self, until: impl Fn(&Reading) -> bool, bound: Duration) -> bool {
        let began = Instant::now();
        let met = loop {
            self.pump(Duration::from_millis(50));
            let quiet = self.last_byte.elapsed() >= QUIET;
            if quiet && until(&self.model.reading()) {
                break true;
            }
            if (quiet && self.exit.is_some())
                || began.elapsed() >= bound
                || procs::stop_requested().is_some()
            {
                break false;
            }
        };
        self.settles.push(began.elapsed().as_millis());
        met
    }

    /// Drains what is already queued and returns the rig's clock: the mark a key written right
    /// after it is settled against.
    fn mark(&mut self) -> Instant {
        self.pump(Duration::ZERO);
        Instant::now()
    }

    /// `settle` with the session's own quiet, met only once a byte drained after `mark` stands
    /// (any byte when `mark` is `None`).
    fn settle_since(
        &mut self,
        mark: Option<Instant>,
        until: impl Fn(&Reading) -> bool,
        bound: Duration,
    ) -> bool {
        let began = Instant::now();
        let met = loop {
            self.pump(Duration::from_millis(50));
            let now = Instant::now();
            if settled_after(self.last_byte, mark, now, self.quiet) && until(&self.model.reading())
            {
                break true;
            }
            let quiet = now.saturating_duration_since(self.last_byte) >= self.quiet;
            if (quiet && self.exit.is_some())
                || began.elapsed() >= bound
                || procs::stop_requested().is_some()
            {
                break false;
            }
        };
        self.settles.push(began.elapsed().as_millis());
        met
    }

    fn keep(&mut self, label: &str) {
        let wait = self.settles.last().copied().unwrap_or(0);
        if let Some(frames) = &mut self.frames {
            frames.keep(label, &self.model, wait);
        }
    }

    fn reading(&self) -> Reading {
        self.model.reading()
    }

    /// Ctrl-C every `STOP_PRESS` until the child exits, its group SIGKILLed at `STOP_KILL_AFTER`.
    fn stop(&mut self, summary: &mut Summary) {
        if self.exit.is_some() {
            summary.put("stop", "none");
            return;
        }
        let began = Instant::now();
        let mut presses = 0;
        let mut pressed_at: Option<Instant> = None;
        while self.exit.is_none() && began.elapsed() < STOP_KILL_AFTER {
            if pressed_at.is_none_or(|t| t.elapsed() >= STOP_PRESS) {
                let _ = self.writer.write_all(b"\x03");
                let _ = self.writer.flush();
                presses += 1;
                pressed_at = Some(Instant::now());
            }
            self.pump(Duration::from_millis(50));
        }
        let killed = self.exit.is_none();
        if killed {
            if let Some(pid) = self.pty.child_pid() {
                procs::kill_group(pid);
            }
            let _ = self.pty.kill();
            let until = Instant::now() + Duration::from_secs(2);
            while self.exit.is_none() && Instant::now() < until {
                self.pump(Duration::from_millis(50));
            }
        }
        summary.put(
            "stop",
            if killed {
                format!("ctrl-c {presses}, killed")
            } else {
                format!("ctrl-c {presses}")
            },
        );
    }

    /// Keeps a `session-start`'s `agent_session_id` when it has the session-id shape.
    fn learn_id(&mut self, data: &Value) {
        if let Some(id) = data["agent_session_id"]
            .as_str()
            .filter(|id| viola_agent_claude::is_session_id(id))
        {
            self.session_id = Some(id.to_owned());
        }
    }

    /// No byte typed: TERM to the pty's child (a wrapped arm's `viola run`), its exit awaited to
    /// `STOP_KILL_AFTER`, then its group SIGKILLed.
    fn stop_term(&mut self, summary: &mut Summary) {
        if self.exit.is_some() {
            summary.put("stop", "none");
            return;
        }
        if let Some(pid) = self
            .pty
            .child_pid()
            .and_then(|p| libc::pid_t::try_from(p).ok())
        {
            // SAFETY: a plain signal to the rig's own pty child, not yet reaped.
            unsafe {
                libc::kill(pid, libc::SIGTERM);
            }
        }
        let began = Instant::now();
        while self.exit.is_none() && began.elapsed() < STOP_KILL_AFTER {
            self.pump(Duration::from_millis(50));
        }
        let killed = self.exit.is_none();
        if killed {
            if let Some(pid) = self.pty.child_pid() {
                procs::kill_group(pid);
            }
            let _ = self.pty.kill();
            let until = Instant::now() + Duration::from_secs(2);
            while self.exit.is_none() && Instant::now() < until {
                self.pump(Duration::from_millis(50));
            }
        }
        summary.put("stop", if killed { "term, killed" } else { "term" });
    }

    /// No byte typed: the child's group SIGKILLed and the pty killed, its exit waited 2 s.
    fn stop_no_key(&mut self, summary: &mut Summary) {
        if self.exit.is_some() {
            summary.put("stop", "none");
            return;
        }
        if let Some(pid) = self.pty.child_pid() {
            procs::kill_group(pid);
        }
        let _ = self.pty.kill();
        let until = Instant::now() + Duration::from_secs(2);
        while self.exit.is_none() && Instant::now() < until {
            self.pump(Duration::from_millis(50));
        }
        summary.put("stop", "killed-no-key");
    }
}

/// A rehearsal's child takes the stand-in compositor first on its `PATH`, planted from its fake
/// agent; a live start keeps the host's compositor, live by design and started by hand.
fn rehearsed_env(plan: &Plan, scratch: &Scratch, env: &mut Vec<(OsString, OsString)>) {
    if plan.live {
        return;
    }
    let dir = isolate::plant_stand_in(&scratch.root, &plan.program).ok();
    isolate::stand_in_first(env, dir.as_deref());
}

/// Runs the child and its arm; the child's session id when a wrapped arm learned one.
fn run_child(
    plan: &Plan,
    run: &str,
    scratch: &Scratch,
    sentinel: Option<&isolate::Sentinel>,
    sandbox: Option<&Path>,
    summary: &mut Summary,
) -> Option<String> {
    let mut env = if plan.arm == Arm::VH {
        isolate::child_env_real(plan.cli_dir.as_deref(), run)
    } else {
        isolate::child_env(plan.cli_dir.as_deref(), &scratch.config, run)
    };
    rehearsed_env(plan, scratch, &mut env);
    if plan.arm == Arm::MT {
        arm_mt(plan, run, scratch, &env, summary);
        return None;
    }
    if plan.arm == Arm::MB {
        return arm_mb(plan, run, scratch, &env, summary);
    }
    let child_args = substituted(&plan.child_args, scratch);
    let (program, args) = match (plan.arm.wrapped(), &scratch.vhome) {
        (None, _) if plan.arm == Arm::VH => {
            let (Some(viola), Some(home)) = (&plan.viola, &plan.target_home) else {
                summary.put("refused", "viola");
                return None;
            };
            summary.put(
                "viola-build",
                fs::read(viola).map_or_else(|_| "unread".to_owned(), |b| content_key(&b)),
            );
            let mut args: Vec<OsString> = vec![
                "--home".into(),
                home.into(),
                "verify".into(),
                "--".into(),
                plan.program.clone().into(),
            ];
            args.extend(child_args);
            (viola.clone(), args)
        }
        (None, Some(vhome)) if plan.arm.verifies() => {
            let Some(viola) = &plan.viola else {
                summary.put("refused", "viola");
                return None;
            };
            summary.put(
                "viola-build",
                fs::read(viola).map_or_else(|_| "unread".to_owned(), |b| content_key(&b)),
            );
            // `--record` into the scratch with the hidden option: a failed verify keeps each
            // first screen that did not reach the box, the rig alone passing it.
            let mut args: Vec<OsString> = vec![
                "--home".into(),
                vhome.into(),
                "verify".into(),
                "--record".into(),
                scratch.record_dir().into(),
                "--record-first-screens".into(),
                "--".into(),
                plan.program.clone().into(),
            ];
            args.extend(child_args);
            (viola.clone(), args)
        }
        (Some(name), Some(vhome)) => {
            let Some(viola) = &plan.viola else {
                summary.put("refused", "viola");
                return None;
            };
            summary.put(
                "viola-build",
                fs::read(viola).map_or_else(|_| "unread".to_owned(), |b| content_key(&b)),
            );
            summary.put("handed-model", handed_model(&plan.run_pair));
            summary.put("handed-effort", "none");
            // The pair goes before `--`: `viola run` refuses a model or an effort among the
            // program's words.
            let mut args: Vec<OsString> = vec!["--home".into(), vhome.into(), "run".into()];
            args.extend(plan.run_pair.iter().map(OsString::from));
            args.extend([name.into(), "--".into(), plan.program.clone().into()]);
            args.extend(child_args);
            match sandbox {
                Some(bwrap) => {
                    let root = fs::canonicalize(&scratch.root).unwrap_or(scratch.root.clone());
                    let mut contained = isolate::sandbox_args(&root);
                    contained.push(viola.clone().into());
                    contained.extend(args);
                    (bwrap.to_path_buf(), contained)
                }
                None => (viola.clone(), args),
            }
        }
        _ => (plan.program.clone(), child_args),
    };
    if let Some(file) = StampShape::seeds(&plan.label) {
        let word = seed_stamp(&plan.out, file, scratch.vhome.as_deref());
        summary.put("stamp-seeded", word);
        if word != "yes" {
            summary.put("refused", "stamp");
            return None;
        }
    }
    let cwd = match (plan.arm, &plan.cwd) {
        (Arm::VH, Some(cwd)) => cwd.clone(),
        _ => scratch.cwd.clone(),
    };
    let spec = SpawnSpec {
        program,
        args,
        cwd,
        env_remove: isolate::removed_names(&env),
        env_set: env.clone(),
        size: plan.arm.pty_size(),
    };
    let Some(mut session) = Session::spawn(&spec) else {
        summary.put("refused", "spawn");
        return None;
    };
    summary.put("pty", format!("{}x{}", spec.size.cols, spec.size.rows));
    session.frames = Frames::open(&plan.out, run).ok();
    match plan.arm {
        Arm::R1 => arm_r1(plan, &mut session, summary),
        Arm::R2 => arm_r2(plan, scratch, &env, &mut session, summary),
        Arm::Hold => arm_hold(plan, &mut session),
        Arm::R3B => wake::arm_r3b(plan, scratch, &env, &mut session, summary),
        Arm::R3 => wake::arm_r3(plan, scratch, &env, &mut session, summary),
        Arm::IM => arm_im(plan, &mut session, summary),
        Arm::V | Arm::VP | Arm::VK | Arm::VR | Arm::VH => {
            arm_v(plan, scratch, &mut session, summary);
        }
        Arm::CX if StampShape::seeds(&plan.label).is_some() => {
            arm_cc(plan, scratch, &env, &mut session, summary);
        }
        Arm::CX => arm_cx(plan, scratch, &env, &mut session, summary),
        Arm::SF => arm_sf(plan, scratch, &env, &mut session, summary),
        Arm::HB => arm_hb(plan, &mut session, summary),
        Arm::KR => arm_kr(plan, &mut session, summary),
        Arm::AV => arm_av(plan, scratch, &mut session, summary),
        Arm::VC => arm_vc(plan, &mut session, summary),
        Arm::TC => arm_tc(plan, scratch, sentinel, &mut session, summary),
        // `TS` takes its own two starts (`run_ts`), `MT` no pty (`arm_mt`) and `MB` its own
        // (`arm_mb`); a start that reaches here holds the child alone.
        Arm::TS | Arm::MT | Arm::MB => arm_hold(plan, &mut session),
    }
    let stop = match plan.arm {
        Arm::IM | Arm::VP | Arm::VK | Arm::VC | Arm::TC => Stop::NoKey,
        Arm::AV => Stop::Term,
        _ => Stop::CtrlC,
    };
    end_session(session, summary, stop)
}

/// How a session is stopped once its arm is done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stop {
    /// Ctrl-C presses, the group killed past `STOP_KILL_AFTER`.
    CtrlC,
    /// No byte typed: the group killed.
    NoKey,
    /// TERM to the pty's child, the group killed past `STOP_KILL_AFTER`.
    Term,
}

/// The `handed-model` word: `haiku` when the pair hands the rig's own model, `none` when it hands
/// nothing; what the rig built, never a read-back.
fn handed_model(run_pair: &[String]) -> &'static str {
    match run_pair {
        [flag, model] if flag == "--model" && model == RUN_MODEL => RUN_MODEL,
        _ => "none",
    }
}

/// `args` with `{cwd}` and `{config}` standing for the scratch cwd and the private config dir.
fn substituted(args: &[String], scratch: &Scratch) -> Vec<OsString> {
    args.iter()
        .map(|a| {
            OsString::from(
                a.replace("{cwd}", &scratch.cwd.to_string_lossy())
                    .replace("{config}", &scratch.config.to_string_lossy()),
            )
        })
        .collect()
}

/// A session's end after its arm: the stop (no key, or the Ctrl-C stop), the last frame, and the
/// child, settle and frame words; the child's session id when a wrapped arm learned one.
fn end_session(mut session: Session, summary: &mut Summary, stop: Stop) -> Option<String> {
    if let Some(reason) = procs::stop_requested() {
        summary.put("stopped-by", reason);
    }
    let exited_alone = session.exit;
    match stop {
        Stop::NoKey => session.stop_no_key(summary),
        Stop::CtrlC => session.stop(summary),
        Stop::Term => session.stop_term(summary),
    }
    session.keep("final");
    summary.put(
        "child",
        match exited_alone {
            Some(code) => format!("exit {code}"),
            None => "stopped".to_owned(),
        },
    );
    summary.put(
        "settle-ms",
        session
            .settles
            .iter()
            .map(u128::to_string)
            .collect::<Vec<_>>()
            .join(","),
    );
    summary.put(
        "frames",
        session.frames.as_ref().map_or(0, Frames::count).to_string(),
    );
    drop(session.writer);
    session.pty.close();
    session.session_id
}

/// `TS`: step 1 `viola verify` over the program in the trusted git cwd, held to its exit with no
/// key; then, only on a stamp whose every relied row reads `pass`, step 2 `viola run` in a fresh
/// untrusted folder: its first frame's verify word, the run log's trust word and the private
/// config's entries read at that frame; the stop Ctrl-C only with the box read, else no key.
fn run_ts(
    plan: &Plan,
    run: &str,
    scratch: &Scratch,
    sentinel: &isolate::Sentinel,
    summary: &mut Summary,
) -> Option<String> {
    let (Some(viola), Some(vhome)) = (&plan.viola, &scratch.vhome) else {
        summary.put("refused", "viola");
        return None;
    };
    summary.put(
        "viola-build",
        fs::read(viola).map_or_else(|_| "unread".to_owned(), |b| content_key(&b)),
    );
    let mut env = isolate::child_env(plan.cli_dir.as_deref(), &scratch.config, run);
    rehearsed_env(plan, scratch, &mut env);
    let child_args = substituted(&plan.child_args, scratch);
    let mut args: Vec<OsString> = vec![
        "--home".into(),
        vhome.into(),
        "verify".into(),
        "--record".into(),
        scratch.record_dir().into(),
        "--record-first-screens".into(),
        "--".into(),
        plan.program.clone().into(),
    ];
    args.extend(child_args.iter().cloned());
    let verify = SpawnSpec {
        program: viola.clone(),
        args,
        cwd: scratch.cwd.clone(),
        env_remove: isolate::removed_names(&env),
        env_set: env.clone(),
        size: plan.arm.pty_size(),
    };
    let Some(mut session) = Session::spawn(&verify) else {
        summary.put("refused", "spawn");
        return None;
    };
    summary.put("pty", format!("{}x{}", verify.size.cols, verify.size.rows));
    session.frames = Frames::open(&plan.out, run).ok();
    arm_v(plan, scratch, &mut session, summary);
    let stamps = vhome.join("ledger").join("stamps.json");
    let entry = stamp_entry(&stamps, plan.cli_version.as_deref());
    summary.put("step1-floor", floor_word(entry.as_ref()));
    let verified =
        summary.get("failing") == Some("none") && summary.get("trust-record") == Some("pass");
    summary.put("step1-verified", if verified { "yes" } else { "no" });
    let frames = session.frames.take();
    if session.exit.is_none() {
        session.stop_no_key(summary);
    }
    drop(session.writer);
    session.pty.close();
    if !verified || procs::stop_requested().is_some() {
        summary.put("step2", "not-started");
        if let Some(reason) = procs::stop_requested() {
            summary.put("stopped-by", reason);
        }
        return None;
    }
    let Ok(cwd) = scratch.fresh_cwd() else {
        summary.put("refused", "seed");
        return None;
    };
    let mut args: Vec<OsString> = vec![
        "--home".into(),
        vhome.into(),
        "run".into(),
        S1_NAME.into(),
        "--".into(),
        plan.program.clone().into(),
    ];
    args.extend(child_args);
    args.extend(plan.run_args.iter().map(OsString::from));
    let wrapped = SpawnSpec {
        program: viola.clone(),
        args,
        cwd: cwd.clone(),
        env_remove: isolate::removed_names(&env),
        env_set: env,
        size: plan.arm.pty_size(),
    };
    let Some(mut session) = Session::spawn(&wrapped) else {
        summary.put("refused", "spawn");
        return None;
    };
    session.frames = frames;
    summary.put("step2", "started");
    let screen = first_screen_word(plan, &mut session, summary);
    summary.put("run-trust", scratch.run_trust_word(S1_NAME));
    let (flag, same) = scratch.entry_words(&cwd, sentinel);
    summary.put("entry-flag", flag);
    summary.put("sentinel", same);
    summary.put("keys", "none");
    let stop = if screen == "box" {
        Stop::CtrlC
    } else {
        Stop::NoKey
    };
    end_session(session, summary, stop)
}

/// `TC`: the plain child's first frame read into verify's first-screen word, and the sentinel's
/// entry read at that frame; no key.
fn arm_tc(
    plan: &Plan,
    scratch: &Scratch,
    sentinel: Option<&isolate::Sentinel>,
    session: &mut Session,
    summary: &mut Summary,
) {
    first_screen_word(plan, session, summary);
    if let Some(sentinel) = sentinel {
        let (flag, same) = scratch.entry_words(&scratch.cwd, sentinel);
        summary.put("entry-flag", flag);
        summary.put("sentinel", same);
    }
    summary.put("keys", "none");
}

/// The first frame read and put as `first-screen`: verify's own word (`trust` · `imports` · `box` ·
/// `none`).
fn first_screen_word(plan: &Plan, session: &mut Session, summary: &mut Summary) -> &'static str {
    let first = first_frame(plan, session);
    record_reading(summary, &first);
    let rows = session.model.rows();
    let word = SIGNATURES
        .first_screen(rows.as_deref(), session.exit.is_some())
        .as_str();
    summary.put("first-screen", word);
    word
}

/// `held` when each of the floor rows reads `pass` in the version entry, `broken` when one does
/// not or is absent, `unread` for no entry.
fn floor_word(entry: Option<&Value>) -> &'static str {
    match entry.and_then(|e| e["rows"].as_object()) {
        None => "unread",
        Some(rows)
            if FLOOR_ROWS
                .iter()
                .all(|id| rows.get(*id) == Some(&Value::from("pass"))) =>
        {
            "held"
        }
        Some(_) => "broken",
    }
}

/// The first frame: a dialog, the box, or anything else that stood quiet.
fn first_frame(plan: &Plan, session: &mut Session) -> Reading {
    session.settle(
        |r| r.trust_shown() || r.is_box_up() || r.modal != "none",
        plan.settle,
    );
    session.keep("start");
    session.reading()
}

fn record_reading(summary: &mut Summary, r: &Reading) {
    for (key, word) in r.pairs() {
        summary.put(key, word);
    }
}

fn arm_r1(plan: &Plan, session: &mut Session, summary: &mut Summary) {
    let mut keys = Keys::new(plan.grant);
    let first = first_frame(plan, session);
    record_reading(summary, &first);
    summary.put("selected-first", first.selected);
    let outcome = r1_keys(plan, session, &mut keys, summary);
    summary.put("keys", keys.summary());
    if let Err(word) = outcome {
        summary.put("refused", word);
    }
}

/// The session as the trust pass's pty: each key's settle and its kept frame.
struct TrustDriver<'a> {
    session: &'a mut Session,
    settle: Duration,
}

impl keys::TrustPty for TrustDriver<'_> {
    fn reading(&mut self) -> Reading {
        self.session.reading()
    }

    fn settle_after(&mut self, key: Key) {
        if key == Key::Enter {
            self.session.settle(
                |r| !r.trust_shown() && (r.is_box_up() || r.modal != "none"),
                self.settle,
            );
            self.session.keep("after-enter");
        } else {
            self.session.settle(|_| true, self.settle);
            self.session.keep("after-down");
        }
    }

    fn out(&mut self) -> &mut dyn Write {
        &mut self.session.writer
    }
}

fn r1_keys(
    plan: &Plan,
    session: &mut Session,
    keys: &mut Keys,
    summary: &mut Summary,
) -> Result<(), &'static str> {
    if session.reading().trust_shown() {
        let place = session.model.trust_place();
        summary.put(
            "trust-moves",
            keys::trust_moves(place).map_or_else(str::to_owned, |k| k.to_string()),
        );
        keys::pass_trust(
            keys,
            place,
            &mut TrustDriver {
                session,
                settle: plan.settle,
            },
        )?;
        summary.put("selected", "trust-yes");
        if session.reading().trust_shown() {
            return Err("trust-unpassed");
        }
    }
    let after = session.reading();
    summary.put("box", after.box_up);
    summary.put("modal", after.modal);
    summary.put("box-text", after.box_text);
    for (key, label) in [(Key::X, "after-x"), (Key::Del, "after-del")] {
        let on = session.reading();
        keys.type_key(key, &on, &mut session.writer)
            .map_err(keys::Refusal::word)?;
        session.settle(|_| true, plan.settle);
        session.keep(label);
        summary.put("box-text", session.reading().box_text);
    }
    Ok(())
}

/// The imports arm: the first frame's reading alone; the stop types no key.
fn arm_im(plan: &Plan, session: &mut Session, summary: &mut Summary) {
    let first = first_frame(plan, session);
    record_reading(summary, &first);
    summary.put("keys", "none");
}

/// The naming arm: the first frame's reading, then verify's own first-screen word and its fact row
/// in the stamp's `first_facts` shape, built from what the session holds at that read; the stop
/// types no key.
fn arm_vc(plan: &Plan, session: &mut Session, summary: &mut Summary) {
    let first = first_frame(plan, session);
    record_reading(summary, &first);
    let rows = session.model.rows();
    let alive = session.exit.is_none();
    summary.put(
        "screen",
        SIGNATURES.first_screen(rows.as_deref(), !alive).as_str(),
    );
    let facts = SIGNATURES.first_facts(rows.as_deref());
    let literals: serde_json::Map<String, Value> = BOX_LITERAL_IDS
        .iter()
        .zip(facts.literals)
        .map(|(id, row)| ((*id).to_owned(), serde_json::json!(row)))
        .collect();
    let exit = session.exit.filter(|_| !alive);
    let last_byte_ms = (session.bytes > 0)
        .then(|| u64::try_from((session.last_byte - session.spawned).as_millis()).ok())
        .flatten();
    let row = serde_json::json!({
        "bytes": session.bytes,
        "alive": alive,
        "exit": exit,
        "rows": facts.rows,
        "box_any": facts.box_any,
        "last_byte_ms": last_byte_ms,
        "literals": literals,
        "rule_above_prompt": facts.rule_above_prompt,
        "first_row": facts.first_row.map(RowFamily::as_str),
        "last_col": facts.last_col,
    });
    summary.put("facts", facts_line(&row));
    summary.put("keys", "none");
}

/// The verify arm: `viola verify` held until it exits or the stop comes, no key typed into
/// anything; then its exit code, and from its stamps the trust-record row's word and the pass count.
fn arm_v(plan: &Plan, scratch: &Scratch, session: &mut Session, summary: &mut Summary) {
    summary.put("keys", "none");
    while session.exit.is_none() && procs::stop_requested().is_none() {
        session.pump(Duration::from_millis(50));
    }
    session.keep("verify");
    summary.put(
        "verify-exit",
        session
            .exit
            .map_or_else(|| "none".to_owned(), |c| c.to_string()),
    );
    let home = if plan.arm == Arm::VH {
        plan.target_home.as_ref()
    } else {
        scratch.vhome.as_ref()
    };
    let stamps = home.map(|home| home.join("ledger").join("stamps.json"));
    let lines = stamps.as_deref().map_or_else(
        || stamp_lines(None),
        |path| stamp_reading(path, plan.cli_version.as_deref()),
    );
    for (key, value) in lines {
        summary.put(&key, value);
    }
}

/// A regular file's bytes through `MAX_FRAME`, never through a link; `None` when absent or unread.
fn read_regular(path: &Path) -> Option<Vec<u8>> {
    if !fs::symlink_metadata(path).is_ok_and(|m| m.is_file()) {
        return None;
    }
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(viola_core::MAX_FRAME)
        .read_to_end(&mut bytes)
        .ok()?;
    Some(bytes)
}

/// `CS` and `WS`: the scratch viola home's `ledger/stamps.json` copied byte for byte to
/// `<out>/<file>`, never over a standing file: `written`, `exists`, `absent` (no stamp to keep) or
/// `refused`.
fn keep_stamp(scratch: &Scratch, out: &Path, file: &str) -> &'static str {
    let Some(bytes) = scratch
        .vhome
        .as_ref()
        .and_then(|home| read_regular(&home.join("ledger").join("stamps.json")))
    else {
        return "absent";
    };
    if viola_state::fs::create_private_dir(out).is_err() {
        return "refused";
    }
    match viola_state::fs::place_private_new(&out.join(file), &bytes, viola_state::fs::FILE_MODE) {
        Ok(viola_state::fs::Placed::Written) => "written",
        Ok(viola_state::fs::Placed::Present) => "exists",
        Err(_) => "refused",
    }
}

/// `CC` and `R3W`: `<out>/<file>` copied byte for byte into the scratch viola home as
/// `ledger/stamps.json` (the dir 0700, the file 0600) before `viola run`: `yes`, `absent` or
/// `refused`.
fn seed_stamp(out: &Path, file: &str, vhome: Option<&Path>) -> &'static str {
    let Some(bytes) = read_regular(&out.join(file)) else {
        return "absent";
    };
    let Some(ledger) = vhome.map(|home| home.join("ledger")) else {
        return "refused";
    };
    let placed = viola_state::fs::create_private_dir(&ledger).is_ok()
        && viola_state::fs::replace_private(
            &ledger.join("stamps.json"),
            &bytes,
            viola_state::fs::FILE_MODE,
        )
        .is_ok();
    if placed { "yes" } else { "refused" }
}

/// A top-level name as read: a plain `[A-Za-z0-9._-]{1,40}` word, else `other`.
fn plain_name(name: &std::ffi::OsStr) -> &str {
    name.to_str()
        .filter(|n| {
            (1..=40).contains(&n.len())
                && n.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        })
        .unwrap_or("other")
}

/// The count of regular files at or below `path`, never through a link, to a bounded depth.
fn regular_files(path: &Path, depth: usize) -> usize {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return 0;
    };
    if meta.is_file() {
        return 1;
    }
    if !meta.is_dir() || depth == 0 {
        return 0;
    }
    fs::read_dir(path).map_or(0, |entries| {
        entries
            .filter_map(Result::ok)
            .map(|e| regular_files(&e.path(), depth - 1))
            .sum()
    })
}

/// `CS`'s residual reading of its private Claude config: each top-level entry's name (or `other`)
/// with its count of regular files, `<name>(<n>)`, `,`-joined in name order; `none` for an empty
/// dir, `unread` for one not read. No deeper name, no value, no byte.
fn config_top(config: &Path) -> String {
    let Ok(entries) = fs::read_dir(config) else {
        return "unread".to_owned();
    };
    let mut top: Vec<(String, usize)> = entries
        .filter_map(Result::ok)
        .map(|e| {
            (
                plain_name(&e.file_name()).to_owned(),
                regular_files(&e.path(), 16),
            )
        })
        .collect();
    top.sort();
    if top.is_empty() {
        return "none".to_owned();
    }
    top.iter()
        .map(|(name, n)| format!("{name}({n})"))
        .collect::<Vec<_>>()
        .join(",")
}

/// `VH`'s reads under the given home, the user config and the Claude dir: names, counts and the
/// needle's word only, every value dropped; the `projects` keys (host paths) held in memory.
struct HomeNames {
    ledger: Option<Vec<String>>,
    bin: Option<Vec<String>>,
    cwd_verify: Option<usize>,
    keys: Option<BTreeSet<String>>,
    projects: Option<BTreeMap<String, BTreeSet<String>>>,
    needle_config: &'static str,
    settings: Option<BTreeMap<String, Option<BTreeSet<String>>>>,
    needle_settings: &'static str,
    others: Option<BTreeMap<String, Value>>,
}

impl HomeNames {
    fn read(plan: &Plan) -> Self {
        let home = plan.target_home.as_deref();
        let names = |sub: &str| home.and_then(|h| isolate::entry_names(&h.join(sub)));
        let cwd_verify = plan.cwd.as_deref().and_then(isolate::entry_names).map(|n| {
            n.iter()
                .filter(|name| name.starts_with(".viola-verify-"))
                .count()
        });
        let settings_files: Option<Vec<PathBuf>> = plan.claude_dir.as_deref().and_then(|dir| {
            isolate::entry_names(dir).map(|names| {
                names
                    .into_iter()
                    .filter(|n| n.starts_with("settings") && n.ends_with(".json"))
                    .map(|n| dir.join(n))
                    .collect()
            })
        });
        let settings = settings_files.as_ref().map(|files| {
            files
                .iter()
                .map(|f| {
                    let name = f
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    (name, isolate::key_names(f))
                })
                .collect()
        });
        let needle_settings = settings_files.as_ref().map_or("unread", |files| {
            let words: Vec<&str> = files
                .iter()
                .map(|f| isolate::needle_word(f, PROBE_NEEDLE))
                .collect();
            if words.contains(&"present") {
                "present"
            } else if words.contains(&"unread") {
                "unread"
            } else {
                "absent"
            }
        });
        Self {
            ledger: names("ledger"),
            bin: names("bin"),
            cwd_verify,
            keys: isolate::key_names(&plan.user_config),
            projects: isolate::project_entries(&plan.user_config),
            needle_config: isolate::needle_word(&plan.user_config, PROBE_NEEDLE),
            settings,
            needle_settings,
            others: home.and_then(|h| {
                isolate::stamp_others(
                    &h.join("ledger").join("stamps.json"),
                    plan.cli_version.as_deref(),
                )
            }),
        }
    }

    fn cwd_word(&self) -> String {
        self.cwd_verify
            .map_or_else(|| "unread".to_owned(), |n| n.to_string())
    }

    fn put_before(&self, summary: &mut Summary) {
        summary.put("ledger-before", isolate::names_word(self.ledger.as_deref()));
        summary.put("bin-before", isolate::names_word(self.bin.as_deref()));
        summary.put("cwd-verify-before", self.cwd_word());
    }

    fn put_after(&self, before: &Self, plan: &Plan, summary: &mut Summary) {
        summary.put("ledger-after", isolate::names_word(self.ledger.as_deref()));
        summary.put("bin-after", isolate::names_word(self.bin.as_deref()));
        let bin_new = self.bin.as_ref().map_or(0, |after| {
            let before = before.bin.as_deref().unwrap_or_default();
            after.iter().filter(|n| !before.contains(n)).count()
        });
        summary.put("bin-new", bin_new.to_string());
        summary.put("cwd-verify-after", self.cwd_word());
        summary.put(
            "claude-json-keys",
            match (&before.keys, &self.keys) {
                (Some(b), Some(a)) => isolate::key_delta(b, a),
                _ => "unread".to_owned(),
            },
        );
        match (&before.projects, &self.projects) {
            (Some(b), Some(a)) => {
                let new = isolate::new_projects(b, a);
                summary.put("projects-new", new.len().to_string());
                let names: BTreeSet<&String> = new.values().flatten().collect();
                summary.put(
                    "projects-new-keys",
                    if names.is_empty() {
                        "none".to_owned()
                    } else {
                        names.into_iter().cloned().collect::<Vec<_>>().join(",")
                    },
                );
                let cwd = plan.cwd.clone().unwrap_or_default();
                summary.put("disabled-mcp", isolate::disabled_mcp_word(&new, &cwd));
            }
            _ => {
                summary.put("projects-new", "unread");
                summary.put("projects-new-keys", "unread");
                summary.put("disabled-mcp", "unread");
            }
        }
        summary.put(
            "needle-claude-json",
            format!("{}/{}", before.needle_config, self.needle_config),
        );
        summary.put(
            "needle-settings",
            format!("{}/{}", before.needle_settings, self.needle_settings),
        );
        summary.put(
            "settings-keys",
            settings_delta(&before.settings, &self.settings),
        );
        summary.put(
            "stamp-others",
            isolate::others_word(before.others.as_ref(), self.others.as_ref()),
        );
    }
}

/// `settings-keys`: `same`, or per settings file its key-name delta, `<file>:new` / `<file>:gone`
/// for a file that came or went; file names and key names only.
fn settings_delta(
    before: &Option<BTreeMap<String, Option<BTreeSet<String>>>>,
    after: &Option<BTreeMap<String, Option<BTreeSet<String>>>>,
) -> String {
    let (Some(before), Some(after)) = (before, after) else {
        return "unread".to_owned();
    };
    let files: BTreeSet<&String> = before.keys().chain(after.keys()).collect();
    let moved: Vec<String> = files
        .into_iter()
        .filter_map(|file| match (before.get(file), after.get(file)) {
            (Some(Some(b)), Some(Some(a))) => {
                let delta = isolate::key_delta(b, a);
                (delta != "same").then(|| format!("{file}:{delta}"))
            }
            (Some(_), None) => Some(format!("{file}:gone")),
            (None, Some(_)) => Some(format!("{file}:new")),
            (Some(None), Some(None)) => None,
            _ => Some(format!("{file}:unread")),
        })
        .collect();
    if moved.is_empty() {
        "same".to_owned()
    } else {
        moved.join(";")
    }
}

/// The count of local-command stdout tags in a transcript past `offset`, through `MAX_FRAME`;
/// `None` when unread. No byte is kept.
fn tags_past(path: &Path, offset: u64) -> Option<usize> {
    let mut file = File::open(path).ok()?;
    file.seek(SeekFrom::Start(offset)).ok()?;
    let mut bytes = Vec::new();
    file.take(viola_core::MAX_FRAME)
        .read_to_end(&mut bytes)
        .ok()?;
    Some(
        bytes
            .windows(STDOUT_TAG.len())
            .filter(|w| *w == STDOUT_TAG)
            .count(),
    )
}

/// The session's transcript under the private config: `projects/*/<id>.jsonl`, one level.
fn session_transcript(config: &Path, id: &str) -> Option<PathBuf> {
    let file = format!("{id}.jsonl");
    fs::read_dir(config.join("projects"))
        .ok()?
        .filter_map(Result::ok)
        .map(|dir| dir.path().join(&file))
        .find(|path| fs::symlink_metadata(path).is_ok_and(|m| m.is_file()))
}

/// The transcript a `CX` send's tags are counted in, with the offset they count from: the one
/// held before the send at its kept length, else the session's looked up again after the send,
/// counted from its start (the CLI can write it only once the session has a turn).
fn transcript_after_send(
    config: &Path,
    id: Option<&str>,
    held: Option<(PathBuf, Option<u64>)>,
) -> Option<(PathBuf, Option<u64>)> {
    if held.is_some() {
        return held;
    }
    let found = id.and_then(|id| session_transcript(config, id));
    found.map(|path| (path, Some(0)))
}

/// The closed word for a transcript reading: `read`, `absent`, or `unread` (metadata failed).
fn transcript_word(transcript: Option<&Path>, len: Option<u64>) -> &'static str {
    match (transcript, len) {
        (Some(_), Some(_)) => "read",
        (None, _) => "absent",
        (Some(_), None) => "unread",
    }
}

/// `context-post` from its two readings.
fn context_post(submitted: bool, tags: Option<usize>) -> &'static str {
    match (submitted, tags.is_some_and(|n| n > 0)) {
        (true, true) => "both",
        (true, false) => "prompt-submitted",
        (false, true) => "tag",
        (false, false) => "none",
    }
}

/// `CX`: the box read with no trust form, `session-start` awaited, one `viola send` of
/// `/context`, then whether it was submitted and whether its stdout tag landed in the session's
/// transcript; no key, the stop the rig's own.
fn arm_cx(
    plan: &Plan,
    scratch: &Scratch,
    env: &[(OsString, OsString)],
    session: &mut Session,
    summary: &mut Summary,
) {
    let Some((vhome, viola, events, mut offset)) = context_start(plan, scratch, session, summary)
    else {
        return;
    };
    let (transcript, kept_len) = context_transcript(scratch, session, summary);
    let Ok(reply) = send_text(viola, vhome, scratch, env, "1.txt", CX_TEXT) else {
        summary.put("refused", "texts");
        return;
    };
    summary.put("send-1-reply", send_word(reply.as_ref()));
    context_reading(
        plan.settle,
        scratch,
        session,
        summary,
        (&events, &mut offset),
        transcript.map(|t| (t, kept_len)),
    );
}

/// `AV`: no key and no send; the session's snapshot awaited (the start's own verify runs first,
/// bounded by itself), then the scratch run log's `auto-verify` starts, the `--cli` version's
/// stamp entry against the relied rows and the snapshot's verdict read into summary lines.
fn arm_av(plan: &Plan, scratch: &Scratch, session: &mut Session, summary: &mut Summary) {
    summary.put("keys", "none");
    let Some(vhome) = &scratch.vhome else {
        return;
    };
    let key = read_regular(&vhome.join("config.json"))
        .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        .is_some_and(|c| c["verify_new_cli"] == Value::Bool(true));
    summary.put("av-key", if key { "on" } else { "off" });
    let snapshot_path = vhome.join("instances").join(AV_NAME).join("snapshot.json");
    let read_snapshot = || {
        read_regular(&snapshot_path)
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
            .filter(|s| s["data"]["child_pid"].is_u64())
    };
    let mut snapshot = read_snapshot();
    while snapshot.is_none() && session.exit.is_none() && procs::stop_requested().is_none() {
        session.pump(Duration::from_millis(50));
        snapshot = read_snapshot();
    }
    session.keep("session");
    let log = vhome
        .join("diagnostics")
        .join(format!("run-{AV_NAME}.ndjson"));
    let pairs = read_regular(&log).map_or(0, |b| auto_verify_starts(&b));
    let stamps = vhome.join("ledger").join("stamps.json");
    let entry = stamp_entry(&stamps, plan.cli_version.as_deref());
    let verdict = snapshot
        .as_ref()
        .and_then(|s| s["data"]["cli_verified"].as_bool());
    for (key, value) in av_lines(entry.as_ref(), pairs, verdict) {
        summary.put(&key, value);
    }
}

/// The `process-start` lines of subject `auto-verify` in a run log's bytes.
fn auto_verify_starts(log: &[u8]) -> usize {
    log.split(|b| *b == b'\n')
        .filter_map(|line| serde_json::from_slice::<Value>(line).ok())
        .filter(|l| l["event"] == "process-start" && l["subject"] == "auto-verify")
        .count()
}

/// `AV`'s summary lines: `auto-verify-pairs`, `stamp-ids` (`all` · `short` · `absent`, the entry
/// against the relied rows), `stamp-verdict` and `failing` (READINGS), `verdict-match` (the
/// snapshot's verdict against the entry's) and `snapshot` (`read` · `unread`).
fn av_lines(entry: Option<&Value>, pairs: usize, snapshot: Option<bool>) -> Vec<(String, String)> {
    let rows = entry.and_then(|e| e["rows"].as_object());
    let relied = LedgerRow::relied();
    let ids = match rows {
        None => "absent",
        Some(rows) if relied.iter().all(|r| rows.contains_key(r.id())) => "all",
        Some(_) => "short",
    };
    let failing: Vec<&str> = relied
        .iter()
        .filter(|r| {
            !rows
                .and_then(|rows| rows.get(r.id()))
                .and_then(Value::as_str)
                .is_some_and(|w| counts(**r, w))
        })
        .map(|r| r.id())
        .collect();
    let verified = rows.is_some() && failing.is_empty();
    let line = |k: &str, v: String| (k.to_owned(), v);
    vec![
        line("auto-verify-pairs", pairs.to_string()),
        line("stamp-ids", ids.to_owned()),
        line(
            "stamp-verdict",
            if verified { "verified" } else { "unverified" }.to_owned(),
        ),
        line(
            "failing",
            if failing.is_empty() {
                "none".to_owned()
            } else {
                failing.join(",")
            },
        ),
        line(
            "verdict-match",
            if snapshot == Some(verified) {
                "yes"
            } else {
                "no"
            }
            .to_owned(),
        ),
        line(
            "snapshot",
            if snapshot.is_some() { "read" } else { "unread" }.to_owned(),
        ),
    ]
}

/// `CC`: under `CS`'s kept stamp, seeded before `viola run`, the box read with no trust form,
/// `session-start` awaited, send 1 the compiled prompt and its `turn-ended` awaited, then send 2
/// `/context` read as `CX` reads it; only then the hint's drawn cells past the cursor's cell as
/// attribute words, one `x` and one DEL. No key moves before send 2's reading.
fn arm_cc(
    plan: &Plan,
    scratch: &Scratch,
    env: &[(OsString, OsString)],
    session: &mut Session,
    summary: &mut Summary,
) {
    let Some((vhome, viola, events, mut offset)) = context_start(plan, scratch, session, summary)
    else {
        return;
    };
    let Ok(reply) = send_text(viola, vhome, scratch, env, "1.txt", MT_PROMPT) else {
        summary.put("refused", "texts");
        return;
    };
    summary.put("send-1-reply", send_word(reply.as_ref()));
    let ended = await_kind(&events, &mut offset, "turn-ended", plan.settle, session).is_some();
    summary.put("send-1-turn", if ended { "ended" } else { "unended" });
    let (transcript, kept_len) = context_transcript(scratch, session, summary);
    session.settle(Reading::is_box_up, plan.settle);
    let Ok(reply) = send_text(viola, vhome, scratch, env, "2.txt", CX_TEXT) else {
        summary.put("refused", "texts");
        return;
    };
    summary.put("send-2-reply", send_word(reply.as_ref()));
    context_reading(
        plan.settle,
        scratch,
        session,
        summary,
        (&events, &mut offset),
        transcript.map(|t| (t, kept_len)),
    );
    hint_cell_attrs(plan, session, summary);
}

/// The first frame read and the box up with no trust form, then `session-start` awaited: the
/// viola home, the viola exe, the events log and its offset past that line. `None` once a
/// refusal is put.
fn context_start<'a>(
    plan: &'a Plan,
    scratch: &'a Scratch,
    session: &mut Session,
    summary: &mut Summary,
) -> Option<(&'a Path, &'a Path, PathBuf, u64)> {
    let first = first_frame(plan, session);
    record_reading(summary, &first);
    summary.put("keys", "none");
    if first.trust_shown() || !first.is_box_up() {
        summary.put("refused", "shape");
        return None;
    }
    let (Some(vhome), Some(viola)) = (&scratch.vhome, &plan.viola) else {
        return None;
    };
    let events = vhome.join("instances").join(CX_NAME).join("events.ndjson");
    let mut offset = 0;
    let Some(started) = await_kind(&events, &mut offset, "session-start", plan.settle, session)
    else {
        summary.put("refused", "no-session-start");
        return None;
    };
    session.learn_id(&started);
    Some((vhome.as_path(), viola.as_path(), events, offset))
}

/// The session's transcript under the private config and its length before the `/context` send,
/// `context-transcript` put.
fn context_transcript(
    scratch: &Scratch,
    session: &Session,
    summary: &mut Summary,
) -> (Option<PathBuf>, Option<u64>) {
    let transcript = session
        .session_id
        .as_deref()
        .and_then(|id| session_transcript(&scratch.config, id));
    let kept_len = transcript
        .as_deref()
        .and_then(|t| fs::metadata(t).ok())
        .map(|m| m.len());
    summary.put(
        "context-transcript",
        transcript_word(transcript.as_deref(), kept_len),
    );
    (transcript, kept_len)
}

/// `text` written to `<scratch>/texts/<file>` and sent through `viola send --file`, bounded; `Err`
/// when the file cannot be written.
fn send_text(
    viola: &Path,
    vhome: &Path,
    scratch: &Scratch,
    env: &[(OsString, OsString)],
    file: &str,
    text: &str,
) -> Result<Option<Output>, ()> {
    let texts = scratch.root.join("texts");
    let file = texts.join(file);
    if viola_state::fs::create_private_dir(&texts).is_err()
        || viola_state::fs::replace_private(&file, text.as_bytes(), viola_state::fs::FILE_MODE)
            .is_err()
    {
        return Err(());
    }
    let mut command = Command::new(viola);
    command
        .arg("--home")
        .arg(vhome)
        .args(["send", CX_NAME, "--json", "--file"])
        .arg(&file)
        .current_dir(&scratch.cwd)
        .env_clear()
        .envs(env.iter().map(|(k, v)| (k, v)))
        .stdin(Stdio::null());
    Ok(bounded(command, SEND_BOUND))
}

/// After a `/context` send, each wait bounded by `SUBMIT_BOUND` or the start's settle, the
/// shorter: whether it was submitted, and its stdout tags in the session's
/// transcript past the length held before the send (or the transcript found after it, from its
/// start), as `context-transcript-after`, `context-submitted`, `context-tags` and `context-post`.
fn context_reading(
    settle: Duration,
    scratch: &Scratch,
    session: &mut Session,
    summary: &mut Summary,
    (events, offset): (&Path, &mut u64),
    held: Option<(PathBuf, Option<u64>)>,
) {
    let until = Instant::now() + SUBMIT_BOUND.min(settle);
    let mut submitted = false;
    while !submitted && Instant::now() < until && procs::stop_requested().is_none() {
        match await_kind(
            events,
            offset,
            "prompt-submitted",
            until.saturating_duration_since(Instant::now()),
            session,
        ) {
            Some(data) => submitted = data["text"] == CX_TEXT,
            None => break,
        }
    }
    let after = transcript_after_send(&scratch.config, session.session_id.as_deref(), held);
    let after_len = after.as_ref().and_then(|(t, _)| fs::metadata(t).ok());
    summary.put(
        "context-transcript-after",
        transcript_word(
            after.as_ref().map(|(t, _)| t.as_path()),
            after_len.map(|m| m.len()),
        ),
    );
    let read_tags = || {
        after
            .as_ref()
            .and_then(|(t, len)| len.and_then(|len| tags_past(t, len)))
    };
    let mut tags = read_tags();
    while tags.is_some_and(|n| n == 0)
        && Instant::now() < until
        && procs::stop_requested().is_none()
    {
        session.pump(Duration::from_millis(100));
        tags = read_tags();
    }
    session.keep("send-1");
    summary.put("context-submitted", if submitted { "yes" } else { "no" });
    summary.put(
        "context-tags",
        tags.map_or_else(|| "unread".to_owned(), |n| n.to_string()),
    );
    summary.put("context-post", context_post(submitted, tags));
}

/// `HB`: the first frame with the box up (else `refused: shape`), then the fresh box's hint cells
/// and one `x` and one DEL as `CC` reads them after its sends; no send, no wheel (unwrapped).
fn arm_hb(plan: &Plan, session: &mut Session, summary: &mut Summary) {
    let first = first_frame(plan, session);
    record_reading(summary, &first);
    if first.trust_shown() || !first.is_box_up() {
        summary.put("keys", "none");
        summary.put("refused", "shape");
        return;
    }
    hint_cell_attrs(plan, session, summary);
}

/// C3's reading on `CC`, after send 2's reading and with the box settled, and on `HB` in a fresh
/// box before any send: the count of the hint's
/// drawn cells past the cursor's cell and each distinct attribute word among them with its count,
/// then one `x` (its cell's word) and one DEL, each frame kept. A box not up, no drawn hint cell or
/// a key the grant refuses reads `unread` with its reason. Readings, never text.
fn hint_cell_attrs(plan: &Plan, session: &mut Session, summary: &mut Summary) {
    let mut keys = Keys::new(plan.grant);
    session.settle(Reading::is_box_up, plan.settle);
    let hints = session.model.hint_cells();
    match &hints {
        Ok(cells) => {
            summary.put("hint-cells", cells.len().to_string());
            summary.put("hint-cells-attr", attr_counts(cells));
        }
        Err(reason) => {
            summary.put("hint-cells", format!("unread ({reason})"));
            summary.put("hint-cells-attr", format!("unread ({reason})"));
        }
    }
    let typed = match keys.type_key(Key::X, &session.reading(), &mut session.writer) {
        Err(refusal) => format!("unread ({})", refusal.word()),
        Ok(()) => {
            session.settle(|_| true, plan.settle);
            session.keep("after-x");
            let typed = session.model.box_attr();
            match keys.type_key(Key::Del, &session.reading(), &mut session.writer) {
                Ok(()) => {
                    session.settle(|_| true, plan.settle);
                    session.keep("after-del");
                }
                Err(refusal) => summary.put("del", format!("unread ({})", refusal.word())),
            }
            typed
        }
    };
    summary.put("typed-attr", typed.clone());
    summary.put("hint-told-apart", hints_told_apart(&hints, &typed));
    summary.put("keys", keys.summary());
}

/// `KR`: the grant's resize and box keys first (else `refused: grant`, no key), the first frame
/// with the box up and no dialog (else `refused: shape`), the no-resize control, then
/// `KR_ROUNDS` rounds. No send, no wheel (unwrapped).
fn arm_kr(plan: &Plan, session: &mut Session, summary: &mut Summary) {
    let mut keys = Keys::new(plan.grant);
    if !keys.may_resize() || !keys.may_type_box() {
        summary.put("keys", "none");
        summary.put("refused", "grant");
        return;
    }
    let first = first_frame(plan, session);
    record_reading(summary, &first);
    if first.trust_shown() || first.modal != "none" || !first.is_box_up() {
        summary.put("keys", "none");
        summary.put("refused", "shape");
        return;
    }
    session.quiet = plan.quiet;
    let control = kr_control_round(plan, session, &mut keys);
    match &control {
        Ok((typed, hint)) => summary.put("control", kr_control(typed, hint)),
        Err(word) => summary.put("control", format!("unread ({word})")),
    }
    let mut tally = KrTally::default();
    if let Ok((typed, hint)) = &control
        && kr_control(typed, hint) == "told-apart"
    {
        kr_rounds(plan, session, &mut keys, (typed, hint), &mut tally);
    }
    summary.put("keys", keys.summary());
    tally.put(summary);
}

/// The control: `x` into the box read up, its cell's word the typed word, then DEL, the box's word
/// after it the hint word; `Err` with the refusal word when a key is refused.
fn kr_control_round(
    plan: &Plan,
    session: &mut Session,
    keys: &mut Keys,
) -> Result<(String, String), &'static str> {
    session.settle_since(None, Reading::is_box_up, plan.settle);
    let mark = session.mark();
    keys.type_key(Key::X, &session.reading(), &mut session.writer)
        .map_err(keys::Refusal::word)?;
    session.settle_since(Some(mark), |_| true, plan.settle);
    session.keep("after-x");
    let typed = session.model.box_attr();
    let mark = session.mark();
    keys.type_key(Key::Del, &session.reading(), &mut session.writer)
        .map_err(keys::Refusal::word)?;
    session.settle_since(Some(mark), |_| true, plan.settle);
    session.keep("after-del");
    Ok((typed, session.model.box_attr()))
}

/// Types DEL on the frame read now and settles on a byte drained after it.
fn kr_del(plan: &Plan, session: &mut Session, keys: &mut Keys) -> Result<(), &'static str> {
    let mark = session.mark();
    keys.type_key(Key::Del, &session.reading(), &mut session.writer)
        .map_err(keys::Refusal::word)?;
    session.settle_since(Some(mark), |_| true, plan.settle);
    Ok(())
}

/// The rounds: each checks the box reads the hint word (once more after a further settle when it
/// does not, a late DEL redraw told apart from a box left dirty), resizes the rig's own pty,
/// drains for the round's delay, types `x` on the frame read before the resize, reads its cell
/// (once more after a further settle when it reads the hint word), then types DEL.
fn kr_rounds(
    plan: &Plan,
    session: &mut Session,
    keys: &mut Keys,
    (typed, hint): (&str, &str),
    tally: &mut KrTally,
) {
    let mut withheld = false;
    for n in 1..=KR_ROUNDS {
        session.settle_since(None, Reading::is_box_up, plan.settle);
        let first = session.model.box_attr();
        let again = (first != hint).then(|| {
            if withheld && matches!(plan.kr_seam, Some(KrSeam::Late(_))) {
                withheld = false;
                if let Err(word) = kr_del(plan, session, keys) {
                    tally.refusal = Some(word);
                }
            }
            session.pump_for(session.quiet);
            session.settle_since(None, Reading::is_box_up, plan.settle);
            session.model.box_attr()
        });
        match kr_box_word(hint, &first, again.as_deref()) {
            "dirty" => {
                tally.dirty_box = Some(n);
                return;
            }
            "late-redraw" => tally.late_redraws += 1,
            _ => {}
        }
        let on = session.reading();
        let (rows, cols) = kr_size(n);
        tally.rounds = n;
        if !session.resize(Size { cols, rows }) {
            tally.count(n, "unread");
            tally.refusal = Some("resize-failed");
            return;
        }
        session.pump_for(kr_delay(n));
        let mark = session.mark();
        if let Err(refusal) = keys.type_key(Key::X, &on, &mut session.writer) {
            tally.count(n, "unread");
            tally.refusal = Some(refusal.word());
            return;
        }
        session.settle_since(Some(mark), |_| true, plan.settle);
        session.keep("kr-x");
        let first = session.model.box_attr();
        let again = (first == hint).then(|| {
            session.pump_for(session.quiet);
            session.settle_since(None, |_| true, plan.settle);
            session.model.box_attr()
        });
        tally.count(n, kr_round_word(typed, hint, &first, again.as_deref()));
        if plan.kr_seam.is_some_and(|seam| seam.withholds(n)) {
            withheld = true;
            continue;
        }
        if let Err(word) = kr_del(plan, session, keys) {
            tally.refusal = Some(word);
            return;
        }
        session.keep("kr-del");
    }
}

/// A rehearse-only stand-in for a CLI's DEL redraw, `kr` over the fake agent alone: round `n`
/// types no DEL after its `x`, so the next round's box reads dirty; `Late` types it there, before
/// the re-read, as a redraw that came late; `Withheld` never does, as a DEL never drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KrSeam {
    Withheld(usize),
    Late(usize),
}

impl KrSeam {
    /// `withheld:<n>` or `late:<n>`, `n` from 1 to 11; any other form is `None`.
    pub fn parse(word: &str) -> Option<Self> {
        let (kind, n) = word.split_once(':')?;
        let n: usize = n.parse().ok().filter(|n| (1..KR_ROUNDS).contains(n))?;
        match kind {
            "withheld" => Some(Self::Withheld(n)),
            "late" => Some(Self::Late(n)),
            _ => None,
        }
    }

    const fn withholds(self, round: usize) -> bool {
        match self {
            Self::Withheld(n) | Self::Late(n) => n == round,
        }
    }
}

/// `settle_since`'s quiet from `--quiet-ms`: `QUIET` when absent, 100–400 ms when given, else
/// `None`.
pub fn quiet_of(ms: Option<u64>) -> Option<Duration> {
    match ms {
        None => Some(QUIET),
        Some(ms) if (100..=400).contains(&ms) => Some(Duration::from_millis(ms)),
        Some(_) => None,
    }
}

/// Whether a settle after a key written at `mark` is met at `now`: a byte drained after the mark
/// (any byte when there is none), then `quiet` since it.
fn settled_after(last_byte: Instant, mark: Option<Instant>, now: Instant, quiet: Duration) -> bool {
    mark.is_none_or(|mark| last_byte > mark) && now.saturating_duration_since(last_byte) >= quiet
}

/// A round's box word: `clean` on the hint word at once, `late-redraw` on it only at the re-read,
/// else `dirty`.
fn kr_box_word(hint: &str, first: &str, again: Option<&str>) -> &'static str {
    if first == hint {
        "clean"
    } else if again == Some(hint) {
        "late-redraw"
    } else {
        "dirty"
    }
}

/// `KR`'s rounds: one control, then this many resizes, each followed by one `x` and one DEL.
const KR_ROUNDS: usize = 12;
/// The delays after a resize, interleaved from round 1.
const KR_DELAYS_MS: [u64; 3] = [0, 20, 100];

/// Round `n`'s delay after its resize returned: 0, 20 or 100 ms, interleaved from round 1.
fn kr_delay(n: usize) -> Duration {
    Duration::from_millis(KR_DELAYS_MS[(n + KR_DELAYS_MS.len() - 1) % KR_DELAYS_MS.len()])
}

/// Round `n`'s size as `(rows, cols)`: 180×40 on an odd round, the rig's own 210×45 on an even
/// one, so the width changes every round.
fn kr_size(n: usize) -> (u16, u16) {
    if n % 2 == 1 {
        (40, 180)
    } else {
        (screen::ROWS, screen::COLS)
    }
}

/// The control's word: `told-apart` when the typed word was read and differs from the hint word,
/// else `confounded`.
fn kr_control(typed: &str, hint: &str) -> &'static str {
    if typed.starts_with("unread") || typed == hint {
        "confounded"
    } else {
        "told-apart"
    }
}

/// One round's word: `kept` when the first read, or the re-read after a further settle, is the
/// typed word; `lost` when both are the hint word; else `unread`.
fn kr_round_word(typed: &str, hint: &str, first: &str, again: Option<&str>) -> &'static str {
    if first == typed || again == Some(typed) {
        "kept"
    } else if first == hint && again == Some(hint) {
        "lost"
    } else {
        "unread"
    }
}

/// The start's reading: `lost` at one lost round or more, `kept` at every round kept, else
/// `unverified`.
fn kr_reading(kept: usize, lost: usize, _unread: usize) -> &'static str {
    if lost > 0 {
        "lost"
    } else if kept == KR_ROUNDS {
        "kept"
    } else {
        "unverified"
    }
}

/// `KR`'s whole-start rule beside the rig's own: the control told apart, every round run, and a
/// reading that is not `unverified` (a `lost` is the measurement, never the rig's red).
fn kr_whole(summary: &Summary) -> bool {
    summary.get("control") == Some("told-apart")
        && summary.get("rounds") == Some(KR_ROUNDS.to_string().as_str())
        && summary.get("kr-reading").is_some_and(|r| r != "unverified")
}

/// The rounds' words as read, for the summary.
#[derive(Debug, Default)]
struct KrTally {
    rounds: usize,
    /// Each round run, its delay and its word.
    words: Vec<(Duration, &'static str)>,
    dirty_box: Option<usize>,
    /// The rounds whose box read clean only at its re-read.
    late_redraws: usize,
    refusal: Option<&'static str>,
}

impl KrTally {
    fn count(&mut self, n: usize, word: &'static str) {
        self.words.push((kr_delay(n), word));
    }

    fn of(&self, word: &str) -> usize {
        self.words.iter().filter(|(_, w)| *w == word).count()
    }

    fn put(&self, summary: &mut Summary) {
        let (kept, lost, unread) = (self.of("kept"), self.of("lost"), self.of("unread"));
        summary.put("rounds", self.rounds.to_string());
        summary.put("kept", format!("{kept}/{KR_ROUNDS}"));
        summary.put("lost", format!("{lost}/{KR_ROUNDS}"));
        summary.put("unread", format!("{unread}/{KR_ROUNDS}"));
        let per_delay = KR_ROUNDS / KR_DELAYS_MS.len();
        for ms in KR_DELAYS_MS {
            let at = Duration::from_millis(ms);
            let k = self
                .words
                .iter()
                .filter(|(d, w)| *d == at && *w == "kept")
                .count();
            summary.put(&format!("kept-{ms}ms"), format!("{k}/{per_delay}"));
        }
        let lost_at: Vec<String> = self
            .words
            .iter()
            .filter(|(_, w)| *w == "lost")
            .map(|(d, _)| format!("{}ms", d.as_millis()))
            .collect();
        summary.put(
            "lost-at",
            if lost_at.is_empty() {
                "none".to_owned()
            } else {
                lost_at.join(",")
            },
        );
        summary.put("kr-reading", kr_reading(kept, lost, unread));
        summary.put("sizes", format!("{}x{}-180x40", screen::COLS, screen::ROWS));
        summary.put(
            "dirty-box",
            self.dirty_box
                .map_or_else(|| "none".to_owned(), |n| n.to_string()),
        );
        summary.put("late-redraw", self.late_redraws.to_string());
        if let Some(word) = self.refusal {
            summary.put("key-refusal", word);
        }
    }
}

/// Each distinct attribute word with its count, in first-seen order: `<word>(<n>)`, `,`-joined.
fn attr_counts(cells: &[String]) -> String {
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for cell in cells {
        match counts.iter_mut().find(|(w, _)| *w == cell.as_str()) {
            Some((_, n)) => *n += 1,
            None => counts.push((cell.as_str(), 1)),
        }
    }
    counts
        .iter()
        .map(|(w, n)| format!("{w}({n})"))
        .collect::<Vec<_>>()
        .join(",")
}

/// `yes` when no hint cell's word equals the typed cell's, `no` when one does, `unread` when
/// either reading is unread.
fn hints_told_apart(hints: &Result<Vec<String>, &'static str>, typed: &str) -> &'static str {
    match hints {
        Err(_) => "unread",
        Ok(_) if typed.starts_with("unread") => "unread",
        Ok(cells) if cells.iter().any(|c| c == typed) => "no",
        Ok(_) => "yes",
    }
}

/// `bwrap` resolved on `path` (the rig's own `PATH`) and one bounded no-op child run through it
/// with the sandbox's own options, its network namespace read inside against the rig's: the
/// absolute `bwrap` when the namespace is its own; else `absent`, `no-runtime-dir` (viola's socket
/// directory would fall under the sandbox's private `/tmp`, out of `viola send`'s reach), `failed`
/// or `shared`.
pub fn sandbox_probe(
    path: Option<&std::ffi::OsStr>,
    runtime_dir: Option<&std::ffi::OsStr>,
) -> Result<PathBuf, &'static str> {
    let bwrap = path
        .and_then(|path| isolate::on_path("bwrap", path))
        .ok_or("absent")?;
    if !isolate::runtime_dir_crosses(runtime_dir.map(Path::new)) {
        return Err("no-runtime-dir");
    }
    let mut command = Command::new(&bwrap);
    command
        .args(isolate::sandbox_probe_args())
        .args(["readlink", "/proc/self/ns/net"])
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .stdin(Stdio::null());
    let output = bounded(command, Duration::from_secs(10)).ok_or("failed")?;
    if !output.status.success() {
        return Err("failed");
    }
    let inside = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    let own = net_ns_of("self");
    match net_ns_word(own.as_deref(), Some(&inside), Some(&inside)) {
        "own" => Ok(bwrap),
        _ => Err("shared"),
    }
}

/// `/proc/<pid>/ns/net`'s link text, `None` when it cannot be read.
fn net_ns_of(pid: &str) -> Option<String> {
    fs::read_link(format!("/proc/{pid}/ns/net"))
        .ok()
        .map(|link| link.to_string_lossy().into_owned())
}

/// `own` when both processes' network namespaces are read and differ from the rig's, `shared`
/// when either equals it, `unread` otherwise.
fn net_ns_word(rig: Option<&str>, wrapper: Option<&str>, child: Option<&str>) -> &'static str {
    let Some(rig) = rig else {
        return "unread";
    };
    if wrapper == Some(rig) || child == Some(rig) {
        return "shared";
    }
    if wrapper.is_some() && child.is_some() {
        "own"
    } else {
        "unread"
    }
}

/// A `turn-ended` line's data as `(turn-end, cause)`: `stop-failure` with its cause word when it
/// carries one, `stop` (`none`) when it carries none, `none` (`none`) for no line.
fn turn_end_words(data: Option<&Value>) -> (&'static str, String) {
    match data {
        None => ("none", "none".to_owned()),
        Some(data) => match data["cause"].as_str() {
            Some(cause) if viola_core::is_code_word(cause) => ("stop-failure", cause.to_owned()),
            Some(_) => ("stop-failure", "unread".to_owned()),
            None => ("stop", "none".to_owned()),
        },
    }
}

/// The complete `parse-rejected` lines of a role file whose `detail` is `unknown-value`, read
/// through `MAX_FRAME`; `None` when the file cannot be read.
fn unknown_value_lines(role_file: &Path) -> Option<usize> {
    let mut bytes = Vec::new();
    File::open(role_file)
        .and_then(|f| f.take(viola_core::MAX_FRAME).read_to_end(&mut bytes))
        .ok()?;
    let complete = bytes
        .iter()
        .rposition(|&b| b == b'\n')
        .map_or(&bytes[..0], |end| &bytes[..=end]);
    Some(
        complete
            .split(|&b| b == b'\n')
            .filter_map(|line| serde_json::from_slice::<Value>(line).ok())
            .filter(|line| line["event"] == "parse-rejected" && line["detail"] == "unknown-value")
            .count(),
    )
}

/// The snapshot's `data.pid` and `data.child_pid`, read through `MAX_FRAME`.
fn snapshot_pids(snapshot: &Path) -> (Option<u64>, Option<u64>) {
    let mut bytes = Vec::new();
    let read =
        File::open(snapshot).and_then(|f| f.take(viola_core::MAX_FRAME).read_to_end(&mut bytes));
    let doc: Value = if read.is_ok() {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    } else {
        Value::Null
    };
    (
        doc["data"]["pid"].as_u64(),
        doc["data"]["child_pid"].as_u64(),
    )
}

/// The capture's last StopFailure line's error word, waited for up to `bound`: `unread` with none.
fn captured_word(capture: &Path, bound: Duration, session: &mut Session) -> String {
    let until = Instant::now() + bound;
    loop {
        let word = new_lines(capture, 0)
            .into_iter()
            .rev()
            .find(|(line, _)| line["event"] == "stop-failure")
            .and_then(|(line, _)| line["error"].as_str().map(str::to_owned));
        if let Some(word) = word {
            let closed = word == "other"
                || word == "absent"
                || capture::ERROR_WORDS.contains(&word.as_str());
            return if closed { word } else { "unread".to_owned() };
        }
        if Instant::now() >= until || procs::stop_requested().is_some() {
            return "unread".to_owned();
        }
        session.pump(Duration::from_millis(100));
    }
}

/// Whether the captured word maps, through the adapter's own map, to the cause the turn end read.
fn cause_matches(captured: &str, cause: &str) -> &'static str {
    let mapped = match captured {
        "unread" => return "unread",
        "absent" => viola_agent_claude::hook::api_error_cause(None).0,
        word => viola_agent_claude::hook::api_error_cause(Some(word)).0,
    };
    if mapped.as_str() == cause {
        "yes"
    } else {
        "no"
    }
}

/// Two attribute words told apart: `unread` when either is unread, else `yes` / `no`.
fn told_apart(hint: &str, typed: &str) -> &'static str {
    if hint.starts_with("unread") || typed.starts_with("unread") {
        "unread"
    } else if hint == typed {
        "no"
    } else {
        "yes"
    }
}

/// `SF`: the first frame (no trust form, the box up), `session-start` awaited, the network
/// namespace read, one `viola send` of the compiled prompt, the turn's end and its cause, the
/// hook role file's unknown-value lines and the capture's word; after a StopFailure turn end the
/// box row's attributes around one `x` and one DEL; the stop the rig's own.
fn arm_sf(
    plan: &Plan,
    scratch: &Scratch,
    env: &[(OsString, OsString)],
    session: &mut Session,
    summary: &mut Summary,
) {
    let first = first_frame(plan, session);
    record_reading(summary, &first);
    if first.trust_shown() || !first.is_box_up() {
        summary.put("keys", "none");
        summary.put("refused", "shape");
        return;
    }
    let (Some(vhome), Some(viola)) = (&scratch.vhome, &plan.viola) else {
        return;
    };
    let instance = vhome.join("instances").join(SF_NAME);
    let events = instance.join("events.ndjson");
    let mut offset = 0;
    let Some(started) = await_kind(&events, &mut offset, "session-start", plan.settle, session)
    else {
        summary.put("keys", "none");
        summary.put("refused", "no-session-start");
        return;
    };
    session.learn_id(&started);
    let (pid, child_pid) = snapshot_pids(&instance.join("snapshot.json"));
    summary.put(
        "net-ns",
        net_ns_word(
            net_ns_of("self").as_deref(),
            pid.and_then(|p| net_ns_of(&p.to_string())).as_deref(),
            child_pid.and_then(|p| net_ns_of(&p.to_string())).as_deref(),
        ),
    );
    let texts = scratch.root.join("texts");
    let file = texts.join("1.txt");
    if viola_state::fs::create_private_dir(&texts).is_err()
        || viola_state::fs::replace_private(&file, MT_PROMPT.as_bytes(), viola_state::fs::FILE_MODE)
            .is_err()
    {
        summary.put("keys", "none");
        summary.put("refused", "texts");
        return;
    }
    let mut command = Command::new(viola);
    command
        .arg("--home")
        .arg(vhome)
        .args(["send", SF_NAME, "--json", "--file"])
        .arg(&file)
        .current_dir(&scratch.cwd)
        .env_clear()
        .envs(env.iter().map(|(k, v)| (k, v)))
        .stdin(Stdio::null());
    let reply = bounded(command, SEND_BOUND);
    let replied = Instant::now();
    let sent = send_word(reply.as_ref());
    summary.put("send-1-reply", sent.clone());
    let submitted = await_kind(
        &events,
        &mut offset,
        "prompt-submitted",
        SUBMIT_BOUND,
        session,
    );
    summary.put(
        "send-1",
        match submitted.as_ref().and_then(|d| d["text"].as_str()) {
            Some(got) => compare_texts(&typed_text(MT_PROMPT), got).to_owned(),
            None => format!("not-delivered:{sent}"),
        },
    );
    let ended = submitted
        .is_some()
        .then(|| await_kind(&events, &mut offset, "turn-ended", SF_TURN_BOUND, session))
        .flatten();
    let (turn_end, cause) = turn_end_words(ended.as_ref());
    summary.put("turn-end", turn_end);
    summary.put("cause", cause.clone());
    summary.put(
        "turn-end-after-s",
        if ended.is_some() {
            replied.elapsed().as_secs().to_string()
        } else {
            "none".to_owned()
        },
    );
    session.keep("send-1");
    summary.put(
        "unknown-value-lines",
        unknown_value_lines(
            &vhome
                .join("diagnostics")
                .join(format!("hook-{SF_NAME}.ndjson")),
        )
        .map_or_else(|| "unread".to_owned(), |n| n.to_string()),
    );
    let captured = if turn_end == "stop-failure" {
        captured_word(&scratch.capture_file(), SF_CAPTURE_BOUND, session)
    } else {
        "unread".to_owned()
    };
    summary.put("captured-word", captured.clone());
    summary.put(
        "cause-matches",
        if turn_end == "stop-failure" {
            cause_matches(&captured, &cause)
        } else {
            "unread"
        },
    );
    if turn_end != "stop-failure" {
        summary.put("hint-attr", "unread (no-stop-failure)");
        summary.put("typed-attr", "unread (no-stop-failure)");
        summary.put("hint-told-apart", "unread");
        summary.put("keys", "none");
        return;
    }
    sf_cell_attrs(plan, session, summary);
}

/// C3's reading after the StopFailure turn end: the box row's attribute word, one `x`, its
/// word, one DEL. A box not up or a key the grant refuses reads `unread` with its reason.
fn sf_cell_attrs(plan: &Plan, session: &mut Session, summary: &mut Summary) {
    let mut keys = Keys::new(plan.grant);
    session.settle(Reading::is_box_up, plan.settle);
    let hint = session.model.box_attr();
    summary.put("hint-attr", hint.clone());
    let typed = match keys.type_key(Key::X, &session.reading(), &mut session.writer) {
        Err(refusal) => format!("unread ({})", refusal.word()),
        Ok(()) => {
            session.settle(|_| true, plan.settle);
            session.keep("after-x");
            let typed = session.model.box_attr();
            match keys.type_key(Key::Del, &session.reading(), &mut session.writer) {
                Ok(()) => {
                    session.settle(|_| true, plan.settle);
                    session.keep("after-del");
                    summary.put("box-text", session.reading().box_text);
                }
                Err(refusal) => summary.put("del", format!("unread ({})", refusal.word())),
            }
            typed
        }
    };
    summary.put("typed-attr", typed.clone());
    summary.put("hint-told-apart", told_apart(&hint, &typed));
    summary.put("keys", keys.summary());
}

/// `MT`'s one prompt, 2.1.302's own, given on stdin: `--mcp-config` is variadic, so nothing
/// positional follows it (verification-harness.md 2026-10-20).
const MT_PROMPT: &str = "reply with the single word ok";
/// How long `MT` waits, after its child exits, for the tap and `viola mcp` to leave by themselves.
const MCP_LEAVE: Duration = Duration::from_secs(5);
/// The bound on the tap's `fixture` verb.
const TAP_BOUND: Duration = Duration::from_secs(20);
/// The exchange the tap's `fixture` verb writes into the kept record.
const MCP_FIXTURE: &str = "Mcp.tools-list-1.json";

/// `MT`'s `--mcp-config` document: its one server the tap recording `viola mcp` on the vhome.
fn mcp_config_doc(tap: &Path, capture: &Path, viola: &Path, vhome: &Path) -> Value {
    let text = |p: &Path| p.to_string_lossy().into_owned();
    serde_json::json!({"mcpServers": {"viola": {
        "type": "stdio",
        "command": text(tap),
        "args": ["record", text(capture), text(viola), "--home", text(vhome), "mcp"],
        "env": {},
    }}})
}

/// A child's pipe read through `MAX_FRAME` on a thread of its own.
fn drain(pipe: Option<impl std::io::Read + Send + 'static>) -> std::thread::JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        if let Some(pipe) = pipe {
            let _ = pipe.take(viola_core::MAX_FRAME).read_to_end(&mut bytes);
        }
        bytes
    })
}

/// `MT`: one print-mode child, no pty and no key, its one MCP server the tap in front of `viola
/// mcp`; bounded by the deadline and the stop, its group killed past them. Then the tap's
/// `fixture` verb over the capture into the kept record. Closed words and counts only: the
/// stdout is counted and dropped, the stderr counted and hashed.
fn arm_mt(
    plan: &Plan,
    run: &str,
    scratch: &Scratch,
    env: &[(OsString, OsString)],
    summary: &mut Summary,
) {
    use std::os::unix::process::CommandExt as _;
    summary.put("keys", "none");
    let (Some(viola), Some(tap), Some(vhome)) = (&plan.viola, &plan.tap, &scratch.vhome) else {
        summary.put("refused", "viola");
        return;
    };
    let Ok(root) = fs::canonicalize(&scratch.root) else {
        summary.put("refused", "scratch");
        return;
    };
    let capture = root.join("capture.ndjson");
    let config = root.join("mcp.json");
    let doc = mcp_config_doc(tap, &capture, viola, vhome);
    if viola_state::fs::replace_private(
        &config,
        doc.to_string().as_bytes(),
        viola_state::fs::FILE_MODE,
    )
    .is_err()
    {
        summary.put("refused", "seed");
        return;
    }
    let mut command = Command::new(&plan.program);
    command
        .args(["-p", "--strict-mcp-config", "--mcp-config"])
        .arg(&config)
        .current_dir(&scratch.cwd)
        .env_clear()
        .envs(env.iter().map(|(k, v)| (k, v)))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);
    let Ok(mut child) = command.spawn() else {
        summary.put("refused", "spawn");
        return;
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(MT_PROMPT.as_bytes());
    }
    let out = drain(child.stdout.take());
    let err = drain(child.stderr.take());
    let exit = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status.code(),
            Ok(None) if procs::stop_requested().is_none() => {
                std::thread::sleep(Duration::from_millis(50));
            }
            _ => {
                procs::kill_group(child.id());
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    if let Some(reason) = procs::stop_requested() {
        summary.put("stopped-by", reason);
    }
    let until = Instant::now() + MCP_LEAVE;
    let scope = Scope::Run {
        run,
        root: &scratch.root,
    };
    while !procs::census(scope).is_empty() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(50));
    }
    let stdout = out.join().unwrap_or_default();
    let stderr = err.join().unwrap_or_default();
    summary.put(
        "mcp-child",
        exit.map_or_else(|| "killed".to_owned(), |c| format!("exit {c}")),
    );
    summary.put("stdout-bytes", stdout.len().to_string());
    summary.put("stderr-bytes", stderr.len().to_string());
    summary.put("stderr-sha", content_key(&stderr));
    let lines = capture_lines(&capture);
    summary.put("capture-lines", lines.to_string());
    let version = plan.cli_version.clone().or_else(|| {
        cli_version(&plan.program, Some(&scratch.root))
            .as_deref()
            .and_then(version_token)
            .map(str::to_owned)
    });
    let word = match version {
        _ if lines == 0 => "none",
        None => "unread",
        Some(version) => tap_fixture(
            tap,
            &capture,
            &plan
                .out
                .join(&plan.label)
                .join("record")
                .join(version)
                .join(MCP_FIXTURE),
            &root,
        ),
    };
    summary.put("tap-fixture", word);
}

/// The capture's complete lines, 0 when it is absent or unread.
fn capture_lines(capture: &Path) -> usize {
    let mut bytes = Vec::new();
    let read =
        File::open(capture).and_then(|f| f.take(viola_core::MAX_FRAME).read_to_end(&mut bytes));
    if read.is_err() {
        return 0;
    }
    bytes.iter().filter(|&&b| b == b'\n').count()
}

/// The tap's `fixture` verb, a direct bounded spawn: `written` · `refused` (its exit, the code not
/// echoed) · `exists` (the file stands; nothing run) · `unread` (no spawn, or killed).
fn tap_fixture(tap: &Path, capture: &Path, out: &Path, cwd: &Path) -> &'static str {
    if out.symlink_metadata().is_ok() {
        return "exists";
    }
    if out
        .parent()
        .is_none_or(|dir| viola_state::fs::create_private_dir(dir).is_err())
    {
        return "unread";
    }
    let mut command = Command::new(tap);
    command
        .arg("fixture")
        .arg(capture)
        .arg(out)
        .current_dir(cwd)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .stdin(Stdio::null());
    // The scrub rewrites the user's own home to `~`, read from `HOME`.
    if let Some(home) = std::env::var_os("HOME") {
        command.env("HOME", home);
    }
    match bounded(command, TAP_BOUND) {
        None => "unread",
        Some(output) if output.status.success() && out.is_file() => "written",
        Some(_) => "refused",
    }
}

/// `MB`'s one prompt, given on stdin: `--mcp-config` and `--allowedTools` are variadic, so nothing
/// positional follows them (verification-harness.md 2026-10-20).
const MB_PROMPT: &str = "Call the tool mcp__viola__wait once, with target rig-mb and no other argument. Then reply with the single word done.";
/// How long `MB` waits for the wrapped instance's first `session-start`.
const MB_WRAPPED_BOUND: Duration = Duration::from_secs(20);
/// The per-server `timeout` the cut start's private MCP config gives viola's server, in ms.
const MB_CUT_TIMEOUT_MS: u64 = 5000;

/// The band a label's call is read against: `MC`, its spare and its rehearsal the cut call.
fn mb_shape(label: &str) -> mcpcall::Shape {
    if matches!(label, "MC" | "MC-2" | REHEARSE_MC) {
        mcpcall::Shape::Cut
    } else {
        mcpcall::Shape::Long
    }
}

/// `MB`'s `--mcp-config` document: its one server `viola mcp` on the scratch home; the cut start's
/// server also takes the per-server `timeout`.
fn mb_config_doc(viola: &Path, vhome: &Path, cut: bool) -> Value {
    let text = |p: &Path| p.to_string_lossy().into_owned();
    let mut server = serde_json::json!({
        "type": "stdio",
        "command": text(viola),
        "args": ["--home", text(vhome), "mcp"],
        "env": {},
    });
    if cut {
        server["timeout"] = Value::from(MB_CUT_TIMEOUT_MS);
    }
    serde_json::json!({"mcpServers": {"viola": server}})
}

/// The repository's committed fixture sets, which the wrapped fake agent replays.
fn repository_fixtures() -> Option<PathBuf> {
    fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/claude")).ok()
}

/// The `viola mcp` processes of this start: its run's census, `viola` by exe with `mcp` an argument.
fn mcp_servers(run: &str, root: &Path, viola: &Path) -> usize {
    let viola = fs::canonicalize(viola).unwrap_or_else(|_| viola.to_path_buf());
    procs::census(Scope::Run { run, root })
        .into_iter()
        .filter(|(pid, _)| {
            let exe = fs::read_link(format!("/proc/{pid}/exe")).ok();
            let is_viola = exe.as_deref().is_some_and(|e| {
                let e = e.as_os_str().as_bytes();
                let e = e.strip_suffix(b" (deleted)").unwrap_or(e);
                e == viola.as_os_str().as_bytes()
            });
            let args = fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
            is_viola && args.split(|&b| b == 0).any(|a| a == b"mcp")
        })
        .count()
}

/// A child's stdout read line by line through `MAX_FRAME`, each line sent with its arrival instant.
fn stamped_lines(
    pipe: Option<impl std::io::Read + Send + 'static>,
) -> (std::thread::JoinHandle<()>, Receiver<(Vec<u8>, Instant)>) {
    use std::io::BufRead as _;
    let (tx, rx) = channel();
    let thread = std::thread::spawn(move || {
        let Some(pipe) = pipe else {
            return;
        };
        let mut lines = std::io::BufReader::new(pipe.take(viola_core::MAX_FRAME));
        loop {
            let mut line = Vec::new();
            match lines.read_until(b'\n', &mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    let at = Instant::now();
                    if line.last() == Some(&b'\n') {
                        line.pop();
                    }
                    if tx.send((line, at)).is_err() {
                        break;
                    }
                }
            }
        }
    });
    (thread, rx)
}

/// `MB`: `viola run` over the fake agent on the rig's pty, then one print-mode child, no pty and no
/// key, whose one MCP server is `viola mcp` on the scratch home; its stream-json read line by line
/// into the call's closed words, each line dropped once read; bounded by the deadline and the stop,
/// its group killed past them; then the wrapped instance stopped by Ctrl-C. The stderr counted
/// and hashed.
fn arm_mb(
    plan: &Plan,
    run: &str,
    scratch: &Scratch,
    env: &[(OsString, OsString)],
    summary: &mut Summary,
) -> Option<String> {
    use std::os::unix::process::CommandExt as _;
    summary.put("keys", "none");
    let (Some(viola), Some(vhome)) = (&plan.viola, &scratch.vhome) else {
        summary.put("refused", "viola");
        return None;
    };
    summary.put(
        "viola-build",
        fs::read(viola).map_or_else(|_| "unread".to_owned(), |b| content_key(&b)),
    );
    let (Ok(root), Some(fixtures)) = (fs::canonicalize(&scratch.root), repository_fixtures())
    else {
        summary.put("refused", "scratch");
        return None;
    };
    // The wrapped child is named from the scratch cwd, so a relative path is made absolute here.
    let Ok(fake) = fs::canonicalize(plan.fake.as_deref().unwrap_or(&plan.program)) else {
        summary.put("refused", "fake");
        return None;
    };
    let args: Vec<OsString> = vec![
        "--home".into(),
        vhome.into(),
        "run".into(),
        MB_NAME.into(),
        "--".into(),
        fake.into(),
        "--fixtures".into(),
        fixtures.into(),
    ];
    let spec = SpawnSpec {
        program: viola.clone(),
        args,
        cwd: scratch.cwd.clone(),
        env_remove: isolate::removed_names(env),
        env_set: env.to_vec(),
        size: plan.arm.pty_size(),
    };
    let Some(mut session) = Session::spawn(&spec) else {
        summary.put("refused", "spawn");
        return None;
    };
    summary.put("pty", format!("{}x{}", spec.size.cols, spec.size.rows));
    session.frames = Frames::open(&plan.out, run).ok();
    let events = vhome.join("instances").join(MB_NAME).join("events.ndjson");
    let mut offset = 0;
    match await_kind(
        &events,
        &mut offset,
        "session-start",
        MB_WRAPPED_BOUND,
        &mut session,
    ) {
        Some(started) => {
            session.learn_id(&started);
            summary.put("wrapped", "ready");
        }
        None => {
            summary.put("wrapped", "not-ready");
            summary.put("refused", "wrapped");
            return end_session(session, summary, Stop::CtrlC);
        }
    }
    let shape = mb_shape(&plan.label);
    let cut = shape == mcpcall::Shape::Cut;
    summary.put(
        "mcp-timeout",
        if cut {
            MB_CUT_TIMEOUT_MS.to_string()
        } else {
            "none".to_owned()
        },
    );
    let config = root.join("mcp.json");
    let doc = mb_config_doc(viola, vhome, cut);
    if viola_state::fs::replace_private(
        &config,
        doc.to_string().as_bytes(),
        viola_state::fs::FILE_MODE,
    )
    .is_err()
    {
        summary.put("refused", "seed");
        return end_session(session, summary, Stop::CtrlC);
    }
    let mut command = Command::new(&plan.program);
    command
        .args([
            "-p",
            "--model",
            "haiku",
            "--no-session-persistence",
            "--output-format",
            "stream-json",
            "--verbose",
            "--strict-mcp-config",
            "--mcp-config",
        ])
        .arg(&config)
        .args([viola_agent_claude::ALLOWED_TOOLS_FLAG, mcpcall::WAIT_TOOL])
        .current_dir(&scratch.cwd)
        .env_clear()
        .envs(env.iter().map(|(k, v)| (k, v)))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);
    let Ok(mut child) = command.spawn() else {
        summary.put("refused", "spawn");
        return end_session(session, summary, Stop::CtrlC);
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(MB_PROMPT.as_bytes());
    }
    let (out, lines) = stamped_lines(child.stdout.take());
    let err = drain(child.stderr.take());
    let mut reader = mcpcall::CallReader::default();
    let mut outlived = "unread";
    let mut feed = |line: &[u8], at: Instant, reader: &mut mcpcall::CallReader| {
        if reader.feed(line, at) && cut {
            outlived = if mcp_servers(run, &scratch.root, viola) > 0 {
                "yes"
            } else {
                "no"
            };
        }
    };
    let exit = loop {
        if let Ok((line, at)) = lines.recv_timeout(Duration::from_millis(50)) {
            feed(&line, at, &mut reader);
        }
        session.pump(Duration::ZERO);
        match child.try_wait() {
            Ok(Some(status)) => break status.code(),
            Ok(None) if procs::stop_requested().is_none() => {}
            _ => {
                procs::kill_group(child.id());
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let until = Instant::now() + MCP_LEAVE;
    while let Ok((line, at)) = lines.recv_timeout(until.saturating_duration_since(Instant::now())) {
        feed(&line, at, &mut reader);
    }
    if let Some(reason) = procs::stop_requested() {
        summary.put("stopped-by", reason);
    }
    while mcp_servers(run, &scratch.root, viola) > 0 && Instant::now() < until {
        session.pump(Duration::from_millis(50));
    }
    let _ = out.join();
    let stderr = err.join().unwrap_or_default();
    let words = reader.words(shape);
    summary.put(
        "client",
        exit.map_or_else(|| "killed".to_owned(), |c| format!("exit {c}")),
    );
    summary.put("call-error", words.call_error);
    summary.put("timed-out", words.timed_out);
    summary.put("elapsed-s", words.elapsed_s);
    summary.put("elapsed-band", words.elapsed_band);
    summary.put("cut-word", words.cut_word);
    if cut {
        summary.put("outlived", outlived);
    }
    summary.put("stdout-lines", reader.lines().to_string());
    summary.put("stdout-skipped", reader.skipped().to_string());
    summary.put("stderr-bytes", stderr.len().to_string());
    summary.put("stderr-sha", content_key(&stderr));
    end_session(session, summary, Stop::CtrlC)
}
/// The interactive runs as the stamp's `measured` first-screen maps key them.
const RUN_LETTERS: [&str; 6] = ["a", "b", "c", "d", "e", "f"];

/// The stamped version's reading as summary lines: `trust-record` and `browser-tools-prompt`
/// (closed words), `pass-count` (`<counting>/<rows>`), `rows` (the row ids the entry holds),
/// `failing` (the ids that do not count, in the stamp's order, or `none`), then per run `screen-<x>`, `settle-<x>` and `facts-<x>` from
/// `measured`. The version named, or the one version a fresh home holds; every line `unread` for a
/// stamp or entry that is absent or not read. Closed words, ids and whole numbers only.
fn stamp_reading(path: &Path, version: Option<&str>) -> Vec<(String, String)> {
    stamp_lines(stamp_entry(path, version).as_ref())
}

/// The stamp's version entry holding a `rows` object: the version named, or the one version a
/// fresh home holds; `None` for a stamp or entry absent or not read.
fn stamp_entry(path: &Path, version: Option<&str>) -> Option<Value> {
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(viola_core::MAX_FRAME)
        .read_to_end(&mut bytes)
        .ok()?;
    let doc = serde_json::from_slice::<Value>(&bytes).ok()?;
    let versions = doc["data"]["versions"].as_object()?;
    let entry = match version {
        Some(version) => versions.get(version),
        None if versions.len() == 1 => versions.values().next(),
        None => None,
    };
    entry.filter(|e| e["rows"].is_object()).cloned()
}

/// [`stamp_reading`]'s lines over one version entry, or all `unread` for none.
fn stamp_lines(entry: Option<&Value>) -> Vec<(String, String)> {
    let line = |k: &str, v: String| (k.to_owned(), v);
    let rows = entry.and_then(|e| e["rows"].as_object());
    let Some((entry, rows)) = entry.zip(rows) else {
        let mut lines: Vec<(String, String)> = [
            "trust-record",
            "browser-tools-prompt",
            "local-command-context",
            "stop-session-crons",
            "permission-request-question",
            "identity-floor",
            "env-unknown",
            "cross-session-prefix",
            "cross-session",
            "sender-tools",
            "send-result",
            "pass-count",
            "rows",
            "failing",
        ]
        .iter()
        .map(|k| line(k, "unread".to_owned()))
        .collect();
        for x in RUN_LETTERS {
            for k in ["screen", "settle", "facts"] {
                lines.push(line(&format!("{k}-{x}"), "unread".to_owned()));
            }
        }
        return lines;
    };
    let word_of = |id: &str| {
        rows.get(id)
            .and_then(Value::as_str)
            .filter(|w| viola_core::is_code_word(w))
            .unwrap_or("absent")
            .to_owned()
    };
    let counting = |id: &str, v: &Value| {
        let word = v.as_str().unwrap_or_default();
        LedgerRow::ALL
            .iter()
            .find(|row| row.id() == id)
            .map_or(word == "pass", |row| counts(*row, word))
    };
    let passed = rows.iter().filter(|(id, v)| counting(id, v)).count();
    let failing: Vec<&str> = rows
        .iter()
        .filter(|(id, v)| !counting(id, v) && viola_core::is_code_word(id))
        .map(|(id, _)| id.as_str())
        .collect();
    let cross = &entry["measured"]["cross_session_probe"];
    let sender_tools = match &cross["sender_tools"] {
        Value::Array(words) => {
            let words: Option<Vec<&str>> = words
                .iter()
                .map(|w| w.as_str().filter(|w| viola_core::is_code_word(w)))
                .collect();
            words.map_or_else(|| "unread".to_owned(), |w| w.join(" "))
        }
        other => code_or_null(other),
    };
    let mut lines = vec![
        line("trust-record", word_of("trust-record")),
        line("browser-tools-prompt", word_of("browser-tools-prompt")),
        line("local-command-context", word_of("local-command-context")),
        line("stop-session-crons", word_of("stop-session-crons")),
        line(
            "permission-request-question",
            word_of("permission-request-question"),
        ),
        line("identity-floor", word_of("identity-floor")),
        line(
            "env-unknown",
            entry["measured"]["env_probe"]["unknown"]
                .as_array()
                .map_or_else(|| "unread".to_owned(), |u| u.len().to_string()),
        ),
        line("cross-session-prefix", word_of("cross-session-prefix")),
        line("cross-session", code_or_null(&cross["outcome"])),
        line("sender-tools", sender_tools),
        line("send-result", code_or_null(&cross["send_result"])),
        line("pass-count", format!("{passed}/{}", rows.len())),
        line("rows", rows.len().to_string()),
        line(
            "failing",
            if failing.is_empty() {
                "none".to_owned()
            } else {
                failing.join(",")
            },
        ),
    ];
    let measured = &entry["measured"];
    for x in RUN_LETTERS {
        lines.push(line(
            &format!("screen-{x}"),
            code_or_null(&measured["first_screen"][x]),
        ));
        lines.push(line(
            &format!("settle-{x}"),
            number_or_null(&measured["first_settle_ms"][x]),
        ));
        lines.push(line(
            &format!("facts-{x}"),
            facts_line(&measured["first_facts"][x]),
        ));
    }
    lines
}

/// A code word as itself, `null` as `null`, anything else `unread`.
fn code_or_null(value: &Value) -> String {
    match value {
        Value::Null => "null".to_owned(),
        Value::String(w) if viola_core::is_code_word(w) => w.clone(),
        _ => "unread".to_owned(),
    }
}

/// A whole number as itself, `null` as `null`, anything else `unread`.
fn number_or_null(value: &Value) -> String {
    match value {
        Value::Null => "null".to_owned(),
        v => v
            .as_u64()
            .map_or_else(|| "unread".to_owned(), |n| n.to_string()),
    }
}

/// A bool as `yes` / `no`, anything else `unread`.
fn yes_no(value: &Value) -> &'static str {
    match value.as_bool() {
        Some(true) => "yes",
        Some(false) => "no",
        None => "unread",
    }
}

/// The closed ids of the stamp's `first_facts` `literals`, in their order.
const LITERAL_IDS: [&str; 4] = ["footer-agents", "footer-cycle", "rule", "prompt"];

/// The literals that stood, `<id>@<row>` comma-joined in [`LITERAL_IDS`]' order, `none` when none
/// stood, `unread` for a map of another shape.
fn literals_word(literals: &Value) -> String {
    let Some(map) = literals.as_object() else {
        return "unread".to_owned();
    };
    let mut stood = Vec::new();
    for id in LITERAL_IDS {
        match map.get(id) {
            Some(Value::Null) => {}
            Some(row) => match row.as_u64() {
                Some(n) => stood.push(format!("{id}@{n}")),
                None => return "unread".to_owned(),
            },
            None => return "unread".to_owned(),
        }
    }
    if stood.is_empty() {
        "none".to_owned()
    } else {
        stood.join(",")
    }
}

/// One run's fact row: `bytes=<n> alive=<yes|no> exit=<n|null> rows=<n|null> box=<yes|no>
/// last=<ms|null> lit=<id@row,…|none> adj=<yes|no> first=<word|null> col=<n|null>`; a run `null`
/// reads `null`, a value of another shape `unread`.
fn facts_line(facts: &Value) -> String {
    match facts {
        Value::Null => "null".to_owned(),
        Value::Object(_) => format!(
            "bytes={} alive={} exit={} rows={} box={} last={} lit={} adj={} first={} col={}",
            number_or_null(&facts["bytes"]),
            yes_no(&facts["alive"]),
            number_or_null(&facts["exit"]),
            number_or_null(&facts["rows"]),
            yes_no(&facts["box_any"]),
            number_or_null(&facts["last_byte_ms"]),
            literals_word(&facts["literals"]),
            yes_no(&facts["rule_above_prompt"]),
            code_or_null(&facts["first_row"]),
            number_or_null(&facts["last_col"]),
        ),
        _ => "unread".to_owned(),
    }
}

fn arm_hold(plan: &Plan, session: &mut Session) {
    first_frame(plan, session);
    while session.exit.is_none() && procs::stop_requested().is_none() {
        session.pump(Duration::from_millis(50));
    }
}

/// The complete lines appended to `path` since `offset`, each with the offset just past it.
fn new_lines(path: &Path, offset: u64) -> Vec<(Value, u64)> {
    let Ok(mut file) = File::open(path) else {
        return Vec::new();
    };
    if file.seek(SeekFrom::Start(offset)).is_err() {
        return Vec::new();
    }
    let mut bytes = Vec::new();
    if file
        .take(viola_core::MAX_FRAME)
        .read_to_end(&mut bytes)
        .is_err()
    {
        return Vec::new();
    }
    let mut lines = Vec::new();
    let mut start = 0;
    while let Some(len) = bytes[start..].iter().position(|&b| b == b'\n') {
        let end = start + len;
        let past = offset + end as u64 + 1;
        lines.push((
            serde_json::from_slice(&bytes[start..end]).unwrap_or(Value::Null),
            past,
        ));
        start = end + 1;
    }
    lines
}

/// Waits for a line of `kind` in the events log, up to `bound`: its data, the offset moved just
/// past it.
fn await_kind(
    events: &Path,
    offset: &mut u64,
    kind: &str,
    bound: Duration,
    session: &mut Session,
) -> Option<Value> {
    let until = Instant::now() + bound;
    while Instant::now() < until && procs::stop_requested().is_none() {
        if let Some((line, past)) = new_lines(events, *offset)
            .into_iter()
            .find(|(l, _)| l["kind"] == kind)
        {
            *offset = past;
            return Some(line["data"].clone());
        }
        session.pump(Duration::from_millis(100));
    }
    None
}

/// The submitted text against the typed one, as one closed word.
fn compare_texts(typed: &str, submitted: &str) -> &'static str {
    if submitted == typed {
        "equal"
    } else if submitted == typed.trim_start() {
        "leading-trimmed"
    } else if submitted == typed.trim_end() {
        "trailing-trimmed"
    } else {
        "inner-changed"
    }
}

/// The send's reply as one word: `ok` for an `ok` read back (it holds `submitted_at`),
/// `unconfirmable` for an `ok` holding `"confirmed": false`, or `<refusal>:<detail>` of closed code
/// words.
fn send_word(output: Option<&Output>) -> String {
    let Some(output) = output else {
        return "send-unfinished".to_owned();
    };
    let doc: Value = serde_json::from_slice(&output.stdout).unwrap_or(Value::Null);
    if let Some(ok) = doc.get("ok") {
        return if ok.get("submitted_at").is_some() {
            "ok"
        } else if ok["confirmed"] == Value::Bool(false) {
            "unconfirmable"
        } else {
            "unknown"
        }
        .to_owned();
    }
    let word = |v: &Value| {
        v.as_str()
            .filter(|w| viola_core::is_code_word(w))
            .unwrap_or("unknown")
            .to_owned()
    };
    let head = doc.get("refusal").or_else(|| doc.get("error"));
    match (head, doc.get("detail")) {
        (Some(h), Some(d)) if d.is_string() => format!("{}:{}", word(h), word(d)),
        (Some(h), _) => word(h),
        _ => "unknown".to_owned(),
    }
}

fn arm_r2(
    plan: &Plan,
    scratch: &Scratch,
    env: &[(OsString, OsString)],
    session: &mut Session,
    summary: &mut Summary,
) {
    let first = first_frame(plan, session);
    record_reading(summary, &first);
    summary.put("keys", "none");
    if first.trust_shown() || !first.is_box_up() {
        summary.put("refused", "shape");
        return;
    }
    let (Some(vhome), Some(viola)) = (&scratch.vhome, &plan.viola) else {
        return;
    };
    let events = vhome.join("instances").join(R2_NAME).join("events.ndjson");
    let mut offset = 0;
    let Some(started) = await_kind(&events, &mut offset, "session-start", plan.settle, session)
    else {
        summary.put("refused", "no-session-start");
        return;
    };
    session.learn_id(&started);
    let texts = scratch.root.join("texts");
    if viola_state::fs::create_private_dir(&texts).is_err() {
        summary.put("refused", "texts");
        return;
    }
    for (n, text) in R2_TEXTS.iter().enumerate() {
        let key = format!("send-{}", n + 1);
        let file = texts.join(format!("{}.txt", n + 1));
        if viola_state::fs::replace_private(&file, text.as_bytes(), viola_state::fs::FILE_MODE)
            .is_err()
        {
            summary.put(&key, "unwritten");
            continue;
        }
        let mut command = Command::new(viola);
        command
            .arg("--home")
            .arg(vhome)
            .args(["send", R2_NAME, "--json", "--file"])
            .arg(&file)
            .current_dir(&scratch.cwd)
            .env_clear()
            .envs(env.iter().map(|(k, v)| (k, v)))
            .stdin(Stdio::null());
        let reply = bounded(command, SEND_BOUND);
        let sent = send_word(reply.as_ref());
        summary.put(&format!("{key}-reply"), sent.clone());
        let submitted = await_kind(
            &events,
            &mut offset,
            "prompt-submitted",
            SUBMIT_BOUND,
            session,
        );
        let word = match submitted.as_ref().and_then(|d| d["text"].as_str()) {
            Some(got) => compare_texts(&typed_text(text), got).to_owned(),
            None => format!("not-delivered:{sent}"),
        };
        summary.put(&key, word);
        session.keep(&key);
        if submitted.is_some()
            && await_kind(&events, &mut offset, "turn-ended", TURN_BOUND, session).is_none()
        {
            summary.put(&format!("{key}-turn"), "unended");
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_submitted_text_compares_to_its_closed_word() {
        assert_eq!(compare_texts("  a", "  a"), "equal");
        assert_eq!(compare_texts("  a", "a"), "leading-trimmed");
        assert_eq!(compare_texts("a \t", "a"), "trailing-trimmed");
        assert_eq!(compare_texts("a  b\nc", "a b c"), "inner-changed");
    }

    #[test]
    fn the_cli_word_is_the_version_token_the_binary_printed() {
        assert_eq!(version_token("2.1.325 (Claude Code)"), Some("2.1.325"));
        assert_eq!(version_token("claude 2.1.326"), Some("2.1.326"));
        assert_eq!(version_token("2.1 (Claude Code)"), None);
        assert_eq!(version_token("v2.1.325x"), None);
    }

    #[test]
    fn the_arm_words_and_labels_parse() {
        assert_eq!(Arm::parse("r1"), Some(Arm::R1));
        assert_eq!(Arm::parse("live"), None);
        assert_eq!(Arm::of_label("R2-2"), Some(Arm::R2));
        assert_eq!(Arm::parse("r3b"), Some(Arm::R3B));
        assert_eq!(Arm::parse("r3"), Some(Arm::R3));
        assert_eq!(Arm::parse("im"), Some(Arm::IM));
        for (label, arm) in [
            ("R3B", Arm::R3B),
            ("R3B-2", Arm::R3B),
            ("R3", Arm::R3),
            ("R3-2", Arm::R3),
            ("R3-326", Arm::R3),
            ("R3D", Arm::R3),
            ("IM", Arm::IM),
            ("IM-2", Arm::IM),
        ] {
            assert_eq!(Arm::of_label(label), Some(arm), "{label}");
        }
        assert_eq!(Arm::of_label("R3-3"), None);
        assert_eq!(Arm::parse("v"), Some(Arm::V));
        assert_eq!(Arm::of_label("S0"), Some(Arm::V));
        assert_eq!(Arm::of_label("S0-2"), Some(Arm::V));
        assert_eq!(Arm::of_label("S0-3"), None);
        for label in ["S0R", "S0R-2", "S0R-3"] {
            assert_eq!(Arm::of_label(label), Some(Arm::V), "{label}");
        }
        assert_eq!(Arm::of_label("S0R-4"), None);
        for label in ["S0B", "S0B-2"] {
            assert_eq!(Arm::of_label(label), Some(Arm::V), "{label}");
        }
        assert_eq!(Arm::of_label("S0B-3"), None);
        assert_eq!(Arm::parse("vc"), Some(Arm::VC));
        assert_eq!(Arm::of_label("S0C"), Some(Arm::VC));
        assert_eq!(Arm::of_label("S0C-2"), None);
        assert!(!Arm::VC.has_vhome() && Arm::VC.wrapped().is_none() && Arm::VC.trusted());
        assert_eq!(Arm::VC.pty_size(), Size::DEFAULT);
        assert_eq!(Arm::V.pty_size().cols, screen::COLS);
        assert!(Arm::V.has_vhome() && Arm::V.wrapped().is_none());
        assert!(Arm::R2.has_vhome() && !Arm::IM.has_vhome());
    }

    /// `BP` and its spare `BP-2` start the arm whose seed leaves the browser-tools key out, `BK` its
    /// control; both are verify arms, and only `VP`'s seed drops the key.
    #[test]
    fn browser_tools_arms_parse_and_take_their_labels() {
        assert_eq!(Arm::parse("vp"), Some(Arm::VP));
        assert_eq!(Arm::parse("vk"), Some(Arm::VK));
        for (label, arm) in [("BP", Arm::VP), ("BP-2", Arm::VP), ("BK", Arm::VK)] {
            assert_eq!(Arm::of_label(label), Some(arm), "{label}");
        }
        for label in ["BP-3", "BK-2", "BPK"] {
            assert_eq!(Arm::of_label(label), None, "{label}");
        }
        for arm in [Arm::VP, Arm::VK] {
            assert!(arm.verifies() && arm.has_vhome() && arm.wrapped().is_none());
            assert!(arm.trusted() && arm.verify_seed() && arm.marker_seed());
            assert_eq!(arm.pty_size().cols, screen::COLS);
            assert_eq!(Arm::parse(arm.word()), Some(arm));
        }
        assert!(!Arm::VP.browser_tools_seed());
        for arm in [Arm::V, Arm::VK, Arm::VC, Arm::TS, Arm::TC] {
            assert!(arm.browser_tools_seed(), "{}", arm.word());
        }
        assert!(Arm::V.verifies() && !Arm::VC.verifies() && !Arm::TS.verifies());
    }

    /// `R4` and its spare `R4-2`, and `PQ` and its spare `PQ-2`, start the recording arm, `R4M`
    /// alone the MCP re-record.
    #[test]
    fn the_recording_labels_take_their_arms_and_properties() {
        for (label, arm) in [
            ("R4", Some(Arm::VR)),
            ("R4-2", Some(Arm::VR)),
            ("PQ", Some(Arm::VR)),
            ("PQ-2", Some(Arm::VR)),
            ("HF", Some(Arm::VR)),
            ("HF-2", Some(Arm::VR)),
            ("HG", Some(Arm::VR)),
            ("XS", Some(Arm::VR)),
            ("XS-2", Some(Arm::VR)),
            ("XS-3", None),
            ("HF-3", None),
            ("HG-2", None),
            ("R4M", Some(Arm::MT)),
            ("R4-3", None),
            ("R4M-2", None),
        ] {
            assert_eq!(Arm::of_label(label), arm, "{label}");
        }
        for (label, word, arm) in [("vr", "vr", Arm::VR), ("mt", "mt", Arm::MT)] {
            assert_eq!(Arm::parse(word), Some(arm), "{label}");
            assert_eq!(arm.word(), word, "{label}");
        }
        for (label, arm, vhome, verify_seed, marker_seed, trusted, verifies) in [
            ("vr", Arm::VR, true, true, true, true, true),
            ("mt", Arm::MT, true, true, false, false, false),
        ] {
            assert_eq!(arm.has_vhome(), vhome, "{label} vhome");
            assert_eq!(arm.verify_seed(), verify_seed, "{label} verify seed");
            assert_eq!(arm.marker_seed(), marker_seed, "{label} marker seed");
            assert_eq!(arm.trusted(), trusted, "{label} trusted");
            assert_eq!(arm.verifies(), verifies, "{label} verifies");
            assert_eq!(arm.wrapped(), None, "{label} wrapped");
        }
        assert!(
            Arm::VR.browser_tools_seed(),
            "the browser-tools key seeded off"
        );
    }

    /// `SF` and its spare `SF-2` start the contained StopFailure reading, wrapped as `CX` is.
    #[test]
    fn the_stop_failure_labels_take_their_arm_and_properties() {
        for (label, arm) in [
            ("SF", Some(Arm::SF)),
            ("SF-2", Some(Arm::SF)),
            ("SF-3", None),
        ] {
            assert_eq!(Arm::of_label(label), arm, "{label}");
        }
        assert_eq!(Arm::parse("sf"), Some(Arm::SF));
        assert_eq!(Arm::SF.word(), "sf");
        assert_eq!(Arm::SF.wrapped(), Some("sf-probe"));
        assert!(Arm::SF.has_vhome() && Arm::SF.trusted() && Arm::SF.marker_seed());
        assert!(!Arm::SF.verifies() && !Arm::SF.verify_seed() && !Arm::SF.sentinel_seed());
    }

    /// `MB` and `MB8` (the long call) and `MC` (the cut call) start the MCP bound arm, one spare
    /// each; the arm wraps `rig-mb` in a trusted cwd with no verify or marker seed.
    #[test]
    fn the_mcp_bound_labels_take_their_arm_and_properties() {
        for (label, arm) in [
            ("MB", Some(Arm::MB)),
            ("MB-2", Some(Arm::MB)),
            ("MB8", Some(Arm::MB)),
            ("MB8-2", Some(Arm::MB)),
            ("MC", Some(Arm::MB)),
            ("MC-2", Some(Arm::MB)),
            ("MB-3", None),
            ("MC-3", None),
            ("MB8-3", None),
        ] {
            assert_eq!(Arm::of_label(label), arm, "{label}");
        }
        assert_eq!(Arm::parse("mb"), Some(Arm::MB));
        assert_eq!(Arm::MB.word(), "mb");
        assert_eq!(Arm::MB.wrapped(), Some("rig-mb"));
        assert!(Arm::MB.has_vhome() && Arm::MB.trusted());
        assert!(!Arm::MB.verifies() && !Arm::MB.verify_seed() && !Arm::MB.marker_seed());
        assert!(!Arm::MB.sentinel_seed());
        for (label, shape) in [
            ("MB", mcpcall::Shape::Long),
            ("MB-2", mcpcall::Shape::Long),
            ("MB8", mcpcall::Shape::Long),
            ("MB8-2", mcpcall::Shape::Long),
            ("rehearse-MB", mcpcall::Shape::Long),
            ("MC", mcpcall::Shape::Cut),
            ("MC-2", mcpcall::Shape::Cut),
            ("rehearse-MC", mcpcall::Shape::Cut),
        ] {
            assert_eq!(mb_shape(label), shape, "{label}");
        }
    }

    /// The private MCP config: one stdio server `viola`, `viola mcp` on the home, an empty env, and
    /// the per-server `timeout` 5000 on the cut call alone.
    #[test]
    fn the_mcp_bound_config_takes_its_timeout_on_the_cut_call_alone() {
        let viola = Path::new("/v/viola");
        let vhome = Path::new("/s/vhome");
        let long = mb_config_doc(viola, vhome, false);
        assert_eq!(
            long,
            json!({"mcpServers": {"viola": {
                "type": "stdio",
                "command": "/v/viola",
                "args": ["--home", "/s/vhome", "mcp"],
                "env": {},
            }}})
        );
        let cut = mb_config_doc(viola, vhome, true);
        assert_eq!(cut["mcpServers"]["viola"]["timeout"], json!(5000));
        assert_eq!(
            cut["mcpServers"]["viola"]["args"],
            long["mcpServers"]["viola"]["args"]
        );
    }

    #[test]
    fn the_net_ns_word_reads_own_shared_or_unread() {
        let rig = Some("net:[1]");
        for (label, rig, wrapper, child, word) in [
            ("both own", rig, Some("net:[2]"), Some("net:[2]"), "own"),
            (
                "the child shared",
                rig,
                Some("net:[2]"),
                Some("net:[1]"),
                "shared",
            ),
            ("the wrapper shared", rig, Some("net:[1]"), None, "shared"),
            ("one unread", rig, Some("net:[2]"), None, "unread"),
            (
                "the rig unread",
                None,
                Some("net:[2]"),
                Some("net:[2]"),
                "unread",
            ),
        ] {
            assert_eq!(net_ns_word(rig, wrapper, child), word, "{label}");
        }
    }

    #[test]
    fn the_turn_end_words_read_a_cause_its_absence_and_no_line() {
        let failed = json!({"cause": "server-error", "last_assistant_message": null});
        assert_eq!(
            turn_end_words(Some(&failed)),
            ("stop-failure", "server-error".to_owned())
        );
        let stopped = json!({"last_assistant_message": "hi", "background_tasks": null});
        assert_eq!(turn_end_words(Some(&stopped)), ("stop", "none".to_owned()));
        assert_eq!(turn_end_words(None), ("none", "none".to_owned()));
    }

    #[test]
    fn the_unknown_value_lines_count_complete_matching_lines_alone() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file = dir.path().join("hook-sf-probe.ndjson");
        let lines = [
            json!({"event": "parse-rejected", "detail": "unknown-value", "count": 1}).to_string(),
            json!({"event": "parse-rejected", "detail": "oversize"}).to_string(),
        ];
        let torn = r#"{"event":"parse-rejected","detail":"unknown-value""#;
        fs::write(&file, format!("{}\n{}\n{torn}", lines[0], lines[1])).expect("role file");
        assert_eq!(unknown_value_lines(&file), Some(1));
        assert_eq!(unknown_value_lines(&dir.path().join("gone")), None);
    }

    #[test]
    fn the_captured_word_maps_to_the_cause_through_the_adapter() {
        for (label, captured, cause, word) in [
            ("a word of the 13", "server_error", "server-error", "yes"),
            ("another cause", "server_error", "rate-limited", "no"),
            ("other", "other", "api-error", "yes"),
            ("absent", "absent", "api-error", "yes"),
            ("unread", "unread", "api-error", "unread"),
        ] {
            assert_eq!(cause_matches(captured, cause), word, "{label}");
        }
        assert_eq!(told_apart("dim", "plain"), "yes");
        assert_eq!(told_apart("plain", "plain"), "no");
        assert_eq!(told_apart("unread (no-cell)", "plain"), "unread");
    }

    /// `L1` and its spare `L1-2` start the real-home verify, `L2` alone the `/context` reading.
    #[test]
    fn the_real_home_and_context_labels_take_their_arms_and_properties() {
        for (label, arm) in [
            ("L1", Some(Arm::VH)),
            ("L1-2", Some(Arm::VH)),
            ("L2", Some(Arm::CX)),
            ("L1-3", None),
            ("L2-2", None),
        ] {
            assert_eq!(Arm::of_label(label), arm, "{label}");
        }
        for (label, word, arm) in [("vh", "vh", Arm::VH), ("cx", "cx", Arm::CX)] {
            assert_eq!(Arm::parse(word), Some(arm), "{label}");
            assert_eq!(arm.word(), word, "{label}");
        }
        for (label, arm, vhome, wrapped, verifies, verify_seed, marker_seed, trusted) in [
            ("vh", Arm::VH, false, None, false, false, false, false),
            (
                "cx",
                Arm::CX,
                true,
                Some("rig-cx"),
                false,
                false,
                true,
                true,
            ),
        ] {
            assert_eq!(arm.has_vhome(), vhome, "{label} vhome");
            assert_eq!(arm.wrapped(), wrapped, "{label} wrapped");
            assert_eq!(arm.verifies(), verifies, "{label} verifies");
            assert_eq!(arm.verify_seed(), verify_seed, "{label} verify seed");
            assert_eq!(arm.marker_seed(), marker_seed, "{label} marker seed");
            assert_eq!(arm.trusted(), trusted, "{label} trusted");
            assert!(!arm.sentinel_seed(), "{label} sentinel seed");
        }
        assert!(Arm::CX.browser_tools_seed(), "the browser-tools key off");
    }

    #[test]
    fn the_kept_stamp_labels_take_their_arms_shapes_and_files() {
        let keep = |f| Some(StampShape::Keep(f));
        let seed = |f| Some(StampShape::Seed(f));
        for (label, arm, shape) in [
            ("CS", Some(Arm::V), keep("context-stamp.json")),
            ("CS-2", Some(Arm::V), keep("context-stamp.json")),
            ("CC", Some(Arm::CX), seed("context-stamp.json")),
            ("CC-2", Some(Arm::CX), seed("context-stamp.json")),
            ("WS", Some(Arm::V), keep("wake-stamp.json")),
            ("PQ", Some(Arm::VR), keep("question-stamp.json")),
            ("PQ-2", Some(Arm::VR), keep("question-stamp.json")),
            ("HF", Some(Arm::VR), keep("floor-stamp.json")),
            ("HF-2", Some(Arm::VR), keep("floor-stamp.json")),
            ("HG", Some(Arm::VR), keep("floor-stamp-2.json")),
            ("XS", Some(Arm::VR), keep("cross-stamp.json")),
            ("XS-2", Some(Arm::VR), keep("cross-stamp-2.json")),
            ("XS-3", None, None),
            ("HF-3", None, None),
            ("R4", Some(Arm::VR), None),
            ("R3W", Some(Arm::R3), seed("wake-stamp.json")),
            ("R3W-2", Some(Arm::R3), seed("wake-stamp.json")),
            ("R3WB", Some(Arm::R3), seed("wake-stamp.json")),
            ("HB", Some(Arm::HB), None),
            ("HB-2", Some(Arm::HB), None),
            ("L2", Some(Arm::CX), None),
            ("S0", Some(Arm::V), None),
            ("R3", Some(Arm::R3), None),
            ("CS-3", None, None),
            ("CC-3", None, None),
            ("WS-2", None, None),
            ("HB-3", None, None),
            ("R3W-3", None, None),
            ("PQ-3", None, None),
        ] {
            assert_eq!(Arm::of_label(label), arm, "{label}");
            assert_eq!(StampShape::of(label), shape, "{label}");
        }
        for (label, shape) in [
            (REHEARSE_CS, keep("context-stamp.json")),
            (REHEARSE_CC, seed("context-stamp.json")),
            (REHEARSE_WS, keep("wake-stamp.json")),
            (REHEARSE_R3W, seed("wake-stamp.json")),
            ("rehearse-CX", None),
            ("rehearse-R3", None),
            ("rehearse-HB", None),
        ] {
            assert_eq!(StampShape::of(label), shape, "{label}");
        }
        assert_eq!(StampShape::keeps("WS"), Some("wake-stamp.json"));
        assert_eq!(StampShape::keeps("PQ"), Some("question-stamp.json"));
        assert!(!seeds_stamp("PQ"));
        assert_eq!(StampShape::keeps("R3W"), None);
        assert_eq!(StampShape::seeds("R3W"), Some("wake-stamp.json"));
        assert!(seeds_stamp("CC") && seeds_stamp("R3W") && !seeds_stamp("WS"));
        assert!(seeds_stamp("R3WB"));
    }

    /// The pair `viola run` takes before `--`: `--model haiku` for exactly the arms `run_child`
    /// wraps, nothing for `MB` (the fake agent wrapped) and every unwrapped arm.
    #[test]
    fn the_wrapped_arms_hand_viola_run_the_pair_and_no_other_arm_does() {
        let pair = vec!["--model".to_owned(), "haiku".to_owned()];
        let words = [
            "r1", "r2", "hold", "r3b", "r3", "im", "v", "vp", "vk", "vc", "ts", "tc", "vr", "mt",
            "vh", "cx", "sf", "hb", "kr", "av", "mb",
        ];
        for word in words {
            let arm = Arm::parse(word).expect("an arm word");
            let want = if matches!(
                arm,
                Arm::R2 | Arm::R3B | Arm::R3 | Arm::CX | Arm::SF | Arm::AV
            ) {
                pair.clone()
            } else {
                Vec::new()
            };
            assert_eq!(arm.run_pair(), want, "{word}");
        }
        assert_eq!(handed_model(&Arm::R3.run_pair()), "haiku");
        assert_eq!(handed_model(&Arm::MB.run_pair()), "none");
    }

    /// `AV` and its spare `AV-2` start the start's-own-verify arm: wrapped, trusted, seeded as
    /// the verify arm's cwd and config, keeping and seeding no stamp; it runs no verify itself.
    #[test]
    fn the_av_labels_take_their_arm_and_properties() {
        for (label, arm, shape) in [
            ("AV", Some(Arm::AV), None),
            ("AV-2", Some(Arm::AV), None),
            ("AV-3", None, None),
        ] {
            assert_eq!(Arm::of_label(label), arm, "{label}");
            assert_eq!(StampShape::of(label), shape, "{label}");
        }
        assert_eq!(Arm::parse("av"), Some(Arm::AV));
        assert_eq!(Arm::AV.word(), "av");
        assert_eq!(Arm::AV.wrapped(), Some(AV_NAME));
        assert!(Arm::AV.has_vhome() && Arm::AV.trusted());
        assert!(Arm::AV.verify_seed() && Arm::AV.marker_seed());
        assert!(Arm::AV.browser_tools_seed());
        assert!(!Arm::AV.verifies() && !Arm::AV.sentinel_seed());
    }

    fn av_entry(words: &[(LedgerRow, &str)]) -> Value {
        let rows: serde_json::Map<String, Value> = words
            .iter()
            .map(|(row, word)| (row.id().to_owned(), json!(word)))
            .collect();
        json!({"rows": rows})
    }

    /// Each `AV` line reads apart from the others: a red entry still reads `stamp-ids: all` and
    /// `verdict-match: yes` against an unverified snapshot.
    #[test]
    fn the_av_lines_read_every_atom_apart() {
        let relied = LedgerRow::relied();
        let words = |fail: Option<LedgerRow>| -> Vec<(LedgerRow, &str)> {
            relied
                .iter()
                .map(|r| {
                    let word = if Some(*r) == fail {
                        "fail"
                    } else if *r == LedgerRow::BrowserToolsPrompt {
                        "absent"
                    } else {
                        "pass"
                    };
                    (*r, word)
                })
                .collect()
        };
        let read = |lines: Vec<(String, String)>| -> Vec<String> {
            lines
                .into_iter()
                .map(|(k, v)| format!("{k}: {v}"))
                .collect()
        };
        let green = av_entry(&words(None));
        assert_eq!(
            read(av_lines(Some(&green), 1, Some(true))),
            [
                "auto-verify-pairs: 1",
                "stamp-ids: all",
                "stamp-verdict: verified",
                "failing: none",
                "verdict-match: yes",
                "snapshot: read",
            ]
        );
        let red = av_entry(&words(Some(LedgerRow::LocalCommandEcho)));
        assert_eq!(
            read(av_lines(Some(&red), 1, Some(false))),
            [
                "auto-verify-pairs: 1",
                "stamp-ids: all",
                "stamp-verdict: unverified",
                "failing: local-command-echo",
                "verdict-match: yes",
                "snapshot: read",
            ]
        );
        assert!(
            read(av_lines(Some(&red), 1, Some(true))).contains(&"verdict-match: no".to_owned())
        );
        let mut short = words(None);
        short.pop();
        let short = av_entry(&short);
        let lines = read(av_lines(Some(&short), 2, None));
        for want in [
            "auto-verify-pairs: 2",
            "stamp-ids: short",
            "stamp-verdict: unverified",
            "verdict-match: no",
            "snapshot: unread",
        ] {
            assert!(lines.contains(&want.to_owned()), "{want} in {lines:?}");
        }
        let absent = read(av_lines(None, 0, Some(false)));
        assert!(absent.contains(&"stamp-ids: absent".to_owned()));
        assert!(absent.contains(&"verdict-match: yes".to_owned()));
    }

    #[test]
    fn auto_verify_starts_count_the_start_lines_of_that_subject_alone() {
        let log = concat!(
            r#"{"event":"process-start","subject":"self"}"#,
            "\n",
            r#"{"event":"process-start","subject":"auto-verify"}"#,
            "\n",
            r#"{"event":"process-exit","subject":"auto-verify"}"#,
            "\n",
            "torn",
        );
        assert_eq!(auto_verify_starts(log.as_bytes()), 1);
        assert_eq!(auto_verify_starts(b""), 0);
    }

    #[test]
    fn the_hb_arm_is_unwrapped_trusted_and_marker_seeded_with_no_viola_home() {
        assert_eq!(Arm::parse("hb"), Some(Arm::HB));
        assert_eq!(Arm::HB.word(), "hb");
        assert_eq!(Arm::HB.wrapped(), None);
        assert!(!Arm::HB.has_vhome());
        assert!(Arm::HB.trusted());
        assert!(Arm::HB.marker_seed());
        assert!(!Arm::HB.verify_seed());
        assert!(!Arm::HB.sentinel_seed());
    }

    #[test]
    fn the_kr_labels_take_the_unwrapped_trusted_marker_seeded_arm() {
        for (label, arm) in [
            ("KR", Some(Arm::KR)),
            ("KR-2", Some(Arm::KR)),
            ("KR8", Some(Arm::KR)),
            ("KR8-2", Some(Arm::KR)),
            ("KR-3", None),
            ("KR8-3", None),
            ("KR9", None),
        ] {
            assert_eq!(Arm::of_label(label), arm, "{label}");
            assert_eq!(StampShape::of(label), None, "{label}");
        }
        assert_eq!(Arm::parse("kr"), Some(Arm::KR));
        assert_eq!(Arm::KR.word(), "kr");
        assert_eq!(Arm::KR.wrapped(), None);
        assert!(!Arm::KR.has_vhome() && !Arm::KR.verifies());
        assert!(Arm::KR.trusted() && Arm::KR.marker_seed());
        assert!(!Arm::KR.verify_seed() && !Arm::KR.sentinel_seed());
        assert!(Arm::KR.browser_tools_seed());
        assert_eq!(
            Arm::KR.pty_size(),
            Size {
                cols: 210,
                rows: 45
            }
        );
    }

    #[test]
    fn the_kr_schedule_interleaves_its_delays_four_each_and_changes_width_every_round() {
        let delays: Vec<u128> = (1..=KR_ROUNDS).map(|n| kr_delay(n).as_millis()).collect();
        assert_eq!(delays, [0, 20, 100, 0, 20, 100, 0, 20, 100, 0, 20, 100]);
        for ms in [0, 20, 100] {
            assert_eq!(delays.iter().filter(|&&d| d == ms).count(), 4, "{ms} ms");
        }
        assert_eq!(kr_size(1), (40, 180));
        assert_eq!(kr_size(2), (45, 210));
        for n in 1..KR_ROUNDS {
            assert_ne!(kr_size(n).1, kr_size(n + 1).1, "round {n}");
        }
    }

    #[test]
    fn each_kr_round_and_reading_word_comes_from_attribute_words() {
        for (label, first, again, want) in [
            ("kept at once", "plain", None, "kept"),
            ("kept late", "inverse", Some("plain"), "kept"),
            ("lost", "inverse", Some("inverse"), "lost"),
            ("unread with no box", "unread (no-box)", None, "unread"),
            ("unread on a third word", "dim", None, "unread"),
            (
                "unread on a late third word",
                "inverse",
                Some("dim"),
                "unread",
            ),
        ] {
            assert_eq!(
                kr_round_word("plain", "inverse", first, again),
                want,
                "{label}"
            );
        }
        for (label, kept, lost, unread, want) in [
            ("every round kept", 12, 0, 0, "kept"),
            ("one lost", 11, 1, 0, "lost"),
            ("lost beside unread", 9, 1, 2, "lost"),
            ("one unread", 11, 0, 1, "unverified"),
            ("cut short", 3, 0, 0, "unverified"),
        ] {
            assert_eq!(kr_reading(kept, lost, unread), want, "{label}");
        }
        for (label, typed, hint, want) in [
            ("apart", "plain", "inverse", "told-apart"),
            (
                "apart from an unread hint",
                "plain",
                "unread (no-cell)",
                "told-apart",
            ),
            ("equal", "plain", "plain", "confounded"),
            ("typed unread", "unread (no-box)", "inverse", "confounded"),
        ] {
            assert_eq!(kr_control(typed, hint), want, "{label}");
        }
    }

    #[test]
    fn the_kr_tally_puts_its_closed_words_and_the_whole_start_rule_reads_them() {
        let mut tally = KrTally::default();
        for n in 1..=KR_ROUNDS {
            tally.rounds = n;
            tally.count(n, if n == 2 || n == 5 { "lost" } else { "kept" });
        }
        let mut summary = Summary::default();
        summary.put("control", "told-apart");
        tally.put(&mut summary);
        let got: Vec<String> = summary.0.iter().map(|(k, v)| format!("{k}: {v}")).collect();
        assert_eq!(
            got,
            [
                "control: told-apart",
                "rounds: 12",
                "kept: 10/12",
                "lost: 2/12",
                "unread: 0/12",
                "kept-0ms: 4/4",
                "kept-20ms: 2/4",
                "kept-100ms: 4/4",
                "lost-at: 20ms,20ms",
                "kr-reading: lost",
                "sizes: 210x45-180x40",
                "dirty-box: none",
                "late-redraw: 0",
            ]
        );
        assert!(kr_whole(&summary), "a lost reading ends a whole start");
        let mut dirty = KrTally {
            rounds: 3,
            dirty_box: Some(4),
            ..KrTally::default()
        };
        for n in 1..=3 {
            dirty.count(n, "kept");
        }
        dirty.refusal = Some("key-not-ready");
        let mut cut = Summary::default();
        cut.put("control", "told-apart");
        dirty.put(&mut cut);
        assert_eq!(cut.get("kr-reading"), Some("unverified"));
        assert_eq!(cut.get("dirty-box"), Some("4"));
        assert_eq!(cut.get("lost-at"), Some("none"));
        assert_eq!(cut.get("key-refusal"), Some("key-not-ready"));
        assert!(!kr_whole(&cut), "a cut start is not whole");
        let mut confounded = Summary::default();
        confounded.put("control", "confounded");
        tally.put(&mut confounded);
        assert!(!kr_whole(&confounded), "a confounded control is not whole");
        let mut late = KrTally::default();
        for n in 1..=KR_ROUNDS {
            late.rounds = n;
            late.count(n, "kept");
        }
        late.late_redraws = 1;
        let mut read = Summary::default();
        late.put(&mut read);
        assert_eq!(read.get("late-redraw"), Some("1"));
        assert_eq!(read.get("dirty-box"), Some("none"));
        assert_eq!(read.get("kr-reading"), Some("kept"));
    }

    #[test]
    fn the_kr_box_word_tells_a_late_redraw_from_a_dirty_box() {
        for (label, first, again, want) in [
            ("clean at once", "inverse", None, "clean"),
            (
                "clean at the re-read",
                "plain",
                Some("inverse"),
                "late-redraw",
            ),
            ("dirty on both", "plain", Some("plain"), "dirty"),
            ("dirty on a third word", "plain", Some("dim"), "dirty"),
            ("dirty with no re-read", "plain", None, "dirty"),
        ] {
            assert_eq!(kr_box_word("inverse", first, again), want, "{label}");
        }
    }

    #[test]
    fn a_byte_drained_before_the_key_never_settles_it() {
        let byte = Instant::now();
        let mark = byte + Duration::from_millis(5);
        for quiet_ms in [0, 400, 60_000] {
            let now = mark + Duration::from_secs(120);
            assert!(
                !settled_after(byte, Some(mark), now, Duration::from_millis(quiet_ms)),
                "{quiet_ms} ms"
            );
        }
        assert!(
            !settled_after(mark, Some(mark), mark + QUIET, QUIET),
            "a byte at the mark is not after it"
        );
    }

    #[test]
    fn a_byte_after_the_key_settles_once_quiet() {
        let mark = Instant::now();
        let byte = mark + Duration::from_millis(30);
        let quiet = Duration::from_millis(100);
        assert!(!settled_after(byte, Some(mark), byte, quiet));
        assert!(!settled_after(
            byte,
            Some(mark),
            byte + Duration::from_millis(99),
            quiet
        ));
        assert!(settled_after(byte, Some(mark), byte + quiet, quiet));
    }

    #[test]
    fn no_mark_settles_on_quiet_alone() {
        let byte = Instant::now();
        assert!(!settled_after(
            byte,
            None,
            byte + Duration::from_millis(399),
            QUIET
        ));
        assert!(settled_after(byte, None, byte + QUIET, QUIET));
    }

    #[test]
    fn the_kr_seam_reads_withheld_and_late_rounds_and_refuses_any_other_form() {
        for (word, want) in [
            ("withheld:1", Some(KrSeam::Withheld(1))),
            ("withheld:11", Some(KrSeam::Withheld(11))),
            ("late:3", Some(KrSeam::Late(3))),
            ("late:0", None),
            ("late:12", None),
            ("x:3", None),
            ("late", None),
            ("late:", None),
            ("late:-1", None),
            ("", None),
        ] {
            assert_eq!(KrSeam::parse(word), want, "{word}");
        }
        assert!(KrSeam::Late(3).withholds(3) && !KrSeam::Late(3).withholds(4));
        assert!(KrSeam::Withheld(2).withholds(2) && !KrSeam::Withheld(2).withholds(1));
    }

    #[test]
    fn the_quiet_option_reads_one_to_four_hundred_ms() {
        for (ms, want) in [
            (None, Some(QUIET)),
            (Some(100), Some(Duration::from_millis(100))),
            (Some(400), Some(Duration::from_millis(400))),
            (Some(99), None),
            (Some(401), None),
        ] {
            assert_eq!(quiet_of(ms), want, "{ms:?}");
        }
    }

    /// The floor's doc pin: 24 rows, `stop-session-crons` beside `stop-message`, which read the same
    /// Stop capture, `permission-request-question` beside the question rows of Run C, and the
    /// identity-floor row of Run B.
    #[test]
    fn the_floor_rows_are_every_relied_row_but_four() {
        assert_eq!(FLOOR_ROWS.len(), 25);
        assert!(FLOOR_ROWS.contains(&"identity-floor"));
        assert!(FLOOR_ROWS.contains(&"cross-session-prefix"));
        assert!(FLOOR_ROWS.contains(&"stop-message") && FLOOR_ROWS.contains(&"stop-session-crons"));
        let floor: Vec<&str> = FLOOR_ROWS.to_vec();
        let rest: Vec<&str> = LedgerRow::relied()
            .into_iter()
            .map(LedgerRow::id)
            .filter(|id| !floor.contains(id))
            .collect();
        assert_eq!(
            rest,
            [
                "local-command-echo",
                "trust-record",
                "browser-tools-prompt",
                "local-command-context"
            ]
        );
    }

    #[test]
    fn config_top_reads_plain_names_and_their_file_counts_only() {
        let base = tempfile::tempdir().expect("tempdir");
        let config = base.path().join("config");
        fs::create_dir_all(config.join("projects").join("-tmp-x")).expect("dirs");
        fs::write(config.join("projects").join("-tmp-x").join("a.jsonl"), "{}").expect("a");
        fs::write(config.join("projects").join("-tmp-x").join("b.jsonl"), "{}").expect("b");
        fs::write(config.join(".claude.json"), "{}").expect("config");
        fs::create_dir_all(config.join("has space")).expect("other");
        fs::create_dir_all(config.join("empty")).expect("empty");
        let top = config_top(&config);
        assert_eq!(top, ".claude.json(1),empty(0),other(0),projects(2)");
        assert!(!top.contains('/'), "{top}");
        let empty = base.path().join("none");
        fs::create_dir_all(&empty).expect("empty config");
        assert_eq!(config_top(&empty), "none");
        assert_eq!(config_top(&base.path().join("absent")), "unread");
        assert_eq!(plain_name(std::ffi::OsStr::new(&"a".repeat(41))), "other");
        assert_eq!(plain_name(std::ffi::OsStr::new("a.b_c-1")), "a.b_c-1");
    }

    #[test]
    fn the_hint_attr_counts_and_their_telling_apart() {
        let cells = vec!["dim".to_owned(), "dim".to_owned(), "bold".to_owned()];
        assert_eq!(attr_counts(&cells), "dim(2),bold(1)");
        assert_eq!(hints_told_apart(&Ok(cells.clone()), "plain"), "yes");
        assert_eq!(hints_told_apart(&Ok(cells), "dim"), "no");
        assert_eq!(hints_told_apart(&Err("no-cell"), "plain"), "unread");
        assert_eq!(
            hints_told_apart(&Ok(vec!["dim".to_owned()]), "unread (not-granted)"),
            "unread"
        );
    }

    /// A transcript's stdout tags count only past the kept length; an absent file reads none.
    #[test]
    fn the_context_tag_counts_only_past_the_kept_length() {
        let base = tempfile::tempdir().expect("tempdir");
        let path = base.path().join("s.jsonl");
        let before = "{\"m\":\"<local-command-stdout>old</local-command-stdout>\"}\n";
        let after = "{\"m\":\"<local-command-stdout>new</local-command-stdout>\"}\n";
        fs::write(&path, format!("{before}{after}")).expect("transcript");
        for (label, offset, count) in [
            ("from the start", 0, Some(2)),
            ("past the first line", before.len() as u64, Some(1)),
            ("past both", (before.len() + after.len()) as u64, Some(0)),
        ] {
            assert_eq!(tags_past(&path, offset), count, "{label}");
        }
        assert_eq!(tags_past(&base.path().join("gone"), 0), None, "absent");
        for (label, submitted, tags, word) in [
            ("both", true, Some(1), "both"),
            ("submitted", true, Some(0), "prompt-submitted"),
            ("tag", false, Some(2), "tag"),
            ("none", false, None, "none"),
        ] {
            assert_eq!(context_post(submitted, tags), word, "{label}");
        }
    }

    const CX_ID: &str = "0b6f3c5e-1d2a-4c8e-9f7a-2b3c4d5e6f70";

    /// A config whose `projects/<dir>/<id>.jsonl` holds one stdout tag line.
    fn planted_transcript(config: &Path, dir: &str) -> PathBuf {
        let projects = config.join("projects").join(dir);
        fs::create_dir_all(&projects).expect("projects dir");
        let path = projects.join(format!("{CX_ID}.jsonl"));
        fs::write(
            &path,
            "{\"m\":\"<local-command-stdout>ctx</local-command-stdout>\"}\n",
        )
        .expect("transcript");
        path
    }

    /// With none held before the send, the transcript written after it is found and counted from
    /// its start.
    #[test]
    fn transcript_after_send_reads_one_written_after_the_send_from_its_start() {
        let config = tempfile::tempdir().expect("tempdir");
        assert_eq!(
            transcript_after_send(config.path(), Some(CX_ID), None),
            None,
            "nothing written yet"
        );
        let path = planted_transcript(config.path(), "p");
        let found = transcript_after_send(config.path(), Some(CX_ID), None);
        assert_eq!(found, Some((path.clone(), Some(0))), "found from its start");
        assert_eq!(tags_past(&path, 0), Some(1), "its one tag");
        assert_eq!(
            transcript_after_send(config.path(), None, None),
            None,
            "no session id"
        );
    }

    /// A transcript held before the send is kept with its kept length, whatever else stands.
    #[test]
    fn transcript_after_send_keeps_the_one_held_before_the_send() {
        let config = tempfile::tempdir().expect("tempdir");
        let held = planted_transcript(config.path(), "a");
        planted_transcript(config.path(), "b");
        for (label, len) in [("kept length", Some(42)), ("metadata unread", None)] {
            assert_eq!(
                transcript_after_send(config.path(), Some(CX_ID), Some((held.clone(), len))),
                Some((held.clone(), len)),
                "{label}"
            );
        }
        assert_eq!(transcript_word(Some(&held), Some(1)), "read");
        assert_eq!(transcript_word(None, None), "absent");
        assert_eq!(transcript_word(Some(&held), None), "unread");
    }

    /// The settings files' key-name delta names files and keys only.
    #[test]
    fn the_settings_delta_names_each_moved_file() {
        let set = |keys: &[&str]| Some(keys.iter().map(|k| (*k).to_owned()).collect());
        let before = Some(BTreeMap::from([
            ("settings.json".to_owned(), set(&["a", "b"])),
            ("settings.old.json".to_owned(), set(&["x"])),
        ]));
        let same = before.clone();
        assert_eq!(settings_delta(&before, &same), "same");
        let after = Some(BTreeMap::from([
            ("settings.json".to_owned(), set(&["a", "c"])),
            ("settings.local.json".to_owned(), set(&["y"])),
        ]));
        assert_eq!(
            settings_delta(&before, &after),
            "settings.json:+c,-b;settings.local.json:new;settings.old.json:gone"
        );
        assert_eq!(settings_delta(&None, &after), "unread");
    }

    #[test]
    fn the_mcp_config_names_the_tap_in_front_of_viola_mcp() {
        let doc = mcp_config_doc(
            Path::new("/r/target/debug/viola-mcp-tap"),
            Path::new("/tmp/viola-rig-1000/1-2/capture.ndjson"),
            Path::new("/r/target/debug/viola"),
            Path::new("/tmp/viola-rig-1000/1-2/vhome"),
        );
        assert_eq!(
            doc,
            json!({"mcpServers": {"viola": {
                "type": "stdio",
                "command": "/r/target/debug/viola-mcp-tap",
                "args": [
                    "record",
                    "/tmp/viola-rig-1000/1-2/capture.ndjson",
                    "/r/target/debug/viola",
                    "--home",
                    "/tmp/viola-rig-1000/1-2/vhome",
                    "mcp"
                ],
                "env": {}
            }}})
        );
    }

    /// The 24th row's line in its three words, and `pass-count` / `failing` reading it through
    /// `counts`: `absent` counts on that row alone, `fail` does not.
    #[test]
    fn stamp_lines_read_the_browser_tools_row_in_each_word() {
        for (word, count, failing) in [
            ("pass", "3/3", "none"),
            ("absent", "3/3", "none"),
            ("fail", "2/3", "browser-tools-prompt"),
        ] {
            let entry = json!({"rows": {
                "trust-record": "pass",
                "modal-signature": "pass",
                "browser-tools-prompt": word,
            }});
            let lines = stamp_lines(Some(&entry));
            assert_eq!(value_of(&lines, "browser-tools-prompt"), word, "{word}");
            assert_eq!(value_of(&lines, "pass-count"), count, "{word}");
            assert_eq!(value_of(&lines, "failing"), failing, "{word}");
        }
        let other = json!({"rows": {"trust-record": "absent", "a-row": "absent"}});
        let lines = stamp_lines(Some(&other));
        assert_eq!(
            value_of(&lines, "browser-tools-prompt"),
            "absent",
            "no entry"
        );
        assert_eq!(value_of(&lines, "pass-count"), "0/2");
        assert_eq!(value_of(&lines, "failing"), "trust-record,a-row");
        assert_eq!(
            value_of(&stamp_lines(None), "browser-tools-prompt"),
            "unread"
        );
    }

    /// The two lines of the identity row: its word and the count of unknown env names; `unread`
    /// with no entry or no such block.
    #[test]
    fn stamp_lines_read_the_identity_row_and_its_measure() {
        let entry = json!({
            "rows": {"identity-floor": "fail"},
            "measured": {
                "env_probe": {"unknown": ["CLAUDE_VIOLA_TEST_NEW_X"], "added": []},
            },
        });
        let lines = stamp_lines(Some(&entry));
        assert_eq!(value_of(&lines, "identity-floor"), "fail");
        assert_eq!(value_of(&lines, "env-unknown"), "1");
        let bare = json!({"rows": {"a-row": "pass"}, "measured": {}});
        let lines = stamp_lines(Some(&bare));
        assert_eq!(value_of(&lines, "identity-floor"), "absent");
        assert_eq!(value_of(&lines, "env-unknown"), "unread");
        for key in ["identity-floor", "env-unknown"] {
            assert_eq!(value_of(&stamp_lines(None), key), "unread", "{key}");
        }
    }

    /// The four lines of the cross-session row: its word, its outcome, the sender's tools
    /// space-joined (or `none`) and the send's result; `unread` with no entry.
    #[test]
    fn stamp_lines_read_the_cross_session_row_and_its_sender_words() {
        let cases = [
            (
                "harness",
                json!({"outcome": "harness", "prefix": "cross-session", "latency_ms": 4100,
                       "sender_tools": ["search", "send"], "send_result": "delivered"}),
                ["pass", "harness", "search send", "delivered"],
            ),
            (
                "no file",
                json!({"outcome": "no-prompt", "prefix": null, "latency_ms": null,
                       "sender_tools": "none", "send_result": "none"}),
                ["fail", "no-prompt", "none", "none"],
            ),
            (
                "not run",
                json!({"outcome": "not-run", "prefix": null, "latency_ms": null,
                       "sender_tools": null, "send_result": null}),
                ["fail", "not-run", "null", "null"],
            ),
        ];
        for (label, block, [row, outcome, tools, result]) in cases {
            let entry = json!({
                "rows": {"cross-session-prefix": row},
                "measured": {"cross_session_probe": block},
            });
            let lines = stamp_lines(Some(&entry));
            assert_eq!(value_of(&lines, "cross-session-prefix"), row, "{label}");
            assert_eq!(value_of(&lines, "cross-session"), outcome, "{label}");
            assert_eq!(value_of(&lines, "sender-tools"), tools, "{label}");
            assert_eq!(value_of(&lines, "send-result"), result, "{label}");
        }
        for key in [
            "cross-session-prefix",
            "cross-session",
            "sender-tools",
            "send-result",
        ] {
            assert_eq!(value_of(&stamp_lines(None), key), "unread", "{key}");
        }
    }

    /// The value of `key` among a stamp reading's lines.
    fn value_of<'a>(lines: &'a [(String, String)], key: &str) -> &'a str {
        lines
            .iter()
            .find(|(k, _)| k == key)
            .map_or("missing", |(_, v)| v.as_str())
    }

    #[test]
    fn a_stamp_reads_the_trust_record_word_and_the_pass_count() {
        let base = tempfile::tempdir().expect("tempdir");
        let path = base.path().join("stamps.json");
        fs::write(
            &path,
            r#"{"v":1,"data":{"versions":{"2.1.325":{"rows":{"a":"pass","trust-record":"config-absent"}}}}}"#,
        )
        .expect("stamps");
        for version in [Some("2.1.325"), None] {
            let lines = stamp_reading(&path, version);
            assert_eq!(value_of(&lines, "trust-record"), "config-absent");
            assert_eq!(value_of(&lines, "pass-count"), "1/2");
            assert_eq!(value_of(&lines, "rows"), "2");
            assert_eq!(value_of(&lines, "failing"), "trust-record");
        }
        assert_eq!(
            value_of(&stamp_reading(&path, Some("9.9.9")), "trust-record"),
            "unread"
        );
        fs::write(
            &path,
            r#"{"v":1,"data":{"versions":{"1.0.0":{"rows":{"trust-record":"/a/path"}}}}}"#,
        )
        .expect("stamps");
        let lines = stamp_reading(&path, None);
        assert_eq!(value_of(&lines, "trust-record"), "absent", "no code word");
        assert_eq!(
            value_of(
                &stamp_reading(&base.path().join("gone"), None),
                "trust-record"
            ),
            "unread"
        );
    }

    #[test]
    fn stamp_reading_reads_unread_for_an_absent_version() {
        let base = tempfile::tempdir().expect("tempdir");
        let path = base.path().join("stamps.json");
        fs::write(
            &path,
            r#"{"v":1,"data":{"versions":{"2.1.325":{"rows":{"a":"pass"}}}}}"#,
        )
        .expect("stamps");
        let lines = stamp_reading(&path, Some("2.1.326"));
        for key in [
            "failing",
            "rows",
            "trust-record",
            "browser-tools-prompt",
            "local-command-context",
            "stop-session-crons",
            "permission-request-question",
            "identity-floor",
            "env-unknown",
            "cross-session-prefix",
            "cross-session",
            "sender-tools",
            "send-result",
            "pass-count",
            "screen-a",
            "facts-f",
        ] {
            assert_eq!(value_of(&lines, key), "unread", "{key}");
        }
        assert_eq!(lines.len(), 14 + 18);
    }

    #[test]
    fn stamp_reading_puts_each_runs_screen_settle_and_facts_and_the_failing_ids() {
        let base = tempfile::tempdir().expect("tempdir");
        let path = base.path().join("stamps.json");
        let doc = json!({"v": 1, "data": {"versions": {"2.1.325": {
            "rows": {"z-row": "fail", "a-row": "pass", "trust-record": "pass", "m-row": "fail"},
            "measured": {
                "first_screen": {"a": "trust", "b": "none", "c": "/a/path", "d": null, "e": "exited", "f": "box"},
                "first_settle_ms": {"a": 940, "b": 8500, "c": -1, "d": null, "e": 120, "f": "x"},
                "first_facts": {
                    "a": {"bytes": 77, "alive": true, "exit": null, "rows": 9, "box_any": true, "last_byte_ms": 640,
                          "literals": {"footer-agents": null, "footer-cycle": 12, "rule": 3, "prompt": 4},
                          "rule_above_prompt": true, "first_row": "banner", "last_col": 80},
                    "b": {"bytes": 0, "alive": true, "exit": null, "rows": 0, "box_any": false, "last_byte_ms": null,
                          "literals": {"footer-agents": null, "footer-cycle": null, "rule": null, "prompt": null},
                          "rule_above_prompt": false, "first_row": null, "last_col": null},
                    "c": "text",
                    "d": null,
                    "e": {"bytes": 5, "alive": false, "exit": 1, "rows": null, "box_any": true, "last_byte_ms": 100,
                          "literals": {"rule": "/a/path"}, "rule_above_prompt": "x", "first_row": "/a/path", "last_col": -2},
                },
            },
        }}}});
        fs::write(&path, doc.to_string()).expect("stamps");
        let lines = stamp_reading(&path, Some("2.1.325"));
        assert_eq!(value_of(&lines, "rows"), "4");
        assert_eq!(
            value_of(&lines, "failing"),
            "z-row,m-row",
            "the stamp's order"
        );
        let want = [
            ("screen-a", "trust"),
            ("settle-a", "940"),
            (
                "facts-a",
                "bytes=77 alive=yes exit=null rows=9 box=yes last=640 \
                 lit=footer-cycle@12,rule@3,prompt@4 adj=yes first=banner col=80",
            ),
            ("screen-b", "none"),
            ("settle-b", "8500"),
            (
                "facts-b",
                "bytes=0 alive=yes exit=null rows=0 box=no last=null \
                 lit=none adj=no first=null col=null",
            ),
            ("screen-c", "unread"),
            ("settle-c", "unread"),
            ("facts-c", "unread"),
            ("screen-d", "null"),
            ("settle-d", "null"),
            ("facts-d", "null"),
            ("screen-e", "exited"),
            ("settle-e", "120"),
            (
                "facts-e",
                "bytes=5 alive=no exit=1 rows=null box=yes last=100 \
                 lit=unread adj=unread first=unread col=unread",
            ),
            ("screen-f", "box"),
            ("settle-f", "unread"),
            ("facts-f", "null"),
        ];
        for (key, value) in want {
            assert_eq!(value_of(&lines, key), value, "{key}");
        }
        let all_pass = json!({"v": 1, "data": {"versions": {"2.1.325": {"rows": {"a": "pass"}}}}});
        fs::write(&path, all_pass.to_string()).expect("stamps");
        let lines = stamp_reading(&path, None);
        assert_eq!(value_of(&lines, "failing"), "none");
        assert_eq!(value_of(&lines, "screen-a"), "null", "no measured map");
    }

    #[test]
    fn a_send_reply_reads_as_closed_words_only() {
        let out = |s: &str| Output {
            status: std::process::ExitStatus::default(),
            stdout: s.as_bytes().to_vec(),
            stderr: Vec::new(),
        };
        assert_eq!(
            send_word(Some(&out(
                r#"{"v":1,"ok":{"submitted_at":"2026-11-19T20:00:00.000Z","cursor":7}}"#
            ))),
            "ok"
        );
        assert_eq!(
            send_word(Some(&out(
                r#"{"v":1,"ok":{"confirmed":false,"detail":"unconfirmable","cursor":7}}"#
            ))),
            "unconfirmable"
        );
        assert_eq!(send_word(Some(&out(r#"{"v":1,"ok":{}}"#))), "unknown");
        assert_eq!(
            send_word(Some(&out(
                r#"{"v":1,"refusal":"not-delivered","detail":"no-prompt-submitted"}"#
            ))),
            "not-delivered:no-prompt-submitted"
        );
        assert_eq!(
            send_word(Some(&out(r#"{"v":1,"refusal":"/a/path","detail":null}"#))),
            "unknown"
        );
        assert_eq!(send_word(None), "send-unfinished");
    }
}
