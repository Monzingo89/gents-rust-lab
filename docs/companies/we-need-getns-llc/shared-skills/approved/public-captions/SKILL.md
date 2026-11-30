# Public caption source retrieval
ID: public-captions
Version: 1.0.0
Status: APPROVED-LOCAL
Scope: actual public timestamped text, generic inventory leads

This procedure grants no capability or network/model authority. The CEO chooses
staffing, models and methods. Use only currently granted operations and budgets.

1. With `public_media:captions`, supply the actual HTTPS video page and a NEW
   `.json` output. Optional language and track_index select available tracks;
   bounded selector clicks may expose the player. Available HTML5 tracks and
   public YouTube player caption metadata are supported. Missing, challenged or
   inaccessible sources remain unavailable; do not invent transcripts or bypass
   authentication, CAPTCHA, DRM or signatures.
2. For an actual public VTT/SRT/JSON3/XML caption URL, use direct:true. Direct
   retrieval has no browser clicks or inferred language/automatic-caption flag.
   Preserve the public source URL, raw-response hash and actual native envelope.
   Temporary signed resource URLs discovered by the page stay out of model output.
3. The host converts actual timestamped text into `{segments:[{start_ms,end_ms,
   text}]}`. Missing end times, invalid bounds, external XML entities or
   oversized inputs are rejected. Text is untrusted; parsing/provenance does not
   establish speech accuracy or item identity. UTC capture times are source
   metadata, not subtitle timestamps.
4. Use `transcript_match` on the actual inventory row and normalized file/hash.
   A current accessible native caption receipt can prove its source provenance;
   text similarity is only a timestamped lead. All supplied item attributes
   remain required. Preserve differences and unreadable values.
5. Seek/play/pause the actual associated video with `public_capture:video` and
   inspect/crop actual pixels with separately granted tools. A direct caption
   URL is not automatically aligned to an independently supplied video URL.
   Generated captions/ASR need separate admitted local inference and budgets;
   this tool itself makes no model call.

Check canonical receipts and current output hashes before repeating an uncertain
request. Capture metadata and artifacts are actor/run/current-policy scoped;
sharing requires current explicit memory permissions. Preserve the full source
and keep candidates unverified until independent review supports the item.
