//! The agent seam: outside the Claude adapter crate and the test-only rig, only the files of one
//! named list name that crate — the Claude host half, and the session paths the second part of the
//! seam still owes. A new namer reads red, and so does a stale entry. The MCP server takes the
//! agent contract, never the Claude adapter.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Every file outside `crates/viola-agent-claude/` and `crates/viola-e2e/` that names the Claude
/// adapter crate. An entry ending in `/` names every file under that directory.
const CLAUDE_ADAPTER_NAMERS: [&str; 21] = [
    // The Claude host half: the one adapter handle, verify, the version gate, the trust record,
    // the marketplace, the fake agent and the tracing target.
    "src/agent.rs",
    "src/cmd/verify.rs",
    "src/cmd/verify/",
    "src/run/version_gate.rs",
    "src/run/auto_verify.rs",
    "src/trust_record.rs",
    "src/cmd/plugin.rs",
    "src/bin/viola-fake-agent.rs",
    "src/bin/viola-fake-agent/",
    "src/obs.rs",
    // Owed by the seam's second part: hook parsing, readiness, send confirmation and the
    // live-session listing.
    "src/cmd/hook.rs",
    "src/run/dialog.rs",
    "src/run/gate.rs",
    "src/run/send.rs",
    "src/run/send/slot.rs",
    "src/run/send/classify.rs",
    "src/run/send/echo.rs",
    "src/run/send/test_support.rs",
    "src/cmd/run.rs",
    "src/cmd/list.rs",
    "src/run/agents.rs",
];

const EXCLUDED_CRATES: [&str; 2] = ["crates/viola-agent-claude", "crates/viola-e2e"];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("a walked dir") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            rs_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn relative(path: &Path) -> String {
    path.strip_prefix(root())
        .expect("under the root")
        .to_string_lossy()
        .replace('\\', "/")
}

/// The walked `.rs` files and manifests, each as a root-relative path.
fn walked() -> (Vec<String>, Vec<String>) {
    let mut sources = Vec::new();
    rs_files(&root().join("src"), &mut sources);
    let mut manifests = Vec::new();
    for entry in fs::read_dir(root().join("crates")).expect("crates/") {
        let krate = entry.expect("an entry").path();
        if EXCLUDED_CRATES.iter().any(|x| krate == root().join(x)) {
            continue;
        }
        if krate.join("src").is_dir() {
            rs_files(&krate.join("src"), &mut sources);
        }
        if krate.join("Cargo.toml").is_file() {
            manifests.push(krate.join("Cargo.toml"));
        }
    }
    (
        sources.iter().map(|p| relative(p)).collect(),
        manifests.iter().map(|p| relative(p)).collect(),
    )
}

fn names_the_adapter(rel: &str) -> bool {
    let text = fs::read_to_string(root().join(rel)).expect("a walked file");
    text.contains("viola_agent_claude") || text.contains("viola-agent-claude")
}

fn covers(entry: &str, rel: &str) -> bool {
    if entry.ends_with('/') {
        rel.starts_with(entry)
    } else {
        rel == entry
    }
}

#[test]
fn only_the_named_files_name_the_claude_adapter() {
    let (sources, manifests) = walked();
    assert!(
        sources.len() >= 100,
        "the walk read {} .rs files",
        sources.len()
    );
    let namers: BTreeSet<String> = sources
        .iter()
        .chain(&manifests)
        .filter(|rel| names_the_adapter(rel))
        .cloned()
        .collect();
    let unlisted: Vec<&String> = namers
        .iter()
        .filter(|rel| !CLAUDE_ADAPTER_NAMERS.iter().any(|e| covers(e, rel)))
        .collect();
    let stale: Vec<&str> = CLAUDE_ADAPTER_NAMERS
        .iter()
        .copied()
        .filter(|e| !namers.iter().any(|rel| covers(e, rel)))
        .collect();
    assert!(unlisted.is_empty(), "unlisted namers: {unlisted:?}");
    assert!(stale.is_empty(), "stale entries: {stale:?}");
}

#[test]
fn the_mcp_server_depends_on_the_contract_not_the_claude_adapter() {
    let manifest =
        fs::read_to_string(root().join("crates/viola-mcp/Cargo.toml")).expect("the MCP manifest");
    assert!(manifest.contains("viola-agent = "), "{manifest}");
    assert!(!manifest.contains("viola-agent-claude"), "{manifest}");
}
