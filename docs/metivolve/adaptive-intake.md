# Adaptive first-turn CEO planning

November 28, 2026. This is an incremental change to the existing owner planning
API and building interface, not a second scheduler, model pool or application.
The full [platform requirements](requirements.md) remain open.

## Behavior and compatibility

When the connected harness reports `adaptive_initial_planning: true`, the building
shows **Let the CEO propose acceptance criteria (experimental)**. It is unchecked
by default and resets for a new conversation. Selecting it adds
`initial_planning: "adaptive"` to the initial **Plan with the CEO** request.
The CEO can propose testable criteria and
staffing from sufficient task data, or ask for genuinely missing information.
There is no client-selected model, agent count or workflow. The normal local
planning policy, catalog, source validation and revision admission still apply.

The default interface, legacy clients and older connected harnesses omit this
optional field and retain
the existing mandatory first clarification when structured owner criteria are
absent. Explicit owner criteria continue to be retained verbatim. Unsupported
values and adding this mode to an already-started legacy conversation are denied.
The server retains the selected mode across later turns and repairs.

Example, through the existing authenticated owner transport:

```json
{
  "message": "Describe the requested local outcome and supplied facts here.",
  "expected_revision": 0,
  "initial_planning": "adaptive"
}
```

Send this to `/api/companies/{company}/planning/{new-planning-id}`. Existing
attachments, typed task input, component selections and constraints remain
supported. Follow-up clarification requests use the returned revision and need
not repeat the initial mode. The existing exact-source/cache and eligible RAG
paths run before general planning. A mode flag never grants tools or changes the
original objective, owner-provided criteria or task authority.

Proposed criteria remain model proposals when the owner supplied no structured
criteria. They are not silently inserted into `task_request.input.proposed_acceptance`.
Normal independent architecture review, frozen intake review, exact-digest owner
approval and current runtime grants remain separate gates. This change does not
create or approve a worker job. Native independent review checks criterion-stage
coverage; coverage is not proof that generated criteria fully capture the original
objective or that a task has been completed.

## Complete catalog factoring

The first native checks exposed a real default-prompt failure: the ordinary
planning catalog exceeded the configured 32,768-token window. The backend rejected
both requests before generation at 36,010 and 35,917 prompt tokens. Their original
negative records remain retained; no context limit or model policy was enlarged.

For ordinary planning without fixed source attachments, the existing catalog factors repeated
closed JSON Schema fragments into catalog-local `$defs` references. Every tool,
field, description, operation and existing reference remains recoverable. Schema
positions alone are visited; `const`, `enum`, defaults and examples remain literal.
Dialect/resource scopes, booleans and pre-existing definitions are preserved.
The native registry and worker contracts remain unchanged. The ordinary complete
catalog shrinks from 128,789 to 94,667 serialized bytes. Independent recursive
expansion in the regression test reconstructs the original catalog exactly.
Default clarification behavior remains unchanged. Attached graphs retain their
existing filtered prompt representation; no registry contract is rewritten.

This is metadata compression, not a tool preselection, permission grant, task
classifier, text-only workflow or larger inference allowance. A normal initial
ready proposal uses the already-existing 1,024-token planning allowance; legacy
mandatory-question turns keep their 256-token allowance. Existing fit checks,
budget adaptation and output/schema validators still run.

The optional initial mode is included in new strategic continuation contracts.
Legacy continuation contract hashes omit the absent field, preserving retained
commands rather than silently migrating their hashes.

## Validation and current limits

The original unsupported-field regression failed before implementation. Current
checks pass: 533 harness tests, with 27 opt-in tests still ignored; strict offline
workspace/all-target Clippy; rustfmt; the frontend unit checks and production
build. Original planning/catalog assertions were preserved. Actual building DOM
checks with explicitly simulated replies verify the unchecked default, explicit
opt-in, unsupported-harness hiding, follow-up requests, reset behavior and the
existing review gates. They are
not evidence of native inference or task completion.

