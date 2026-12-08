# Governed local ASR

This slice adds actual offline transcription to the existing native tool
registry. It advances requirement 7 of [the full goal](requirements.md); it does
not complete the inventory company workflow or qualify speech/item accuracy.

`transcription_models` lists owner-configured IDs, checkpoint identity,
runtime/cache presence and the configuration digest. It does not load a model
or install a grant. `audio_transcribe` takes an explicit selected `model_id`,
confined source `path`/`expected_sha256`, `start_ms`, `duration_ms` and NEW JSON
`output`. Optional language selects the ASR language. Product attributes remain
data and the CEO retains model/staff/workflow selection.

## Existing owners reused

- The root Cargo workspace still owns `crates/harness` and `mcp`. No crate,
  model pool, registry, executor or dependency-injection container was added.
- The harness's frozen run-wide inference allowance is now implemented once
  in `mcp/src/service/inference_allowance.rs`. The harness adapter retains its
  existing company connection and immediate transaction. The native detached
  dispatcher borrows its own authorized transaction. Shared verification binds
  encoded intake, digest, local owner approval and the 1..1024 attempt ceiling.
  Committed reservations survive runtime preparation errors, cancellation and
  uncertain effects; a reservation is not proof of inference.
- The old media file lock is extracted without changing its path/locking
  contract. Transcription reuses it. A trusted `exclusive_local_model` tool
  requirement replaces the harness's image/audio name list for the existing
  `RuntimePool::operation` lease. Discovery does not take that lease.
- Capture and ASR share one frozen-input/new-output admission guard in
  `owner_inputs.rs`, preserving each caller's existing byte ceiling. Final
  fixtures exercise changed sources, protected inputs and existing outputs.
- `DetachedCall` retains dispatch intent, releases the database writer during
  execution and rechecks policy, active job and approval before publishing.
  ASR also checks current authority during the worker and rechecks source bytes
  and the immutable approved intake at delivery. Process/Watchdog owners retain
  parent-death/cancellation process-group cleanup.

Before ASR, approved intake must contain `allowed_transcription_models`,
`transcription_profile_sha256` and `max_model_calls`. Current actor tool grants
are separate. Model-generated JSON and the opt-in `local-transcription` runtime
procedure grant none of them. Existing jobs/grants are not migrated.

## Runtime and bounds

`config/transcription.local.json` selects installed runtime/cache paths and
profiles. Currently one locally cached CPU Whisper checkpoint is configured;
runtime code accepts its ID as data rather than choosing that model itself.
Missing checkpoints/runtimes, changed checkpoint hashes, unsupported profiles
or unavailable isolation fail explicitly. No installer, cloud fallback or model
download path was added.

The source is at most 64 MiB. A selected window is 1..180 seconds, bounded by the
profile's lower ceiling. The fixed FFmpeg call decodes actual mono PCM at 16 kHz
with file/pipe protocols only. CPU inference sets PyTorch's intraoperation
thread limit to two; total OS thread count is not measured. There is a 180-second
host deadline and existing owned-process watchdog. The worker also limits CPU time,
descriptors and file sizes. Admission requires at least the configured observed
available-memory floor; this observation is not a guaranteed hard RAM limit.

The macOS profile denies network, unrelated home/workspace contents and
unrelated executables. It permits read-only installed Homebrew runtime code,
system libraries, the selected checkpoint/worker and private scratch. Only
Python's launcher/observed framework executable and the decoder can execute.
Input bytes are copied into private scratch; worker environment contains no
credentials. Checkpoint, Python launcher/framework, decoder and worker hashes
are bound to the result. Installed Python/dynamic-library packages are trusted
host dependencies and **are not a sealed package attestation**. Other platforms
fail explicitly; no Linux isolation/runtime qualification was performed.

The shared timestamp DTO validates nonempty bounded segments. Model timestamps
are estimates; the worker discloses its 20 ms endpoint quantization tolerance.
Output is privacy-checked and created without replacement. Current input hashes,
frozen input guards and approval still apply. ASR text is generated/unverified,
with speech accuracy and item identity false. Token/context usage is unknown.

## Evidence and limits

One frozen actual trial used the existing downloaded public W3C trailer, selected
the installed model explicitly, allowed one operation and decoded 29,994 ms.
The worker returned two timestamped segments in 5,034 ms and reported peak worker
RSS of 603,226,112 bytes. These worker measurements exclude compilation, the
parent, decoder peak and GPU accounting. The bounded command took 43,787.741 ms
including compilation. There were no downloads or network/cloud inference;
provider inference fees were zero, excluding development/electricity/hardware.

The saved native audit contains actual `decode_started`, `model_loading`,
`inference_started` and `inference_completed` phases. The envelope retains the
output hash and committed parent-reservation metadata. Production phase rows
are a durable native journal; **live forwarding into the building UI is still open**.
Existing tool start/result events remain the interface path.

The first trial failed before any worker event because the installed Python
launcher needed its observed framework executable. Its frozen criteria and
dispatch/failure audit were retained. The disposable trial databases are removed
after testing; the shared-ledger regression separately proves that failed
execution does not refund a committed reservation. A no-model sandbox probe then
proved interpreter startup and denial of an unrelated sentinel, network and
unrelated executable before the corrected fresh trial. Original privacy and
acceptance evaluators were not relaxed.

The actual ASR trial used the current worker/configuration bytes. It preceded
the final extraction of the shared destination guard and budget-failure test;
subsequent native fixtures and the unchanged integration baseline cover those
changes. It was not repeated as another successful inference on the final Rust
build, and retained fixture receipts do not authorize a new run or policy epoch.

The [slice manifest](../evidence/local-transcription-2026-11-22.json) links
successful/failed frozen trials, current source identities and checks. This is
infrastructure evidence, not a real CEO task, speech accuracy qualification,
YouTube compatibility qualification or exact-item finding evidence.

`transcript_match` accepts the resulting timestamp JSON as untrusted leads.
Its proven source flag currently recognizes native public captions only;
preserve the ASR envelope separately in a current authorized handoff. Do not
invent public-caption provenance or assume an arbitrary supplied URL matches
the transcribed bytes. Cross-source ASR lineage qualification remains open.

Independent visual/model review, live phase forwarding, owner account/session
custody, CAPTCHA/2FA resume, optional authorized notifications, spreadsheet task
intake and an actual CEO item trial remain required under the unchanged full
checklist. Existing image/audio/legacy vision paths have separate allowance
handling; sharing the ASR ledger does not claim they all use it yet.
