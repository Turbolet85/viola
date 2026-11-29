//! Hooks to normalised events (architecture §Conventions Hook → kind map; §Standard Contracts
//! Event `data` per kind): the fake agent fires every registered hook through the plugin `viola run`
//! wrote, each lands as one `source:"hook"` line of its kind in `events.ndjson`, prompts arrive
//! unwrapped and un-escaped with their origin, and a SessionEnd the channel cannot take is
//! appended directly unless another writer holds the log. Fixtures are synthetic, written here.

#[allow(dead_code)]
mod support;

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use serde_json::{Value, json};
use support::events::{events, wait_events};
use support::fake::{self, of_kind};
use support::home::{StampedHome, TestHome, Wrapper, workspace_path};
use support::hygiene::load_schema;

const CANARY: &str = "canary-chain-value-5c1e";

fn stamped() -> StampedHome {
    StampedHome::unstamped(TestHome::new())
}

/// `<scratch>/fixtures/<recorded version>/<Event>.<variant>.json` for each entry.
fn fixtures(scratch: &Path, bodies: &[(&str, &str, Value)]) -> PathBuf {
    let dir = scratch.join("fixtures");
    for (event, variant, body) in bodies {
        fake::write_fixture(&dir, fake::RECORDED_CLI_VERSION, event, variant, body);
    }
    dir
}

/// A fake-agent script firing `(event, variant)` steps in order, ungated.
fn script(scratch: &Path, steps: &[(&str, &str)]) -> PathBuf {
    let steps: Vec<Value> = steps
        .iter()
        .map(|(event, variant)| json!({"event": event, "variant": variant}))
        .collect();
    let path = scratch.join("hooks.script.json");
    fs::write(&path, json!({"v": 1, "steps": steps}).to_string()).expect("script");
    path
}

fn path_str(path: &Path) -> &str {
    path.to_str().expect("utf-8 path")
}

fn hook_receipts(receipt: &Path, count: usize) -> Vec<Value> {
    let lines = fake::wait_for(receipt, "hook receipts", |l| {
        of_kind(l, "hook").len() >= count
    });
    of_kind(&lines, "hook").into_iter().cloned().collect()
}

/// Every hook line and detail line the run wrote passes its committed schema (G4).
fn assert_hook_logs_valid(home: &Path) {
    let role = support::ndjson::read_lines(&home.join("diagnostics").join("hook-builder.ndjson"));
    assert!(!role.is_empty(), "no hook role lines");
    let schema = load_schema(&workspace_path("schemas/diag-line.v1.json"));
    let validator = jsonschema::validator_for(&schema).expect("valid schema");
    for (n, line) in role.iter().enumerate() {
        assert!(
            validator.is_valid(line),
            "hook role line {n} fails the schema"
        );
        assert!(
            !line.to_string().contains(CANARY),
            "hook role line {n} holds content"
        );
    }
    let decisions = role.iter().filter(|l| l["event"] == "hook-decision");
    assert!(
        decisions.clone().all(|l| l.get("detail").is_none()),
        "a hook failed open"
    );
}

fn keys(data: &Value) -> BTreeSet<String> {
    data.as_object()
        .expect("data is an object")
        .keys()
        .cloned()
        .collect()
}

