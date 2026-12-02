# Session Learnings

_This file is curated by `/wrap-session`. Learnings captured here are too detailed or specific for AGENTS.md but worth preserving as reference material for future sessions._

_Entries are added in reverse chronological order (newest first). Each entry has an ISO date, short title, and body._

_This file is entirely wrap-session's territory. `/setup-project` creates it if missing but NEVER regenerates it. Manual edits are preserved across all Andromeda skill runs._

---

## 2026-12-01 — A list a plan derives from a pattern is checked against that pattern's printed hits
At «Agent selection and kind» the plan fixed eleven expectations (E1–E11) «derived by» one `command grep` and said
«every hit read», yet `tests/cli_instance_state.rs:66` was a hit of that very pattern and missing from the list. The
integration layer read `path1_start_writes_state_before_the_spawn` red. The edit then needed a stop for a word (E12),
and the preservation guard built on the same five-file list went red by the plan's own wording. Before a list fixed
from a pattern binds a stop rule or a guard, re-run the pattern and match its printed output line by line against the
list. Every hit is either in the list or named with why it is left out. A count is never taken alone.

---

## 2026-12-01 — In a pure move a plan signature that would change behaviour is widened, never narrowed
A chunk planned as a pure move (no assertion edited, a test that cannot pass unchanged stops the run) can meet a
planned contract signature that cannot carry today's behaviour: at «Hook parsing and readiness behind the seam» a
`local_command` returning one optional post-condition would have lost the split between an unlisted text and a
listed command with none, and a dialog tool named by its name alone would have dropped the kind re-check. The move
outranks the signature's letter: the signature is widened to carry the behaviour (a nested option, a name-and-kind
struct), recorded as a deviation with its reason, and the plan's own claim is listed as disproved for the wrap.
Narrowing the code to the plan's letter would have changed behaviour under a green suite only where no case pins it.

---

## 2026-11-30 — A frame-verb count in the masters names one of two sets
The masters count «the frame verbs» over two different sets. The verbs that reach the endpoint connect (the
socket-directory and server-verify refusals) are nine with `switch`; the frame verbs refused by the instance
strict-modes check are seven (`send`, `wait`, `last`, `answer`, `pause`, `release`, `switch`), beside `link`,
`unlink` and `focus`, which that check also refuses. A sweep pattern on «frame verbs» lists both kinds of row at once,
so a moved count is read against its own call — the connect for the first set, the strict-modes check for the second —
before a row is called stale or true. Measured at the «Version done-check» wrap: the strict-modes rows still counting
six and the instance-check lists still lacking `switch` and `focus` were found this way, and carried to viola-0.3.0.

---

## 2026-11-30 — A push entry fired with `--run-dir` into a committed run dir reads its own trail as a dirty tree
An operator pass's push entry (`git diff --quiet && git diff --cached --quiet && git push`) fired through `gate.py run
--operator N --run-dir {run_dir}` read red with nothing of the chunk's dirty: the gate tool writes the call's open
record into `{run_dir}/gate-{marker}.json` just before the entry fires, and that run dir was already tracked by the
pre-CI commit, so the entry's own `git diff --quiet` read the tool's write. The gated pass of «The fleet on the
founder's host» (2026-11-30) took the overseer's form: the UNPUSHED pre-CI commit amended to carry the dirtied files,
then the push and the `ci.py conclusion` read fired without `--run-dir`, their logs kept under the gate's tmp dir and
recorded in the pass's evidence. Applies to every operator pass whose push entry asserts a clean tree.

---

## 2026-11-30 — A matrix acceptance that names test cases goes stale when a later chunk renames one
A gated record's ledger acceptance is written at its phase and verified only at its gated wrap, which can come several
chunks later: v2-12's acceptance named `up_leaves_out_an_instance_ended_on_purpose_or_this_boot`, renamed meanwhile by
`2026-11-29-up-after-a-graceful-shutdown`, and a rehearsal count (`placed=2/2`) and an evidence file name another
later chunk moved. Read each case, count and file an acceptance names in the tree before writing it into a ref, and
correct the acceptance by a premise-correction refine at the wrap, old beside new; the gated implement's ref was first
written with the stale name and had to be re-written.

---

## 2026-11-28 — A fail side on a heartbeat-liveness board must remove a restored instance, never count not-live items
On a board where liveness is read from a heartbeat, a remove-one control written as «one wrapper fewer ended» measures
nothing: the wrapper left running stays live, so the reading still counts it. And a board that omits gone instances
cannot show an instance that was never restored by counting its not-live items: the instance is absent from the board,
not stale on it. A fail side of such a reading leaves a restored instance out of the restore (its heartbeat not set
before the boot) and reads the home's instance names against the board's live names (chunk
2026-11-28-the-fleet-on-the-founder-s-host, the R4b rehearsal: both plan forms read green, only an unrestored parent
read red).

---

## 2026-11-28 — A whitespace-free comparison of moved Rust still differs by the commas rustfmt drops
A pure-move check that compares a moved body with its old text after removing all whitespace still reads a
difference when the move dedented the code: `cargo fmt` lets a wrapped list fit one line and drops its trailing
comma. Name a second rule beside the measure — also drop a comma before `)`, `]` or `}` — apply it only where the
first rule reads a difference, and mark each item it settles, so the record's count states which rule each match
stands on (chunk 2026-11-27-epoch-5-cleanup-2, 3 of 159 items).

---

## 2026-11-28 — A move into a sibling module tree needs every module on the path opened
Widening a moved item's type to `pub(crate)` does not let a sibling module tree name it while a parent module on the
path stays private: `crate::cmd::run::WindowAsk` stayed unnameable from `crate::run::window` until `cmd`'s own
`mod run;` became `pub(crate) mod run;`. Before planning a cross-tree move, read the visibility of each module on the
path, not the item alone (chunk 2026-11-27-epoch-5-cleanup-2, plan step 7).

---

## 2026-11-27 — A pump case that asserts a skipped drain consumes the output end first
In `viola-pty`'s pump tests, a case that asserts the exit-path drain was skipped (the pump returns at once because
the host output already ended) kills its mutant only when the run loop has consumed the output-ended message before
the child exits. If the message is still queued at the exit, the exit-path drain reads it and returns at once too,
so the mutant passes. The case's child therefore exits only on its third look after the test's flag, and the test
sets that flag only after the reader has ended (`pump_returns_at_once_when_the_output_ended_before_the_exit`,
chunk 2026-11-27-epoch-5-cleanup, its control held).

---

## 2026-11-25 — Architecture holds verify's process-exit codes twice under one boundary name
The architecture master keeps two families of `viola verify`'s process-exit codes, `contract/verify-process-exit/*`
(Conventions) and `contract/verify-exit-detail/*` (Occupied Resources), both with the boundary «viola verify
process-exit detail». `rec.py rows-land` reads a contract's name as boundary plus item, so a new code added to one
family stands as already landed for the other: a sibling lands once, and the second family stays one row short.
A wrap that grows verify's code set adds it to `verify-process-exit` alone; folding the two families into one is
a master edit of its own, never a side effect of a chunk's add.

---

## 2026-11-22 — An evidence script finds the repository from its own location
A script a chunk keeps among its evidence (a measuring harness, a probe) names the repository by a path it computes from its own file's location, never by an absolute path written into it. The hygiene read refuses a host path in an evidence file, and `gate.py respell` rewrites only a path spelled as git spells the root, so an absolute repository path written by hand halts the land until the line is rewritten by hand on the operator's word.

---

## 2026-11-21 — A leaf names a time bound by its constant, never its figure
A rule file or a docs leaf that states one of viola's compiled bounds names the constant (`WAIT_CAP`,
`MCP_CALL_DEADLINE`, `GATE_MAX_WAIT`), never its value: the code holds the figure, no master row restates it, and a
figure copied into a leaf goes stale silently the day the constant moves. A comparer's or curator's draft that
carries the number is corrected to the name before it lands. The same holds for a reading of the claude CLI's
own bounds (its MCP tool-call limits): a leaf says it is a per-version reading of the bundle's strings and gives
no number.

---

## 2026-11-20 — Clippy 1.98 refuses a filtered last or next_back on a slice iterator
Under the pinned toolchain the lint gate (`-D warnings`) refuses `.filter(..).last()` as `double_ended_iterator_last`, and its first rewrite `.filter(..).next_back()` as `filter_next`. Write `.rfind(..)` from the start: it is the form both lints accept, and it reads the same.

---

## 2026-11-16 — Shape a live probe of a transient CLI screen before its starts are counted
A live probe that waits for a screen the CLI shows only for a moment (the forced session-feedback survey on 2.1.325)
spends capped starts on its own shape unless three things are known first: what makes the screen appear and when, what
closes it, and who holds the wheel at the moment the key lands. Here half the founder's cap went that way. One start
looked only after `turn-ended`, by which time the survey had come and gone. A driver send typing over the input box
closed the survey within about half a second. A turn started from the child's argument was filed as the human's, so the
wheel was the human's before any key. Read those three from the CLI bundle and the wrapper's code, and rehearse the
order against the fake agent, before the first counted start; a start then measures the product, not the rig.

---

## 2026-11-15 — A «no product source changed» probe counts non-test hunks, not files
A plan's gate that proves a test-only chunk by listing changed files under `src/` and `crates/*/src/` reads a
`#[cfg(test)]` edit inside a product file as a product change, so a test-only fix that must touch an inline test
module reads red on the probe's wording, not on the work. Write such a probe over the diff's hunks: a hunk counts
only when it falls outside every `#[cfg(test)]` module of its file, and its control plants one non-test line to
show it fires (both directions read before it is trusted).

---

## 2026-11-15 — Check a Python script's syntax with `ast.parse`, never `py_compile`, inside a run or work dir
`python3 -m py_compile` writes a `__pycache__/` beside the script it checks. Inside a chunk's work dir or a run dir,
the run-dir hygiene read refuses that bytecode, and a recursive `rm` to clear it is denied by the permission layer.
`python3 -c "import ast,sys; ast.parse(open(sys.argv[1]).read())" {script}` checks the same syntax and writes nothing.

---

## 2026-11-13 — A remove-the-guard control can go red without running the guard's own case
A `gate.py control` fires its whole `[[gate]]` entry with the guard removed, and nextest's default fail-fast ends that
firing at its first red. So an older case touching the same code can carry the red while the guard's own new case is
never run, and the control still reads `holds`. Before a control counts as witnessing a new case, read the removed
firing's log for that case's own FAIL line. Where it is absent, give that case a control of its own whose entry
selects it alone. This extends testing.md's remove-the-guard entry (2026-09-25), which stands at its size cap.
Extended 2026-11-16: the entry's whole set must also END with the guard removed — an older test whose waiter runs
inside `std::thread::scope` with no deadline of its own hangs after it panics (the scope joins that waiter), so a
control on a whole-module entry reads `timeout` however every guard case fails; fire the control on an entry filtered
to the guard's own cases, and give it `--timeout`, whose default bound waits out each hanging firing.

---

## 2026-11-06 — A live round on this host cannot raise a permission dialog from a shell command
The Linux dev host's Claude Code user settings allow `Bash(*)`, so a shell command in a live session never draws a
PermissionRequest: a live plan step that needs viola's dialog path to hold a permission dialog gets none. At chunk
2026-11-06-version-done-check the live hold was driven through a question dialog instead, on the overseer's technical
answer. A live plan that needs a dialog reads the host's permission settings first and plans the dialog kind they
leave reachable.

---

## 2026-11-06 — End a retirement cascade with a bare-token census over every master

A cascade sweep keyed on a retired mechanism's names (its symbols, files, jobs and closed words) misses the qualifier forms that
carried it: «per-OS `perf` job», «the per-OS floors», `[.exe]`, a present-tense reason clause («because … on Windows»). At the
Linux-only wrap (chunk 2026-11-05-linux-only-code-and-ci) 551 patterns left 19 stale sites in 17 facts and 8 leaf lines that a
second pass found: one `rec.py find --regex '\b(Windows|macOS|windows|macos)\b'` per master (116 hits over 61 facts) plus
`--text 'per-OS'`, each hit read at its fact and ruled history, a different subject or stale. Run that census after the
leaves and before the entries close; a hit kept needs its one-word reason in the dispositions.

