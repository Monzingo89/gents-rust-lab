# Durable strategic repair from native review

This increment moves repeated review-driven repair submissions into the existing
Rust planning application. It reuses the CEO conversation, model policy,
architecture reviewer, company SQLite audit and OS controller fence. It creates
no new scheduler, database, executor, model pool, tool grant or DI framework.

## Feedback reaches every planning mode

The previous text-only path rebuilt its inference packet after attaching
`prior_architecture_review`, silently dropping that feedback. The journal still
retained its reference and the model selector still counted the rejection.
`ceo_planning::mode_packet` now selects the mode before attaching the validated
review, with the same rule for ordinary, implementation and reasoning packets.
A regression reproduces the missing field and passes with the corrected order.
Original task input and owner criteria remain unchanged; model advice is not
promoted into requirements or permission.

The existing `ceo_inference_requested` audit now records the requested task-input
fingerprint and feedback digest. Those describe requested input, not inference.
The native receipt separately records the actual post-compaction fingerprint.
Equality in the real trial binds the delivered packet, including the retained
review; it does not prove comprehension or factual correctness.

## Existing API, additional owner operations

POST to `/api/companies/{company}/planning/{planning}` using the existing owner
authentication. The new operations accept these exact fields:

```json
{"op":"continue","expected_revision":1,"assessment_id":"<retained-negative-review-uuid>"}
```

The server validates the native negative review against this company, planning
session, revision, proposal, current model policy and original owner brief. It
freezes the original input contract, configuration, review hash and remaining
repair allowance in the existing audit. Each admission binds its source review
ID/hash in the existing planning-start record. The normal turn implementation
rechecks that binding before inference. A client supplies no repair prompt,
replacement model, staffing, workflow or permission.

One operation permits at most two repairs, clipped to the original remaining
nine-revision conversation allowance. Each ready revision goes through the
existing independent architecture review. The CEO and existing failure policy
choose the next proposal/model. The source review's time preference is retained;
the original sixteen-assessment limit and three-call assessment protocol remain.
These are planning-operation ceilings, separate from an approved execution job's
`max_model_calls`. Repeating the same command cannot renew its saved allowance.

Accepted architecture stops at `ready_for_owner_review`. A substantive CEO
question, structural/inference failure, unresolved review, missing capability,
changed inputs/configuration or consumed repair allowance stops continuation
with retained evidence. It does not answer questions, invent facts, create a
job, sign intake, install policy or start workers. Normal preparation, owner
approval, native execution and independent completion review remain mandatory.

For one bound repair without automatic reassessment:

```json
{"op":"repair","expected_revision":1,"assessment_id":"<retained-negative-review-uuid>"}
```

The legacy `message_kind: "planning_repair"` request remains supported. Its UI
action and original browser evaluator are preserved.

## Recovery, stop and UI

Planning-start records identify an already-admitted repair. Completed turns are
read, not regenerated. Assessment IDs derive deterministically from the planning
session and review chain, so recovery reads an existing assessment instead of
issuing another one. A pending/unreceived planning or review call requires
inspection; elapsed time never authorizes replay. A crash before any dispatch
record permits only the still-unstarted action, under the same saved ceilings.
The existing controller fence prevents concurrent ownership of the command.

The current saved planning GET includes the latest continuation checkpoint. This
is retained state, not proof that an old process is still running. Resubmit the
same original continuation operation to recover its recorded chain.

```json
{"op":"stop_continuation","assessment_id":"<original-continuation-review-uuid>"}
```

This records a durable stop between planning/assessment phases. An in-flight
phase can finish, including its assessment calls. It is **not** immediate native
inference cancellation; unknown usage remains unknown. Operator abandonment of a
pending planning turn retains its existing revision fence. Existing execution
run cancellation/suspension and budget enforcement remain unchanged.

The CEO screen adds **Continue local review** for a completed negative review
when the server advertises `planning_continuation`. It restores the returned or
saved current review for normal owner preparation. Double clicks and lost replies
do not cause automatic resubmission. **Revise with CEO** keeps its original
single-turn behavior. Older services without the feature flag retain that path.
Restoration also displays the retained work/time preferences, including supported
allowances shorter than one day; it does not show the form defaults as that
review's preferences. The actual DOM regression covers a saved 300-second fast
review and rejects an invalid allowance.
All planning inference/receipt events still use the existing company audit and
launcher log stream; no simulated event or inference-driven animation is added.

## Evidence and limits

All 527 harness tests, strict offline workspace/all-target Clippy, rustfmt/build,
149 native governance/queue/workspace cases and eleven fixed integrations pass.
The six continuation regressions explicitly simulate native records and test
recovery, frozen allowance, scope, pending calls, stop and changed inputs. The
mode regression covers the dropped feedback. All original affected assertions
are retained. All fifteen static groups cover 179 Python files without errors;
318 Python units pass. The new module prefix is protected from model patches.
The UI build and unchanged legacy/new continuation browser fixtures pass; their
review replies are explicitly simulated and authorize no task.

The real trial copied an existing native ready plan with a retained negative
review. It submitted **one** continuation command, without new clarification,
repair prompts or model/staffing choices. The server preserved another negative
review, then the original policy selected Phi-4 after two counted failures.
The first new CEO was Qwen3-8B. The next independent review accepted the plan.
A repeated command caused no new inference. Input fingerprints matched both
native planning receipts, establishing delivery of the bound feedback.

After the separate normal owner approval, **Engineer Gent** remained the canonical
worker, using the pinned Qwen3-Coder-30B weight. The completion judge used distinct
Qwen3-8B weights. The job completed with two matching budget reservations and the
unchanged literal two-fact oracle passed. Output: “The Cedar rehearsal is scheduled
for Tuesday. The Harbor checklist remains under review.” No MCP tool or file task
was performed. Model rationale text is not authoritative staffing evidence.

Ten fresh native replies reported 27,647 input/1,033 output tokens and $0 provider
fees in 197.014 seconds, including trial lifecycle overhead. The largest resident
sample was 12,346,192 KiB; peak/GPU memory, electricity and development costs remain
unknown. Owned processes/listener stopped without forced cleanup. A second,
fresh OS harness process recovered the completed continuation without another
planning turn or native dispatch. This is completed-state recovery, not an actual
in-flight model crash qualification. The original source company was preserved.

The original fresh-process counter directly covered planning rows. A separate
read-only comparison of both retained stores also confirms identical native
intent/receipt audits across all assessment IDs, architecture records, worker and
reviewer journals, reservations and jobs. The original frozen restart driver and
report remain unchanged; the supplemental proof closes that counter's coverage gap.

The initial missing-feedback regression and test-helper compilation error are
retained. One original 180-second native-group startup timeout is retained; the
identical cached group passed under the unchanged limit. The intermittent loader
delay remains unresolved. The existing older office service was not replaced.

See [the portable record](../evidence/planner-continuation-2026-11-28.json).
This is a verified strategic-continuation slice, not full autonomous intake of an
unseen objective or completion of all platform scenarios. Initial review driving,
broader recovery classification, immediate planner cancellation, conditional and
nested graph revisions, dynamic tool provisioning, Open WebUI ownership and all
22 requirement sections remain active.