/// SessionStart at the agent's start, then every other registered hook from its script: one line
/// per hook, of its kind, `source:"hook"`, with exactly its kind's `data` keys.
#[test]
fn hook_every_registered_event_lands_as_one_line_of_its_kind() {
    let stamped = stamped();
    let scratch = stamped.home.scratch().to_path_buf();
    let fx = fixtures(
        &scratch,
        &[
            (
                "SessionStart",
                "default",
                json!({"hook_event_name": "SessionStart", "session_id": "s-1", "source": "startup", "transcript_path": CANARY}),
            ),
            (
                "UserPromptSubmit",
                "default",
                json!({"hook_event_name": "UserPromptSubmit", "session_id": "s-1", "prompt": CANARY}),
            ),
            (
                "Stop",
                "default",
                json!({"hook_event_name": "Stop", "session_id": "s-1", "last_assistant_message": CANARY}),
            ),
            (
                "StopFailure",
                "default",
                json!({"hook_event_name": "StopFailure", "session_id": "s-1", "error": "server_error", "error_details": CANARY, "last_assistant_message": CANARY}),
            ),
            (
                "SessionEnd",
                "default",
                json!({"hook_event_name": "SessionEnd", "session_id": "s-1", "reason": CANARY}),
            ),
            (
                "Notification",
                "default",
                json!({"hook_event_name": "Notification", "session_id": "s-1", "message": CANARY}),
            ),
            (
                "PostToolUse",
                "default",
                json!({"hook_event_name": "PostToolUse", "session_id": "s-1", "tool_name": "Bash", "tool_input": {"command": CANARY}}),
            ),
            (
                "PostToolUseFailure",
                "default",
                json!({"hook_event_name": "PostToolUseFailure", "session_id": "s-1", "tool_name": "Edit", "error": CANARY}),
            ),
        ],
    );
    let steps = script(
        &scratch,
        &[
            ("UserPromptSubmit", "default"),
            ("Stop", "default"),
            ("StopFailure", "default"),
            ("SessionEnd", "default"),
            ("Notification", "default"),
            ("PostToolUse", "default"),
            ("PostToolUseFailure", "default"),
        ],
    );
    let wrapper = Wrapper::boot(
        stamped,
        "builder",
        None,
        &["--fixtures", path_str(&fx), "--script", path_str(&steps)],
    );
    let receipts = hook_receipts(&wrapper.receipt(), 8);
    for receipt in &receipts {
        assert_eq!(receipt["command_absolute"], true, "{receipt}");
        assert_eq!(receipt["ran"], true, "{receipt}");
        assert_eq!(receipt["exit_code"], 0, "{receipt}");
        assert_eq!(receipt["stderr_len"], 0, "{receipt}");
        assert_eq!(receipt["stdout_hex"], "", "{receipt}");
    }
    // The three start records, the eight hook lines, and the wheel the human's prompt took.
    let lines = wait_events(&wrapper.instance_dir(), "the hook events", |l| {
        l.len() >= 12
    });
    assert_eq!(lines.len(), 12);
    let hooked: Vec<&Value> = lines.iter().filter(|l| l["source"] == "hook").collect();
    assert_eq!(hooked.len(), 8);
    let wheels: Vec<&Value> = lines
        .iter()
        .filter(|l| l["kind"] == "wheel")
        .map(|l| &l["data"])
        .collect();
    assert_eq!(
        wheels,
        [
            &json!({"holder": "driver", "cause": "start"}),
            &json!({"holder": "human", "cause": "human-input"}),
        ]
    );
    let mut seen: Vec<(String, BTreeSet<String>)> = hooked
        .iter()
        .map(|l| {
            (
                l["kind"].as_str().expect("kind").to_owned(),
                keys(&l["data"]),
            )
        })
        .collect();
    seen.sort();
    let set = |names: &[&str]| {
        names
            .iter()
            .map(|n| (*n).to_owned())
            .collect::<BTreeSet<_>>()
    };
    assert_eq!(
        seen,
        [
            ("activity".to_owned(), set(&[])),
            ("activity".to_owned(), set(&["tool"])),
            ("activity".to_owned(), set(&["tool"])),
            ("prompt-submitted".to_owned(), set(&["origin", "text"])),
            ("session-end".to_owned(), set(&[])),
            (
                "session-start".to_owned(),
                set(&["agent_session_id", "cause"])
            ),
            (
                "turn-ended".to_owned(),
                set(&[
                    "background_tasks",
                    "cause",
                    "last_assistant_message",
                    "scheduled_wakes"
                ])
            ),
            (
                "turn-ended".to_owned(),
                set(&[
                    "background_tasks",
                    "last_assistant_message",
                    "scheduled_wakes"
                ])
            ),
        ]
    );
    for line in &hooked {
        assert_eq!(line["v"], 1);
        assert_eq!(line["instance"], "builder");
        for payload_key in ["session_id", "hook_event_name", "transcript_path"] {
            assert!(line.get(payload_key).is_none(), "{payload_key} at the top");
            assert!(
                line["data"].get(payload_key).is_none(),
                "{payload_key} in data"
            );
        }
    }
    let start = hooked
        .iter()
        .find(|l| l["kind"] == "session-start")
        .expect("start");
    assert_eq!(
        start["data"],
        json!({"cause": "startup", "agent_session_id": "s-1"})
    );
    let ended: Vec<&Value> = hooked
        .iter()
        .filter(|l| l["kind"] == "turn-ended")
        .map(|l| &l["data"])
        .collect();
    let stop = json!({"last_assistant_message": CANARY, "background_tasks": null, "scheduled_wakes": null});
    let failure = json!({"last_assistant_message": null, "background_tasks": null, "scheduled_wakes": null, "cause": "server-error"});
    assert_eq!(ended, [&stop, &failure]);
    let tools: BTreeSet<&str> = hooked
        .iter()
        .filter_map(|l| l["data"]["tool"].as_str())
        .collect();
    assert_eq!(tools, BTreeSet::from(["Bash", "Edit"]));
    let (stopped, stamped) = wrapper.stop_keep();
    assert_eq!(stopped.code(), Some(0));
    assert_hook_logs_valid(stamped.home.path());
}

