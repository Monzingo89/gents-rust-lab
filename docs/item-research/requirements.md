# Local company item evidence goal

Owner request: process a CSV/XLSX inventory sequentially, find images of each
specific item across permitted websites/marketplaces and video sources, retain
full captures and crops with provenance, and support local transcript/visual
matching. Product attributes are data: no card/watch-specific routing or model
names in the workflow. Existing CEO selects models/staffing and orchestrates.

Completion requires implemented and exercised capabilities, not skill prose:

1. Paged CSV/XLSX reading with stable row identities and exact source hashes.
2. Separate read, write and row-deletion grants; safe new-file output; preserve
   leading zeros, duplicate rows and input files.
3. Durable per-row state, bounded sequential work, resume/cancel, candidate and
   uncertainty states, provenance and result CSV/XLSX export.
4. Governed public web discovery and image-capable browser navigation.
5. Genuine page screenshots, source URL/time/hash receipts and bounded crops.
6. Video seek/play/pause and timestamped frame capture.
7. Permitted video download and timestamped captions/transcripts; local ASR when
   captions are unavailable, without model downloads or cloud fallback.
8. Generic fuzzy text ranking and attribute comparison; distinguish candidates
   from verified identity and preserve required-field mismatches/unreadability.
9. Local vision/independent review through existing runtime admission and
   budgets; no fixed model/workflow or self-promotion of model output.
10. Owner-approved site/account access and credential/session custody. Raw
    credentials never enter model context, logs or ordinary workspace files.
11. Human CAPTCHA/2FA/account handoff and actual resume; no challenge bypass.
12. Optional allowlisted email notification through existing explicitly granted
    email tools; no message or account creation without owner authorization.
13. Reusable governed runtime skills; skill text never grants capabilities.
14. Existing interface/task input and real execution events/building activity.
15. First-party monorepo/service/repository boundaries, existing policies,
    sandbox/file/network confinement, cancellation/retries and model switching.
16. Regression/integration evidence, then a bounded real public-source trial
    through the actual CEO; no fixture pass described as real task competence.

The supplied example has approximately 1,000 rows. No actual owner spreadsheet,
marketplace credentials or account-creation approval has been provided yet.
Public-source fixtures and an explicitly labeled bounded real trial can validate
infrastructure; they cannot establish completion of an absent 1,000-item file.

Implementation status and evidence will be recorded alongside this checklist.
