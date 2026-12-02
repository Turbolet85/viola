//! `viola hook <event>` (hidden): the hook payload on stdin becomes one `hook.event` for the
//! wrapper that owns the session, or, for the dialog tier (`pre-tool-use` / `permission-request`),
//! one `hook.dialog` whose answer it prints as the decision body. It fails open on every path: exit
//! 0, nothing on stdout or stderr but a decision, and outside a wrapped session nothing written
//! anywhere (architecture [Hook Contract]; obs-plan §4 E1). With `--capture <dir>` (the `viola
//! verify` probe plugin) it only files the raw payload; with `--names-only` beside it (the
//! print-mode sender's plugin) only the closed words of a tool event.

use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use chrono::Utc;
use serde_json::{Map, Value, json};
use tracing::instrument;
use viola_agent::{Agent, AgentKind, Dialog, Hook, HookTier, Normalised, Response};
use viola_channel::{ChannelError, Client, peer_admitted};
use viola_core::obs::{ObsEvent, ObsProcess};
use viola_core::{DIALOG_HOLD_MAX, MAX_FRAME, UnreachableCause, obs_event};
use viola_state::events::{EventLine, Source, try_append_event};
use viola_state::liveness::{ServerVerdict, verify_server};
use viola_state::replay::{Recovered, read_snapshot_or_replay};
use viola_state::strict::{check_endpoint_dir, check_instance};

use super::{Failure, Instance, instance_of};
use crate::agent::adapter_of;
use crate::obs::{self, DetailSink};

mod capture;
mod seam;

#[derive(clap::Args)]
pub(crate) struct HookArgs {
    /// The hook event, kebab-case
    event: String,
    /// File the raw payload into this directory and do nothing else
    #[arg(long, hide = true, value_name = "DIR")]
    capture: Option<PathBuf>,
    /// With --capture: print this dialog event's compiled answer, read from this directory
    #[arg(long, hide = true, value_name = "DIR")]
    answers: Option<PathBuf>,
    /// With --capture: file only the closed words of a tool event, never the payload
    #[arg(long, hide = true, requires = "capture")]
    names_only: bool,
    /// The agent whose hook this is: claude, generic
    #[arg(long, value_name = "AGENT", value_parser = crate::agent::parse_agent, default_value = "claude")]
    agent: AgentKind,
}

/// The hook's whole budget from its start, kept below `viola_core::SPINE_DEADLINE`, the bound the
/// perf gate holds every spine hook process to.
const CONNECT_DEADLINE: Duration = Duration::from_millis(750);

fn spine_deadline(started: Instant) -> Instant {
    started + CONNECT_DEADLINE
}

/// The spine deadline from the hook's start, read back from the `spine_deadline` `deliver` is
/// handed: every hook frame write of the event path ends by it.
fn spine_cap(deadline: Instant) -> Instant {
    deadline + (viola_core::SPINE_DEADLINE - CONNECT_DEADLINE)
}

/// How long past `DIALOG_HOLD_MAX` a dialog hook still waits for the wrapper's reply.
const REPLY_GRACE: Duration = Duration::from_secs(5);

/// A dialog hook stops waiting here even if the wrapper never answers: past the longest hold any
/// `dialog_hold_s` sets, since the wrapper replies at its own hold's end.
fn dialog_deadline(started: Instant) -> Instant {
    started + DIALOG_HOLD_MAX + REPLY_GRACE
}

/// The wrapped session by its canonical directory: a `VIOLA_DIR` that resolves to anything but
/// `<home>/instances/<name>` is not one.
fn canonical(instance: &Instance) -> Option<Instance> {
    let dir = std::fs::canonicalize(&instance.dir).ok()?;
    let name: &str = instance.name.as_ref();
    instance_of(Some(name.into()), Some(dir.into_os_string()))
}

/// Whether the instance's home and files pass the strict-modes check.
fn trusted(instance: &Instance) -> bool {
    check_instance(&instance.home, &instance.dir).is_ok()
}

pub(crate) fn hook(args: &HookArgs) -> Result<ExitCode, Failure> {
    let started = Instant::now();
    if let Some(dir) = &args.capture {
        capture::arm(&args.event, dir, args.answers.as_deref(), args.names_only);
        return Ok(ExitCode::SUCCESS);
    }
    let agent = adapter_of(args.agent);
    let Some(event) = agent.hook(&args.event) else {
        return Ok(ExitCode::SUCCESS);
    };
    let instance = instance_of(
        std::env::var_os("VIOLA_NAME"),
        std::env::var_os("VIOLA_DIR"),
    );
    // The check comes before anything under the home is read or opened: opening the log narrows
    // the home to its owner, which would erase the very state the check refuses. A refused
    // instance is no wrapped session: no config read, no role file, no stdin read, no line, no
    // frame and no SessionEnd append.
    let Some(instance) = instance.as_ref().and_then(canonical).filter(trusted) else {
        return Ok(ExitCode::SUCCESS);
    };
    let (level, _) = obs::read_diagnostics_level(&instance.home);
    // A role file that will not open leaves no subscriber, so every line goes nowhere and the hook
    // carries on (obs-plan §3 step 6, D-29).
    let _ = obs::viola_obs_init(
        &instance.home,
        ObsProcess::Hook,
        Some(instance.name.clone()),
        level,
    );
    #[cfg(feature = "fake-agent")]
    seam::panic_if_asked();
    let stdin = &mut std::io::stdin().lock();
    if event.is_dialog() {
        let deadlines = (spine_deadline(started), dialog_deadline(started));
        let out = &mut std::io::stdout().lock();
        return match handle_dialog(agent, event, &instance, deadlines, stdin, out) {
            Ok(()) => Ok(ExitCode::SUCCESS),
            Err(error) => Err(Failure {
                error,
                sink: Some(DetailSink {
                    home: instance.home,
                    instance: instance.name,
                    process: ObsProcess::Hook,
                }),
            }),
        };
    }
    match handle(agent, event, &instance, spine_deadline(started), stdin) {
        Ok(detail) => {
            decided(event, detail, started);
            Ok(ExitCode::SUCCESS)
        }
        Err(error) => Err(Failure {
            error,
            sink: Some(DetailSink {
                home: instance.home,
                instance: instance.name,
                process: ObsProcess::Hook,
            }),
        }),
    }
}

/// The hook's body; `Some(detail)` names the fail-open path it took.
#[instrument(skip_all, name = "hook.handle", fields(hook_event = event.as_str()))]
fn handle(
    agent: &dyn Agent,
    event: Hook,
    instance: &Instance,
    deadline: Instant,
    stdin: &mut dyn Read,
) -> anyhow::Result<Option<&'static str>> {
    let invoked_at = obs::timestamp(Utc::now());
    obs_event!(
        INFO,
        ObsEvent::HookInvoked,
        hook_event = event.as_str(),
        invoked_at = invoked_at.as_str(),
    );
    let mut bytes = Vec::new();
    stdin.take(MAX_FRAME + 1).read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_FRAME {
        reject_stdin("oversize");
        return Ok(Some("oversize-stdin"));
    }
    let Ok(normalised) = agent.normalise(event, &bytes) else {
        reject_stdin("malformed");
        return Ok(Some("malformed-json"));
    };
    if !normalised.drift.is_empty() {
        write_drift(instance, &normalised.drift);
    }
    if normalised.unknown_value {
        reject_stdin("unknown-value");
    }
    let Err(undelivered) = deliver(instance, &normalised, event.tier(), deadline) else {
        return Ok(None);
    };
    // Once the frame went out the wrapper holds it and may still append it: a direct append
    // would double the line.
    if event.tier() == HookTier::SessionEnd && matches!(undelivered, Undelivered::NotSent(_)) {
        append_session_end(instance, normalised);
    }
    Ok(Some(undelivered.detail()))
}

/// Why a `hook.event` was not acknowledged: no frame went out (`NotSent`), or it went out and no
/// reply came by the deadline (`deadline`), or its write was cut at the send bound
/// (`send-deadline`), or the reply was a fault, of another shape, or never
/// read (`channel-unreachable`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Undelivered {
    NotSent(NotSent),
    Deadline,
    SendDeadline,
    Unanswered,
}

impl Undelivered {
    /// The `hook-decision` fail-open `detail` (obs-plan §6).
    fn detail(self) -> &'static str {
        match self {
            Self::NotSent(not_sent) => not_sent.detail(),
            Self::Deadline => "deadline",
            Self::SendDeadline => "send-deadline",
            Self::Unanswered => NotSent::Unreachable.detail(),
        }
    }
}

