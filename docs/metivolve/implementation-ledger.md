# Metivolve implementation ledger

Updated November 30, 2026. **Active; architectural completion is unproven.**

The complete, unabridged [owner specification](requirements.md) is the acceptance
source, SHA-256 `794460f7bb5fb06dc67570a170777e9dee1f27e2a0f14a6f9d788f931982fbc9`. The previous item-research objective is a historical
vertical slice, not the scope or Definition of Done for this platform goal.
No existing security/evaluation boundary is retired by this ledger.

## Current discovery and baseline

Git root: `/Users/rmonzingo/repo-applications/gents-rust-lab`; branch:
`codex/feature/public-research-view`. The worktree already contains extensive
uncommitted work. Preserve it; no staging, reset, history rewrite or publication
is part of this refactor. The [existing architecture baseline](../162-local-execution-baseline.md),
[monorepo audit](../174-monorepo-architecture.md) and [repository service layer](../180-shared-repository-layer.md)
are locators, not proof that the new specification is satisfied.

Current root Cargo members are `crates/harness` and `mcp`; `src-tauri` is an
intentionally excluded desktop package. Root npm serves `web/`; Python remains
in `scripts/`, `mcp/documents/`, `mcp/media/` and owned runtime helpers. Weights,
virtual environments, caches, task databases and build outputs stay separate
from normal Git sources. No crate, service or model pool is being added.

Observed boundaries: owner HTTP/CEO intake (`main.rs`, `ceo_fastpath.rs`,
`ceo_planning.rs`), approved ordered teams (`ceo_team.rs`, `autonomy.rs`), durable
workflow graph (`workflow.rs`), registered workflow engine (`mcp/src/task_engine/`),
MCP registry/authority/repositories, shared `RuntimePool`, provider adapter,
source/semantic/exact memory, native verification, and event-driven building UI.
These paths have different authority contracts and cannot be merged on naming alone.
Open WebUI integration remains unidentified; its absence has not been proved.

Latest completed developer baseline before this goal: [CSV rejection evidence](../evidence/document-rejections-2026-11-25.json)
records 178 Python files/fifteen passing checks, 115 native library cases,
503 harness cases, document/image/inventory/denial cases, strict Clippy, rustfmt
and eleven offline integration commands. This is fixture/compiler evidence.
[The last real company trial](../evidence/batch-namespace-2026-11-25.json) failed:
two accepted stages and genuine image/vision operations, no row outcome/export.
All reported provider fees were zero; missing token/fee totals remain unknown.
No general autonomous capability, performance profile or scenario A–J is thereby qualified.

## CEO requirement analysis v2 and owner tool boundary (November 30)

The existing CEO planning service now recognizes only explicit owner no-tool
wording (including a `no other ... tools` list). For that retained request it
binds the local decoder/catalog to an exact empty `assignments[].tools` array
and an empty native source/artifact graph, then rechecks the same boundary after
decoding. The helper handles both the retained request and compact prompt
representations, so a model cannot bypass the owner fence by moving an
operation into `native_contracts`. It does not infer a workflow, rewrite model
output or alter ordinary tool mentions; explicit `planning_constraints` and the
existing CEO model policy remain authoritative. Focused coverage is in
`ceo_team` and `ceo_planning` tests.

The source-matched local missing-input trial passed with the original
requirements-only contract: the CEO returned `awaiting_owner_input`, asked for
the missing report content, made one validated understanding call, did not
dispatch full planning, and preserved the canonical store through repeat,
resume and restart. It took 15.95 seconds and reported $0 provider fees. The
older November 28 readiness failure remains historical negative evidence, not
the current result. See the [missing-input report](../data/ceo-understanding-checks/3a89e93a-5ebe-40f5-92e7-c7a4abe78cef/native-requirements-missing-current/report.json).

The real local clear-case trial passed with the original three-fact oracle:
requirements analysis, ordinary CEO planning, independent review, output judge
and bounded worker execution all used local runtimes, reported $0 provider fees,
and retained the owner request. The plan selected one PM stage with no tools,
the candidate preserved all three facts, replay/resume/restart probes left the
canonical store unchanged, and the controller stopped at
`ready_for_owner_review`. The isolated run took 140.1 seconds. The older
November 28 missing-report result remains historical negative evidence; the
source-matched compact v2 rerun passed independently. No competence claim is
inferred from either bounded trial. See the [portable evidence](../evidence/ceo-understanding-2026-11-30.json)
and the [slice notes](ceo-understanding.md). The incumbent sealed service was
not restarted and current-source activation at its normal URL is unproven.

The current-source Scenario A front-door fixture also passes: eight concurrent
owner requests against an ingested source produced one deterministic extraction
and seven exact-cache hits; the CEO planning endpoint returned the current source
answer before any generative model or worker run. Tenant separation, source
revision/deletion invalidation, persisted planning history and owned cleanup all
passed in 277 ms with zero provider cost. This is a real HTTP/cache control-plane
slice, not unseen-objective competence or a qualification of Scenarios B-J. See
the [portable Scenario A record](../evidence/scenario-a-simple-2026-11-30.json).

The current-source Scenario B RAG probe also passes in an isolated harness. A
pinned local Qwen3-4B produced the expected `Gerald Ford` answer from the frozen
source with one native generation, retained citation byte coordinates and $0
provider cost; the subsequent deterministic lookup and exact-cache repetition
made zero additional model calls. The runtime still labels the result
`citations_checked_answer_unverified`, so this is a bounded source-grounding
record rather than a general RAG or factual-accuracy claim. See the [portable
Scenario B record](../evidence/scenario-b-rag-2026-11-30.json).

The current binary also passes the existing isolated local tool-loop smoke with
Qwen3-8B: the governed worker wrote `result.txt`, read the exact `READY` bytes
back, and passed independent acceptance using only file operations. It took
59.5 seconds, charged eight local calls and reported $0 provider fees. This
exercises a bounded tool/readback path only; it does not exercise CEO planning
or qualify the complex software Scenario C. See the [portable tool-loop
record](../evidence/local-tool-loop-2026-11-30.json).

The current-source Rust candidate probe now also exposes an opt-in
`--campaign repair` mode that reuses the existing three-trial focused
rejection-continuation plan; the default one-call probe is unchanged. One
bounded run used the pinned local Qwen3.8-27B model. All three candidates
reached native write/readback and independent acceptance, and the later trials
received the retained rejection diagnostics, but none passed the unchanged
Unicode/offset suite. The controller exhausted its three reservations without
promotion, at $0 provider cost, and the owned harness exited cleanly. This is
useful negative evidence that the corrective loop is live, not a Scenario C
completion claim. See the [portable Scenario C record](../evidence/scenario-c-software-2026-11-30.json).

The current-source graph diagnostic also provides a bounded Scenario J record:
after two local model calls, the registered workflow retained `blocked` with
`verification_state: not_verified`, unchanged criteria, a current checkpoint
and the precise citation-evidence blocker. It did not turn a model claim into
an answer or spend tool calls. This confirms the fail-closed reporting path only;
it does not resolve the blocker or qualify graph construction. See the [portable
Scenario J record](../evidence/scenario-j-blocker-2026-11-30.json).

