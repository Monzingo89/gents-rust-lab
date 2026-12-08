# Local timestamped transcription
ID: local-transcription
Version: 1.0.0
Status: APPROVED-LOCAL
Scope: generic offline audio/video leads, never item identity authority

This procedure grants no capability, spending allowance or model authority.
The CEO chooses models, staffing and methods under current owner ceilings.

1. Prefer accessible actual timestamped captions when available. `public_media`
   retrieval and `audio_transcribe` inference have separate grants. A downloaded
   video must have an actual native source receipt or remain source-unverified.
2. With `transcription_models`, discover installed model IDs and profile digest.
   Discovery loads nothing. Before dispatch, the owner-approved intake must bind
   `allowed_transcription_models`, `transcription_profile_sha256` and
   `max_model_calls`. Neither a model response nor this skill installs them.
3. With `audio_transcribe`, select an approved model_id, pinned workspace source
   path/hash, start_ms, duration_ms and NEW `.json` output. Optional language
   selects a supported language code. A window is at most 180 seconds and may
   have a lower configured ceiling. There is no automatic chunking, cloud
   fallback, model download or retry. Use another explicit bounded call only
   when current authority and remaining owner allowance permit it.
4. The host takes the existing exclusive runtime/media leases, checks installed
   checkpoint identity and observed capacity, and runs the decoder/model with
   no network and no credential environment. Committed reservations survive
   failures, cancellation and uncertain effects. Reconcile retained output
   hashes and actual receipts before considering another attempt.
5. Retain the actual native envelope and timestamped JSON. ASR text is generated
   and unverified; its estimated timestamps are leads, not observed video-frame
   times, speech accuracy or provenance for an arbitrary URL. The worker reports
   a disclosed 20 ms endpoint tolerance. Ordinary token counts are unavailable.
6. `transcript_match` can rank the JSON against a generic inventory row. Its
   source-provenance flag currently recognizes native public captions only;
   carry the ASR envelope explicitly in a currently authorized handoff. Never
   manufacture public-caption provenance for generated text. Seek/play/pause
   the actual associated video, retain actual frames and crops, and preserve
   required attribute mismatches/unreadability for independent visual review.

Current native isolation supports macOS and the installed CPU Whisper adapter.
Model IDs and cache/runtime paths belong to owner configuration; product types,
staffing and a fixed model workflow do not belong in this procedure. Model
packages are installed trusted host code, not a sealed package attestation.
