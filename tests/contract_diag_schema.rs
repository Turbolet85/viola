//! The two diagnostics line schemas (obs-plan §8): the `event` enum against the test-plan §3
//! literals, null-as-absence, and conformance of every line a real `viola run` writes.

#[allow(dead_code)]
mod support;

use std::path::Path;
use std::time::Instant;

use rstest::rstest;
use serde_json::{Value, json};
use support::fake::FAKE;
use support::home::{TestHome, home, workspace_path};
use support::hygiene::load_schema;
use support::piped::Piped;
use support::watch::{WITHIN, Watch};

/// test-plan §3 Log format + obs-plan D-01…D-05; `a11y-violation` is a harness-only row.
const LOG_FORMAT_EVENTS: [&str; 19] = [
    "channel-request",
    "channel-response",
    "dialog-raised",
    "dialog-answered",
    "hook-invoked",
    "hook-decision",
    "send-issued",
    "send-confirmed",
    "send-refused",
    "release-from-driver",
    "process-start",
    "process-exit",
    "panic",
    "state-recovered",
    "parse-rejected",
    "trust-record",
    "console-frame",
    "console-key",
    "console-action",
];

fn line_schema() -> Value {
    load_schema(&workspace_path("schemas/diag-line.v1.json"))
}

fn detail_schema() -> Value {
    load_schema(&workspace_path("schemas/diag-detail.v1.json"))
}

