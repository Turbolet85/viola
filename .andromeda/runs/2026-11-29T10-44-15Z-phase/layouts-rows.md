# layout-templates · the rows that bind 2026-11-29-up-after-a-graceful-shutdown — picked 15 of 248 (8 by every draw) · rule any · pin 5677

## surface-cli · ## Surface: cli
decision/board-vs-strip · Board versus strip verbs — `viola list` shows the whole bay, `viola up` re-opens the whole fleet or the instances it names, `verify`, `plugin install` and `console` name no strip, and every other verb a person runs acts on one strip named by its `ViolaName`, the console running those verbs on its selected row.
contract/cli-global-flags/home · CLI global flags · --home — `--home` is the same on every verb.
contract/cli-verbs/run · CLI verbs · viola run <name> -- claude — Passthrough; on a verified CLI the start writes the claude CLI's trust record for an untrusted session folder, flag only, so no trust dialog stands and no key is typed; prints nothing while the child runs, nor at a switch's respawn of the child.
contract/cli-verbs/up · CLI verbs · viola up [<NAME>...] [--dry-run] [--json] — Re-opens the fleet after a reboot: each candidate instance is revived in its own terminal at its recorded working directory, parents before children, and instances already live are skipped; it is CLI-only, with no MCP tool and no channel method.
contract/run-revive-start-json/internal-error · viola revive --json start refusals shared with run · internal-error — A program not found or an error of the start itself prints one exit-1 document with this code, stderr empty; a child-pump error prints no document, the child having held the terminal.
contract/viola-wait-output/turn-ended · viola wait output · turn-ended — `turn-ended  <name>  <ts>  cursor <n>` on stdout; every kind without a dialog_id takes the turn-ended form.
decision/human-output-is-contract · Human output is a contract — The human columns and words are stable; new fields go into `--json` first, and adding a human column is a design change, not an implementation choice. · why: LLM drivers may read the human output.
decision/plain-output-modes · Plain output modes — Under --json, a non-TTY, NO_COLOR, TERM=dumb and the viola run / viola revive passthrough the cli prints no colour, no non-ASCII glyph and no cursor control.
decision/turn-ended-not-send-outcome · turn-ended is not a send outcome — `turn-ended` is never reported as a send outcome; it is the result of `viola wait`.
contract/cli-exit-codes/json-form · CLI exit codes · --json form — Under `--json` the same outcome is one document on stdout, with no stderr line and no hint text.
contract/cli-json-mode/one-document · CLI --json mode · one document — Under --json each verb prints exactly one document on stdout (`{"v":1,"ok":…}`, or the exit-21 / wrapper-fault document) and nothing on stderr.
contract/cli-verbs/switch · CLI verbs · viola switch <name> [--model <MODEL>] [--effort <EFFORT>] [--json] — Switches a running wrapped session to a new model and effort in place, resuming the same session id; at least one of --model and --effort is required, else a usage error, exit 2; it exits 0, 10, 12, 13, 14, 20 or 21 and writes nothing to the user's own settings.
contract/cli-verbs/wait · CLI verbs · viola wait <target> — Returns one turn-boundary result, with no spinner.

## surface-console · ## Surface: console
decision/console-board-read-off-loop · Console board read off the key loop — The terminal fleet console reads the board on a thread of its own and takes the newest finished read at each poll, never waiting for one, so a key lands while a board read is held; a log grown in place is read from its kept offset and a replaced log is read whole. · provisional
decision/console-fleet-body-lines · Console fleet drawn as body lines — The terminal fleet console draws the fleet as body lines between its title line and its key line, the board's rows in the board's forest order and indent, then its gone rows by name before the unwrapped separator; no other surface draws a gone row.

# layout-templates · its absences, names and overviews, whole

## surface-web-spa · ## Surface: web-spa
absence/web-surface — A web surface: viola renders no page

## surface-cli · ## Surface: cli
absence/cli-deep-links — Deep links or URL coupling in the CLI