/// Every regular file under `dir`, the pinned `bin/` copies left out (a 38 MB scan per file).
fn files_under(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("read dir") {
        let entry = entry.expect("entry");
        let path = entry.path();
        let kind = entry.file_type().expect("file type");
        if kind.is_dir() && entry.file_name() != "bin" {
            files_under(&path, out);
        } else if kind.is_file() {
            out.push(path);
        }
    }
}

/// A StopFailure's error text (`last_assistant_message`, `error_details`) crosses into nothing:
/// one `turn-ended` with the closed cause, and the planted value in no file under the home.
#[test]
fn hook_stop_failure_error_text_reaches_no_event_line_or_snapshot() {
    const PLANTED: &str = "planted-api-error-text-7f3a";
    let stamped = stamped();
    let scratch = stamped.home.scratch().to_path_buf();
    let fx = fixtures(
        &scratch,
        &[
            (
                "SessionStart",
                "default",
                json!({"hook_event_name": "SessionStart", "session_id": "s-1", "source": "startup"}),
            ),
            (
                "UserPromptSubmit",
                "default",
                json!({"hook_event_name": "UserPromptSubmit", "session_id": "s-1", "prompt": CANARY}),
            ),
            (
                "StopFailure",
                "default",
                json!({"hook_event_name": "StopFailure", "session_id": "s-1", "error": "server_error",
                    "error_details": PLANTED, "last_assistant_message": PLANTED}),
            ),
        ],
    );
    let steps = script(
        &scratch,
        &[("UserPromptSubmit", "default"), ("StopFailure", "default")],
    );
    let wrapper = Wrapper::boot(
        stamped,
        "builder",
        None,
        &["--fixtures", path_str(&fx), "--script", path_str(&steps)],
    );
    let lines = wait_events(&wrapper.instance_dir(), "the API-error turn end", |l| {
        l.iter().any(|e| e["kind"] == "turn-ended")
    });
    let ended: Vec<&Value> = lines.iter().filter(|l| l["kind"] == "turn-ended").collect();
    assert_eq!(ended.len(), 1);
    assert_eq!(ended[0]["source"], "hook");
    assert_eq!(
        ended[0]["data"],
        json!({"last_assistant_message": null, "background_tasks": null, "scheduled_wakes": null, "cause": "server-error"})
    );
    let (stopped, stamped) = wrapper.stop_keep();
    assert_eq!(stopped.code(), Some(0));
    let home = stamped.home.path();
    let mut files = Vec::new();
    files_under(home, &mut files);
    let names: BTreeSet<String> = files
        .iter()
        .filter_map(|f| f.file_name()?.to_str().map(str::to_owned))
        .collect();
    for name in ["events.ndjson", "snapshot.json", "hook-builder.ndjson"] {
        assert!(names.contains(name), "{name} not written");
    }
    for file in &files {
        let text = String::from_utf8_lossy(&fs::read(file).expect("read")).into_owned();
        let place = file.strip_prefix(home).expect("under the home").display();
        let hit = support::events::error_body_hit(&Value::String(text), home, &[PLANTED]);
        assert_ne!(hit, Some("planted"), "{place}");
    }
    assert_hook_logs_valid(home);
}

