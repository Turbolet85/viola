//! The wrapper's `wait` and `last` (architecture [Message Broker / IPC]): nothing polls. Every line
//! the wrapper appends for a hook bumps a generation under one lock and wakes the parked `wait`s,
//! which re-scan `events.ndjson` from their cursor for the first driver-relevant line; a step
//! timeout only re-reads the clock against the deadline. The newest `turn-ended` is held in
//! memory for `last`, rebuilt from the log before the endpoint serves.

use std::path::Path;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tracing::instrument;
use viola_channel::ProtocolError;
use viola_core::{Clock, EventKind};
use viola_state::StateError;
use viola_state::events::{EventLine, LoggedLine, end_offset, read_from};

use crate::run::dialog::highest_dialog_id;
use crate::run::send::parse_from;

/// How often a parked `wait` re-reads the clock against its deadline.
const STEP: Duration = Duration::from_millis(20);

/// The newest turn's `last_assistant_message` and `ts`.
#[derive(Debug, Clone, PartialEq)]
struct Turn {
    message: Option<String>,
    ts: String,
}

impl Turn {
    fn of(data: &Value, ts: &str) -> Self {
        Self {
            message: data["last_assistant_message"].as_str().map(str::to_owned),
            ts: ts.to_owned(),
        }
    }
}

#[derive(Default)]
struct Feed {
    generation: u64,
    newest: Option<Turn>,
    /// Where the held dialog's line starts: a `wait` without `after` begins there.
    pending_start: Option<u64>,
}

/// What every appended hook line signals, and the newest turn.
pub(crate) struct WaitFeed {
    clock: Box<dyn Clock>,
    feed: Mutex<Feed>,
    appended: Condvar,
}

impl WaitFeed {
    pub(crate) fn new(clock: impl Clock + 'static) -> Self {
        Self {
            clock: Box::new(clock),
            feed: Mutex::new(Feed::default()),
            appended: Condvar::new(),
        }
    }

    fn feed(&self) -> MutexGuard<'_, Feed> {
        self.feed.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Appends `line` through `append`; once it is on disk a parked `wait` re-scans and a
    /// `turn-ended` becomes the newest turn. Both happen under the one lock hold the append runs
    /// in, so a `last` asked by anyone who has seen the line on disk already returns it.
    pub(crate) fn appending(
        &self,
        line: &EventLine,
        append: impl FnOnce() -> Result<(), StateError>,
    ) -> Result<(), StateError> {
        let mut feed = self.feed();
        append()?;
        feed.generation = feed.generation.wrapping_add(1);
        if line.kind == EventKind::TurnEnded {
            feed.newest = Some(Turn::of(&line.data, &line.ts));
        }
        self.appended.notify_all();
        Ok(())
    }

    /// A dialog event, appended through `append` (which returns the offset the line starts at)
    /// under the same lock hold as every hook line; a `held` dialog's start is kept until
    /// [`WaitFeed::dialog_settled`], so a `wait` without `after` returns it.
    pub(crate) fn appending_dialog(
        &self,
        held: bool,
        append: impl FnOnce() -> Result<u64, StateError>,
    ) -> Result<u64, StateError> {
        let mut feed = self.feed();
        let start = append()?;
        feed.generation = feed.generation.wrapping_add(1);
        if held {
            feed.pending_start = Some(start);
        }
        self.appended.notify_all();
        Ok(start)
    }

    /// The held dialog was answered or expired: a `wait` without `after` starts at the log's end
    /// again.
    pub(crate) fn dialog_settled(&self) {
        self.feed().pending_start = None;
    }

    /// The newest `turn-ended` the log already holds, read once at start, in the same pass that
    /// finds the highest `dialog_id` (returned, for the dialog counter).
    pub(crate) fn rebuild(&self, instance_dir: &Path) -> Result<Option<u64>, StateError> {
        let mut newest = None;
        let mut highest = None;
        for line in read_from(instance_dir, 0)? {
            let line = line?;
            if line.value["kind"] == EventKind::TurnEnded.as_str() {
                let ts = line.value["ts"].as_str().unwrap_or_default();
                newest = Some(Turn::of(&line.value["data"], ts));
            }
            highest = highest_dialog_id(&line, highest);
        }
        self.feed().newest = newest;
        Ok(highest)
    }

