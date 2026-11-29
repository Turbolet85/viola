//! Driving the fake agent: its control and receipt files, test-written plugin folders and
//! fixtures. Waits are bounded deadline loops over file state, never sleeps.

use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use super::watch::{WITHIN, Watch};

pub const FAKE: &str = env!("CARGO_BIN_EXE_viola-fake-agent");
/// The CLI version the committed `fixtures/claude/` set was recorded at, and the fake agent's
/// default answer: a test literal, never the fake agent's own constant.
pub const RECORDED_CLI_VERSION: &str = "2.1.328";

pub fn control_path(home: &Path, name: &str) -> PathBuf {
    home.join("fake").join(format!("{name}.control"))
}

pub fn receipt_path(home: &Path, name: &str) -> PathBuf {
    home.join("fake").join(format!("{name}.receipt.ndjson"))
}

/// `<scratch>/no-claude/`, empty: a `claude` looked up there is not found.
pub fn empty_bin(scratch: &Path) -> PathBuf {
    let dir = scratch.join("no-claude");
    fs::create_dir_all(&dir).expect("the empty bin dir");
    dir
}

/// `<scratch>/<name>/` holding the fake agent as `claude` (a hard link, else a copy) and beside it
/// its `agents-mode` file and `agents-rows.json` when given: what its `agents --json` answers, and
/// where its own interactive starts register their sessions.
pub fn claude_bin(scratch: &Path, name: &str, mode: Option<&str>, rows: Option<&[u8]>) -> PathBuf {
    let dir = scratch.join(name);
    fs::create_dir_all(&dir).expect("the bin dir");
    let claude = claude_in(&dir);
    if !claude.is_file() && fs::hard_link(FAKE, &claude).is_err() {
        fs::copy(FAKE, &claude).expect("the claude copy");
    }
    if let Some(mode) = mode {
        fs::write(dir.join("agents-mode"), mode).expect("the agents mode");
    }
    if let Some(rows) = rows {
        fs::write(dir.join("agents-rows.json"), rows).expect("the agents rows");
    }
    dir
}

/// `fake-args` beside a bin dir's `claude`: one argument per line, put ahead of argv by the fake,
/// so a start's argument-less `viola verify` reaches the stamping flags.
pub fn write_fake_args(dir: &Path, args: &[&str]) {
    let mut text = args.join("\n");
    text.push('\n');
    fs::write(dir.join("fake-args"), text).expect("the fake args");
}

/// The `claude` executable inside a bin dir.
pub fn claude_in(dir: &Path) -> PathBuf {
    dir.join("claude")
}

/// `<scratch>/bin/hyprctl`: the fake agent planted under the name that makes it the fake
/// `hyprctl`, with `hyprctl-set/` holding a copy of each file of `set` and, when given, its
/// `hyprctl-mode` beside it. Every file is in place before the path is returned, so no child spawns
/// while one is still being written (ETXTBSY on tmpfs).
pub fn hyprctl_bin(scratch: &Path, mode: Option<&str>, set: &[PathBuf]) -> PathBuf {
    let dir = scratch.join("bin");
    let planted = dir.join("hyprctl-set");
    fs::create_dir_all(&planted).expect("the hyprctl set dir");
    for file in set {
        let name = file.file_name().expect("a fixture file name");
        fs::copy(file, planted.join(name)).expect("the hyprctl fixture copy");
    }
    if let Some(mode) = mode {
        fs::write(dir.join("hyprctl-mode"), mode).expect("the hyprctl mode");
    }
    let hyprctl = dir.join("hyprctl");
    if !hyprctl.is_file() && fs::hard_link(FAKE, &hyprctl).is_err() {
        fs::copy(FAKE, &hyprctl).expect("the hyprctl copy");
    }
    hyprctl
}

/// The recorded Hyprland reply set the stand-in compositor answers from.
fn hyprland_set() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/hyprland/0.56.2")
}

/// The stand-in compositor planted in `dir`: the fake agent as `hyprctl`, its `hyprctl-mode`
/// reading `absent` (the recorded no-instance reply, whatever the request) and the recorded set
/// beside it, so a start's own window read reaches no real compositor and reads nothing. A `dir`
/// already holding a `hyprctl` is left as found: a test that planted another mode keeps it.
pub fn plant_compositor(dir: &Path) {
    let hyprctl = dir.join("hyprctl");
    if hyprctl.is_file() {
        return;
    }
    let set = dir.join("hyprctl-set");
    fs::create_dir_all(&set).expect("the stand-in set dir");
    for fixture in fs::read_dir(hyprland_set()).expect("the recorded Hyprland set") {
        let fixture = fixture.expect("a fixture").path();
        let name = fixture.file_name().expect("a fixture file name");
        fs::copy(&fixture, set.join(name)).expect("the stand-in fixture copy");
    }
    fs::write(dir.join("hyprctl-mode"), "absent").expect("the stand-in mode");
    if fs::hard_link(FAKE, &hyprctl).is_err() {
        fs::copy(FAKE, &hyprctl).expect("the stand-in hyprctl copy");
    }
}

