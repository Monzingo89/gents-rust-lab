# Shared call accounting for company reasoning

The actual CEO text task in [model observations](model-observations.md) exposed
an enforcement gap: coordination workers and independent completion reviewers
used native inference without reserving their attempts in the owner-approved
run-wide ledger. Their finite graph limits did not enforce `max_model_calls`.
The original completed run and its uncharged history remain unchanged.

## Current dispatch boundary

`crates/harness/src/inference_budget.rs::admit` now shares the ordinary model-call
reservation, event and typed budget-stop handling with
`coordination/company.rs::ObservedWorkers` and
`coordination/review/observed.rs::ObservedReviewer`. The configured repository
root is passed explicitly. No container, registry, provider, model policy, queue,
trait, dependency or separate counter is introduced.

Each observer generates its existing call UUID, then commits the existing
`inference_attempt_reservations` entry before publishing `call_started` or
entering native completion. The actor and phase in the ledger match the actual
observer events. Preparation errors, failed inference, crashes and later event
persistence failures do not refund committed attempts. Native task and vision
callers retain their existing reservation API and authority contracts.

Exhaustion publishes `inference_budget_denied`, records the existing typed
`inference_budget_stop` and stops the shared cancellation token. The run lifecycle
already distinguishes this from operator cancellation as `budget_exhausted`.
An independently reviewed completion is still mandatory; a candidate cannot
become a completed task because review was denied. Existing pending journal rows
remain uncertain and cannot automatically replay. A reservation records an
attempt, not tokens, provider execution, cost or acceptance.

Standalone native benchmarks keep their original contracts and evaluators.
The CEO still proposes staffing, topology and models through the existing policy;
host accounting cannot choose another model or enlarge the frozen allowance.
The two company adapter files are protected from the existing model source-patch
capability because they now contain dispatch enforcement.

## Historical records and migration

New code must not silently renew an old run's allowance. Before company reasoning
resumes, it validates matching durable reservations for recorded coordination and
reasoning-acceptance dispatch UUIDs, actors and phases. Cross-company/run,
duplicate, missing and mismatched identities fail closed. Pending or completed
reasoning journal rows without enough recorded dispatch history also stop resume.
The existing shared approval verifier validates a finite owner-frozen allowance.

There is **no automatic backfill or deletion**. An old budgeted reasoning run with
missing debits reports that reconciliation is required and refuses further
company reasoning. Its intake, original criteria, receipts, journals and history
remain available. Intake without an explicit `max_model_calls` retains its
existing unbudgeted contract; this does not grant execution authority.

Migrating historical attempts needs a separate, evidence-bound procedure that
preserves uncertainty and original dispatch identities. It must not fabricate
native execution, change the approved intake, refund attempts or treat old
model prose as proof. This increment does not establish retrospective accounting
for every native/private consumer or repair the older running sealed service.

## Verification scope

The observer regression uses deliberately missing model files: an attempted
worker preparation consumes one reservation, and the reviewer is denied before
native completion. No inference or model competence is claimed for that fixture.
Three other new cases check original reservations across connections, shared
native/worker/reviewer consumption, duplicate and foreign identities, unmatched
pending/completed journals, and the unchanged absent-ceiling contract. The
original budget assertions and checks remain intact.

The private trial controller separately freezes two new owner approvals using
the previously native CEO-selected plan and accepted architecture. It requests
one call to test denial, then a separate eight-call job to test charged worker
and independent review. Those are accounting trials, not new autonomous planning
or a rewritten earlier oracle. Actual results, failures, check commands and
cleanup are recorded in [the evidence](../evidence/reasoning-budgets-2026-11-28.json).

Both real cases passed. The one-call job charged its worker, denied the reviewer
without dispatch, retained a pending review and stopped as `budget_exhausted`.
The separate eight-call job charged exactly two matching observer UUIDs and
completed after independent native review. Its output was exactly: “The Cedar
rehearsal is scheduled for Tuesday. The Harbor checklist remains under review.”
No task requirement, model choice, original plan, judge verdict or grant was
changed to obtain this result. The new cap-eight intake digest matches the prior
cap-eight intake; the cap-one job has its own frozen approval and run identity.

The three fresh native replies reported 1,825 input/345 output tokens and $0
provider fees. The largest resident-memory sample was 19,879,952 KiB; peak memory,
GPU allocation, electricity and development costs remain unknown. The owned
trial exited cleanly without forced shutdown; all three observed backends and
their model listener stopped. The incumbent older service remained available.

Final validation passes: all 520 harness cases, strict workspace/all-target
offline Clippy, rustfmt, 149 native library/governance/queue/workspace cases,
the existing actual-HTTP budget/restart smoke and all eleven fixed offline
integrations. All fifteen Python static groups pass for 179 first-party files;
318 Python unit tests pass, with the 32 affected tool/source tests rechecked
after adding the two protected paths. Ruff safe fixes and formatting produce no
additional Python changes. No checking configuration, Cargo membership,
dependency, model roster, original evaluator or original assertion was weakened.

Retained failures include my early test-fixture compilation/path mistakes and
the compatibility error caught while extracting the existing reservation API;
the native-task/vision API was preserved. With the corrected fixture, removing
the two new observer reservations reproduces the missing-ledger failure. The
current observers pass. Two original-limit native test-startup timeouts are
retained; a sample observed `_dyld_start` before the library tests began. The
identical final command passed in 82.842 seconds under its original 180-second
limit. The cause of the intermittent startup delay remains unresolved.

All 22 platform requirement sections remain active. A successful small text case
does not establish general model quality, all scenario A–J qualifications,
unattended planning, dynamic provisioning, or production readiness.