---

## 2026-10-31 — A count sweep misses a count written in words with a noun phrase after it
A pattern shaped `(24|twenty-four) (binaries|rows)` reads the number only when the noun comes straight after it. A key file stated the `ci` kill line's count as "the twenty-four verify-driven binaries", so the sweep's zero read as "no master states this count" and the report said so. The doc agent's own read caught it. For a count that moves, sweep the number's digit and word forms alone, then disposition the rows, or sweep the name list the count is taken over: a new member's neighbours in the list find every copy.

---

## 2026-10-31 — Sweep hazards over viola's error names
A sweep for the MCP exit on a stdin cut cannot key on `exit 11` alone: that token also reads `budget-paused`'s exit 11, so
key it on `ServeError::Initialize` and `initialize`. A sweep for the enum folded into `AgentError` cannot key on a bare
`Refusal`: that token also reads `RefusalReason` and the private enum in `src/cmd/revive.rs`, so key it on the backticked
name and its variants.

---

## 2026-10-27 — Comparing two builds by section: three tool traps
A section-by-section comparison of two ELF builds reads equal where it measured nothing unless each section is read from
the file itself. `objcopy -O binary --only-section=<name>` writes loaded sections only, so `.comment`, `.symtab`,
`.shstrtab` and `.strtab` come out empty and hash equal whatever they hold; `objcopy --dump-section` refuses `.symtab`;
and a bare `true` in a script is the shell builtin, so a "compare against another program" control that names it
compares no file. Read every section at the offset and size `readelf -S -W` prints (NOBITS by its size), cross-check one
loaded section against `objcopy`, and give a control program by its absolute path. A file-level hash difference alone
never says which sections differ (verification-harness.md 2026-10-09).

---

## 2026-10-26 — A plan's count is re-measured at the wrap, never copied
A count a plan states for the wrap to write (a list of callers, readers or sites) was taken at the plan's own tree; the implement run that follows can move it (here two read sites merged into one, so the plan's «four» read three at the wrap). Before the report or an amendment states such a count, re-run the rule that produced it against the wrap's tree and write the measured number with that rule beside it.

---

## 2026-10-26 — A wrap direction names the decision, never who ruled it
A Validate `· as:` direction is the one text the orchestrator authors for an apply writer, and the writer copies its wording into the body. A direction phrased «write it as his ruling» put «the founder's ruling» / «founder-ratified» into four master lines, which the classify read-back then refused as provenance (writing rule 7). Word a direction as the body must read — the decision alone — and leave the authority to the sidecar entry, whose writer reads the disposition lines.

---

## 2026-10-26 — A sidecar entry payload lands through `rec.py amend`, never appended to a file
The entry writers' `{doc}-entries.md` is a payload of `@amendment` records, and `rec.py amend --root . --doc {doc} --file {run_dir}/{doc}-entries.md` (`--dry-run` first) lands it as rows after the sidecar's last, the store placing each entry and its separation itself; nothing is appended to a sidecar file by hand or by script. [corrected 2026-11-04: the records DB's S5 retired `splice.py append` and `--blank-before` — the installed `splice.py` has `summary` · `index` · `delete` · `section` only — and the wrap of 2026-11-04-linux-and-macos-parity landed its 19 entries through `rec.py amend`, each read back by its id.]

---

## 2026-10-26 — A windows-sys item needs every feature its signature's types need
**Retired 2026-11-08** (census C-596 of doc:viola-0.2.0/census): no Windows or macOS target — Linux only since chunk 2026-11-05-linux-only-code-and-ci, the code recoverable at the tag `multi-os-final`; this entry is history, not a step.
windows-sys gates each function on the feature of every type in its signature, not only on its own module's feature.
`NtQueryInformationFile` lives in `Wdk::Storage::FileSystem`, yet it is behind `Win32_System_IO` too, because it takes an
`IO_STATUS_BLOCK`. A feature can also reach the Windows graph by unification from another crate (mio, interprocess,
socket2), so code naming the item compiles without the feature being declared, and stops compiling the day that crate
drops it. When a manifest entry pulls a windows-sys item in, read the item's `#[cfg(feature = …)]` gates in the
pinned crate's source and declare every one of them, even when the Windows-target clippy is already green.

---

## 2026-10-20 — A founder-batch directive carries the last batch's body form and line numbers
The overseer's directive for the Epoch 5 batch asked each master body to keep its provisional record "with `superseded 2026-10-20`". That is the idiom of the Epoch 4 batch, written before `classify.py` existed. Today the form fails the check's provenance arm on every line it touches (138 rows over 8 files), because writing rule 7 keeps who ruled, a date and a superseded value out of the body. The letter wins, as the operator ruled at the wrap: the body drops the mark and states the current truth, and the sidecar entry carries the ratification and names each earlier entry whose provisional record it supersedes. That entry has no `Supersedes` field, so nothing is pruned. The same directive cited sites by the line numbers of the Epoch 4 batch's record (its line number for architecture §Occupied Resources read an empty line). Before writing a batch, run `classify.py check --mode standing` on one edited master. Locate every site by its content, never by a directive's line number.

---

## 2026-10-20 — A live round's census entry sits right after its own leg
`gate.py run --live-legs --entry N` fires the `round` entries since the previous `live` leg, then leg N. A round
step placed after leg N therefore fires only together with the NEXT leg. When that next leg is a fork option the
operator does not take (an option-2 verify under option 1), the census after leg N is unreachable through the tool,
and its loop has to be run by hand and recorded. Author a census directly after the leg it watches, ahead of any leg
a fork may skip, or give a fork-conditional leg its own trailing census.

---

## 2026-10-20 — A site-sweep pattern on `stamped` reads identifiers, not claims
In this repository's masters the token `stamped` also stands inside `stamped_home`, `StampedHome`, `unstamped`,
`--unstamped`, `read_budget_stamped` and the word "timestamped". A pattern that keys a moved stamp fact on `stamped`
returns rows that are almost all true claims sharing the token (77 of 80 master rows at one wrap). It still misses
the restatements that say the fact another way ("`2.1.287` alone today", "under `2.1.287` only", "`2.1.287`'s six"),
which detectors then caught. Key such a pattern on the version-set wording itself (`alone today`, `only`, the version
literals) and read the identifier rows as one class.

---

## 2026-10-19 — Claude Code 2.1.287's folder-trust dialog: the default pointer sits one row above the trust row
On 2.1.287 the folder-trust dialog opens with its selection pointer `❯` one row above `Yes, I trust this folder`, so a
single Enter declines; one down arrow, then Enter on a re-read screen showing the pointer on the trust row, accepts it,
and the CLI then writes the folder's trust entry in `~/.claude.json` itself. A rig that types these keys reads its own
pty's screen before each key (security-plan §Data Protection holds the rule, the rig place and the residual).
Extended 2026-11-15: on 2.1.325 the options are unnumbered and the pointer opens on the non-trust row, and a cwd whose
`projects["<abs cwd>"].hasTrustDialogAccepted` reads `true` in `~/.claude.json` raises no trust dialog at all, so a
start there takes no key before the input box.

---

## 2026-10-19 — A live start cap is the current chunk's own word, never a carried figure
The founder sets the live `claude` start cap per chunk, as his answer to that chunk's P4 fork, recorded in its
`inputs/`. Read the cap there before naming it; a figure carried in the handoff or from the previous chunk's round is
not this chunk's (a session dashboard once named the previous chunk's cap, four times this chunk's, and the operator
corrected it before any start). Extended 2026-11-13: a print-and-exit read of the binary (`claude --version`,
`claude --help`) is no live start and counts against no live-start cap — the founder's own word («Не считается»,
2026-11-13) — so a version read by path before a first start and a version read through `mise ls claude` both stand.

---

## 2026-10-17 — Where Claude Code logs a plugin MCP server
Claude Code writes one log per MCP server it starts at
`~/.cache/claude-cli-nodejs/<the session's cwd, every / as ->/mcp-logs-plugin-<plugin>-<server>/<timestamp>.jsonl`: the
connect, the negotiated protocol version and every `tools/list` failure with its reason. When a wrapped session shows
none of viola's tools, read that file first — one read named the missing `ttlMs` / `cacheScope` cause that 23 green
gates and a green CI (whose rmcp client accepts the same result) could not see.

---

## 2026-10-17 — An absence check over `cargo tree -i` reads the printed line, never the exit
`cargo tree -i <crate>` exits 101 "did not match any packages" while the crate is absent from `Cargo.lock`, and exits 0
"nothing to print" once another workspace member pulls it into the lock. A script that proves a crate is absent from one
package's graph therefore tests for the printed `<crate> v` line and takes both absent forms, never the exit code alone —
a reading measured before the lock changed goes stale the moment a sibling adds the dependency.

---

## 2026-10-17 — A capture-then-write file is not a capture until its bytes land
`viola verify`'s capture arm claims a capture's name with an empty file and renames the written bytes over it after a
`sync_all`. A waiter that tests for the NAME reads the empty claim on a slow disk and settles early — on CI this read an
empty SessionStart capture, so `resume-session` failed and `stamped_home` cases went red, while the tmpfs-backed dev host
(a sync costs nothing) never opened the window. A waiter over such a writer tests for content (a non-empty file), never
for the name; a window the host cannot open is forced at the decision (plant the empty claim in a unit case), never sampled.

---

## 2026-10-16 — A moved relied-row count stales the masters' quoted summary literals too
When the ledger's relied set grows, every `stamped <ver>  N pass  M fail` literal a master quotes from a test moves with
it, not only the stated counts (`22 / 19`, `[22/22]`): a dialog-less or framing-less run gains the new row as a pass.
A wrap's site sweep for a relied-count move adds those summary literals to its patterns, and their new values are read
from the test file the chunk changed, never computed by hand.

---

## 2026-10-16 — A removal sweep over the masters keys on the retired compound, never the bare word
The bare word `npm` also reaches the product's npm-shim → `claude.exe` resolution text (twelve master rows at the
browser-leg wrap), and `liveness` reaches `viola list`'s own `liveness` field, a different contract. A sweep for the
browser leg's npm or the obs vocabulary's `liveness-changed` therefore keys on `npm ci|npm-audit|npm-advisories|package-lock`
and `liveness-changed|$defs.liveness`; a bare-word pattern lists true claims beside the retired ones, and a hit is
dispositioned by what it asserts, never by the token it carries.

---

## 2026-10-14 — A sweep pattern file refuses an escaped apostrophe and a late inline flag
The wrap's site-sweep and cascade pattern files are TOML. A pattern goes in a literal string (`'…'`), and a TOML
literal string has no escapes at all: a doubled apostrophe (`''`) ends the string and the file does not parse. A
regex that holds an apostrophe goes in a triple-quoted literal (`'''…'''`). The regexes are compiled by Python's `re`,
which refuses a global inline flag such as `(?i)` anywhere but at the very start of the expression; one flag after
the first alternative fails the compile. Open the expression with the flag, or spell both cases (`[Ff]our`) in the
alternative that needs them. The sweep tool names the pattern and the position on either refusal, so read its one line
before re-firing.

---

## 2026-10-13 — A sweep for a ruling's marks keys on every wording the marks use
A sweep that looks for the places a batch of rulings must rewrite finds only the wordings its patterns name, and the masters word one class of mark several ways. At the Epoch 4 boundary the marks of the founder's batch read "the operator's word", "the operator's answer", "not ruled", "not worded by the founder", "his wording is owed", "not ratified" and "accepted by the operator". None of them reads "PROVISIONAL", which hits only two deadline constants, so a sweep on that token reads every real mark as absent. A pattern for "the operator's word" missed four sites worded "accepted by the operator". A pattern for "confirmed the card" missed a third sidecar site worded "confirmed the one card", and sidecars lie outside `cascade.py sweep` anyway. Before a site table is written, read a handful of known marks and take each wording they use into the pattern set. Read sidecar sites with their own command.

