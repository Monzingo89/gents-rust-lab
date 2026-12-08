# Crop native captures by reference

November 25, 2026. The complete [item-research requirements](requirements.md)
remain unchanged. This slice adds a source form to the existing native
`image_asset:crop` operation; it does not choose an item, model, actor or workflow.

## Interface and service ownership

The prior actual CEO attempts repeatedly supplied a wrong source hash, then
asked the owner for a hash already present in native capture metadata. Cropping
can now take `capture_id`, the UUID returned by `public_capture`, instead of a
literal `path` plus `expected_sha256`. Optional `source_actor` selects a producer
whose capture is currently shared with the caller. The caller still supplies a
new PNG destination and a pixel rectangle. Source forms are mutually exclusive;
a supplied wrong literal hash is never ignored or replaced.

The original path/hash crop form and path-based inspection remain supported.
Tool IDs, grants, commands, workspace membership and model-selection ownership
are unchanged. Existing approved runtime procedures remain intact; this slice
does not install a skill grant or rewrite their approval pins.

The image operation reuses `public_capture::retained` and the existing repository
engine. That service checks run/actor identity, current sharing and policy epoch,
record/result integrity, the canonical source receipt and current file bytes.
Only native page screenshots and video frames are accepted as capture references.
Metadata is not a credential or an authorization grant.

The existing detached crop lifecycle still owns admission, cancellation,
computation and publication. Before publication it revalidates the capture and
requires the retained record to equal the one prepared, then rechecks the source
bytes and new destination. Frozen owner files, descriptor-relative confinement,
no-overwrite behavior and uncertain-effect handling remain in their existing
owners. The registry passes its injected repository engine through both phases;
standalone `Tool::execute` remains compatible.

The result adds `source_capture` only for reference-based calls. It identifies
the source actor, capture ID and original source-result hash. The existing actual
`source_path`, `source_sha256`, output artifact and rectangle remain available.
Inventory lineage resolves the canonical parent through the existing service;
no model text becomes image identity or accepted provenance by itself.

## Verification

The original image/capture baseline passed before changes. The first new
regression run failed three unsupported-reference cases, as expected. Its
negative results remain retained. One later test compile failed because an
integration test tried to call a crate-private validator; the test was moved
inside the contracts module without widening that API or removing its checks.

Seven integration tests now cover actual local pixel transforms, the old source
form, cross-actor sharing, mixed selectors, cross-run IDs, changed pixels, stale
epochs, missing canonical receipts, metadata mutation before publication,
page/frame kinds, frozen/cancelled writes, unresolved-row lineage/export and the
caller's repository observer. The shared operator schema accepts reference calls
and rejects mixed source forms. The reader fixture needs only crop permission,
not a separate inspect grant.

Broader checks passed: 107 MCP library tests (four ignored), the seven new cases
(one live probe normally ignored), the five original image tests, eleven item
research tests, five public-capture cases (two ignored), eleven repository tests,
475 harness tests (27 ignored), governance/queue/filesystem/intake checks, strict
all-target workspace Clippy, rustfmt and all eleven offline integration checks.
The final targeted tests/Clippy/format checks also passed after an adjustment that
only retains opt-in probe evidence as each step completes.

Python sources and lint/type-check configuration are unchanged from the previous
clean 176-file, fifteen-check report. No diagnostic suppression, new dependency,
model download, cloud fallback or component migration was introduced.

## Actual public-source probe

One explicitly bounded, model-free probe captured the actual public Wikipedia
page over the existing isolated browser/proxy path, receiving HTTP 200 and ten
loaded images. It passed the returned capture ID directly to the crop operation;
the caller supplied no SHA-256. A genuine 64-by-64 PNG crop was written, its source
hash matched the captured pixels, and its native receipt retained the capture ID.
The resulting row was recorded as unresolved and exported to CSV with native
source provenance and `identity_verified:false`.

The command passed in about 4.26 seconds. It made six completed native tool calls:
one capture, one crop, three batch operations and one export. There were zero
model calls, account actions or provider inference fees. Page/crop hashes and the
exported row were independently checked, and the retained SQLite snapshot passed
`integrity_check`. Hardware, electricity, peak memory and general performance are
not measured. Images, receipts, the database and the pre-dispatch source/binary
freeze remain in ignored private evidence storage; see
[the slice evidence](../evidence/capture-references-2026-11-25.json).

The small corner region is an API fixture, **not an item-finding crop**. This
probe is not a CEO run, model qualification or completion of the owner's task.
The previous failed CEO tasks and their unchanged acceptance remain retained;
no fresh CEO task was executed in this slice.

## Remaining work

Preserve bounded native artifact handles in inter-stage handoffs whose large
payloads are omitted. Add generic, source-bound spatial image observations so
models can choose an actual image region without guessed coordinates. Then use
the existing CEO repair path with retained execution failures; the CEO still
chooses any revised staffing/model/workflow within owner policy, followed by
normal architecture review, approval and independent task acceptance.

Video/ASR end-to-end qualification, owner-session and human-challenge resume,
explicitly authorized notifications, independent visual accuracy and thousand-row
execution remain under the complete original requirements. No owner spreadsheet,
account credentials or account-creation authorization has been supplied.
