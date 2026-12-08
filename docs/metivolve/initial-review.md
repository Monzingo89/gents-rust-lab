# Initial task planning and independent review

This slice connects an initial owner task to the existing CEO, architecture
review and bounded strategic repair service. It does not introduce another
executor, model pool, scheduler or grant mechanism. Adaptive intake remains
experimental and opt-in; the default conversation protocol is preserved.

Start with the existing `npm run company` command. Enter the task under **Plan
with the CEO** in the building UI. The experimental acceptance-criteria option
uses the integrated intake command when the connected harness advertises
`planning_intake`; older harnesses retain their existing wire protocol. A running
older sealed harness does not acquire these Rust changes until separately
restarted with a verified current build.

## Application operation

The authenticated owner planning endpoint accepts an existing task turn wrapped
in a single application command:

```json
{
  "op": "plan",
  "turn": {
    "message": "The complete original task and available context",
    "expected_revision": 0,
    "initial_planning": "adaptive"
  }
}
```

The path is `/api/companies/{company}/planning/{planning-id}`. Follow-up owner
requirements use the current revision and omit the immutable initial-mode field.
They are real owner input, not generated repair diagnostics. Existing source,
owned-input, typed-task and cache/RAG eligibility contracts remain with the
ordinary planning service. No model, staffing or orchestration choice is required
in this command. The host's existing configured native policy remains authoritative.

The service admits a durable identity derived from the planning ID, revision and
exact input hash. It binds configuration, native policy, the original owner
contract and initial proposal. A ready initial proposal goes through the normal
distinct-weight architecture review. Validated negative feedback may use the
existing continuation's maximum two repairs within the original nine-turn
allowance. The command cannot renew that allowance or install execution policy.

A validated `clarify` verdict waits for actual owner information rather than
guessing facts or spending the next repair. Review receives the normalized task
context and retained input identities. Hashes/manifests identify retained inputs;
they do not prove sufficient content, current permission or factual accuracy.
Raw native arguments and source bytes remain under their original custody.

## Inspection, recovery and stopping

Read the saved planning session to inspect its `intake` and `continuation`.
The CEO proposal's `status: ready` alone is insufficient: integrated planning
must also reach `continuation.status: ready_for_owner_review` before the building
offers execution preparation. An initial ready proposal may be independently
vetoed for missing essential input. Neither state constitutes task completion.

The building's **Continue saved planning** and **Stop after current planning
phase** actions submit the retained intake assessment identity:

```json
{"op":"resume_planning","assessment_id":"<retained-intake-assessment-id>"}
```

```json
{"op":"stop_planning","assessment_id":"<retained-intake-assessment-id>"}
```

Resume reads committed turn/review journals and the existing repair controller;
it does not need the original uploaded request again after its turn commits.
Pending or ambiguous native calls require inspection and are never automatically
replayed. Admission interrupted before retaining the original turn payload also
requires inspection. Stop is cooperative between phases and may leave an
in-flight call running. It does not undo a persisted stop or replace the existing
abandon-turn/execution-cancellation APIs. These are explicit remaining recovery
limits, not proven general in-flight crash recovery.

Saved-session reads are bound to the current company, origin, authentication,
selection and context revision. Late success or error replies cannot restore
cleared private content, even when credentials are changed and then restored to
the same value. The regression first reproduced a stale private transcript;
three actual-DOM cases with simulated replies now pass. The runner uses the
existing installed Chromium; its initial missing-headless-shell invocation is
retained separately and required no browser download.

The normal independent-review, exact frozen intake, owner approval, current
permissions and budget gates still precede worker dispatch. Generated acceptance
criteria remain proposals; empty owner criteria stay empty in the original typed
request. Independent acceptance checks must still evaluate the requested result.

## Observability and evidence scope

Intake, continuation, planning and architecture checkpoints use the existing
company audit stream. The launcher follows task/model/status metadata. Successful
CEO native receipts under `response` now expose their dispatch/receive times and
result hash through the same privacy projection as legacy `reply` records.
Prompts, response text, source arguments and error bodies stay out of terminal
logs. Missing receipts do not become zero-duration or successful inference.

