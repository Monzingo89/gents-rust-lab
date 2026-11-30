# Sequential claim intents and loop control

November 25, 2026. The [complete requirements](requirements.md), original
evaluators, CEO decisions and current owner policies remain intact.

The harness's generic repetition guard counts identical arguments across a run.
After two completed inventory rows, another `item_batch:claim` still has the
same batch arguments, even though it addresses a different row. Recovery could
reject that proposal before the native queue was consulted. A red regression
retains this failure. Disabling repeated-call protection would also permit
unproductive claim loops, so the guard now distinguishes native claim intents.

The existing inventory service shares its sequential target selection between
execution and a host-only observation. The observation reuses `DetachedCall`
admission: registered phase, current actor/operation grants, approved active job,
exact-contract rules and expected epoch. Existing batch loading verifies current
sharing, source bytes/hash, immutable definition and row data integrity. It
acquires no lease, changes no row, performs no external action and creates no
tool dispatch/completion audit or receipt. It adds no tool, grant, tool/database schema,
dependency, executor, model policy or workflow.

An opaque identity binds company/owner/run/actor/phase/epoch, exact arguments,
batch definition and the current target's row and claim version. A pending row
uses its next native lease version, so its initial claim and subsequent resume
of that same lease share one intent. Recording a row, explicit release/retry or
pause/resume changes the relevant native state/version. Busy, waiting-human and
exhausted states remain stable without progress. No lease token or item values
are disclosed in the observation.

Native inventory tools were already registered for both planner and worker
phases. An initial new test incorrectly expected planner rejection; that failure
is retained and corrected by an actual admitted phase-binding test. No existing
phase permission was narrowed or expanded. The harness still constructs worker
requests, and its authorization packet still requires a matching worker snapshot.

The harness counts executed and rejected claim proposals for the current native
identity and actor, retaining the existing two-request cap. Other repetition and
uncertain-effect safeguards are unchanged. Recovery defers only claim proposals
advertised by the host as using this dispatch guard, and only while the actor
currently has the claim grant. Every proposed claim must obtain a fresh native
observation before the guard; failure enters existing technical repair without
executing a claim. Old state-bound rejections remain historical feedback rather
than a batch-wide blacklist. Large journal excerpts retain the identity without
turning it into a native result receipt.

Positive snapshots go to independent Admin review. The shared image/claim binder
checks actor, tool/operation, exact arguments, worker phase, positive epoch and
non-authority markers; a claim identity must also match the host request. Epoch
and snapshot survive context reduction. Historical comparisons distinguish
equal argument JSON from equal claim identities; missing historical coverage is
unknown. Those comparisons authenticate neither source bytes nor receipts.
Admin allow/ask/deny is unchanged. Actual claim execution independently admits
and reads current native state again: the observation is neither a prepared
claim nor a promise that a concurrent target cannot change. A claim never grants
permission to replay external actions or record without its actual returned token.

Native tests actually claim and record all 1,000 duplicate fixture rows, preserving
their leading-zero input IDs and physical row identities. All observations are
explicitly **unresolved**, without image research or inference. Both CSV and XLSX
exports contain all 1,000 rows, their last-row source linkage is read back through
the native document tool, and original source bytes remain intact. This qualifies
native checkpoint/export mechanics, not a company finding 1,000 item pictures.

Additional native cases cover no observation effects; current owner/run/actor,
epoch, stopped job, revocation and source/row integrity denials; operation grants
without implicit inspection; stable resume/busy identities; explicit release,
human retry, pause/resume and terminal cancellation. Harness cases cover more
than two successive identities, unchanged-intent caps, other write caps, scoped
recovery, retained journal identities, exact snapshot binding/context retention,
unknown historical coverage and independent Admin vetoes. Original inventory
tests remain a byte-identical prefix. Other original assertions remain intact;
the internal image-only binder name now reflects its two concrete consumers.

[Source-bound evidence](../evidence/claim-state-2026-11-25.json) records the final
checks and retained failures. Cold all-target Clippy reached its original
240-second limit; an identical cached retry passed in 235.32 seconds. The first
denial command passed 32 cases and reached its original 180-second limit while
starting the final workspace-file binary. Its identical cached retry retains
the same cases and limit, and passed all 46 cases in 35.00 seconds. No checking
or assertion was relaxed.

This slice uses no new inference trial. The last
real CEO run still ended before a native row claim/outcome/export. Continue
current-row value/token retention, current-assignment context and a bounded real
CEO completion, then the entire
checklist, including independent item matching, video and approved human/session
handoffs. The incumbent company instance remains separate from source checks.

Final checks pass: all 16 native inventory cases on macOS, 114 MCP library
cases (four opt-in cases ignored), 494 harness cases (27 ignored), 46 native
denial cases, strict all-target offline Clippy, rustfmt and all eleven offline
integration commands. All 178 first-party Python files and their checking
configuration remain byte-identical to the fresh fifteen-check Python report.
These checks do not qualify model item-finding accuracy or a complete CEO task.
