# Native transcription source lineage

This slice connects the existing local ASR publication to deterministic inventory
transcript matching. It does not establish speech accuracy, item identity or a
successful CEO research workflow. The complete [requirements](requirements.md)
remain the acceptance target.

## Existing owners

`mcp/src/transcription.rs` still uses the existing detached-call lifecycle, confined
workspace, owner-frozen model/profile selection and shared inference reservation.
The new `transcription/lineage.rs` records the published result through the existing
typed repository `Engine`, borrowing the final call transaction. Its canonical
receipt commits through the existing audit service. There is no additional model
pool, executor, DI container, crate, frontend workspace or runtime grant.

The additive `mcp_transcriptions_v1` table binds run, producing actor, policy epoch,
native call, argument/result hashes, source media hash and transcript hash. Reads
require current owner approval, an actual reservation, the canonical completed
receipt and unchanged confined files. Selection filters current sharing before
limiting rows, so an inaccessible newer record cannot hide an accessible record.
Known damaged bindings fail closed. Unknown, historical-epoch or unshared files
keep the existing explicitly unverified-file ranking behavior.

Historical evidence reads compare the retained model/profile to the frozen intake;
they do not load a model or require the old runtime to remain installed. Execution
continues to require the currently configured installed profile and host admission.

## Timestamp and provenance meaning

The existing Python worker already adds the requested start offset. Rust now uses
one source-window validator at both worker-result and publication boundaries;
matching never adds that offset a second time. Times are absolute source-media
milliseconds and remain estimates. Segments must fit the actual decoded window.

Publication may bind an existing accessible native `public_media` result of kind
`media_download` with the same complete media bytes. Consumption revalidates that
parent's current epoch, sharing, hashes and canonical receipt as well. A local
file alone cannot supply a public URL. Sharing with the ASR producer does not
implicitly grant access to another actor's download record.

`transcript_match` adds `transcript_native_lineage_verified` and `transcript_lineage`.
The existing `transcript_provenance_verified` and `transcript_capture` retain their
public-caption-only meaning. Native ASR lineage, proven public download origin,
speech accuracy, caption/video alignment and item identity are distinct claims.
All supplied item attributes remain required; choosing fewer ranking fields does
not waive a serial or other literal constraint. Matching makes no model calls.

The schema is installed additively when the existing authority opens its database.
Old receipts are not backfilled into trusted ASR records. No approval, grant,
policy epoch, Git boundary or history is migrated. Previously published transcript
files can still be ranked with their existing unverified-file semantics.

## Verification and remaining scope

Fresh checks and the opt-in real component trial are retained in the
[evidence manifest](../evidence/transcript-lineage-2026-11-24.json). Synthetic
boundary fixtures and actual network/inference results are reported separately.
The real trial's source, selected installed model, policy, call ceiling, request,
criteria and binary/source hashes are frozen before dispatch; it permits one ASR
attempt and no model download, cloud inference or automatic retry.

The actual public W3C Sintel source retained its frozen complete-file hash. One
cached local ASR call decoded 30,000 ms starting at 10,000 ms and returned four
generated/unverified segments with absolute timestamps. The worker reported
2,290 ms elapsed and 605,388,800 peak resident bytes; the whole component command
took 7,391 ms. These measurements do not cover a CEO/company workload, GPU memory
or accuracy. Provider inference fees were zero; hardware, electricity and
development costs remain unknown.

A shared consumer obtained one fuzzy lead with the same native call, media hash
and current public-download reference. The legacy caption flag remained false.
An unresolved checkpoint and XLSX readback preserved the original `00042` string
through the existing input-preview/source-row join. No item image was searched,
no identity was accepted and the synthetic company setup did not invoke the CEO.
There was one reservation, four native phases and no automatic retry.

Fresh validation passed 154 default Rust tests across the MCP library, affected
inventory/capture/transcription integrations, governance/queue/workspace denials
and the harness handoff test; eight opt-in cases stayed ignored in the affected
default command. The separate real trial above passed once. Strict workspace
all-target Clippy, rustfmt, two Python timestamp tests and all eleven existing
offline baseline checks passed. The baseline includes 22 screen projection tests
and zero generative calls; its mock workers do not qualify model competence.
All 176 first-party Python files passed Ruff, formatting, Pyright and Mypy under
the existing configuration. No checking rules or original evaluators changed.

Two developmental fixture failures are retained: the read helper originally
unwrapped an expected approval denial, then the cross-run fixture lacked its own
approved job. Fixes supplied proper setup and propagated the denial; the boundary
assertions were retained. The full workspace/platform suite was not rerun, and
the earlier broad-suite startup timeout remains unqualified rather than a pass.

The existing startup command remains `npm run company`; task input is **Plan with
the CEO** at <http://127.0.0.1:8788/?autoconnect=1>, with live events in the launch
terminal and building UI. The incumbent service was preserved and does not load
these source edits until a separately managed restart.

Real CEO inventory execution, actual YouTube acquisition/frame selection,
independent speech/visual accuracy, owner-authorized account/session custody,
CAPTCHA/2FA resume, authorized notifications and a thousand-row real workload remain
open. This component test cannot qualify them or replace the original evaluators.