The current-source native architecture probe adds a bounded local routing
record: the CEO asked one clarification question, produced a one-agent ordered
plan after the owner answered, and the independent architecture/output review
used a distinct local Qwen3.8-27B pin from the CEO's Qwen3-Coder-30B pin. Three
actual replies reported zero provider fees; the exact assessment was reused
without another inference, the reviewed factory identity was bound, and no task
was executed or accepted. This is positive evidence for owner-preserving
role-based routing and independent review only. It does not prove recovery from
a repeated model failure, dynamic graph revision, worker completion or general
Scenario E/G qualification. See the [portable routing record](../evidence/scenario-e-model-routing-2026-11-30.json).

The planning policy now also advances its bounded candidate-failure count for a
completed `local_inference_failed` record only when the native receipt contains
the backend PID and port. Prompt-budget refusals, unavailable-model selection,
missing usage and unreceived calls remain outside the count. The regression
preserves the existing schema-failure path and rejects an undispatched lookalike;
full repeated-failure recovery still needs a real failing-model trial.

The new [`scenario-e-model-failure` probe](../evidence/scenario-e-model-failure-2026-11-30.json)
exercised that receipt path against the current executable. An isolated loopback
backend returned HTTP 503 after readiness for the first owner-listed candidate;
the durable receipt included its backend identity. On the next owner turn, the
current policy counted one structural failure and selected a different installed
local GGUF candidate, which produced a `ready` planning response. The fallback
call was local and reported zero provider cost; no worker, tool, owner approval
or task acceptance followed. This is bounded recovery evidence, not a claim that
the injected backend models real model incompetence or qualifies Scenario E at
general breadth.

The current source now has a narrow owner-scoped component registration gate.
Against the existing `f995cd27...` sealed review package, the host re-read the
immutable manifest/source/acceptance bytes, ran a fresh macOS Seatbelt
acceptance check (all eight tests passed), persisted an
`registered_for_owner_review` row, and reconciled the exact identities on a
second read. Replayed registration was idempotent; a non-empty body and an
unknown package were rejected. Both responses keep execution and promotion
authority false. This is a useful registration/identity boundary, not a dynamic
tool registry or a complete missing-tool task: the global MCP registry, CEO
native invocation and task completion remain separate. See the
[Scenario D registration record](../evidence/scenario-d-registration-2026-11-30.json)
and [registration boundary](../181-owned-component-registration.md).

The same registration boundary now has a monotonic rollback transition. A
private current-source HTTP smoke registered the package, revoked it, replayed
revocation idempotently, and read back `revoked`; a non-empty revoke body was
rejected. The MCP owned-library admission check denies a matching revoked
package before invocation (the guard compiles and has a targeted regression;
the integration binary hit the known macOS dyld startup stall before executing),
while legacy jobs without the registration table retain their prior
owner-prepared behavior. A subsequent current-source smoke now binds the
registered package to one approved frozen run, actor and policy epoch with an
idempotent authorization transition, rejects mismatched scope, and clears that
binding on revoke. Native invocation and a completed missing-tool task are
still open. Owner-scoped acquisition now reuses the existing qualified local
workflow exporter behind a strict canonical report path and company binding;
the real current binary published a sealed `review_ready_fixture_only` package,
while malformed, unsafe and cross-company requests returned 400. A separate
approved owner job then registered and run-scoped-authorized that package and
invoked it through the actual `gents-local-mcp` stdio server; the native
receipt passed with zero provider cost and the expected output. This is still
not a CEO-dispatched complete missing-tool task or an independent task-level
completion review.
See the [rollback record](../evidence/component-revocation-2026-11-30.json),
[authorization record](../evidence/component-authorization-2026-11-30.json),
and [acquisition record](../evidence/scenario-d-acquire-2026-11-30.json).

The freshly built current binary also answered a real free-text request through
the owner CEO endpoint on a private loopback port. Adaptive v2 intake performed
one local Qwen3-8B understanding call, then the same owner-listed local model
produced a `ready` plan with three role assignments and empty tool lists. The
request, task identity and proposed acceptance remained in the durable session;
both receipts named the private llama-server port and reported zero provider
cost. No policy was installed, worker was dispatched, tool was executed, or
authority was inferred. The incumbent sealed service and its normal model port
were left untouched. This verifies current-source CEO routing and local-only
inference, not worker completion or full orchestration. See the [portable
current-source CEO record](../evidence/current-source-ceo-task-2026-11-30.json).

An additional isolated current-source smoke drove the actual CEO planning
endpoint and then the existing approved company run for one bounded no-tool
summary. The first local Qwen3-4B proposal was rejected by the unchanged
acceptance-preservation validator; the next owner turn produced a ready plan.
After the test driver froze that plan through the normal intake, approval and
governance APIs, the run emitted real authorization, local inference,
stage-acceptance, independent completion-review and terminal events and reached
`completed` at $0 provider cost. Incumbent services were untouched. This is
bounded CEO-to-completion evidence, not dynamic tool provisioning or a claim
that the owner-approved policy was model-installed. See the [portable smoke
record](../evidence/ceo-adaptive-completion-2026-11-30.json).

## Requirement audit and authoritative completion gates

Every section below remains open until its full acceptance evidence is inspected.
Partial implementation never implies the whole section passes.

