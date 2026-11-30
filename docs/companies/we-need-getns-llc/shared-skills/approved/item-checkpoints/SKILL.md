# Sequential item evidence checkpoints
ID: item-checkpoints
Version: 1.0.0
Status: APPROVED-LOCAL
Scope: generic inventory progress, candidate leads and evidence bookkeeping

The CEO chooses models, workers and methods through existing policies. This
procedure defines no fixed staff or agent chain. Check actual tool/operation
grants before acting. It grants no network, account, download or model access.

1. Read/hash the actual CSV/XLSX, then use `item_batch op=create` with a stable
   batch id and exact source hash. The host imports real bytes without asking a
   model to rewrite all rows. Identical records keep distinct source-row IDs.
2. Use `op=claim` for one row. A resumed claim returns its existing token and data;
   it does not run or replay tools. Inspect native receipts/retained intents before
   repeating any external action. Another actor's active claim is busy. To share
   a batch, use its creator id and the existing explicit memory-sharing permission.
   Sharing the source does not share another observer's notes: history/export
   requires current memory-sharing access to the observer too.
3. Discover actual public evidence only through separately available governed
   tools. A capability missing from the catalog is unavailable. Do not simulate
   browsing, video playback, screenshots, downloads or transcripts. Record an
   unresolved lead rather than calling an invented tool.
4. `transcript_match` ranks a pinned JSON transcript with timestamped segments
   against the actual inventory row. Ranking fields affect discovery only. Seek
   actual video with separately granted tools; text scores do not establish
   identity, source provenance or an exhaustive search. Do not waive mismatched
   serial/variant/other supplied values because a name is similar.
5. Inspect/crop actual image bytes with `image_asset`; preserve the full source
   and capture provenance. `public_capture` supplies actual page/frame pixels
   when separately granted; `capture_read` retrieves scoped source metadata.
   Pass actual arguments/value/native receipt envelopes
   to `item_batch op=record`. Host receipt/file checks establish narrow pixel
   lineage. A user/model-reported URL is still unproven provenance. Generated
   pictures are not evidence of finding the requested item.
6. Record candidate, unresolved or waiting_human, observed fields (null for
   unreadable values) and uncertainty. Literal mismatches become unresolved.
   Even equal supplied values remain a candidate for independent review; the
   worker cannot mark identity verified. Waiting_human blocks later rows until
   an explicit retry after the human resolves the issue through existing owner
   interaction. Never bypass CAPTCHA/2FA or expose credentials to model context.
7. Continue one row at a time. Inspect bounded pages and use `op=history` for the
   actual prior observed values and current evidence validity. It pages backward
   by claim version with `before_version`; keep contradictions visible to review.
   Export NEW CSV/XLSX results
   with `item_export`. Result rows join the intact inventory by source hash,
   sheet and source_row. Input previews are explicitly truncated; detailed source
   values remain in the source/ledger. Changed evidence is labeled stale.

Pause/resume controls inventory checkpoints, while existing run cancellation
controls actual execution. Cancelled batches are terminal. A changed source or
policy epoch requires a fresh authorized snapshot; prior audit/observations are
retained and cannot silently become current authority. Use explicit release/retry
only after inspecting the prior attempt. Account creation and optional email
notifications require separate owner scope/grants and real human handoff.
