# Registered workflow continuation

This increment extends the existing registered task executor and harness adapter.
It does not add another runtime, workspace member, model pool or permission system.
The full [platform specification](requirements.md) and all its acceptance scenarios
remain active; this is bounded progress toward restart recovery.

## Ownership and persistence

`mcp/src/task_engine/checkpoint.rs` defines a host-owned checkpoint and a narrow
injected persistence port. The deterministic executor neither opens SQLite nor
knows the HTTP transport. The existing harness `task_workflows::Adapter` implements
the port using its current company database, source/access/configuration checks
and transaction boundary. Existing callers without a checkpoint store retain
their public executor methods.

The checkpoint retains the original normalized request, admitted plan, retrieved
evidence, completed node receipts, call/tool reservations, attempt counts and
absolute node deadlines. Its binding includes policy, model identities, profiles,
limits and current prompt/schema definitions. Stored bytes and the frozen job
identity are hashed. These hashes detect accidental or inconsistent state; they
do not establish authority against a privileged local database editor.

Reservations are saved before the next model/read-tool dispatch; completed
receipts are saved before dependants execute. Parallel completions are saved
individually rather than waiting for the slowest peer. A matching continuation
restores the global debits and skips completed model nodes. Restored outputs are
validated before any fresh branch is polled. They remain advisory generated
outputs, never independent task acceptance. Existing deterministic validators
still run where required.

The adapter checks the original task, latest admitted plan, source/access/runtime
epochs, workspace evidence and remaining lifetime. It restores intake and replan
history without repeating intake or renewing the replan allowance. Unknown
in-flight model calls keep their reservations and unknown actual usage. An
unsettled native validation receipt blocks continuation for reconciliation; it
does not cause an automatic native-check replay.

The existing OS-owned controller lease prevents a second host from treating a
missing process-local handle as permission to run the same job. Explicit
cancellation remains final. Graceful owner-host shutdown preserves an unfinished
job as interrupted; abrupt loss is also observed as interrupted on reopening.
Neither condition renews the original task deadline or call/token budget.

## Operator contract

Use the existing launcher, `npm run company`. These source changes require a
service built from the current checkout. An older incumbent service was preserved
during development and was not silently replaced.

For an interrupted **registered owner workflow**, send the following operation
through the existing company task endpoint, using that deployment's normal owner
authentication and the original company/task identifiers:

```sh
curl --fail-with-body \
  -H 'Content-Type: application/json' \
  -d '{"op":"resume_task","task_id":"<original-task-id>"}' \
  http://127.0.0.1:8788/api/companies/<company-id>/tasks
```

Observe it with the existing `status` task operation and scoped task activity.
Repeated resume while the job is already active returns `already_running`.
Corrupt, stale, expired, cancelled, missing-checkpoint and foreign-scope jobs are
rejected before a new inference dispatch. Checkpoint and continuation events join
the existing metadata projection; checkpoint output bodies are not exposed as
runtime truth.

This is distinct from the checkpointed company-run suspension/resume contract in
[suspension.md](suspension.md). Native actor-private jobs retain their own custody,
worker-instance and admission requirements; this owner operation cannot resume
them or acquire their authority.

## Evidence and remaining gaps

The new deterministic checkpoint suite uses real persisted files and simulated
models. It covers a completed prefix within the original exact budget, uncertain
reservation accounting, corrupt/current-authority rejection, a completed parallel
peer, an expired persisted node deadline, and retained adaptive intake/replan
limits. The actual HTTP/SQLite fixture uses explicitly mock inference while
killing/reopening the owned host, checking corrupt/stale rejection and exercising
graceful shutdown. Neither fixture proves local-model competence.

One unchanged `scripts/task_engine_live.py` probe also passed its frozen literal
oracle using the already installed Qwen3-4B model: one native call, 666 input and
279 output tokens, 8.639 seconds for the task and $0 reported provider fees.
The configured/observed context was 8,192 tokens; backend RSS at reply was
3,926,081,536 bytes, with peak/GPU allocation and total operating cost unknown.
SQLite inspection confirms the new one-node checkpoint, original question and
one-call/1,024-token reservation. Exact repetition then used deterministic
extraction/cache with no generation. The actual trial stayed local, retained its
fixed one-call/no-retry/120-second contract, and stopped its owned process group.
This is a normal-path native inference/checkpoint regression, not CEO selection,
restart recovery, general factual qualification or completion of scenario B.

Exact commands, source identity, failures and final results are recorded in
[the evidence](../evidence/workflow-continuation-2026-11-27.json). The original
test modules, evaluators and resource limits are retained. Python checking uses
the existing environments and all first-party files; a clean static check does
not claim every optional Python runtime path was exercised.

The initial intake before the first saved node reservation is not recoverable by
this operation. A crash after admitting a new adaptive plan but before saving its
first node frame conservatively requires reconciliation. Interrupted tool nodes
restart from their original packet and conservatively charge prior model calls
against the repair allowance; intermediate tool conversations are not rehydrated.
Native check results with uncertain settlement require canonical receipt readback.
There is no automatic owner-job replay, general actor-private restart recovery,
owner-authorized extended-duration policy, or generalized versioned nested,
conditional and event-driven loop definition in this increment. Busy real-model
restart behavior and full scenarios A–J remain unqualified.
