# Design validation — route draft

## Rewrite
- `Mixed-fleet board and console`: "agent kind on `list`, `--json`, MCP and the console" → "agent kind in `list --json` and MCP; the six board captions and the console's six-plus-`LAST` captions unchanged unless ratified"
  Reason: Per layout-templates §Surface: cli (decision/human-output-is-contract, decision/no-link-column, decision/shared-captions-fixed) and design-system §Iconography (decision/list-six-fixed-columns), a new human column is a ratified design change, so new fields go into `--json` first.
- `Generic send`: "unconfirmed `ok` without an emitter" → "`[  ] unconfirmable` readback mirror (JSON `confirmed:false`) without an emitter; never `read back`"
  Reason: Per design-system §Brand Identity (decision/no-success-before-confirmation) and §Anti-Patterns (decision/no-optimistic-send-confirmation), a send nothing reads back must print a closed readback word and never a bare success.
- `` `viola emit` lifecycle kinds ``: "closed per-kind schema on bounded stdin" → "hidden verb like `hook`: no `--help` row, no human output, no SGR; closed per-kind schema on bounded stdin"
  Reason: Per design-system §Surface: cli (decision/mcp-hidden-verb, contract/help-output/verb-groups, contract/cli-colour-decision-order/viola-hook), the `--help` verb groups are a fixed served-verb list, and a plugin-run verb has no human design surface.
- `Generic worker start`: "`--agent generic -- <program>` on run and open" → "`--agent generic -- <program>` on run and open, with open's closed flag allowlist, `--` word rule and per-verb usage updated"
  Reason: Per layout-templates §Surface: cli (contract/cli-verbs/open), `viola open` allows only a closed flag list and `claude` alone after `--`, so this chunk changes a human-output contract and must say so.
- `Revive and up per adapter`: "a closed word without resume" → "a new word added to `viola up`'s closed outcome words and `revive`'s fixed `unable:` / `hint:` pairs for an adapter without resume"
  Reason: Per design-system §Surface: cli (contract/viola-up-outcome/*, contract/viola-revive-refusals/order), `up` has exactly nine closed outcome words and `revive` has a fixed refusal set, so a new word has to be added to those lists.
- `Agent selection and kind`: "kind in snapshot and launch line" → "kind in snapshot and log; `viola run` stays silent while wrapped and its five automatic-verify lines unchanged"
  Reason: Per design-system §Brand Identity (decision/run-prints-nothing-while-wrapped) and §Surface: cli (contract/auto-verify-line/line-form), a start prints only one fixed automatic-verify line, so no new human launch line can appear.
