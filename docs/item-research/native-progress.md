# Native inference phases in the live office

November 24, 2026. This advances execution visibility under the unchanged
[item-evidence goal](requirements.md). It qualifies one local ASR/event/UI
component path, not a CEO inventory task, speech accuracy or item identity.

## Existing boundaries

The existing harness autonomy dispatcher now observes native `audio_transcribe`
phases while its normal MCP call remains pending. The existing local runtime pool
still owns admission and exclusivity; the native process, media lease, watchdog,
owner approval, model pins, tool grants and shared attempt allowance still own
execution. Other native tools retain their existing client path.

The host generates a call UUID before launch and supplies it through the owned
child environment. Model arguments and MCP metadata cannot choose it. Native ASR
binds its four existing journal phases to that ID and the exact arguments hash:
`decode_started`, `model_loading`, `inference_started`, `inference_completed`.

`mcp/src/service/inference_progress.rs` reads a bounded view through the caller's
existing scoped connection. Each snapshot checks owner, active approved job,
unchanged approval and policy epoch, worker grant, model ceiling and the durable
call reservation. Matching rows must retain the exact actor, call, tool, arguments,
model, epoch and phase order. Old rows, other calls, revocation/regrant and changed
approval cannot revive an old cursor. Reads create no tables, reservations, grants
or model calls.

The harness performs these reads on blocking workers and records only typed phase
metadata in its existing durable run events. It stops the owned exchange if the
observation/persistence gate fails. Cancellation, transport errors and native
`ok:false` results have a distinct stopped event. Uncertain results remain subject
to existing receipt reconciliation; a phase is never permission to replay work.

The projection contains no captions, source paths, tool arguments or duplicate
native wall clock. The native audit sequence links the original journal; the
existing host event timestamp and bounded worker elapsed time describe observation
and execution timing. A regression reproduced the privacy gate's rejection of an
otherwise ordinary numeric clock value. Removing that unnecessary duplicate field
fixed this projection; the original privacy classifier still rejects the raw value
and was not changed or bypassed.

## Office and terminal

`native_inference_progress` and `native_inference_stopped` retain the actual run,
actor, model and call identity. The existing building sprite reads these phases;
it is active during decoding, loading and inference, then rests after inference
or a stopped operation. Task QA and tool publication remain separate. The selected
run polls every 200 ms during native activity and returns to its existing 1.5-second
interval after terminal phase metadata. This performs no inference for animation.

These events have no fabricated language-model reply, token usage or task
completion. They remain separate from language-call trace spans and receipt-based
billing totals. The existing terminal follower projects tool, phase, elapsed time
and native audit sequence without caption/source payloads.

The existing command remains `npm run company`. Use **Plan with the CEO** at
<http://127.0.0.1:8788/?autoconnect=1> and the launch terminal for execution logs.
The new forwarding applies when an approved CEO workflow actually dispatches ASR;
it installs no runtime grants or fixed workflow. Standalone MCP consumers still
have their native journal. An updated harness is required; the incumbent service
on port 8788 was preserved.

## Actual evidence

The [evidence manifest](../evidence/native-progress-2026-11-24.json) retains checks,
frozen sources/binaries, all failed probes and actual screenshots.

One final probe used the cached, pinned local profile, an existing public-source
video and one owner-approved call allowance. The real native worker decoded
49,983 ms and produced five generated/unverified segments. It reported 2,051 ms
worker elapsed time and 625,786,880 peak resident bytes. These are worker-only
measurements, not whole-company latency, GPU memory or speech-accuracy evidence.
The bounded command took 39,496 ms including test compilation/startup and browser
setup. Provider inference fees were zero; hardware, electricity and development
cost remain unknown. Nothing was downloaded.

All four native phases reached the production event recorder while the operation
was still pending. The actual read-only browser rendered the engineer transcribing
in Engineering and the same actor resting in Recharge afterward. Source sequence,
actor, call, model and output-artifact hash checks passed. The observer fulfilled no
fake API responses and injected no progress. Its control-plane company/job setup
was synthetic and explicitly component-only; the run ended interrupted rather
than manufacturing CEO/task completion.

Three earlier failures remain retained. The first completed native ASR but its
observer watched the wrong room. The second waited for an occupant before starting
inference and dispatched no native call. The third reserved one attempt and stopped
during loading at the clock-content privacy gate; no inference-start phase or
completed ASR result was retained. The final probe preserved the source, model,
request, call ceiling and original acceptance criteria. Observer setup was repaired,
all original assertions retained and the same-actor resting assertion strengthened.
No failed record was converted into a pass.

Final verification passed 449 default harness tests (26 opt-in tests ignored),
94 MCP library tests (four ignored), 39 affected native integrations (one ignored),
25 focused Node tests, strict workspace/all-target Clippy and Rust formatting.
All eleven bounded offline baseline checks passed with zero generative calls.
The clock regression was recorded failing before the projection correction and
passing afterward. The original three vision tests and privacy classifier remain
unchanged. Frontend build and actual live browser observation passed separately.
The earlier broad-workspace timeout remains retained in the preceding slice;
this slice does not claim a complete workspace or platform-wide test pass.

This supersedes the earlier transcription slice's open live-forwarding limit for
the harness ASR path. Actual CEO research execution, independent visual/speech
qualification, ASR-to-lead source lineage, authenticated account/session custody,
human CAPTCHA/2FA resume, authorized notifications and thousand-row workload/budget
feasibility remain open under the complete goal. No owner inventory or account
approval has been supplied. Linux, desktop and actual ASR over SSE are not qualified
by this one stdio component probe.