/// A Stop holding scheduled wakes crosses as their count alone: one `turn-ended` with
/// `scheduled_wakes` 2, and the text planted in the wakes in no file under the home.
#[test]
fn hook_a_stop_holding_scheduled_wakes_carries_their_count_and_no_content() {
    const PLANTED: &str = "planted-wake-text-4d2a";
    let stamped = stamped();
    let scratch = stamped.home.scratch().to_path_buf();
    let fx = fixtures(
        &scratch,
        &[
            (
                "SessionStart",
                "default",
                json!({"hook_event_name": "SessionStart", "session_id": "s-1", "source": "startup"}),
            ),
            (
                "UserPromptSubmit",
                "default",
                json!({"hook_event_name": "UserPromptSubmit", "session_id": "s-1", "prompt": CANARY}),
            ),
            (
                "Stop",
                "default",
                json!({"hook_event_name": "Stop", "session_id": "s-1",
                "last_assistant_message": "back in an hour", "background_tasks": [],
                "session_crons": [
                    {"id": PLANTED, "schedule": PLANTED, "prompt": PLANTED, "recurring": false},
                    {"id": PLANTED, "schedule": PLANTED, "prompt": PLANTED, "recurring": true},
                ]}),
            ),
        ],
    );
    let steps = script(
        &scratch,
        &[("UserPromptSubmit", "default"), ("Stop", "default")],
    );
    let wrapper = Wrapper::boot(
        stamped,
        "builder",
        None,
        &["--fixtures", path_str(&fx), "--script", path_str(&steps)],
    );
    let lines = wait_events(&wrapper.instance_dir(), "the turn end", |l| {
        l.iter().any(|e| e["kind"] == "turn-ended")
    });
    let ended: Vec<&Value> = lines.iter().filter(|l| l["kind"] == "turn-ended").collect();
    assert_eq!(ended.len(), 1);
    assert_eq!(ended[0]["source"], "hook");
    assert_eq!(
        ended[0]["data"],
        json!({"last_assistant_message": "back in an hour", "background_tasks": 0, "scheduled_wakes": 2})
    );
    let (stopped, stamped) = wrapper.stop_keep();
    assert_eq!(stopped.code(), Some(0));
    let home = stamped.home.path();
    let mut files = Vec::new();
    files_under(home, &mut files);
    let names: BTreeSet<String> = files
        .iter()
        .filter_map(|f| f.file_name()?.to_str().map(str::to_owned))
        .collect();
    for name in ["events.ndjson", "snapshot.json", "hook-builder.ndjson"] {
        assert!(names.contains(name), "{name} not written");
    }
    for file in &files {
        let text = String::from_utf8_lossy(&fs::read(file).expect("read")).into_owned();
        let place = file.strip_prefix(home).expect("under the home").display();
        let hit = support::events::error_body_hit(&Value::String(text), home, &[PLANTED]);
        assert_ne!(hit, Some("planted"), "{place}");
    }
    assert_hook_logs_valid(home);
}

