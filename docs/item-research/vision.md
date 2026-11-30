# Selected local visual review

The existing `image_review` path now supports explicit installed-profile choice,
source hashes and the shared owner call allowance. This advances requirements
9, 13 and 15 of the [full goal](requirements.md). **The first actual image-reading
oracle failed.** Successful local execution does not establish item accuracy.

## Reused boundaries

`crates/harness/src/visual_review.rs` extracts the old visual orchestration from
`autonomy.rs`. It uses the existing App, actor/run Scope, RuntimePool, ModelPins,
company approval/policy, inference allowance and Python broker. No crate,
scheduler, executor, model pool or dependency-injection container was added.

`mcp/src/vision_profiles.rs` owns configured Rust profile selection and admission
metadata. Existing native `discover_models` and legacy `models_inventory` both
expose `vision_profiles`. Discovery loads nothing and grants nothing. Model IDs,
artifact paths/pins and memory floors are owner configuration. The CEO selects
the actual model and reviewer; runtime code does not choose a fixed item type.

For explicit review, approved intake binds `allowed_vision_models`,
`vision_profile_sha256` and `max_model_calls`. Current `image_review` grants remain
separate. Requests supply model_id, 1..2 PNG paths, their exact expected_sha256
mapping, a question and optional max_tokens in 64..1024. The shared immutable
approval check verifies actual encoded intake, owner and digest. A committed
reservation survives subsequent preparation failure, cancellation or uncertainty.

Inside the existing exclusive runtime operation, review takes the existing media
file lease, checks observed available memory, verifies the model and projector
through ModelPins and checks current approval/grants/images immediately before
launch. It polls those current bindings during execution. Revocation/cancellation
asks the existing broker to stop and awaits its cleanup. Delivery rechecks pins,
scope, pixels and actual selected profile. Results carry model/projector hashes,
selected ID, call ID and reservation metadata. Exact tokens and peak/GPU memory
remain unknown; output retains the existing finite token cap.

Events now identify the actual scoped reviewer and selected model. Existing
`call_started` describes a queued review; `call_completed` means an observation
returned, **not** task acceptance. Precise model-inference start/end telemetry
and browser/building visual verification remain separate unfinished work.

The Python broker's in-memory command owner now starts a trusted stdlib watchdog.
After its handshake, broker death/EOF stops the owned process group even when
Python cleanup cannot run. Normal, timeout and signal cleanup reap owned
processes. A no-model subprocess regression observes the watchdog and kills the
broker, then verifies its controlled child stopped. This is distinct from a
measured end-to-end cancellation trial on the actual multimodal backend.

## Compatibility and source custody

`config/vision.local.json` now has version 1, default_model_id and a profiles map.
The installed legacy default retains its original label, model and projector.
Repository readers were traced and updated. Python's adapter still accepts the
old flat single-profile shape for external legacy callers; omitted model_id
retains the configured default. If the intake freezes a vision ceiling, omission
cannot evade it. New item-research calls use explicit selection and pinned inputs.
External consumers that directly assume the old flat JSON shape need a separate
compatibility review; none were found among first-party readers. Configuration
changes require the existing rebuild/profile-digest admission.

The existing network-denied macOS workspace sandbox remains the execution
boundary. No cloud route, model download, source-image generation, account access
or grant installation was added. Installed native/dynamic-library packages are
trusted host code, not a sealed package attestation. The first-party code stays
in the root harness/MCP workspace; model weights remain ignored. Container build
inputs include the newly embedded Python sources; a Linux runtime/image build
was not qualified.

`local-visual-review` is an opt-in procedure in the existing item-research
catalog. Catalog presence does not install runtime grants. Model observations
remain generated/unverified and identity_verified=false. Existing original
evaluators, privacy checks and the exact visible-marking oracle remain intact.

## Actual trial and unresolved quality

The frozen trial used an existing actual public-source crop of five fanned
playing cards, with exact source/model/projector hashes and one allowed call.
Its independent oracle expected the visible ranks/suits, left to right:
ace of spades, two of diamonds, three of spades, four of hearts, five of clubs.
These are experiment data, not a product-specific runtime workflow.

Actual local review completed in 6,929 ms for the broker operation, including
native load/inference. It omitted the ace and returned the five of clubs twice,
with no reported uncertainty. The execution gate passed; the content oracle and
the opt-in Rust test **failed**. No successful item identity, general OCR quality,
held-out vision qualification or CEO task is claimed. The next visual
qualification should improve actual source/crop information and independent
comparison while retaining the failed sample and unchanged oracle.

An earlier probe failed before model execution because Cargo used the crate
directory. Its consumed reservation, events and evidence remain under
`crates/harness/data/vision-trials/`. The corrected probe uses the repository root
and restores its original directory afterward; it runs alone with --exact.
Both trials retain their company databases and run journals in ignored data.
Only one model operation completed across the two dispatch attempts; provider
inference fees were zero, excluding development, electricity and hardware.

The [evidence manifest](../evidence/selected-vision-2026-11-22.json) records the
failed oracle, successful execution, non-generative checks, original-file
preservation and measured limits. The actual operation preceded a final extra
prelaunch authority recheck; later fixtures cover that small Rust change. It was
not repeated as a fresh model call on the final build.

The full goal still requires stronger visual/attribute evidence, live native
phase forwarding, account/session custody, human challenge resume, optional
authorized notifications, spreadsheet task intake and a real CEO public-item
trial. Actual thousand-row model throughput, its aggregate budget lifecycle and
XLSX display-only numeric identifier formatting remain unqualified. Model
observations must never remove supplied required attributes to obtain a match.
