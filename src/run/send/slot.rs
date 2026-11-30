//! The one send in flight, the hook tap that claims its line, and its window.

use super::*;
use viola_state::liveness::process_start_time;

/// How often the waiting handler re-reads the clock against the window.
const STEP: Duration = Duration::from_millis(20);

pub(crate) type PasteFn = Box<dyn Fn(&str) -> Result<(), PtyError> + Send + Sync>;

pub(super) struct InFlight {
    pub(super) text: String,
    pub(super) confirms: Confirms,
    pub(super) state: Match,
    /// For a send its echo confirms: the remembered transcript and its end before the paste.
    pub(super) echo: Option<(PathBuf, u64)>,
}

/// What the sends and the hook tap share under one lock.
#[derive(Default)]
pub(super) struct Flight {
    pub(super) send: Option<InFlight>,
    /// The `agent_session_id` of the last `session-start` the tap took: `None` before the first,
    /// and when that line carried none.
    session: Option<String>,
    /// The transcript the last `session-start` the tap took carried, re-validated; `None` before
    /// the first and when that line carried none. Held here alone: no line, log or snapshot.
    pub(super) transcript: Option<PathBuf>,
    /// Set at a cut paste to the wheel's key count then: until a later key moves the count, or a
    /// prompt or a session edge clears it, every send is refused `paste-cut`. In memory only.
    pub(super) cut_at: Option<u64>,
    /// Set by a switch from its respawn request; see [`SwitchMark`]. In memory only.
    switch: Option<SwitchMark>,
}

/// A switch of the session `id`: until the new child's `session-start` no send is issued, and
/// after it the old child's late `session-end` of that id is screened once.
struct SwitchMark {
    id: String,
    child_pid: Option<u32>,
    started: bool,
    /// No `session-end` of the id has come since the request: the old child's may still come.
    screening: bool,
}

impl Flight {
    /// A switch stands between its respawn request and the new child's `session-start`.
    pub(super) fn switching(&self) -> bool {
        self.switch.as_ref().is_some_and(|mark| !mark.started)
    }

    /// Whether `line` is the old child's late `session-end`, to be dropped: one carrying the
    /// switched id, after the new child's `session-start`, while the new child runs. A
    /// `session-end` of the id before that start is the old child's own, appended as any is.
    fn screened(&mut self, line: &EventLine) -> bool {
        let Some(mark) = self.switch.as_mut() else {
            return false;
        };
        match line.kind {
            EventKind::SessionStart if !mark.started => {
                mark.started = true;
                if !mark.screening {
                    self.switch = None;
                }
                false
            }
            EventKind::SessionStart => {
                self.switch = None;
                false
            }
            EventKind::SessionEnd if line.data["agent_session_id"] == mark.id.as_str() => {
                let late = mark.started && mark.child_pid.and_then(process_start_time).is_some();
                mark.screening = false;
                if mark.started {
                    self.switch = None;
                }
                late
            }
            _ => false,
        }
    }

    /// Whether a prompt with the submitted `text` is the in-flight send's (the typed text or its
    /// CLI-trimmed form, `is_submitted_form`): it is then claimed, and only
    /// [`SendSlot::settle`] resolves it. A send that waits for a post-condition, or for nothing,
    /// is never a prompt's.
    fn claim(&mut self, text: &str) -> bool {
        match self.send.as_mut() {
            Some(f)
                if matches!((f.confirms, &f.state), (Confirms::Prompt, Match::Waiting))
                    && viola_agent_claude::hook::is_submitted_form(&f.text, text) =>
            {
                f.state = Match::Claimed;
                true
            }
            _ => false,
        }
    }

