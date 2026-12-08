# Image crop publication boundary

The prior actual CEO attempt captured a real page, then supplied an incorrect
source hash to the crop tool. The crop rejected that hash before computation or
publication. The generic registry nevertheless wrapped the rejection as an
uncertain external write; execution asked the owner to reconcile a crop that
had never started. The retained negative is documented in
[native arguments](native-arguments.md).

## Change

`image_asset:crop` now uses the existing `service::detached::DetachedCall`
admission/compute/finish lifecycle. It does not add a registry, executor,
workflow, model policy or dependency-injection container. The image operation
supplies its existing pixel worker and confined-file operations.

Preparation validates the native contract, reads and hashes the actual source,
checks the caller's exact expected hash, and admits a new PNG destination.
Pixel computation runs outside the database writer transaction. Before publishing,
the shared service rechecks policy revision, grants, job state and parent
approval; the image operation rechecks the workspace, current source hash and
new destination. Frozen owner inputs and descriptor-relative no-replace writes
remain enforced.

The domain marks the first possible workspace publication immediately before
`create_bytes`. Returned failures before that marker retain their precise
rejection; failures after it retain uncertain-write context and their original
root cause. A process crash after durable dispatch still requires reconciliation;
the in-process marker does not prove absence after a crash.
A missing output is never inferred after publication may have begun, and no
failed call is automatically replayed. Existing SDK callers keep their
conservative dispatch boundary.

The public `Tool::execute` implementation still performs real inspect/crop
operations. Registry inspection keeps its read-only behavior, including reading
an approved source after a job has stopped. Tool names, input/output shapes,
model selection, staffing, budgets and task acceptance are unchanged.

## Regression scope

The original real-pixel test is retained. Additional tests cover an incorrect
source pin, a source changed after preparation, frozen owner destinations,
read-only inspection after cancellation, and a failed completion audit after a
real crop was written. Service tests cover policy/approval changes and
cancellation between preparation and publication, computation failure, failure
after the publication marker, and release of the writer lock. These checks
establish failure/control-flow behavior; they do not establish object identity
or a successful item-research task.

The initial negative regression run and a test-fixture observation failure are
retained with the final checks. Two initial failures reproduce the wrong-hash
uncertainty and missing revalidation boundary; a third used an overly exact
frozen-input error phrase, corrected to accept the existing denial wording.
The later fixture failure attempted to open a new authorized
connection after deliberately revoking approval; its observation now uses the
connection held before revocation. Production authorization was not relaxed.

## Actual execution evidence

The first fresh bounded run reused the actual retained CEO revision 7 and its
accepted independent architecture assessment, then created a new approved job
through the normal owner APIs. It made no new planning or assessment calls and
sent no human answers. The original ask, source, criteria, oracle, 64-call
allowance and deadline were unchanged.

In run `b15e524a-8d0a-498e-b6db-b350fce55eb6`, the CTO read the actual CSV and
created the native batch. After several denied out-of-assignment proposals and
normal model recovery, the first stage was accepted. The engineer captured the
real public page and proposed a crop with the wrong hash. The native rejection
was precise, its audit status was `rejected`, and no crop existed at observation.
The existing recovery path continued automatically. A later worker proposed the
correct hash from the actual capture. The independent judge nevertheless asked
the owner to confirm that file hash; the local executive also inferred that the
file had changed. The unchanged stop-on-unanswered-question rule cancelled the
trial. There was no successful crop, visual review, recorded row or export.

This retained attempt took about 699 seconds, with 21 completed local replies,
two failed HTTP-status dispatches with unknown token usage, and 23 reservations.
Completed replies reported 111,788 input and 3,462 output tokens and zero
provider fees. Hardware, electricity and development cost are unknown. Owned
process cleanup was normal and unforced. These results verify the corrected
native failure boundary, not autonomous recovery or task completion.

## Follow-up diagnostic correction

The preflight comparison knows only that the supplied `expected_sha256` differs
from bytes read now. Its old phrase, “source hash changed,” asserted more history
than that check established. This wording contributed a misleading premise to
the later review. A separate small follow-up changes that preflight diagnostic
to `source SHA-256 does not match expected_sha256; no crop performed`. It leaves
the comparison and rejection intact. The second source check still reports a
change when current bytes differ from those actually read during preparation.
No hash is replaced or normalized, no current file hash is disclosed to a
crop-only caller by the failure, and no judge decision is overridden.

The second fresh run, `3ec5477f-c672-4886-95bd-ecf06d9a9d4a`, exercised the new
message after a real page capture and entered automatic recovery. It reached its
unchanged deadline after about 1,101 seconds. The original driver report remains
a deadline failure; a separate read-only observation of its original SQLite run
and event rows confirms terminal `cancelled`. There was no successful crop,
visual review, row record or export, and the source CSV remained byte-identical.
No claim is made that the wording correction resolves the later judge question.

This second attempt recorded 18 completed local replies, five HTTP failures and
one cancelled in-flight call, with 24 reservations. Completed replies reported
88,764 input and 2,416 output tokens and zero provider fees; usage for failed or
cancelled calls is unknown. Owned cleanup was normal and unforced. Independent
post-shutdown observations found no owned listeners or surviving owned processes;
the original company instance remained running.

## Validation and remaining work

The final source passes rustfmt, strict workspace Clippy, 470 harness tests
(26 ignored), 106 MCP library tests (four ignored), all five image tests, and
all eleven offline baseline checks. The broader first slice also passed 52
selected native integration tests (four ignored), including the image cases,
item research, public capture, governance, contract execution and workspace files.
The SDK live tests remained opt-in and ignored. No ignored test was counted as
a pass. The durable autonomy smoke passed with simulated model decisions and
real control-plane/tool effects; it is separate from the two failed actual tasks.

The current 176-file first-party Python check passed all 15 Ruff, formatting,
Pyright and mypy commands, including unannotated function bodies. Python sources
and their checking configuration were unchanged throughout these two slices.
The retained successful result still matches those bytes.

A concrete next diagnostic issue is the worker recovery projection. The native
transport already captures safe HTTP status, response-byte count, failure stage
and generation budget. `local_generation::planning_failure` already serializes
closed metadata for other callers. Worker recovery currently emits only the
generic display string, losing these details. Reuse the existing diagnostic
projection before diagnosing or changing runtime admission. The HTTP failures'
cause is unproven; no context overflow, model defect or memory diagnosis is
claimed from a status-stage label alone. Raw error bodies remain private and
must not be added to logs.

The [complete goal](requirements.md) remains open: correct object localization,
local vision/matching qualification, a successful unassisted CEO research task,
actual video/YouTube work, runtime skill assignment, owner credential/session
custody, human challenge resume, authorized notifications and an owner-supplied
list still require evidence. Original evaluators, requirements, model policy,
workspaces, frontend, dependencies, Git metadata and the incumbent service were
preserved. No migration or repository move was performed.

See the [evidence index](../evidence/image-crop-effects-2026-11-24.json) for exact
commands, private retained reports, source custody and both negative trials.