    /// `params` = `{after?, timeout_ms?, from?}`: the first driver-relevant line starting at or after
    /// `after` (when absent, the held dialog's line, else the log's end at the call), at once when it
    /// is already logged.
    #[instrument(
        skip_all,
        name = "run.wait_dispatch",
        fields(woken_kind = tracing::field::Empty, timed_out = tracing::field::Empty)
    )]
    pub(crate) fn wait(&self, instance_dir: &Path, params: &Value) -> Result<Value, ProtocolError> {
        let after = count(params, "after")?;
        let timeout_ms = count(params, "timeout_ms")?;
        parse_from(params)?;
        let mut from = match after {
            Some(after) => after,
            None => {
                let feed = self.feed();
                match feed.pending_start {
                    Some(start) => start,
                    None => end_offset(instance_dir).map_err(|_| ProtocolError::Internal)?,
                }
            }
        };
        let deadline = timeout_ms.and_then(|ms| deadline(self.clock.now(), ms));
        let span = tracing::Span::current();
        loop {
            let seen = self.feed().generation;
            if let Some(line) = scan(instance_dir, &mut from)? {
                span.record("woken_kind", line.value["kind"].as_str());
                return Ok(json!({"ok": {"event": line.value, "cursor": line.end}}));
            }
            let mut feed = self.feed();
            while feed.generation == seen {
                if deadline.is_some_and(|d| self.clock.now() >= d) {
                    span.record("timed_out", true);
                    return Ok(json!({"ok": {"timed_out": true}}));
                }
                feed = self
                    .appended
                    .wait_timeout(feed, STEP)
                    .unwrap_or_else(PoisonError::into_inner)
                    .0;
            }
        }
    }

    /// `params` = `{from?}`: the newest turn's message and `ts`, both `null` before any turn.
    pub(crate) fn last(&self, params: &Value) -> Result<Value, ProtocolError> {
        parse_from(params)?;
        let newest = self.feed().newest.clone();
        let (message, ts) = newest.map_or((None, None), |t| (t.message, Some(t.ts)));
        Ok(json!({"ok": {"last_assistant_message": message, "ts": ts}}))
    }
}

/// An absent field, or a non-negative integer that fits `u64`; anything else is `-32602`.
fn count(params: &Value, field: &str) -> Result<Option<u64>, ProtocolError> {
    match params.get(field) {
        None => Ok(None),
        Some(value) => value.as_u64().map(Some).ok_or(ProtocolError::InvalidParams),
    }
}

/// `now + ms`; `None` (no deadline) when that instant cannot be represented.
fn deadline(now: Instant, ms: u64) -> Option<Instant> {
    now.checked_add(Duration::from_millis(ms))
}

