//! The sync client. Every `params` carries `v`, `sender` and the additive `conn` (obs-plan D-10,
//! D-32).

use std::io::{self, BufReader};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use interprocess::local_socket::Stream;
use interprocess::local_socket::traits::StreamCommon;
use serde_json::{Map, Value, json};
use tracing::instrument;
use viola_core::obs::ObsEvent;
use viola_core::{SystemClock, VERSION, obs_event};

use crate::frame::{read_frame, write_frame, write_frame_until};
use crate::server::{Class, ResponseLine, method_label, wait_bounds, wait_outcome};
use crate::{ChannelError, PROTOCOL_V, ProtocolError};

/// The whole bound on a hook's frame write ([`Client::request_until`], [`Client::notify`]), from
/// the write's start and whatever its reply deadline left: written whole or cut by then, whatever
/// the reader's pace, so a wrapper that reads slowly or never costs the caller at most this.
pub const SEND_DEADLINE: std::time::Duration = std::time::Duration::from_millis(500);

/// This process's start instant in Unix-epoch milliseconds, taken once.
static T0_MS: OnceLock<u128> = OnceLock::new();
static CONNECTIONS: AtomicU64 = AtomicU64::new(0);

pub struct Client {
    reader: BufReader<Stream>,
    conn: String,
    next_id: u64,
    write_cap: Option<Instant>,
}

impl Client {
    /// `process` is the connecting role (`cli`, `hook`, `mcp`), the first part of `conn`.
    pub fn connect(endpoint: &str, process: &'static str) -> Result<Self, ChannelError> {
        Self::connect_by(endpoint, process, busy_deadline(Instant::now()))
    }

    /// `connect`; a Unix socket has no busy state, so `busy_until` waits for nothing.
    pub fn connect_by(
        endpoint: &str,
        process: &'static str,
        busy_until: Instant,
    ) -> Result<Self, ChannelError> {
        let stream = open_by(endpoint, busy_until).map_err(ChannelError::Connect)?;
        Ok(Self {
            reader: BufReader::new(stream),
            conn: next_conn(process),
            next_id: 1,
            write_cap: None,
        })
    }

    /// A later bound on the bounded writes than `SEND_DEADLINE` alone: a write ends by
    /// `min(its start + SEND_DEADLINE, cap)`, and one that starts past `cap` makes one attempt that
    /// never waits.
    #[must_use]
    pub fn with_write_cap(mut self, cap: Instant) -> Self {
        self.write_cap = Some(cap);
        self
    }

    /// When a bounded write starting now ends.
    fn cut_at(&self) -> Instant {
        let by_send = Instant::now() + SEND_DEADLINE;
        self.write_cap.map_or(by_send, |cap| cap.min(by_send))
    }

    /// `<process>-<pid>-<t0>-<n>`: correlation for the logs of both sides, never identity.
    pub fn conn(&self) -> &str {
        &self.conn
    }

    /// The pid of the process serving this connection, from the OS. Nothing is written or logged.
    pub fn server_pid(&self) -> Option<u32> {
        server_pid_of(self.reader.get_ref())
    }

    /// The effective uid of the process serving this connection, from the OS. Nothing is written
    /// or logged.
    pub fn server_euid(&self) -> Option<u32> {
        peer_euid_of(self.reader.get_ref())
    }

    /// One request and its reply, whole. Ids are integers, monotonic per connection.
    #[instrument(skip_all, name = "channel.request", fields(method = method, conn = self.conn.as_str()))]
    pub fn request(
        &mut self,
        method: &str,
        params: Map<String, Value>,
    ) -> Result<Value, ChannelError> {
        let started = Instant::now();
        let id = self.next_id;
        self.next_id += 1;
        let (frame, label) = request_frame(id, &self.conn, method, params);
        let mut logged = ResponseLine::client(started, id, &self.conn, label);
        let mut writer = self.reader.get_ref();
        let exchanged =
            write_frame(&mut writer, &frame).and_then(|()| read_frame(&mut self.reader));
        reply_from(&mut logged, label, exchanged)
    }

