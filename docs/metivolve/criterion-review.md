# Frozen criterion coverage in CEO review

November 27, 2026. This increment changes the existing architecture review,
preparation/admission validation, retained repair feedback and building display.
It adds no reviewer, executor, service, model pool, grant or inference request.
The complete platform specification and all scenarios A–J remain open.

## Demonstrated gap and implementation

The independent judge already received the original owner brief and the exact
CEO proposal. Its typed response recorded an architecture, agent count, verdict
and rationale, but no explicit criterion-to-work mapping. A regression reproduced
`ready_for_owner_review` when a judge agreed on architecture/count and supplied no
coverage of the frozen criteria. That failed result is retained.

New assessments bind `review_contract_version: 2` in the hashed review context.
The existing judge schema requires `coverage`, with one entry for every original
`proposal.definition_of_done` position. Each entry contains:

- `criterion`: its zero-based position in that exact frozen criterion array.
- `stages`: distinct zero-based positions in the exact proposed assignment array.
- `status`: `covered`, `missing` or `unclear`.

Host validation rejects omitted, duplicate or out-of-range criterion references,
unknown/duplicate stage references, and a covered criterion without a proposed
stage. It retains the original criteria, assignments, proposal hash, model
receipts and budgets. Missing or unclear coverage cannot advance a version-2
assessment to owner preparation, even if the top-level model verdict is accept.
Malformed coverage follows the existing safe protocol-rejection path: raw output
is withheld, usage/digest is retained and inference is not replayed automatically.

The same validator checks the canonical assessment at preparation and execution
admission. The existing `review_required` state carries valid negative coverage
into the existing scoped `planning_repair` feedback. The CEO still chooses the
next proposal. Reviews, repair feedback and model output grant no permissions and
never become owner requirements or task-completion evidence.

The building's existing review panel displays the original criterion, referenced
actor and reported coverage. It labels this as a proposed-plan opinion. Its
existing repair button, revision/authentication checks and lost-reply handling
remain in place. No animation or new model call is used for the display.

## Compatibility and limits

Existing unversioned assessments keep their previous contract and remain readable
and usable through their existing canonical bindings. They are not retroactively
represented as criterion-reviewed. New assessments always use version 2; explicit
unknown versions fail before dispatch. No database rewrite or forced migration of
already approved work occurs. A decision to independently reassess historical
plans is separate work, rather than silently changing those approvals.

JSON readers can retain old reviews without `coverage`; direct Rust `Review`
constructors need the new optional field. No first-party direct constructor was
found. The CEO recommendation schema remains unchanged, and the judge still uses
its original 1,024-token reply limit. Cargo/frontend boundaries, runtime policy,
model candidates, tools, evaluators and source-access ceilings are unchanged.

Structural validation cannot establish that a model's coverage judgment is
correct. Independent execution/acceptance checks remain required. This does not
connect the separate owner-task decomposition intake to the CEO path, implement
general conditional/recursive graph rewriting, qualify models, or repair the
three failed real decomposition diagnostics.

The older `verify_architecture_assessment.py` reconstructs a historical seeded
fixture protocol. Its states/packets predate the current independent output-judge
path; it is unchanged and is not used as a verifier for this new diagnostic.
Historical evaluator identities are not rewritten to claim current qualification.

## Validation

- Before changes, all 13 existing architecture tests passed. The new missing-
  coverage regression then failed on the old ready state.
- All 17 architecture tests and all 511 harness tests pass; 27 opt-in harness
  tests remain ignored. Cases include complete/negative/malformed mappings,
  canonical admission, actual SQLite repair feedback, retained unversioned
  records, unknown-version denial, source-media ordering and stale revisions.
- Strict offline workspace/all-target Clippy, rustfmt, build, four review UI
  request tests and all eleven original bounded integrations pass.
- The actual building DOM renders complete and missing criterion mappings using
  explicitly simulated review replies. Missing coverage exposes repair and no
  execution. Existing lost-response/double-click/stale-authentication cases pass;
  no page errors or inference occur in that browser fixture.
- All 142 original assertions across the affected Rust and JavaScript test files
  remain verbatim. Before documentation, seven existing source/test files changed,
  1,431 other existing files stayed byte-identical and none were deleted. All
  Python files and checking configurations remain unchanged from the fresh
  [179-file/318-test Python verification](../evidence/python-recheck-2026-11-27.json).

My initial browser invocation used the wrong API-client attribute (`base` rather
than `server`). Its lifecycle failure is retained; the owned harness stopped.
The corrected invocation passed without changing source, assertions or deadlines.
This is separate from a real-model failure.

## Real CEO diagnostic: coverage protocol worked, overall review failed

One frozen text-only task asked for a two-sentence update from two supplied facts.
The existing `config/company.local.json` was copied unchanged into an isolated
owned trial. No actor, model, count or architecture was supplied by the verifier.
The existing CEO chose Engineer Gent and preserved both exact owner criteria.
The architecture CEO recommended one ordered agent. The independent Phi-4 judge
returned valid coverage mapping both criteria to the proposed stage.

Its overall verdict was nevertheless **revise**: it wanted evidence that the
selected worker model was qualified for this text-generation task. The unchanged
native diagnostic therefore failed its ready-for-owner-review criterion. No
worker, task tool, artifact, owner approval or task completion was dispatched or
claimed. No repeated inference or manual actor/model substitution followed.

Four native replies reported 4,984 input and 452 output tokens, with $0 provider
fees and zero paid runtime calls. The original diagnostic's aggregate fee was
unknown because it read the CEO's top-level usage rather than the retained CEO
message receipt. A separate read-only analysis reconciles that actual receipt
and the three review receipts; the original driver, report and frozen oracle are
unchanged. Largest resident-memory sample was 12,341,312 KiB, not peak/GPU memory.
The supervised trial took about 59.5 seconds including startup and cleanup.
Electricity, thermal data and development costs remain unknown.

All three owned trial harnesses and all four observed native backend PIDs stopped;
their model port closed. The incumbent PID 43478 remained on port 8788 with health
200. The ordinary company service still uses its older sealed binary; the new
source was exercised in isolated current-build trials, not deployed over it.

Private preimages, failures, exact commands/limits, receipts, source hashes and
cleanup records are under
`data/architecture-coverage-checks/7c340aeb-7d31-4779-9051-a1812efeaf74/`.
See the [portable evidence](../evidence/criterion-review-2026-11-27.json).

Next, trace existing pin-bound model qualification/benchmark evidence and expose
only genuine current observations to strategic review. Preserve this negative
judgment and distinguish capability evidence from configured model descriptions.
Then exercise structured feedback and governed graph revisions through the real
CEO, retaining the original task, acceptance criteria, scope, receipts and remaining
budget. Do not override the judge or use a correct text answer as proof of the
requested execution architecture.
