# Plans — what Phase 1 opened and what it did not

Pass 1 — route run `.andromeda/runs/2026-11-30T22-27-24-route/`, viola-0.3.0, one window (Phases A–1).

| Plan | Opened (sections or pages) | Not opened | A read clipped? |
|---|---|---|---|
| `doc:architecture` | §Project Intent · §Inherited Defaults · §Existing Scopes (empty) · key `crate-dependency-direction` · rows read whole by `get`: decision/send-confirmed-after-the-fact, decision/every-send-confirmed, decision/unconfirmed-delivery-not-delivered, decision/partial-gate-on-unverified-cli, contract/send-results/unconfirmable | §Design Philosophy · §Stack and Technologies · §Established Decisions (whole) · §Conventions · §Standard Contracts (whole) · §Occupied Resources · §Cross-cutting Patterns · keys `build-system`, `ci-cd-approach`, `deployment-model`, `project-directory-structure` · the sidecar (`--amendments`) | no |
| `doc:input` | none (heading list only) | every section · the sidecar | no |
| `doc:security-plan` | §Threat Model Summary · row decision/delivery-confirmation-trailing-tolerance (`get`) | §Authentication & Authorization · §Input Validation · §Data Protection · §API Security · §Dependency Security · §Bootstrap phases · §Secret Management · §Error Handling · §Security Anti-Patterns · §Security Decisions Log · the sidecar (no keyed-contract section) | no |
| `doc:design-system` | §Surface: console · rows decision/no-optimistic-send-confirmation, decision/no-success-before-confirmation (`get`) | §Brand Identity · §Color Palette · §Typography · §Spacing · §Depth Strategy · §Border Radius · §Motion · §Iconography · §Surface: web-spa · §Surface: cli · §Anti-Patterns · §Self-Validation Protocol · §Design Decisions Log · the sidecar (no keyed-contract section) | no |
| `doc:layout-templates` | §Surface: console | §Surface: web-spa · §Surface: cli · §Decisions Log · the sidecar (no keyed-contract section) | no |
| `doc:test-plan` | key `test-data-bootstrap` · row decision/unverified-cli-send-only (`get`) | §1–§2 · §3's preamble · keys `5-command-implementation`, `bootstrap-phases-derive-for-route-setup-project`, `log-format`, `pid-file`, `status-endpoint-shape` · §4–§12 · the sidecar | no |
| `doc:obs-plan` | none (heading and key list only) | §1–§12 · every key (`bootstrap-phases-…`, `heartbeat-ticks`, `log-file-location`, `log-format-json-schema`, `logging-stack`, `otel-sdk-init`, `product-mode-…`, `service-identity`, `snapshot-paste-to-ai-integration`, `trace-context-propagation`) · the sidecar | no |
| `doc:a11y-plan` | row decision/critical-path-send-readback (`get`) | §1–§12 · every key (`a11y-testing-tool-pick`, `bootstrap-phases-…`, `ci-integration`, `contrast-verification-harness`, `focus-management-test-harness`, `keyboard-test-harness`, `screen-reader-test-pattern`, `structured-violation-json-schema`, `wcag-criteria-mapping`) · the sidecar | no |

The 117-row `find --text confirm` listing (row ids and snippets, each line cut at the tool's width) opened no part:
only the rows named above were read whole.
