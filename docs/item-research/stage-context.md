# Current assignment and artifact context

November 25, 2026. The complete [item-research requirements](requirements.md)
remain unchanged. This slice changes existing worker guidance and the shared
journal formatter; it adds no workflow, model, pool, registry or grant.

## Current-assignment guidance

Ordered workers previously received both an instruction to work only on their
current stage and an assessment instruction asking for an unmet original
requirement. Retained actual CTO assessments switched to the entire mission
after reading and batching the CSV, then proposed operations outside that
assignment. The shared packet also supplied legacy document-authoring guidance
to source-image research jobs.

Three strings in `autonomy.rs` now refer to the supplied `task` and `criteria`.
Non-final workers retain their exact frozen assignment; the final worker still
receives the complete original goal plus its final assignment criteria. Ordered
guidance distinguishes a completed prerequisite from a failed dependent operation
and requires observed arguments before proposing dependent calls. The legacy
document path keeps its existing guidance. Stage order, criteria, permissions,
model policy, independent review and acceptance code are unchanged.

The fresh run `7e3838e8-23e8-4de0-b579-50bc4fc733c7` failed the unchanged task.
It read the CSV, created the durable batch, passed the first stage review and
captured a real page. A crop with an incorrect source hash was rejected. Recovery
then proposed the same page capture, and review asked the owner to provide the
hash for the different crop operation. The frozen unanswered-question rule
cancelled the run without assistance. There was no crop, visual review, outcome
record or export. The input CSV stayed byte-identical.

That run took about 678 seconds: 21 reservations, 19 completed replies and two
output-limit replies whose content was discarded. Completed replies reported
94,588 input and 3,354 output tokens; the two cutoff receipts reported another
16,448 input and 8,192 output tokens. All 21 receipts reported zero provider fees.
This does not qualify the guidance as a model-quality improvement.

## Structured artifact results

Inspection found a separate formatter problem. The real capture record was
4,016 compact JSON bytes, just above the existing 4,000-byte journal threshold.
The screenshot hash survived inside an escaped excerpt, but the structured
native result and receipt were replaced by an `ok` flag. The existing stage
handoff selects records with structured native receipts, so that view also
excluded the capture from receipt-based handoff selection.

`worker_packet::journal_view` now preserves the exact original result and receipt
for artifact records up to 8 KiB. The artifact needs a lexically safe relative
path and SHA-256. A successful worker receipt must name the same actor/tool,
a positive policy revision and matching argument/result hashes. These are
consistency checks for formatting, not
authentication or current-file validation. Native services still recheck current
policy, sharing, source bytes and canonical receipt custody before use.

The full journal remains unchanged. Other large results retain the existing
excerpt behavior, and the existing bounded source-page handling is preserved.
No result is rewritten to look like an authenticated receipt for a projection.

A new regression failed on the original loss, then passed with the formatter
change. Additional cases cover mismatched actors/tools/receipt hashes, rejected
status, invalid phase/revision, unsafe paths, malformed hashes and oversized
results. Existing goal, source-page, stale-source and scoped-recovery tests remain.

## Actual artifact-context trial

Run `e6f04fdb-187c-49d9-a537-6b16827c684c` reused the actual retained CEO revision 7
and accepted independent architecture assessment, then followed normal prepared
intake, approval and governance installation. The original source bytes, ask,
four criteria, private oracle, grants, model policy, 64-call allowance and deadline
were unchanged. No new planning/assessment calls or human answers were submitted.

Independent review correctly rejected an early finish that claimed absent
screenshots and an export. A later submission passed the first stage. The
engineer captured the real page, and a read-only checkpoint observation verified
that its structured result and receipt exactly matched the original tool journal,
with no excerpt. This is actual integration evidence for the formatter change.

The task still failed: the worker supplied an incorrect crop hash, and recovery
asked the owner for the source hash despite the captured artifact metadata being
available. The run was cancelled by the unchanged unanswered-question rule.
There was no accepted crop, visual review, recorded row or export.

This attempt took about 940 seconds: 27 reservations, 24 completed replies and
three discarded output-limit replies. Completed replies reported 124,726 input
and 4,114 output tokens; cutoff receipts reported another 23,315 input and 12,288
output tokens. All 27 receipts reported zero provider fees. Electricity, hardware
and development costs remain unmeasured. These two negative task results do not
establish a completion-rate or latency improvement.

Both runs shut down their owned processes normally. Separate observations found
no surviving owned processes/listeners and the original company still healthy.
The original instance was not restarted or presented as current-source execution.

## Validation and next work

Final rustfmt, strict all-target workspace Clippy, all 475 harness tests
(27 opt-in tests ignored), 33 native governance/queue/filesystem tests, intake
replans, the final-binary durable recovery smoke and all eleven offline
integration checks pass. The original evaluators,
safety code, requirements, model configuration and all 176 Python sources are
byte-identical to this slice's starting state. The previous clean 15-check Python
report therefore still covers those unchanged sources and configuration; Python
checks were not rerun in this slice.

The [evidence](../evidence/stage-context-2026-11-25.json) retains both failures,
the negative regression, positive checks and exact source/report identities.
An independent inspection of the prior genuine screenshot also established that
the proposed corner crop would miss the pictured cards. No coordinates or human
answers were fed into either frozen trial. Pixel provenance alone does not prove
that a crop contains the requested item.

Continue with explicit native capture references for source selection and
generic spatial image observations, preserving path/hash callers and native
integrity/permission checks. Use the existing CEO repair path with retained
execution evidence for any plan change; do not force a staffing/workflow choice
or override independent review. Video/ASR qualification, owner session custody,
human CAPTCHA/2FA resume, authorized notifications and thousand-row execution
remain under the complete original requirements. No architecture migration is
required by this slice.
