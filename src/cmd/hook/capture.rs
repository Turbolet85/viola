//! `viola hook <event> --capture <DIR>` (hidden): `viola verify`'s probe capture, the Claude host
//! half of the hook verb. It files the raw payload, or with `--names-only` only the closed words
//! of a tool event, and with `--answers` prints a dialog's compiled probe answer. It reads no
//! `VIOLA_*`, opens no log and writes no frame, and it stands ahead of the instance check.

use std::io::{Read, Write};
use std::path::Path;

use viola_agent_claude::hook::HookEvent;
use viola_agent_claude::ledger::{
    ProbeAnswer, answer_file_name, capture_file_name, env_capture_document, env_file_name,
    parse_capture_file_name, parse_tool_file_name, probe_body, send_result_word,
    tool_capture_document, tool_file_name, tool_word,
};
use viola_core::MAX_FRAME;
use viola_state::fs::{FILE_MODE, create_private_new, replace_private};

/// The capture arm for the hook `word`, resolved by Claude's own event names: an unknown word files
/// nothing.
pub(super) fn arm(word: &str, dir: &Path, answers: Option<&Path>, names_only: bool) {
    let Some(event) = HookEvent::from_arg(word) else {
        return;
    };
    if names_only {
        capture_names_only(event, dir, &mut std::io::stdin().lock());
        return;
    }
    let filed = capture(event, dir, &mut std::io::stdin().lock());
    if let (Some(filed), Some(answers)) = (filed, answers) {
        answer(event, dir, answers, &filed, &mut std::io::stdout().lock());
    }
}

/// One filed capture: the `k` it claimed and the bytes as read.
#[derive(Debug)]
struct Filed {
    k: u32,
    bytes: Vec<u8>,
}

/// The raw payload into the first free `<dir>/<Event>.<k>.json`, and nothing else: no `VIOLA_*`
/// read, no log, no channel. `dir` must be an absolute, existing directory; every failure writes
/// nothing. A SessionStart also files `<dir>/Env.<k>.json`: this process's environment NAMES,
/// never a value, read for verify's identity-floor probe (the founder's E1, ratified 2026-11-21;
/// security-plan, the capture arm's env-names read).
fn capture(event: HookEvent, dir: &Path, stdin: &mut dyn Read) -> Option<Filed> {
    if !dir.is_absolute() || !dir.is_dir() {
        return None;
    }
    let mut bytes = Vec::new();
    stdin.take(MAX_FRAME + 1).read_to_end(&mut bytes).ok()?;
    file_from(event, dir, bytes, free_k(dir)?).inspect(|filed| {
        if event == HookEvent::SessionStart {
            file_env_names(dir, filed.k, std::env::vars_os().map(|(name, _)| name));
        }
    })
}

/// The names-only capture (the operator's ratification of the sender's capture mode, 2026-11-21):
/// the payload read in memory, and only `<dir>/Tool.<k>.json` filed, the closed words of
/// [`tool_capture_document`] — never the payload itself, never a payload file. Every inert rule of
/// [`capture`] holds; any failure writes nothing.
fn capture_names_only(event: HookEvent, dir: &Path, stdin: &mut dyn Read) -> Option<u32> {
    if !dir.is_absolute() || !dir.is_dir() {
        return None;
    }
    if !matches!(event, HookEvent::PreToolUse | HookEvent::PostToolUse) {
        return None;
    }
    let mut bytes = Vec::new();
    stdin.take(MAX_FRAME + 1).read_to_end(&mut bytes).ok()?;
    let result = (event == HookEvent::PostToolUse).then(|| send_result_word(&bytes));
    let document = tool_capture_document(event, tool_word(&bytes), result);
    drop(bytes);
    let taken: Vec<u32> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter_map(|e| parse_tool_file_name(e.file_name().to_str()?))
        .collect();
    let n = u32::try_from(taken.len()).ok()?;
    let mut k = (1..=n + 1).find(|k| !taken.contains(k))?;
    let path = loop {
        let path = dir.join(tool_file_name(k));
        match create_private_new(&path) {
            Ok(_) => break path,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => k = k.checked_add(1)?,
            Err(_) => return None,
        }
    };
    replace_private(&path, &document, FILE_MODE).ok()?;
    Some(k)
}