/// Codes only in a failure message: the line number and the failing schema and instance
/// locations, never the line's content.
fn violations(schema: &Value, file: &str, lines: &[Value]) -> Vec<String> {
    let validator = jsonschema::validator_for(schema).expect("valid schema");
    lines
        .iter()
        .enumerate()
        .flat_map(|(n, line)| {
            validator
                .iter_errors(line)
                .map(move |e| {
                    format!(
                        "{file}:{}: {} at {}",
                        n + 1,
                        e.schema_path(),
                        e.instance_path()
                    )
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

fn enum_strings(v: &Value) -> Vec<&str> {
    v.as_array()
        .expect("enum array")
        .iter()
        .map(|e| e.as_str().expect("string"))
        .collect()
}

#[test]
fn diag_line_schema_event_enum_equals_the_log_format_literals() {
    let line = line_schema();
    assert_eq!(
        enum_strings(&line["$defs"]["event"]["enum"]),
        LOG_FORMAT_EVENTS
    );
    let detail = detail_schema();
    assert_eq!(
        enum_strings(&detail["properties"]["event"]["enum"]),
        LOG_FORMAT_EVENTS
    );
}

fn channel_request() -> Value {
    json!({
        "timestamp": "2026-09-24T03:12:07.412Z", "level": "INFO", "target": "viola_channel::server",
        "message": "channel-request", "event": "channel-request", "process": "run",
        "instance": "builder", "corr": 7, "method": "send", "conn": "cli-4812-1790219525118-1"
    })
}

#[rstest]
#[case::null_corr("corr", Value::Null)]
#[case::null_instance("instance", Value::Null)]
#[case::message_not_the_event("message", json!("channel-response"))]
#[case::uncatalogued_key("prompt", json!("text"))]
#[case::bad_timestamp("timestamp", json!("2026-09-24T03:12:07Z"))]
fn diag_line_schema_rejects_literal_null_corr_and_instance(
    #[case] key: &str,
    #[case] value: Value,
) {
    let schema = line_schema();
    let validator = jsonschema::validator_for(&schema).expect("valid schema");
    let valid = channel_request();
    assert!(validator.is_valid(&valid));
    let mut without = valid.clone();
    let obj = without.as_object_mut().expect("object");
    obj.remove("instance");
    assert!(validator.is_valid(&without));
    let mut notification = without.clone();
    let obj = notification.as_object_mut().expect("object");
    obj.remove("corr");
    obj.insert("method".to_owned(), json!("hook.event"));
    assert!(validator.is_valid(&notification));
    let mut bad = valid;
    bad[key] = value;
    assert!(!validator.is_valid(&bad));
}

/// A codes-only line of `event` with `extra` fields and no `corr`.
fn line_without_corr(event: &str, extra: Value) -> Value {
    let mut line = json!({
        "timestamp": "2026-09-27T03:12:07.412Z", "level": "INFO", "target": "viola::test",
        "message": event, "event": event, "process": "run", "instance": "builder"
    });
    let obj = line.as_object_mut().expect("object");
    for (key, value) in extra.as_object().expect("extra fields") {
        obj.insert(key.clone(), value.clone());
    }
    line
}

/// Each line whose `corr` obs-plan §3 always defines is refused without it, and valid with it.
#[rstest]
#[case::dialog_raised("dialog-raised", json!({"dialog_kind": "question"}))]
#[case::dialog_answered("dialog-answered", json!({"dialog_kind": "permission"}))]
#[case::release_from_driver("release-from-driver", json!({"conn": "mcp-1-2-3"}))]
#[case::channel_request("channel-request", json!({"method": "send", "conn": "cli-1-2-3"}))]
#[case::channel_request_unlisted_method("channel-request", json!({"srv_conn": "srv-1"}))]
#[case::channel_response_fault("channel-response", json!({"result_class": "error", "error_code": -32601}))]
#[case::channel_response_ok("channel-response", json!({"result_class": "ok"}))]
#[case::send_wrapper("send-issued", json!({"side": "wrapper", "rpc_id": 3}))]
#[case::send_refused_wrapper("send-refused", json!({"side": "wrapper", "refusal": "human-typing"}))]
#[case::hook_decision_dialog("hook-decision", json!({"hook_event": "permission-request", "decision_emitted": true}))]
#[case::hook_decision_question("hook-decision", json!({"hook_event": "pre-tool-use"}))]
fn diag_line_schema_requires_corr_where_it_is_always_defined(
    #[case] event: &str,
    #[case] extra: Value,
) {
    let validator = jsonschema::validator_for(&line_schema()).expect("valid schema");
    let without = line_without_corr(event, extra);
    assert!(!validator.is_valid(&without), "{without}");
    let mut with = without;
    with["corr"] = json!(12);
    assert!(validator.is_valid(&with), "{with}");
}

/// Each null `corr` obs-plan documents stays valid without it.
#[rstest]
#[case::notification("channel-request", json!({"method": "hook.event", "srv_conn": "srv-2"}))]
#[case::parse_error_reply("channel-response", json!({"result_class": "error", "error_code": -32700}))]
#[case::oversize_reply("channel-response", json!({"result_class": "error", "error_code": -32600}))]
#[case::client_send_refused("send-refused", json!({"side": "client", "refusal": "not-delivered", "detail": "control-character"}))]
#[case::non_dialog_hook_invoked("hook-invoked", json!({"hook_event": "stop"}))]
#[case::fail_open_hook_invoked("hook-invoked", json!({"hook_event": "pre-tool-use"}))]
#[case::non_dialog_hook_decision("hook-decision", json!({"hook_event": "stop", "duration_ms": 3}))]
#[case::fail_open_hook_decision("hook-decision", json!({"hook_event": "permission-request", "detail": "channel-unreachable"}))]
fn diag_line_schema_accepts_each_documented_null_corr(#[case] event: &str, #[case] extra: Value) {
    let validator = jsonschema::validator_for(&line_schema()).expect("valid schema");
    let line = line_without_corr(event, extra);
    assert!(validator.is_valid(&line), "{line}");
}

#[test]
fn diag_line_schema_confines_corr_to_its_events() {
    let schema = line_schema();
    let validator = jsonschema::validator_for(&schema).expect("valid schema");
    let start = json!({
        "timestamp": "2026-09-24T03:12:07.412Z", "level": "INFO", "target": "viola::run",
        "message": "process-start", "event": "process-start", "process": "run",
        "instance": "builder", "subject": "self"
    });
    assert!(validator.is_valid(&start));
    let mut with_corr = start;
    with_corr["corr"] = json!(1);
    assert!(!validator.is_valid(&with_corr));
}

/// `viola verify`'s print-mode probe and its two interactive PTY runs are spawn subjects of their
/// own; a subject outside the catalog is still refused.
#[rstest]
#[case::verify_probe("verify-probe", true)]
#[case::verify_sender("verify-sender", true)]
#[case::verify_pty_probe("verify-pty-probe", true)]
#[case::version_probe("version-probe", true)]
#[case::terminal("terminal", true)]
#[case::unknown("probe", false)]
fn diag_line_schema_takes_only_catalogued_spawn_subjects(
    #[case] subject: &str,
    #[case] valid: bool,
) {
    let validator = jsonschema::validator_for(&line_schema()).expect("valid schema");
    let exit = json!({
        "timestamp": "2026-09-24T03:12:07.412Z", "level": "INFO", "target": "viola::cmd::verify",
        "message": "process-exit", "event": "process-exit", "process": "cli",
        "instance": "verifier", "subject": subject, "child_exit_status": 0, "duration_ms": 12
    });
    assert_eq!(validator.is_valid(&exit), valid);
}

/// `viola open`'s two exit-1 causes, `viola up`'s `boot-time-unread` and `viola verify`'s
/// `untrusted-folder` are `process-exit` details of the catalog; a detail outside it is still
/// refused.
#[rstest]
#[case::terminal_not_found("terminal-not-found", true)]
#[case::not_live("not-live", true)]
#[case::boot_time_unread("boot-time-unread", true)]
#[case::untrusted_folder("untrusted-folder", true)]
#[case::unknown("not-open", false)]
fn diag_line_schema_takes_the_open_exit_details(#[case] detail: &str, #[case] valid: bool) {
    let validator = jsonschema::validator_for(&line_schema()).expect("valid schema");
    let exit = json!({
        "timestamp": "2026-11-23T03:12:07.412Z", "level": "ERROR", "target": "viola::run",
        "message": "process-exit", "event": "process-exit", "process": "cli",
        "instance": "child", "subject": "self", "exit_code": 1, "detail": detail, "duration_ms": 12
    });
    assert_eq!(validator.is_valid(&exit), valid, "{exit}");
}

/// `viola focus`'s six exit-1 causes are `process-exit` details of the catalog; a detail outside
/// it is still refused.
#[rstest]
#[case::window_not_found("window-not-found", true)]
#[case::unsupported("unsupported", true)]
#[case::unreachable("unreachable", true)]
#[case::oversize("oversize", true)]
#[case::malformed("malformed", true)]
#[case::refused("refused", true)]
#[case::unknown("not-focused", false)]
fn diag_line_schema_takes_the_focus_exit_details(#[case] detail: &str, #[case] valid: bool) {
    let validator = jsonschema::validator_for(&line_schema()).expect("valid schema");
    let exit = json!({
        "timestamp": "2026-11-24T03:12:07.412Z", "level": "ERROR", "target": "viola::run",
        "message": "process-exit", "event": "process-exit", "process": "cli",
        "instance": "child", "subject": "self", "exit_code": 1, "detail": detail, "duration_ms": 12
    });
    assert_eq!(validator.is_valid(&exit), valid, "{exit}");
}

/// A replayed snapshot's `state-recovered` line, with and without the scanned instance: `scanned`
/// is a `ViolaName` or absent, never a path or a literal null.
#[rstest]
#[case::without_scanned(None, true)]
#[case::scanned_a_name(Some(json!("builder")), true)]
#[case::scanned_a_path(Some(json!("/home/u/.viola/instances/builder")), false)]
#[case::scanned_no_name(Some(json!("Not-A-Name")), false)]
#[case::scanned_null(Some(Value::Null), false)]
fn diag_line_schema_takes_a_state_recovered_line_with_and_without_scanned(
    #[case] scanned: Option<Value>,
    #[case] valid: bool,
) {
    let validator = jsonschema::validator_for(&line_schema()).expect("valid schema");
    let mut line = json!({
        "timestamp": "2026-10-17T03:12:07.412Z", "level": "WARN", "target": "viola_state::replay",
        "message": "state-recovered", "event": "state-recovered", "process": "cli",
        "instance": "overseer", "detail": "snapshot-replayed", "file": "snapshot.json"
    });
    if let Some(scanned) = scanned {
        line["scanned"] = scanned;
    }
    assert_eq!(validator.is_valid(&line), valid, "{line}");
}

#[test]
fn diag_detail_schema_allows_content_fields_only_there() {
    let detail = json!({
        "timestamp": "2026-09-24T03:12:07.412Z", "level": "ERROR", "target": "viola::panic",
        "message": "panic", "event": "panic", "process": "run", "instance": "builder",
        "panic_location": "src/x.rs:3", "thread": "main", "panic_payload": "p", "backtrace": ["f"]
    });
    let detail_validator = jsonschema::validator_for(&detail_schema()).expect("valid schema");
    assert!(detail_validator.is_valid(&detail));
    let line_validator = jsonschema::validator_for(&line_schema()).expect("valid schema");
    assert!(!line_validator.is_valid(&detail));
    let mut no_instance = detail.clone();
    no_instance
        .as_object_mut()
        .expect("object")
        .remove("instance");
    assert!(!detail_validator.is_valid(&no_instance));
    let mut located_chain = detail;
    located_chain["event"] = json!("process-exit");
    located_chain["message"] = json!("process-exit");
    assert!(!detail_validator.is_valid(&located_chain));
}

fn run_lines(home: &Path, program: &str, config: Option<&str>) -> Vec<Value> {
    if let Some(config) = config {
        crate::support::home::private_dir(home, "home");
        std::fs::write(home.join("config.json"), config).expect("config");
    }
    // The receipt sits outside the home, which stays viola's to create.
    let receipts = tempfile::tempdir().expect("receipt dir");
    let receipt = receipts.path().join("r.ndjson");
    let mut cmd = support::tied::viola();
    cmd.arg("--home")
        .arg(home)
        .args(["run", "builder", "--", program])
        .env(
            support::home::USER_HOME_VAR,
            support::home::unmade_user_home(home),
        );
    if program == FAKE {
        cmd.arg("--receipt").arg(&receipt);
    }
    let mut piped = Piped::spawn(&mut cmd);
    // Ctrl-C only once the child's terminal is raw (its `start` receipt): sooner, it is swallowed.
    let watch = Watch::start("raw");
    let deadline = Instant::now() + WITHIN;
    loop {
        let exited = piped.exited();
        if exited {
            break;
        }
        let started = std::fs::read_to_string(&receipt)
            .unwrap_or_default()
            .contains("\"kind\":\"start\"");
        if started {
            piped.write(b"\x03");
            break;
        }
        watch.note(&format!("start receipt {started} exited {exited}"));
        watch.deadline_check(deadline, "the wrapped program never started");
        std::thread::yield_now();
    }
    let watch = Watch::start("exit");
    let deadline = Instant::now() + WITHIN;
    loop {
        let exited = piped.exited();
        if exited {
            break;
        }
        watch.note(&format!("exited {exited}"));
        watch.deadline_check(deadline, "viola never exited");
        std::thread::yield_now();
    }
    support::ndjson::read_lines(&home.join("diagnostics").join("run-builder.ndjson"))
}

#[rstest]
fn diag_lines_from_real_runs_validate(
    #[from(home)] fake: TestHome,
    #[from(home)] missing: TestHome,
    #[from(home)] config: TestHome,
) {
    let schema = line_schema();
    let absent = missing.scratch().join("no-such-program");
    let runs = [
        ("fake-agent", run_lines(fake.path(), FAKE, None)),
        (
            "missing-program",
            run_lines(missing.path(), absent.to_str().expect("utf-8"), None),
        ),
        (
            "malformed-config",
            run_lines(
                config.path(),
                FAKE,
                Some(r#"{"v":1,"diagnostics_level":"loud","x":1}"#),
            ),
        ),
    ];
    let mut seen = 0;
    for (label, lines) in &runs {
        assert!(!lines.is_empty(), "{label}: no lines");
        seen += lines.len();
        assert_eq!(violations(&schema, label, lines), Vec::<String>::new());
    }
    // Each run's four, two and five lines plus its version-probe start and exit and its
    // trust-record line, and each start's window read of its stand-in compositor, one
    // `hyprctl-probe` start and exit (the missing program fails at its spawn, after the read).
    assert_eq!(seen, 9 + 7 + 10);
}