    /// A `session-start` about to be appended, its `data` read as fields that may be absent or
    /// `null`. Its id is the remembered one from here on, whatever its cause. The line is the
    /// in-flight send's when its id is a string and either that send waits for a new session, the
    /// cause is `clear` and the id differs from the one remembered before, or it waits for its
    /// compacted session, the cause is `compact` and the id equals the one remembered before (with
    /// nothing remembered, nothing equals it): it is then claimed, as by [`Flight::claim`].
    fn session_started(&mut self, data: &Value) -> bool {
        let id = data["agent_session_id"].as_str();
        let prior = std::mem::replace(&mut self.session, id.map(str::to_owned));
        let post = id.and_then(|id| match data["cause"].as_str() {
            Some("clear") if prior.as_deref() != Some(id) => Some(PostCondition::NewSession),
            Some("compact") if prior.as_deref() == Some(id) => {
                Some(PostCondition::CompactedSession)
            }
            _ => None,
        });
        match self.send.as_mut() {
            Some(f)
                if matches!(f.state, Match::Waiting)
                    && post.is_some_and(
                        |post| matches!(f.confirms, Confirms::Post(p) if p == post),
                    ) =>
            {
                f.state = Match::Claimed;
                true
            }
            _ => false,
        }
    }
}

/// The child's input and gate, set once the pump starts, the link set, set by the start, the one
/// send in flight, the wheel it reads before typing, and the version gate's reading.
pub(crate) struct SendSlot {
    pub(super) clock: Box<dyn Clock>,
    pub(super) cli_verified: bool,
    pub(super) wheel: Arc<WheelSlot>,
    pub(super) io: OnceLock<(PasteFn, Gate)>,
    pub(super) links: OnceLock<Arc<LinkSet>>,
    pub(super) snapshots: OnceLock<Arc<Snapshots>>,
    flight: Mutex<Flight>,
    settled: Condvar,
}

impl SendSlot {
    pub(crate) fn new(
        clock: impl Clock + 'static,
        cli_verified: bool,
        wheel: Arc<WheelSlot>,
    ) -> Self {
        Self {
            clock: Box::new(clock),
            cli_verified,
            wheel,
            io: OnceLock::new(),
            links: OnceLock::new(),
            snapshots: OnceLock::new(),
            flight: Mutex::default(),
            settled: Condvar::new(),
        }
    }

    /// The first call wins; the pump calls it once, before it starts.
    pub(crate) fn attach(&self, paste: PasteFn, gate: Gate) {
        let _ = self.io.set((paste, gate));
    }

    /// The first call wins; the start calls it once, before the endpoint serves.
    pub(crate) fn links_with(&self, links: Arc<LinkSet>) {
        let _ = self.links.set(links);
    }

    /// The first call wins; the start calls it once, before the endpoint serves.
    pub(crate) fn snapshots_with(&self, snapshots: Arc<Snapshots>) {
        let _ = self.snapshots.set(snapshots);
    }

    pub(super) fn flight(&self) -> MutexGuard<'_, Flight> {
        self.flight.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A switch's start, under the flight guard a send's own reads take: `decide` reads whether a
    /// send or another switch stands (a switch from its request to its new child's
    /// `session-start`), and its `Ok` id arms the switch mark before the guard is let go, so no
    /// send passes its rung while the child is replaced.
    pub(crate) fn begin_switch<R>(
        &self,
        decide: impl FnOnce(bool) -> Result<String, R>,
    ) -> Result<String, R> {
        let mut flight = self.flight();
        let busy = flight.send.is_some() || flight.switching();
        let id = decide(busy)?;
        flight.switch = Some(SwitchMark {
            id: id.clone(),
            child_pid: None,
            started: false,
            screening: true,
        });
        Ok(id)
    }

    /// The new child the switch's respawn started.
    pub(crate) fn switched_to(&self, child_pid: Option<u32>) {
        if let Some(mark) = self.flight().switch.as_mut() {
            mark.child_pid = child_pid;
        }
    }

    /// A switch that replaced no child: its mark is cleared.
    pub(crate) fn end_switch(&self) {
        self.flight().switch = None;
    }

    #[cfg(test)]
    pub(crate) fn flight_switching(&self) -> bool {
        self.flight().switch.is_some()
    }

    /// The claimed line was appended at `ts`, or (`None`) was not, and the send waits on.
    pub(crate) fn settle(&self, ts: Option<String>) {
        let mut flight = self.flight();
        if let Some(f) = flight
            .send
            .as_mut()
            .filter(|f| matches!(f.state, Match::Claimed))
        {
            f.state = ts.map_or(Match::Waiting, Match::Confirmed);
        }
        self.settled.notify_all();
    }