Fresh Python checks also pass across 179 first-party files: Ruff safe fixes,
formatting, Pyright standard, all Mypy groups and 318 unit tests in the existing
media/document environments. Before/after Python hashes are identical. No lint
rule, import path, checking environment or dependency was weakened or changed.
A live VS Code inspection found eight stale Rust diagnostics and no Python
Problems; refreshing Rust analysis cleared those diagnostics.

The 90-second model diagnostic after factoring was interrupted while the native
backend reported processing 20,480 prompt tokens, 72% of prefill. Its preserved
state is uncertain, with no completed reply or full usage receipt. Its owned
process group required forced cleanup. It is not a passing latency result and
was not automatically replayed. A separate extended diagnostic uses the same
tasks, criteria, model policy and two-call cap with explicitly different observation
bounds. Both actual local replies completed: 56,791 input and 754 output tokens,
$0 reported provider fees, 227.459 seconds including lifecycle. The clear task
produced a valid first-turn ready proposal. The underspecified request,
“Summarize the report,” also produced a ready proposal rather than the required
question: **the frozen native qualification failed**. No worker was approved or
started, and this result is the reason adaptive intake remains optional.

The frozen native reporter also looked only at top-level audit receipt fields;
successful `Reply` records reside under `response`. A read-only reconciliation
recovers both native receipts and delivered packet hashes, without another model
call or changing the frozen goals, oracles or verdict. The original report and
canonical report both retain the missing-information failure. Two cache/source
requests required zero model calls; repeated completed planning submissions were
rejected without further inference. This is planning evidence, not task completion.

A separate real default-path check on the final binary passed: the unmodified
request “Summarize the report” received a question asking for the source and
format. It retained the 256-token legacy allowance and no adaptive-mode flag.
The native receipt reports 28,223 input/79 output tokens, $0 provider fees and
normal owned shutdown; a repeated request caused no extra inference. This is
host-forced first-turn clarification, not evidence that adaptive clarification
has been qualified. Final browser tests cover default-off, explicit opt-in and
an older harness, plus the unchanged existing review smoke.

A fresh OS process also recovered the earlier completed legacy continuation.
All rows in seven canonical tables, including all audit/architecture/worker/review
and reservation records, remained unchanged. There were no new native dispatches
or jobs, and the old source snapshot remained unchanged.

Use the existing `npm run company` command. Enter tasks at the displayed URL,
normally <http://127.0.0.1:8788/?autoconnect=1>, through **Plan with the CEO**.
The launch terminal follows actual persisted events. The incumbent older sealed
service was preserved during development; current-source private-process checks
are distinct from activation in that service.

The missing-information decision needs further independent qualification; no
keyword rule or fixed agent workflow was added to make that case pass.
Initial ready-plan assessment/continuation still needs an admitted durable command
identity and explicit uncertain-state recovery before automatic handoff is enabled.
No blanket native tool-planning competence, automatic first-submission completion,
in-flight crash recovery, broader platform qualification or deployment is claimed.

All eleven unchanged offline integration checks pass. Exact reports, native
failures and scope limitations are in [the evidence](../evidence/adaptive-intake-2026-11-28.json).
The DOM regression is reproducible as `node scripts/ceo-initial-browser-smoke.mjs`
with a current owned harness origin and an ignored evidence output directory as
its two arguments. It intercepts planning/approval mutations and never proves
native task completion.

Final DOM review reproduced a separate first-turn interface bug: a delayed reply
could restore the prior transcript after an authentication change. The new
regression first failed on the actual leaked simulated transcript. Submission now
freezes company/session/revision/origin/authentication, rechecks it after file
preparation and ignores stale replies/errors. Context changes also reset the
optional mode. The same DOM oracle, original review smoke, UI units and build
pass after the fix. This does not claim cancellation of already-authorized native
work; the server journal remains its owner.