/// Why a frame was not written: no snapshot, endpoint or connection (`channel-unreachable`), a
/// server that is not the owning user's or the wrapper the snapshot records
/// (`server-verify-failed`), or a socket directory that failed its check (`socket-dir-refused`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NotSent {
    Unreachable,
    ServerUnverified,
    SocketDir,
}

impl NotSent {
    /// The `hook-decision` fail-open `detail` (obs-plan §6).
    fn detail(self) -> &'static str {
        match self {
            Self::Unreachable => "channel-unreachable",
            Self::ServerUnverified => "server-verify-failed",
            Self::SocketDir => UnreachableCause::SocketDir.as_str(),
        }
    }
}

/// A connection, by `connect_by`, to the endpoint `snapshot.json` records, its socket directory
/// checked first, whose server is the owning user's and the wrapper that snapshot records by pid and
/// start time (security-plan §Authentication & Authorization, IPC client-side server verification);
/// checked before any frame is written. The instance passed its strict-modes check before the hook
/// opened anything; the snapshot is read through the replay, and a replayed one, which records no
/// endpoint, pid or start time, is unreachable.
fn connect(instance: &Instance, connect_by: Instant) -> Result<Client, NotSent> {
    let Ok(Recovered::Snapshot(snapshot)) = read_snapshot_or_replay(&instance.dir) else {
        return Err(NotSent::Unreachable);
    };
    let endpoint = snapshot.endpoint.as_deref().ok_or(NotSent::Unreachable)?;
    if check_endpoint_dir(endpoint).is_err() {
        return Err(NotSent::SocketDir);
    }
    let client =
        Client::connect_by(endpoint, "hook", connect_by).map_err(|_| NotSent::Unreachable)?;
    if !peer_admitted(client.server_euid()) {
        return Err(NotSent::ServerUnverified);
    }
    let verdict = verify_server(snapshot.pid, &snapshot.started_at, client.server_pid());
    match verdict {
        ServerVerdict::Matches => Ok(client),
        ServerVerdict::Mismatch | ServerVerdict::Unverifiable => Err(NotSent::ServerUnverified),
    }
}

/// What a `hook.dialog` came back with.
#[derive(Debug, Clone, PartialEq)]
enum Asked {
    Replied {
        dialog_id: u64,
        response: Option<Value>,
    },
    Deadline,
    SendDeadline,
    Unreachable,
    ServerUnverified,
    SocketDir,
}

impl Asked {
    /// The `hook-decision` fail-open `detail` (obs-plan §6); none for a reply.
    fn detail(&self) -> Option<&'static str> {
        match self {
            Self::Replied { .. } => None,
            Self::Deadline => Some("deadline"),
            Self::SendDeadline => Some("send-deadline"),
            Self::Unreachable => Some(NotSent::Unreachable.detail()),
            Self::ServerUnverified => Some(NotSent::ServerUnverified.detail()),
            Self::SocketDir => Some(NotSent::SocketDir.detail()),
        }
    }
}

/// The dialog tier's body: the payload classified, one `hook.dialog` bounded by the dialog
/// deadline, then the decision body as ONE write to `out`, or nothing. `hook-invoked` follows the
/// reply with the true start instant (obs-plan D-07), then `hook-decision`.
#[instrument(skip_all, name = "hook.handle", fields(hook_event = event.as_str()))]
fn handle_dialog(
    agent: &dyn Agent,
    event: Hook,
    instance: &Instance,
    (connect_by, reply_by): (Instant, Instant),
    stdin: &mut dyn Read,
    out: &mut dyn Write,
) -> anyhow::Result<()> {
    let started = Instant::now();
    let invoked_at = obs::timestamp(Utc::now());
    let mut bytes = Vec::new();
    stdin.take(MAX_FRAME + 1).read_to_end(&mut bytes)?;
    let classified = if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > MAX_FRAME {
        Err(("oversize", "oversize-stdin"))
    } else {
        agent
            .classify_dialog(event, &bytes)
            .map_err(|_| ("malformed", "malformed-json"))
    };
    let dialog = match classified {
        Ok(Some(dialog)) => dialog,
        // A PreToolUse for a tool outside the matcher is not a dialog: no decision, no line.
        Ok(None) => return Ok(()),
        Err((reason, detail)) => {
            reject_stdin(reason);
            invoked(event, &invoked_at, None);
            dialog_decided(event, &Asked::Unreachable, false, Some(detail), started);
            return Ok(());
        }
    };
    let asked = ask(instance, &dialog, connect_by, reply_by);
    let body = body_of(agent, &dialog, &asked);
    let dialog_id = match &asked {
        Asked::Replied { dialog_id, .. } => Some(*dialog_id),
        Asked::Deadline
        | Asked::SendDeadline
        | Asked::Unreachable
        | Asked::ServerUnverified
        | Asked::SocketDir => None,
    };
    invoked(event, &invoked_at, dialog_id);
    if let Some(body) = &body {
        out.write_all(body.as_bytes())?;
        out.flush()?;
    }
    dialog_decided(event, &asked, body.is_some(), asked.detail(), started);
    Ok(())
}

/// One `hook.dialog` to the recorded wrapper: connected and its server checked by `connect_by`,
/// answered by `reply_by`.
fn ask(instance: &Instance, dialog: &Dialog, connect_by: Instant, reply_by: Instant) -> Asked {
    let client = match connect(instance, connect_by) {
        Ok(client) => client,
        Err(NotSent::Unreachable) => return Asked::Unreachable,
        Err(NotSent::ServerUnverified) => return Asked::ServerUnverified,
        Err(NotSent::SocketDir) => return Asked::SocketDir,
    };
    let mut params = Map::new();
    params.insert("kind".to_owned(), dialog.kind.as_str().into());
    params.insert("data".to_owned(), dialog.data.clone());
    params.insert("hook_event".to_owned(), dialog.hook.as_str().into());
    params.insert("tool".to_owned(), json!(dialog.tool.map(|t| t.name)));
    params.insert("input".to_owned(), dialog.input.clone());
    params.insert("continuation".to_owned(), dialog.continuation.into());
    match client.request_until("hook.dialog", params, reply_by) {
        Ok(reply) => replied(&reply),
        Err(ChannelError::Deadline) => Asked::Deadline,
        Err(ChannelError::SendDeadline) => Asked::SendDeadline,
        Err(_) => Asked::Unreachable,
    }
}

/// `{"result":{"ok":{dialog_id, response}}}`; any other reply is no answer.
fn replied(reply: &Value) -> Asked {
    let ok = &reply["result"]["ok"];
    let response = match &ok["response"] {
        Value::Null => None,
        Value::Object(_) => Some(ok["response"].clone()),
        _ => return Asked::Unreachable,
    };
    match ok["dialog_id"].as_u64() {
        Some(dialog_id) => Asked::Replied {
            dialog_id,
            response,
        },
        None => Asked::Unreachable,
    }
}

/// The decision body an answer maps to; `None` for no answer or a response of the wrong shape.
fn body_of(agent: &dyn Agent, dialog: &Dialog, asked: &Asked) -> Option<String> {
    let Asked::Replied {
        response: Some(response),
        ..
    } = asked
    else {
        return None;
    };
    let response = Response::parse(response).ok()?;
    agent.decision_body(dialog.hook, &dialog.input, &response)
}

fn invoked(event: Hook, invoked_at: &str, dialog_id: Option<u64>) {
    obs_event!(
        INFO,
        ObsEvent::HookInvoked,
        corr = dialog_id,
        hook_event = event.as_str(),
        invoked_at = invoked_at,
    );
}

fn dialog_decided(
    event: Hook,
    asked: &Asked,
    emitted: bool,
    detail: Option<&'static str>,
    started: Instant,
) {
    let dialog_id = match asked {
        Asked::Replied { dialog_id, .. } => Some(*dialog_id),
        Asked::Deadline
        | Asked::SendDeadline
        | Asked::Unreachable
        | Asked::ServerUnverified
        | Asked::SocketDir => None,
    };
    let deadline_hit = *asked == Asked::Deadline;
    let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    match detail {
        Some(detail) => obs_event!(
            WARN,
            ObsEvent::HookDecision,
            hook_event = event.as_str(),
            decision_emitted = emitted,
            deadline_hit = deadline_hit,
            duration_ms = duration_ms,
            detail = detail,
        ),
        None => obs_event!(
            INFO,
            ObsEvent::HookDecision,
            corr = dialog_id,
            hook_event = event.as_str(),
            decision_emitted = emitted,
            deadline_hit = deadline_hit,
            duration_ms = duration_ms,
        ),
    }
}