    /// The window: `Some(submitted_at)` on a match, `None` once it expires unclaimed; an echo
    /// send's match is one more stdout tag past its offset, polled each `STEP`, its `submitted_at`
    /// the wrapper's UTC time of that read. The send is
    /// closed under the same lock, so a line after the expiry is never claimed; the slot itself
    /// is emptied only by the send's `Reserved` guard, once its outcome is recorded.
    #[instrument(skip_all, name = "run.confirm_window", fields(window_ms = window_ms(self.window())))]
    pub(super) fn confirm(&self, opened: Instant) -> Option<String> {
        let deadline = opened + self.window();
        let mut flight = self.flight();
        loop {
            // The echo is read before the deadline is: a tag on disk when the window ends is the
            // send's. The read runs outside the flight guard, so the hook tap never waits on it.
            if let Some((path, from)) = flight
                .send
                .as_ref()
                .filter(|f| matches!(f.state, Match::Waiting))
                .and_then(|f| f.echo.clone())
            {
                drop(flight);
                let echoed = echo::tags_since(&path, from).is_some_and(|n| n >= 1);
                flight = self.flight();
                if echoed
                    && let Some(f) = flight
                        .send
                        .as_mut()
                        .filter(|f| matches!(f.state, Match::Waiting))
                {
                    f.state = Match::Confirmed(
                        Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
                    );
                }
            }
            match flight.send.as_ref().map(|f| &f.state) {
                Some(Match::Confirmed(ts)) => {
                    let ts = ts.clone();
                    close(&mut flight.send);
                    return Some(ts);
                }
                Some(Match::Waiting) if self.clock.now() >= deadline => {
                    close(&mut flight.send);
                    return None;
                }
                None | Some(Match::Closed) => return None,
                Some(Match::Waiting | Match::Claimed) => {}
            }
            flight = self
                .settled
                .wait_timeout(flight, STEP)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }

    /// The in-flight send's window: [`COMPACT_CONFIRM_WINDOW`] for a send that waits for its
    /// compacted session, [`CONFIRM_WINDOW_FALLBACK`] for every other, an echo send's included.
    fn window(&self) -> Duration {
        match self.flight().send.as_ref().map(|f| f.confirms) {
            Some(Confirms::Post(PostCondition::CompactedSession)) => COMPACT_CONFIRM_WINDOW,
            _ => CONFIRM_WINDOW_FALLBACK,
        }
    }
}

/// Appends a hook's event through the wait feed, which signals the parked `wait`s. The in-flight send's
/// own prompt, whatever origin the hook filed, is the driver's: the match keys on the normalised
/// text, never on the hook's origin, and the waiting send settles only once the relabelled line is
/// on disk. Any other prompt the hook filed `human` was typed by the human, who then holds the wheel,
/// save one told as a scheduled wake's fire: no human editing byte crossed stdin since the previous
/// human-filed prompt, the last turn end counted at least one scheduled wake, and the CLI is
/// verified. That prompt is relabelled `harness` and moves no wheel. Every human-filed prompt clears
/// the stdin mark; a turn end, a `release` and a driver or harness prompt leave it. A `harness`
/// prompt never moves the wheel. A prompt of any origin starts a turn; `turn-ended`,
/// `session-start` and `session-end` end it, a turn end recording its wake count and a session
/// edge clearing it. A `session-start` that is the in-flight send's
/// post-condition is claimed and settled the same way, its line appended unchanged. A
/// `session-start` whose `agent_session_id` is a string has the snapshot record that id before the
/// line can be read, so whoever reads the line finds the snapshot already written. A
/// `session-start` replaces the remembered transcript with its own `transcript`, none clearing it.
pub(crate) fn append_hook_event(
    slot: &SendSlot,
    feed: &WaitFeed,
    instance_dir: &Path,
    mut line: EventLine,
    transcript: Option<PathBuf>,
) -> Result<(), StateError> {
    // One flight guard over the claim and the turn and wheel moves: a send's post-gate reads and
    // its paste hold the same guard, so a turn the wrapper learns of either refuses the send
    // before anything is typed or began after the text went in. Flight before `held`, as in `send`.
    let claimed = {
        let mut flight = slot.flight();
        if flight.screened(&line) {
            return Ok(());
        }
        let prompt = line.kind == EventKind::PromptSubmitted
            && line.data["text"]
                .as_str()
                .is_some_and(|text| flight.claim(text));
        if prompt {
            line.data["origin"] = json!("driver");
        }
        let claimed =
            prompt || (line.kind == EventKind::SessionStart && flight.session_started(&line.data));
        if line.kind == EventKind::SessionStart {
            flight.transcript = transcript;
        }
        if matches!(
            line.kind,
            EventKind::PromptSubmitted | EventKind::SessionStart | EventKind::SessionEnd
        ) {
            flight.cut_at = None;
        }
        // Before the line can be read, as the wheel below: a driver that read `turn-ended` is
        // never refused by that turn. The turn is marked ahead of the human's wheel move, so a
        // `release` between the two still clears it.
        match line.kind {
            EventKind::PromptSubmitted => slot.wheel.turn_started(),
            EventKind::TurnEnded => {
                slot.wheel.turn_ended();
                slot.wheel
                    .count_wakes(line.data["scheduled_wakes"].as_u64());
            }
            EventKind::SessionStart | EventKind::SessionEnd => {
                slot.wheel.turn_ended();
                slot.wheel.count_wakes(None);
            }
            _ => {}
        }
        // Moved before the line can be read: whoever sees the human's prompt on disk already sees
        // the human's wheel, so a `release` made after it is never undone by it.
        if line.kind == EventKind::PromptSubmitted && line.data["origin"] == "human" {
            let typed = slot.wheel.take_typed();
            if told_as_wake(typed, slot.wheel.wakes(), slot.cli_verified) {
                line.data["origin"] = json!("harness");
            } else {
                slot.wheel.human_input();
            }
        }
        claimed
    };
    let session = (line.kind == EventKind::SessionStart)
        .then(|| line.data["agent_session_id"].as_str())
        .flatten();
    if let (Some(id), Some(snapshots)) = (session, slot.snapshots.get())
        && let Err(e) = snapshots.update(|snapshot| snapshot.agent_session_id = Some(id.to_owned()))
    {
        // The line is never appended, so no later settle comes: back to `Waiting`, where
        // `confirm`'s deadline closes it.
        if claimed {
            slot.settle(None);
        }
        return Err(e);
    }
    let appended = feed.appending(&line, || append_event(instance_dir, &line));
    if claimed {
        slot.settle(appended.is_ok().then(|| line.ts.clone()));
    }
    appended
}

/// A keyless human-filed prompt after a turn end that counted a scheduled wake, on a verified CLI,
/// is the wake's own fire: no human byte produced it.
fn told_as_wake(typed: bool, wakes: Option<u64>, cli_verified: bool) -> bool {
    !typed && wakes.is_some_and(|n| n >= 1) && cli_verified
}

fn close(flight: &mut Option<InFlight>) {
    if let Some(f) = flight.as_mut() {
        f.state = Match::Closed;
    }
}

fn window_ms(window: Duration) -> u64 {
    u64::try_from(window.as_millis()).unwrap_or(u64::MAX)
}

/// Empties the slot on every path out of a send that reserved it, a panic included.
pub(super) struct Reserved<'a>(pub(super) &'a SendSlot);

