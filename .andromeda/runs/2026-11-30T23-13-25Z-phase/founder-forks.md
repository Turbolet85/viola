# Founder forks — 2026-11-30-agent-adapter-seam (written 2026-11-30T23:50:36Z, P3)

The operator is AWAY (inputs#I1): no dialog was raised. Each fork below is his; its most reversible arm is taken
meanwhile and marked PROVISIONAL until his own word. The recommendation is marked.

## OF-1 — How v3-01's acceptance reads «no crate outside the adapters names a Claude behaviour» (a capability's wording)

v3-01's acceptance: «Every agent-specific decision a wrapped session makes is reached through the one adapter seam: no
crate outside the adapters names a Claude behaviour, the MCP server included, and the Claude adapter alone answers for
claude sessions.» The root bin holds a Claude host half that does file and process I/O and so cannot live in the pure
adapter crate (`decision/agent-claude-pure`): `viola verify` and its ledger probes (`src/cmd/verify.rs`,
`src/cmd/verify/`, 3415 lines), the version gate and auto-verify (`src/run/version_gate.rs`, `src/run/auto_verify.rs`),
the trust record (`src/trust_record.rs`), the plugin marketplace (`src/cmd/plugin.rs`), the test-only fake agent and the
tracing target list.

1. **(Recommended) PROVISIONAL — the session path through the seam, the Claude host half a closed, named list.** Every
   verb and wrapper path a session takes (run, open, focus, revive, adopt, up, switch, list, send, answer, hook, the
   console, MCP) reaches agent behaviour only through the contract; `viola_agent_claude` is named in the root bin only by
   the adapter module and the named Claude host half above, and `viola-mcp` no longer depends on it. Proved by a census
   test over the source tree. Price: the cap's sentence gains its named exception at the claim; nothing built is lost if
   he rules otherwise. Why it wins: buildable now without breaking `decision/agent-claude-pure`, and it is exactly the
   reading the directive's item 3 asked research to draw.
2. **Strict — no root-bin file names `viola_agent_claude` but the adapter module.** The Claude host half moves into a
   second Claude crate that does I/O (a `viola-agent-claude-host`, taking `viola-state` and `viola-pty`), or into the
   pure crate against `decision/agent-claude-pure`. Price: about 5 300 more lines moved (`wc -l`: verify.rs 1134 +
   verify/ 2281 + version_gate.rs 633 + auto_verify.rs 491 + trust_record.rs 743), a
   second new crate under the sync list and the deny rules, and a founder-verified decision reopened; well past one
   window.
3. **Reword v3-01** to name the session path alone (the route's text changed, no exception list). Price: a capability's
   wording changed at take-up, which the route owns.

## OF-2 — Split the chunk (a split and a route placement)

Measured: 40 importing files outside the crate (graph surface query, `src/cmd/verify*` and `viola-e2e` aside), 32 to
modify and 3 to create (research §Files to modify, `gate.py scope --lists-only`: parsed 35). Two halves differ in depth:
- **Part 1 — the contract, the start side and MCP:** the new contract crate, the Claude adapter implementing it, the
  root bin's adapter module, and the program, program resolution, strip, launch arguments, plugin, resume arguments and
  session id, live-session listing, answer vocabulary and typed text rewired in 20 files, about 8 200 lines (`src/run/mod.rs`,
  `launch.rs`, `agents.rs`, `switch.rs`, `window.rs`, `src/cmd/run.rs`, `revive.rs`, `adopt.rs`, `up.rs`, `list.rs`,
  `answer.rs`, `send.rs`, `open.rs`, `focus.rs`, `src/console/action.rs`, `src/main.rs`, the two `viola-mcp` files,
  the adapter crate's `lib.rs` / `dialog.rs`); mostly import and call-site swaps.
- **Part 2 — hook parsing, readiness and send confirmation:** `src/cmd/hook.rs` (1821 lines, 227 references to the
  adapter), `src/run/dialog.rs` (1679), `src/run/gate.rs` (735), `src/run/send.rs` (1100) and `src/run/send/slot.rs`,
  `classify.rs`, `echo.rs` (1735): 7 files, about 7 100 lines, the hook and dialog dispatch on Claude's nine event
  names re-routed through the contract.

1. **(Recommended) PROVISIONAL — split: this chunk plans Part 1 alone; Part 2 becomes a new working-route entry placed
   right after this one, «Hook parsing and readiness behind the seam», which carries v3-01's claim.** Price: one more
   entry in Epoch 1; v3-01 is claimed by Part 2, not here; Part 1 claims nothing. Why it wins: each part fits one
   implement window with a cold first build of every profile (inputs#I1: `target/` holds only `live-rig/`), and the
   whole existing suite gates each part.
2. **One chunk, both parts.** Price: about 15 300 lines of touched files in one implement window with a cold build; a
   stop mid-way leaves the seam half-built on the branch.
3. **Split at another line** (for example the MCP decoupling alone first). Price: a third entry; MCP's change is small
   and rides Part 1 at no cost.

## OF-3 — Where the contract lives, against `decision/second-agent-sibling-crate` (a standing row against his newer words)

Written at P5, 2026-12-01T00:02:48Z (relay-1.md). The architecture master holds `decision/second-agent-sibling-crate`:
«A second driven agent arrives as a sibling viola-agent crate, at which point the adapter trait is extracted into
viola-core.» His intent's Scope names the seam `viola-agent` («Extracting an AgentAdapter seam (viola-agent)»), and the
route line he approved on 2026-11-30 reads «new crates under deny, tokio ban, sync list»; the row is older than both.

1. **viola-core** — follow the row: no new crate, no sync-list line, no deny-sync run, no fake-agent feature; viola-mcp
   already depends on core. Price: viola-core gains serde_json and veil as normal deps and its charter widens; the row
   stands unamended and `viola-agent` stays free for a second agent's crate; the plan's steps 1-3 and 11 and about eight
   gate entries rewritten.
2. **PROVISIONAL (the overseer's delegate answer) — keep the new crate `viola-agent`.** Price: the row is contradicted
   twice (the trait's home and the crate name); its amendment is PROPOSED at the wrap for his own word and not made on
   the delegate's; until then it stands with the contradiction named. Kept cheap to undo: the trait and the neutral
   types sit in ONE module tree of `viola-agent` with no dependency viola-core could not take, so a move into viola-core
   is a path change.
3. **The trait in viola-core, the serde-bearing types in a new crate under another name.** Price: two homes for one
   contract, a new crate and a core change at once; the most churn.

## Answers

- OF-1, OF-2: PROVISIONAL as written, on the overseer's relay (inputs#I2); the operator's own word owed.
- OF-3: arm 2, PROVISIONAL, delegate viola-overseer 2026-12-01T00:02:48Z (relay-1.md); the operator's own word owed.

(the operator's word is appended here, snapped and cited where the dialog's answer would have stood)
