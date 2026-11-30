# Native file arguments and action review

This slice preserves the complete [item-evidence requirements](requirements.md),
existing CEO decisions, owner permissions, native guards and original task
criteria. It does not qualify a completed research task.

## Shared input validation

Eighteen file fields across the existing inventory, document, image, capture,
public-media, transcription and transcript-matching contracts now declare
`x-workspace-relative`. `mcp/src/contracts.rs` checks that annotation using the
same `workspace_path::is_safe_relative_path` function as the descriptor adapter.
The harness already validates these contracts before admin review and dispatch;
native tools validate them again under current policy.

The decoder also receives a leading-slash restriction where there was no
existing pattern, plus an explicit relative-path description. That decoder hint
does not replace the complete native lexical rule or filesystem confinement.
Invalid absolute/traversal/hidden-component paths are rejected, never rewritten.
Valid missing paths remain schema-valid: this check performs no I/O and grants no
file access, readiness, source authenticity or execution authority. Unannotated
legacy and model-artifact path contracts keep their existing semantics.

No new registry, dependency, crate, runtime pool or service container is added.
The existing shared contract and filesystem services own the common rule.

## Historical failures and current arguments

The previous real trace contained a valid recovery proposal for `inventory.csv`,
but its admin judge described an earlier `/workspace/inventory.csv` failure as
if it were the current request's result.

`authorization_context::prior_requests` now compares earlier argument JSON with
the exact next request before historical write/read bodies are elided. The
authorization packet and metadata event expose argument hashes and separate
action/argument/actor/stage comparisons. Original requests and failures remain
retained; provenance hashes still refer to the original pre-elision records.

These comparisons establish no current file state or permission. Equal arguments
do not prove equal source bytes, success or failure. Different arguments do not
erase a historical failure. Workflow admission has no next-action comparison.
The admin retains its allow/ask/deny decision; the regression explicitly checks
that these annotations cannot normalize a mutating-operation veto.

## Actual bounded attempt

The [slice evidence](../evidence/native-arguments-2026-11-24.json) retains the
original failed trace, source identities, checks and the new negative attempt.
The new run read the actual canonical revision-seven CEO plan and its accepted
independent architecture assessment. It created a fresh governed job through the
existing preparation/intake/approval/executor APIs; no new staffing was authored
by the test driver. The source bytes, four original criteria, owner tool/model
ceilings and 64-call worker allowance were unchanged. No new CEO planning or
architecture-assessment inference, human answer, cloud inference, model download
or trial replay was used. Normal admin and stage reviews remained active.

Observed execution:

- The actual CSV imported into a native batch, and a native table read returned
  its one row with the original source hash and physical row number.
- The accepted stage handed off to the next CEO-selected actor, which captured
  a genuine public page as `page.png`, with native URL/time/hash provenance.
- The crop proposed a different source hash from the actual captured pixels.
  The native guard rejected it; no `item.png` was created.
- Recovery asked whether `item.png` was absent and whether cropping was intended.
  The pre-frozen stop-on-unanswered-question condition cancelled this run without
  an answer. The owned harness and descendants shut down normally.

There is no successful crop, visual review, recorded outcome or exported result
from this attempt. The unchanged task oracle failed. Four failed local model
dispatches have unknown token usage; completed replies and tool receipts are
reported separately. Static/fixture passes are not research completion.

Validation passed: 470 harness tests (26 opt-in tests ignored), 105 MCP library
tests (four ignored), strict workspace Clippy, rustfmt, the durable autonomy smoke
and all eleven offline baseline checks. The selected native file/media suites
reached 46 passing and four ignored tests. Their initial combined command timed
out at its 420-second outer bound during a later executable startup; that failure
is retained. Only the unfinished targets were subsequently run in separate bounded
commands, with no assertion or internal test-timeout changes. The startup delay's
cause is unproven. No ignored live/model test was enabled or promoted to a pass.

## Remaining work

The next concrete issue is the image-crop effect boundary. Its implementation
rejects the source hash before transformation/publication, but the generic
registry marks possible external effects before calling it. Consequently that
precondition failure loses its precise no-crop diagnostic behind an uncertain
write warning. Reuse the existing detached prepare/compute/commit service when
repairing this; preserve hash checks, current grants, no-overwrite publication
and genuinely uncertain post-write failures. Do not silently replace a hash,
assume an output is absent or replay an uncertain effect.

Crop/object accuracy, actual video/YouTube work, runtime skill assignment,
credential/session custody, CAPTCHA/2FA resume, authorized notifications and an
owner-supplied thousand-row list remain under the full requirements. Python
sources and checking configuration were unchanged in this slice; the retained
176-file Ruff/Pyright/mypy result still matches those source bytes. The incumbent
service and monorepo boundaries remain untouched.