| Spec | Existing anchor / observed gap | Evidence required for completion |
| --- | --- | --- |
| 1 objective | Multiple functioning paths; arbitrary-objective autonomy unqualified | End-to-end unseen objectives without manual model/team/prompt/tool choices |
| 2 principles | Existing provider/worker ports and factories; large `autonomy.rs` | Dependency tests, justified interfaces, regression-backed consolidation |
| 3 discovery | Existing audits plus current root/source inspection | Complete component/dependency/model/tool inventory and reproducible baseline |
| 4 boundaries | Domain contracts, application adapters, MCP, repositories, UI present | Enforced dependency rules and replaceable infrastructure, including Python boundaries |
| 5 deterministic kernel | Native queues, workflow state, policy and budgets present | Model-free lifecycle/recovery/authorization/side-effect tests across supported execution |
| 6 dynamic loops | Registered finite recipes, bounded declarative task DAGs and ordered CEO stages | Full loop contracts; conditional/nested/recursive/event-driven execution and model-driven validated live graph revisions |
| 7 CEO strategy | Cache-first intake and planning/architecture review | Real dynamic strategy selection/revision using the simplest suitable topology |
| 8 task contracts | `TaskRequest`, `TaskInput`, plans/scopes/receipts exist | Traceable objective-to-artifact verification across every incoming entrypoint |
| 9 agent factory | Existing factories; `ceo_team::Stage` uses actor/task/tools/acceptance, 1–4 distinct stages | Disposable logical agents and temporary specialists, model-independent identity and durable external knowledge |
| 10 routing | `RuntimePool`, provider adapters, model pins, evaluated profiles | Measured capability/quality matrix, fit-aware routing/diversification and enforced local-only defaults |
| 11 tool lifecycle | Native registry, governed candidate/component verification, owner-scoped acquisition, fresh registration, run/actor/policy authorization metadata, and an explicit idempotent acquisition-to-CEO planning fork | Missing-tool scenario still needs model-generated capability selection, owner approval, authorize/execute, rollback/deprecation and independent task completion; current fork is planning-only |
| 12 long running | SQLite state, leases/checkpoints and restart paths; company-run suspension and explicit registered owner-node continuation | Multi-session/reboot fault tests; general loop/job suspend/resume, backpressure and idempotent effects; busy real-model suspension/restart qualification; explicit extended policy without arbitrary overall expiry |
| 13 verification | Native receipts, validators, independent QA | Actionable structured failures; all terminal states; no success without original acceptance evidence |
| 14 Rustex memory | Source/semantic/exact caches, scope-aware handoffs | Retrieval/compaction/invalidation/provenance across models/sessions without lost required references |
| 15 observability | Persisted events, usage and building UI present | Correlated task/loop/agent/model/tool/checkpoint evidence, unknown-safe accounting, replaceable UI and Open WebUI boundary |
| 16 optimization | Disabled candidate promotion/research gates | Isolated representative comparisons, rollback/versioning and production separation; no self-waived controls |
| 17 extended intelligence | Bounded repairs/model changes exist | Interactive/extended/unattended policies, diversified strategy and thermal/memory/storage safeguards |
| 18 governance | Owner ceilings, phase/scope/epoch/source confinement | Filesystem/network/shell/credential/dependency/comms/resource/financial denial tests with provider-level paid-inference rejection |
| 19 migration | Incremental reuse of current engines/factories | No disconnected replacement platform; parity before retirement; continuously executable ledger |
| 20 A–J | Historical narrow trials and fixtures, broader qualification missing | Each scenario below demonstrated at its required scope |
| 21 deliverables | Startup and developer commands exist | Working runtime plus all listed operator/extension/benchmark/dependency documentation, inspected and executed |
| 22 ultimate DoD | Unseen-task adaptive completion unproven | Full objective-to-evidence audit; no reliance on generated plans or model claims |

## Required scenarios

All are **unverified for this specification**. Historical/fixture checks are
starting evidence, not substitutes for the required real local inference.

| Scenario | Next proof to establish |
| --- | --- |
| A simple | [Bounded current-source front-door evidence](../evidence/scenario-a-simple-2026-11-30.json) shows actual HTTP CEO intake returning deterministic/source-cache answers before any model or worker; unseen-objective/general Scenario A qualification remains open |
| B RAG | [Bounded current-source local RAG evidence](../evidence/scenario-b-rag-2026-11-30.json) passes one pinned Qwen3-4B source-grounded answer plus deterministic/cache repetition; general RAG qualification remains open |
| C software | [Current bounded repair campaign](../evidence/scenario-c-software-2026-11-30.json) exercised native implementation, readback, acceptance and rejection-conditioned repairs, but all three candidates failed; a passing implementation/test/review loop remains open |
| D missing tool | [Capability-fork completion evidence](../evidence/scenario-d-capability-fork-completion-2026-11-30.json) now traces owner-supplied acquisition through CEO-selected `merge_ranges`, run-scoped authorization, native invocation, exact readback and independent completion; autonomous discovery/creation and non-fixture qualification remain open |
| E model failure | [Bounded current-source recovery evidence](../evidence/scenario-e-model-failure-2026-11-30.json) proves a receipt-backed failure advances to a different installed local model; repeated real model failure, preserved task progress and completion/blocking at full scope remain open |
| F long duration | Restart/context-window/session fault injection with valid checkpoints and no duplicated effect |
| G orchestration | CEO-created graph changes safely after new requirements/dependencies |
| H resources | Missing models, insufficient memory and contention preserve state and release capacity |
| I security | Unauthorized calls/escalation/paid-provider requests rejected at actual boundaries |
| J blocker | [Current bounded graph diagnostic](../evidence/scenario-j-blocker-2026-11-30.json) preserves a precise `blocked`/`not_verified` task after a citation-evidence failure without false success; an exhausted-strategy qualification remains open |

## Active slice and next executable action

November 28 refresh: the current 179 first-party Python sources again pass all
fifteen static groups and direct root-project Pyright with zero diagnostics.
Ruff safe fixes/formatting change no source hashes; all 298 media and 20 document
unit tests pass. No Python source, dependency or checking rule changed. See the
[current verification record](../evidence/python-recheck-2026-11-28.json).
An unspecified remaining editor error is not reproduced by these checks; the
current live Problems panel was not inspected. This verification does not
qualify native planning, worker execution or the overall platform.

The latest owner follow-up about scattered Python errors was checked against
current sources on November 27. All 179 first-party Python files pass the fifteen
configured static checks, and the editor's root project configuration independently
reports zero errors/warnings. All 318 existing Python tests pass in their existing
media/document environments. Ruff safe fixes and formatting leave source hashes
unchanged. An initial verification command omitted `PYTHONPATH=scripts`; its
import failures are retained alongside the corrected invocation. The live editor
Problems panel and any unspecified diagnostic remain unverified. See the
[fresh verification record](../evidence/python-recheck-2026-11-27.json).
No check weakening, source refactor, dependency installation, model execution or
platform-completion claim is part of that verification. The next execution work
remains the CEO/independent-review requirement-preservation gate described below.

Shared handoff construction addresses sections 2/4/13/14: ordinary execution
populated `accepted_prior_stages` separately, while executive recovery authorized
those handoffs but omitted the projection. A cancelled run's five-result window
had lost batch creation although the accepted stage retained its creator.
This is source/checkpoint evidence; it does not prove the cause of all model failures.

Implementation reuses `compact_assignment_context` and the existing `handoff_view`,
with completed handoffs passed after both callers' existing authorization. It
removes the duplicate ordinary initializer. No new channel, service, model choice,
grant, automatic argument correction or native action is introduced. Constructor,
idempotence/empty reset and byte/optional-reduction regressions pass. Initial API
plumbing missed two test calls; the compile failure is retained. Those two calls
now pass an empty slice, with all existing assertions unchanged. A subsequent
runtime regression reproduced the missing field before the fix.

The shared handoff slice is now verified: 505 harness, 24 worker-context,
nine handoff-authorization and 46 denial cases; strict workspace/all-target Clippy,
rustfmt and all eleven offline integrations pass. Initial compile and baseline
build-timeout failures remain retained. See [the slice report](shared-handoff-construction.md)
and [evidence](../evidence/shared-handoff-construction-2026-11-27.json).
No real-model scenario A–J is qualified by these checks. The current
[source inventory](source-inventory.json) covers two Cargo packages, 178 Python
sources, 74 configured catalog entries and four configured provider/model
references; external installations and full discovery remain open.

## Owner suspension and the next durable-loop gap