---

## 2026-10-10 — An acceptance sentence of the form "X nowhere else in product code" is checked over the tree
A plan's acceptance criterion that says a literal or a definition lives in one place "and nowhere else in product code" is a claim about the whole tree. A chunk's diff can add no second site and the sentence can still be false, because a site that predates the chunk, or one under the plan's own preservation guard, already holds it. Assert such a sentence with a search over the product tree when the plan is written and again when the report is authored. When a site the chunk may not touch already holds the literal, write the criterion as what the chunk adds ("this chunk adds no second product site") and carry the old site to its owner on the route.

---

## 2026-10-08 — A master names a planted literal by its home, never as `path:N`
A probe script may plant a real path and line as a synthetic case (the G2 probe plants a panic at a line of a real source file). Written into a spec master as `path:N`, that literal has the shape of a citation of the tree: the wrap's citation sweep follows it as the code moves and would re-point it, so the master would then misstate what the probe plants. The operator ruled at the first sweep: such a case is named by the script that holds it ("a panic located in another file, at the line the script plants"), and the ground truth stays in the script. The same holds for any literal a test or probe plants: cite its home, not a line of the tree.

---

## 2026-10-08 — The CLI's `plansDirectory` did not move a live session's plan file
A live `claude` 2.1.287 session started by `viola run` with `--settings` carrying `plansDirectory` (a 0700 directory beside the test home, behind the `target/e2e-home` link) wrote its plan file to the CLI's default plans directory in the user's home; the named directory stayed empty. Why the key was not honoured is not measured (hypothesis: the CLI wants the directory inside the session's working directory, as `viola verify`'s Run D has it). Until it is measured, a live session that enters plan mode leaves one CLI-written plan file in the user's home: count it among the session's residue, and do not write "nothing lands under the user's CLI directory" for such a run. viola itself writes nothing there.

---

## 2026-10-07 — A tool that runs cargo while its own exe runs uses a separate CARGO_TARGET_DIR
- 2026-09-24: A running `.exe` cannot be relinked on Windows (`os error 5`), and a workspace-wide cargo build/test re-fingerprints a package's bins even with identical features — any tool that runs cargo on this workspace while one of its own exes is running (the harness, a live supervisor or wrapper) uses a separate `CARGO_TARGET_DIR`.

---

## 2026-10-07 — Git Bash parameter expansion deletes forward slashes: normalise separators with tr
**Retired 2026-11-08** (census C-600 of doc:viola-0.2.0/census): no Windows or macOS target — Linux only since chunk 2026-11-05-linux-only-code-and-ci, the code recoverable at the tag `multi-os-final`; this entry is history, not a step.
- 2026-09-24: Under Git Bash `${var//\\//}` deletes forward slashes instead of mapping backslashes to them — normalise path separators with `tr '\\' '/'`.

---

## 2026-10-07 — A path a native Windows tool reads is written as pwd -W
**Retired 2026-11-08** (census C-601 of doc:viola-0.2.0/census): no Windows or macOS target — Linux only since chunk 2026-11-05-linux-only-code-and-ci, the code recoverable at the tag `multi-os-final`; this entry is history, not a step.
- 2026-09-24: Git Bash `pwd` prints `/d/...`, which a native Windows tool reads as `D:\d\...`; write any path a native tool will read (a Cargo manifest `path =`, `$GITHUB_PATH`) as `pwd -W`, falling back to `pwd` off Windows.

---

## 2026-10-07 — Probe a tool with type: a gate's non-login bash holds no shell function
- 2026-09-27: In the interactive Git Bash `rg` is a shell function, so `command -v rg` answers yes while a gate's non-login bash has no `rg` at all — probe a tool with `type`, and put a pinned tool on PATH inside the command that needs it.

---

## 2026-10-04 — Naming the process behind a truncated coverage profile
When `llvm-profdata merge` refuses a `.profraw` ("file header is corrupt") and no test home survived to name the dead process, the file itself can. A raw profile is header, data records, counters, then the names section last. A file cut short inside its names section (it is smaller than its siblings of the same binary signature, the `%m` hash in the file name, by less than the names size) keeps every counter. Parse the version-10 header (16 little-endian u64s), take each 64-byte data record's name hash and counter count, and match the name hashes (the low 64 bits of the MD5 of each mangled function name) against the names a complete sibling lists under `llvm-profdata show --all-functions`. The functions with nonzero counters name what the process was doing. Then compare the file's mtime with the archived JUnit test windows to find the test. Here, that showed a `viola hook` killed during its exit-time profile dump, not the wrapper the earlier hypothesis blamed. Extended 2026-10-07: the method needs the refused file itself, and a CI run keeps none (the harness upload takes `target/agent-run/`, the profiles sit in `target/llvm-cov-target/`), so for a red read from a CI run the writer cannot be named this way: measure the mechanism on the dev host instead, and state the writer's identity as not proven. Extended 2026-10-20: a cut lands on a 4 KiB page boundary, and one inside the data records keeps no counter, so such a file names no writer; a census's per-run profile COUNT is a reading too, since a process killed before its exit-time write leaves no profile at all. Extended 2026-11-28: the writer can be a fake agent; name a cut file's binary without parsing it by `llvm-profdata show --binary-ids` on a complete sibling of the same signature, matched against `readelf -n` of each instrumented binary under `target/llvm-cov-target/debug/`.

---

## 2026-10-04 — Reading a Windows CI red from the kept home's role log
A red root test on `windows-2025` can be read back from its kept CI home (the `diag-<os>` artifact): the wrapper's `diagnostics/run-<name>.ndjson` identifies the failing test by its start time and channel-request sequence, and shows what the child did around the failing byte, such as a clean exit 0 tens of milliseconds after a typed `^Z` with no Ctrl-C and no channel call. That reading told the fake agent's own std console read apart from viola's reader before any fix was written. Read the role log first, then decide which process to change.

---

## 2026-10-04 — A newly served channel method breaks the tests that pinned it unserved
Before a chunk serves a method the wrapper used to answer `-32601`, grep the tests for that method's name beside `-32601` (or `MethodNotFound`): an older test that used the unserved method as a convenient request — here a debug-level log-content test that sent `send` because it reliably failed — keeps pinning the old answer, and a plan's "expect no change" list for that file misses it. Rewrite such a test to keep its own intent over the now-served path rather than switching it to another unserved method.

---

## 2026-10-04 — Reading a `windows-mutants` dispatch while it runs
`gh run view --job <id> --log` refuses until EVERY job of the run has finished ("run … is still in progress; logs will be available when it is complete"), so a finished job's log reads through `gh api repos/<owner>/<repo>/actions/jobs/<id>/logs --allow-escape-sequences` (without the flag it refuses the ANSI output), with the escapes stripped before grepping. Each job's harness document is its `{"v":1,"cmd":"run",…}` line, and the outcome lines carry every mutant's grade — read a MISSED line's cfg from source before calling it a survivor.