Rejected architecture receipts now retain a closed `failure_kind` such as
`receipt_validation`, `input_binding`, `json_contract`, `choice_contract`,
`review_contract` or `criterion_coverage`. Inspect these in the saved assessment's
`receipts` through the authenticated API. The same original validators still
reject the output; its text remains withheld, its hash/observed usage remain,
and inspection never replays inference. Historical generic failures are not
backfilled with an invented cause. The planner instruction also distinguishes
each **selected** actor from every configured actor, matching the existing
minimum-team policy and one-stage-per-selected-actor validation.

The native judge decoder now binds coverage to the actual one-to-eight proposed
criteria and one-to-four stages. It emits each criterion identity once, in
canonical order, and permits every distinct subset of existing stages. A covered
criterion needs a nonempty subset; missing/unclear judgments retain the empty
choice. Verdicts and coverage judgments remain independent choices. This narrows
the old generic index ranges to the proposal already under review; it does not
alter the post-generation validator or convert coverage into execution evidence.
An exhaustive bounded regression checks every emitted stage subset against that
unchanged validator and retains all three verdicts.

Regression tests cover committed and partial recovery, no replay, exact scope
and configuration checks, finite repairs, stop requests, missing models,
cache-only answers, independent clarification and controller fencing. Actual-DOM
smokes use explicitly simulated replies and establish UI/transport behavior only.
Native qualification and the full platform specification remain separate gates;
see the [implementation ledger](implementation-ledger.md).

## Retained native outcomes, November 28

Four separately frozen root-intake trials used the existing local company
configuration and model policy. The clear-task reevaluations retained exactly
the original three-fact request, external literal oracle, empty owner criteria,
maximum twelve root requests, maximum two repairs and original time limits.
They supplied no models, staffing, tool inputs or task-specific repair prompts.

| Trial | Actual replies | Terminal result |
| --- | ---: | --- |
| Missing report, initial integration | 8 | Two negative reviews, then `planning_failed`: the selected Phi-4 packet exceeded its configured context. No clarification qualification. |
| Clear three-fact task, initial integration | 4 | `assessment_inspection_required`: independent reply rejected; the original record has no precise rejection category. |
| Same clear task, actor wording and safe diagnostics | 4 | `assessment_inspection_required`: `criterion_coverage` rejection. |
| Same clear task, bound coverage decoder | 8 | Both independent replies had valid coverage and returned `revise`; the second repair stopped before inference because Phi-4's packet exceeded its context. |

The final denial reports 27,540 prompt tokens versus 15,104 available tokens in
the configured 16,384-token context. No context, model pin, policy, evaluator or
permission was changed to avoid the denial. None of these four trials approved
or executed a worker task. **The frozen native completion qualification fails.**
The decoder fix establishes structural conformance for two actual assessments;
their judgments remain negative, rather than being promoted into acceptance.

Across these four trials, 24 received local replies report 229,508 input tokens,
4,208 output tokens and $0 provider fees. The two additional planning request
intents were denied before inference. Request intents and received replies are
different counts; neither establishes task completion. Electricity, peak GPU
memory and development costs are unmeasured. Individual trial elapsed time
includes lifecycle and host activity; this is not a comparative speed benchmark.

Every terminal command was repeated and resumed, then recovered in a fresh OS
harness process: all canonical SQLite tables remained unchanged and no new
inference occurred. Owned shutdown was normal in all four trials and their
restart probes. The incumbent older sealed company service was preserved.
Separately, the repaired terminal follower captured one real CEO completion's
native timing and output hash without printing its response text.

The missing-input path and fit-aware planning recovery remain open. The next
implementation should trace the existing quarantined task-intake proposal's
`essential_questions` and `ambiguity` contracts before inventing another intake
classifier, while preserving cache-first admission, original owner context,
finite resources and independent/owner gates. Actual model readiness evidence
also needs separate qualification; a reviewer's opinion is not a hardware or
capability measurement.