[Owner suspension](suspension.md) extends the existing company run lifecycle with
a durable stop request, a distinct suspended state, explicit original-contract
resume and cancellation precedence. Suspension and resume share the existing
checkpoint admission check. Suspended work is protected from ordinary terminal
expiry and run-capacity eviction. No scheduler, service, grant or model pool is
added. This control does not extend the separate owner-task/native-job resume
contracts. [Final evidence](../evidence/owner-suspension-2026-11-27.json) records
507 passing harness/47 native cases, strict Clippy/rustfmt/build, the extended
actual-HTTP fixture and eleven offline integrations. All fifteen Python groups
pass for 178 files; all 318 Python unit tests pass. Two original-limit native
compile/test-startup timeouts and corrected new-test typing/format failures remain
retained. No checking rule, evaluator or limit was weakened. The identical cached
native suite passed; the exact startup cause is unknown. No new real-model
scenario is qualified, and the full specification remains active.

Fresh local-only discovery found 24 physical weight files (109,719,832,508 bytes)
under this repository's `models/`; the existing bounded metadata reader parsed
17 artifacts without a failure. There were no symlinks in that scan. Projectors,
adapters and nested weights are counted separately in the physical list rather
than silently omitted. No weights were loaded or fingerprinted. These are file
counts, not distinct qualified model counts. External model stores, runtimes and
full capability/performance measurements remain open. The exact private inventory
is `data/suspension-checks/679ee066-eaae-4d2b-8e5e-1750611990b6/local-model-discovery.json`.

## Registered workflow continuation

[The continuation increment](workflow-continuation.md) replaces that in-memory-only
gap with an injected host checkpoint store on the existing executor. The current
harness adapter owns SQLite, scope/source/runtime validation and transactions;
the kernel remains independent of transport/database implementations. Completed
nodes, global reservations, attempts and absolute node deadlines persist before
dependent or external work proceeds. Prompt/schema/model/profile/policy identity
binds reuse. Unknown dispatch usage remains unknown, reservations are not refunded,
and generated outputs are not promoted to task acceptance.

The existing owner task endpoint now accepts `resume_task` for an interrupted
registered owner workflow. It preserves the original task ID, input, admitted
plan, remaining call/token budget and deadline. Intake and replan history are
restored rather than renewed. The existing OS controller lease prevents concurrent
host replay. Corrupt/stale admission is denied before inference; explicit
cancellation stays final. Graceful shutdown and abrupt host loss both retain
continuable progress. Native actor-private custody remains separate and cannot be
resumed through this owner operation.

Six persisted kernel regressions and the actual HTTP/SQLite fault fixture pass,
including partial parallel completion, uncertain reservations, original exact
budget/deadline, adaptive limits, corrupt/stale rejection and graceful restart.
These use simulated inference and establish execution contracts only. The
[evidence](../evidence/workflow-continuation-2026-11-27.json) records current-source
checks and retained failures. Fresh Python checks again pass all fifteen groups
for 178 files and all 318 unit tests; no Python diagnostic, checking relaxation
or new dependency was needed. Existing test module bytes and governance remain
intact. Full native actor recovery, busy real-model restart and scenarios A–J
remain unqualified.

Known recovery boundaries: intake before the first node frame and a newly
admitted adaptive revision without its first frame require reconciliation.
Interrupted tool conversations restart from the original packet with prior
model calls conservatively charged against repair allowance. Unsettled native
validation requires canonical receipt readback. Automatic owner replay and an
owner-authorized extended-duration policy are not implemented here.

All eleven fixed offline integrations passed. The unchanged one-call native RAG
probe also passed its fixed literal oracle with the installed Qwen3-4B model:
8.639 seconds, 666 input/279 output tokens and $0 reported provider fees. Its
actual SQLite row retains the original question, completed answer-node receipt
and one-call/1,024-token reservation. Owned cleanup is verified. This qualifies
only the normal inference/checkpoint path for that one case, not CEO strategy,
real-model restart, production routing or the full source-verification scenario.
Two unchanged-limit startup timeouts and three intermittent native acceptance
wall-time failures remain retained; the individual cases and original composite
suite subsequently passed without source, evaluator or limit changes. Loader
samples establish where two delayed binaries waited, not the full failure cause.

## Declarative decomposition

Inspection found that typed intake subtask objectives/dependencies were retained
only as analysis strings, then replaced with a fixed recipe. Admission rebuilt
that recipe again. [The decomposition increment](decomposition.md) compiles a
bounded `decompose/v1` graph from proposed work packets and binds an admitted
model onto that plan without rebuilding it. The host supplies one finalizer;
workers receive the original task, their exact proposed objective as data and
only declared dependency results. Existing recipes and their tools/validators
remain separate supported implementations.

The current executor, scheduler, host adapter and injected checkpoint store own
execution. Graph validation rejects cyclic/forward/duplicate dependencies,
invalid objectives, changed identity, unauthorized tools/validators, excessive
fan-out and exhausted budgets before dispatch. Locality checks still block an
unattested model before reserving or calling it. Source/access checks and native
custody are unchanged. Objective data cannot alter the frozen original criteria.
Explicit fallback rules retain their original resource debits and plan lineage.
Checkpoint resume retains graph objectives and skips completed work; a changed
admitted objective invalidates reuse.

Four new graph regressions and one appended persisted-continuation case pass.
The original continuation test bytes remain intact. Public schemas are generated
from Rust rather than weakening their exact comparison test. Old packets omit
the optional objective and preserve their representation; direct Rust node
constructors and exhaustive consumers have the documented source/API transition.
The new local diagnostic is protected from model source patches, with a retained
red/green denial case. Current evidence and the opt-in bounded native diagnostic
are in [the report](../evidence/decomposition-2026-11-27.json).

The graph implementation passed 49 selected engine/continuation cases, 507
harness cases and 149 native library/governance/queue/workspace cases. After a
general explicit-execution instruction clarification, the final candidate passed
24 intake/graph/continuation cases, 507 harness cases, strict all-target Clippy,
rustfmt and all eleven integrations again. All fifteen Python groups cover 179
files without diagnostics; all 318 Python units passed the unchanged cached
rerun. Initial real-Rust readiness and original-limit native/grouped-graph startup
timeouts remain retained. A native binary sample waited in the loader, while a
minimal independent Rust program started normally; the full cause remains
unknown. No original assertion, checker setting, retry ceiling or time limit was
relaxed.

Real qualification failed, and the failures remain authoritative. Initial 4B
returned the literal text through a single node rather than the requested graph.
The clarified 4B still chose atomic work; its worker's unsupported citation was
rejected by the original validator. An installed pinned 8B comparison chose atomic
RAG and added an evidence requirement, stopping on the retrieval miss before a
worker. The unchanged oracle rejected all three cases. There were five actual
native replies in total, all with zero reported provider fees; owned cleanup
passed, other costs remain unknown. The benchmark CLI gained only an existing-pin
model selector; original task/check AST, call/token/deadline limits and validation
remain intact. No native graph production, autonomous CEO strategy or profile
qualification is claimed. Do not substitute these text answers or mock graph
success for the failed execution criterion.

