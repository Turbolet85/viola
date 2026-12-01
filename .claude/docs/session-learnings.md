# Session Learnings

_This file is curated by `/wrap-session`. Learnings captured here are too detailed or specific for CLAUDE.md but worth preserving as reference material for future sessions._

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

See: `.claude/docs/services/{service}.md` (or similar cross-reference)
```

## Tier classification

This file is **Tier 3 — on-demand**. Claude reads it when explicitly needed (debugging, planning, reviewing patterns), not at session start.

Other tiers:
- **Tier 1** (always loaded) — universal safety rules in `CLAUDE.md` `USER:session-learnings` section (critical, short)
- **Tier 2** (path-triggered) — directives in `.claude/rules/*.md` `## Session Additions` sections (loaded when matching files touched)
- **Tier 3** (on-demand) — this file (detailed reference, lazy-read)

wrap-session classifies each learning into its tier automatically during curation (per its curation-tier-decision contract).

## Promotion

When this file grows beyond ~200 lines, `/wrap-session` suggests promoting some entries to topic-specific files (e.g., `.claude/docs/services/{service}.md` if the learning is about a specific service). Promotion is a user action, not automatic — wrap-session never moves entries without approval.

## Demotion from CLAUDE.md

If `CLAUDE.md` `USER:session-learnings` section gets too large (≥ 180 lines total CLAUDE.md), wrap-session suggests promoting old Tier 1 entries down to this file (Tier 3) to keep CLAUDE.md within size budget. This is also a user action.