    /// [`Client::request`] whose reply is waited for until `deadline`. The frame is always written,
    /// on the calling thread, whatever the deadline left: only its write's own bound,
    /// `SEND_DEADLINE` from the write's start or the write cap, whichever first, ends it in total
    /// (`SendDeadline`), so a wrapper that reads takes it. The reply is read on its own
    /// thread, and one that has not arrived by `deadline` is `Deadline` (the thread is left to the
    /// process's exit). A dialog hook's wait for the wrapper's answer stops here even if the
    /// wrapper never answers.
    #[instrument(skip_all, name = "channel.request", fields(method = method, conn = self.conn.as_str()))]
    pub fn request_until(
        mut self,
        method: &'static str,
        params: Map<String, Value>,
        deadline: Instant,
    ) -> Result<Value, ChannelError> {
        let started = Instant::now();
        let id = self.next_id;
        self.next_id += 1;
        let (frame, label) = request_frame(id, &self.conn, method, params);
        let cut_at = self.cut_at();
        let mut writer = self.reader.get_ref();
        if let Err(error) = write_frame_until(&mut writer, &frame, cut_at, &SystemClock) {
            let mut logged = ResponseLine::client(started, id, &self.conn, label);
            return reply_from(&mut logged, label, Err(error));
        }
        let conn = self.conn;
        let mut reader = self.reader;
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::Builder::new()
            .name("channel-request".to_owned())
            .spawn(move || {
                let mut logged = ResponseLine::client(started, id, &conn, label);
                let reply = reply_from(&mut logged, label, read_frame(&mut reader));
                // The line is written as `logged` drops: before the reply goes back, so a caller's
                // own later line (a hook's decision) never precedes it.
                drop(logged);
                let _ = tx.send(reply);
            })
            .map_err(ChannelError::Io)?;
        match rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(reply) => reply,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => Err(ChannelError::Deadline),
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => Err(ChannelError::Closed),
        }
    }

    /// One id-less frame (`hook.event`): never answered, so nothing is read back. Its write is
    /// bounded as [`Client::request_until`]'s is, a cut reading `SendDeadline`.
    #[instrument(skip_all, name = "channel.request", fields(method = method, conn = self.conn.as_str()))]
    pub fn notify(
        &mut self,
        method: &str,
        mut params: Map<String, Value>,
    ) -> Result<(), ChannelError> {
        params.insert("v".to_owned(), PROTOCOL_V.into());
        params.insert("sender".to_owned(), VERSION.into());
        params.insert("conn".to_owned(), self.conn.clone().into());
        obs_event!(
            INFO,
            ObsEvent::ChannelRequest,
            conn = self.conn.as_str(),
            method = method_label(method),
            sender = VERSION,
            v = PROTOCOL_V,
        );
        let frame = json!({"jsonrpc": "2.0", "method": method, "params": params});
        let cut_at = self.cut_at();
        let mut writer = self.reader.get_ref();
        write_frame_until(&mut writer, &frame, cut_at, &SystemClock)
    }
}

/// The serving process's pid as the stream's peer credentials (`SO_PEERCRED`) give it.
pub(crate) fn server_pid_of(stream: &impl StreamCommon) -> Option<u32> {
    let pid = stream.peer_creds().ok()?.pid()?;
    u32::try_from(pid).ok()
}

/// Whether a peer is the owning user: only a reading equal to `own` is admitted, so a peer whose
/// euid cannot be read is refused. A plain function: one account cannot make a foreign peer.
pub fn peer_euid_admitted(observed: Option<u32>, own: u32) -> bool {
    observed == Some(own)
}

/// [`peer_euid_admitted`] against this process's own euid.
pub fn peer_admitted(observed: Option<u32>) -> bool {
    peer_euid_admitted(observed, own_euid())
}

fn own_euid() -> u32 {
    // SAFETY: `geteuid` takes no arguments, cannot fail and touches no memory.
    unsafe { libc::geteuid() }
}

/// The peer's effective uid as the stream's peer credentials give it, on either side of a
/// connection.
pub(crate) fn peer_euid_of(stream: &impl StreamCommon) -> Option<u32> {
    stream.peer_creds().ok()?.euid()
}

/// `<process>-<pid>-<t0>-<n>`, `n` counted over every connection this process opens, through either
/// client.
pub(crate) fn next_conn(process: &str) -> String {
    let n = CONNECTIONS.fetch_add(1, Ordering::Relaxed) + 1;
    format!("{process}-{}-{}-{n}", std::process::id(), t0_ms())
}

/// Request `id`'s frame, its `params` stamped with `v`, `sender` and `conn`, and its
/// `channel-request` line; the method's closed label comes back for the response line.
pub(crate) fn request_frame(
    id: u64,
    conn: &str,
    method: &str,
    mut params: Map<String, Value>,
) -> (Value, Option<&'static str>) {
    params.insert("v".to_owned(), PROTOCOL_V.into());
    params.insert("sender".to_owned(), VERSION.into());
    params.insert("conn".to_owned(), conn.into());
    let label = method_label(method);
    let frame = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
    let (after, timeout_ms) = wait_bounds(label, &frame["params"]);
    obs_event!(
        INFO,
        ObsEvent::ChannelRequest,
        corr = id,
        conn = conn,
        method = label,
        sender = VERSION,
        v = PROTOCOL_V,
        after = after,
        timeout_ms = timeout_ms,
    );
    (frame, label)
}

