# Shared assignment handoff construction

November 27, 2026. This slice advances sections 2, 4, 13 and 14 of the
[complete Metivolve specification](requirements.md); platform completion remains
unproven. See the [implementation ledger](implementation-ledger.md).

Ordinary execution initialized `accepted_prior_stages` inline. Executive recovery
validated those same frozen handoffs but omitted their projection. Its five-result
window in the retained cancelled run had table reads, capture, crop and vision;
batch creation survived only in accepted handoffs. This identifies a construction
inconsistency, not the cause of every ordinary-model failure or an exact admitted
input reconstruction.

The existing `compact_assignment_context` now receives the caller's completed
handoffs and populates the existing `handoff_view` projection for both modes.
The duplicate ordinary initializer is removed. Both callers still authorize the
current actor, frozen stages, sharing edges and policy epoch before construction.
No new channel, grant, service, model selection, native action or argument
correction is introduced. The existing projection labels model claims unverified;
native consumers still recheck current authority and source integrity. Byte and
optional reduction preserve the projection under the existing budgets.

A runtime regression fails before population and passes after. Two new cases
cover both modes, original batch identity, input immutability, repeated construction,
empty reset and both reductions. Two older test invocations gained only the new
empty-handoff argument; all their assertions and fixture data remain unchanged.
An earlier compile failure from missed invocations and the temporary unused
parameter warning are retained; the final implementation uses the parameter.

All 24 worker-context cases, nine handoff-authorization cases, 505 harness cases
(27 opt-in ignored), 46 denial cases, strict all-target Clippy and rustfmt pass.
All eleven offline integrations pass. The first baseline build timed out at its
unchanged 180-second limit without a compiler diagnostic; the same baseline
passed on retry. Both reports are retained. Python sources/configuration are
unchanged from the fresh 178-file/fifteen-check report. No model is loaded by
this slice, and improved autonomous task completion is not yet established.

[Machine-readable evidence](../evidence/shared-handoff-construction-2026-11-27.json)
records commands, source custody and limitations. Next work belongs to the full
platform specification: inspect existing graph/queue/lifecycle contracts and
implement a reusable durable loop vertical slice through existing entrypoints,
with restart, policy and side-effect verification. Do not treat another narrow
inventory run as proof of scenarios A–J.