A dispatched run joins its sha's checks: `ci.py conclusion --sha <sha>` after the dispatch reads the dispatch's six `mutants (…)` checks too (15 → 21 for this chunk's pre-CI commit), so the push's CI verdict must be read before the dispatch, and the dispatch's own verdict row with `--name mutants`.

---

## 2026-10-04 — A push touching a workflow file needs the `workflow` OAuth scope
GitHub refuses a push whose commits change `.github/workflows/*` when the pushing OAuth token lacks the `workflow` scope (`refusing to allow an OAuth App to create or update workflow … without workflow scope`), even for a comment-only edit, and nothing lands. The operator grants it with `gh auth refresh -h github.com -s workflow` (interactive, a browser step) and the push is re-fired unchanged; never route around it through another remote or credential. Check `gh auth status` lists `workflow` before an operator pass whose commit touches a workflow.

---

## 2026-09-29 — Run-dir hygiene: the operator's disposition for phase-run CI copies
When `gate.py hygiene` refuses files a phase run left in `.andromeda/runs/*-phase/` (copied CI logs, baseline trees), the operator's convention is: delete a copy nothing cites; in a copy an acceptance or the report cites, rewrite the host path roots and keep the line counts; and rename a plane-source control file (a `.rs` the code graph would index) to `.txt`, bytes kept. A plan entry that names the original file keeps that name; the report records the rename as a deviation. Applied at two consecutive chunks' operator passes.

---

## 2026-09-29 — A gate's freshness check must name a file, never a directory
A plan gate's `artifact` key is judged by the named path's own mtime. `agent-run.sh run` overwrites its JUnit reports in place, and on NTFS overwriting a file does not move its directory's mtime, so an `artifact` naming `target/agent-run/artifacts/` reads STALE on every run while the run's files are fresh. Name a file the entry writes on every run (for the default `run`, `target/agent-run/artifacts/junit-nextest-integration.xml`), never the directory that holds it; a freshness red on a directory is an instrument defect to retarget, not a standing red to accept. Extended 2026-10-09: the key belongs only on an entry that writes the file itself; an entry that only reads a file an earlier hand-driven step wrote takes no `artifact` key, because the freshness bound is the entry's own start and a reader reads STALE at every firing with its own exit green.

---

## 2026-09-29 — gate.py hygiene reads `/home/<x>/` in prose as a POSIX user home
The run-dir hygiene read (`gate.py hygiene`, P1) matches the POSIX form `/home/{user}/…` anywhere in a committed run dir or chunk evidence, including a repo-relative path to a kept test home written as `…/viola-test-X/home/instances/builder/…`, and refuses the file. In evidence prose, name such a file by its parts ("the builder instance's `detail-run.ndjson` in the kept home `viola-test-X`, under `ci/diag-windows-2025/`") rather than as a slash path through `home/`. Extended 2026-10-06: the same read takes a quoted Windows drive path for a host path, a test's own literal included (the Git-for-Windows rewritten form of a leading-slash argument), so an evidence record describes such a literal by its parts instead of spelling it. Extended 2026-10-16: it reads a temp-dir glob in prose (`/tmp/viola-verify-*`) as a host path too, while a token holding `<` (`/tmp/viola-verify-<suffix>`) is design text and passes, so write such a glob with a placeholder.

---

## 2026-09-29 — cargo-llvm-cov refuses `--no-report` with `--no-clean`
cargo-llvm-cov 0.9.1 rejects the pair (`--no-report may not be used together with --no-clean`): a `--no-report` run already keeps the previous build and profiles, so a loop that repeats `cargo llvm-cov nextest --no-report …` needs no `--no-clean` and must not pass it. A loop that runs the command many times should fail closed on an iteration that fails without the evidence it expects (here, no kept test report), so a usage error reads as a broken measurement rather than as a pass.

---

## 2026-09-29 — Pin `TMP`/`TEMP` in a Windows-runner `shell: bash` step that must find what a test wrote there
**Retired 2026-11-08** (census C-607 of doc:viola-0.2.0/census): no Windows or macOS target — Linux only since chunk 2026-11-05-linux-only-code-and-ci, the code recoverable at the tag `multi-os-final`; this entry is history, not a step.
A Rust test's `std::env::temp_dir()` reads `TMP` first on Windows, while Git Bash keeps its own temp mapping, so a CI step that later looks for files a test wrote under the temp dir should export `TMP` and `TEMP` itself as a `cygpath -w` path (for example under `$RUNNER_TEMP`) and read from that same directory. Measured on the windows-2025 runner: every kept report the H2 loop printed was found there.

---

## 2026-09-28 — A plan whose test and probe contradict: narrow the probe
When a plan's own test must name a retired token to prove it is refused (a CLI test passing a removed flag) while the same plan's grep probe forbids that token anywhere in the tree, the two cannot both hold. The operator's ruling: narrow the probe to exclude exactly the refusal test (every other hit still reds), recorded in the plan's `note`, at the wrap. Never split the token in the test to dodge the grep, and never carry the probe as a standing red: a permanently red probe stops discriminating, and a dodged token hides the very reference the test exists to make. Extended 2026-11-15: a name the plan MINTS (a new test, fixture key or helper) that need not carry the retired token takes a neutral word (the `retired_…` family) with the probe kept exactly as planned — the plan reads every name it mints against its own probe before P5, and never splits a string to pass it.

---

## 2026-09-24 — Three pattern probes that match what they were not aimed at
A sweep or guard is only as good as its pattern, and three natural patterns in this repo match more, or less, than they appear to.
- A bare `grep owed` over the masters also hits `allowed`, `followed` and `showed`. Word-bound it (`grep -w owed`) before counting stale "owed" clauses.
- An absolute-path probe built on `[A-Za-z]:/` matches the `s:/` inside every `https://` URL. Exclude URL schemes, or match drive letters only at a token start, before calling a report path-free.
- A git pathspec `dir/**/name` does not match `dir/name`: without `:(glob)` magic, `**/` needs a directory level between. The fnmatch form `dir/*name` (where `*` crosses `/`) catches both.

The third was a guard that could never fire on its main case. Only a planted known-positive control exposed it, so run every new guard against a planted positive before trusting its silence.

---

## 2026-09-24 — A gate atom must not match what a green run can print
A `lacks` / `contains` atom on a test runner's log reads the whole log, and test NAMES are part of it. A `lacks failed` atom over a green nextest run went red because two passing tests are named `…_build_failed…`, and a `contains 0 failed` atom went red because nextest's green summary never prints a failed count at all. Assert on the runner's own summary token (nextest prints `N failed,` only on a red run), and read the token from a recorded log of the real run before writing the atom.

---

## 2026-09-24 — Reproduce a folded CI red on the host before planning its fix
A CI red folded into a chunk is closed against its recorded run. Still, reproduce its mechanism locally before the plan is written: the host can carry a second face of the same defect that the runner cannot show. The mutation gate's Rust-free-diff failure read as `outcomes-missing` on the clean CI runner. On the dev host, the same tool exit left an earlier run's `mutants.out/` in place, and the harness would have reported the stale counts as a pass.

The fix therefore had to cover residue, not only absence. Applies to any gate that reads an artifact a tool may silently not write: check the artifact is this run's, or remove it before the run.

---

---

## Entry format

Each entry follows this structure:

```
## {ISO-date} — {short title}
{1-3 paragraphs describing what was learned, why it matters, and where it applies. Reference specific files or documented decisions when relevant.}

See: `.andromeda/harness/docs/services/{service}.md` (or similar cross-reference)
```

## Tier classification

This file is **Tier 3 — on-demand**. Claude reads it when explicitly needed (debugging, planning, reviewing patterns), not at session start.

Other tiers:
- **Tier 1** (always loaded) — universal safety rules in `AGENTS.md` `USER:session-learnings` section (critical, short)
- **Tier 2** (path-triggered) — directives in `.andromeda/harness/rules/*.md` `## Session Additions` sections (loaded when matching files touched)
- **Tier 3** (on-demand) — this file (detailed reference, lazy-read)

wrap-session classifies each learning into its tier automatically during curation (per its curation-tier-decision contract).

## Promotion

When this file grows beyond ~200 lines, `/wrap-session` suggests promoting some entries to topic-specific files (e.g., `.andromeda/harness/docs/services/{service}.md` if the learning is about a specific service). Promotion is a user action, not automatic — wrap-session never moves entries without approval.

## Demotion from AGENTS.md

If `AGENTS.md` `USER:session-learnings` section gets too large (≥ 180 lines total AGENTS.md), wrap-session suggests promoting old Tier 1 entries down to this file (Tier 3) to keep AGENTS.md within size budget. This is also a user action.

## Overflow from `.andromeda/harness/rules/api.md`
- 2026-11-24: A verb that opens its log on a home it resolved before that home existed holds the pre-creation spelling (through a link such as `target/e2e-home`): re-canonicalise the home after the log creates it, as `run` and `open` do, before any path from it reaches a child's argv or a record.
- 2026-12-01: A stream's send timeout (`set_send_timeout`, Linux `SO_SNDTIMEO`) bounds no whole write to a peer that reads slowly but steadily, not even ONE large `send`: Linux re-arms it for each buffer allocation inside the send. A total bound on a write needs a deadline of its own and waiting attempts no larger than one allocation (16 KiB on a Unix stream socket). [corrected 2026-12-01: one large `send` to a steady reader measured past 3 s under a 500 ms timeout, chunk 2026-12-01-harness-boot-per-adapter]

## Overflow from `.andromeda/harness/rules/ci.md`
- 2026-10-04: Reading a `windows-mutants` dispatch while it runs: `gh run view --job <id> --log` refuses until EVERY job of the run has finished, so a finished job's log reads through `gh api repos/<owner>/<repo>/actions/jobs/<id>/logs --allow-escape-sequences` (without the flag it refuses the ANSI output), with the escapes stripped before grepping. Each job's harness document is its `{"v":1,"cmd":"run",…}` line, and the outcome lines carry every mutant's grade: read a MISSED line's cfg from source before calling it a survivor. [corrected 2026-11-06: no Windows or macOS target, CI leg or `windows-mutants.yml` remains — Linux-only since chunk 2026-11-05-linux-only-code-and-ci, the code recoverable at the tag `multi-os-final`: this entry is history, not a step]
- 2026-10-04: A dispatched run joins its sha's checks: `ci.py conclusion --sha <sha>` after a `windows-mutants` dispatch reads the dispatch's six `mutants (…)` checks too (15 → 21 on the measured commit), so the push's CI verdict is read before the dispatch, and the dispatch's own verdict row with `--name mutants`. [corrected 2026-10-10: nine `mutants (…)` checks since the root package was split by file, 15 → 24 as read on the dispatch of that day] [corrected 2026-10-13: ten `mutants (…)` checks since `viola-cmd-verify-stop` joined the matrix; no dispatch has read the new total] [corrected 2026-11-06: no Windows or macOS target, CI leg or `windows-mutants.yml` remains — Linux-only since chunk 2026-11-05-linux-only-code-and-ci, the code recoverable at the tag `multi-os-final`: this entry is history, not a step] [retired 2026-11-08, census C-395 of doc:viola-0.2.0/census]
- 2026-10-09: `gh run list --commit` takes the full 40-character sha: given an abbreviated one it prints an empty list with exit 0 while a run exists on that commit, which reads as "no run". Pass `$(git rev-parse HEAD)`, and never read an empty list from a short sha as an absence.
- 2026-10-10: In the operator pass, read the Windows-target lint on the host before the push (the command is in `testing.md`, the 2026-10-03 entry): a fault only that target's lint sees is otherwise first met as a red `lint` job on `windows-2025`. [corrected 2026-11-06: no Windows or macOS target, CI leg or `windows-mutants.yml` remains — Linux-only since chunk 2026-11-05-linux-only-code-and-ci, the code recoverable at the tag `multi-os-final`: this entry is history, not a step] [retired 2026-11-08, census C-396 of doc:viola-0.2.0/census]
- 2026-10-13: Between the pre-CI commit and the push, write nothing into the tree — not even a run dir's journal line: the push entry's `git diff --quiet` guard refuses a dirty tree, so journal the push after it lands. Extended 2026-11-26: the gate tool is such a writer — the push entry fired as `gate.py run … --operator <n> --run-dir <run dir>` appends its trail into that run dir, which the commit just took, and the guard reads its own trail (measured: chunk 2026-11-25-placing-without-moving-the-view's gated pass, entry 19 red, the unpushed commit amended): fire the push entry with no `--run-dir`.
- 2026-10-13: A CI job that reads `cancelled` with no steps and no runner name never ran: read its cause from the check run's annotations (`gh api …/check-runs/<job id>/annotations`, e.g. "not acquired by Runner of type hosted"), since its log download answers 404, and re-run only that job (`gh run rerun <run> --failed`) to measure the leg.

## Overflow from `.andromeda/harness/rules/events.md`
- 2026-10-16: A snapshot field that a reader expects once an event line is visible is written before that line is appended, never after: a reader that waits on the line and then reads the snapshot races a write made after it (the snapshot's `agent_session_id` and the `session-start` line).

## Overflow from `.andromeda/harness/rules/host-linux.md`
- 2026-09-28: The Bash guard refuses a heredoc whose payload carries a doubled backslash, so a source edit holding escape sequences (a Rust string literal) goes through the Edit tool, never a shell heredoc. Extended 2026-09-29: it refuses ANY command carrying one — a sed expression, an inline regex, a JSON record — so such a payload goes in a Write-tool file run by path, or builds the backslash with `chr(92)`. Extended 2026-09-29: it also refuses a heredoc redirected to a file (`cat <<'EOF' > f`) — write the file with the Write tool.
- 2026-10-07: On the Linux dev host a process named `viola` is not this repository's by its name: the overseer pair's bridge is another tree's build of the same name, so `pgrep -x viola` reads it too — decide whose a process is by `/proc/<pid>/exe` against the repository root. Extended 2026-10-19: `gate.py census --args target/debug/viola` matches that bridge too — key a census on `projects/viola/target/debug/viola`. Extended 2026-10-27: a process whose binary was rebuilt under it reads `/proc/<pid>/exe` as `<path> (deleted)`, so strip that suffix before comparing.
- 2026-10-07: A removal the permission layer denied is never done through another tool (no script, no re-spelled `rm`): move a scratch home this builder made by its full name into `target/e2e-home.disk/`, read back that `target/e2e-home` no longer holds it, and record where it stands; its deletion is the founder's at the desk (the overseer's direction). Extended 2026-10-16: a tracked repository directory is no scratch home — the classifier refuses moving it aside too, so its removal is the founder's at the desk, and the block that needs it gone runs with its absence guard red, re-fired once he has removed it.
- 2026-10-08: On the Linux dev host the desktop lock is the shell's own, so a search for a locker process and logind's `LockedHint` both read "not locked" while it holds, and no window takes keyboard focus under it: read `hyprctl locked` first before any step that focuses a window or types a key with `wtype`, and stop on `true` (unlocking is the founder's).
- 2026-11-17: The host's own Claude sessions rewrite `~/.claude.json` about once a minute, so a whole-file stamp of that shared file cannot attribute a change to one process: witness a process's isolation by marks it made itself (its own path, its own session id), never by the file's hash or mtime.
- 2026-11-24: On this host's Hyprland 0.56.2 the seam's window move (`hl.dsp.window.move` of a window to a workspace) takes the ACTIVE workspace with the moved window (R4a read active workspace 1 before, 5 after): a step that places a window changes what the operator is looking at, and the recorded move fixture keeps only the `ok` reply, so no fake-backed test sees it. Name that effect wherever a placing step runs on his desktop.
- 2026-11-30: A pinned viola copy names its build in its directory, `~/.viola/bin/<version>-<sha256 prefix>/viola`: before calling the copy a `command -v viola` resolves to another build than the product (`~/.local/viola-product/bin/viola`), compare the two files' sha256 — on 2026-11-30 they were byte-identical, and a claim that they differed reached a report and a proposed master row before the overseer's measurement took it back.

## Overflow from `.andromeda/harness/rules/observability.md`
- 2026-09-24: `obs_event!` expands to `::tracing::event!`, so a raw-log census greps `tracing::(info|warn|error|debug|trace)!` — a bare `tracing::` grep reads the sanctioned macro in `viola_core::obs` as a raw call.
- 2026-11-28: A new `ObsEvent` moves three lists, not two: both schemas' event enums AND the pinned `LOG_FORMAT_EVENTS` array in `tests/contract_diag_schema.rs`, which binds diag-line's and diag-detail's event enums to one list — a sweep of the role or event lists by their words misses it, and only `run --e2e` reads it red.

## Overflow from `.andromeda/harness/rules/security.md`
- 2026-11-16: Write a bounded read as `take(reader, MAX_FRAME).read_to_end(…)`: the `contract_bounded_readers` census accepts `take(` only ahead of the read call in its statement, so `read_to_end(&mut take(…), …)` reads to it as unbounded.
- 2026-11-21: A promise that a value reaches no fixture covers only what viola writes itself: before giving it, read whether the upstream CLI echoes that value into a payload `--record` keeps, since the record scrub rewrites only the home and the user word.
- 2026-11-24: A new verb that starts through `run::start` inherits every effect of that start, its trust step (the Claude trust-flag write and the kept `CLAUDE_CONFIG_DIR` read) included: before naming the verb's surface or the masters' lists of starts, read the shared start's code for its writes and reads, not only the verb's own file.

## Overflow from `.andromeda/harness/rules/testing.md`
- 2026-09-24: Wait on the exact line a test asserts (receipt, role-file or event line), never on an earlier sibling — a line written just after the awaited one races the assertion.
- 2026-09-24: Inside a `proptest!` body build strings outside the format macro — inline format captures (`format!("{a}{b}")`) fail to compile there (macro hygiene: "there is no argument named …").
- 2026-09-24: A test that sets a process-global `OnceLock` (the panic sink, `ProcessCtx`) is isolated only by nextest's process-per-test, which the harness and `run --mutants` use — keep one such test per global and never rely on a bare `cargo test` run.
- 2026-09-24: cargo-mutants swaps an operator TOKEN in the text, so replacing the second `||` in `a || b || c` with `&&` re-parses as `a || (b && c)` — a test with `a` set can never kill it; cover each such condition with a case where the leading operand is false.
- 2026-09-27: cargo-mutants runs only the mutated package's tests, so a crate's security property (a DACL, a mode, a redaction) needs a test inside that crate — a root integration test alone leaves its mutants missed.
- 2026-09-27: cargo-mutants mutates `const` initializers, and `|` → `^` over disjoint flags is an equivalent mutant — write a combined flag value as one literal and pin it with a test.
- 2026-09-28: cargo-mutants skips only a module whose attribute is exactly `#[cfg(test)]`, so a feature-gated test module stacks `#[cfg(test)]` and `#[cfg(feature = "…")]` as two attributes — inside `#[cfg(all(test, …))]` it mutates the test fns themselves and grades them missed.
- 2026-09-28: A test that pins a not-yet-built harness selector as `usage` runs the real arm the day that selector lands (a nested build, boot or tool inside nextest), so the chunk that builds a selector retargets that case to one still unbuilt.
- 2026-10-04: A chunk's `[[gate]]` block holds no mutation entry: a scoring or kill run is a one-off witness whose counts go to `evidence/`, the epoch-boundary audit owns full mutation, and CI gains no blocking mutation job (the founder's 2026-09-28 ruling).
- 2026-10-04: The fake agent reads its `--control` file from byte 0 at every start, so a test that restarts a wrapper over a gated `--script` replays every release already in that file — restart without the script (or with a fresh control file) when the turn must not fire again.
- 2026-10-06: A live shape probe's record states, for every settle it waited on, how long the screen took to settle and what it settled on, never only that it settled — a wait whose length the record leaves out cannot be compared with the bound the product applies to it.
- 2026-10-10: `viola_channel::test_support::JsonFields` records an `f64` log field as its Debug text, so a case that asserts a numeric field reads a string: give that case a visitor of its own with `record_f64`.
- 2026-10-11: `assert_eq!(v, [x.clone()])` in test code trips `clippy::cloned_ref_to_slice_refs` under `-D warnings`: bind the one-element array once and compare against the binding.
- 2026-10-11: A tree-equality assertion over a viola home compares each file's SHA-256, never its bytes: the home holds the pinned `viola` copy, and a red prints the whole binary into the result.
- 2026-10-14: A probe for count literals a move leaves stale matches the retired shape (`/17]`, `[&str; 17]`, `17 pass  0 fail`), never a bare `N pass`: after a row is added, `17 pass  1 fail` is a correct new oracle and a bare `17 pass` reads it as stale.
- 2026-10-14: Before a new fixture class's first recording is committed, read its keys for identity-bearing values (a repository owner, an account, a host): the record scrub rewrites only the home and the OS user word, so the hygiene walk reads anything else green.
- 2026-10-16: A test fixture's synthetic session id has the real session-id shape (`viola_agent_claude::is_session_id`): a filter on that shape (`ledger::resume_target`) drops an off-shape id silently, so the probe it feeds never starts and only its ledger row reads `fail`.
- 2026-10-16: An oracle literal for a list or a count the plan names (a call bound, a document's key order) is copied from the first run's output, never typed from the plan's prose: a plan writes keys sorted and leaves a bound unnamed, while the document keeps insertion order.
- 2026-10-17: Write a literal of indented output lines with `concat!`, one string per line, never a `"…\n\` continuation, which strips the next line's leading whitespace.
- 2026-10-20: A probe word the right implementation also writes is no oracle: the harness's `run --unit` document always carries the doctest suite object with `passed 0`, so an atom `lacks "passed":0` can never pass — assert on a token only a wrong run prints.
- 2026-09-24: Under the zero-missed mutation gate every function needs an effect a test can observe — an unobservable body (a flag nothing reads, an env var no process consumes) is an unkillable mutant, so leave it out until its consumer exists; test code that drives cargo (nextest, doctest, cargo-mutants, a build) against a throwaway temp Cargo project (package named `viola` so `viola/<feature>` resolves), never a nested build of this workspace. Extended 2026-09-27: a guard that repeats what the call already guarantees (a join after dropping the channel already ends the thread, a chmod after a create-with-mode the umask can only narrow) is just as unobservable — make it the only mechanism or leave it out.
- 2026-09-24: A test that forces an I/O error must fail at the same call on every CI OS — a directory opens fine on Linux/macOS (the error comes at read) but fails at open on Windows, while a path under a regular file fails at open with `NotADirectory` on Unix yet reads as `NotFound` on Windows — so cfg-scope the case per OS or pick an input whose failing call matches everywhere. [retired 2026-11-08, census C-438 of doc:viola-0.2.0/census: no Windows or macOS target — Linux only since chunk 2026-11-05-linux-only-code-and-ci, the code recoverable at the tag `multi-os-final`; this entry is history, not a step]
- 2026-09-24: A test wait that a mutant can reach must detect the watched process's exit (`try_wait`) and be bounded below cargo-mutants' 20 s auto-timeout floor, and so must the nextest mutants kill. Otherwise a mutant that makes the process exit silently spins to the bound and is graded Timeout instead of caught, depending on which tests the runner happens to schedule first. Extended 2026-09-27: a test's own assertion deadline must also sit below the nextest profile's kill line, or the kill preempts the test and its failure dump is lost. Extended 2026-09-27: a deadline EQUAL to the kill line is a race the test can lose — keep it strictly below, and have a spawned child stream its report to a known file outside the test's tempdir, so a runner kill still leaves the evidence. Extended 2026-10-06: a root test with no `send_window_` / `verify_window_` prefix, and not one the `verify_window_` override names (the fake agent's dialog and framing replay tests), runs under the `mutants` profile's 15 s kill, tighter than its 20 s CI kill, so size a new stamped-home case (the stamp alone is about 4 s) against the smaller one. [corrected 2026-11-15: the `mutants` default kill is 15 s (5 s × 3), the shared `WITHIN` 12 s, since chunk 2026-11-15-mutation-and-coverage-baselines-green] [corrected 2026-11-22: the `verify_window_` override also names the two fake-agent replay tests, since chunk 2026-11-22-epoch-4-cleanup]
- 2026-09-24: Keep a `#[cfg(unix)]`-only function to a minimal OS reader, and put its decision logic in a plain function tested on every OS. A Windows host cannot compile, so cannot kill, mutants of a unix-only body; they are killable only by a Linux mutation run. Extended 2026-09-24: the mirror holds too — a `#[cfg(not(unix))]` / `#[cfg(windows)]` body is unkillable on Linux, and a trivial other-OS stub belongs as a `#[cfg]` block inside one shared function body. [corrected 2026-09-28: no CI mutants job or union; the code audit classifies host-excluded mutants] Extended 2026-10-10: the exception is a stub whose whole body would be `Ok(())`, which takes a `#[cfg(not(unix))]` function of its own beside the Unix one (`viola_state::fs::restrict`): cargo-mutants generates no mutant for a body that equals its own replacement, where the shared function's whole-body mutant cannot be killed on the other host. [retired 2026-11-08, census C-439 of doc:viola-0.2.0/census: no Windows or macOS target — Linux only since chunk 2026-11-05-linux-only-code-and-ci, the code recoverable at the tag `multi-os-final`; this entry is history, not a step]
- 2026-09-25: Every new guard test carries its remove-the-guard run: neutralise the guard, show the test red, restore it, and record both readings. When the guard's own line is outside the chunk diff, run cargo-mutants on its file directly, because `--in-diff` never regenerates those mutants. Extended 2026-09-25: re-Read the guard's site before each neutralising edit and confirm the edit landed before reading the run — the rustfmt PostToolUse hook reflows files after every write, so an Edit anchored on pre-format text misses and the run reads green on the unmodified guard. Extended 2026-10-04: run a remove-the-guard control under the nextest `mutants` profile whenever the neutralised guard can park a Condvar on a fixed test clock — without that profile's kill line the run hangs, and a killed run skips the restore, so check the guard is back before moving on. Extended 2026-10-07: when the new cases call the guarded function directly, remove the guard inside that function — a swap at its call site never reaches them, and the control would read green over a live guard. Extended 2026-10-10: a case that asserts an absence (nothing written, nothing counted) cannot read red on a tree without the behaviour, so its remove-the-guard run forces the behaviour on instead; and a red-before-product reading of cases that need a new API is taken on stubs that hold the names and no behaviour. Extended 2026-10-20: one the permission classifier refuses in the tree runs over a scratch clone of HEAD (`--project-root {clone}`).
- 2026-09-25: Keep every `#[cfg(test)]` module inline (`mod tests { … }`) unless its file's stem begins `test_`. The orphans gate (`cargo modules orphans`, run without `--cfg-test`) reports any other out-of-line `#[cfg(test)] mod x;` file as an orphan, so moving tests out shrinks a file only into a `test_`-stemmed file (`#[cfg(test)] #[path = "x/test_cases.rs"] mod tests;` keeps the module path). [corrected 2026-10-20: cargo-modules 0.27.0 passes a `test_` stem; `tests`, `testing`, `support` and `unit` stems are flagged, and neither `#[path]` nor an inner `#![cfg(test)]` changes it]
- 2026-09-27: To test a timing window, force it open with a test-only hold and show red before the fix and green after, never sample the race — a window that stays green across many isolated runs can still go red under a loaded gate, and a green proves no cause. Extended 2026-10-19: a WRITE ORDER (state on disk before a line is appended) needs no hold — a capture layer that reads the disk at the obs line the same thread emits right after the append proves it, where a reader woken by the line only samples the race.
- 2026-09-27: A test that scans a home byte by byte (a canary or secret scan) skips files byte-identical to the built `viola` — every home now holds a pinned copy of it (38 MB as a Linux debug build), and scanning it once per canary crosses a CI runner's 10 s kill; remove the slow work, never raise the timeout.
- 2026-09-27: A scoped tracing subscriber installed as the only dispatcher caches a callsite first hit on another thread as disabled, so a test asserting a log line emitted off the test thread captures through a process-global subscriber. Extended 2026-10-26: the same cache also loses the capturing thread's own line when a subscriber-less thread hit the callsite first, so a root-bin scoped capture goes through `test_support::with_scoped_default`, which keeps a second always-interested dispatcher registered, never a bare `with_default`.
- 2026-09-28: Never reshape code to take its body out of cargo-mutants' generated set (a fn turned into a closure) to meet unviable ≤ caught — kill its mutants with a test, and where a return type yields only unviable replacements (an `mpsc::Receiver`), return a `Default`-deriving type instead.
- 2026-09-28: A timing red is never fixed by raising a timeout or a test bound: measure the phases on the runner that failed (timing-only pushes allowed), say what they show before changing the work, then remove the slow work. Extended 2026-09-28: keep the measured test under its kill by moving the cold work into the step it replaces rather than adding a step, and make a passing test's lines visible through a temporary nextest `success-output` override. Extended 2026-10-05: read the red two-sided before naming its cause — the failing runs' JUnit timings for tests that never touch the changed code beside the changed ones — so a runner-wide slow tail is told apart from the change's own cost. Extended 2026-10-05 (the overseer's decision, relayed by the operator): the one exception is a floor that measurement across runs shows is by design (not a regression, not contention) — its bound may move only with a one-off planted-hang control showing a hang still killed under the moved bound beside the same plant passing with no bound, both readings recorded in `evidence/`.
- 2026-09-29: Read a red root test's source before blaming the binary under test: `viola never exited` is the stamped-home fixture's `viola verify` step (`tests/support/verify.rs`), not a wrapper, and a nextest `LEAK` means a child still held the test's stdio after the test ended.
- 2026-10-03: Import an item used only inside `#[cfg(windows)]` (or `#[cfg(unix)]`) test code inside that cfg'd item, never in the file's top-level `use`: elsewhere it is an unused import that fails `-D warnings` on the other OS's CI lint, and a host's own clippy sees only the other-OS half of it — on the Linux dev host a `cfg(windows)`-only item's unused import shows locally, a `cfg(unix)`-only one only on the `windows-2025` CI lint. [corrected 2026-10-04: pre-push's WSL clone is retired and the dev host is Linux] Extended 2026-10-10: a helper function called only by `cfg(unix)` cases is dead code on Windows and fails that lint the same way, so gate it like its callers; the dev host can lint the Windows target itself, check only, with `cargo clippy --workspace --all-targets --features fake-agent --target x86_64-pc-windows-msvc -- -D warnings` under `CARGO_TARGET_DIR=target/wincheck` (it runs no test). [corrected 2026-11-06: no Windows or macOS target, CI leg or `windows-mutants.yml` remains — Linux-only since chunk 2026-11-05-linux-only-code-and-ci, the code recoverable at the tag `multi-os-final`: this entry is history, not a step] [retired 2026-11-08, census C-440 of doc:viola-0.2.0/census]
- 2026-10-03: On Windows, std's `remove_dir_all` (and so a `TempDir` drop) deletes read-only files such as git's object files, so a throwaway repo needs no attribute clearing; it stops at the first entry it cannot delete in listing order, so a dir that carries a record of its own (an owner file) deletes that record last. [retired 2026-11-08, census C-441 of doc:viola-0.2.0/census: no Windows or macOS target — Linux only since chunk 2026-11-05-linux-only-code-and-ci, the code recoverable at the tag `multi-os-final`; this entry is history, not a step]
- 2026-10-04: To witness a fixture-level leak two-sided, first loop the fixture's own tests in a fresh short `TMPDIR` per side (control = the fix reverted in a copy of the tree) before reaching for a full mutation run — a synthetic scratch probe of the suspected mechanism can read 0 where the fixture's own code path reproduces it.
- 2026-10-04: Under the repo's `* text=auto`, a committed fuzz seed or fixture carrying CRLF is stored with LF (only a `git add` warning says so), so a byte-exact corpus dir gets its own `binary` line in `.gitattributes` before its first commit — `git ls-files --eol` must read `-text` for it.
- 2026-10-04: A test that counts `events.ndjson` lines after `Wrapper::stop` counts the stop's own `wheel` record too (its Ctrl-C is a human key that takes the wheel), and a human-filed prompt adds one more — derive the expected count from the records the test caused, never from the kinds it asserts. Extended 2026-11-14: a change to the number of start records moves every test that counts the log, so find them by the counted literals (`len() >=`, `events.len()`, «start records») across the whole test tree, never by the removed kind's name. Extended 2026-11-23: a counter written as an offset (`3 + cases.len()`) or a key list spread over a multi-line `json!` literal or array escapes a single-line pattern, so sweep for the old bare count and the item's last key too, never one line's form.
- 2026-10-05: Never give `viola verify --record` a viola home with a path component named `home` (`--home "$h/home"`): the print probe's cwd sits under `<home>/ledger/probes/<pid>`, the scrub rewrites only the user's own home to `~`, and fixture hygiene refuses any surviving `/home/` as `absolute-path` — name it `vhome` or similar.
- 2026-10-05: nextest pads a status line's duration inside its brackets (`TIMEOUT [  45.004s]`), so a grep atom over a recorded status line allows the padding (`\[ *…`) — an atom written from a hand-collapsed record matches nothing verbatim. Extended 2026-10-13: an integration test's status line names its binary and its test with a space between (`viola::<binary> <test>`), so a pattern that reaches the name through `[^ ]*` after `viola::` matches no integration case.
- 2026-10-06: When a matrix acceptance sentence holds only in substance under its named witness (one command read in human mode where the sentence says both return the document), close it at implement by extending the witness until the sentence is true as written — by the test, not by the wording, and not as a note left for the wrap.
- 2026-10-07: A product command a live round starts from the bridge-wrapped builder session runs with `VIOLA_NAME`, `VIOLA_DIR` and `VIOLA_BIN` removed and `--home` given, or it files itself under the bridge's instance; a `viola run` meant to record the session's own `CLAUDE*` names keeps those names, because the strip's own start line is the reading.
- 2026-10-07: When a compiled bound moves, a sweep keyed on the bound's own values misses the cases that sit past it by a round number (a settle read at 6 000 ms against a 5 s bound carries neither `5000` nor `4999`): list the cases by the function the bound decides, never by the literals, and run the whole unit suite on the moved bound before the first block run. Extended 2026-10-14: a set whose members differ per OS is read the same way: a case names its member through the function that decides membership, never by its position in the full list, which on the other OS holds a member that set leaves out. Extended 2026-10-16: a count that a shared test-support helper pins moves for every binary that calls the helper, so the chunk's gate filter selects those binaries by the helper's callers, never only the files the chunk touched.
- 2026-10-07: A test clock must not act on state guarded by a lock its reader holds: the readiness gate reads its injected clock while holding the screen model's lock, so a clock hook that feeds the screen cannot be joined and races or deadlocks — make the gate's wait come from state set before the call (a screen fed at a later instant), and let the hook touch only what that lock does not guard (the wheel).
- 2026-10-07: A test that starts the wrapper starts its program twice, once for the version probe (`<program> --version`) and once as the PTY child, with the wrapper's `--plugin-dir <dir>` first in the child's arguments: give it an uninstrumented host program that exits by itself (`whoami`), never the test binary, which libtest exits 101 on that flag and whose exit-time coverage profile a kill can truncate into one `llvm-profdata` refuses.
- 2026-10-10: No test sends a kill at a process it did not start: to separate a kill-path mutant, kill a child the test spawns itself, or move the decision into a plain function tested on every OS. The one standing case that targets a process it does not own, `cleanup_waits_its_deadline_for_a_target_that_outlives_its_kill` (viola-e2e `harness/cleanup.rs`, Linux only, PID 1), stays as it is and is no precedent (the operator's word).
- 2026-10-10: A test that runs a verb which looks its program up by name (`viola revive` launches `claude`) puts the fake agent as `claude` first on that process's `PATH` (`claude_dir`, `path_with` in `tests/support/home.rs`): a preflight that wrongly passes otherwise starts the host's own CLI, a live start no one numbered.
- 2026-10-10: Before saying a root test does not assert something, read the `tests/support/` helpers it calls as well as its own file: the assertion can live in the helper (`Wrapper::kill` waits for the recorded child to be gone by pid and start time, and fails the case when the child outlives its killed wrapper).
- 2026-10-13: A `+=` → `-=` mutant on an unsigned sum that starts at zero panics with `attempt to subtract with overflow` at the mutated statement in the test profile, before any assertion can run: its kill reads red by that panic, so record it as such rather than writing a case that tries to reach an assertion.
- 2026-10-17: A new test binary's nextest layer is proven by the layers' own selection counts (`run --e2e`, and `run --integration --filter 'binary(<stem>)'` reading `nextest-exit-4`), never read off its stem: a numbered `path1_` stem reads as E2E-prefixed by eye yet missed the `^(path|…)_` regex and ran as an integration test.
- 2026-10-17: Under a parsed `VIOLA_NAME`, `viola list` (and `viola revive --list`) opens its `cli` log and so creates the home it resolved: an oracle that "the default home was not made" is false with a name set, so witness which home resolved by where `cli-<name>.ndjson` landed.
- 2026-10-17: A colour- or terminal-sensitive case sets or removes `NO_COLOR`, `TERM` and `COLORTERM` on each child it starts (`Command::env_remove`, the outer PTY's remove list): a child otherwise inherits the host terminal's values, and on the Linux dev host `COLORTERM=truecolor` turned every case of a remove-the-guard control red alike.
- 2026-10-17: A harness-session case never assumes the fake agent's defaults: an unscripted fake agent never ends a turn (a sent prompt reads back, but a `wait` for its end times out), and its `agents --json` lists only live wrapped agents, so a case that needs an unwrapped row plants `agents-rows.json` beside the session's `claude` and a case that needs a turn end passes a script. Extended 2026-11-24: an unscripted booted wrapper also refuses a send `not-delivered`, so a case that needs a running turn boots over a gated script.
- 2026-10-20: On Unix a PTY child dies with its master — dropping the `PortablePty` hangs it up — so a remove-the-guard reading of a test guard that skips its kill finds no leaked child on Linux whatever the guard does; witness such a leak on Windows, where a running image stays. [retired 2026-11-08, census C-442 of doc:viola-0.2.0/census: no Windows or macOS target — Linux only since chunk 2026-11-05-linux-only-code-and-ci, the code recoverable at the tag `multi-os-final`; the Windows witness is history, not a step, while its Unix fact stands]
- 2026-10-20: A census for a test's leaked children keys on the test binary's file name, never its build dir: a child started from a per-test copy carries the copy's path, and a build-dir key reads none whatever leaked.
- 2026-10-20: A test that ends a served duplex session (`tokio::io::split` over one stream) calls `shutdown()` on its write half: dropping one half of a split never signals EOF to the peer, so the server never sees the client close and the case hangs to its kill.
- 2026-10-26: An OS-gated test module in product code stacks `#[cfg(test)]` first and the OS gate second, never one `#[cfg(all(test, …))]`: the Windows mutation-scope contract's `is_windows_gate` reads `cfg!(windows)` as well as `cfg(windows`, so a combined gate whose body holds `cfg!(windows)` ahead of the file's first `#[cfg(test)]` reads the file as Windows-gated product code; and a module whose every case is gated off an OS is gated whole, or its `use super::*` is an unused import that OS's lint fails on. [retired 2026-11-08, census C-443 of doc:viola-0.2.0/census: no Windows or macOS target — Linux only since chunk 2026-11-05-linux-only-code-and-ci, the code recoverable at the tag `multi-os-final`; this entry is history, not a step]
- 2026-10-27: Every test or control that spawns `viola run`, `viola mcp` or a wrapper owns its child and kills it at a stated deadline (a `try_wait` loop under its own bound, never a bare `wait` or a sleep), so a hang reads as a failure with a named bound, never as a stuck gate.
- 2026-10-31: A case that runs on every OS must not call a helper gated off one of them: only that OS's CI fails, on a compile error in its own lint and test jobs. Before a chunk's first push whose test files move a `cfg` gate, run the macOS check-only clippy recipe (test-plan §9) as well as the Windows one, since a block entry covers only Windows. [corrected 2026-11-06: no Windows or macOS target, CI leg or `windows-mutants.yml` remains — Linux-only since chunk 2026-11-05-linux-only-code-and-ci, the code recoverable at the tag `multi-os-final`: this entry is history, not a step] [retired 2026-11-08, census C-444 of doc:viola-0.2.0/census]
- 2026-11-04: When a test's OS reader (a `ps` keyword, a `/proc` file, a system call) fails only on a CI runner the host cannot reproduce, first make the test's failure carry what the reader returned — its exit and both streams — and push that alone; change or re-gate the reader only on that reading, never on a guess at the runner's form.
- 2026-11-06: A sweep for a `cfg` predicate reads the predicate's parse, never a line grep: `#[cfg_attr(` split over lines (`#[cfg_attr(\n not(target_os = "macos"), case::…)]`) escapes `git grep -nE 'cfg!?\(.*…'`. The census `tests/contract_os_gated_tests.rs` parses its gates and caught such a pair in `tests/hook_fail_open.rs` that the line grep read clean.
- 2026-11-13: A vt100 row read back keeps every space that was fed to it, a trailing one included (a prompt row fed `❯ ` reads `"❯ "`), so an oracle over a fed row is copied from what was fed, never trimmed by eye.
- 2026-11-13: No gate builds the separate `fuzz/` workspace, so a change to a type its targets construct is compile-checked on the pinned nightly of `fuzz/rust-toolchain.toml`, offline and installing nothing, under a kill deadline: `RUSTUP_AUTO_INSTALL=0 timeout -k 10 600 cargo +<nightly> check --offline --manifest-path fuzz/Cargo.toml --bins`. Extended 2026-11-14: a dependency removed from the root graph is pruned from `fuzz/Cargo.lock` without the nightly by `cargo metadata --manifest-path fuzz/Cargo.toml --format-version 1 --offline`, then read back by a `--locked` `cargo tree` on the same manifest.
- 2026-11-13: A `gate.py control` clone holds no build output, and a package-scoped entry (`cargo nextest run -p viola-e2e`) builds no root-package binary, so a remove-the-guard control whose tests spawn `viola` or the fake agent is fired on a workspace-building harness layer (`run --unit`, `run --e2e`), or it reads UNREPRODUCED.
- 2026-11-13: Two more shared helpers stand in `tests/support/`, and a census or root test defines no copy of either: the source masker `source_scan.rs` (`masked` with `Mask::Comments` or `Mask::CommentsAndLiterals`), which only the census binaries take, by `#[path = "support/source_scan.rs"]`, so no other binary runs its cases; and `private_dir(path, what)` in `home.rs`, the one test call of `viola_state::fs::create_private_dir`.
- 2026-11-14: A `gate.py control` case names the test as its runner prints the NAME (`reply::tests::x`, `tests::x`, a root test's bare name), never with nextest's binary id before it: the tool reads the binary id as its own field and refuses `<binary-id> <name>` at exit 2.
- 2026-11-14: A remove-the-guard control whose entry runs a walk that refuses an empty set reads UNREPRODUCED until that set exists (the in-place firing is red on the empty walk): fire it after the set is recorded, never before.
- 2026-11-14: A wheel move taken through `human_input` writes its record unwaited, so a test asserting the snapshot or the log after a human key races that record: take the move through a call that waits for its record (`pause`, or `apply(…, true)` settled).
- 2026-11-15: A removal sweeps every test that reads the removed field, row or mode before its first gate run — the plan's named cases and their neighbours alike (a snapshot assertion beside the removed key, a verdict vector or summary pinning the old row count, a test that borrowed the removed mode as a generic hook) — never only the cases the plan lists; a borrowed use is re-pointed at a plain command, never deleted.
- 2026-11-16: A shared case table whose assertions pin one row's literal (an event name such as `"stop"`) breaks the moment a row of another subject joins it: read the subject from the case's own arguments, never a literal of the first row.
- 2026-11-16: A CI red read at the operator pass that is not the chunk's (a red met before the pass folds into the chunk through the phase's revision door — AGENTS.md) is measured for its place (the job, the test, and the same red on the tree without the chunk's edits) and pinned open on a named owner; for the chunk's verdict ONE re-run of the failed job is allowed, and a green re-run never closes the red — only its fix does. This narrows nothing above: a timing red is still never re-run for green (the 2026-09-28 entry). (The founder's own word «Так и делать (Recommended)», 2026-11-16, relayed verbatim by the Viola overseer.) [corrected 2026-11-16: its moment named, the wrap directive's reading]
- 2026-11-18: A test-support helper in a crate's `src/` (the live rig's version probe among them) that spawns an instrumented binary under `env_clear()` runs it with a scratch directory as its cwd, or re-adds `LLVM_PROFILE_FILE`: under `cargo llvm-cov` a child left without it writes `default_*.profraw` into its inherited cwd, and the next tree-status assertion reads the tree moved. The rule above holds there too, though this file does not load on `src/`.
- 2026-11-18: When a change makes the product write into a user-level config (the Claude config's trust record), every existing test that starts the product moves under a test-owned user home in the same chunk, not only the new cases: an old test that inherits the runner's `HOME` would lock, read and write the operator's real config.
- 2026-11-19: When a counted set grows, a retired-shape probe for its old figure (`/24]`, `; 24]`, `24 pass  0 fail`) misses a bare count asserted over a derived set — a `rows.len()` over relied plus retired rows, a `results.len()` over a pre-chunk subset — so read every `len()` assertion in the files the moved set feeds, not only the figure's literal shapes. Extended 2026-11-20: a pass/fail summary whose two figures sum to the old count (`21 pass  4 fail`) matches no shape of that count either — sweep the summaries by their sum. Extended 2026-11-21: where a cut reverses part of a stopped run's move, probe the figure from before that move as well as the abandoned one — a literal the stopped run never moved still reads the original figure, and a probe keyed on the abandoned figure misses it.
- 2026-11-19: `tests/contract_verify_home.rs` reads any `"verify"` string literal in a test source as a verify start, so an assertion on a stamp's `writer` field is written without that literal.
- 2026-11-20: A move of the fake agent's default CLI version changes the screens it draws, so it reaches the rig rehearsals' screen-fact literals (`lit=… adj=… first=… col=…`), which carry no version token: sweep a version move by the screens the old default set draws, not by a version grep alone.
- 2026-11-20: A remove-the-guard control over a doubled guard — two arms guarding one property, such as a decision arm and a re-read under a lock — cannot read red by removing one of them, since the other still holds the case: before the control runs, narrow each arm until it is the sole guard of its own case, or remove both.
- 2026-11-20: A new booted case belongs to a gate entry's filter in the plan's own phase: a case no phase entry selects first runs at the workspace layer, so its reds surface there, late, and cost fix iterations at that layer.
- 2026-11-21: A whole re-record of a fixture set moves its recorded session ids, which test sources pin as literals (`FIXTURE_SESSION`, a clear id in `tests/cli_send.rs`, the fake agent's resume case): those cases read red only after the landing, so search the tests for the old set's ids right after the copy, before the after-landing suites run.
- 2026-11-21: A change to the fake agent's receipt shape reads red only in the whole integration layer: a key pin no filtered phase entry selects (the start-key pin in `tests/cli_fake_agent.rs`) stays red unseen, so run the whole layer after any receipt change.
- 2026-11-21: A test helper that rebuilds a `Command` from `get_program()` and `get_args()` drops every env the original set: carry `get_envs()` over, a set value and a removal alike; the red shows only under `pre-push`'s `env -i`.
- 2026-11-22: A rename of a product constant or a move of a nextest filter is swept over the test tree's string literals too, not only its code: `tests/contract_bounded_readers.rs`' census needles spell a product call's arguments verbatim and `tests/contract_lints.rs` pins an override's whole filter line, so both read red until re-pointed. Extended 2026-11-23: a widened closed set (a schema enum, a request word list) is swept for its NEW words over the test tree's planted «unknown word» cases: `tests/contract_fixture_hygiene.rs`' planted unknown request named `monitors`, which the widened enum then admitted, and a sweep keyed on a neighbouring word (`focus-window`) did not find it. Extended 2026-11-24: a verb added to `viola --help` joins `tests/cli_output_plain.rs`' own served list in `help_lists_only_served_verbs` as well as the `HELP` literal: a sweep of the `setup:` row alone misses the second.
- 2026-11-24: `tests/contract_error_bodies.rs` holds two rows of `code: "unknown"` (CLI and MCP) with the same detail line, so an edit anchored on the code and the detail alone matches both: anchor on the row's `exit` line too.
- 2026-11-25: A case whose start must end before its session starts (a not-resumed or otherwise sessionless child) cannot go through `Wrapper::adopt` or any readiness-waiting test wrapper, which waits for a readiness that start never reaches: run the verb piped outside a terminal, as `tests/cli_up.rs`'s sessionless start does, and read stdout and stderr apart.
- 2026-11-28: In a `viola console` keystroke case, a lone ESC written right before the next key decodes with it as one Alt sequence (`ESC v` reads `unbound`, not escape then revive), so a case that presses Escape writes its next key only after the `escape` key line lands in `console.ndjson`.
- 2026-12-01: A census of the files that name a crate reads every comment and doc string too, so predict its allow-list with the census's own walk (every product source root it reads), never a narrower grep: a `src/`-only count missed a module doc naming the crate under `crates/*/src`.
- 2026-12-01: A case that walks `schemas/diag-line.v1.json` for one event's closed `detail` enum takes the `allOf` branch whose `then` closes `detail`, never the first branch whose `if` names the event: for `hook-decision` that first branch pins only `message`.
- 2026-12-01: A test layer that tells the channel client's `channel-response` line from the server's keys on the thread that writes it (the client's reply thread is named `channel-request`), never on an absent `srv_conn`: a request carrying a valid `conn` gives the server `Peer::Client` too, so a layer keyed on `srv_conn` holds the server's line and reads green over the very order it guards.
- 2026-12-01: A «before» measure taken right after a boot, by a wait on that boot's hook line, first reads that the boot fires the hook at all: a `Wrapper::boot` with no fixtures and no screens fires no SessionStart hook, so the wait times out in every case.

## Overflow from `.andromeda/harness/rules/verification-harness.md`
- 2026-09-25: Never pipe `agent-run.sh boot` (`boot | cut`, `| head`): the supervisor it leaves running inherits boot's stdout, so the pipe never reaches EOF and the call hangs until its tool bound — write each harness step's output to a file.
- 2026-09-29: A plan gate that calls a harness selector not yet built (a clap usage exit 2) is a plan defect, not a red to fold: record it and pin it on the route entry that builds the selector, with that entry's chunk named as owner.
- 2026-10-10: cargo-mutants keeps the per-mutant logs of one earlier run only (`mutants.out.old/`), so the test that failed under a mutant is read from `mutants.out/log/` before the next mutation run starts; after that run the attribution can only be argued, not read.
- 2026-11-19: A CONTENDED host read before a live round whose stall window falls inside this repository's own gate run is no neighbour's load: re-read the host and fire on a QUIET reading, never wait out a stall the round's own gates made.
- 2026-11-19: Sweep hazard: `snapshot.json` keeps `pid` and `child_pid` under `data`, so a top-level read of the snapshot finds neither and a reading built on it reads `unread`.
- 2026-11-24: A live-reading script prints verdict words from its plan's closed set alone: a state the set names no word for takes the set's nearest word (a hand wrapper never live reads `unread`), never a new word, and its rehearsal is fired again after the change.
- 2026-09-24: `run --mutants` mutates only lines the chunk diff touches (`--in-diff`), so a mutant CI missed on an earlier chunk is never regenerated by a later chunk that adds only a test — witness that kill another way (the new test's PASS line in that runner's job log), never by a green `run --mutants`. [corrected 2026-09-28: no CI `mutants` job exists] [corrected 2026-10-04: the dispatch-only `windows-mutants.yml` has `mutants (<package>)` jobs, but they run `--package … --file …`, never `--in-diff`, so the rule stands] [corrected 2026-10-10: the jobs are `mutants (<label>)`, nine of them since the root package was split by file; the rule stands] [corrected 2026-10-13: ten, with `viola-cmd-verify-stop`; the rule stands]
- 2026-09-25: On the Windows host, a diff that carries `#[cfg(unix)]` bodies cannot pass plain `run --mutants` (those bodies are compiled out, so their mutants grade missed), and neither can a shared body whose only killing test is OS-gated (a SIGSTOP stale-wrapper test, a `.cmd` child): read such misses as host-excluded — the epoch-boundary code audit classifies them itself. [corrected 2026-09-28: `--leg` and the CI union are retired; mutation runs at the code audit] [corrected 2026-11-06: no Windows or macOS target, CI leg or `windows-mutants.yml` remains — Linux-only since chunk 2026-11-05-linux-only-code-and-ci, the code recoverable at the tag `multi-os-final`: this entry is history, not a step] [retired 2026-11-08, census C-456 of doc:viola-0.2.0/census]
- 2026-09-26: cargo-mutants grades an identical tree a little differently from run to run (caught and unviable shift by a few), so judge a mutation run by its verdict — 0 missed, 0 timeout, unviable ≤ caught — never by comparing its counts with another run's or another host's. [corrected 2026-09-28: "leg" → run; the legs are retired]
- 2026-09-27: A nextest `test(=name)` filter needs the test's full path — an inline unit test is `<module>::tests::name` (`tests::name` only in a crate root's `mod tests`) — so a partial path selects nothing and `run --filter` reads `nextest-exit-4` for every run, a hand-applied mutant's "red" included; write `test(/(^|::)tests::name(::|$)/)` (an rstest table's rows are named `name::case_<n>_<label>`, which a `$` right after the name never selects), and count a red only with the case's own panic line. [corrected 2026-10-13: `test(=tests::name)` selected nothing for 19 submodule tests at chunk 2026-10-13-epoch-4-survivors] [corrected 2026-10-13: `test(/(^|::)tests::name$/)` selected no row of the four rstest tables at chunk 2026-10-13-epoch-4-survivors-ii; `(::|$)` read each one] Extended 2026-10-04: `test(/…/)` matches test NAMES only, never the file they live in — select a whole root test file with `binary(<file stem>)`.
- 2026-09-29: On this host the local suite grades an identical tree differently run to run, so one subject/control pair never separates two trees: judge a local red against a same-day control as reverse-order standalone pairs of the same harness command, then run the binaries still unmatched alone for a few rounds on BOTH trees — and the red stays open under its owner until its cause is known. Extended 2026-10-06: when every process-spawning test stalls by one common amount while tests that spawn nothing pass in milliseconds, suspect a host stall before the tree — read the other sessions' build dirs on the same volume by modification time per run window, and read a red entry's log before a targeted re-run overwrites it. Extended 2026-10-07: on the Linux dev host the homes sit on tmpfs behind the `target/e2e-home` link, so a stalled-start red is first a finding about the backing — read `test -L target/e2e-home && findmnt -n -o FSTYPE -T target/e2e-home/`, then stop and report it; never re-run for a green.
- 2026-10-04: A test that binds a Unix socket binds it under a short test-owned root made in `/tmp`, never under `TMPDIR`: under a long mutation-run `TMPDIR` the path passes `sun_path`'s 107 bytes and cargo-mutants' unmutated baseline fails before any mutant runs. [corrected 2026-11-15: every `viola-test-chan-` socket now binds under the short `/tmp` root, so `TMPDIR`'s length no longer reaches a test socket; the old rule kept `TMPDIR` near 60 bytes instead] Extended 2026-11-25: a live-reading script fired by hand under `--rehearse` points the wrapper's runtime dir under its scratch root, so that root is a short `mktemp -d` too, never a folder under the session scratchpad.
- 2026-10-07: The fake agent receipts the Enter that submits a prompt as a `key` line of its own (`0d`), ahead of that prompt's line, so after any send the receipt already holds one `key` per submitted prompt: wait for the awaited key by its hex, never for "a key line", and assert the whole ordered list.
- 2026-10-03: cargo-mutants copies the tree under `TMP`, and a deep `TMP` pushes the copy's build paths past the Windows path limit (`LNK1104` on every link): point `TMP` at a short dir, or run `--in-place` in a disposable copy. Extended 2026-10-04 (a Linux-host fact): on the Linux dev host point `TMPDIR` at a NOCOW (`chattr +C`) btrfs dir — `/tmp` there is a quota tmpfs too small for the copy, and cargo-mutants 27.1.0's reflink copy on COW btrfs drops the exec bit of prebuilt binaries. [retired 2026-11-08, census C-457 of doc:viola-0.2.0/census: the Windows `TMP` path-limit half is history, not a step; the Linux NOCOW half stands]
- 2026-10-09: A build's file hash is not a proof that two builds load the same code: the release file's hash moved with comment text alone, and an earlier build's bytes were not reproduced from the same source text. When a live reading was taken on an earlier build of the final tree, read each loaded section (`.text`, `.rodata`, `.data`, `.data.rel.ro`, `.eh_frame`, `.gcc_except_table`) from both files with `objcopy -O binary --only-section=<name>`, hash each, and record the pairs with the time; take two controls through the same script (a file against itself, a file against another program). Record a file-hash difference as not explained unless its cause was measured, and keep the earlier build's copy until the reading is taken (a live home on the tmpfs is gone at a reboot).
- 2026-10-10: Sweeping cargo-mutants' outcome lines: a pattern ending `in <function>` misses the whole-function mutants, whose text ends `with <value>` and names no `in`; and a mutation text with its function is not a unique key (two rows can share both, and an operator can stand twice in one function), so a row is pinned by its coordinate as well.
- 2026-10-10: Forecast a `windows-mutants` job's wall from its count of viable mutants, never from its file's size: in the root package each graded mutant costs about one whole pass of the root tests on `windows-2025` (about 100 s), and a host-excluded mutant is still built and tested before the harness leaves it out. [corrected 2026-11-06: no Windows or macOS target, CI leg or `windows-mutants.yml` remains — Linux-only since chunk 2026-11-05-linux-only-code-and-ci, the code recoverable at the tag `multi-os-final`: this entry is history, not a step] [retired 2026-11-08, census C-458 of doc:viola-0.2.0/census]
- 2026-10-10: On the Linux dev host the bare name `claude` can resolve to a newer CLI than the home is stamped for, so a live rig that needs the stamped version puts that version's install directory first on its host process's `PATH` and reads `claude --version` by path before its first start; a `viola revive` typed there with no `PATH` change runs the unstamped CLI. Extended 2026-10-20: `claude --mcp-config <configs...>` is variadic, so a rig that passes it gives the prompt on stdin with nothing positional after the option, and files the CLI's stderr privately, recording only its byte count and hash prefix — a start that exits early otherwise leaves no cause to read. Extended 2026-11-13: the newest installed CLI can move between a plan and its live proof (a `mise`-managed `latest`), so a plan entry naming a CLI version by literal is re-read against `mise ls claude` at the proof, and a newer install moves the proof only on the operator's word. Extended 2026-11-17: a plan's gate entry that names an installed CLI's path is read against the host's install before the plan's review card, since a `mise` install holds `<version dir>/claude` with no `bin/` and a guessed layout reads red only at the live round.
- 2026-10-11: On the Linux dev host `schema-check` (G4) reads kept homes only: a root test's home is removed when the test ends unless `AGENT_RUN_KEEP_HOMES=1` is set, so a chunk's `schema-check` gate entry reads the booted smoke home and whatever earlier homes stand, never the new cases' lines. A plan note must not say that entry validates them: the cases' own schema read and CI's G4 step do.
- 2026-10-14: A side effect added to a fake-agent turn (a spawned command, a replayed hook) goes after that turn's screen write, never between its Stop and the screen it draws: while it runs the earlier input box stays on screen, and a gate wait on a slower runner reads it as settled and types too early.
- 2026-10-20: `target/debug/viola` is a hard link cargo re-points per feature set, so a `fake-agent` build between a live rig's setup and its start swaps the binary under it: read the build's hash right before the start, and restore a ledgered build by `ln -f` from its `target/debug/deps/` artifact.
- 2026-11-14: A test-only recorder that replaces every off-list reply with a placeholder also hides why a live step failed: when a recorded live reply comes back refused, read that same granted step's raw reply once by hand before changing the code, then re-record through the recorder.
- 2026-11-17: A change to what the fake agent draws under `--screens` reaches `cli_verify`'s `viola verify --record` recorded-screen cases, which select by the stamped verify run rather than by the file touched, so a plan changing the fake's screens puts `cli_verify` in its gate block.
- 2026-11-18: Before a live round the token window is the rig's own check (its live arm refuses with under 20 minutes left), never a hand read of the real credentials file: a cap that lets the rig read that file once is broken by a second read, even one that keeps and writes nothing.
- 2026-11-19: A live entry's expect asserts a reading that can still fail, never a word the rig prints when it had nothing to read (`unread`, `none`): an atom on such a word turns a narrow measurement into a red that spends a start, so the word is recorded as read and its cause goes to a carry.
- 2026-11-19: `pre-push` runs every child under `env -i`, so `XDG_RUNTIME_DIR` is unset there and viola places its socket directory under the temp root: a test whose wrapper and client stand on opposite sides of a private temp root (a sandboxed child) reaches no socket — it probes for an absolute runtime dir outside the temp root and skips by a printed reason, never reds.
- 2026-11-20: A plan's non-leg entry that reads a file a round entry writes (a sha recorded before the start, read back after it) is red by construction in any block run before the round: fire the non-live entries by `--only` before the round and that entry after it, or key it to the round leg.

## Overflow from `AGENTS.md (USER:product-learnings)`
- Prompt text reaches viola only from stdin or `--file`, never from a leading-slash argument. [corrected 2026-11-06: the Git Bash reason left with the Windows code; the rule stands on architecture [CLI Conventions]]
- Every viola format carries `v` except process-log lines, whose version is their schema filename (`diag-line.v1.json`); readers skip and count unknown kinds and fields, and never use `deny_unknown_fields` on viola's own formats (mixed binary versions are real). [corrected 2026-09-24: the diag-line default-deny field list admits no `v`]
- Probe, baseline and gate a CI tool at the exact version CI pins — install that version on the host first; an older host tool accepts flags the pinned one rejects, so a plan written against it ships gate commands that cannot pass.
- A claim that reaches a wrap only through a relayed direction, with no artifact on disk behind it, is carried as a labelled HYPOTHESIS on the route, never written into a spec master as fact.
- A red stays open until its cause is known: a green re-run never closes it, and a red met during a chunk before its operator pass folds into that chunk through the phase's revision door, even outside its diff; a CI red read at the operator pass and measured as not the chunk's is pinned open on a named owner (testing.md, 2026-11-16). [corrected 2026-11-16: each rule names its moment, the wrap directive's reading]
- A count written into a master carries the rule that produced it (the pattern or the named list) beside the number, and a count found without one is read back to the sidecar entry that wrote it before it is amended. Extended 2026-10-16: a master states no test-case count at all — it names the functions, and the code's `#[case]` rows are the count. Extended 2026-10-26: a count a plan or research states is taken by its master's rule too, never by a wider listing.
- A planned step or master amendment that departs from a founder ruling is never a decisive lean or a card-confirm item: plan up to it, hold it behind a stop rule naming what counts as his word, and raise it at P4 as a fork; his answer covers only what the question shown to him named, never the wider item its number points to.
- A capability whose built surface falls short of its claimed acceptance is un-claimed with a dated note naming the gap and the route entry that owns it, never refined down to what was built so that it reads verified.
- A timestamp written into any record (a report's date, an evidence or journal stamp) is read from `date -u` at the moment it is written, never estimated or carried forward: the stamp-ahead hook refuses an estimate, and a script that fires no hook lands it unchecked.
- A builder session sets no scheduled wake, timer or reminder of its own: a leftover wake outlives its step and fires into a later window, where it can take the wheel and strand a dialog — wait on a background task's notification instead. Extended 2026-11-20: it stays binding while the session runs under the pinned product; only the product re-pin step, which the handoff names, can lift it.
- A master row's named exception grows by adding the new reading beside the named ones, never by folding them into a wider class («key names» for one named key): each name stands on a founder ruling, and a cell bound that cannot hold the addition is shown to whoever ruled, never met by dropping a name.
- While the running product is the pinned one, never print a compiled screen literal in a chat message: a transcript row quoting one refuses the driver's next send `input-not-ready`. Name the literal by its constant instead. After the product re-pin the rule narrows to the residual shape: a quote alone on its own line, or a code-block line holding only the label, still refuses.
