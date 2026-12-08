# Public media sources and caption leads

November 22, 2026, local time. The full [item-evidence goal](requirements.md)
remains active. This slice implements actual public caption retrieval and
complete bounded MP4/WebM acquisition. It does not establish a successful CEO
item-search mission, local ASR, general YouTube compatibility or verified item
identity.

## Existing owners

`public_media` uses the existing native registry, detached admission/revalidation
service, owned process-group/watchdog, isolated browser and public HTTPS
transport. It shares `public_capture`'s runner and injected repository engine;
there is no additional executor, model pool, database provider or workflow.
The single tool adapter now represents two actual public-source capabilities.

The existing source table gains a `tool` column with a transactional, additive
migration defaulting historical rows to `public_capture`. Existing IDs, hashes,
metadata and receipts are preserved. Retained artifacts bind the actual producer,
run/actor/epoch, canonical receipt, published metadata and current complete bytes.
Current sharing rules still apply before an artifact can establish provenance.

The root Cargo workspace remains `crates/harness` and `mcp`; Tauri remains
excluded, and frontend/dependency ownership is unchanged. Installed Node,
Chromium, ffmpeg and Whisper are third-party runtimes. The cached Whisper weights
are external model data, not first-party source. Nothing was moved into Cargo,
no Git metadata/history was deleted, and no production company was restarted.

## Operations

`public_media op=captions` discovers actual HTML5 caption/subtitle tracks or
available public YouTube player metadata. `language` and `track_index` select
tracks. With `direct:true`, the URL identifies an actual public caption file;
language and automatic-caption status remain unknown when the source does not
provide them. Bounded page clicks are available only for page discovery.

The shared Rust transcript type validates both imported JSON and newly acquired
captions. The parser supports bounded VTT/SRT, YouTube JSON3 and timed-text XML.
It rejects invalid/missing timestamps, external XML entities/DTDs, excessive
depth/events/text and oversized inputs. It normalizes cue text into the existing
`{segments:[{start_ms,end_ms,text}]}` format without model calls. This is a
supported subset, not a claim of complete conformance to every caption dialect.
The primary format references are [WebVTT](https://www.w3.org/TR/webvtt1/) and
[MDN's caption example](https://developer.mozilla.org/en-US/docs/Web/Media/Guides/Audio_and_video_delivery/Adding_captions_and_subtitles_to_HTML5_video).

`transcript_match` now reports source provenance when the exact current transcript
file has an accessible canonical `public_media` caption receipt. A manually
supplied transcript remains provenance-unverified. Ranking and provenance never
establish speech accuracy, video alignment, search completeness or item identity.
All nonempty inventory attributes remain required.

`public_media op=download` selects an available complete public MP4/WebM
representation, or accepts a public media-file URL with `direct:true`. It bounds
requests, time and response-body bytes; it validates ranges, total length,
representation validators and container signatures. Missing/changing range
identity, oversized responses and HTTP failures fail explicitly. It never
silently truncates a video or downloads another source as a successful result.
Production results retain `playability_verified:false`; an independent decoder
check in one trial does not qualify arbitrary future files.

The explicit binary publication API permits up to 64 MiB for this reviewed media
capability. Existing binary publication retains its 8 MiB default, ordinary text
reads retain their 16 MiB ceiling, and document/caption tools retain their smaller
bounds. Descriptor confinement, frozen-input protection and atomic no-replace
publication remain in place. The browser can write only its profile subdirectory;
the trusted controller's binary output lives outside that writable area. Binary
bytes travel through a private file, not MCP/model context or oversized JSON hex.

Anonymous contexts forward no cookies or bearer credentials. Signed resource
URLs discovered from a page stay transient; model packets retain their origin
and URL digest. Ciphered/DRM, authenticated, challenged or unavailable sources
remain unavailable. No signature/challenge bypass, model download, cloud
inference or account/email authority was introduced. Public YouTube metadata
handling has fixture coverage; an actual public YouTube retrieval is unverified.

`public-captions` and `public-video-download` are opt-in procedures in the existing
item-research domain. Their catalog entries install no runtime permission.

## Concrete failures and compatibility

An initial actual-caption trial was blocked by the unchanged privacy gate.
Standalone 13-digit host millisecond timestamps can accidentally satisfy its PAN
checksum check. New capture protocol version 2 uses UTC date strings
(`captured_at` and document `received_at`); subtitle offsets remain integer
milliseconds. Existing retained records are read in their original form. A
regression keeps detection of standalone card-number patterns active. Original
privacy/evaluator code and its assertions were not relaxed.

The next trial acquired captions and native source-linked ranking, but the MDN
video endpoint returned HTTP 503. That failed trial and its frozen criteria are
retained. The final independent video example uses the public W3C Sintel trailer;
it does not silently replace a requested item's source in production. These two
caption/video examples are explicitly **not qualified as an aligned pair**.

The shared verifier implementation digest now includes the filesystem adapter and
path rules. Future boundary changes invalidate cached observations. Historical
qualification manifests were not rewritten or promoted.

## Actual evidence and remaining work

The [slice manifest](../evidence/public-media-2026-11-22.json) records source
identities, successful/failed checks and private artifact locations. The actual
public-source trial retained 14 normalized caption cues and a complete 4,372,373
byte video acquired across ETag-bound ranges. A separate, OS-confined ffprobe
observed H.264 video, AAC audio and 52.208333 seconds in that file. Source/receipt
tampering and unshared-actor reads remain rejected. Synthetic red/blue playback,
HTML5 caption discovery and range faults are separate fixture evidence.

Python static checks remain clean for all 174 first-party files. This slice adds
no Python source or type/lint suppression. Check command:

```sh
.venv/bin/python scripts/check_python.py
```

At the time of that media-source slice, the host had an installed Whisper CLI
and a cached checkpoint, but no governed
ASR tool was added yet. The subsequent [governed local transcription slice](transcription.md)
implements and exercises that separate native capability. Local transcription must use the existing inference
lease, current owner model admission/budgets and source-bound receipts before
it becomes a company capability. Independent local vision/model selection,
owner credential/session custody, human challenge resume, optional authorized
notifications, spreadsheet task intake and the bounded real CEO mission remain
required. Downloaded files and an installed executable do not establish those
capabilities or completion of the example 1,000-item inventory.
