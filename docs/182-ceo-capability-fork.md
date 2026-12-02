# CEO capability fork

The harness now has one explicit host service for the missing-capability handoff:

```text
POST /api/companies/{company}/planning/{planning_id}/capabilities/acquire
```

The owner-authenticated body accepts a canonical workflow report directory and,
optionally, bounded `owned_argument_data`:

```json
{
  "report_directory": "data/mcp-workflow-check/<canonical-UUID>",
  "owned_argument_data": {"label": "7"}
}
```

The service reuses the existing qualified local exporter, fresh registration
check and CEO planning endpoint. It does not add a second model router or
execute a tool. The parent planning checkpoint must retain its original
`task_request`, have no installed policy and have executed no tools. The host
then:

1. acquires the sealed owner-scoped review package;
2. freshly registers the exact package for owner review;
3. creates a durable child planning session with the exact parent original ask,
   task input and planning constraints; and
4. invokes the real CEO planner, which keeps responsibility for model choice,
   staffing, tool selection and the next planning state.

The child is still only a planning checkpoint. Acquisition and registration
responses retain `execution_authorized=false` and `promotion_authorized=false`.
Existing owner approval, frozen invocation bindings, governance policy, actor
checks, native execution and independent acceptance remain mandatory. A
component can never become executable merely because the CEO mentions it.

Forks are idempotent by parent planning ID, report directory and owner-data
digest. Repeating the same request returns the retained child checkpoint;
changing the report or owner data for that parent is rejected. The relation is
stored in `owned_capability_forks` and is included in owner-only planning reads
as `capability_fork` lineage. A failed CEO turn leaves the child checkpoint and
records `planning_failed` so the owner can inspect or continue it through the
normal planning endpoint without replaying acquisition. Idempotent replay
derives the state from that retained child checkpoint, so a failed child cannot
be mislabeled as completed.

This closes the host-side acquisition-to-CEO-planning handoff. A real
current-source smoke acquired the sealed fixture package, registered it, and
created the child for the exact parent request. The local CEO inference then
returned a durable `failed` checkpoint; an idempotent replay correctly returned
`child_planning_failed` / `planning_failed`, with both authority flags false.
See `evidence/scenario-d-capability-fork-2026-11-30.json`. This is honest
failure/recovery evidence, not the full missing-tool scenario: an actual
model-generated capability decision, owner approval, run-scoped authorization,
native invocation, independent acceptance and task-level completion still need
an end-to-end current-source smoke with a sufficiently fit local model. The
matching local Qwen3-8B retry reached the real CEO validator but was rejected
for changing the owner acceptance text; a normal owner clarification also
failed the fixed intake contract, so no fork was attempted. See
`evidence/scenario-d-ceo-validation-2026-11-30.json`. The
earlier missing-parent route smoke remains at
`evidence/capability-fork-route-2026-11-30.json`; existing component
acquisition, registration and native execution evidence remains valid and
unchanged.

## CEO-requested local provisioning

The same parent checkpoint can now request bounded local capability
provisioning through:

```text
POST /api/companies/{company}/planning/{planning_id}/capabilities/provision
```

The endpoint is available only when the retained CEO proposal has
`status=capability_needed` and a validated `capability_request` containing a
lowercase name, purpose, pure-Rust source contract and one to eight acceptance
criteria. The service records a durable `owned_capability_provisioning` row,
selects only the owner-listed local planning policy, and makes two quarantined
local-model calls: one for bounded acceptance tests and one for candidate
source. Each candidate is passed to the existing deny-default Rust verifier;
up to three policy-selected attempts are allowed. No cloud fallback, paid
inference, shell, network, dependency or credential access is introduced.

The test- and source-author prompts use the harness's strict local JSON-schema
transport, so prose or extra fields are rejected before candidate bytes are
considered. If all source attempts fail, the durable checkpoint retains the
bounded verifier observation and model-selection receipts for repair; it never
publishes the rejected source.

Only a PASS candidate is sealed under
`data/companies/{company}/capabilities/{provision_id}`, published into the
existing review store, freshly registered, and handed through the shared
`plan_registered_component` child-planning service. The child is the real CEO
planner's next checkpoint, not a worker shortcut. The response and durable
fork lineage keep `execution_authorized=false` and
`promotion_authorized=false`; owner invocation data, approval, governance,
actor grants, native execution and independent acceptance are still required.
Failed generation retains a bounded error checkpoint and never publishes a
candidate. This implementation therefore closes autonomous local generation →
sandbox verification → sealed registration → CEO re-planning, while the
full task-level Scenario D completion path still needs a current-source smoke
where the local model supplies a valid capability request and the owner
supplies any concrete invocation data required by that function.

If CEO child planning itself fails after registration, the provisioning record
stays `registered_for_owner_review` and returns a bounded
`child_planning_failed` envelope. The sealed component and fork checkpoint are
not relabeled as a generation failure, so recovery can inspect or continue the
child without replaying model generation or registration.