/// The reply line an exchange read, parsed, its class and `wait` outcome recorded on `logged`.
pub(crate) fn reply_from(
    logged: &mut ResponseLine<'_>,
    label: Option<&'static str>,
    exchanged: Result<Vec<u8>, ChannelError>,
) -> Result<Value, ChannelError> {
    let line = match exchanged {
        Ok(line) => line,
        Err(error) => {
            logged.outcome = unreachable_outcome(label, &error);
            return Err(error);
        }
    };
    let reply: Value = serde_json::from_slice(&line).map_err(ChannelError::Parse)?;
    logged.class = reply_class(&reply);
    logged.outcome = wait_outcome(label, &reply["result"]);
    Ok(reply)
}

/// A `wait` whose reply never arrived: the wrapper vanished under it (obs-plan §4 Scenario `wait` /
/// `last` Cleanup).
fn unreachable_outcome(method: Option<&str>, error: &ChannelError) -> Option<&'static str> {
    let vanished = matches!(error, ChannelError::Closed | ChannelError::Io(_));
    (method == Some("wait") && vanished).then_some("instance-unreachable")
}

/// How a reply reads: its fault when it is one of the five codes, else its result's class.
fn reply_class(reply: &Value) -> Class {
    match reply.get("error") {
        Some(error) => Class::Error(fault_of(error)),
        None => Class::of(&reply["result"]),
    }
}

/// The fault an `error` member names: its code, and for `-32602` its closed `data` (`supported` ·
/// `reason` · neither).
fn fault_of(error: &Value) -> Option<ProtocolError> {
    let code = error["code"].as_i64()?;
    let invalid = if error["data"].get("supported").is_some() {
        ProtocolError::UnsupportedVersion
    } else if error["data"].get("reason").is_some() {
        ProtocolError::ReleaseFromDriver
    } else {
        ProtocolError::InvalidParams
    };
    [
        ProtocolError::Parse,
        ProtocolError::InvalidRequest,
        ProtocolError::MethodNotFound,
        invalid,
        ProtocolError::Internal,
    ]
    .into_iter()
    .find(|fault| fault.code() == code)
}

fn t0_ms() -> u128 {
    *T0_MS.get_or_init(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis())
    })
}

/// A busy endpoint is waited for this long past the first attempt.
const BUSY_WITHIN: std::time::Duration = std::time::Duration::from_secs(2);

/// When an open that started at `start` stops waiting for a busy endpoint.
pub(crate) fn busy_deadline(start: Instant) -> Instant {
    start + BUSY_WITHIN
}

