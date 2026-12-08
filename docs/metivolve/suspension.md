# Owner suspension and checkpoint continuation

The existing company run lifecycle now supports an owner-requested `suspended`
state through `POST /api/runs/{id}/suspend`. It uses the existing worker stop
signal, runtime cleanup, company journal, run store and execution checkpoints.
It does not introduce another scheduler, model pool or execution engine.

The request is persisted before stopping work. The run remains `running` until
execution and runtime cleanup finish, then emits `suspended`. A request accepted
during cleanup is rechecked under the owner-control lock before final status is
committed. Cancellation takes precedence over suspension. A repeated suspension
request is idempotent. Resume during cleanup returns a conflict; wait until the
run actually reports `suspended`.

Startup reconciles a persisted owner stop before automatic recovery, including a
crash between the stop request and the worker's terminal checkpoint. Suspended
runs are excluded from ordinary terminal-history expiry and run-capacity eviction.
If all twenty retained slots are active or suspended, a new run is rejected rather
than evicting a resumable task. Explicit owner deletion remains available.

The existing resume endpoint accepts suspended runs. It checks the original
owner, approved objective/digest and retained execution checkpoint; current
governance, source pins, deadlines and inference budgets still apply at dispatch.
It neither refreshes the original allowance nor resolves uncertain effects.
Native queued inference is denied while its parent is suspended. Cancelling an
already suspended run records cancellation without launching a worker.

Suspension requires a checkpoint recognized by that same resume path; a run
without one receives a conflict and continues normally. This control addresses
company run IDs. The separate owner-task and native asynchronous job adapters
still have their own interrupted-result contracts; they do not gain automatic
inference replay or independent suspension through this endpoint.

## Operator commands

Use the existing launcher in a terminal and keep it running:

```sh
npm run company
```

Enter the objective at `http://127.0.0.1:8788/?autoconnect=1`, using **Plan with
the CEO**. Keep the retained company/run identifiers. In another terminal:

```sh
python3 scripts/gents.py --company <company-id> suspend <run-id>
python3 scripts/gents.py --company <company-id> tail <run-id>
python3 scripts/gents.py --company <company-id> status
python3 scripts/gents.py --company <company-id> resume <run-id>
python3 scripts/gents.py --company <company-id> tail <run-id>
```

The CLI checks company membership before sending a run control. `tail` displays
the actual retained events and exits when execution stops; invoke it again after
resume. Existing authenticated run snapshots and the building history also expose
the run status. The new control is available in the API and CLI; no building
button or animation behavior is added in this slice.

## Verification and limits

The regression first demonstrated that the canonical owner resume path rejected
an approved suspended run. The added Rust, native and HTTP tests cover original
contract/owner checks, durable stop metadata, cancellation precedence, native
dispatch denial, restart recovery, pending-question identity and suspended history
retention. The HTTP fixture uses simulated model decisions with actual local
control-plane, journal and process operations. It does not qualify suspension of
a busy real-model call or general scenario F completion.

Individual operation and overall run limits are unchanged. General dynamic graph
revision, nested loops, extended-duration admission, automatic strategy changes
and the remaining platform scenarios are still open in the implementation ledger.
No new grant, model assignment, dependency, Cargo member or paid fallback is added.
Existing running services are not restarted to install this change.

Fresh checks pass: 507 harness tests (27 existing opt-in tests ignored), 47 native
governance/intake/queue/workspace cases, strict all-target workspace Clippy,
rustfmt, the extended real-HTTP autonomy fixture and all eleven bounded offline
integrations. All fifteen static groups pass for 178 first-party Python files;
298 media-environment and 20 document-environment unit tests pass. Checking rules
and original evaluator assertions are retained.

The initial native composite check timed out at 180 seconds during compilation.
The isolated target then compiled but timed out before its test harness produced
results. The identical cached composite command passed at the unchanged limit;
the exact startup cause remains unknown. New test-code Pyright/format failures
were corrected without suppressions. Failures, successful commands and source
identities are retained in [the evidence](../evidence/owner-suspension-2026-11-27.json).
No actual inference was dispatched by these checks; hardware and development
costs are outside the zero runtime-provider-fee measurement.
