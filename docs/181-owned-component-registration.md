# Owner-scoped component registration

The current source now exposes a small, fail-closed registration gate for an
existing sealed owned-Rust review package. It is deliberately not a generic
runtime registry or a permission escalator.

`POST /api/companies/{company}/components/{component_id}/register` accepts only
`{}`. The host authenticates the local owner, rechecks the immutable package
manifest and custody bytes through `scripts/mcp-owned-catalog.mjs`, confirms the
source/API and acceptance identities, and runs the exact source and acceptance
bytes through `gents_local_mcp::rust_verification::verify_snapshot`. A passing
check creates an owner-company row with status
`registered_for_owner_review`; the response and row keep
`execution_authorized=false` and `promotion_authorized=false`.

`GET /api/companies/{company}/components/{component_id}/registration` repeats
the package identity reconciliation. If the sealed package, source, API or
acceptance identity no longer matches the recorded row, the response is
`stale_package` and still grants no authority. Repeating registration for the
same identities is idempotent. Non-empty request bodies, unknown packages,
foreign owner packages and failed acceptance checks are rejected before any
registry or task mutation.

`POST /api/companies/{company}/components/{component_id}/registration/revoke`
accepts only `{}` and performs a monotonic owner-controlled rollback. It is
idempotent for an already revoked or unknown registration, records an audit
event for a live registration, and leaves both authority flags false. The MCP
`owned_rust_call` boundary also denies a component whose owner-company
registration is revoked; older jobs without a registration table retain their
existing owner-prepared behavior.

`POST /api/companies/{company}/components/{component_id}/registration/authorize`
accepts exactly `{"run_id": "...", "actor": "...", "policy_revision": N}`.
The owner must already have an approved active job whose frozen
`required_owned_rust_calls` binds this package to that actor, and the current
operator-installed policy must grant `owned_rust_call` at the named revision.
The row then becomes `authorized_for_run`; MCP rechecks the exact run, actor and
policy epoch before invocation. Repeating the same request is idempotent, while
another run, actor or policy revision is rejected. Revocation clears this
authorization and remains immediate.

The registration row is in the existing company brain SQLite database and is
not part of the static MCP `Registry`. Existing CEO planning, owner-prepared
source staging, current actor policy, approval, native invocation and
independent completion checks remain required for execution. No source body or
acceptance body is exposed to the browser by these endpoints.

The bounded current-source observation is recorded in
[scenario-d-registration-2026-11-30.json](evidence/scenario-d-registration-2026-11-30.json).
It demonstrates fresh sandbox verification, identity-pinned registration and a
run/actor/policy-scoped authorization transition, not the full Scenario D
missing-tool lifecycle: generating/acquiring a new capability, invoking it
through the CEO's native execution path and completing that task remain open.
Revocation is covered as a safe rollback transition, not as evidence of
activation or task completion. The authorization smoke's exact responses and
loader limitation are recorded in
[component-authorization-2026-11-30.json](evidence/component-authorization-2026-11-30.json).

## Owner-scoped acquisition

`POST /api/companies/{company}/components/acquire` accepts exactly
`{"report_directory":"data/mcp-workflow-check/<canonical-UUID>"}`. The local
owner must own the requested company. The host invokes the existing
`mcp-qualified-component.mjs` exporter with the company bound into the command;
that exporter rechecks the unchanged PASS report, source/tests, local-only
qualification, completed archive and sealed native runtime bundle before
publishing the content-addressed review package. Unsafe paths, reports from a
different company, failed reports and invalid envelopes are rejected. The
response is explicitly `review_ready_fixture_only` with both authority flags
false. Acquisition does not register, authorize, invoke or promote the package;
the existing registration, run/actor/policy authorization and independent
completion gates remain separate.

The current-source acquire smoke is recorded in
[scenario-d-acquire-2026-11-30.json](evidence/scenario-d-acquire-2026-11-30.json).

The host-side missing-capability handoff now has a separate explicit service at
`POST /api/companies/{company}/planning/{planning_id}/capabilities/acquire`.
It reuses that acquisition gate, runs fresh owner registration, then creates a
child CEO planning checkpoint with the exact parent task request and invokes
the existing local CEO planner. The durable parent/child relation is
idempotent and owner-only; no execution or promotion authority is copied to
the child. See [the capability-fork contract](182-ceo-capability-fork.md).

This narrows—but does not close—the Scenario D gap. A current-source
model-generated missing-capability request still needs owner approval,
run-scoped authorization, native invocation and independent task completion;
the service itself never simulates those stages.

The same lifecycle was then exercised through the actual `gents-local-mcp`
stdio server for a separate approved owner job: the package was registered,
bound to `Worker` and policy epoch 1, and `owned_rust_call` compiled and ran the
sealed source in the macOS deny-default adapter. The canonical receipt recorded
the exact input/result hashes, `provider_cost_usd: 0`, `passed: true`, and
`promotion_authorized: false`. This is native invocation evidence; it is not a
claim that the CEO dispatched a complete dynamic task or that an independent
task-level completion review has passed. See
[scenario-d-execution-2026-11-30.json](evidence/scenario-d-execution-2026-11-30.json).
