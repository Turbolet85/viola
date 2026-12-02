//! `--agent` on `viola run` and `viola open` (architecture §Standard Contracts, the launch line and
//! the instance snapshot's `launch` member): a word outside the closed set is clap's usage refusal
//! before any home is read or made, and a start given `--agent claude` records the kind as a start
//! naming no agent does.

#[allow(dead_code)]
mod support;

use rstest::rstest;
use serde_json::{Value, json};
use support::cli::viola;
use support::events::events;
use support::events::wait_events;
use support::home::{StampedHome, TestHome, Wrapper, snapshot_data, stamped_home};
use support::start::made_dir;

#[rstest]
fn run_and_open_refuse_an_agent_word_outside_the_set_before_any_home(
    #[values("run", "open")] verb: &str,
    #[values("agy", "bogus")] word: &str,
) {
    let tmp = TestHome::new();
    let home = tmp.path().to_path_buf();
    let ran = viola(
        &home,
        &[verb, "builder", "--agent", word, "--", "claude"],
        None,
        None,
    );
    assert_eq!(ran.code, Some(2), "{}", ran.stderr);
    assert_eq!(ran.stdout, "");
    assert!(
        ran.stderr.starts_with(&format!(
            "error: invalid value '{word}' for '--agent <AGENT>'"
        )),
        "{}",
        ran.stderr
    );
    assert!(!ran.stderr.contains("\"v\""), "{}", ran.stderr);
    assert!(!home.exists(), "the home was made");
}

/// The one `launch` line a start wrote, and its snapshot's `launch` member.
fn recorded(wrapper: &Wrapper) -> (Value, Value) {
    let dir = wrapper.instance_dir();
    let launches: Vec<Value> = events(&dir)
        .into_iter()
        .filter(|l| l["kind"] == "launch")
        .collect();
    assert_eq!(launches.len(), 1, "{launches:?}");
    let snapshot = snapshot_data(&dir).expect("the snapshot");
    (launches[0]["data"].clone(), snapshot["launch"].clone())
}

#[rstest]
fn run_given_agent_claude_records_claude_as_a_start_without_it_does(stamped_home: StampedHome) {
    let pair = ["--model", "haiku", "--effort", "low"];
    let given = Wrapper::boot_flagged(
        stamped_home,
        "builder",
        None,
        &[&pair[..], &["--agent", "claude"]].concat(),
        None,
        &[],
    );
    let want = json!({"model": "haiku", "effort": "low", "agent": "claude"});
    let (line, member) = recorded(&given);
    assert_eq!(line, want);
    assert_eq!(member, want);
    let (stopped, stamped) = given.stop_keep();
    assert_eq!(stopped.code(), Some(0));

    let without = Wrapper::boot_flagged(stamped, "tester", None, &pair, None, &[]);
    let (line, member) = recorded(&without);
    assert_eq!(line, want);
    assert_eq!(member, want);
    assert_eq!(without.stop().code(), Some(0));
}

/// An adopted start records its kind too: `viola adopt` starts claude alone.
#[rstest]
fn adopt_records_claude_as_its_kind(stamped_home: StampedHome) {
    let typed_in = made_dir(&stamped_home.home, "typed-in-builder");
    let args = [
        "11111111-2222-4333-8444-555555555555",
        "--name",
        "builder",
        "--model",
        "haiku",
        "--effort",
        "low",
    ];
    let wrapper = Wrapper::adopt(stamped_home, "builder", &typed_in, &args, &[]);
    wait_events(&wrapper.instance_dir(), "the session-start record", |l| {
        l.iter().any(|e| e["kind"] == "session-start")
    });
    let want = json!({"model": "haiku", "effort": "low", "agent": "claude"});
    let (line, member) = recorded(&wrapper);
    assert_eq!(line, want);
    assert_eq!(member, want);
    assert_eq!(wrapper.stop().code(), Some(0));
}

#[test]
fn run_given_agent_generic_starts_and_records_generic_without_pair() {
    let tmp = TestHome::new();
    let home = tmp.path();
    let receipt = tmp.scratch().join("generic.receipt.ndjson");
    let mut cmd = support::tied::viola();
    cmd.arg("--home")
        .arg(home)
        .args([
            "run",
            "worker",
            "--agent",
            "generic",
            "--",
            support::fake::FAKE,
            "--receipt",
        ])
        .arg(&receipt)
        .env(
            support::home::USER_HOME_VAR,
            support::home::unmade_user_home(home),
        );
    let mut piped = support::piped::Piped::spawn(&mut cmd);
    let instance_dir = home.join("instances").join("worker");
    wait_events(&instance_dir, "generic launch record", |lines| {
        lines.iter().any(|e| e["kind"] == "launch")
    });
    let launches: Vec<Value> = events(&instance_dir)
        .into_iter()
        .filter(|l| l["kind"] == "launch")
        .collect();
    assert_eq!(launches.len(), 1, "{launches:?}");
    let want = json!({"agent": "generic"});
    assert_eq!(launches[0]["data"], want);
    let snapshot = snapshot_data(&instance_dir).expect("the snapshot");
    assert_eq!(snapshot["launch"], want);

    let deadline = std::time::Instant::now() + support::watch::WITHIN;
    while !std::fs::read_to_string(&receipt)
        .unwrap_or_default()
        .contains("\"kind\":\"start\"")
    {
        assert!(std::time::Instant::now() < deadline, "worker never started");
        std::thread::yield_now();
    }
    piped.write(b"\x03");
    assert_eq!(piped.wait().code(), Some(0));
}