fn reject_stdin(detail: &'static str) {
    obs_event!(
        WARN,
        ObsEvent::ParseRejected,
        parser = "hook-stdin",
        detail = detail,
        count = 1u64,
    );
}

/// The drift report goes only to the instance detail file, never through the subscriber
/// (obs-plan §8).
fn write_drift(instance: &Instance, drift: &[Value]) {
    let mut fields = Map::new();
    fields.insert("drift_report".to_owned(), Value::Array(drift.to_vec()));
    let line = obs::detail_line(
        &obs::timestamp(Utc::now()),
        "WARN",
        "viola::cmd::hook",
        ObsEvent::ParseRejected,
        ObsProcess::Hook,
        &instance.name,
        fields,
    );
    obs::write_detail(&instance.home, &instance.name, ObsProcess::Hook, &line);
}

/// The event to the recorded wrapper, connected and its server checked by `deadline`. An async-tier
/// hook's frame is the id-less notification, written whole and never answered: the CLI does not
/// await that tier, so a wait would buy no order. Every other tier's frame is one request whose
/// reply is read by `deadline`: the wrapper answers only after its append, so the hook returns once
/// the event is in the log. The reply is read only as closed values. A SessionStart's shape-checked
/// transcript path rides beside the event as `transcript`, never inside it, and reaches no line.
fn deliver(
    instance: &Instance,
    normalised: &Normalised,
    tier: HookTier,
    deadline: Instant,
) -> Result<(), Undelivered> {
    let mut client = connect(instance, deadline)
        .map_err(Undelivered::NotSent)?
        .with_write_cap(spine_cap(deadline));
    let mut params = Map::new();
    params.insert("ts".to_owned(), obs::timestamp(Utc::now()).into());
    params.insert(
        "event".to_owned(),
        json!({"kind": normalised.kind.as_str(), "data": normalised.data}),
    );
    if let Some(transcript) = &normalised.transcript {
        params.insert("transcript".to_owned(), transcript.clone().into());
    }
    if tier == HookTier::Activity {
        return client.notify("hook.event", params).map_err(|e| match e {
            ChannelError::SendDeadline => Undelivered::SendDeadline,
            _ => Undelivered::NotSent(NotSent::Unreachable),
        });
    }
    let reply = match client.request_until("hook.event", params, deadline) {
        Ok(reply) => reply,
        Err(ChannelError::Deadline) => return Err(Undelivered::Deadline),
        Err(ChannelError::SendDeadline) => return Err(Undelivered::SendDeadline),
        Err(_) => return Err(Undelivered::Unanswered),
    };
    if viola_channel::sanitised_fault(&reply["error"]).is_some() {
        return Err(Undelivered::Unanswered);
    }
    match reply.get("result") {
        Some(_) => Ok(()),
        None => Err(Undelivered::Unanswered),
    }
}

/// A SessionEnd the channel did not take is appended directly, unless another writer holds the
/// log (architecture [Hook Transport]).
fn append_session_end(instance: &Instance, normalised: Normalised) {
    let line = EventLine::new(
        &instance.name,
        normalised.kind,
        Source::Hook,
        normalised.data,
        Utc::now(),
    );
    let _ = try_append_event(&instance.dir, &line);
}