/// The first wake line from `*from` on; `*from` moves past every line read without a match, so a
/// next scan starts where this one stopped.
fn scan(instance_dir: &Path, from: &mut u64) -> Result<Option<LoggedLine>, ProtocolError> {
    let lines = read_from(instance_dir, *from).map_err(|_| ProtocolError::Internal)?;
    for line in lines {
        let line = line.map_err(|_| ProtocolError::Internal)?;
        let kind = line.value["kind"].as_str();
        if EventKind::WAIT_WAKE
            .iter()
            .any(|k| Some(k.as_str()) == kind)
        {
            return Ok(Some(line));
        }
        *from = line.end;
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::mpsc;

    use chrono::Utc;
    use rstest::rstest;
    use viola_core::ViolaName;
    use viola_state::events::{Source, append_event};

    /// Every reading is a second past the previous one.
    struct JumpClock(Mutex<Instant>);

    impl JumpClock {
        fn new() -> Self {
            Self(Mutex::new(Instant::now()))
        }
    }

    impl Clock for JumpClock {
        fn now(&self) -> Instant {
            let mut now = self.0.lock().expect("clock");
            *now += Duration::from_secs(1);
            *now
        }
    }

    /// Every reading 100 ms past the previous one, each kept.
    #[derive(Clone)]
    struct StepClock(Arc<Mutex<Vec<Instant>>>);

    impl Clock for StepClock {
        fn now(&self) -> Instant {
            let mut readings = self.0.lock().expect("clock");
            let next = readings
                .last()
                .map_or_else(Instant::now, |l| *l + Duration::from_millis(100));
            readings.push(next);
            next
        }
    }

    /// Never moves; each reading after the first is announced, so a test knows the waiter is
    /// parked on its deadline.
    struct Announcing {
        at: Instant,
        readings: Mutex<u64>,
        parked: mpsc::Sender<()>,
    }

    impl Clock for Announcing {
        fn now(&self) -> Instant {
            let mut n = self.readings.lock().expect("readings");
            *n += 1;
            if *n > 1 {
                let _ = self.parked.send(());
            }
            self.at
        }
    }

    /// A wait that should park but returned announces nothing more: the test fails here
    /// instead of blocking forever. A healthy park announces within milliseconds.
    const PARK_BOUND: Duration = Duration::from_secs(5);

    fn announcing() -> (Announcing, mpsc::Receiver<()>) {
        let (parked, rx) = mpsc::channel();
        let clock = Announcing {
            at: Instant::now(),
            readings: Mutex::new(0),
            parked,
        };
        (clock, rx)
    }

    fn name() -> ViolaName {
        ViolaName::try_new("builder".to_owned()).expect("valid")
    }

    fn line(kind: EventKind, data: Value) -> EventLine {
        EventLine::new(&name(), kind, Source::Hook, data, Utc::now())
    }

    fn turn(message: Value) -> EventLine {
        line(
            EventKind::TurnEnded,
            json!({"last_assistant_message": message}),
        )
    }

    /// Runs `waiter` on a scope thread beside `main`. When `main` panics, a turn end appended to
    /// `dir` and signalled on `feed` wakes a waiter still parked, so the scope's join ends, and
    /// the panic goes on from there.
    fn parked_scope(
        feed: &WaitFeed,
        dir: &Path,
        waiter: impl FnOnce() + Send,
        main: impl FnOnce(),
    ) {
        let unwound = std::thread::scope(|s| {
            s.spawn(waiter);
            let unwound = std::panic::catch_unwind(std::panic::AssertUnwindSafe(main));
            if unwound.is_err() {
                let wake = turn(json!("unwound"));
                append(dir, &wake);
                signal(feed, &wake);
            }
            unwound
        });
        if let Err(panic) = unwound {
            std::panic::resume_unwind(panic);
        }
    }

    /// The scope a main side that fails ends all the same: its waiter, parked with no deadline in
    /// reach, is woken and the panic comes back.
    #[test]
    fn parked_waiter_scope_ends_when_the_main_side_panics() {
        let (ended, returned) = mpsc::channel();
        std::thread::spawn(move || {
            let tmp = tempfile::tempdir().expect("tempdir");
            let (clock, parked) = announcing();
            let feed = WaitFeed::new(clock);
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                parked_scope(
                    &feed,
                    tmp.path(),
                    || {
                        let params = json!({"v": 1, "after": 0, "timeout_ms": 1_000_000_000});
                        let _ = feed.wait(tmp.path(), &params);
                    },
                    || {
                        parked.recv_timeout(PARK_BOUND).expect("parked");
                        panic!("the main side fails on purpose");
                    },
                );
            }));
            let _ = ended.send(outcome.is_err());
        });
        assert_eq!(returned.recv_timeout(PARK_BOUND), Ok(true));
    }

    fn append(dir: &Path, line: &EventLine) -> u64 {
        append_event(dir, line).expect("append");
        end_offset(dir).expect("end")
    }

    fn seed_raw(dir: &Path, kind: &str) -> u64 {
        let raw = format!("{{\"v\":1,\"kind\":\"{kind}\",\"data\":{{}}}}\n");
        let mut bytes = std::fs::read(dir.join("events.ndjson")).unwrap_or_default();
        bytes.extend_from_slice(raw.as_bytes());
        std::fs::write(dir.join("events.ndjson"), &bytes).expect("seed");
        u64::try_from(bytes.len()).expect("len")
    }

    /// `line` already on disk (or never written): the feed hears of it.
    fn signal(feed: &WaitFeed, line: &EventLine) {
        feed.appending(line, || Ok(())).expect("signalled");
    }

    /// The window between a line reaching disk and the feed hearing of it, held open: a `last`
    /// asked by someone who saw the line on disk waits for the append and returns that turn.
    #[test]
    fn last_after_a_turn_on_disk_never_reads_the_turn_before_it() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let feed = WaitFeed::new(JumpClock::new());
        let ended = turn(json!("on disk"));
        let (written, on_disk) = mpsc::channel();
        let (_release, hold) = mpsc::channel::<()>();
        let (feed_ref, line, dir) = (&feed, &ended, tmp.path());
        std::thread::scope(|s| {
            s.spawn(move || {
                feed_ref
                    .appending(line, || {
                        append_event(dir, line)?;
                        let _ = written.send(());
                        let _ = hold.recv_timeout(Duration::from_millis(300));
                        Ok(())
                    })
                    .expect("appended");
            });
            on_disk.recv().expect("on disk");
            assert!(end_offset(tmp.path()).expect("end") > 0);
            let last = feed.last(&json!({"v": 1})).expect("answered");
            assert_eq!(last["ok"]["last_assistant_message"], "on disk");
        });
    }

    #[test]
    fn appending_a_line_that_fails_signals_nothing() {
        let feed = WaitFeed::new(JumpClock::new());
        let ended = turn(json!("lost"));
        let failed = feed.appending(&ended, || Err(std::io::Error::other("full").into()));
        assert!(failed.is_err());
        assert_eq!(feed.feed().generation, 0);
        assert_eq!(
            feed.last(&json!({"v": 1})).expect("answered")["ok"]["ts"],
            Value::Null
        );
    }

    #[rstest]
    #[case::turn_ended("turn-ended")]
    #[case::question("question")]
    #[case::permission("permission")]
    #[case::plan("plan")]
    #[case::session_end("session-end")]
    #[case::dialog_expired("dialog-expired")]
    fn wait_each_wake_kind_wakes(#[case] kind: &str) {
        let tmp = tempfile::tempdir().expect("tempdir");
        let end = seed_raw(tmp.path(), kind);
        let feed = WaitFeed::new(JumpClock::new());
        let reply = feed
            .wait(tmp.path(), &json!({"v": 1, "after": 0, "timeout_ms": 3000}))
            .expect("answered");
        assert_eq!(reply["ok"]["event"]["kind"], kind);
        assert_eq!(reply["ok"]["cursor"], end);
    }

    #[rstest]
    #[case::activity("activity")]
    #[case::wheel("wheel")]
    #[case::send_issued("send-issued")]
    #[case::send_confirmed("send-confirmed")]
    #[case::send_refused("send-refused")]
    #[case::session_start("session-start")]
    #[case::prompt_submitted("prompt-submitted")]
    #[case::unknown("later-kind")]
    fn wait_log_only_kinds_never_wake(#[case] kind: &str) {
        let tmp = tempfile::tempdir().expect("tempdir");
        seed_raw(tmp.path(), kind);
        let feed = WaitFeed::new(JumpClock::new());
        let reply = feed
            .wait(tmp.path(), &json!({"v": 1, "after": 0, "timeout_ms": 3000}))
            .expect("answered");
        assert_eq!(reply, json!({"ok": {"timed_out": true}}));
    }

    /// The first wake line at or after `after` comes back at once, the log-only line before it
    /// stepped over, its `cursor` the end of its own line.
    #[test]
    fn wait_a_logged_match_returns_at_once_with_its_line_end() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let start = append(tmp.path(), &line(EventKind::Activity, json!({})));
        let end = append(tmp.path(), &turn(json!("first")));
        append(tmp.path(), &turn(json!("second")));
        let feed = WaitFeed::new(JumpClock::new());
        let reply = feed
            .wait(tmp.path(), &json!({"v": 1, "after": 0, "timeout_ms": 3000}))
            .expect("answered");
        assert_eq!(reply["ok"]["cursor"], end);
        assert_eq!(
            reply["ok"]["event"]["data"]["last_assistant_message"],
            "first"
        );
        let again = feed
            .wait(
                tmp.path(),
                &json!({"v": 1, "after": start, "timeout_ms": 3000}),
            )
            .expect("answered");
        assert_eq!(again, reply);
    }

    #[test]
    fn wait_a_mid_line_after_skips_that_line() {
        let tmp = tempfile::tempdir().expect("tempdir");
        append(tmp.path(), &turn(json!("first")));
        let end = append(tmp.path(), &turn(json!("second")));
        let feed = WaitFeed::new(JumpClock::new());
        let reply = feed
            .wait(tmp.path(), &json!({"v": 1, "after": 1, "timeout_ms": 3000}))
            .expect("answered");
        assert_eq!(
            reply["ok"]["event"]["data"]["last_assistant_message"],
            "second"
        );
        assert_eq!(reply["ok"]["cursor"], end);
    }

    #[test]
    fn wait_without_after_starts_at_the_end_of_the_log() {
        let tmp = tempfile::tempdir().expect("tempdir");
        append(tmp.path(), &turn(json!("already")));
        let feed = WaitFeed::new(JumpClock::new());
        let reply = feed
            .wait(tmp.path(), &json!({"v": 1, "timeout_ms": 3000}))
            .expect("answered");
        assert_eq!(reply, json!({"ok": {"timed_out": true}}));
    }

    /// `timed_out` at the first reading past the deadline, never at one before it.
    #[test]
    fn wait_times_out_only_once_the_clock_passes_timeout_ms() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let clock = StepClock(Arc::default());
        let feed = WaitFeed::new(clock.clone());
        let reply = feed
            .wait(tmp.path(), &json!({"v": 1, "after": 0, "timeout_ms": 1000}))
            .expect("answered");
        assert_eq!(reply, json!({"ok": {"timed_out": true}}));
        let readings = clock.0.lock().expect("readings");
        let elapsed: Vec<Duration> = readings.iter().map(|r| *r - readings[0]).collect();
        let last = elapsed.len() - 1;
        assert!(elapsed[last] >= Duration::from_millis(1000), "{elapsed:?}");
        assert!(
            elapsed[last - 1] < Duration::from_millis(1000),
            "{elapsed:?}"
        );
    }

    /// A parked `wait` wakes on the signal of a line appended after it parked, and only on the
    /// signal: the same line on disk without one never ends the park.
    #[test]
    fn wait_a_line_appended_and_signalled_during_the_park_wakes_it() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (clock, parked) = announcing();
        let feed = WaitFeed::new(clock);
        let (done, result) = mpsc::channel();
        parked_scope(
            &feed,
            tmp.path(),
            || {
                let params = json!({"v": 1, "after": 0, "timeout_ms": 1_000_000_000});
                let _ = done.send(feed.wait(tmp.path(), &params));
            },
            || {
                parked.recv_timeout(PARK_BOUND).expect("parked");
                let ended = turn(json!("woken"));
                let end = append(tmp.path(), &ended);
                for _ in 0..3 {
                    parked.recv_timeout(PARK_BOUND).expect("still parked");
                }
                assert!(result.try_recv().is_err(), "woke without a signal");
                signal(&feed, &ended);
                let reply = result
                    .recv_timeout(Duration::from_secs(5))
                    .expect("woken")
                    .expect("answered");
                assert_eq!(reply["ok"]["cursor"], end);
                assert_eq!(
                    reply["ok"]["event"]["data"]["last_assistant_message"],
                    "woken"
                );
            },
        );
    }

    /// A signal for a log-only line re-scans and parks again.
    #[test]
    fn wait_a_signalled_log_only_line_parks_again() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (clock, parked) = announcing();
        let feed = WaitFeed::new(clock);
        let (done, result) = mpsc::channel();
        parked_scope(
            &feed,
            tmp.path(),
            || {
                let params = json!({"v": 1, "after": 0, "timeout_ms": 1_000_000_000});
                let _ = done.send(feed.wait(tmp.path(), &params));
            },
            || {
                parked.recv_timeout(PARK_BOUND).expect("parked");
                let activity = line(EventKind::Activity, json!({}));
                append(tmp.path(), &activity);
                signal(&feed, &activity);
                parked.recv_timeout(PARK_BOUND).expect("parked again");
                assert!(result.try_recv().is_err(), "an activity line woke it");
                let ended = turn(Value::Null);
                append(tmp.path(), &ended);
                signal(&feed, &ended);
                let reply = result
                    .recv_timeout(Duration::from_secs(5))
                    .expect("woken")
                    .expect("answered");
                assert_eq!(reply["ok"]["event"]["kind"], "turn-ended");
            },
        );
    }

    /// A turn end wakes by its kind alone: a background task still held, and a message asking
    /// the driver something, change nothing.
    #[rstest]
    #[case::zero(json!(0))]
    #[case::one(json!(1))]
    #[case::three(json!(3))]
    #[case::null(Value::Null)]
    fn wait_a_turn_end_wakes_whatever_its_background_tasks(#[case] tasks: Value) {
        let tmp = tempfile::tempdir().expect("tempdir");
        let held = line(
            EventKind::TurnEnded,
            json!({"last_assistant_message": "Shall I go on?", "background_tasks": tasks}),
        );
        let end = append(tmp.path(), &held);
        let feed = WaitFeed::new(JumpClock::new());
        let reply = feed
            .wait(tmp.path(), &json!({"v": 1, "after": 0, "timeout_ms": 3000}))
            .expect("answered");
        assert_eq!(reply["ok"]["event"]["kind"], "turn-ended");
        assert_eq!(reply["ok"]["cursor"], end);
        assert_eq!(reply["ok"]["event"]["data"]["background_tasks"], tasks);
        assert_eq!(
            reply["ok"]["event"]["data"]["last_assistant_message"],
            "Shall I go on?"
        );
    }

    /// A wake still scheduled changes nothing either: the turn end is returned at once, its
    /// count unchanged.
    #[rstest]
    #[case::zero(json!(0))]
    #[case::one(json!(1))]
    #[case::three(json!(3))]
    #[case::null(Value::Null)]
    fn wait_a_turn_end_wakes_whatever_its_scheduled_wakes(#[case] wakes: Value) {
        let tmp = tempfile::tempdir().expect("tempdir");
        let held = line(
            EventKind::TurnEnded,
            json!({"last_assistant_message": "Back in an hour.", "background_tasks": 0, "scheduled_wakes": wakes}),
        );
        let end = append(tmp.path(), &held);
        let feed = WaitFeed::new(JumpClock::new());
        let reply = feed
            .wait(tmp.path(), &json!({"v": 1, "after": 0, "timeout_ms": 3000}))
            .expect("answered");
        assert_eq!(reply["ok"]["event"]["kind"], "turn-ended");
        assert_eq!(reply["ok"]["cursor"], end);
        assert_eq!(reply["ok"]["event"]["data"]["scheduled_wakes"], wakes);
    }

    /// Armed at a task-free turn end's cursor, a wait parks through the CLI's notification and a
    /// background task's harness turn, and returns on the next turn end.
    #[test]
    fn wait_armed_at_a_task_free_end_parks_through_a_notification_and_a_harness_turn() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let free = line(
            EventKind::TurnEnded,
            json!({"last_assistant_message": "done", "background_tasks": 0}),
        );
        let first = append(tmp.path(), &free);
        let cursor = WaitFeed::new(JumpClock::new())
            .wait(tmp.path(), &json!({"v": 1, "after": 0, "timeout_ms": 3000}))
            .expect("answered")["ok"]["cursor"]
            .clone();
        assert_eq!(cursor, first);
        let (clock, parked) = announcing();
        let feed = WaitFeed::new(clock);
        let (done, result) = mpsc::channel();
        parked_scope(
            &feed,
            tmp.path(),
            || {
                let params = json!({"v": 1, "after": cursor, "timeout_ms": 1_000_000_000});
                let _ = done.send(feed.wait(tmp.path(), &params));
            },
            || {
                parked.recv_timeout(PARK_BOUND).expect("parked");
                let notification = line(EventKind::Activity, json!({}));
                append(tmp.path(), &notification);
                signal(&feed, &notification);
                parked
                    .recv_timeout(PARK_BOUND)
                    .expect("parked after the notification");
                let harness = line(
                    EventKind::PromptSubmitted,
                    json!({"text": "<task-notification>done</task-notification>", "origin": "harness"}),
                );
                append(tmp.path(), &harness);
                signal(&feed, &harness);
                parked
                    .recv_timeout(PARK_BOUND)
                    .expect("parked after the harness turn");
                assert!(result.try_recv().is_err(), "a log-only line woke it");
                let next = turn(json!("next"));
                let end = append(tmp.path(), &next);
                signal(&feed, &next);
                let reply = result
                    .recv_timeout(Duration::from_secs(5))
                    .expect("woken")
                    .expect("answered");
                assert_eq!(reply["ok"]["event"]["kind"], "turn-ended");
                assert_eq!(reply["ok"]["cursor"], end);
            },
        );
    }

    /// The largest `timeout_ms` is either no deadline (where `Instant` cannot hold it) or one
    /// beyond any session: it never wraps into an early one.
    #[test]
    fn wait_deadline_of_the_largest_timeout_never_comes_early() {
        let now = Instant::now();
        let ages = Duration::from_secs(1_000_000_000_000);
        assert!(deadline(now, u64::MAX).is_none_or(|d| d > now + ages));
        assert_eq!(deadline(now, 5), Some(now + Duration::from_millis(5)));
    }

    #[rstest]
    #[case::after_negative(json!({"v": 1, "after": -1}))]
    #[case::after_string(json!({"v": 1, "after": "x"}))]
    #[case::after_fraction(json!({"v": 1, "after": 1.5}))]
    #[case::after_null(json!({"v": 1, "after": null}))]
    #[case::timeout_string(json!({"v": 1, "timeout_ms": "x"}))]
    #[case::timeout_negative(json!({"v": 1, "timeout_ms": -5}))]
    #[case::from_not_a_name(json!({"v": 1, "from": "Bad Name"}))]
    #[case::from_number(json!({"v": 1, "from": 7}))]
    fn wait_params_it_cannot_take_are_invalid_params(#[case] params: Value) {
        let tmp = tempfile::tempdir().expect("tempdir");
        let feed = WaitFeed::new(JumpClock::new());
        assert_eq!(
            feed.wait(tmp.path(), &params),
            Err(ProtocolError::InvalidParams)
        );
    }

    #[test]
    fn wait_an_extra_field_and_a_valid_from_are_no_fault() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let feed = WaitFeed::new(JumpClock::new());
        let params =
            json!({"v": 1, "after": 0, "timeout_ms": 1, "from": "overseer", "later": true});
        assert_eq!(
            feed.wait(tmp.path(), &params),
            Ok(json!({"ok": {"timed_out": true}}))
        );
    }

    #[test]
    fn wait_an_unreadable_log_is_internal() {
        let tmp = tempfile::tempdir().expect("tempdir");
        std::fs::create_dir(tmp.path().join("events.ndjson")).expect("a dir in its place");
        let feed = WaitFeed::new(JumpClock::new());
        assert_eq!(
            feed.wait(tmp.path(), &json!({"v": 1, "after": 0, "timeout_ms": 1})),
            Err(ProtocolError::Internal)
        );
    }

    #[test]
    fn last_before_any_turn_is_null_and_null() {
        let feed = WaitFeed::new(JumpClock::new());
        assert_eq!(
            feed.last(&json!({"v": 1})),
            Ok(json!({"ok": {"last_assistant_message": null, "ts": null}}))
        );
    }

    #[test]
    fn last_after_a_signalled_turn_is_its_message_and_ts() {
        let feed = WaitFeed::new(JumpClock::new());
        let ended = turn(json!("the answer"));
        signal(&feed, &line(EventKind::Activity, json!({})));
        signal(&feed, &ended);
        assert_eq!(
            feed.last(&json!({"v": 1})),
            Ok(json!({"ok": {"last_assistant_message": "the answer", "ts": ended.ts}}))
        );
        let silent = turn(Value::Null);
        signal(&feed, &silent);
        assert_eq!(
            feed.last(&json!({"v": 1})),
            Ok(json!({"ok": {"last_assistant_message": null, "ts": silent.ts}}))
        );
    }

    #[test]
    fn last_after_a_rebuild_is_the_newest_turn_in_the_log() {
        let tmp = tempfile::tempdir().expect("tempdir");
        append(tmp.path(), &turn(json!("older")));
        let newest = turn(json!("newest"));
        append(tmp.path(), &newest);
        append(tmp.path(), &line(EventKind::SessionEnd, json!({})));
        let feed = WaitFeed::new(JumpClock::new());
        assert_eq!(feed.rebuild(tmp.path()).expect("rebuilt"), None);
        assert_eq!(
            feed.last(&json!({"v": 1})),
            Ok(json!({"ok": {"last_assistant_message": "newest", "ts": newest.ts}}))
        );
    }

    #[test]
    fn last_after_a_rebuild_of_no_turn_stays_null() {
        let tmp = tempfile::tempdir().expect("tempdir");
        append(tmp.path(), &line(EventKind::Activity, json!({})));
        let feed = WaitFeed::new(JumpClock::new());
        assert_eq!(feed.rebuild(tmp.path()).expect("rebuilt"), None);
        assert_eq!(
            feed.last(&json!({"v": 1})).expect("answered")["ok"]["ts"],
            Value::Null
        );
    }

    #[test]
    fn rebuild_returns_the_highest_logged_dialog_id() {
        let tmp = tempfile::tempdir().expect("tempdir");
        append(
            tmp.path(),
            &line(EventKind::Plan, json!({"plan": "p", "dialog_id": 4})),
        );
        append(tmp.path(), &turn(json!("between")));
        append(
            tmp.path(),
            &line(
                EventKind::Question,
                json!({"questions": [], "dialog_id": 2}),
            ),
        );
        let feed = WaitFeed::new(JumpClock::new());
        assert_eq!(feed.rebuild(tmp.path()).expect("rebuilt"), Some(4));
    }

    /// While a dialog is held a `wait` without `after` starts at its line, not the log's end; once
    /// it settles, at the end again.
    #[test]
    fn wait_without_after_returns_the_held_dialog() {
        let tmp = tempfile::tempdir().expect("tempdir");
        append(tmp.path(), &turn(json!("earlier")));
        let feed = WaitFeed::new(JumpClock::new());
        let held = line(
            EventKind::Permission,
            json!({"tool": "Bash", "dialog_id": 1}),
        );
        let start = feed
            .appending_dialog(true, || {
                viola_state::events::append_event_at(tmp.path(), |_| held.clone())
            })
            .expect("appended");
        let end = end_offset(tmp.path()).expect("end");
        let params = json!({"v": 1, "timeout_ms": 3000});
        let reply = feed.wait(tmp.path(), &params).expect("answered");
        assert_eq!(reply["ok"]["event"]["kind"], "permission");
        assert_eq!(reply["ok"]["cursor"], end);
        assert!(start > 0 && start < end);
        feed.dialog_settled();
        assert_eq!(
            feed.wait(tmp.path(), &params).expect("answered"),
            json!({"ok": {"timed_out": true}})
        );
    }

    /// A dialog left to the human (not held) never becomes the `after`-less start.
    #[test]
    fn wait_without_after_skips_a_dialog_that_is_not_held() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let feed = WaitFeed::new(JumpClock::new());
        let left = line(EventKind::Plan, json!({"plan": "p", "dialog_id": 1}));
        feed.appending_dialog(false, || {
            viola_state::events::append_event_at(tmp.path(), |_| left.clone())
        })
        .expect("appended");
        assert_eq!(
            feed.wait(tmp.path(), &json!({"v": 1, "timeout_ms": 3000}))
                .expect("answered"),
            json!({"ok": {"timed_out": true}})
        );
    }

    #[test]
    fn last_rebuild_of_an_unreadable_log_fails() {
        let tmp = tempfile::tempdir().expect("tempdir");
        std::fs::create_dir(tmp.path().join("events.ndjson")).expect("a dir in its place");
        let feed = WaitFeed::new(JumpClock::new());
        assert!(feed.rebuild(tmp.path()).is_err());
    }

    #[rstest]
    #[case::from_number(json!({"v": 1, "from": 7}))]
    #[case::from_not_a_name(json!({"v": 1, "from": "../x"}))]
    fn last_params_it_cannot_take_are_invalid_params(#[case] params: Value) {
        let feed = WaitFeed::new(JumpClock::new());
        assert_eq!(feed.last(&params), Err(ProtocolError::InvalidParams));
    }
}