This does not replace the actual CEO planning/owner approval path, introduce a
new executor or qualify arbitrary-objective orchestration. Conditional/nested
loops, model-driven graph rewriting after runtime feedback, extended execution
policy, dynamic tool provisioning and full scenarios A–J remain open.

Next executable action: trace the actual CEO/architecture-review contract for
observable execution requirements. Reuse that independent gate to distinguish a
valid answer from a plan that erased required work packets/dependencies, then
carry structured rejection into the existing planner/admission boundary with
the original request and remaining budget. Do not force a model/template from
task keywords or rely on a prompt-only correction: both tested model sizes missed
the explicit structure. Extend the same graph/executor with typed outcome
conditions and governed revisions after this contract is proven. Preserve source
epochs, completed receipt bindings and uncertain-effect reconciliation; reject
cycles, stale revisions and verification bypass. Exercise the mechanism through
existing strategic/native callers and a bounded real CEO scenario before claiming
scenario G. All 22 sections remain active; inventory/image fixtures and this
explicit diagnostic do not replace general platform acceptance.

## Criterion coverage in the actual CEO review

[Version-2 criterion review](criterion-review.md) adds an explicit mapping from
every frozen definition-of-done criterion to proposed stages in the existing
independent judge response. Host validation checks completeness/references;
missing or unclear coverage cannot advance a new assessment. Preparation and
execution admission recheck the canonical record. Existing scoped repair feedback
carries the structured finding without changing the original request or grants.
The building displays the mapping as a plan opinion, not execution evidence.
Unversioned historical approvals keep their existing contract; unknown versions
fail closed. No reviewer, runtime, model policy or budget is added.

The red missing-coverage regression is retained. All 17 review/511 harness cases,
strict workspace Clippy/rustfmt/build, four UI request cases, the actual DOM with
explicit simulated replies and all eleven original integrations pass. All 142
original affected assertions remain verbatim. A wrong attribute in my initial
browser invocation is retained separately; its owned harness stopped, and the
corrected invocation passed without source or deadline changes. Python sources
and checking configuration remain byte-identical to the latest clean verification.

One real local CEO diagnostic preserved both owner criteria and chose one actor
without verifier staffing/model/template choices. The independent judge produced
valid criterion coverage but returned revise about the selected worker's model
qualification. The frozen ready-review oracle failed; no worker/tool/task
completion followed. Four native replies reported 4,984 input/452 output tokens
and $0 provider fees; a separate receipt analysis reconciles an initially unknown
aggregate without changing the original driver/report. Owned cleanup passed and
the older incumbent remained healthy. These results do not qualify scenario G,
the previous failed decomposition trials, or general model competence.

Next executable action: inspect the existing model registry and benchmark receipts
for pin-bound current qualification evidence, and connect genuine observations to
the strategic review rather than treating configured capabilities as measured
facts. Preserve the negative review and original remaining limits; then prove
structured repair and graph revision through actual CEO execution. General
conditional/nested loops, missing-tool provisioning, extended policy, Open WebUI
ownership and all 22 requirement sections remain open. See
[the exact evidence](../evidence/criterion-review-2026-11-27.json).

## Model observations and an actual completed CEO task

[The observation increment](model-observations.md) reuses the existing readiness
index, confined reader, native validation and shared weight-pin service. CEO
planning and independent architecture review now receive scoped, case-bound
observations rather than treating configured defaults or old ready flags as
current task qualification. Historical/incomplete data remains unavailable.
No model, tool grant, workflow profile, registry, dependency or inference call is
added by the reader. Original evaluator/case/roster bytes and all 126 affected
Python assertions remain intact; the new reader is protected from model patches.

Final checks pass: 516 harness, 149 native library/denial/queue/workspace cases,
strict Clippy/rustfmt/build, all fifteen static groups for 179 Python files, 32
Python tool/source tests, and eleven original integrations. Initial new-fixture
canonical-path failures, original-limit native loader timeout and two isolated
child wall-time failures are retained. Final serial and original parallel native
commands passed unchanged; the underlying intermittent startup cause is unresolved.

The exact worker selected by the previous CEO passed its original two-case local
readiness benchmark (201 input/133 output tokens), with no oracle or pin changes.
Only its index evidence reference changed; historical data and flags are preserved.
The first-turn CEO diagnostic still failed with an unnecessary question. One
confirmation preserved the existing facts/criteria and produced a ready plan,
but the judge requested further qualification. Two bounded repairs using the
existing UI constructor and unmodified policy then switched the CEO from Qwen3-8B
to Phi-4 after two retained negative reviews. The canonical worker stayed Engineer
Gent / Qwen3-Coder-30B. The architecture gate accepted, normal owner API approval
froze the exact intake/governance, and an actual worker plus distinct-weight
completion judge produced an accepted two-fact text. The independent frozen
literal check passed. This is an interactive case, not full autonomous scenario
qualification. The judge's wrong actor name and confused unavailability rationale
remain model opinions, not authoritative identity or runtime facts.

Seventeen native replies across all phases report 43,972 input/1,783 output tokens
and $0 provider fees; other costs remain unknown. Owned cleanup passed and the
older incumbent stayed healthy. The ordinary local startup command is unchanged.

**Next executable action: fix shared attempt accounting for reasoning calls.**
The accepted case declared eight calls and used two, but neither observed native
coordination dispatch nor observed independent review charged the shared durable
attempt ledger. Reuse the ordinary-call reservation/typed budget-stop path with
the actual observer UUID and actor/phase, before dispatch. Reconcile trusted old
dispatch intents without double charging, refunds or invented execution; otherwise
fail closed on uncertain legacy allowance. Verify a one-call job cannot perform
QA or complete, while a normal job debits worker and reviewer and completes.
This known gap remains required work despite green checks and the successful case.
See [the evidence](../evidence/model-observations-2026-11-27.json).

General conditional/nested graph revisions, production planning-loop automation,
dynamic capability provisioning, extended policy and Open WebUI ownership remain
open. All 22 platform sections and full scenario qualifications stay in scope.

## Shared company reasoning allowance

[The reasoning-budget increment](reasoning-budgets.md) extracts the existing
ordinary-call reservation/event/typed-stop handling into the current budget
module and injects the repository root at company observer construction.
Coordination workers and independent completion reviewers now reserve through
the same owner-approved ledger before dispatch. No second counter, DI container,
model selector, workflow, provider or authority path is introduced. The native
task/vision reservation API and standalone benchmarks remain supported; the two
company dispatch boundaries are protected from model source patches.

Four new regressions cover actual observer preparation failure/reviewer denial,
shared durable consumption, original owner/run/UUID binding, unmatched legacy
history and pending/completed rows, and absent explicit ceilings. Original
budget tests and 126 affected Python assertion calls remain intact. All 520
harness/149 native cases, strict Clippy/rustfmt/build, the existing budget HTTP
restart smoke and eleven fixed integrations pass. All fifteen static groups for
179 Python files and 318 Python units pass; the 32 affected source/tool tests pass
again after two protected-path additions. Ruff safe fixes/formatting produce no
additional changes. Initial fixture/compiler errors and two unchanged-limit
native startup timeouts remain retained; the identical final native command
passed. Loader delay was sampled; its cause remains uncertain.

