# Fan-out results — 2026-11-29-console-floor-keys-and-a-named-up

architecture: add 0 · set 2 · retire 0 · none 0 · ops-architecture.md
security-plan: add 0 · set 1 · retire 0 · none 0 · ops-security-plan.md
design-system: add 1 · set 4 · retire 0 · none 0 · ops-design-system.md
layout-templates: add 1 · set 0 · retire 0 · none 0 · ops-layout-templates.md
test-plan: none · ops-test-plan.md — reason: the report leaves every test-plan row true; window-reopen-proven-live not carried (the script unchanged)
obs-plan: add 1 · set 0 · retire 0 · none 0 · ops-obs-plan.md
a11y-plan: add 1 · set 2 · retire 0 · none 0 · ops-a11y-plan.md

The proposers' design-system key sets, the security set and the layout and a11y adds state, as fact, that `q` inside an
open prompt below the floor is dropped — the overseer's reading M1, PROVISIONAL (`inputs#I3` item 2), not the operator's
own F2 words. Main writes the rows on his words alone and M1 as one provisional row of its own (ops-main-*). No row
states M2 (a named `up` opening a terminal at the recorded directory of an instance ended this boot): the architecture
and design-system up rows name the selection alone, and the security cwd rows stay unmoved.

ops-architecture.md
decision/up-selection-rule · apply — check 1: the plan's expected entry names this change (accurate this-chunk addition, routine); the report's `pick` fact (fct-zj54an7r) · word: relayed verbatim by viola-overseer, 2026-11-28, inputs#I2 (F8 «Именованный up берёт любую», his dialog 2026-11-28T23:47:09Z)
contract/cli-verbs/up · apply — check 1: the plan's expected entry names this change; fct-ngbwhdea · word: relayed verbatim by viola-overseer, 2026-11-28, inputs#I2 (F8 «Именованный up берёт любую», his dialog 2026-11-28T23:47:09Z)

ops-security-plan.md
decision/console-editing-line-bounded · reject — check 3: «only Interrupt ends it, every other key counted unbound» states M1 (q in the editing line dropped) beyond his F2 words; main's own set in ops-main-security-plan.md

ops-design-system.md
contract/viola-up-outcome/not-taken · apply — check 1: the plan's expected entry names this change; fct-ngbwhdea · word: relayed verbatim by viola-overseer, 2026-11-28, inputs#I2 (F8 «Именованный up берёт любую», his dialog 2026-11-28T23:47:09Z)
contract/fleet-console-keys/confirm · reject — check 3: «every key but Ctrl-C is unbound» inside a prompt states M1 beyond his F2 words; main's own set in ops-main-design-system.md
contract/fleet-console-keys/answer · reject — check 3: states M1 as above; main's own set in ops-main-design-system.md
contract/fleet-console-keys/editing-line · reject — check 3: states M1 as above; main's own set in ops-main-design-system.md
contract/fleet-console-keys/below-the-floor · reject — check 2: the fact's home is layout-templates decision/console-keys-below-the-floor; the plan's entry names the unbound row for design-system, set in ops-main-design-system.md

ops-layout-templates.md
decision/console-keys-below-the-floor · reject — check 3: its rule states M1 («q in the list») and marks the whole row provisional over his own F2 words; main's own add in ops-main-layout-templates.md, his words standing and M1 a provisional row of its own

ops-obs-plan.md
contract/console-key-word/unbound · reject — check 2: the fact's home is layout-templates decision/console-keys-below-the-floor (the console-key word unbound stays of the closed set, obs-plan contract/diag-line-fields/console-key unchanged)

ops-a11y-plan.md
decision/console-no-key-trap · apply — check 1: the plan's expected entry names this change; fct-zj54an7r · word: relayed verbatim by viola-overseer, 2026-11-28, inputs#I2 (F2 «Только q, Ctrl-C, ресайз», his dialog 2026-11-28T23:42:59Z)
decision/console-editing-line-exception · apply — check 1: accurate this-chunk addition (routine): below the floor Enter and Escape no longer act on the editing line, fct-zj54an7r · word: relayed verbatim by viola-overseer, 2026-11-28, inputs#I2 (F2 «Только q, Ctrl-C, ресайз», his dialog 2026-11-28T23:42:59Z)
decision/console-below-floor-keys · reject — check 2: the fact's home is layout-templates decision/console-keys-below-the-floor

ops-main-layout-templates.md
decision/console-keys-below-the-floor · apply — check 5: the plan's expected entry (layout-templates · decision/console-frame-floor) raised by main, the frame-floor row's rule past its bound, so a row of its own in surface-console; fct-zj54an7r · word: relayed verbatim by viola-overseer, 2026-11-28, inputs#I2 (F2 «Только q, Ctrl-C, ресайз», his dialog 2026-11-28T23:42:59Z)
decision/console-q-below-the-floor-in-a-prompt · apply — check 1: the code's reading (fct-zj54an7r), the overseer's M1, state provisional · word: delegate viola-overseer, 2026-11-29, inputs#I3 item 2

ops-main-design-system.md
contract/fleet-console-keys/unbound · apply — check 5: the plan's expected entry, no proposer set it; fct-rc2mfsq6 · word: relayed verbatim by viola-overseer, 2026-11-28, inputs#I2 (F2 «Только q, Ctrl-C, ресайз», his dialog 2026-11-28T23:42:59Z)
contract/fleet-console-keys/confirm · apply — check 5: the plan's expected entry on his F2 words alone; fct-rc2mfsq6 · word: relayed verbatim by viola-overseer, 2026-11-28, inputs#I2 (F2 «Только q, Ctrl-C, ресайз», his dialog 2026-11-28T23:42:59Z)
contract/fleet-console-keys/answer · apply — check 5: the plan's expected entry on his F2 words alone; fct-rc2mfsq6 · word: relayed verbatim by viola-overseer, 2026-11-28, inputs#I2 (F2 «Только q, Ctrl-C, ресайз», his dialog 2026-11-28T23:42:59Z)
contract/fleet-console-keys/editing-line · apply — check 5: the plan's expected entry on his F2 words alone; fct-rc2mfsq6 · word: relayed verbatim by viola-overseer, 2026-11-28, inputs#I2 (F2 «Только q, Ctrl-C, ресайз», his dialog 2026-11-28T23:42:59Z)

ops-main-security-plan.md
decision/console-editing-line-bounded · apply — check 5: the plan's expected entry on his F2 words alone; fct-rc2mfsq6 · word: relayed verbatim by viola-overseer, 2026-11-28, inputs#I2 (F2 «Только q, Ctrl-C, ресайз», his dialog 2026-11-28T23:42:59Z)

ops-main-test-plan.md
decision/window-reopen-proven-live · reject — check 7: not_master type 4 — the clause retells how scripts/r4-up.sh is built, which the code holds; the row stays true as it stands, so nothing follows; his F7 answer settles the fact built, not that this master states it — named in founder-forks.md, the operator away

ops-main-architecture.md
decision/up-selection-rule · apply — check 1: the name cell left false by the landed rule set (cascade, the amended claim's wording) · word: relayed verbatim by viola-overseer, 2026-11-28, inputs#I2 (F8 «Именованный up берёт любую», his dialog 2026-11-28T23:47:09Z)