/// The env-names document of `names` into `<dir>/Env.<k>.json`, created by this call alone and
/// owner-only before any byte; a name standing there or a failed write leaves it as found.
fn file_env_names(dir: &Path, k: u32, names: impl IntoIterator<Item = std::ffi::OsString>) {
    let path = dir.join(env_file_name(k));
    if create_private_new(&path).is_ok() {
        let _ = replace_private(&path, &env_capture_document(names), FILE_MODE);
    }
}

/// `bytes` filed under the first `<dir>/<Event>.<k>.json` from `start` on that this call creates
/// itself: a name another capture holds moves the claim to the next `k`, so two concurrent captures
/// never share one, and the claim order is the order the names sort in. The bytes then replace the
/// empty claim.
fn file_from(event: HookEvent, dir: &Path, bytes: Vec<u8>, start: u32) -> Option<Filed> {
    let mut k = start;
    let path = loop {
        let path = dir.join(capture_file_name(event, k));
        match create_private_new(&path) {
            Ok(_) => break path,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => k = k.checked_add(1)?,
            Err(_) => return None,
        }
    };
    replace_private(&path, &bytes, FILE_MODE).ok()?;
    Some(Filed { k, bytes })
}

/// The bound on an answer file: a `ProbeAnswer` id is shorter.
const ANSWER_CAP: u64 = 64;

/// `viola verify`'s answering probe (the founder's ruling, 2026-10-05): for a dialog event, the
/// answer `<answers>/<Event>.<j>` names (`j` this event's ordinal in claim order) becomes the body
/// the product's own mapping builds over the filed payload, printed as one write. No answers file,
/// an unknown id, a payload the answer cannot map, a relative `answers` or a failed read or write
/// prints nothing.
fn answer(event: HookEvent, captures: &Path, answers: &Path, filed: &Filed, out: &mut dyn Write) {
    if !event.is_dialog() || !answers.is_absolute() {
        return;
    }
    let Some(j) = ordinal(captures, event, filed.k) else {
        return;
    };
    let Ok(file) = std::fs::File::open(answers.join(answer_file_name(event, j))) else {
        return;
    };
    let mut id = String::new();
    if file.take(ANSWER_CAP).read_to_string(&mut id).is_err() {
        return;
    }
    let Some(body) =
        ProbeAnswer::from_id(&id).and_then(|answer| probe_body(event, &filed.bytes, answer))
    else {
        return;
    };
    let _ = out.write_all(body.as_bytes()).and_then(|()| out.flush());
}

/// How many captures of `event` in `dir` hold a `k` no greater than `k`.
fn ordinal(dir: &Path, event: HookEvent, k: u32) -> Option<u32> {
    let n = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter_map(|e| parse_capture_file_name(e.file_name().to_str()?))
        .filter(|(e, own)| *e == event && *own <= k)
        .count();
    u32::try_from(n).ok()
}