/// Each of the CLI's 13 StopFailure `error` words, an outside word and an absent `error` end a
/// turn with the cause the map names; only the outside word writes a `parse-rejected` line, and
/// no planted value reaches any file under the home.
#[test]
fn hook_stop_failure_names_the_cause_of_each_cli_error_word() {
    const PLANTED: &str = "planted-api-error-text-9c4e";
    const OUTSIDE: &str = "planted-outside-word-2b7d";
    let words: [(&str, Option<&str>); 15] = [
        ("rate-limit", Some("rate_limit")),
        ("overloaded", Some("overloaded")),
        ("authentication-failed", Some("authentication_failed")),
        ("oauth-org-not-allowed", Some("oauth_org_not_allowed")),
        ("account-on-hold", Some("account_on_hold")),
        ("verification-required", Some("verification_required")),
        ("cloud-credential-error", Some("cloud_credential_error")),
        ("billing-error", Some("billing_error")),
        ("invalid-request", Some("invalid_request")),
        ("model-not-found", Some("model_not_found")),
        ("server-error", Some("server_error")),
        ("max-output-tokens", Some("max_output_tokens")),
        ("unknown", Some("unknown")),
        ("outside", Some(OUTSIDE)),
        ("absent", None),
    ];
    let stamped = stamped();
    let scratch = stamped.home.scratch().to_path_buf();
    let mut bodies = vec![(
        "SessionStart",
        "default",
        json!({"hook_event_name": "SessionStart", "session_id": "s-1", "source": "startup"}),
    )];
    for (variant, error) in &words {
        let mut body = json!({"hook_event_name": "StopFailure", "session_id": "s-1",
            "error_details": PLANTED, "last_assistant_message": PLANTED});
        if let Some(error) = error {
            body["error"] = json!(error);
        }
        bodies.push(("StopFailure", *variant, body));
    }
    let fx = fixtures(&scratch, &bodies);
    let steps: Vec<(&str, &str)> = words
        .iter()
        .map(|(variant, _)| ("StopFailure", *variant))
        .collect();
    let steps = script(&scratch, &steps);
    let wrapper = Wrapper::boot(
        stamped,
        "builder",
        None,
        &["--fixtures", path_str(&fx), "--script", path_str(&steps)],
    );
    let lines = wait_events(&wrapper.instance_dir(), "the 15 turn ends", |l| {
        l.iter().filter(|e| e["kind"] == "turn-ended").count() >= 15
    });
    let causes: Vec<&Value> = lines
        .iter()
        .filter(|l| l["kind"] == "turn-ended")
        .map(|l| &l["data"]["cause"])
        .collect();
    assert_eq!(
        causes,
        [
            "rate-limited",
            "overloaded",
            "auth-failed",
            "auth-failed",
            "auth-failed",
            "auth-failed",
            "auth-failed",
            "billing",
            "invalid-request",
            "model-not-found",
            "server-error",
            "output-limit",
            "api-error",
            "api-error",
            "api-error",
        ]
        .map(|w| json!(w))
        .iter()
        .collect::<Vec<_>>()
    );
    let (stopped, stamped) = wrapper.stop_keep();
    assert_eq!(stopped.code(), Some(0));
    let home = stamped.home.path();
    let role = support::ndjson::read_lines(&home.join("diagnostics").join("hook-builder.ndjson"));
    let rejected: Vec<&Value> = role
        .iter()
        .filter(|l| l["event"] == "parse-rejected")
        .collect();
    assert_eq!(rejected.len(), 1, "{rejected:?}");
    assert_eq!(rejected[0]["parser"], "hook-stdin");
    assert_eq!(rejected[0]["detail"], "unknown-value");
    assert_eq!(rejected[0]["count"], 1);
    let mut files = Vec::new();
    files_under(home, &mut files);
    for file in &files {
        let text = String::from_utf8_lossy(&fs::read(file).expect("read")).into_owned();
        let place = file.strip_prefix(home).expect("under the home").display();
        let hit = support::events::error_body_hit(&Value::String(text), home, &[PLANTED, OUTSIDE]);
        assert_ne!(hit, Some("planted"), "{place}");
    }
    assert_hook_logs_valid(home);
}

/// A recorded fixture of the stamped CLI version, read as the fake agent replays it.
fn recorded(name: &str) -> Value {
    let path = workspace_path("fixtures/claude")
        .join(fake::RECORDED_CLI_VERSION)
        .join(name);
    serde_json::from_slice(&fs::read(path).expect("recorded fixture")).expect("json")
}