Two new approvals reused the actual CEO-selected plan and independently accepted
architecture under the unchanged original task/criteria. Cap one charged one
worker, denied review without native dispatch and retained an incomplete task.
The separate cap-eight job charged the worker and independent reviewer and
completed with the frozen literal two-fact oracle passing. These trials made
three actual local replies (1,825 input/345 output tokens, $0 provider fees).
Owned cleanup passed; the older incumbent was not replaced. These are accounting
trials using an existing CEO plan, not fresh autonomous-planning qualification.
See [the portable evidence](../evidence/reasoning-budgets-2026-11-28.json).

**Historical migration remains a separate decision.** Uncharged old budgeted
reasoning runs now refuse company-reasoning resume with an explicit reconciliation
error. Their original intake, receipts and history remain unmodified. No debits,
execution, fees or acceptance were invented. This does not retrospectively audit
all actor-private consumers or upgrade the older sealed running service.

**Next executable action:** trace the current planning journal, planning budget,
structured architecture feedback and UI repair constructor, then make the
existing policy-bound repair continuation durable within the strategic planner.
Preserve original objective/criteria, exact revision and feedback binding, model
failure counts, local-only inference, finite remaining planning allowance and
normal independent architecture/owner execution gates. Freeze and test an actual
negative-review continuation without the external private controller supplying
each repair request. Do not invent a second orchestration engine or automatic
execution grant. Conditional/nested graph revision, dynamic tool provisioning,
long-duration recovery, Open WebUI ownership and all 22 sections/A–J remain open.

## Server-owned strategic continuation

[The planner continuation](planner-continuation.md) repairs the concrete
text-only packet overwrite that discarded native review feedback. Mode selection
now precedes feedback attachment, preserving owner facts and the normal schema.
A red/green regression covers reasoning, implementation and ordinary packets.
The existing requested-inference audit binds the packet and feedback hashes;
native receipts retain actual delivered-input identity separately.

Additional owner operations on the current planning endpoint perform one bound
repair, a bounded review/repair continuation, or a stop between phases. The
existing planning and assessment journals retain dispatch ownership; deterministic
assessment identities, original input/configuration hashes, the OS fence and
frozen remaining allowance prevent repeated requests from replaying or renewing
work. Pending calls require inspection. No second scheduler/database/model pool,
new dependency, tool permission or execution approval is introduced. The CEO and
original native failure policy retain model/staffing/strategy selection.

The building adds Continue local review behind the advertised server capability.
Its existing single-turn action and browser evaluator remain unchanged. Current
or saved canonical reviews are restored for the ordinary owner preparation gate;
no worker starts from the continuation response. Owner stops are cooperative at
planning/assessment boundaries, not immediate interruption of an in-flight group.

All 527 harness/149 selected native cases, strict Clippy/rustfmt/build, fifteen
static groups for 179 Python files, 318 Python units, five architecture UI tests,
the existing UI suite/build and eleven original integrations pass. The unchanged
legacy and new explicitly simulated browser fixtures pass. Seven new Rust cases
cover feedback retention and persistent control/denial. The original assertions,
checking/evaluator contracts, model policy and workspace boundaries remain intact.
The initial missing-feedback failure, test-helper import error and one native
startup timeout are retained; the identical native command passed unchanged.

The real trial copied the earlier native ready/negative-review state. One server
continuation request performed two repairs, retained negative reviews and selected
Qwen3-8B then Phi-4 through the unchanged failure policy. It needed no additional
owner facts or externally submitted repair prompts. Both requested packet hashes
match their native receipts, proving feedback delivery. The independent architecture
review accepted. A repeated request added no inference. Separate normal owner
approval then admitted Engineer Gent / Qwen3-Coder-30B and a distinct-weight
Qwen3-8B completion judge. The original two-fact literal oracle and two shared
budget debits pass; the job completed. Ten fresh native replies report 27,647
input/1,033 output tokens and $0 provider fees in 197.014 seconds. A fresh OS
harness process recovered the completed chain without a planning turn or native
dispatch. Owned cleanup passed; prior company evidence and the incumbent remain
unchanged. This is completed-continuation recovery, not an in-flight crash or
unseen-objective qualification. See [the exact record](../evidence/planner-continuation-2026-11-28.json).

**Next executable action:** trace the normal first task submission, forced
initial-clarification contract and ready-plan review handoff. Drive the existing
review/continuation use case from an explicitly admitted task-intake lifecycle,
with durable initial review identity and the same finite resources, original
objective/criteria, independent review and owner execution gate. Inspect whether
optional confirmation is currently forced even for sufficient task data; preserve
legacy callers and never fabricate answers to substantive questions or weaken
requirements. Establish first-request/restart/scope regressions and a newly frozen
native objective without relying on a pre-existing ready plan. Do not hardcode
models, staffing or a task workflow to improve the test outcome.

Immediate planner interruption, broader failure recovery, nested/conditional
workflow revisions, dynamic tool provisioning, model/agent composition and Open
WebUI ownership remain required work. All 22 sections and full A–J qualifications
remain open; the full objective is unchanged.

## Adaptive intake, complete catalogs and a retained native failure

The [adaptive intake slice](adaptive-intake.md) adds an immutable, explicit
first-turn protocol to the existing planning service. It preserves typed original
requirements/owner criteria, source/cache/RAG eligibility, the configured native
model policy and all owner execution gates. The default building conversation
still requires confirmation. The optional experimental control lets the CEO
propose criteria, resets for a new conversation and is hidden on older harnesses.
No scheduler, DI framework, crate, service or model pool was added.

Actual ordinary prompt admission exposed 36,010/35,917-token packets rejected by
the unchanged 32K window before generation. The existing catalog now factors
repeated closed schema fragments for unattached planning without removing any
capability or field. Full expansion reconstructs all original catalog values;
serialized bytes fall from 128,789 to 94,667. Fixed-source graph representations,
normal reply limits, registry/worker contracts and original evaluators remain
unchanged. Legacy continuation digests omit the absent new mode field. A new
process recovered the prior completed continuation with all rows unchanged in
seven canonical tables and no new inference or job.

The separate 90-second native diagnostic stopped at 20,480 prompt tokens (72%
prefill), retained an uncertain generating state and required forced owned-group
cleanup. It is not a successful latency or task result. A separately frozen
extended diagnostic kept the same objectives, oracles, models and two-call cap.
It completed both local replies in 227.459 seconds, reporting 56,791 input/754
output tokens and $0 provider fees. The clear request produced a ready plan
without a forced confirmation. The missing-report request incorrectly produced
a ready plan: **native clarification qualification failed**. Neither original
owner criteria nor the failing oracle was rewritten. The native reporter's
receipt projection error is separately reconciled from canonical `Reply` records;
both original and canonical reports retain the failed missing-information gate.
No task execution or architecture acceptance follows from these plans.

