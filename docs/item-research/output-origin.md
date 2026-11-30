# Source media and generated media routing

The item-research request requires genuine source pictures and video frames.
The prior output router treated every image/audio/video deliverable as requiring
an image/audio/video generator. That conflated output modality with production
method and could demand unwanted generated replacements for screenshots.

The existing local output classifier now reports `modalities` plus an explicit
`generated_modalities` subset. Captured images remain images; they are not relabeled
as text to avoid a capability check. The native decoder enumerates all 53 valid
distinct modality/generation combinations. Runtime parsing still rejects unknown
fields/kinds, duplicates, text synthesis labels and generation outside the output
set. The old classification failure's exact rejected text remains withheld; this
change does not claim a retrospective diagnosis of that response.

The architecture review requires synthesis engines only for generated media.
Source images require a planned public screenshot/frame capture or native crop;
source audio/video requires the registered bounded MP4/WebM download operation.
This does not imply arbitrary format conversion or verified stream playability. Read-only inspection,
captions and a generator cannot stand in for those source producers. Audio-to-text
is text output and does not require an audio generator. The independent judge sees
the source producer alternatives and the actual proposed stage order/handoffs.
These are capability checks, not proof of an installed runtime, accurate pixels,
speech, task completion or execution permission.

Older retained classifications without the new field conservatively retain their
original generation requirements. Nothing backfills or reinterprets old approvals,
jobs or assessments. Existing runtime admission, model pins, owner budgets,
cancellation, per-actor grants, native receipts and final acceptance remain intact.
No new service, crate, dependency, executor, model pool or DI container is added.

Classification rejection now retains one host-defined diagnostic category:
receipt validation, input binding, JSON contract or intent contract. Raw rejected
text remains withheld with its hash and measured usage, and no automatic replay
is added. Static tests exercise every category without provider calls.

## Checkpoint contract correction

Inspection also found that the preceding planning slice's same-actor prerequisite
was too strict for `item_batch:release`. Recording requires the claim holder;
release also permits the batch creator to relinquish another actor's active claim.
The native implementation was already correct. A native regression exercises a
creator with create/release permission and no claim permission, then proves the
released token cannot record an outcome. Planning now requires own claim capability
for recording only. Its earlier new test's release expectation was corrected to
match this exercised native contract; original native permission/token checks and
mission acceptance criteria are unchanged.

## Evidence and remaining scope

The [evidence manifest](../evidence/output-origin-2026-11-24.json) separates native
fixtures, static checks and actual local model calls. The complete
[requirements](requirements.md) remain the goal; no fixture pass qualifies a
thousand-row research workload or independent image recognition.

One reassessment reused the actual retained CEO plan, exact request, CSV bytes,
acceptance criteria, owner ceiling and worker budget. It made no new planning
request. All three actual architecture responses passed protocol validation. The
classifier returned text plus image with an empty generated subset; source image
capabilities were planned and no generator was required. The independent judge
returned `revise`. That result was retained without override and no job ran.

A separately bounded repair turn uses concrete native record/release and evidence
ordering feedback, retains the original acceptance and every original trial
assertion, and additionally checks that an exported row links the current crop,
source screenshot and native public capture. The CEO retains staffing, model and
orchestration choices. Its outcome is recorded separately in the evidence manifest;
an accepted output-classification protocol is not a successful research task.

The repair retained four actors and still did not adequately change the evidence
ordering. Its classification again returned text plus source image with no
generator. The independent judge requested three actors instead, returning
`revise`. No job, tool execution or approval followed. Across these two trials,
seven new local inference receipts report zero provider fees; the reused old plan
receipt is not counted again. The stronger export-linkage oracle was not reached
because neither assessment authorized execution. Model/staffing/task quality,
whole-company/GPU peak memory and hardware/electricity/development cost remain
unqualified. The original failed classification record is unchanged.

Fresh verification passed 460 harness tests (26 opt-in cases ignored), 57 affected
native inventory/replanning/governance/queue/workspace tests, two existing
architecture UI contract tests, strict workspace/all-target Clippy, rustfmt and
the frontend build. All eleven fixed offline baseline checks passed with no
generative calls. All 176 first-party Python files passed Ruff, formatting,
Pyright and Mypy under unchanged checking rules. The original synthesis-routing
tests still pass. New coverage exhausts the 53 finite classifications, validates
generation/source separation and safe failure metadata, and exercises native
creator release without claim permission. A full workspace/platform suite was
not rerun; its earlier broad-suite startup timeout remains unqualified.

Authenticated browser session custody, actual human CAPTCHA/2FA resume, authorized
notifications, real YouTube matching, broker/runtime-skill integration and
independent speech/image/item accuracy remain open. No owner inventory or account
authorization has been supplied. The existing `npm run company` command and
building UI remain; the incumbent process is preserved and uses its older sealed
bundle until a separately managed update.