/// The one line of `kind` the recorded `(event, variant)` hook lands as.
fn recorded_line(event: &str, variant: &str, kind: &str) -> Value {
    let stamped = stamped();
    let steps = script(stamped.home.scratch(), &[(event, variant)]);
    let fixtures = workspace_path("fixtures/claude");
    let wrapper = Wrapper::boot(
        stamped,
        "builder",
        None,
        &[
            "--fixtures",
            path_str(&fixtures),
            "--script",
            path_str(&steps),
        ],
    );
    let lines = wait_events(&wrapper.instance_dir(), "the recorded hook's line", |l| {
        l.iter().any(|e| e["kind"] == kind)
    });
    let line = lines
        .into_iter()
        .find(|e| e["kind"] == kind)
        .expect("the line");
    let (stopped, _) = wrapper.stop_keep();
    assert_eq!(stopped.code(), Some(0));
    line
}

/// The recorded Stop lands as `turn-ended` carrying its background task array's length.
#[test]
fn hook_a_recorded_stop_carries_its_background_task_count() {
    let tasks = recorded("Stop.default.json")["background_tasks"]
        .as_array()
        .expect("the recorded array")
        .len();
    let wakes = recorded("Stop.default.json")["session_crons"]
        .as_array()
        .expect("the recorded array")
        .len();
    let ended = recorded_line("Stop", "default", "turn-ended");
    assert_eq!(ended["source"], "hook");
    assert_eq!(ended["data"]["background_tasks"], json!(tasks));
    assert_eq!(ended["data"]["scheduled_wakes"], json!(wakes));
    assert_eq!(
        keys(&ended["data"]),
        BTreeSet::from([
            "background_tasks".to_owned(),
            "last_assistant_message".to_owned(),
            "scheduled_wakes".to_owned()
        ])
    );
}

/// The recorded AskUserQuestion lands as `question` carrying each option's description and preview.
#[test]
fn hook_a_recorded_question_carries_its_option_details() {
    let input = recorded("PreToolUse.questions-1.json")["tool_input"].clone();
    let question = recorded_line("PreToolUse", "questions-1", "question");
    assert_eq!(question["source"], "hook");
    let asked = input["questions"].as_array().expect("questions");
    let carried = question["data"]["questions"].as_array().expect("questions");
    assert_eq!(carried.len(), asked.len());
    for (carried, asked) in carried.iter().zip(asked) {
        let details: Vec<Value> = asked["options"]
            .as_array()
            .expect("options")
            .iter()
            .map(|o| json!({"description": o["description"], "preview": o["preview"]}))
            .collect();
        assert_eq!(carried["option_details"], json!(details));
    }
}

/// The CLI's own paste pair unwraps; typed tag text only loses its escaping; a harness prefix
/// gives `harness`, and a typed one does not.
#[test]
fn hook_prompts_arrive_normalised_with_their_origin() {
    let cases: [(&str, String, &str, String); 5] = [
        (
            "harness",
            format!("<task-notification>{CANARY}</task-notification>"),
            "harness",
            format!("<task-notification>{CANARY}</task-notification>"),
        ),
        (
            "paste",
            format!(
                "\n\n<pasted_content id=\"2f85\">\nA paste {CANARY}\n</pasted_content id=\"2f85\">\n"
            ),
            "human",
            format!("A paste {CANARY}"),
        ),
        (
            "typed",
            format!("<\\pasted_content id=\"1\">{CANARY}<\\/pasted_content id=\"1\">"),
            "human",
            format!("<pasted_content id=\"1\">{CANARY}</pasted_content id=\"1\">"),
        ),
        (
            "mismatch",
            format!("<pasted_content id=\"1\">\n{CANARY}\n</pasted_content id=\"2\">"),
            "human",
            format!("<pasted_content id=\"1\">\n{CANARY}\n</pasted_content id=\"2\">"),
        ),
        (
            "typedtask",
            format!("<\\task-notification>{CANARY}"),
            "human",
            format!("<task-notification>{CANARY}"),
        ),
    ];
    let stamped = stamped();
    let scratch = stamped.home.scratch().to_path_buf();
    let bodies: Vec<(&str, &str, Value)> = cases
        .iter()
        .map(|(variant, prompt, _, _)| {
            (
                "UserPromptSubmit",
                *variant,
                json!({"hook_event_name": "UserPromptSubmit", "session_id": "s-2", "prompt": prompt}),
            )
        })
        .collect();
    let fx = fixtures(&scratch, &bodies);
    let steps: Vec<(&str, &str)> = cases
        .iter()
        .map(|(variant, ..)| ("UserPromptSubmit", *variant))
        .collect();
    let steps = script(&scratch, &steps);
    let wrapper = Wrapper::boot(
        stamped,
        "builder",
        None,
        &["--fixtures", path_str(&fx), "--script", path_str(&steps)],
    );
    // The three start records, the prompts, and the one wheel the first human prompt took.
    let count = 4 + cases.len();
    let lines = wait_events(&wrapper.instance_dir(), "the hook events", |l| {
        l.len() >= count
    });
    let got: BTreeSet<(String, String)> = lines
        .iter()
        .filter(|l| l["kind"] == "prompt-submitted")
        .map(|l| {
            assert_eq!(l["source"], "hook");
            (
                l["data"]["origin"].as_str().expect("origin").to_owned(),
                l["data"]["text"].as_str().expect("text").to_owned(),
            )
        })
        .collect();
    let want: BTreeSet<(String, String)> = cases
        .iter()
        .map(|(_, _, origin, text)| ((*origin).to_owned(), text.clone()))
        .collect();
    assert_eq!(got, want);
    let (stopped, stamped) = wrapper.stop_keep();
    assert_eq!(stopped.code(), Some(0));
    assert_hook_logs_valid(stamped.home.path());
}