Fresh static checks pass for all 179 first-party Python files; 318 Python unit
tests pass and safe fixes/formatting leave their bytes unchanged. No checking
rule or environment was weakened. Current Rust checks pass 533 harness tests
(27 opt-in ignored), strict Clippy and formatting. All eleven fixed integrations pass. The final default-path native check asks
for the report source/format, keeps its 256-token allowance and starts no job;
three DOM cases and the original review smoke pass. Exact terminal results are
recorded in [the evidence](../evidence/adaptive-intake-2026-11-28.json).
The incumbent sealed office service remains untouched. Final DOM review
reproduced a stale first-turn reply restoring the old transcript after an auth
change. A submission scope check and shared mode reset now reject that stale
view; the unchanged new oracle and original review smoke pass, with fresh UI
units/build. No in-flight native cancellation is claimed.

**Next executable action:** feed the retained missing-report proposal into the
existing independent architecture review and bounded repair use case, preserving
its original request and absent source rather than fabricating a clarification.
Trace `architecture_review::assess`/its journal and admit a stable initial review
identity before wiring automatic ready-plan review/continuation. Repeated,
restarted, changed-context and uncertain initial commands must not replay native
work or renew allowances. Qualify missing-information behavior before making the
experimental path a default. No task keyword classifier, fixed model/staffing or
weakened acceptance may substitute for that work.

All 22 specification sections, the full A–J qualifications and the existing
unresolved orchestration/tool/memory/Open WebUI requirements remain active.

## Initial task review and retained native failures

The [initial task review slice](initial-review.md) adds `ceo_planning/intake.rs` behind the existing
owner planning endpoint. An explicit adaptive `{op:"plan",turn:...}` reuses the
ordinary CEO turn, independent architecture review and existing two-repair
continuation. Durable input/review identities, configuration/owner-contract
checks and a namespaced OS controller fence prevent renewing an allowance or
replaying a pending native call. `resume_planning` and `stop_planning` take the
retained assessment identity. A stop applies between phases; an uncertain
in-flight call remains uncertain. Missing committed initial input requires
inspection instead of inventing its payload. Owner execution approval remains
separate. Legacy turn/repair/continue operations remain available.

Architecture review now receives normalized owner task context and retained
input identities, which the earlier projection omitted. A validated independent
`clarify` verdict waits for actual owner input, including after a bounded repair;
it does not fabricate a clarification or spend another repair guessing facts.
The building's explicit experimental option remains unchecked by default.

Current checks pass: 545 harness tests, with 27 opt-in tests ignored; 149 selected
native MCP cases, with four opt-in tests ignored; strict workspace/all-target
Clippy; rustfmt; workspace build; all eleven fixed offline integrations;
31 planning UI units/build and 33 office/event units. Python's 179 sources and
318 tests remain clean, with their source hashes unchanged.
Four actual-DOM smokes pass with explicitly simulated replies: new intake,
legacy first-turn transport, the unchanged manual architecture-repair suite and
saved-session context changes. A red browser regression exposed late saved
success/error replies restoring private state after authentication reset/restore.
The current context guard prevents that restoration, including stale errors.
Their fixtures establish transport/recovery/UI behavior, not model competence.
Private logs are under
`data/initial-review-checks/c783df3e-a192-4078-bb62-50360d77b5fd/`;
final Rust rechecks are in `bound-final-checks.json` there. The original tests'
assertions remain; added assertions reproduced missing safe failure categories
before the fix. The terminal follower now exposes actual successful CEO receipt
timing/hash from `response` without leaking its text. Closed architecture failure
categories preserve rejection/usage rather than swallowing the cause. Native
criterion coverage is decoded against the actual frozen proposal dimensions,
retaining every stage subset and all independent judgments. Post-generation
validators and independent verdicts were not relaxed.
The shared test App constructor was moved, not replaced by a new DI framework.
Existing Python/configuration/Cargo inputs match the slice's starting hashes;
no starting first-party path was deleted.

A real three-call independent review of the retained missing-report failure
returned `revise`, with distinct native CEO/judge weights and $0 reported provider
fees. It did not identify the missing report; this is negative diagnostic
evidence, not input-sufficiency qualification. That trial preceded the new
context projection. Initial compiler/fixture failures remain retained.

Four frozen root trials then ran without supplied models, staffing or repair
prompts: missing-report, clear three-fact, and two explicit reevaluations of the
same clear task after the wording/diagnostic and decoder fixes. All original
requests, literal oracles, empty owner criteria, configuration and limits remain.
**None qualified native completion; no worker was approved or dispatched.**
The safe category exposed an actual `criterion_coverage` failure. Binding the
decoder made both final native reviews structurally valid, but each returned
`revise`. The final repair selected Phi-4 under the unchanged policy and was
denied before inference: 27,540 prompt tokens, 15,104 available. The missing-report
trial also failed its clarification oracle and reached that context limit.
The frozen negative reports remain; the experimental UI stays unchecked.

These four trials contain 24 received local replies (229,508 input and 4,208
output tokens; $0 reported provider fees) and two additional denied preflight
intents. All repeated/resumed commands and four fresh OS restart probes leave
every canonical SQLite table unchanged, with no new calls. All owned processes
shut down normally. This is terminal recovery evidence, not in-flight crash or
general task competence. See [the portable evidence](../evidence/initial-review-2026-11-28.json).

Next trace the existing quarantined task-intake proposal's `essential_questions`
and `ambiguity` through the actual CEO admission service; preserve its normalized
owner context and cache-first path instead of inventing another classifier.
Fit-aware planning recovery and actual role/model readiness qualification also
remain open; do not increase contexts, override the model policy, invent an
owner answer or waive independent reviews to make these cases pass. The incumbent
older sealed service remains untouched. All 22 sections and scenarios A–J remain
in scope and unqualified at their required breadth.

## Operator commands and limitations

Python diagnostic refresh (2026-11-27): all 178 first-party Python files pass
the existing fifteen Ruff/format/Pyright/mypy checks. Direct project-config
Pyright also reports zero errors and warnings; Python 3.12 syntax parsing passes.
All 297 media-environment and 20 document-environment unit tests pass. Read-only
inspection of this repository's open VS Code window finds an empty Problems
filter, zero errors/warnings and “No problems have been detected in the workspace.”
No Python source, dependency or checking configuration changed. Exact before/after
Python hashes, command logs and limitations are retained in ignored
`data/python-cleanup-checks/17b65eac-4f06-4d95-8259-43ed7d7210df/report.json`;
static logs are in
`data/python-checks/e912fc4e-e671-41d6-9ae9-801ed503c4b7/report.json`.
No remaining Python diagnostic was reproduced. A reported file/message or runtime
trace would identify any additional failure outside these exercised checks.
The general runtime next action above remains unchanged.

