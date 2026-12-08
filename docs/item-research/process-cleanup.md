# Python check supervision and owned cleanup

November 25, 2026. This slice fixes an observed check-runner exception without
changing the item-research requirements, model routing or runtime policies.

The first crop-precondition Clippy invocation lost its result when cleanup's
`killpg` raised `PermissionError`. That is a Python runtime error even though
static checks had passed. The existing trial factory already reconciled signal
permission failures with an independent process-group observation. The check
runner had a separate TERM/wait/KILL implementation that did not.

Both callers now use the same small standard-library module,
`scripts/process_groups.py`. It creates no process, service, executor or grants.
The trial factory retains its default two-second grace period and public helper
names. Checks retain five seconds. Factory construction, readiness and sealed
runtime behavior are unchanged. Cleanup reaps the leader and considers owned
descendants; a signal permission failure alone never proves absence.

The check runner preserves the command exit status, timeout and log even when
cleanup fails. Its result then fails with the exception class and owned process
group ID; arbitrary exception contents are not added to that diagnostic. An
active group, an unavailable liveness observation, a nonzero command exit or a
timeout cannot pass. A permission error can be reconciled only by observed
absence. The original eleven commands, assertions and resource limits remain
unchanged.

A red regression reproduced the original unhandled exception. New cases cover
observed absence, active/unknown groups, a reaped leader with active descendants,
startup failure, failed/timed-out commands, shared public helpers and an actual
owned process timeout. Signal-error cases use mocked child handles and never
signal a fabricated live process. The actual process case starts and reaps its
own child; it is lifecycle evidence, not model or business-task competence.

The original two evaluator tests are byte-identical to their pre-slice source.
New cases live separately in `scripts/test_local_process_groups.py`. The thirteen
existing trial cases retain their assertions, changing only mock targets to the
shared helper. The combined local runner/trial/SQLite discovery passes 33 tests.
Ruff safe fixes and formatting were applied only to the changed Python files.
All fifteen configured Python checks pass across 178 first-party files, using
the existing tooling, inference and media environments. No diagnostic suppression,
type-checking reduction, dependency or lint configuration change was added.

The eleven offline integration commands also pass. These are synthetic/no-model
checks. No fresh inference trial was needed for this developer supervision
change. Earlier failed checks, including the original exception and intermediate
lint findings, remain in private evidence. The earlier real CEO run still stopped
before native row claim, outcome and export; this fix does not turn it into a
completed task or qualify the full inventory workflow.

[Source-bound evidence](../evidence/process-cleanup-2026-11-25.json) records the
commands, preservation checks and report hashes. Continue scoped operator
schemas/context, row-claim repetition coverage and real CEO completion under
the unchanged [complete requirements](requirements.md).
