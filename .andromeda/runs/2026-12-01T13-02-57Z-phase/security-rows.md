# security-plan · the rows that bind 2026-12-01-launch-profile-per-adapter — picked 85 of 685 (57 by every draw) · rule any · pin 6315

## threat-model-summary · ## Threat Model Summary
decision/child-path-trust · Child processes trust PATH — Spawned child processes are whatever the calling process's PATH resolves to. · except: viola console's action children are viola's own executable, never a PATH lookup.
decision/cli-input-trust-boundary · CLI input trust boundary — CLI arguments, flags and environment are trusted as same-user invocation and checked by clap parsing, the ViolaName nutype, the closed model-word, effort-word and agent-kind checks and tolerant config.json parsing.
decision/parent-identity-env-stripped · Parent identity variables stripped from the child — The messaging token, socket and other CLAUDE parent-identity variables are stripped from the child's environment, and viola never stores a credential.
decision/run-pins-own-folder-first-on-path · Pinned folder first on the child's PATH — viola run puts the pinned copy's folder first on the child's PATH, while claude itself is resolved as a bare name on the calling process's PATH.
decision/verify-children-direct-spawn · Verify children spawned directly — viola verify's interactive claude children are each a direct spawn, never through a shell, under the R8 strip at a fixed 80×24, and paste only compiled literals; Run B's settings take a compiled accept literal, and the sender's prompt holds compiled literals and the composed uds address alone. · why: Ratified live rulings, each given after the widening was shown.
contract/wrapper-channel-methods/switch · wrapper channel methods · switch — Switches the driven session to a given model and effort: params {v, sender, model?, effort?}; replies ok with model and effort, or a refusal: human-typing, not-delivered turn-running, dialog-pending, no-session, child-not-ended or resume-failed, or unverified-cli; from is not read.
decision/data-classes · Data classes — viola's data falls into user content logged and sent over the channel, integrity-sensitive config that decides what code runs, a transient environment credential never stored by viola, and operational metadata whose only PII is the OS username in paths.
decision/flat-file-state-store · Flat-file state store — State is embedded flat files, ndjson append logs plus atomically replaced JSON snapshots, locked through sibling lock files under the viola home, with no database.