fn session_end(instance_dir: &Path) -> std::process::Output {
    let mut child = support::tied::viola()
        .args(["hook", "session-end"])
        .env("VIOLA_NAME", "builder")
        .env("VIOLA_DIR", OsString::from(instance_dir))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("viola hook");
    let payload = json!({"hook_event_name": "SessionEnd", "reason": CANARY});
    let mut input = child.stdin.take().expect("stdin");
    input
        .write_all(payload.to_string().as_bytes())
        .expect("payload");
    drop(input);
    child.wait_with_output().expect("exit")
}

/// With the wrapper gone, SessionEnd appends its own line; with the log's lock held by another
/// writer, it appends nothing. Both exit 0 silently.
#[test]
fn hook_session_end_appends_directly_only_while_the_log_is_free() {
    let (stopped, stamped) = Wrapper::boot(stamped(), "builder", None, &[]).stop_keep();
    assert_eq!(stopped.code(), Some(0));
    let dir = stamped.home.path().join("instances").join("builder");
    // The three start records, the wheel the stop's Ctrl-C took, recorded before the exit, and the
    // wrapper's record of its child's own clean exit.
    let lines = events(&dir);
    assert_eq!(lines.len(), 5);
    assert_eq!(lines[1]["kind"], "lineage");
    assert_eq!(lines[2]["kind"], "launch");
    assert_eq!(
        lines[3]["data"],
        json!({"holder": "human", "cause": "human-input"})
    );
    assert_eq!(lines[4]["kind"], "child-exited");

    let out = session_end(&dir);
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stdout.is_empty() && out.stderr.is_empty());
    let lines = events(&dir);
    assert_eq!(lines.len(), 6);
    assert_eq!(lines[5]["kind"], "session-end");
    assert_eq!(lines[5]["source"], "hook");
    assert_eq!(lines[5]["data"], json!({}));

    let lock = fs::OpenOptions::new()
        .write(true)
        .open(dir.join("events.ndjson.lock"))
        .expect("lock file");
    lock.lock().expect("held by this test");
    let out = session_end(&dir);
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stdout.is_empty() && out.stderr.is_empty());
    drop(lock);
    assert_eq!(events(&dir).len(), 6, "a line landed past a held lock");
    let role = support::ndjson::read_lines(
        &stamped
            .home
            .path()
            .join("diagnostics")
            .join("hook-builder.ndjson"),
    );
    let details: Vec<&Value> = role
        .iter()
        .filter(|l| l["event"] == "hook-decision")
        .map(|l| &l["detail"])
        .collect();
    assert_eq!(details, [&json!("channel-unreachable"); 2]);
}