/// A Unix socket has no busy state to wait out: `busy_until` is unused.
fn open_by(endpoint: &str, busy_until: Instant) -> io::Result<Stream> {
    use interprocess::local_socket::traits::Stream as _;
    use interprocess::local_socket::{GenericFilePath, ToFsName as _};
    let _ = busy_until;
    Stream::connect(endpoint.to_fs_name::<GenericFilePath>()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_capture::{capture, capture_global, test_endpoint};
    use crate::{Dispatch, Server};
    use rstest::rstest;
    use std::sync::Arc;

    struct Ids;

    impl Dispatch for Ids {
        fn dispatch(&self, method: &str, params: &Value) -> Result<Value, ProtocolError> {
            match method {
                "hang" => {
                    std::thread::sleep(std::time::Duration::from_secs(2));
                    Ok(json!({"ok": {}}))
                }
                "wait" => Ok(
                    json!({"ok": {"event": {"kind": "turn-ended", "data": {}}, "cursor": 49102}}),
                ),
                "last" => Ok(
                    json!({"ok": {"conn": params["conn"], "v": params["v"], "sender": params["sender"]}}),
                ),
                "pause" => Ok(json!({"refusal": "human-typing", "detail": null})),
                _ => Err(ProtocolError::MethodNotFound),
            }
        }
    }

    fn served(label: &str) -> (tempfile::TempDir, String, crate::Serving) {
        let dir = crate::test_capture::socket_dir();
        let endpoint = test_endpoint(dir.path(), label);
        let serving = Server::bind(&endpoint).expect("bound").serve(Arc::new(Ids));
        (dir, endpoint, serving)
    }

    #[test]
    fn client_stamps_the_envelope_and_counts_ids_per_connection() {
        let (_dir, endpoint, _serving) = served("envelope");
        let mut client = Client::connect(&endpoint, "cli").expect("connect");
        let first = client.request("last", Map::new()).expect("first");
        assert_eq!(first["id"], 1);
        // The server takes `conn` out before its answer runs (the join is proven on the log lines).
        assert!(first["result"]["ok"]["conn"].is_null());
        assert_eq!(first["result"]["ok"]["v"], 1);
        assert_eq!(first["result"]["ok"]["sender"], "0.1.0");
        let second = client.request("frobnicate", Map::new()).expect("second");
        assert_eq!(second["id"], 2);
        assert_eq!(second["error"]["code"], -32601);
    }

    #[test]
    fn client_request_until_returns_a_reply_that_arrives_in_time() {
        let (_dir, endpoint, _serving) = served("until-ok");
        let client = Client::connect(&endpoint, "hook").expect("connect");
        let deadline = Instant::now() + std::time::Duration::from_secs(5);
        let reply = client
            .request_until("pause", Map::new(), deadline)
            .expect("reply");
        assert_eq!(reply["result"]["refusal"], "human-typing");
    }

    /// A reply still owed at the deadline is `Deadline`, returned at the deadline, not when the
    /// server finally answers.
    #[test]
    fn client_request_until_stops_waiting_at_the_deadline() {
        let (_dir, endpoint, _serving) = served("until-late");
        let client = Client::connect(&endpoint, "hook").expect("connect");
        let started = Instant::now();
        let deadline = started + std::time::Duration::from_millis(200);
        let got = client.request_until("hang", Map::new(), deadline);
        assert!(matches!(got, Err(ChannelError::Deadline)), "{got:?}");
        assert!(started.elapsed() < std::time::Duration::from_millis(1500));
        assert_eq!(
            ChannelError::Deadline.to_string(),
            "channel reply did not arrive in time"
        );
    }

    /// The wrapper's side of a call: each dispatched method kept and signalled.
    #[derive(Default)]
    struct Signalled {
        methods: std::sync::Mutex<Vec<String>>,
        seen: std::sync::Condvar,
    }

    impl Dispatch for Signalled {
        fn dispatch(&self, method: &str, _: &Value) -> Result<Value, ProtocolError> {
            self.methods
                .lock()
                .expect("methods")
                .push(method.to_owned());
            self.seen.notify_all();
            Ok(json!({"ok": {}}))
        }
    }

    /// A deadline already past at the call still sends the frame: the request is logged and
    /// written on the calling thread before any wait, so the wrapper receives it.
    #[test]
    fn client_request_until_writes_its_frame_before_it_returns_even_past_its_deadline() {
        let dir = crate::test_capture::socket_dir();
        let endpoint = test_endpoint(dir.path(), "until-past");
        let recorder = Arc::new(Signalled::default());
        let _serving = Server::bind(&endpoint)
            .expect("bound")
            .serve(recorder.clone());
        let client = Client::connect(&endpoint, "hook").expect("connect");
        let deadline = Instant::now();
        let (_, got) = capture(|| client.request_until("last", Map::new(), deadline));
        assert_eq!(got.events("channel-request").len(), 1, "{}", got.text());
        let methods = recorder.methods.lock().expect("methods");
        let (methods, _) = recorder
            .seen
            .wait_timeout_while(methods, std::time::Duration::from_secs(12), |m| {
                m.is_empty()
            })
            .expect("seen");
        assert_eq!(*methods, ["last"]);
    }

    /// A wrapper that never reads: the frame's write stops at `SEND_DEADLINE`, far before the
    /// reply deadline, as `SendDeadline`.
    #[test]
    fn client_request_until_bounds_its_write_to_a_wrapper_that_never_reads() {
        let dir = crate::test_capture::socket_dir();
        let endpoint = test_endpoint(dir.path(), "never-read");
        let _unserved = Server::bind(&endpoint).expect("bound");
        let client = Client::connect(&endpoint, "hook").expect("connect");
        let mut params = Map::new();
        params.insert("text".to_owned(), "x".repeat(1 << 20).into());
        let deadline = Instant::now() + std::time::Duration::from_secs(10);
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(client.request_until("send", params, deadline));
        });
        let got = rx
            .recv_timeout(std::time::Duration::from_secs(3))
            .expect("returned inside 3 s");
        assert!(matches!(got, Err(ChannelError::SendDeadline)), "{got:?}");
    }

    /// A wrapper that reads slowly but steadily: one connection accepted, then reads of at most
    /// 4096 bytes, each followed by a 20 ms pause, never a longer one. The pause is the reader's
    /// pace, the subject of the cases below. The count is the bytes it has read.
    fn steady_reader(label: &str) -> (tempfile::TempDir, String, Arc<AtomicU64>) {
        use interprocess::local_socket::traits::ListenerExt as _;
        use interprocess::local_socket::{GenericFilePath, ListenerOptions, ToFsName as _};
        use std::io::Read as _;
        let dir = crate::test_capture::socket_dir();
        let endpoint = test_endpoint(dir.path(), label);
        let listener = ListenerOptions::new()
            .name(
                endpoint
                    .as_str()
                    .to_fs_name::<GenericFilePath>()
                    .expect("name"),
            )
            .create_sync()
            .expect("bound");
        let read = Arc::new(AtomicU64::new(0));
        let counted = read.clone();
        std::thread::spawn(move || {
            let Some(Ok(mut stream)) = listener.incoming().next() else {
                return;
            };
            let mut buf = [0u8; 4096];
            while let Ok(n @ 1..) = stream.read(&mut buf) {
                counted.fetch_add(u64::try_from(n).expect("fits"), Ordering::Relaxed);
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        });
        (dir, endpoint, read)
    }

    /// A 4 MiB `text` param: past what the socket buffers, so the write waits on the reader.
    fn four_mib() -> Map<String, Value> {
        let mut params = Map::new();
        params.insert("text".to_owned(), "x".repeat(4 << 20).into());
        params
    }

    /// The write's bound is its whole length, not each blocked send: a steady reader that never
    /// pauses 500 ms still sees the write cut, within 1.5 s, before it has taken the frame.
    #[test]
    fn client_request_until_bounds_its_write_to_a_slow_steady_reader() {
        let (_dir, endpoint, read) = steady_reader("steady-until");
        let client = Client::connect(&endpoint, "hook").expect("connect");
        let deadline = Instant::now() + std::time::Duration::from_secs(10);
        let (tx, rx) = std::sync::mpsc::channel();
        let called = Instant::now();
        std::thread::spawn(move || {
            let _ = tx.send(client.request_until("send", four_mib(), deadline));
        });
        let got = rx
            .recv_timeout(std::time::Duration::from_secs(3))
            .expect("returned inside 3 s");
        let took = called.elapsed();
        assert!(matches!(got, Err(ChannelError::SendDeadline)), "{got:?}");
        assert!(took < std::time::Duration::from_millis(1500), "{took:?}");
        assert!(read.load(Ordering::Relaxed) < 4 << 20);
    }

    /// The async tier's notification is bounded the same way.
    #[test]
    fn client_notify_bounds_its_write_to_a_slow_steady_reader() {
        let (_dir, endpoint, read) = steady_reader("steady-notify");
        let mut client = Client::connect(&endpoint, "hook").expect("connect");
        let (tx, rx) = std::sync::mpsc::channel();
        let called = Instant::now();
        std::thread::spawn(move || {
            let _ = tx.send(client.notify("hook.event", four_mib()));
        });
        let got = rx
            .recv_timeout(std::time::Duration::from_secs(3))
            .expect("returned inside 3 s");
        let took = called.elapsed();
        assert!(matches!(got, Err(ChannelError::SendDeadline)), "{got:?}");
        assert!(took < std::time::Duration::from_millis(1500), "{took:?}");
        assert!(read.load(Ordering::Relaxed) < 4 << 20);
    }

    #[test]
    fn client_conn_has_the_documented_shape_and_counts_connections() {
        let (_dir, endpoint, _serving) = served("conn");
        let a = Client::connect(&endpoint, "hook").expect("a");
        let b = Client::connect(&endpoint, "hook").expect("b");
        let parts = |c: &Client| c.conn().split('-').map(str::to_owned).collect::<Vec<_>>();
        let (pa, pb) = (parts(&a), parts(&b));
        assert_eq!(pa.len(), 4, "{}", a.conn());
        assert_eq!(pa[0], "hook");
        assert_eq!(pa[1], std::process::id().to_string());
        assert!(pa[2].parse::<u128>().is_ok_and(|t0| t0 > 1_700_000_000_000));
        assert_eq!(pa[2], pb[2], "t0 is taken once per process");
        let (na, nb) = (
            pa[3].parse::<u64>().expect("n"),
            pb[3].parse::<u64>().expect("n"),
        );
        assert!(nb > na && na >= 1);
    }

    /// Both sides log the call, and `(conn, corr)` joins their lines (obs-plan D-25).
    #[test]
    fn client_and_server_log_the_call_under_one_conn_and_corr() {
        let got = capture_global();
        let (_dir, endpoint, _serving) = served("logs");
        let mut client = Client::connect(&endpoint, "cli").expect("connect");
        let conn = client.conn().to_owned();
        let reply = client.request("pause", Map::new()).expect("reply");
        assert_eq!(reply["result"]["refusal"], "human-typing");
        let span = got.span("channel.request");
        assert_eq!(span["method"], "pause");
        assert_eq!(span["conn"], conn.as_str());
        assert!(span.get("params").is_none());
        let requests = got.events("channel-request");
        let responses = got.events("channel-response");
        assert_eq!((requests.len(), responses.len()), (2, 2), "{}", got.text());
        for line in requests.iter().chain(&responses) {
            assert_eq!(line["corr"], 1);
            assert_eq!(line["conn"], conn.as_str());
            assert_eq!(line["method"], "pause");
        }
        assert!(responses.iter().all(|r| r["result_class"] == "refusal"));
        assert!(
            requests
                .iter()
                .all(|r| r["sender"] == "0.1.0" && r["v"] == 1)
        );
    }

    /// A woken `wait` on both sides: the request carries `after` and `timeout_ms`, the response the
    /// kind that woke it, joined by `conn` + `corr` (obs-plan §4 Scenario `wait` / `last`).
    #[test]
    fn client_and_server_log_a_woken_wait_with_its_bounds_and_outcome() {
        let got = capture_global();
        let (_dir, endpoint, _serving) = served("wait-logs");
        let mut client = Client::connect(&endpoint, "cli").expect("connect");
        let conn = client.conn().to_owned();
        let mut params = Map::new();
        params.insert("after".to_owned(), 48213.into());
        params.insert("timeout_ms".to_owned(), 500.into());
        let reply = client.request("wait", params).expect("reply");
        assert_eq!(reply["result"]["ok"]["cursor"], 49102);
        let requests = got.events("channel-request");
        let responses = got.events("channel-response");
        assert_eq!((requests.len(), responses.len()), (2, 2), "{}", got.text());
        for line in requests.iter().chain(&responses) {
            assert_eq!(line["corr"], 1);
            assert_eq!(line["conn"], conn.as_str());
            assert_eq!(line["method"], "wait");
        }
        assert!(
            requests
                .iter()
                .all(|r| r["after"] == 48213 && r["timeout_ms"] == 500)
        );
        assert!(responses.iter().all(|r| r["outcome"] == "turn-ended"));
    }

    #[test]
    fn unreachable_outcome_is_a_wait_whose_reply_never_came() {
        let reset = || ChannelError::Io(io::Error::from(io::ErrorKind::ConnectionReset));
        assert_eq!(
            unreachable_outcome(Some("wait"), &ChannelError::Closed),
            Some("instance-unreachable")
        );
        assert_eq!(
            unreachable_outcome(Some("wait"), &reset()),
            Some("instance-unreachable")
        );
        assert_eq!(
            unreachable_outcome(Some("wait"), &ChannelError::Oversize),
            None
        );
        assert_eq!(
            unreachable_outcome(Some("last"), &ChannelError::Closed),
            None
        );
        assert_eq!(unreachable_outcome(None, &reset()), None);
    }

    /// Every dispatched call, in order, as the wrapper's answer sees it.
    #[derive(Default)]
    struct Recorder(std::sync::Mutex<Vec<(String, Value)>>);

    impl Dispatch for Recorder {
        fn dispatch(&self, method: &str, params: &Value) -> Result<Value, ProtocolError> {
            let mut calls = self.0.lock().expect("calls");
            calls.push((method.to_owned(), params.clone()));
            Ok(json!({"ok": {}}))
        }
    }

    /// The notification is dispatched with its params (no `conn`), earns no reply and takes no id,
    /// and the connection carries the next request; its log line has no `corr`.
    #[test]
    fn client_notify_sends_one_unanswered_frame_and_keeps_the_connection() {
        let dir = crate::test_capture::socket_dir();
        let endpoint = test_endpoint(dir.path(), "notify");
        let recorder = Arc::new(Recorder::default());
        let _serving = Server::bind(&endpoint)
            .expect("bound")
            .serve(recorder.clone());
        let until = Instant::now() + std::time::Duration::from_millis(750);
        let mut client = Client::connect_by(&endpoint, "hook", until).expect("connect");
        let mut params = Map::new();
        params.insert(
            "event".to_owned(),
            json!({"kind": "session-end", "data": {}}),
        );
        let (sent, got) = crate::test_capture::capture(|| client.notify("hook.event", params));
        sent.expect("sent");
        let reply = client.request("last", Map::new()).expect("next request");
        assert_eq!(reply["id"], 1, "the notification took no id");

        let calls = recorder.0.lock().expect("calls");
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].0, "hook.event");
        assert_eq!(
            calls[0].1,
            json!({"v": 1, "sender": "0.1.0", "event": {"kind": "session-end", "data": {}}})
        );
        assert_eq!(calls[1].0, "last");
        let line = got.event("channel-request");
        assert!(line.get("corr").is_none(), "{line}");
        assert_eq!(line["method"], "hook.event");
        assert_eq!(line["conn"], client.conn());
        assert_eq!(line["sender"], "0.1.0");
        assert_eq!(line["v"], 1);
        assert_eq!(got.span("channel.request")["method"], "hook.event");
    }

    /// A global layer holding each `channel-response` line of `request_until`'s reply thread (the
    /// thread named `channel-request`; the server's line, written on its own worker, passes) until
    /// the test releases it, at most 2 s, then counting it: the window between the reply and its
    /// line held open, never sampled.
    #[derive(Clone, Default)]
    struct HeldResponses(Arc<(std::sync::Mutex<(bool, u32)>, std::sync::Condvar)>);

    impl HeldResponses {
        fn counted(&self) -> u32 {
            self.0.0.lock().expect("held").1
        }

        fn release(&self) {
            self.0.0.lock().expect("held").0 = true;
            self.0.1.notify_all();
        }
    }

    impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for HeldResponses {
        fn on_event(
            &self,
            event: &tracing::Event<'_>,
            _: tracing_subscriber::layer::Context<'_, S>,
        ) {
            let mut fields = crate::test_support::JsonFields::default();
            event.record(&mut fields);
            if fields.0.get("event") != Some(&json!("channel-response"))
                || std::thread::current().name() != Some("channel-request")
            {
                return;
            }
            let (lock, released) = &*self.0;
            let held = lock.lock().expect("held");
            let (mut held, _) = released
                .wait_timeout_while(held, std::time::Duration::from_secs(2), |h| !h.0)
                .expect("held");
            held.1 += 1;
        }
    }

    /// The hook's own log reads request, response, then its decision: `request_until` writes its
    /// `channel-response` line before it hands the reply back, so the line stands when it returns.
    #[test]
    fn client_request_until_writes_its_response_line_before_it_returns_the_reply() {
        use tracing_subscriber::layer::SubscriberExt as _;
        let held = HeldResponses::default();
        tracing::subscriber::set_global_default(tracing_subscriber::registry().with(held.clone()))
            .expect("first global subscriber");
        let (_dir, endpoint, _serving) = served("response-order");
        let client = Client::connect(&endpoint, "hook").expect("connect");
        let deadline = Instant::now() + std::time::Duration::from_secs(10);
        let reply = client.request_until("last", Map::new(), deadline);
        let counted = held.counted();
        held.release();
        assert!(reply.is_ok(), "{reply:?}");
        assert_eq!(
            counted, 1,
            "the response line was not written when the reply came back"
        );
    }

    /// A write that starts past its cap still makes its one attempt: a frame the socket takes
    /// whole reaches the wrapper.
    #[test]
    fn client_request_until_past_its_write_cap_still_sends_a_frame_the_socket_takes_whole() {
        let dir = crate::test_capture::socket_dir();
        let endpoint = test_endpoint(dir.path(), "past-cap");
        let recorder = Arc::new(Recorder::default());
        let _serving = Server::bind(&endpoint)
            .expect("bound")
            .serve(recorder.clone());
        let client = Client::connect(&endpoint, "hook")
            .expect("connect")
            .with_write_cap(Instant::now());
        let deadline = Instant::now() + std::time::Duration::from_secs(10);
        let reply = client
            .request_until("last", Map::new(), deadline)
            .expect("reply");
        assert_eq!(reply["result"]["ok"], json!({}));
        let calls = recorder.0.lock().expect("calls");
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].0, "last");
    }

    /// The test process serves the endpoint, so the connection reads its own pid as the server's.
    #[test]
    fn client_server_pid_is_the_serving_process() {
        let (_dir, endpoint, _serving) = served("server-pid");
        let client = Client::connect(&endpoint, "cli").expect("connect");
        assert_eq!(client.server_pid(), Some(std::process::id()));
    }

    /// The cross-user boundary by injected euids: one account cannot make a foreign peer.
    #[rstest]
    #[case::same_user(Some(1000), 1000, true)]
    #[case::foreign_user(Some(0), 1000, false)]
    #[case::foreign_when_root(Some(1000), 0, false)]
    #[case::unreadable_peer(None, 1000, false)]
    fn peer_euid_admitted_takes_only_the_owning_user(
        #[case] observed: Option<u32>,
        #[case] own: u32,
        #[case] admitted: bool,
    ) {
        assert_eq!(peer_euid_admitted(observed, own), admitted);
    }

    /// The test process serves the endpoint, so the connection reads its own euid.
    #[test]
    fn client_server_euid_is_this_user() {
        let (_dir, endpoint, _serving) = served("server-euid");
        let client = Client::connect(&endpoint, "cli").expect("connect");
        // SAFETY: `geteuid` takes no arguments, cannot fail and touches no memory.
        let own = unsafe { libc::geteuid() };
        assert_eq!(client.server_euid(), Some(own));
        assert!(peer_admitted(client.server_euid()));
        assert!(!peer_admitted(Some(own.wrapping_add(1))));
        assert!(!peer_admitted(None));
    }

    #[test]
    fn client_connect_by_to_a_missing_endpoint_is_not_found() {
        let dir = crate::test_capture::socket_dir();
        let endpoint = test_endpoint(dir.path(), "absent-by");
        let until = Instant::now() + std::time::Duration::from_secs(1);
        let Err(ChannelError::Connect(e)) = Client::connect_by(&endpoint, "hook", until) else {
            panic!("connected to nothing");
        };
        assert_eq!(e.kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn client_connect_to_a_missing_endpoint_is_not_found() {
        let dir = crate::test_capture::socket_dir();
        let endpoint = test_endpoint(dir.path(), "absent");
        let Err(ChannelError::Connect(e)) = Client::connect(&endpoint, "cli") else {
            panic!("connected to nothing");
        };
        assert_eq!(e.kind(), io::ErrorKind::NotFound);
    }

    #[rstest]
    #[case::ok(json!({"id": 1, "result": {"ok": {}}}), Class::Ok)]
    #[case::refusal(json!({"id": 1, "result": {"refusal": "unknown"}}), Class::Refusal)]
    #[case::fault(json!({"id": 1, "error": {"code": -32603}}), Class::Error(Some(ProtocolError::Internal)))]
    #[case::invalid_params(json!({"id": 1, "error": {"code": -32602, "data": null}}), Class::Error(Some(ProtocolError::InvalidParams)))]
    #[case::newer_peer(json!({"id": 1, "error": {"code": -32602, "data": {"supported": 1, "wrapper": "0.1.0"}}}), Class::Error(Some(ProtocolError::UnsupportedVersion)))]
    #[case::driver_release(json!({"id": 1, "error": {"code": -32602, "data": {"reason": "release-from-driver"}}}), Class::Error(Some(ProtocolError::ReleaseFromDriver)))]
    #[case::foreign_code(json!({"id": 1, "error": {"code": -1}}), Class::Error(None))]
    #[case::no_code(json!({"id": 1, "error": {}}), Class::Error(None))]
    fn reply_class_reads_the_outcome(#[case] reply: Value, #[case] want: Class) {
        assert_eq!(reply_class(&reply), want);
    }

    /// The deadline is two seconds AFTER the start, never before it.
    #[test]
    fn busy_deadline_is_two_seconds_after_the_start() {
        let start = Instant::now();
        assert_eq!(
            busy_deadline(start).saturating_duration_since(start),
            std::time::Duration::from_secs(2)
        );
    }

    #[test]
    fn fault_of_maps_all_five_codes() {
        for code in [-32700, -32600, -32601, -32602, -32603] {
            let fault = fault_of(&json!({"code": code}));
            assert_eq!(fault.map(ProtocolError::code), Some(code));
        }
        assert_eq!(fault_of(&json!({"code": -32000})), None);
    }

    /// The client's line names the cause its reply carries, as the server's line does.
    #[rstest]
    #[case::newer_peer(
        json!({"id": 1, "error": {"code": -32602, "message": "unsupported protocol version", "data": {"supported": 1, "wrapper": "0.1.0"}}}),
        "unsupported-version"
    )]
    #[case::invalid_params(
        json!({"id": 1, "error": {"code": -32602, "message": "invalid params", "data": null}}),
        "invalid-params"
    )]
    #[case::driver_release(
        json!({"id": 1, "error": {"code": -32602, "message": "invalid params", "data": {"reason": "release-from-driver"}}}),
        "release-from-driver"
    )]
    fn reply_from_logs_the_cause_of_each_invalid_params(
        #[case] reply: Value,
        #[case] detail: &str,
    ) {
        let (_, got) = capture(|| {
            let mut logged = ResponseLine::client(Instant::now(), 1, "cli-1-2-3", Some("send"));
            reply_from(&mut logged, None, Ok(reply.to_string().into_bytes()))
        });
        let response = got.event("channel-response");
        assert_eq!(response["detail"], detail);
        assert_eq!(response["error_code"], -32602);
        assert_eq!(response["level"], "WARN");
    }
}