/// One shared directory holding the stand-in compositor alone, under this build's target tmp dir
/// (the fake agent's own volume, so the `hyprctl` is a hard link): put first on every inherited
/// `PATH` a test start takes, so no start reaches the host's `hyprctl`. Built whole in a private
/// sibling and renamed into place, so no child ever sees it half-planted; keyed by the fake agent's
/// size and modification time, so a rebuilt fake agent gets a fresh one.
pub fn compositor_dir() -> PathBuf {
    let meta = fs::metadata(FAKE).expect("the fake agent");
    let stamp = meta
        .modified()
        .ok()
        .and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |at| at.as_nanos());
    let base = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let dir = base.join(format!("compositor-{}-{stamp}", meta.len()));
    if !dir.join("hyprctl").is_file() {
        let building = base.join(format!(
            "compositor-building-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = fs::remove_dir_all(&building);
        fs::create_dir_all(&building).expect("the stand-in build dir");
        plant_compositor(&building);
        if fs::rename(&building, &dir).is_err() {
            let _ = fs::remove_dir_all(&building);
        }
    }
    assert!(dir.join("hyprctl").is_file(), "the stand-in compositor");
    dir
}

/// Releases one gated step: one more complete line in the control file.
pub fn release(control: &Path) {
    if let Some(dir) = control.parent() {
        fs::create_dir_all(dir).expect("control dir");
    }
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(control)
        .expect("control");
    f.write_all(b"go\n").expect("append");
}

/// The receipt's complete lines; a line the agent is still appending is read once it lands.
pub fn receipt(path: &Path) -> Vec<Value> {
    super::ndjson::read_lines(path)
}

pub fn of_kind<'a>(lines: &'a [Value], kind: &str) -> Vec<&'a Value> {
    lines.iter().filter(|l| l["kind"] == kind).collect()
}

/// The receipt's kinds in first-seen order: codes only, never a line's content.
fn kinds(lines: &[Value]) -> String {
    let mut seen: Vec<&str> = Vec::new();
    for kind in lines.iter().filter_map(|l| l["kind"].as_str()) {
        if !seen.contains(&kind) {
            seen.push(kind);
        }
    }
    seen.join(",")
}

/// Waits until `pred` holds over the receipt; panics at the deadline with the watch report.
pub fn wait_for(path: &Path, what: &str, pred: impl Fn(&[Value]) -> bool) -> Vec<Value> {
    let watch = Watch::start("receipt");
    let deadline = Instant::now() + WITHIN;
    loop {
        let lines = receipt(path);
        if pred(&lines) {
            return lines;
        }
        watch.note(&format!(
            "receipt lines {} kinds {}",
            lines.len(),
            kinds(&lines)
        ));
        watch.deadline_check(deadline, &format!("timed out waiting for {what}"));
        std::thread::yield_now();
    }
}

/// Holds for a bounded window and asserts `pred` never becomes true (an ordering check).
pub fn stays_false(path: &Path, window: Duration, pred: impl Fn(&[Value]) -> bool) {
    let until = Instant::now() + window;
    while Instant::now() < until {
        assert!(!pred(&receipt(path)), "released too early");
        std::thread::yield_now();
    }
}

/// `<dir>/hooks/hooks.json` registering one exec-form command for `event`.
pub fn write_plugin(dir: &Path, event: &str, command: &str, args: &[&str]) {
    let hooks = dir.join("hooks");
    fs::create_dir_all(&hooks).expect("hooks dir");
    let doc = json!({
        "hooks": {
            event: [{"hooks": [{"type": "command", "command": command, "args": args}]}]
        }
    });
    fs::write(hooks.join("hooks.json"), doc.to_string()).expect("hooks.json");
}

/// `<fixtures>/<cli-version>/<event>.<variant>.json` — synthetic payloads only.
pub fn write_fixture(fixtures: &Path, version: &str, event: &str, variant: &str, body: &Value) {
    let dir = fixtures.join(version);
    fs::create_dir_all(&dir).expect("fixture dir");
    fs::write(
        dir.join(format!("{event}.{variant}.json")),
        body.to_string(),
    )
    .expect("fixture");
}

/// The browser-tools offer's rows, synthetic: the title, the selected cancel row, the confirm row,
/// the footer hint, and the box's own rule and prompt rows under them.
pub fn browser_tools_screen() -> Value {
    let rule = "─".repeat(80);
    json!({"rows": [
        " Claude in Chrome extension detected",
        "",
        "❯ No, keep browser tools off",
        "  Yes, use my browser",
        "",
        " Enter to confirm · Esc to keep browser tools off",
        rule,
        "❯ ",
        rule,
    ]})
}

/// An idle session's screen, synthetic: a transcript row quoting the trust label mid-sentence
/// (the shape measured on a driven session), then the box's own rows and a footer as the 2.1.328
/// recorded ready screen holds them, rows 20 to 23.
pub fn quoting_screen() -> Value {
    use viola_agent_claude::screen::{SIGNATURES, TRUST_LITERAL};
    let rule = "─".repeat(80);
    let mut rows = vec![String::new(); 24];
    rows[2] = "● The review card is ready.".to_owned();
    rows[3] = format!("  its one line reads:\"{TRUST_LITERAL}\" in a code span");
    rows[4] = "  and nothing else stands.".to_owned();
    rows[20] = rule.clone();
    rows[21] = "❯ ".to_owned();
    rows[22] = rule;
    rows[23] = format!("  {}", SIGNATURES.input_box[0]);
    json!({ "rows": rows })
}

pub fn unhex(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).expect("hex"))
        .collect()
}