## authentication-authorization · ## Authentication & Authorization
decision/agent-kind-authenticates-nothing · Recorded agent kind authenticates nothing — The recorded agent kind is a self-recorded word in the snapshot and the event log, re-parsed through the closed kind on read; it authenticates nothing, grants no access and gates no frame.
decision/launch-pair-authenticates-nothing · Recorded launch pair authenticates nothing — The recorded model and effort are self-reported words and authenticate nothing.
decision/switch-ends-only-its-own-child · Switch ends only the wrapper's own child — A switch ends only the wrapper's own claude child, the one its own PTY handle holds, with no pid lookup, then resumes the session in place on the new pair.
decision/switch-refusal-order · Switch refusal order — A switch is refused in a fixed order, the first rung winning: human typing, a running turn (a send, or another switch standing from its request to the new child's session-start), a pending dialog, an unverified CLI, then no session; no refusal appends a line or ends the child.

## input-validation · ## Input Validation
decision/agent-contract-shared-validators · Dialog and typed-text validators in the contract crate — Dialog response parsing, the closed dialog kind, answer behaviour and agent kind enums and the typed-text line-ending normalisation live in the agent contract crate viola-agent, and adapters re-export them rather than declare their own. · why: An exception to shared validators living in the core crate.
decision/board-launch-pair-re-parsed · Board model and effort shown only when they re-parse — The board shows a recorded model only when it passes the model-word check and a recorded effort only when it passes the code-word check.
decision/claude-agents-read-fail-open · claude agents read bounded, fail open — The claude agents --json child is a direct spawn under the R8 strip, stdout capped and killed at 5 s, parsed tolerantly into rows or the closed failure words oversize or malformed, no upstream text crossing with a failure; a failed read leaves list's board unchanged and passes revive.
decision/claude-resolved-from-path · claude resolved from PATH — The claude executable is resolved from the calling process's PATH and its output is treated as untrusted and bounded. · why: a same-user trust and accepted risk
decision/config-cannot-disable-controls · Configuration cannot disable controls — No configuration value makes the dialog hold zero or unbounded or lifts the unverified CLI gate, and an identity-floor name in claude_env_keep has no effect.
decision/effort-word-check-in-agent-crate · Effort-word check in the Claude adapter crate — The effort-word check lives in the Claude adapter crate beside the claude flag literals. · why: An exception to shared validators living in the core crate.
decision/hyprctl-read-deadline · hyprctl child bounded by a deadline — The hyprctl child is resolved on the calling process's PATH and runs with null stdin and the named environment variables removed, the R8 strip's names on the wrapper's read, under a 5 s deadline at which it is killed and reaped; a deadline kill or a non-zero exit reads as unreachable. · guard: read_past_the_deadline_kills_and_reaps_its_child
decision/launch-flags-checked · Launch pair flags checked before anything is read — viola run's, revive's, adopt's and switch's --model must be a model word (1 to 64 bytes: a lowercase letter, then lowercase letters, digits, dots, dashes), --effort one of claude --help's five effort words, and run's --agent a closed agent word; a bad value is exit 2 before anything is read.
decision/launch-flags-refused-after-dashes · Launch pair flags refused after the dashes — viola run and viola revive refuse a --model or --effort flag, or its equals form, among the program words after the dashes, with one fixed usage line naming the two flags and echoing none of the caller's words.
decision/launch-pair-argv-crossing · Launch pair handed on the claude child's argv — The launch pair crosses onto the claude child's command line only as four separate argv elements, --model and its word then --effort and its word, of a direct spawn, never through a shell, after the plugin-dir flag and before the caller's words. · why: A ratified crossing; revive handing the recorded pair onto the resumed child's argv is a second ratified crossing.
decision/names-through-validated-type · Names through the validated name type — Every instance name taken from CLI arguments passes the validated name constructor.
decision/open-closed-argument-allowlist · viola open's closed argument allowlist — viola open takes only the name and the flags --parent, --role overseer|builder|worker, --cwd, --workspace, --model, --effort, --agent claude and --json, and the one word claude after the dashes; any other word, or a parent equal to the name, is exit 2 before any home read, log, pin or spawn. · guard: open_args_refuse_a_word_after_dashes_other_than_claude; open_refuses_a_word_after_dashes_and_reads_nothing
decision/open-terminal-direct-spawn · viola open spawns its terminal directly — viola open and viola up spawn the terminal program resolved on the calling process's PATH directly, never through a shell, with a closed argv of one element per value; open starts in it only the pinned viola run with claude, up only the pinned viola revive <name> --origin in the recorded cwd. · guard: open_argv_is_the_closed_argv_one_element_each; open_spawns_the_terminal_with_the_closed_argv
decision/parser-fuzz-scope · Parser surfaces in fuzz scope — Paste text validation, channel ndjson framing, the hook stdin parser, the claude agents output parser, the hyprctl reply parsers and the vt100 feed are in scope for fuzz and property coverage.
decision/refusals-hold-no-paths-pids-ids · Refusals hold no paths, pids or ids — No refusal line or hint holds the recorded directory, a pid or a logged id; revive --list prints only session-shaped ids.
decision/refused-text-never-stripped · Refused text is refused whole — A text holding a refused character is refused whole, never stripped, and the typed text is the only text a send uses.
decision/revive-strict-modes-before-use · revive checks strict modes before use — Both viola revive arms check the instance's files before any snapshot or log value is used, and the start arm also checks the home tree before its wrapper log; a refusal is exit 1 with no log and no child.
decision/run-resolves-absolute-program · run resolves its child program itself — viola run resolves its child program itself and hands the PTY an absolute path: a given path as given, a bare name looked up on PATH; a program not found is ProgramNotFound.
decision/shared-validators-in-core · Shared validators in the core crate — Input validators live in viola-core and every surface (CLI, MCP, wrapper) calls the same one. · why: so the CLI, MCP and the wrapper apply one identical check · except: The Hyprland seam's window Address validator lives in the seam crate, and the Claude transcript path shape check in the Claude adapter crate, which the hook and the wrapper both call.
contract/channel-frames/switch-params · channel frames · switch params — model and effort are each absent or a string passing its check, at least one given; neither half, a half of another type or one failing its check is -32602 with data null.
contract/config-json/claude-env-keep · config.json · claude_env_keep — An array of at most 32 names each matching ^CLAUDE[A-Z0-9_]*$; a bad value is rejected whole and reported as parse-rejected; an identity-floor name in it has no effect.
decision/bounded-readers-census · Every product reader bounded or named — Every product reader call is bounded in its statement or named as an exception, and each external boundary's bounded read has a named witness. · guard: product_readers_are_each_bounded_or_named · except: Reads of viola's own executable for the pinned copy are not external input.
decision/classified-snapshot-read-only · Classified snapshot read only — No product code calls the unclassified snapshot read; product reads go through the classified read or the log replay.
decision/claude-agents-resolved-from-path · claude agents resolved from the caller's PATH — list, revive's preflight, adopt's live-elsewhere check, the MCP list tool and viola console resolve claude for claude agents --json from the calling process's PATH and current directory; its output is untrusted and bounded by MAX_FRAME. · why: Same-user trust, an accepted risk; the MCP widening ratified.
decision/cli-names-through-name-check · CLI names through the viola name check — Every viola name argument on the CLI goes through the viola name check, one parser shared by the verbs.
decision/config-bad-value-handling · Bad config values — Configuration is parsed tolerantly under MAX_FRAME with its version checked; a bad value takes its key's default or is rejected whole, and is reported as parse-rejected.
decision/console-typed-text-as-data · Console hands typed text to its verbs as data only — viola console hands typed text to its verbs as data only: send's text on stdin unchanged, switch's words only as --effort= or --model= values never as flags, open's typed name as one argv element, and answer's body a closed behaviour word on stdin.
decision/home-strict-modes-before-read · Home strict-modes check before any read — --home and VIOLA_DIR are canonicalised and pass the home strict-modes check before any snapshot or ledger read.
decision/home-strict-modes-first · Home strict-modes check first — The home is resolved, canonicalised and passed through the strict-modes check before any state file is read, and a refusal reads and writes nothing.
decision/reject-dont-strip-paste-text · Reject, don't strip — A sent text that holds a refused character is refused whole; no refused character is ever removed and the rest typed.
decision/revive-trailing-words-as-argv · revive trailing words as argv — The words after -- in viola revive go to the child as argv elements of a direct spawn.
decision/state-reads-after-strict-modes · State files read after strict modes — Own state files are read only after the home strict-modes check at every entry point, and the snapshot read and log replay write no file.

## data-protection · ## Data Protection
decision/agent-kind-kept-to-snapshot-and-event-log · Agent kind kept to the snapshot and the event log — An instance's agent kind is kept only in the snapshot's launch member and the events log's launch lines; no reader shows it, and viola list, list --json, the MCP list item and the switch reply carry no kind.
decision/launch-pair-kept-to-snapshot-and-event-log · Launch pair kept to the snapshot and the event log — An instance's launch pair is kept only in the snapshot's launch field and the events log's launch lines, one at start and one per switch, never in the user's Claude settings; log-only with no span, process-log line or terminal byte, it leaves only through list --json and the MCP list item.

## dependency-security · ## Dependency Security
decision/scheduled-fuzzing · Scheduled fuzzing — The scheduled workflow runs each fuzz target for 120 seconds on the pinned fuzz nightly and uploads the fuzz artifacts on failure.

## bootstrap-phases-derive-for-route-setup-project · ## Bootstrap phases (derive for route / setup-project) · twin bootstrap-phases
decision/error-display-no-upstream-text · Error messages carry no upstream text — The Display output of the product error enums never interpolates upstream text or absolute paths.
decision/never-log-claude-values · CLAUDE values never logged — CLAUDE_CODE_MESSAGING_TOKEN, CLAUDE_CODE_MESSAGING_SOCKET and every other stripped CLAUDE* value are never written to any log, diagnostic, snapshot, events.ndjson or fixture.
decision/no-paths-in-error-output · No paths or type names in error output — Absolute paths, which carry the OS username, and internal type names never go to CLI --json error output, MCP isError results or channel error.data. · why: the OS username is the only PII in scope
decision/nutype-input-validation · nutype for input validation — Input validation uses nutype, already in the stack; no new validation library is added, and validated names are enforced at the CLI, MCP handlers and channel link and unlink params. · why: arch rejected garde and validator
decision/user-content-only-to-diagnostics · User content only in diagnostics — Outside the content-carrying contract payloads, user content, tool input and drift reports go only to the instance diagnostics, never to stderr, CLI --json errors, MCP isError results or channel error.data. · except: events.ndjson, wait and last results and hook.dialog carry content by design

## secret-management · ## Secret Management
decision/claude-credentials-stripped-from-child · Inherited CLAUDE credentials stripped from the child — The inherited CLAUDE* credentials stay only in the viola run wrapper's environment, are removed from the child by an exact-name strip that always strips the identity floor, and are never serialised into events, snapshots, diagnostics or the ledger.
decision/credential-strip-by-name-only · Credential strip reads names only — The environment strip handles variable names only and never reads a variable's value. · except: viola verify and the start of run, revive and adopt read the value of CLAUDE_CONFIG_DIR, only when claude_env_keep keeps that name, to choose the Claude config holding the trust record.
decision/env-not-config-channel · Environment variables are not configuration — Environment variables are never a configuration channel for the product. · except: viola verify and the start of run, revive and adopt read CLAUDE_CONFIG_DIR's value, only when claude_env_keep keeps that name, to choose the Claude config holding the trust record.
decision/inherited-credentials-never-serialised · Inherited credentials never serialised — Inherited CLAUDE* credentials stay only in the wrapper's environment and are never serialised into events, snapshots, diagnostics or the ledger.
decision/messaging-credentials-are-secret · Messaging token and socket are secrets — The inherited CLAUDE_CODE_MESSAGING_TOKEN and CLAUDE_CODE_MESSAGING_SOCKET count as secrets.
decision/no-stored-secrets · No stored secrets — There are no stored secrets in v1, and environment variables are not a configuration channel. · except: the test-only seams compiled out of release, list's colour facts, XDG_RUNTIME_DIR for the socket directory, and CLAUDE_CONFIG_DIR's value for verify and the start of run, revive and adopt when kept
decision/non-identity-hook-names · Four hook names are not identity names — CLAUDE_PLUGIN_ROOT, CLAUDE_PROJECT_DIR, CLAUDE_ENV_FILE and CLAUDE_PLUGIN_DATA, names the CLI adds to a hook, are known and not identity names: they stand off the identity floor and are read only by verify's env reading. · why: Ratified; the prefix rule already removes them when inherited outside the persistent set.
decision/r8-claude-env-strip · R8 CLAUDE environment strip — Every inherited CLAUDE* name is removed from the child except a name in claude_env_keep, and the identity floor is removed whatever that set says; the strip and logs handle names only, never values. · why: Ratified. · except: verify and the start of run, revive and adopt read CLAUDE_CONFIG_DIR's value, only when claude_env_keep keeps it, to choose the Claude config of the trust record; else the user HOME's .claude.json.
contract/claude-child-process-start/env-kept · process-start claude-child line · env_kept — Names the kept environment names, never a value.
contract/claude-child-process-start/env-stripped-known · process-start claude-child line · env_stripped_known — Names the stripped environment names, never a value.
decision/env-probe-names-and-counts-only · Verify stamp's env probe holds names and counts only — The verify stamp's env probe holds names and counts only (read, added, unknown, other count, unshaped), never a value, and names kept by claude_env_keep are removed before it is written. · guard: merge_stamp_writes_the_env_block; kept_name_reaches_no_stamp_or_record
contract/artifact-canary-scan-classes/claude-stripped · artifact canary scan classes · claude-stripped — The scan fails on any stripped CLAUDE* canary needle.

## error-handling · ## Error Handling
decision/error-messages-interpolate-nothing · Error messages interpolate nothing — Product error types carry fixed Display messages with no path or payload interpolated. · guard: thiserror_messages_interpolate_nothing
decision/fixed-error-display-messages · Fixed error display messages — Every product error type's Display uses fixed messages, and variant fields holding paths or payloads are excluded from Display.
decision/sanitised-external-errors · Sanitised external error responses — Errors returned to channel clients, CLI --json and MCP drivers carry no anyhow context chains, absolute paths, upstream text, serde_path_to_error paths or values, or internal type names.
decision/cli-frame-verbs-strict-modes-first · CLI frame verbs check the instance first — CLI send, wait, last, answer, pause, release, link, unlink, focus and switch run the instance strict-modes check before any frame or compositor read; a refusal exits 21, opens nothing under the home and writes no line.
decision/every-error-writer-named · Every product error writer named — Every error body is enumerated with its writer and witness, with named exclusions; an unnamed product error writer fails the census. · guard: product_error_writers_are_each_named
decision/home-tree-strict-modes-before-log · Home tree checked before any log opens — viola run, revive's start, adopt's start and verify run the home tree's strict-modes check before their log opens; a refusal exits 1 with the home or instance pair, opens no log, writes no line and starts no child.
decision/run-refuses-socket-dir-before-start · run refuses a bad socket directory first — viola run, revive's start and adopt's start refuse a bad socket directory before any snapshot, child or bind: exit 1 and one process-exit with detail socket-dir-refused.
decision/stderr-never-log-floor · stderr honours the never-log floor — stderr never carries upstream text, tool input, drift-report values or any other value on the NEVER-log floor.

## security-anti-patterns-never-do-these · ## Security Anti-Patterns (NEVER do these) · twin security-anti-patterns
decision/control-check-on-decoded-chars · Control-character check on decoded characters — The control-character check runs over decoded characters, never raw bytes. · why: Valid UTF-8 continuation bytes would otherwise be misread as C1 controls.
decision/controls-not-switchable · No config, env var or flag switches off a control — config.json, a VIOLA_* environment variable or a CLI flag never switches off any security control (the socket-directory check, the peer or server verification, the home strict-modes check, validate_paste_text). · why: environment variables are not a configuration channel · except: the carve-outs, the two test-only seams and the terminal colour facts, switch off nothing
decision/instance-path-from-validated-name · Instance paths only from validated names — An instance directory is joined only with a string that came out of ViolaName validation, including MCP target, link and unlink params and notify events.
decision/new-env-read-needs-log-entry · New seam or environment read needs a log entry — No further test-only seam or environment read is added without its own Decisions Log entry.
decision/no-absolute-paths-in-external-errors · No absolute paths in external errors — No external error ever exposes an absolute path.
decision/no-messaging-secrets-in-outputs · No messaging secrets in any output — CLAUDE_CODE_MESSAGING_TOKEN, CLAUDE_CODE_MESSAGING_SOCKET and any R8-stripped CLAUDE* value are never written to any log or stderr, events.ndjson, snapshots, diagnostics/ or fixtures.
decision/server-side-revalidation · Wrapper re-validates every input — MCP schemas and client-side CLI checks are never trusted alone; the wrapper re-runs name validation, closed-enum deserialisation and paste-text validation.
decision/never-refuse-line-breaks · Line breaks and tabs are allowed — LF, CR and TAB are never refused, and a text with content is never refused for holding them. · why: Multi-line relays, plans and answers are normal.
decision/refusals-never-block-human · Security refusals never block the human — Security refusals go only to automation (send/answer), never to the human, and hooks fail open. · except: The fleet console shows a refused action's refusal to the human who typed it: the refusals shown are the verb's own lines, with no origin change.
decision/refuse-control-characters · Refuse control characters, never strip them — A send text or answer free text holding any C0 control other than LF, CR and TAB, DEL or any C1 control is rejected with control-character and never typed into the PTY nor silently stripped. · except: send typing CR LF pairs and lone CRs as LF and dropping trailing CR and LF after validation is not stripping.
decision/snapshot-written-only-by-wrapper · Only the instance's wrapper writes its snapshot — No process other than the instance's own wrapper writes instances/<name>/snapshot.json. · why: the endpoint in it decides where clients connect

## security-anti-patterns · ## Security Anti-Patterns (NEVER do these) · twin security-anti-patterns-never-do-these
decision/no-control-switch-off · No switch turns off a control — No config file, environment variable or CLI flag switches off the socket-directory check, the peer or server verification, the home strict-modes check or the paste text validation. · why: environment variables are not a configuration channel, and the home variable is set by a child any same-session agent can influence · except: the two fake-agent test seams for pump delay and hook panic, present only under the fake-agent feature and switching off nothing
decision/test-seams-fake-agent-only · Test seams only under the fake-agent feature — An environment test seam exists only under the fake-agent feature, is absent from every release build and switches off nothing; another seam or environment read needs its own Decisions Log entry.

# security-plan · its absences, names and overviews, whole

## security-plan-viola · (above the first heading)
overview/security-plan-viola — viola is a local CLI binary with a local IPC channel, a stdio MCP server and a Claude Code hook contract, with no public network surface. Its IPC, filesystem and PTY controls stand in for the auth, database and API concerns of a web stack.

## threat-model-summary · ## Threat Model Summary
absence/hosting — Hosting or containerised deployment of any kind
absence/model-api-calls — Model API calls of its own; the subscription credentials belong to the unmodified claude CLI
absence/outbound-network-calls — Outbound network calls made by viola itself
absence/public-network-listener — A public network listener or public internet API
absence/regulated-personal-data — Payment, health, children's or multi-user personal data of any kind
absence/release-and-deploy — A release, signing or deploy stage with release artefacts
absence/release-stage — A release, signing or deploy stage in v1
absence/remote-access — Remote or phone access to viola
absence/secrets — Secrets of any kind in v1
absence/third-party-personal-data — Collection of personal data from third parties
absence/websocket — WebSocket or polling endpoints

## authentication-authorization · ## Authentication & Authorization
absence/accounts-and-passwords — User accounts and passwords
absence/user-accounts-passwords — User accounts with passwords

## input-validation · ## Input Validation
absence/database — A database or query language
absence/file-upload — A file upload surface
absence/webhook — A webhook surface
overview/input-validation — Viola validates untrusted data at every point where it enters. Two validation regimes apply: tolerant parsing for external payloads and versioned-tolerant parsing for viola's own formats, with the security floors holding in both. Shared validators live in one core crate, so the CLI, the MCP server and the wrapper all call the same function.

## data-protection · ## Data Protection
absence/key-management — Keys at rest and their management

## bootstrap-phases-derive-for-route-setup-project · ## Bootstrap phases (derive for route / setup-project) · twin bootstrap-phases
absence/stored-secrets — Stored secrets in v1

## secret-management · ## Secret Management
absence/secret-manager — A secret manager, and so any secret access auditing

## error-handling · ## Error Handling
absence/external-error-reporting — An external error reporting integration

## security-anti-patterns-never-do-these · ## Security Anti-Patterns (NEVER do these) · twin security-anti-patterns
absence/user-accounts — User accounts or login endpoints