/// The first `k` no capture of any event holds, so the names sort in arrival order. `n` captures
/// leave one of `1..=n + 1` free, so the search is bounded.
fn free_k(dir: &Path) -> Option<u32> {
    let taken: Vec<u32> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter_map(|e| parse_capture_file_name(e.file_name().to_str()?).map(|(_, k)| k))
        .collect();
    let n = u32::try_from(taken.len()).ok()?;
    (1..=n + 1).find(|k| !taken.contains(k))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;
    use serde_json::{Value, json};
    use std::fs;
    use std::path::PathBuf;

    /// Two captures that both read the same free `k` before either claims it: the race forced open,
    /// never sampled. Both payloads stay, under `k` and `k + 1`.
    #[test]
    fn capture_two_claims_racing_for_one_k_keep_both_payloads() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let k = free_k(tmp.path()).expect("a free k");
        let again = free_k(tmp.path()).expect("the same free k");
        assert_eq!((k, again), (1, 1));
        let first = file_from(HookEvent::PreToolUse, tmp.path(), b"first".to_vec(), k)
            .expect("the first claim");
        let second = file_from(HookEvent::PreToolUse, tmp.path(), b"second".to_vec(), again)
            .expect("the second claim");
        assert_eq!((first.k, second.k), (1, 2));
        assert_eq!(
            fs::read(tmp.path().join("PreToolUse.1.json")).expect("k"),
            b"first"
        );
        assert_eq!(
            fs::read(tmp.path().join("PreToolUse.2.json")).expect("k + 1"),
            b"second"
        );
        assert_eq!(second.bytes, b"second");
    }

    /// The names-only arm files a PreToolUse and a PostToolUse as `Tool.1.json` and `Tool.2.json`,
    /// each owner-only and each a closed-word document, and no payload file of either event.
    #[test]
    fn names_only_capture_files_closed_words_and_no_payload() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().expect("tempdir");
        let pre = br#"{"tool_name":"SendMessage","tool_input":{"to":"x","message":"m"}}"#;
        let post = br#"{"tool_name":"SendMessage","tool_response":{"success":true}}"#;
        assert_eq!(
            capture_names_only(HookEvent::PreToolUse, tmp.path(), &mut &pre[..]),
            Some(1)
        );
        assert_eq!(
            capture_names_only(HookEvent::PostToolUse, tmp.path(), &mut &post[..]),
            Some(2)
        );
        let mut names: Vec<String> = fs::read_dir(tmp.path())
            .expect("dir")
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(names, ["Tool.1.json", "Tool.2.json"]);
        for (name, text) in [
            (
                "Tool.1.json",
                r#"{"v":1,"event":"pre","tool":"send","result":null}"#,
            ),
            (
                "Tool.2.json",
                r#"{"v":1,"event":"post","tool":"send","result":"delivered"}"#,
            ),
        ] {
            let path = tmp.path().join(name);
            assert_eq!(fs::read_to_string(&path).expect("file"), text);
            let mode = fs::metadata(&path).expect("meta").permissions().mode();
            assert_eq!(mode & 0o777, 0o600, "{name}");
        }
    }

    #[test]
    fn names_only_capture_reads_unread_on_an_unknown_shape() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let post = br#"{"tool_name":"SendMessage","tool_response":"synthetic text"}"#;
        assert_eq!(
            capture_names_only(HookEvent::PostToolUse, tmp.path(), &mut &post[..]),
            Some(1)
        );
        assert_eq!(
            fs::read_to_string(tmp.path().join("Tool.1.json")).expect("file"),
            r#"{"v":1,"event":"post","tool":"send","result":"unread"}"#
        );
    }

    #[test]
    fn names_only_capture_files_nothing_for_a_spine_event_or_a_relative_dir() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let payload = br#"{"session_id":"s"}"#;
        assert_eq!(
            capture_names_only(HookEvent::SessionStart, tmp.path(), &mut &payload[..]),
            None
        );
        assert_eq!(
            capture_names_only(
                HookEvent::PreToolUse,
                Path::new("relative"),
                &mut &payload[..]
            ),
            None
        );
        assert_eq!(fs::read_dir(tmp.path()).expect("dir").count(), 0);
    }

    const TWO_QUESTIONS: &str = r#"{"tool_name":"AskUserQuestion","tool_input":{"questions":[{"question":"Probe color?","options":[{"label":"red"},{"label":"blue"}]},{"question":"Probe size?","options":[{"label":"small"}]}]}}"#;

    /// A captures dir and an answers dir under one temp dir, the answers written as the table gives.
    fn answering(answers: &[(&str, &str)]) -> (tempfile::TempDir, PathBuf, PathBuf) {
        let tmp = tempfile::tempdir().expect("tempdir");
        let (captures, dir) = (tmp.path().join("captures"), tmp.path().join("answers"));
        fs::create_dir(&captures).expect("captures");
        fs::create_dir(&dir).expect("answers");
        for (name, id) in answers {
            fs::write(dir.join(name), id).expect("answer");
        }
        (tmp, captures, dir)
    }

    fn answered(event: HookEvent, captures: &Path, answers: &Path, stdin: &str) -> Vec<u8> {
        let filed = capture(event, captures, &mut stdin.as_bytes()).expect("filed");
        let mut out = Vec::new();
        answer(event, captures, answers, &filed, &mut out);
        out
    }

    #[test]
    fn answer_prints_the_product_body_for_the_ordinal_s_answer() {
        let (_tmp, captures, answers) = answering(&[
            ("PreToolUse.1", "questions-first-and-free-text"),
            ("PreToolUse.2", "question-first-option"),
        ]);
        let first = answered(HookEvent::PreToolUse, &captures, &answers, TWO_QUESTIONS);
        let body: Value = serde_json::from_slice(&first).expect("one body");
        let updated = &body["hookSpecificOutput"]["updatedInput"];
        assert_eq!(
            updated["answers"],
            json!({"Probe color?": "red", "Probe size?": "viola probe free text"})
        );
        assert_eq!(
            updated["annotations"],
            json!({"Probe color?": {"notes": "viola probe note"}})
        );
        let second = answered(HookEvent::PreToolUse, &captures, &answers, TWO_QUESTIONS);
        let body: Value = serde_json::from_slice(&second).expect("one body");
        assert_eq!(
            body["hookSpecificOutput"]["updatedInput"]["answers"],
            json!({"Probe color?": "red", "Probe size?": "small"})
        );
        assert!(
            answered(HookEvent::PreToolUse, &captures, &answers, TWO_QUESTIONS).is_empty(),
            "a third PreToolUse has no answer"
        );
    }

    /// The ordinal counts only this event's captures: a PermissionRequest between two PreToolUse
    /// does not move the second PreToolUse's answer.
    #[test]
    fn answer_counts_only_this_event_s_captures() {
        let (_tmp, captures, answers) = answering(&[
            ("PreToolUse.2", "plan-approve"),
            ("PermissionRequest.1", "plan-revise"),
        ]);
        let plan = r#"{"tool_name":"ExitPlanMode","tool_input":{"plan":"p","planFilePath":"f"}}"#;
        assert!(answered(HookEvent::PreToolUse, &captures, &answers, plan).is_empty());
        let revised = answered(HookEvent::PermissionRequest, &captures, &answers, plan);
        assert_eq!(
            serde_json::from_slice::<Value>(&revised).expect("body")["hookSpecificOutput"]["decision"]
                ["behavior"],
            "deny"
        );
        let approved = answered(HookEvent::PreToolUse, &captures, &answers, plan);
        assert_eq!(
            serde_json::from_slice::<Value>(&approved).expect("body")["hookSpecificOutput"]["updatedInput"],
            json!({"plan": "p", "planFilePath": "f"})
        );
        assert_eq!(ordinal(&captures, HookEvent::PreToolUse, 3), Some(2));
        assert_eq!(ordinal(&captures, HookEvent::PreToolUse, 2), Some(1));
        assert_eq!(ordinal(&captures, HookEvent::PermissionRequest, 3), Some(1));
        assert_eq!(ordinal(&captures.join("missing"), HookEvent::Stop, 1), None);
    }

    #[rstest]
    #[case::unknown_id(HookEvent::PreToolUse, "PreToolUse.1", "maybe", TWO_QUESTIONS)]
    #[case::id_with_a_newline(
        HookEvent::PreToolUse,
        "PreToolUse.1",
        "question-first-option\n",
        TWO_QUESTIONS
    )]
    #[case::no_file_for_the_ordinal(
        HookEvent::PreToolUse,
        "PreToolUse.2",
        "question-first-option",
        TWO_QUESTIONS
    )]
    #[case::unmappable_payload(
        HookEvent::PreToolUse,
        "PreToolUse.1",
        "question-first-option",
        r#"{"tool_input":{}}"#
    )]
    #[case::payload_not_json(
        HookEvent::PreToolUse,
        "PreToolUse.1",
        "question-first-option",
        "not json"
    )]
    #[case::wrong_event_for_the_answer(
        HookEvent::PermissionRequest,
        "PermissionRequest.1",
        "plan-approve",
        TWO_QUESTIONS
    )]
    #[case::spine_event(HookEvent::Stop, "Stop.1", "permit-allow", TWO_QUESTIONS)]
    fn answer_prints_nothing_without_a_mapped_answer(
        #[case] event: HookEvent,
        #[case] name: &str,
        #[case] id: &str,
        #[case] stdin: &str,
    ) {
        let (_tmp, captures, answers) = answering(&[(name, id)]);
        assert!(answered(event, &captures, &answers, stdin).is_empty());
    }

    #[test]
    fn answer_reads_no_relative_answers_dir_and_no_oversize_file() {
        let (_tmp, captures, answers) = answering(&[
            ("PreToolUse.1", "question-first-option"),
            ("PreToolUse.2", "question-first-option"),
        ]);
        let relative = Path::new("viola-answers-relative-5c1e");
        assert!(answered(HookEvent::PreToolUse, &captures, relative, TWO_QUESTIONS).is_empty());
        let (_tmp2, captures2, answers2) = answering(&[]);
        let padded = format!("question-first-option{}", " ".repeat(64));
        fs::write(answers2.join("PreToolUse.1"), padded).expect("oversize answer");
        assert!(answered(HookEvent::PreToolUse, &captures2, &answers2, TWO_QUESTIONS).is_empty());
        assert!(!answered(HookEvent::PreToolUse, &captures, &answers, TWO_QUESTIONS).is_empty());
    }

    /// A relative `answers` that does resolve, from this process's current dir, to a planted
    /// answer: still nothing is read. The dir sits under the current dir's `target/`, so the path
    /// (`..`, the current dir's own name, then the dir) is relative on every OS, drives included.
    #[test]
    fn answer_reads_no_relative_answers_dir_that_resolves() {
        let cwd = std::env::current_dir().expect("cwd");
        let base = cwd.join("target");
        fs::create_dir_all(&base).expect("target");
        let tmp = tempfile::Builder::new()
            .prefix("viola-answers-")
            .tempdir_in(&base)
            .expect("tempdir");
        let (captures, answers) = (tmp.path().join("captures"), tmp.path().join("answers"));
        fs::create_dir(&captures).expect("captures");
        fs::create_dir(&answers).expect("answers");
        fs::write(answers.join("PreToolUse.1"), "question-first-option").expect("answer");
        let relative = Path::new("..")
            .join(cwd.file_name().expect("cwd name"))
            .join(tmp.path().strip_prefix(&cwd).expect("under cwd"))
            .join("answers");
        assert!(!relative.is_absolute());
        assert!(relative.join("PreToolUse.1").is_file(), "{relative:?}");
        assert!(answered(HookEvent::PreToolUse, &captures, &relative, TWO_QUESTIONS).is_empty());
    }

    /// A failing write is swallowed: the hook still has nothing to report.
    #[test]
    fn answer_swallows_a_failed_write() {
        struct Closed;
        impl Write for Closed {
            fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
                Err(std::io::Error::other("closed"))
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let (_tmp, captures, answers) = answering(&[("PreToolUse.1", "question-first-option")]);
        let filed = capture(
            HookEvent::PreToolUse,
            &captures,
            &mut TWO_QUESTIONS.as_bytes(),
        )
        .expect("filed");
        answer(
            HookEvent::PreToolUse,
            &captures,
            &answers,
            &filed,
            &mut Closed,
        );
    }

    fn captured_path(event: HookEvent, dir: &Path, stdin: &[u8]) -> Option<PathBuf> {
        capture(event, dir, &mut &stdin[..]).map(|f| dir.join(capture_file_name(event, f.k)))
    }

    #[test]
    fn capture_files_each_payload_under_the_next_free_k() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let first = captured_path(HookEvent::SessionStart, tmp.path(), b"{\"a\":1}");
        assert_eq!(first, Some(tmp.path().join("SessionStart.1.json")));
        assert_eq!(
            fs::read(tmp.path().join("SessionStart.1.json")).expect("capture"),
            b"{\"a\":1}"
        );
        fs::write(tmp.path().join("notes.txt"), b"x").expect("unrelated file");
        fs::write(tmp.path().join("Stop.3.json"), b"x").expect("a later k");
        let second = captured_path(HookEvent::Stop, tmp.path(), b"not json");
        assert_eq!(second, Some(tmp.path().join("Stop.2.json")));
        assert_eq!(
            fs::read(tmp.path().join("Stop.2.json")).expect("raw"),
            b"not json"
        );
        let third = capture(HookEvent::Stop, tmp.path(), &mut &b""[..]).expect("filed");
        assert_eq!(third.k, 4);
        assert!(
            tmp.path().join("Env.1.json").is_file(),
            "the SessionStart's env file"
        );
        assert!(!tmp.path().join("Env.2.json").exists());
        assert!(!tmp.path().join("Env.4.json").exists());
    }

    #[test]
    fn capture_files_the_env_names_owner_only_beside_a_session_start_alone() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().expect("tempdir");
        let filed = capture(HookEvent::SessionStart, tmp.path(), &mut &b"{}"[..]).expect("filed");
        let env = tmp.path().join(env_file_name(filed.k));
        let meta = fs::metadata(&env).expect("env file");
        assert_eq!(meta.permissions().mode() & 0o777, 0o600);
        let doc: Value = serde_json::from_slice(&fs::read(&env).expect("read")).expect("json");
        assert_eq!(doc["v"], 1);
        assert!(doc["claude_names"].is_array());
        assert!(doc["other_count"].is_u64());
        for event in [
            HookEvent::UserPromptSubmit,
            HookEvent::Stop,
            HookEvent::SessionEnd,
        ] {
            let filed = capture(event, tmp.path(), &mut &b"{}"[..]).expect("filed");
            assert!(!tmp.path().join(env_file_name(filed.k)).exists());
        }
        let envs = fs::read_dir(tmp.path())
            .expect("dir")
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with("Env."))
            .count();
        assert_eq!(envs, 1);
    }

    #[test]
    fn file_env_names_leaves_a_standing_name_as_found() {
        let tmp = tempfile::tempdir().expect("tempdir");
        fs::write(tmp.path().join("Env.1.json"), b"standing").expect("standing");
        file_env_names(tmp.path(), 1, [std::ffi::OsString::from("CLAUDE_PID")]);
        assert_eq!(
            fs::read(tmp.path().join("Env.1.json")).expect("read"),
            b"standing"
        );
        file_env_names(tmp.path(), 2, [std::ffi::OsString::from("CLAUDE_PID")]);
        assert_eq!(
            fs::read(tmp.path().join("Env.2.json")).expect("read"),
            br#"{"v":1,"claude_names":["CLAUDE_PID"],"claude_unshaped":0,"other_count":0}"#
        );
    }

    #[test]
    fn capture_keeps_one_byte_past_the_cap() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let cap = usize::try_from(MAX_FRAME).expect("fits");
        let body = vec![b' '; cap + 5];
        let path = captured_path(HookEvent::Stop, tmp.path(), &body).expect("written");
        assert_eq!(fs::metadata(path).expect("meta").len(), MAX_FRAME + 1);
    }

    struct Failing;

    impl Read for Failing {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("closed"))
        }
    }

    #[test]
    fn capture_refuses_a_bad_dir_or_stdin_and_writes_nothing() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let relative = Path::new("viola-capture-relative-5c1e");
        assert_eq!(captured_path(HookEvent::Stop, relative, b"{}"), None);
        assert!(!relative.exists());
        // A relative dir that exists is refused too: only an absolute path is taken.
        assert_eq!(captured_path(HookEvent::Stop, Path::new("."), b"{}"), None);
        assert!(!Path::new("Stop.1.json").exists());
        let missing = tmp.path().join("missing");
        assert_eq!(captured_path(HookEvent::Stop, &missing, b"{}"), None);
        assert!(!missing.exists());
        let file = tmp.path().join("file");
        fs::write(&file, b"x").expect("a file where the dir should be");
        assert_eq!(captured_path(HookEvent::Stop, &file, b"{}"), None);
        let dir = tmp.path().join("dir");
        fs::create_dir(&dir).expect("dir");
        assert!(capture(HookEvent::Stop, &dir, &mut Failing).is_none());
        assert_eq!(fs::read_dir(&dir).expect("dir").count(), 0);
    }
}