impl Drop for Reserved<'_> {
    fn drop(&mut self) {
        self.0.flight().send = None;
    }
}

#[cfg(test)]
mod tests {
    use super::super::test_support::*;

    use super::*;
    use std::sync::Arc;

    use rstest::rstest;

    use viola_state::snapshot::{InstanceSnapshot, Wheel, read_snapshot};

    /// A send whose outcome is decided but not yet recorded still holds the slot: a next send is
    /// `turn-running`, a late prompt with its text is not claimed, and only its own guard frees it.
    #[test]
    fn send_closed_send_keeps_the_slot_until_its_guard_drops() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let slot = SendSlot::new(FixedClock(Instant::now()), false, Arc::default());
        slot.flight().send = Some(InFlight {
            text: "decided".to_owned(),
            confirms: Confirms::Prompt,
            state: Match::Closed,
            echo: None,
        });
        let params = json!({"v": 1, "text": "next"});
        let reply = send(&slot, &name(), tmp.path(), &call(&params, 1)).expect("answered");
        assert_eq!(reply["detail"], "turn-running");
        append_hook_event(&slot, &feed(), tmp.path(), prompt("decided", "human"), None)
            .expect("hook");
        assert_eq!(events(tmp.path())[1]["data"]["origin"], "human");
        assert!(slot.confirm(Instant::now()).is_none());
        assert!(
            slot.flight().send.is_some(),
            "only the send's own guard frees it"
        );
        drop(Reserved(&slot));
        assert!(slot.flight().send.is_none());
    }

    /// The window expires with the send unclaimed: the send is closed then, so its text arriving
    /// later is filed as typed, never claimed, and a second read of the window finds nothing.
    #[test]
    fn send_expired_window_closes_the_send_so_a_late_line_is_not_claimed() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let opened = Instant::now();
        let slot = SendSlot::new(
            FixedClock(opened + CONFIRM_WINDOW_FALLBACK),
            false,
            Arc::default(),
        );
        slot.flight().send = Some(InFlight {
            text: "late".to_owned(),
            confirms: Confirms::Prompt,
            state: Match::Waiting,
            echo: None,
        });
        assert_eq!(slot.confirm(opened), None);
        append_hook_event(&slot, &feed(), tmp.path(), prompt("late", "human"), None).expect("hook");
        assert_eq!(events(tmp.path())[0]["data"]["origin"], "human");
        assert_eq!(slot.confirm(opened), None, "nothing was claimed");
    }

    #[test]
    fn send_window_expiry_is_no_prompt_submitted_with_the_cursor() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let base = Instant::now();
        let slot = SendSlot::new(JumpClock(Mutex::new(base)), false, Arc::default());
        let (pastes, _pasted) = Pastes::new();
        slot.attach(pastes.paste_fn(), quiet_gate(base));
        let params = json!({"v": 1, "text": "hello"});
        let reply = send(&slot, &name(), tmp.path(), &call(&params, 1)).expect("answered");
        assert_eq!(
            reply,
            json!({"refusal": "not-delivered", "detail": "no-prompt-submitted"})
        );
        let events = events(tmp.path());
        assert_eq!(events[1]["data"]["cursor"], 0);
        // A prompt after the window is no longer the send's.
        append_hook_event(&slot, &feed(), tmp.path(), prompt("hello", "human"), None)
            .expect("hook");
        assert_eq!(
            super::tests::events(tmp.path())[2]["data"]["origin"],
            "human"
        );
    }

    #[test]
    fn send_second_while_one_is_in_flight_is_turn_running_and_types_nothing() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let base = Instant::now();
        let slot = SendSlot::new(FixedClock(base), false, Arc::default());
        let (pastes, pasted) = Pastes::new();
        slot.attach(pastes.paste_fn(), quiet_gate(base));
        let first = json!({"v": 1, "text": "first"});
        let second = json!({"v": 1, "text": "second"});
        let (a, b) = std::thread::scope(|s| {
            let sending = s.spawn(|| send(&slot, &name(), tmp.path(), &call(&first, 1)));
            pasted.recv().expect("pasted");
            let b = send(&slot, &name(), tmp.path(), &call(&second, 2));
            append_hook_event(&slot, &feed(), tmp.path(), prompt("first", "human"), None)
                .expect("hook");
            (sending.join().expect("send thread"), b)
        });
        assert_eq!(
            b.expect("answered"),
            json!({"refusal": "not-delivered", "detail": "turn-running"})
        );
        assert_eq!(a.expect("answered")["ok"]["cursor"], 0);
        assert_eq!(pastes.all(), ["first"]);
        assert_eq!(
            kinds(tmp.path()),
            [
                "send-issued",
                "send-refused",
                "prompt-submitted",
                "send-confirmed"
            ]
        );
    }

    /// The appended line reaches the wait feed; a line that never landed does not.
    #[test]
    fn send_append_hook_event_signals_the_wait_feed_after_the_append() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let slot = SendSlot::new(FixedClock(Instant::now()), false, Arc::default());
        let feed = feed();
        let ended = |message: &str| {
            EventLine::new(
                &name(),
                EventKind::TurnEnded,
                Source::Hook,
                json!({"last_assistant_message": message}),
                Utc::now(),
            )
        };
        let missing = tmp.path().join("missing");
        assert!(append_hook_event(&slot, &feed, &missing, ended("lost"), None).is_err());
        let none = json!({"ok": {"last_assistant_message": null, "ts": null}});
        assert_eq!(feed.last(&json!({"v": 1})), Ok(none));
        let landed = ended("landed");
        let ts = landed.ts.clone();
        append_hook_event(&slot, &feed, tmp.path(), landed, None).expect("hook");
        assert_eq!(kinds(tmp.path()), ["turn-ended"]);
        assert_eq!(
            feed.last(&json!({"v": 1})),
            Ok(json!({"ok": {"last_assistant_message": "landed", "ts": ts}}))
        );
    }

    /// A prompt of any origin starts a turn. An unsent human prompt also takes the wheel, whose
    /// rung comes first.
    #[rstest]
    #[case::harness(HARNESS_TURN, "harness", "not-delivered", Some("turn-running"))]
    #[case::human("typed by the human", "human", "human-typing", None)]
    fn send_a_prompt_of_any_origin_starts_a_turn(
        #[case] text: &str,
        #[case] origin: &str,
        #[case] refusal: &str,
        #[case] detail: Option<&str>,
    ) {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (slot, pastes) = mute_child();
        append_hook_event(&slot, &feed(), tmp.path(), prompt(text, origin), None).expect("hook");
        assert!(slot.wheel.turn_running());
        let params = json!({"v": 1, "text": "hello"});
        let reply = send(&slot, &name(), tmp.path(), &call(&params, 1)).expect("answered");
        assert_eq!(reply, json!({"refusal": refusal, "detail": detail}));
        assert!(pastes.all().is_empty(), "nothing typed");
        assert_refused_without_a_cursor(tmp.path(), detail);
        assert_eq!(kinds(tmp.path()), ["prompt-submitted", "send-refused"]);
    }

    fn snapshot_of(dir: &Path) -> InstanceSnapshot {
        InstanceSnapshot {
            endpoint: None,
            pid: 1,
            started_at: "s".to_owned(),
            pinned_bin: "b".to_owned(),
            cli_verified: false,
            cli_version: None,
            wheel: Wheel::Driver,
            links: Vec::new(),
            child_pid: Some(7),
            pending_dialog: None,
            cwd: dir.to_str().map(str::to_owned),
            agent_session_id: None,
            lineage: None,
            launch: None,
            window: None,
        }
    }

    /// Each `session-start` whose id is a string rewrites the snapshot's id with its line (a
    /// `startup`, then a `clear`); one whose id is `null` or absent writes nothing.
    #[test]
    fn send_session_start_records_its_string_id_in_the_snapshot() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (slot, _pastes) = mute_child();
        let snapshots = Arc::new(Snapshots::new(tmp.path().to_path_buf()));
        snapshots.init(snapshot_of(tmp.path())).expect("init");
        slot.snapshots_with(Arc::clone(&snapshots));
        let start = |data: Value| {
            append_hook_event(
                &slot,
                &feed(),
                tmp.path(),
                hook_line(EventKind::SessionStart, data),
                None,
            )
            .expect("hook");
        };
        let id = |dir: &Path| read_snapshot(dir).expect("snapshot").agent_session_id;
        start(json!({"cause": "startup", "agent_session_id": "s-1"}));
        assert_eq!(id(tmp.path()).as_deref(), Some("s-1"));
        start(json!({"cause": "clear", "agent_session_id": "s-2"}));
        assert_eq!(id(tmp.path()).as_deref(), Some("s-2"));
        let written = std::fs::read(tmp.path().join("snapshot.json")).expect("bytes");
        start(json!({"cause": "resume", "agent_session_id": null}));
        start(json!({"cause": "compact"}));
        append_hook_event(&slot, &feed(), tmp.path(), prompt("typed", "human"), None)
            .expect("hook");
        let after = std::fs::read(tmp.path().join("snapshot.json")).expect("bytes");
        assert_eq!(after, written, "nothing written");
        assert_eq!(kinds(tmp.path()).len(), 5);
    }

    /// A claimed `session-start` whose snapshot write fails is never appended, so its settle never
    /// comes from the append: the line goes back to waiting and the send closes at its window.
    #[test]
    fn send_a_claimed_session_start_whose_snapshot_write_fails_ends_unconfirmed() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let gone = tempfile::tempdir().expect("snapshot dir");
        let opened = Instant::now();
        let slot = SendSlot::new(
            FixedClock(opened + Duration::from_secs(60)),
            true,
            Arc::default(),
        );
        let snapshots = Arc::new(Snapshots::new(gone.path().to_path_buf()));
        snapshots.init(snapshot_of(gone.path())).expect("init");
        slot.snapshots_with(Arc::clone(&snapshots));
        gone.close().expect("snapshot dir removed");
        slot.flight().send = Some(InFlight {
            text: "/clear".to_owned(),
            confirms: classify("/clear", true),
            state: Match::Waiting,
            echo: None,
        });
        let line = hook_line(
            EventKind::SessionStart,
            json!({"cause": "clear", "agent_session_id": "s-2"}),
        );
        assert!(append_hook_event(&slot, &feed(), tmp.path(), line, None).is_err());
        assert!(events(tmp.path()).is_empty(), "no line written");
        let (tx, rx) = std::sync::mpsc::channel();
        let confirmed = std::thread::scope(|s| {
            s.spawn(|| tx.send(slot.confirm(opened)).expect("receiver"));
            let got = rx.recv_timeout(Duration::from_secs(2));
            if got.is_err() {
                slot.settle(None);
            }
            got
        });
        assert_eq!(confirmed, Ok(None), "the window closed the send");
        assert!(matches!(
            slot.flight().send.as_ref().map(|f| &f.state),
            Some(Match::Closed)
        ));
    }

    /// Without the snapshot handle the line is still appended.
    #[test]
    fn send_session_start_without_the_snapshot_handle_is_appended() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (slot, _pastes) = mute_child();
        let line = hook_line(
            EventKind::SessionStart,
            json!({"cause": "startup", "agent_session_id": "s-1"}),
        );
        append_hook_event(&slot, &feed(), tmp.path(), line, None).expect("hook");
        assert_eq!(kinds(tmp.path()), ["session-start"]);
        assert!(read_snapshot(tmp.path()).is_none());
    }

    /// `turn-ended`, `session-start` and `session-end` end a turn; `activity` does not.
    #[rstest]
    #[case::turn_ended(EventKind::TurnEnded, json!({"last_assistant_message": "done"}), true)]
    #[case::api_error_turn_end(
        EventKind::TurnEnded,
        json!({"last_assistant_message": null, "background_tasks": null, "cause": "api-error"}),
        true
    )]
    #[case::rate_limited_turn_end(
        EventKind::TurnEnded,
        json!({"last_assistant_message": null, "background_tasks": null, "cause": "rate-limited"}),
        true
    )]
    #[case::session_start(EventKind::SessionStart, json!({"cause": "clear"}), true)]
    #[case::session_end(EventKind::SessionEnd, json!({}), true)]
    #[case::activity(EventKind::Activity, json!({}), false)]
    fn send_a_turn_end_lets_the_next_send_past_the_rung(
        #[case] kind: EventKind,
        #[case] data: Value,
        #[case] ends: bool,
    ) {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (slot, pastes) = mute_child();
        append_hook_event(
            &slot,
            &feed(),
            tmp.path(),
            prompt(HARNESS_TURN, "harness"),
            None,
        )
        .expect("hook");
        append_hook_event(&slot, &feed(), tmp.path(), hook_line(kind, data), None).expect("hook");
        let params = json!({"v": 1, "text": "hello"});
        let reply = send(&slot, &name(), tmp.path(), &call(&params, 1)).expect("answered");
        if ends {
            assert_eq!(
                reply,
                json!({"refusal": "not-delivered", "detail": "no-prompt-submitted"})
            );
            assert_eq!(pastes.all(), ["hello"]);
        } else {
            assert_eq!(
                reply,
                json!({"refusal": "not-delivered", "detail": "turn-running"})
            );
            assert!(pastes.all().is_empty(), "nothing typed");
            assert_refused_without_a_cursor(tmp.path(), Some("turn-running"));
        }
    }

    /// The driver's own prompt starts a turn too: the next send is `turn-running` until its
    /// `turn-ended`.
    #[test]
    fn send_after_a_confirmed_send_is_turn_running_until_turn_ended() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let base = Instant::now();
        let jumping = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let clock = SwitchClock {
            now: Mutex::new(base),
            jumping: Arc::clone(&jumping),
        };
        let slot = SendSlot::new(clock, false, Arc::default());
        let (pastes, pasted) = Pastes::new();
        slot.attach(pastes.paste_fn(), quiet_gate(base));
        assert_eq!(
            confirmed(&slot, tmp.path(), &pasted, "first")["ok"]["cursor"],
            0
        );
        let params = json!({"v": 1, "text": "second"});
        jumping.store(true, std::sync::atomic::Ordering::SeqCst);
        let reply = send(&slot, &name(), tmp.path(), &call(&params, 2)).expect("answered");
        jumping.store(false, std::sync::atomic::Ordering::SeqCst);
        assert_eq!(
            reply,
            json!({"refusal": "not-delivered", "detail": "turn-running"})
        );
        assert_refused_without_a_cursor(tmp.path(), Some("turn-running"));
        assert_eq!(pastes.all(), ["first"]);
        let ended = hook_line(
            EventKind::TurnEnded,
            json!({"last_assistant_message": "done"}),
        );
        append_hook_event(&slot, &feed(), tmp.path(), ended, None).expect("hook");
        assert!(confirmed(&slot, tmp.path(), &pasted, "second")["ok"]["cursor"].is_u64());
        assert_eq!(pastes.all(), ["first", "second"]);
        assert_eq!(
            kinds(tmp.path()),
            [
                "send-issued",
                "prompt-submitted",
                "send-confirmed",
                "send-refused",
                "turn-ended",
                "send-issued",
                "prompt-submitted",
                "send-confirmed"
            ]
        );
        assert_eq!(slot.wheel.holder(), Wheel::Driver);
    }

    #[test]
    fn send_confirm_window_is_the_fallback() {
        let slot = SendSlot::new(FixedClock(Instant::now()), true, Arc::default());
        assert_eq!(window_ms(slot.window()), 10_000, "no send in flight");
        slot.flight().send = Some(InFlight {
            text: "hello".to_owned(),
            confirms: Confirms::Prompt,
            state: Match::Waiting,
            echo: None,
        });
        assert_eq!(window_ms(slot.window()), 10_000);
    }

    /// A `/compact` send on a verified CLI waits its own 40 s window; a `/clear` send and an
    /// ordinary send keep the 10 s fallback.
    #[rstest]
    #[case::compact("/compact", 40_000)]
    #[case::clear("/clear", 10_000)]
    #[case::ordinary("hello", 10_000)]
    fn send_compact_confirm_window_is_its_own_bound(#[case] text: &str, #[case] ms: u64) {
        let slot = SendSlot::new(FixedClock(Instant::now()), true, Arc::default());
        slot.flight().send = Some(InFlight {
            text: text.to_owned(),
            confirms: classify(text, true),
            state: Match::Waiting,
            echo: None,
        });
        assert_eq!(window_ms(slot.window()), ms);
        assert_eq!(slot.window(), Duration::from_millis(ms));
    }
}
