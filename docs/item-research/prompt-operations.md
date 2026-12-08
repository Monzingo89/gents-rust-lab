# Operation grants in role prompts

November 25, 2026. The full [requirements](requirements.md), CEO-owned choices
and current native policies remain intact.

The decoder already restricted proposals to an actor's operation grants. Role
prompt catalogs still retained each tool's complete input schema. A frozen
intake actor granted `table_document:read` therefore saw create, update and row
deletion alternatives, and an actor granted `item_batch:create` saw later batch
operations too. This was misleading prompt metadata, not permission to execute:
the decoder and native service continued rejecting ungranted operations.

A red regression demonstrates this mismatch through the existing assignment
recovery packet. The fix extracts the decoder's existing root-operation
selection into one shared function and applies it to role prompt inputs after
current policy filtering. Ordinary model admission and assignment recovery use
the same projection. Broad tool grants, legacy ungoverned callers and opaque
adapters retain their previous shapes. Nested payload fields named `op` remain
data, and all valid variants of a granted operation remain available. Native
authority, actor identity, operation validation, effects and policy epochs are
unchanged; a prompt or decoder schema never grants execution.

Canonical contract discovery remains separate. `tool_describe` still returns
the complete compiled contract/input schema and its stable canonical hash.
The scoped prompt retains that original hash rather than hashing a projection
as if it were the compiled contract. Catalog compaction preserves it. Existing
native discovery assertions and actual stdio receipt tests remain unchanged.
The global capability catalog and schema cache are not mutated.

Tests compare the resulting prompt inputs to the existing decoder projection,
including sequential-plan contracts, verify repeated projection is stable,
retain canonical retrieval/hash behavior through large-catalog compaction, and
cover broad/legacy/opaque shapes and an unsupported operation. Existing decoder
tests retain nested-data and all crop-form coverage. The assignment regression
also checks that native policy still denies an ungranted row claim.

For four compiled capability entries in the fixed metadata fixture, serialized
prompt bytes fall from 16,143 to 8,784. This measures that fixture's JSON bytes;
it is not a tokenizer, latency, memory or real-model task-quality measurement.
Full descriptions remain available and may describe sibling operations; the
current operation grants and projected argument schemas govern the proposal.

Validation includes the MCP library, unchanged native discovery transport tests,
harness tests, strict all-target offline Clippy, rustfmt, native denial suites
and all eleven offline integration commands. Opt-in tests remain opt-in. No
evaluator, model profile, workflow, tool grant, dependency or configuration was
changed. The separate fresh 178-file/fifteen-check Python report remains valid
for byte-identical Python source and checking configuration.
Final results pass: 114 library cases (four ignored), two discovery cases,
488 harness cases (27 ignored), 46 denial cases and all eleven integrations.

The initial strict all-target Clippy invocation reached its existing 240-second
limit without reporting a diagnostic. That timeout and verified owned-group
cleanup remain retained. The identical cached retry passed in 217.76 seconds
under the same limit; no
warning level, target, assertion or resource limit was relaxed.

The first native denial command passed 32 cases, then reached its original
180-second limit while starting the final workspace-file binary. The identical
cached retry retains the same cases and limit. The timeout is retained separately
from the final result; no assertion failure was reclassified as success.
All 46 cases passed on that retry in 34.68 seconds.

This slice has no new real-model trial and does not establish a completed row
claim/outcome/export or improve the previous failed task's status. Before the
next unchanged public-source CEO trial, inspect current-assignment context and
the all-history claim repetition guard; a thousand-row workflow needs valid
successive claims without permitting uncertain-effect replay. Then continue
the entire checklist, including independent visual matching, video and human
session handoffs. [Source-bound evidence](../evidence/prompt-operations-2026-11-25.json)
retains both the original failure and validation.