fn decided(event: Hook, detail: Option<&'static str>, started: Instant) {
    let duration_ms = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    match detail {
        Some(detail) => obs_event!(
            WARN,
            ObsEvent::HookDecision,
            hook_event = event.as_str(),
            decision_emitted = false,
            duration_ms = duration_ms,
            detail = detail,
        ),
        None => obs_event!(
            INFO,
            ObsEvent::HookDecision,
            hook_event = event.as_str(),
            decision_emitted = false,
            duration_ms = duration_ms,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::adapter;

    fn hook_of(word: &str) -> Hook {
        adapter().hook(word).expect("a Claude hook word")
    }
    use rstest::rstest;
    use std::ffi::OsString;
    use std::fs;
    use std::path::Path;
    use viola_core::ViolaName;

    fn os(s: &str) -> Option<OsString> {
        Some(OsString::from(s))
    }

    fn instance_in(root: &Path) -> Instance {
        let home = root.join("home");
        let dir = home.join("instances").join("builder");
        fs::create_dir_all(&dir).expect("instance dir");
        Instance {
            name: ViolaName::try_new("builder".to_owned()).expect("valid"),
            dir,
            home,
        }
    }

    /// Every line the calling thread emits, its fields as JSON.
    #[derive(Clone, Default)]
    struct Recorded(std::sync::Arc<std::sync::Mutex<Vec<Value>>>);

    impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for Recorded {
        fn on_event(
            &self,
            event: &tracing::Event<'_>,
            _: tracing_subscriber::layer::Context<'_, S>,
        ) {
            let mut fields = viola_channel::test_support::JsonFields::default();
            event.record(&mut fields);
            self.0.lock().expect("lines").push(Value::Object(fields.0));
        }
    }

    /// A live-looking snapshot naming an endpoint, cut short or re-versioned to `v` 99 from the
    /// writer's own bytes: `connect` takes the replay, which records no endpoint, pid or start
    /// time, so the instance is unreachable with no connection tried, and the replay writes its one
    /// `state-recovered` line.
    #[rstest]
    #[case::cut_short("cut", "snapshot-replayed")]
    #[case::unsupported_v("v99", "snapshot-unsupported-v")]
    fn connect_over_a_replayed_snapshot_is_unreachable(#[case] fault: &str, #[case] detail: &str) {
        use tracing_subscriber::layer::SubscriberExt as _;
        let tmp = tempfile::tempdir().expect("tempdir");
        let instance = instance_in(tmp.path());
        let me = std::process::id();
        let snapshot = viola_state::snapshot::InstanceSnapshot {
            endpoint: Some("viola-test-replayed-endpoint".to_owned()),
            pid: me,
            started_at: viola_state::liveness::own_start(me).expect("own start"),
            pinned_bin: String::new(),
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
        };
        viola_state::snapshot::write_snapshot(&instance.dir, &snapshot).expect("snapshot");
        let path = instance.dir.join(viola_state::snapshot::SNAPSHOT);
        let bytes = fs::read(&path).expect("bytes");
        let faulted = if fault == "cut" {
            bytes[..bytes.len() / 2].to_vec()
        } else {
            String::from_utf8(bytes)
                .expect("utf-8")
                .replacen("\"v\":1", "\"v\":99", 1)
                .into_bytes()
        };
        fs::write(&path, faulted).expect("faulted");
        let recorded = Recorded::default();
        let subscriber = tracing_subscriber::registry().with(recorded.clone());
        let got = crate::test_support::with_scoped_default(subscriber, || {
            connect(&instance, Instant::now() + CONNECT_DEADLINE).err()
        });
        assert_eq!(got, Some(NotSent::Unreachable));
        let lines = recorded.0.lock().expect("lines").clone();
        let recovered: Vec<&Value> = lines
            .iter()
            .filter(|l| l["event"] == "state-recovered")
            .collect();
        assert_eq!(recovered.len(), 1, "{lines:?}");
        assert_eq!(recovered[0]["detail"], detail);
    }

    #[test]
    fn spine_deadline_is_750_ms_after_the_start() {
        let start = Instant::now();
        assert_eq!(
            spine_deadline(start).saturating_duration_since(start),
            Duration::from_millis(750)
        );
    }

    #[test]
    fn connect_deadline_is_below_the_spine_deadline() {
        assert!(CONNECT_DEADLINE < viola_core::SPINE_DEADLINE);
    }

    #[test]
    fn instance_of_takes_the_home_two_levels_above_the_dir() {
        let home = std::env::temp_dir().join("h");
        let dir = home.join("instances").join("builder");
        let got = instance_of(os("builder"), Some(dir.clone().into_os_string()));
        assert_eq!(
            got,
            Some(Instance {
                name: ViolaName::try_new("builder".to_owned()).expect("valid"),
                dir,
                home,
            })
        );
    }

    /// Each dir is taken under an absolute base, except `relative`, which is taken as given.
    #[rstest]
    #[case::no_name(None, Some("h/instances/builder"))]
    #[case::no_dir(os("builder"), None)]
    #[case::invalid_name(os("Builder"), Some("h/instances/Builder"))]
    #[case::other_name(os("builder"), Some("h/instances/overseer"))]
    #[case::not_under_instances(os("builder"), Some("h/sessions/builder"))]
    #[case::the_instances_dir(os("builder"), Some("h/instances"))]
    #[case::relative(os("builder"), Some("relative"))]
    fn instance_of_refuses_anything_but_a_wrapped_dir(
        #[case] name: Option<OsString>,
        #[case] dir: Option<&str>,
    ) {
        let dir = dir.map(|d| match d {
            "relative" => Path::new("h").join("instances").join("builder"),
            d => std::env::temp_dir().join(d),
        });
        assert_eq!(instance_of(name, dir.map(PathBuf::into_os_string)), None);
    }

    fn handled(event: Hook, instance: &Instance, stdin: &[u8]) -> Option<&'static str> {
        let deadline = spine_deadline(Instant::now());
        handle(adapter(), event, instance, deadline, &mut &stdin[..]).expect("handled")
    }

    #[test]
    fn handle_refuses_oversize_stdin_and_reads_a_frame_at_the_cap() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let instance = instance_in(tmp.path());
        let cap = usize::try_from(MAX_FRAME).expect("fits");
        let mut body = b"{}".to_vec();
        body.resize(cap + 1, b' ');
        assert_eq!(
            handled(hook_of("stop"), &instance, &body),
            Some("oversize-stdin")
        );
        body.truncate(cap);
        assert_eq!(
            handled(hook_of("stop"), &instance, &body),
            Some("channel-unreachable")
        );
    }

    #[test]
    fn handle_refuses_a_payload_that_is_not_an_object() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let instance = instance_in(tmp.path());
        assert_eq!(
            handled(hook_of("stop"), &instance, b"[1]"),
            Some("malformed-json")
        );
        assert!(!instance.dir.join("diagnostics").exists());
    }

    /// A wrong-typed known field leaves one `drift_report` line in `detail-hook.ndjson`: its path
    /// and expected type, never the value.
    #[test]
    fn handle_writes_a_drift_report_only_to_the_detail_file() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let instance = instance_in(tmp.path());
        let body = br#"{"session_id": ["canary-chain-value-5c1e"], "source": "startup"}"#;
        assert_eq!(
            handled(hook_of("session-start"), &instance, body),
            Some("channel-unreachable")
        );
        let path = obs::detail_path(&instance.home, &instance.name, ObsProcess::Hook);
        let text = fs::read_to_string(path).expect("detail file");
        assert_eq!(text.lines().count(), 1);
        let line: Value = serde_json::from_str(text.trim_end()).expect("json");
        assert_eq!(line["event"], "parse-rejected");
        assert_eq!(line["process"], "hook");
        assert_eq!(
            line["drift_report"],
            json!([{"path": "session_id", "expected": "string"}])
        );
        assert!(!text.contains("canary-chain-value-5c1e"));
        assert!(crate::test_support::diag_detail_validator().is_valid(&line));
        assert!(!instance.home.join("diagnostics").exists());
    }

    /// A StopFailure `error` outside the CLI's words is noticed by one codes-only `parse-rejected`
    /// line, never by its value; a known word writes none. The turn end is still delivered.
    #[test]
    fn handle_logs_an_unknown_error_value_by_its_code_only() {
        use tracing_subscriber::layer::SubscriberExt as _;
        for (label, body, rejected) in [
            ("outside word", r#"{"error": "canary-chain-value-5c1e"}"#, 1),
            ("known word", r#"{"error": "overloaded"}"#, 0),
        ] {
            let tmp = tempfile::tempdir().expect("tempdir");
            let instance = instance_in(tmp.path());
            let recorded = Recorded::default();
            let subscriber = tracing_subscriber::registry().with(recorded.clone());
            let got = crate::test_support::with_scoped_default(subscriber, || {
                handled(hook_of("stop-failure"), &instance, body.as_bytes())
            });
            assert_eq!(got, Some("channel-unreachable"), "{label}");
            let lines = recorded.0.lock().expect("lines").clone();
            let parse: Vec<&Value> = lines
                .iter()
                .filter(|l| l["event"] == "parse-rejected")
                .collect();
            assert_eq!(parse.len(), rejected, "{label}: {lines:?}");
            for line in parse {
                assert_eq!(line["parser"], "hook-stdin", "{label}");
                assert_eq!(line["detail"], "unknown-value", "{label}");
                assert_eq!(line["count"], 1, "{label}");
            }
            for line in &lines {
                assert!(
                    !line.to_string().contains("canary-chain-value-5c1e"),
                    "{label}: {line}"
                );
            }
            assert!(!instance.dir.join("diagnostics").exists(), "{label}");
        }
    }

    #[test]
    fn handle_without_drift_writes_no_detail_file() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let instance = instance_in(tmp.path());
        assert_eq!(
            handled(
                hook_of("stop"),
                &instance,
                br#"{"last_assistant_message": "x"}"#
            ),
            Some("channel-unreachable")
        );
        assert!(!instance.dir.join("diagnostics").exists());
        assert!(!instance.dir.join("events.ndjson").exists());
    }

    #[test]
    fn dialog_deadline_is_the_longest_hold_plus_the_reply_grace() {
        let start = Instant::now();
        assert_eq!(
            dialog_deadline(start).saturating_duration_since(start),
            viola_core::DIALOG_HOLD_MAX + Duration::from_secs(5)
        );
    }

    /// The hook gives up before Claude Code would: below the 3615 s `hooks.json` timeout.
    #[test]
    fn dialog_deadline_ends_before_the_hooks_json_timeout() {
        assert!(viola_core::DIALOG_HOLD_MAX + REPLY_GRACE < Duration::from_secs(3615));
    }

    const QUESTION: &str = r#"{"hook_event_name":"PreToolUse","tool_name":"AskUserQuestion","tool_input":{"questions":[{"question":"Which color?","options":[{"label":"red"}]}]}}"#;
    const PLAN: &str =
        r#"{"hook_event_name":"PreToolUse","tool_name":"ExitPlanMode","tool_input":{"plan":"p"}}"#;

    /// The wrapper's side of `hook.dialog`, answered by `reply` after `hold`; the params it was
    /// asked are kept.
    struct Wrapperish {
        reply: Value,
        hold: Duration,
        asked: std::sync::Mutex<Vec<Value>>,
    }

    impl viola_channel::Dispatch for Wrapperish {
        fn dispatch(
            &self,
            method: &str,
            params: &Value,
        ) -> Result<Value, viola_channel::ProtocolError> {
            assert_eq!(method, "hook.dialog");
            self.asked.lock().expect("asked").push(params.clone());
            std::thread::sleep(self.hold);
            Ok(self.reply.clone())
        }
    }

    /// An instance whose snapshot names an endpoint served by `dispatch`, and records the serving
    /// process (this one) as its wrapper.
    fn served(
        root: &Path,
        dispatch: std::sync::Arc<dyn viola_channel::Dispatch>,
    ) -> (Instance, viola_channel::Serving) {
        let me = std::process::id();
        let start = viola_state::liveness::own_start(me).expect("own start");
        served_as(root, dispatch, &start)
    }

    /// `served`, its snapshot recording this process under `started_at`.
    fn served_as(
        root: &Path,
        dispatch: std::sync::Arc<dyn viola_channel::Dispatch>,
        started_at: &str,
    ) -> (Instance, viola_channel::Serving) {
        let instance = instance_in(root);
        let endpoint = viola_channel::endpoint_path(&instance.name, &instance.home).expect("path");
        if let Some(parent) = Path::new(&endpoint).parent() {
            viola_state::fs::create_private_dir(parent).expect("socket dir");
        }
        let serving = viola_channel::Server::bind(&endpoint)
            .expect("bound")
            .serve(dispatch);
        let snapshot = viola_state::snapshot::InstanceSnapshot {
            endpoint: Some(endpoint),
            pid: std::process::id(),
            started_at: started_at.to_owned(),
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
        };
        viola_state::snapshot::write_snapshot(&instance.dir, &snapshot).expect("snapshot");
        (instance, serving)
    }

    /// The wrapper's side of `hook.event`: each notification's params, kept.
    #[derive(Default)]
    struct EventParams(std::sync::Mutex<Vec<Value>>);

    impl viola_channel::Dispatch for EventParams {
        fn dispatch(
            &self,
            method: &str,
            params: &Value,
        ) -> Result<Value, viola_channel::ProtocolError> {
            assert_eq!(method, "hook.event");
            self.0.lock().expect("params").push(params.clone());
            Ok(Value::Null)
        }
    }

    /// The first `hook.event` a SessionStart payload delivers, waited for up to five seconds.
    fn delivered_start(payload: &Value) -> Value {
        let tmp = tempfile::tempdir().expect("tempdir");
        let kept = std::sync::Arc::new(EventParams::default());
        let (instance, _serving) = served(tmp.path(), kept.clone());
        let bytes = payload.to_string();
        assert_eq!(
            handled(hook_of("session-start"), &instance, bytes.as_bytes()),
            None
        );
        let until = Instant::now() + Duration::from_secs(5);
        loop {
            if let Some(params) = kept.0.lock().expect("params").first() {
                return params.clone();
            }
            assert!(Instant::now() < until, "no hook.event within the bound");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// A SessionStart's own-shaped transcript path rides beside the event as `transcript`, never
    /// inside it; one of another shape is not sent.
    #[rstest]
    #[case::its_own_shape(true)]
    #[case::another_session_s_file(false)]
    fn deliver_carries_the_transcript_beside_the_event(#[case] own: bool) {
        let session = "0b1c2d3e-4f50-6172-8394-a5b6c7d8e9f0";
        let file = if own {
            session
        } else {
            "1b1c2d3e-4f50-6172-8394-a5b6c7d8e9f0"
        };
        let path = format!("/t/{file}.jsonl");
        let params = delivered_start(
            &json!({"source": "startup", "session_id": session, "transcript_path": path}),
        );
        assert_eq!(
            params["event"],
            json!({"kind": "session-start",
                "data": {"cause": "startup", "agent_session_id": session}})
        );
        assert_eq!(params.get("transcript"), own.then(|| json!(path)).as_ref());
    }

    fn wrapperish(reply: Value, hold: Duration) -> std::sync::Arc<Wrapperish> {
        std::sync::Arc::new(Wrapperish {
            reply,
            hold,
            asked: std::sync::Mutex::new(Vec::new()),
        })
    }

    fn dialog_out(event: Hook, instance: &Instance, reply_by: Duration, stdin: &str) -> Vec<u8> {
        let start = Instant::now();
        let mut out = Vec::new();
        handle_dialog(
            adapter(),
            event,
            instance,
            (spine_deadline(start), start + reply_by),
            &mut stdin.as_bytes(),
            &mut out,
        )
        .expect("handled");
        out
    }

    /// An answered question prints its decision body, once, and the wrapper is asked with the
    /// classified dialog.
    #[test]
    fn handle_dialog_prints_the_answer_s_decision_body() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let reply = json!({"jsonrpc": "2.0", "result": {"ok": {"dialog_id": 3,
            "response": {"answers": {"Which color?": "red"}}}}});
        let wrapper = wrapperish(reply["result"].clone(), Duration::ZERO);
        let (instance, _serving) = served(tmp.path(), wrapper.clone());
        let out = dialog_out(
            hook_of("pre-tool-use"),
            &instance,
            Duration::from_secs(5),
            QUESTION,
        );
        let body: Value = serde_json::from_slice(&out).expect("one JSON body");
        assert_eq!(
            body["hookSpecificOutput"]["updatedInput"]["answers"],
            json!({"Which color?": "red"})
        );
        let asked = wrapper.asked.lock().expect("asked");
        assert_eq!(asked.len(), 1);
        assert_eq!(asked[0]["kind"], "question");
        assert_eq!(asked[0]["hook_event"], "pre-tool-use");
        assert_eq!(asked[0]["tool"], "AskUserQuestion");
        assert_eq!(asked[0]["continuation"], false);
    }

    #[rstest]
    #[case::null_response(json!({"ok": {"dialog_id": 1, "response": null}}))]
    #[case::revise_on_pre_tool_use(json!({"ok": {"dialog_id": 1, "response": {"behavior": "revise", "message": "m"}}}))]
    #[case::wrong_shape(json!({"ok": {"dialog_id": 1, "response": {"behavior": "maybe"}}}))]
    #[case::no_id(json!({"ok": {"response": {"behavior": "approve"}}}))]
    #[case::refusal(json!({"refusal": "unverified-cli", "detail": null}))]
    fn handle_dialog_prints_nothing_without_a_decision(#[case] reply: Value) {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (instance, _serving) = served(tmp.path(), wrapperish(reply, Duration::ZERO));
        let out = dialog_out(
            hook_of("pre-tool-use"),
            &instance,
            Duration::from_secs(5),
            PLAN,
        );
        assert!(out.is_empty());
    }

    /// A wrapper that never answers in time: the hook stops at its own deadline, prints nothing.
    #[test]
    fn handle_dialog_stops_waiting_at_its_read_deadline() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let reply = json!({"ok": {"dialog_id": 1, "response": {"behavior": "approve"}}});
        let (instance, _serving) = served(tmp.path(), wrapperish(reply, Duration::from_secs(3)));
        let started = Instant::now();
        let out = dialog_out(
            hook_of("pre-tool-use"),
            &instance,
            Duration::from_millis(200),
            PLAN,
        );
        assert!(out.is_empty());
        assert!(started.elapsed() < Duration::from_secs(2));
    }

    /// `started_at` a second before this process's own start: the serving process is the recorded
    /// pid under another start time, so it is not the recorded wrapper.
    fn an_earlier_start() -> String {
        let start = viola_state::liveness::own_start(std::process::id()).expect("own start");
        let secs = chrono::DateTime::parse_from_rfc3339(&start)
            .expect("rfc3339")
            .timestamp();
        obs::timestamp(chrono::DateTime::from_timestamp(secs - 1, 0).expect("time"))
    }

    /// A server that fails the check is never asked: no `hook.dialog` frame, nothing printed.
    #[rstest]
    #[case::another_start_time(an_earlier_start())]
    #[case::started_at_not_a_time("s".to_owned())]
    fn ask_writes_no_frame_to_a_server_that_is_not_the_recorded_wrapper(
        #[case] started_at: String,
    ) {
        let tmp = tempfile::tempdir().expect("tempdir");
        let dialog = adapter()
            .classify_dialog(hook_of("pre-tool-use"), PLAN.as_bytes())
            .expect("classified")
            .expect("a dialog");
        let reply = json!({"ok": {"dialog_id": 1, "response": {"behavior": "approve"}}});
        let wrapper = wrapperish(reply, Duration::ZERO);
        let (instance, _serving) = served_as(tmp.path(), wrapper.clone(), &started_at);
        let start = Instant::now();
        let bounds = (spine_deadline(start), start + Duration::from_secs(5));
        assert_eq!(
            ask(&instance, &dialog, bounds.0, bounds.1),
            Asked::ServerUnverified
        );
        let out = dialog_out(
            hook_of("pre-tool-use"),
            &instance,
            Duration::from_secs(5),
            PLAN,
        );
        assert!(out.is_empty());
        assert!(wrapper.asked.lock().expect("asked").is_empty());
    }

    /// The two hook paths refuse an unverified server inside `hook.handle` and write their fail-open
    /// lines there (obs-plan §4, the must-trace spans): the event path's `hook-invoked`, its
    /// `hook-decision` following outside as on every fail-open path; the dialog path's
    /// `hook-invoked` and `hook-decision`; never a `channel.request` span or `channel-request` line.
    #[test]
    fn hook_refuses_an_unverified_server_inside_hook_handle() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let reply = json!({"ok": {"dialog_id": 1, "response": {"behavior": "approve"}}});
        let (instance, _serving) = served_as(
            tmp.path(),
            wrapperish(reply, Duration::ZERO),
            &an_earlier_start(),
        );
        both_hook_paths_refuse_inside_hook_handle(&instance, "server-verify-failed");
    }

    /// Runs the event path (a Stop) and the dialog path (a PreToolUse) against `instance` under a
    /// captured subscriber: the event path reads `detail`, the dialog path prints nothing, and the
    /// spans and lines seen are the two paths' fail-open trace.
    fn both_hook_paths_refuse_inside_hook_handle(instance: &Instance, detail: &'static str) {
        use tracing_subscriber::layer::SubscriberExt as _;
        let seen = crate::cmd::client::refused_seen::Seen::default();
        let subscriber = tracing_subscriber::registry().with(seen.clone());
        crate::test_support::with_scoped_default(subscriber, || {
            let started = Instant::now();
            let read = handle(
                adapter(),
                hook_of("stop"),
                instance,
                spine_deadline(started),
                &mut &br#"{"last_assistant_message": "x"}"#[..],
            )
            .expect("handled");
            assert_eq!(read, Some(detail));
            decided(hook_of("stop"), read, started);
            let out = dialog_out(
                hook_of("pre-tool-use"),
                instance,
                Duration::from_secs(5),
                PLAN,
            );
            assert!(out.is_empty());
        });
        assert_eq!(
            *seen.0.lock().expect("seen"),
            [
                "span hook.handle",
                "event \"hook-invoked\" in hook.handle",
                "span state.snapshot_recover",
                "event \"hook-decision\" in none",
                "span hook.handle",
                "span state.snapshot_recover",
                "event \"hook-invoked\" in hook.handle",
                "event \"hook-decision\" in hook.handle",
            ]
        );
    }

    /// A loosened socket directory, its recorded wrapper serving: both hook paths refuse it inside
    /// `hook.handle` and write their fail-open lines, no frame reaches the wrapper and nothing is
    /// printed. `served` binds where this process's own endpoint path lies, so the
    /// snapshot is re-pointed at a server in a directory of the test's own.
    #[cfg(unix)]
    #[test]
    fn hook_refuses_a_loosened_socket_directory_inside_hook_handle() {
        use std::os::unix::fs::PermissionsExt as _;
        let tmp = tempfile::tempdir().expect("tempdir");
        let instance = instance_in(tmp.path());
        let dir = tmp.path().join("sockets");
        viola_state::fs::create_private_dir(&dir).expect("the socket dir");
        let endpoint = dir.join("viola-test.sock");
        let endpoint = endpoint.to_str().expect("utf-8").to_owned();
        let reply = json!({"ok": {"dialog_id": 1, "response": {"behavior": "approve"}}});
        let wrapper = wrapperish(reply, Duration::ZERO);
        let _serving = viola_channel::Server::bind(&endpoint)
            .expect("bound")
            .serve(std::sync::Arc::clone(&wrapper) as std::sync::Arc<dyn viola_channel::Dispatch>);
        let me = std::process::id();
        let snapshot = viola_state::snapshot::InstanceSnapshot {
            endpoint: Some(endpoint),
            pid: me,
            started_at: viola_state::liveness::own_start(me).expect("own start"),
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
        };
        viola_state::snapshot::write_snapshot(&instance.dir, &snapshot).expect("snapshot");
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).expect("chmod");

        both_hook_paths_refuse_inside_hook_handle(&instance, "socket-dir-refused");
        assert!(wrapper.asked.lock().expect("asked").is_empty());
        let mode = std::fs::metadata(&dir).expect("meta").permissions().mode();
        assert_eq!(mode & 0o777, 0o755);
    }

    #[test]
    fn ask_reads_the_three_outcomes() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let dialog = adapter()
            .classify_dialog(hook_of("pre-tool-use"), PLAN.as_bytes())
            .expect("classified")
            .expect("a dialog");
        let start = Instant::now();
        let bounds = (spine_deadline(start), start + Duration::from_millis(200));
        let instance = instance_in(&tmp.path().join("no-endpoint"));
        assert_eq!(
            ask(&instance, &dialog, bounds.0, bounds.1),
            Asked::Unreachable
        );
        let late = json!({"ok": {"dialog_id": 1, "response": null}});
        let (instance, _serving) = served(tmp.path(), wrapperish(late, Duration::from_secs(3)));
        assert_eq!(ask(&instance, &dialog, bounds.0, bounds.1), Asked::Deadline);
    }

    #[rstest]
    #[case::not_json(b"not json".as_slice())]
    #[case::no_tool(br#"{"tool_input": {}}"#.as_slice())]
    #[case::outside_the_matcher(br#"{"tool_name": "Bash", "tool_input": {}}"#.as_slice())]
    fn handle_dialog_unreadable_or_foreign_stdin_prints_nothing(#[case] stdin: &[u8]) {
        let tmp = tempfile::tempdir().expect("tempdir");
        let instance = instance_in(tmp.path());
        let start = Instant::now();
        let mut out = Vec::new();
        handle_dialog(
            adapter(),
            hook_of("pre-tool-use"),
            &instance,
            (spine_deadline(start), dialog_deadline(start)),
            &mut &stdin[..],
            &mut out,
        )
        .expect("handled");
        assert!(out.is_empty());
    }

    #[test]
    fn handle_dialog_refuses_oversize_stdin_and_prints_nothing() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let instance = instance_in(tmp.path());
        let cap = usize::try_from(MAX_FRAME).expect("fits");
        let body = vec![b' '; cap + 1];
        let start = Instant::now();
        let mut out = Vec::new();
        handle_dialog(
            adapter(),
            hook_of("permission-request"),
            &instance,
            (spine_deadline(start), dialog_deadline(start)),
            &mut &body[..],
            &mut out,
        )
        .expect("handled");
        assert!(out.is_empty());
    }

    /// The frame bound is inclusive: a payload of exactly `MAX_FRAME` bytes is classified and its
    /// answer printed, where one byte more is refused.
    #[test]
    fn handle_dialog_with_a_payload_at_the_frame_bound_prints_the_decision_body() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let reply = json!({"ok": {"dialog_id": 3,
            "response": {"answers": {"Which color?": "red"}}}});
        let (instance, _serving) = served(tmp.path(), wrapperish(reply, Duration::ZERO));
        let cap = usize::try_from(MAX_FRAME).expect("fits");
        let mut padded = QUESTION.to_owned();
        padded.push_str(&" ".repeat(cap - QUESTION.len()));
        assert_eq!(padded.len(), cap);
        let out = dialog_out(
            hook_of("pre-tool-use"),
            &instance,
            Duration::from_secs(5),
            &padded,
        );
        let body: Value = serde_json::from_slice(&out).expect("one JSON body");
        assert_eq!(
            body["hookSpecificOutput"]["updatedInput"]["answers"],
            json!({"Which color?": "red"})
        );
    }

    #[rstest]
    #[case::answered(json!({"result": {"ok": {"dialog_id": 4, "response": {"behavior": "allow"}}}}), Asked::Replied { dialog_id: 4, response: Some(json!({"behavior": "allow"})) })]
    #[case::null(json!({"result": {"ok": {"dialog_id": 4, "response": null}}}), Asked::Replied { dialog_id: 4, response: None })]
    #[case::response_not_object(json!({"result": {"ok": {"dialog_id": 4, "response": "allow"}}}), Asked::Unreachable)]
    #[case::id_not_u64(json!({"result": {"ok": {"dialog_id": "4", "response": null}}}), Asked::Unreachable)]
    #[case::fault(json!({"error": {"code": -32603}}), Asked::Unreachable)]
    fn replied_reads_only_an_ok_with_an_id(#[case] reply: Value, #[case] asked: Asked) {
        assert_eq!(replied(&reply), asked);
    }

    /// The wrapper's side of `hook.event`: the notifications it was sent, kept.
    #[derive(Default)]
    struct Notified(std::sync::Mutex<Vec<String>>);

    impl viola_channel::Dispatch for Notified {
        fn dispatch(&self, method: &str, _: &Value) -> Result<Value, viola_channel::ProtocolError> {
            self.0.lock().expect("notified").push(method.to_owned());
            Ok(Value::Null)
        }
    }

    /// Only SessionEnd falls back to a direct append when the channel is out of reach, or when the
    /// server fails its check: a refused check is not a delivery, and no frame reaches it.
    #[rstest]
    #[case::unreachable(None, "channel-unreachable")]
    #[case::server_unverified(Some(an_earlier_start()), "server-verify-failed")]
    fn handle_appends_only_a_session_end_the_channel_did_not_take(
        #[case] impostor_started_at: Option<String>,
        #[case] detail: &str,
    ) {
        let tmp = tempfile::tempdir().expect("tempdir");
        let notified = std::sync::Arc::new(Notified::default());
        let (instance, _serving) = match &impostor_started_at {
            Some(started_at) => {
                let instance = instance_in(tmp.path());
                let endpoint =
                    viola_channel::endpoint_path(&instance.name, &instance.home).expect("path");
                if let Some(parent) = Path::new(&endpoint).parent() {
                    viola_state::fs::create_private_dir(parent).expect("socket dir");
                }
                let serving = viola_channel::Server::bind(&endpoint)
                    .expect("bound")
                    .serve(std::sync::Arc::clone(&notified)
                        as std::sync::Arc<dyn viola_channel::Dispatch>);
                let snapshot = viola_state::snapshot::InstanceSnapshot {
                    endpoint: Some(endpoint),
                    pid: std::process::id(),
                    started_at: started_at.clone(),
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
                };
                viola_state::snapshot::write_snapshot(&instance.dir, &snapshot).expect("snapshot");
                (instance, Some(serving))
            }
            None => (instance_in(tmp.path()), None),
        };
        assert_eq!(
            handled(hook_of("session-end"), &instance, br#"{"reason": "exit"}"#),
            Some(detail)
        );
        assert!(notified.0.lock().expect("notified").is_empty());
        let text = fs::read_to_string(instance.dir.join("events.ndjson")).expect("events");
        let line: Value = serde_json::from_str(text.trim_end()).expect("json");
        assert_eq!(text.lines().count(), 1);
        assert_eq!(line["kind"], "session-end");
        assert_eq!(line["source"], "hook");
        assert_eq!(line["instance"], "builder");
        assert_eq!(line["data"], json!({}));
    }

    /// The wrapper's side of two `hook.event`s, its first append held open: the first dispatch
    /// waits until a second has arrived or `HOLD` has passed, then records `first`; the second
    /// records `second` and releases the hold. The window is forced, never sampled.
    #[derive(Default)]
    struct HeldFirst {
        state: std::sync::Mutex<(usize, Vec<&'static str>)>,
        changed: std::sync::Condvar,
    }

    impl HeldFirst {
        const HOLD: Duration = Duration::from_millis(400);
    }

    impl viola_channel::Dispatch for HeldFirst {
        fn dispatch(&self, method: &str, _: &Value) -> Result<Value, viola_channel::ProtocolError> {
            assert_eq!(method, "hook.event");
            let mut state = self.state.lock().expect("state");
            state.0 += 1;
            if state.0 == 1 {
                let (mut state, _) = self
                    .changed
                    .wait_timeout_while(state, Self::HOLD, |s| s.0 < 2)
                    .expect("held");
                state.1.push("first");
            } else {
                state.1.push("second");
            }
            self.changed.notify_all();
            Ok(Value::Null)
        }
    }

    /// Two spine hooks the CLI runs one after another land in the order they ran: the first
    /// returns only once the wrapper has appended its event (residual `res-wmwjrte7`).
    #[test]
    fn deliver_waits_for_the_append_so_two_spine_hooks_land_in_order() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let held = std::sync::Arc::new(HeldFirst::default());
        let (instance, _serving) = served(tmp.path(), held.clone());
        let body = br#"{"last_assistant_message": "x"}"#;
        assert_eq!(handled(hook_of("stop"), &instance, body), None);
        assert_eq!(handled(hook_of("stop"), &instance, body), None);
        let state = held.state.lock().expect("state");
        let (state, _) = held
            .changed
            .wait_timeout_while(state, Duration::from_secs(5), |s| s.1.len() < 2)
            .expect("both recorded");
        assert_eq!(state.1, ["first", "second"]);
    }

    /// The wrapper's side of `hook.event`, answered only after `HOLD`, past the hook's deadline.
    struct Late;

    impl Late {
        const HOLD: Duration = Duration::from_secs(2);
    }

    impl viola_channel::Dispatch for Late {
        fn dispatch(&self, _: &str, _: &Value) -> Result<Value, viola_channel::ProtocolError> {
            std::thread::sleep(Self::HOLD);
            Ok(Value::Null)
        }
    }

    /// A frame that went out and got no reply by the deadline fails open as `deadline`, inside
    /// the spine budget, and appends no SessionEnd itself: the wrapper still holds the frame.
    #[test]
    fn handle_past_its_deadline_fails_open_with_deadline_and_appends_no_session_end() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (instance, _serving) = served(tmp.path(), std::sync::Arc::new(Late));
        let started = Instant::now();
        let got = handled(hook_of("session-end"), &instance, br#"{"reason": "exit"}"#);
        let took = started.elapsed();
        assert_eq!(got, Some("deadline"));
        assert!(took < Duration::from_secs(1), "{took:?}");
        assert!(!instance.dir.join("events.ndjson").exists());
    }

    /// The wrapper's side of `hook.event` when its append failed: `-32603`.
    struct Faulted;

    impl viola_channel::Dispatch for Faulted {
        fn dispatch(&self, _: &str, _: &Value) -> Result<Value, viola_channel::ProtocolError> {
            Err(viola_channel::ProtocolError::Internal)
        }
    }

    /// A fault reply is no delivery: it fails open as `channel-unreachable`, and the frame that
    /// went out is not appended a second time by the hook.
    #[test]
    fn handle_a_fault_reply_fails_open_unreachable_and_appends_no_session_end() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (instance, _serving) = served(tmp.path(), std::sync::Arc::new(Faulted));
        assert_eq!(
            handled(hook_of("session-end"), &instance, br#"{"reason": "exit"}"#),
            Some("channel-unreachable")
        );
        assert!(!instance.dir.join("events.ndjson").exists());
    }

    /// The wrapper's side of `hook.event`: each frame's id kept and signalled, the reply held
    /// for `HOLD`, past the hook's deadline.
    #[derive(Default)]
    struct HeldIds {
        ids: std::sync::Mutex<Vec<Option<u64>>>,
        seen: std::sync::Condvar,
    }

    impl HeldIds {
        const HOLD: Duration = Duration::from_secs(2);
    }

    impl viola_channel::Dispatch for HeldIds {
        fn dispatch(&self, _: &str, _: &Value) -> Result<Value, viola_channel::ProtocolError> {
            Ok(Value::Null)
        }

        fn dispatch_call(
            &self,
            call: &viola_channel::Call<'_>,
        ) -> Result<Value, viola_channel::ProtocolError> {
            self.ids.lock().expect("ids").push(call.id);
            self.seen.notify_all();
            std::thread::sleep(Self::HOLD);
            Ok(Value::Null)
        }
    }

    /// An async-tier hook, which the CLI does not await, sends the id-less notification and
    /// waits for no reply: it never fails open on a wrapper slow to append.
    #[test]
    fn deliver_sends_an_activity_hook_as_one_id_less_frame_and_waits_for_no_reply() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let held = std::sync::Arc::new(HeldIds::default());
        let (instance, _serving) = served(tmp.path(), held.clone());
        let started = Instant::now();
        let got = handled(
            hook_of("notification"),
            &instance,
            br#"{"message": "m", "session_id": "s"}"#,
        );
        let took = started.elapsed();
        assert_eq!(got, None);
        assert!(took < Duration::from_secs(1), "{took:?}");
        let ids = held.ids.lock().expect("ids");
        let (ids, _) = held
            .seen
            .wait_timeout_while(ids, Duration::from_secs(2), |ids| ids.is_empty())
            .expect("seen");
        assert_eq!(*ids, [None]);
    }

    /// `handled` with the hook's deadline given.
    fn handled_by(
        event: Hook,
        instance: &Instance,
        stdin: &[u8],
        deadline: Instant,
    ) -> Option<&'static str> {
        handle(adapter(), event, instance, deadline, &mut &stdin[..]).expect("handled")
    }

    /// A spine hook whose whole budget was spent before its request still writes its one frame:
    /// the wrapper receives it, the hook fails open as `deadline` (sent, no reply), and a SessionEnd
    /// so failed makes no direct append.
    #[rstest]
    #[case::stop("stop", r#"{"last_assistant_message": "x"}"#)]
    #[case::session_end("session-end", r#"{"reason": "exit"}"#)]
    fn handle_whose_budget_ran_out_before_the_request_still_sends_its_frame_and_fails_open_with_deadline(
        #[case] event: &str,
        #[case] body: &str,
    ) {
        let tmp = tempfile::tempdir().expect("tempdir");
        let held = std::sync::Arc::new(HeldIds::default());
        let (instance, _serving) = served(tmp.path(), held.clone());
        let past = Instant::now();
        let got = handled_by(hook_of(event), &instance, body.as_bytes(), past);
        assert_eq!(got, Some("deadline"));
        let ids = held.ids.lock().expect("ids");
        let (ids, _) = held
            .seen
            .wait_timeout_while(ids, Duration::from_secs(12), |ids| ids.is_empty())
            .expect("seen");
        assert_eq!(ids.len(), 1, "{ids:?}");
        assert!(!instance.dir.join("events.ndjson").exists());
    }

    /// An instance whose recorded endpoint is bound but never served: a wrapper that never reads.
    fn stalled(root: &Path) -> (Instance, viola_channel::Server) {
        let instance = instance_in(root);
        let endpoint = viola_channel::endpoint_path(&instance.name, &instance.home).expect("path");
        if let Some(parent) = Path::new(&endpoint).parent() {
            viola_state::fs::create_private_dir(parent).expect("socket dir");
        }
        let server = viola_channel::Server::bind(&endpoint).expect("bound");
        let me = std::process::id();
        let snapshot = viola_state::snapshot::InstanceSnapshot {
            endpoint: Some(endpoint),
            pid: me,
            started_at: viola_state::liveness::own_start(me).expect("own start"),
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
        };
        viola_state::snapshot::write_snapshot(&instance.dir, &snapshot).expect("snapshot");
        (instance, server)
    }

    /// An instance whose recorded endpoint is served by a wrapper that reads slowly but steadily:
    /// reads of at most 4096 bytes, each followed by a 20 ms pause, the reader's pace.
    fn steady(root: &Path) -> Instance {
        use interprocess::local_socket::traits::ListenerExt as _;
        use interprocess::local_socket::{GenericFilePath, ListenerOptions, ToFsName as _};
        use std::io::Read as _;
        let (instance, server) = stalled(root);
        drop(server);
        let endpoint = viola_channel::endpoint_path(&instance.name, &instance.home).expect("path");
        let listener = ListenerOptions::new()
            .name(
                endpoint
                    .as_str()
                    .to_fs_name::<GenericFilePath>()
                    .expect("name"),
            )
            .create_sync()
            .expect("bound");
        std::thread::spawn(move || {
            let Some(Ok(mut stream)) = listener.incoming().next() else {
                return;
            };
            let mut buf = [0u8; 4096];
            while let Ok(1..) = stream.read(&mut buf) {
                std::thread::sleep(Duration::from_millis(20));
            }
        });
        instance
    }

    /// A wrapper that reads slowly but steadily holds no hook past the send bound: its frame is
    /// cut whole within 1.5 s, the hook fails open as `send-deadline`, and nothing is appended.
    #[test]
    fn handle_whose_wrapper_reads_slowly_but_steadily_fails_open_with_send_deadline() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let instance = steady(tmp.path());
        let events = instance.dir.join("events.ndjson");
        let body = json!({"prompt": "x".repeat(4 << 20), "session_id": "s"}).to_string();
        let (tx, rx) = std::sync::mpsc::channel();
        let called = Instant::now();
        std::thread::spawn(move || {
            let _ = tx.send(handled(
                hook_of("user-prompt-submit"),
                &instance,
                body.as_bytes(),
            ));
        });
        let got = rx
            .recv_timeout(Duration::from_secs(3))
            .expect("returned inside 3 s");
        let took = called.elapsed();
        assert_eq!(got, Some("send-deadline"));
        assert!(took < Duration::from_millis(1500), "{took:?}");
        assert!(!events.exists());
    }

    /// An async-tier hook's notification is cut at the send bound too, and reads `send-deadline`.
    #[test]
    fn handle_of_an_async_tier_hook_cut_at_the_send_bound_reads_send_deadline() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (instance, server) = stalled(tmp.path());
        let body = json!({"tool_name": "x".repeat(1 << 20), "session_id": "s"}).to_string();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _held = server;
            let _ = tx.send(handled(
                hook_of("post-tool-use"),
                &instance,
                body.as_bytes(),
            ));
        });
        let got = rx
            .recv_timeout(Duration::from_secs(3))
            .expect("returned inside 3 s");
        assert_eq!(got, Some("send-deadline"));
    }

    /// A hook whose spine deadline passed before its write still attempts its frame once, never
    /// waiting: a frame the socket cannot take whole is cut at once, not 500 ms on.
    #[test]
    fn handle_whose_start_passed_the_spine_deadline_cuts_a_blocking_write_at_once() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (instance, _server) = stalled(tmp.path());
        let body = json!({"prompt": "x".repeat(1 << 20), "session_id": "s"}).to_string();
        let started = Instant::now()
            .checked_sub(Duration::from_secs(2))
            .expect("two seconds back");
        let called = Instant::now();
        let got = handled_by(
            hook_of("user-prompt-submit"),
            &instance,
            body.as_bytes(),
            spine_deadline(started),
        );
        let took = called.elapsed();
        assert_eq!(got, Some("send-deadline"));
        assert!(took < Duration::from_millis(400), "{took:?}");
    }

    /// A frame past what a never-read connection takes is cut at the send bound: the hook fails
    /// open as `send-deadline` inside 1.5 s and nothing is appended.
    #[test]
    fn handle_whose_wrapper_never_reads_fails_open_with_send_deadline() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (instance, _server) = stalled(tmp.path());
        let body = json!({"prompt": "x".repeat(1 << 20), "session_id": "s"}).to_string();
        let started = Instant::now();
        let got = handled(hook_of("user-prompt-submit"), &instance, body.as_bytes());
        let took = started.elapsed();
        assert_eq!(got, Some("send-deadline"));
        assert!(took < Duration::from_millis(1500), "{took:?}");
        assert!(!instance.dir.join("events.ndjson").exists());
    }

    /// A SessionEnd's frame carries empty data, so it fits what a never-read connection takes: it
    /// goes out, no reply comes, and the hook makes no direct append for a frame the wrapper holds.
    #[test]
    fn handle_session_end_to_a_wrapper_that_never_reads_makes_no_direct_append() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (instance, _server) = stalled(tmp.path());
        let body = json!({"reason": "exit", "padding": "x".repeat(1 << 20)}).to_string();
        let started = Instant::now();
        let got = handled(hook_of("session-end"), &instance, body.as_bytes());
        let took = started.elapsed();
        assert_eq!(got, Some("deadline"));
        assert!(took < Duration::from_millis(1500), "{took:?}");
        assert!(!instance.dir.join("events.ndjson").exists());
    }

    /// A dialog whose `hook.dialog` frame is cut at the send bound reads `SendDeadline`.
    #[test]
    fn ask_reads_a_write_cut_at_the_send_bound_as_send_deadline() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (instance, _server) = stalled(tmp.path());
        let plan = json!({"hook_event_name": "PreToolUse", "tool_name": "ExitPlanMode",
            "tool_input": {"plan": "p".repeat(1 << 20)}})
        .to_string();
        let dialog = adapter()
            .classify_dialog(hook_of("pre-tool-use"), plan.as_bytes())
            .expect("classified")
            .expect("a dialog");
        let start = Instant::now();
        let got = ask(
            &instance,
            &dialog,
            spine_deadline(start),
            start + Duration::from_secs(10),
        );
        assert_eq!(got, Asked::SendDeadline);
        assert!(start.elapsed() < Duration::from_millis(1500));
    }

    #[test]
    fn send_deadline_is_below_the_spine_deadline() {
        assert!(viola_channel::SEND_DEADLINE < viola_core::SPINE_DEADLINE);
    }

    /// Every `hook-decision` detail word a hook arm can write, from an explicit list of the
    /// variants (a new one fails the matches below), equals the closed seven.
    #[test]
    fn hook_decision_details_are_the_closed_seven() {
        let not_sent = |n: NotSent| match n {
            NotSent::Unreachable | NotSent::ServerUnverified | NotSent::SocketDir => n.detail(),
        };
        let undelivered = |u: Undelivered| match u {
            Undelivered::NotSent(_)
            | Undelivered::Deadline
            | Undelivered::SendDeadline
            | Undelivered::Unanswered => u.detail(),
        };
        let mut words: Vec<&str> = vec!["oversize-stdin", "malformed-json"];
        words.extend(
            [
                NotSent::Unreachable,
                NotSent::ServerUnverified,
                NotSent::SocketDir,
            ]
            .map(not_sent),
        );
        words.extend(
            [
                Undelivered::Deadline,
                Undelivered::SendDeadline,
                Undelivered::Unanswered,
            ]
            .map(undelivered),
        );
        for asked in [
            Asked::Deadline,
            Asked::SendDeadline,
            Asked::Unreachable,
            Asked::ServerUnverified,
            Asked::SocketDir,
        ] {
            match asked {
                Asked::Replied { .. } => {}
                Asked::Deadline
                | Asked::SendDeadline
                | Asked::Unreachable
                | Asked::ServerUnverified
                | Asked::SocketDir => words.extend(asked.detail()),
            }
        }
        words.sort_unstable();
        words.dedup();
        let mut want = vec![
            "oversize-stdin",
            "malformed-json",
            "channel-unreachable",
            "server-verify-failed",
            "socket-dir-refused",
            "deadline",
            "send-deadline",
        ];
        want.sort_unstable();
        assert_eq!(words, want);
    }
}
