# Native image regions for source crops

November 25, 2026. The complete [item-research requirements](requirements.md),
original evaluators and CEO model/workflow ownership remain unchanged.

Previous actual CEO attempts guessed crop coordinates and supplied a wrong source
hash. Native capture references remove the manual hash requirement. This slice
also lets an agent select a measured region through `image_index` instead of
guessing its rectangle.

## Browser observations and native consumers

The existing isolated, anonymous browser scans at most 128 main-frame `img`
elements, with a five-second admission window for that scan. It obtains boxes
through Playwright's native browser box-model API, rather than page-defined
`getBoundingClientRect`. It holds element handles and measures again after the
page screenshot. Only unchanged, finite, positive boxes are projected into the
actual PNG's pixel space and clipped to its viewport. At most 24 regions survive,
ranked by area with deterministic DOM-order ties. This adds no network operation,
account capability or image download.

`image_geometry.version:1` explicitly describes these observations as
`bracketed_not_atomic`, with no occlusion or identity verification. Stable boxes
do not establish stable image content, visibility, an unobstructed object or a
semantic match. CSS backgrounds, canvas content and child-frame images are not
enumerated. The screenshot and existing explicit crop form remain available.

Each candidate has an `image_index`, pixel `box` and bounded untrusted hints.
Missing, data/blob, oversized or credential-bearing declared image URLs are
omitted rather than reconstructed. Native privacy checks still run; preview
redaction also removes candidate text/URL hints. Numeric geometry remains source
metadata, never permission or identity approval.

The existing capture service validates geometry against actual PNG dimensions
before publication, retains it under the canonical metadata hash and projects
three candidates into the normal tool result. `capture_read` can page the full
bounded `image_candidates` section under current sharing/epoch/receipt checks.
Older captures can lack this section; no coordinates are inferred for them.

`image_asset:crop` accepts a native `capture_id`, optional shared `source_actor`,
one actual `image_index`, and a new PNG destination. The existing literal
path/hash/box and capture-ID/box forms remain supported. Rectangle/source forms
are mutually exclusive. Unknown indices, inconsistent geometry and old captures
without it fail before crop publication. The same capture service rechecks
sharing, epoch, canonical receipt and source pixels before computation and again
before publication. The crop result records `source_image_index` and native
parent lineage, while semantic identity remains unverified.

## Evidence and limits

Both new regressions first failed against the old API, then passed. The real
confined-browser fixture verifies native geometry despite hostile page methods,
clipping and exclusion of hidden/offscreen regions. Numeric tests cover scaling,
changed boxes and bounded ranking. Native cases cover current sharing without an
inspect/metadata grant, mixed/unknown indices, malformed or missing geometry,
publication-time mutation and unresolved inventory lineage. One synthetic old
capture initially omitted the PNG dimensions that real older results already
contain; correcting that fixture retained the original rejection assertion and
did not alter production guards. The failed run remains in private evidence.

Core/harness tests, strict Clippy, rustfmt, affected governance/intake checks,
18 browser/network tests and all eleven offline integration checks passed.
Python sources/configuration are unchanged from the fresh clean 176-file,
fifteen-check report. No workspace, dependency, grant, evaluator, model policy,
runtime pool or factory changed.

A bounded real public-source API probe passed in 4.34 seconds. It supplied no
coordinates or hash, captured an HTTP-200 page, selected the first native
area-ranked region fixed before dispatch, wrote a genuine 252-by-190 crop and
exported one unresolved row. The crop visibly contains a fan of five playing
cards. Native hashes/lineage and the retained SQLite snapshot were independently
checked. This is one spatial API case, not semantic localization, model/vision
qualification or a CEO task. It made six native calls and zero model/account
calls, with zero provider inference fees; peak/GPU memory, electricity and
hardware cost are unmeasured.

A separate actual CEO repair preserved the original owner input, source,
criteria and tool ceiling at planning revision 8. The existing policy selected
the local planner, which chose its four-stage team. Fresh independent review
with different pinned weights accepted the architecture; the prior revision 7
and its accepted assessment remain retained, not rewritten.

One fresh execution of that exact plan used the normal intake/approval/policy
gates, the original 64-call allowance and deadline, and no human answers. Intake
and capture/crop stages were accepted. The worker chose the existing literal
path/hash interface and copied the exact measured rectangle from its fresh
native capture. Its crop bytes equal the independent component probe's crop.
No coordinates, index, model choice or workflow were injected into the worker.

The task still failed. Two subsequent `image_review` requests chose an
owner-permitted local model but omitted the required per-image hash map. Native
checks rejected them before vision inference. The run then asked for the crop's
hash and was cancelled under its frozen no-assistance rule. No row outcome,
export or whole-task acceptance was established. Thirty completed local replies
reported 190,596 input and 4,945 output tokens, with zero provider fees; the
original failed report's unknown total-cost field remains unchanged. The command
took 624.84 seconds including startup/cleanup. All observed owned harness/backend
PIDs were absent afterward, and the incumbent service remained healthy.

Five operation denials also occurred before the first stage recovered; retained
structured replies show repeated ungranted `item_batch:claim` proposals. Next,
align scoped proposal schemas with actual operation grants and express the
explicit-vision hash requirement in the input contract. Keep native guards,
independent evaluators and acceptance intact. Exact results, failures, source
hashes and limits are in [the slice evidence](../evidence/image-regions-2026-11-25.json).
The full video/ASR, owner-session/human-challenge, optional authorized notifications
and thousand-row qualification requirements remain alongside CEO completion.