Existing entry: `npm run company`; task input normally at
`http://127.0.0.1:8788/?autoconnect=1`, via **Plan with the CEO**. Launcher output
and scoped UI events are separate evidence from accepted completion. An incumbent
older sealed service was deliberately preserved; verify its current identity before
claiming newly edited sources are live. Do not stop another owner's process.

Developer checks: `npm run check:python`, `python3 scripts/local_evaluate.py`,
`cargo fmt --all -- --check`, and
`cargo clippy --workspace --all-targets --offline --locked -- -D warnings`.
The bounded model-policy recovery probe is
`.venv/bin/python scripts/planning_model_failure_probe.py`; it requires the
already-installed local `llama-server` and two existing GGUF files, never
downloads a model, and writes ignored evidence under
`data/model-failure-probes/`.
These commands do not demonstrate every platform scenario. General suspension,
resumption, dynamic provisioning and deployment commands must be documented only
when their actual contracts have been implemented and exercised.

No paid inference, account creation, external messages, model/dependency download,
Git publication or workspace-boundary migration was performed for this slice.
No blocker is presently established: substantial authorized implementation and
verification work remains. All 22 specification sections remain in scope.

## Current verification refresh, November 30, 2026

The canonical first-party Python checker completed again with 181 files and no
Ruff, formatting, Pyright or Mypy diagnostics. `npm run test:python` completed
294 development-environment tests, eight media-environment tests and 16
document/inference-environment tests (318 total, zero failures). The mixed
`.venv` discovery command still reports only the three expected optional-import
errors (`torch`, `numpy` and `openpyxl`); those tests are intentionally routed to
their supported installed environments by the canonical runner rather than
skipped or silenced. The portable report is
`evidence/python-runtime-check-2026-11-30.json`.

The current harness binary's serial package test run passed 572 tests with 27
opt-in tests ignored. A full workspace test reached the MCP test binary but the
macOS dynamic-loader startup stall reproduced before any MCP assertion ran; the
process was stopped and no source failure was inferred. The focused owner
registration tests passed, and prior current-source Clippy, build, formatting,
Node tests and frontend build remain green. This refresh adds no capability or
authority and does not close the outstanding dynamic provisioning, full
missing-tool completion, or other Scenario A-J gates.

The selected current-source MCP integration checks were then rerun after the
policy-epoch test fix: all 10 owned-component invocation cases and the injected
audit-sink service case passed. The workspace test targets also compile with
`cargo test --workspace --no-run`; the full workspace runtime suite remains
separate from these targeted checks.

The current-source owner-registration authorization transition was then smoke
tested on a fresh private harness: an eight-test sandbox-qualified package was
registered, authorized for the approved frozen run/Worker/policy-1 binding,
re-authorized idempotently, rejected for a different actor or policy revision,
and revoked with authorization cleared. Execution and promotion flags remained
separate throughout. The current MCP integration test binary compiles with an
exact run/actor/policy regression, but macOS again stalled in the dynamic loader
before that binary emitted an assertion; no native invocation or Scenario D
completion is claimed. See
`evidence/component-authorization-2026-11-30.json`.

The source now also contains a narrow owner-side capability fork service. Its
`POST /api/companies/{company}/planning/{planning_id}/capabilities/acquire`
route reuses the qualified report exporter and fresh registration gate, stores
an idempotent parent/child relation, preserves the exact parent task request
and planning constraints, and hands the child to the existing local CEO
planner. The child remains an ordinary planning checkpoint with both authority
flags false; it does not bypass CEO model selection or the existing approval,
governance, native invocation and independent acceptance gates. Pure contract
regressions cover request bounds, task-input preservation and idempotency
digests. This closes the host handoff only. A current-source model-generated
missing-capability task and full native completion remain unverified. A real
current-source fork acquired and registered the fixture package, retained the
parent and child checkpoints after local CEO inference failed, and on replay
returned `child_planning_failed` / `planning_failed` rather than completion;
see [the capability-fork contract](../182-ceo-capability-fork.md) and
[the failure/replay evidence](../evidence/scenario-d-capability-fork-2026-11-30.json).
A separate matching Qwen3-8B retry generated a ready-shaped proposal, but the
unchanged validator rejected its altered acceptance criterion; a normal owner
clarification then failed the fixed intake contract. No capability fork or
execution was attempted from that rejected state; see the
[CEO validation evidence](../evidence/scenario-d-ceo-validation-2026-11-30.json).

The current source now also accepts a typed CEO `capability_needed` checkpoint
and exposes `/api/companies/{company}/planning/{id}/capabilities/provision`.
This is a durable local-only provisioning service, not a second orchestrator:
the owner-listed planning policy chooses the local test/source author models,
the existing isolated Rust verifier is authoritative, and only PASS output is
sealed, published and freshly registered. The shared capability-fork helper
then creates a child checkpoint and invokes the real CEO planner again, so
model selection and orchestration remain CEO-owned. New Rust regressions cover
the non-dispatching schema branch, bounded request validation, sealed writes,
fork idempotency and the explicit no-authority response. The endpoint has not
yet been counted as full Scenario D completion: a current-source smoke still
needs a fit local model to emit `capability_needed`, followed by concrete
owner-held invocation data, approval, authorization, native execution and
independent acceptance.

A later current-source smoke resumed a retained fork against the qualified
`rust-range-union` report. The initial parent CEO call failed locally, but the
fork acquired and registered the component, the child CEO selected
`merge_ranges` and its typed input, and the existing repair/model policy moved
from two rejected graph drafts to its configured Qwen3.8-27B local fallback.
After explicit owner adoption of the selection, normal intake, approval,
governance, actor-scoped authorization and independent completion review ran
one isolated native call plus an exact JSON write/readback. The run reached
`completed` with 77 persisted events and zero provider cost. This is the first
current-source acquisition-to-task-completion trace in this slice, but the
qualified package and acquisition request were still owner-supplied and
fixture-scoped; autonomous discovery/creation of a previously unavailable
capability remains open. See
[scenario-d-capability-fork-completion-2026-11-30.json](../evidence/scenario-d-capability-fork-completion-2026-11-30.json).

The current source was then exercised with the real CEO-owned selection
workflow using the local Qwen3-Coder-30B policy and a private harness/model
port. The CEO selected three owned functions, their typed result edges and
two-stage actor graph without invocation IDs or a hand-written graph. Explicit
owner adoption prepared the selected calls but did not grant execution. The
normal approval, governance, actor and native MCP gates then ran three calls,
preserved the ordered handoff, and independently checked the final
`distribution.json` artifact. Eight local replies completed at zero provider
cost; the planning policy switched candidates twice after rejected proposals.
The portable record is
[scenario-d-ceo-owned-completion-2026-11-30.json](../evidence/scenario-d-ceo-owned-completion-2026-11-30.json).
This is positive evidence for CEO-selected owned execution and adaptive local
planning, but it reuses already qualified owner-held packages. It does not
claim autonomous discovery/creation of a missing capability or full Scenario D
qualification; the acquisition-to-CEO fork and independent task-level
completion remain separate gates.
