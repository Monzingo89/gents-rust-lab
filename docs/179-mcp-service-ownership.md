# MCP service extraction and complete-file audit

This change inspected all 132 existing Rust files under `mcp`: 93 source files
and 39 test/support files, totaling 35,682 lines. The audit read every file,
inventoried function tokens and concerns, and compared repeated function bodies
and multi-line blocks before manual review of extraction candidates. This is an
exhaustive file inventory with heuristic duplicate detection, not a claim that
every possible future abstraction was extracted. The machine-readable per-file
inventory, original/current hashes, decisions and check results live in
[the audit evidence](evidence/mcp-service-audit-2026-11-21.json).

The Git root remains `gents-rust-lab`, branch
`codex/feature/public-research-view`. Existing Rust/Python/launcher work was
preserved. Cargo membership, dependencies, tool registration, actor identities,
model policy and monorepo boundaries were not changed. No inference or downloads
are needed for these checks.

## Shared owners

Eight implementations now live in [`mcp/src/service`](../mcp/src/service/README.md):

| Service | Concrete overlap removed | Lifetime/construction |
| --- | --- | --- |
| `audit` | Nine audit-write call sites used separate INSERT/serialization/timestamp implementations in Registry and SDK adapters. There is now one SQL write implementation. | `AuditSink` is constructor-injected into Registry; the default `SqliteAudit` is shared for that owned MCP process. The current call supplies its connection/transaction. |
| `detached` | The .NET and Angular adapters repeated the same admission/dispatch transaction, out-of-lock computation, revalidation, capture, bounded receipt commit and failure handling. | A call-scoped value borrows Registry/Authority/Scope and receives the real SDK callbacks. |
| `rpc` | MCP response/error envelopes, receipt fields and encoded-size checks were repeated in protocol, stdio/HTTP transports and SDK adapters. | Stateless value/encoding functions; transport I/O and cancellation remain in their existing owners. |
| `failure` | Rejected versus uncertain outcomes and four write/rename recovery messages were implemented separately. | Explicit outcome values and cause-preserving error context. No catch-all handler or implicit retry. |
| `integrity` | Canonical SHA-256 formatting, six local predicate functions and repeated inline lowercase predicates. | Pure functions; `crate::digest` remains a compatible re-export. The optimization module's distinct uppercase-permitting hex contract is retained. |
| `process_output` | The .NET and Angular runners repeated pipe draining with a bounded retained prefix. | One owned reader thread per injected stream/cap; original output caps and runner deadlines remain. |
| `process_group` | Angular depended on .NET's module for an already-shared process group owner/watchdog. | Existing macOS ownership/parent-death cleanup moved intact to the shared owner; both runners import it directly. |
| `verification` | SDK result schemas repeated the same non-qualification, non-promotion, zero-model-call/cost constraints. | Pure schema transformation; each domain keeps its status enum and actual acceptance rules. |

Rust's constructor/borrow/`Arc` mapping to C# singleton/scoped/transient lifetimes
and a working injection example are documented in the service README. There is
one interface for the audit implementation, where replacement is exercised by
tests. Other helpers have no artificial interface, service locator or container.

## Existing owners retained after review

- Authority/governance, frozen inputs, artifact bindings, completion and candidate
  custody are security contracts. Their distinct admission conditions remain in
  those modules; extracting logging does not move or weaken authorization.
- Workspace file operations already share descriptor-relative confinement.
  SDK scratch writers and workspace publication differ in creation, syncing,
  replacement and source-protection semantics; they were not merged on name alone.
- Native Rust, Python, Angular, .NET and Cosmos verification retain their own
  supported platforms, sandbox rules, source snapshots, limits and evaluators.
  Sharing output capture and process ownership does not create a generic executor.
- Task-engine routing, retries, persistence, exact/semantic caching, RAG and
  cancellation remain existing services. Similar SQL queries have different
  access scopes and transaction contracts; they do not become a universal DAL.
- Stdout protocol messages, readiness metadata and domain CLI diagnostics remain
  different channels. The durable audit service does not print task bodies,
  arguments, results or exception chains to stdout.
- Tool adapters retain their names, source paths and schemas. Simple arithmetic,
  tables, audio parsing and schema declarations need no injected logger fields.
- All original MCP integration/evaluator test files remain byte-identical. New
  tests cover service mechanics. Internal audio fixtures reuse the existing
  support module instead of loading it twice.

## Behavior and validation

The encoded implementation catalog was compared against the existing sealed
pre-change MCP binary: all 29 tool declarations are identical. Public protocol
and Registry constructors remain compatible.

Regression coverage includes caller-transaction rollback, injected audit failure
after an actual file write, preservation of uncertain effects and original error
causes, metadata-only audit bodies, policy/parent-approval changes while the SDK
writer lock is released, failed final audit rollback, pre-dispatch denial, bounded
UTF-8/escaped-ID response handling, draining beyond output caps, interrupted reads
and propagation of real reader failures.

Two intentional consequences are explicit: shared-service source changes now
invalidate verifier observations; non-interruption pipe read failures now fail
closed instead of being silently treated as EOF. Historical receipt/qualification
hashes are not rewritten to claim fresh acceptance.

The baseline MCP suite passed 284 tests with 10 opt-in checks ignored. An
intermediate overlapping native run hit a wall-time limit; that failed log was
retained, the original limits/evaluator were preserved, and final native checks
run without overlapping heavyweight verifier suites. Final commands, results,
ignored-check counts and source identities are recorded in the audit evidence.
Optional installed SDK/live-model tests are distinct from ordinary fixture
validation; fixture passes do not establish model competence or deployment.

Final validation passed `cargo test --workspace --offline --locked --
--test-threads=1`: 723 passed, zero failed, 34 existing opt-in tests ignored
(431 harness and 292 MCP passes). Strict offline workspace Clippy for all
targets, `cargo fmt --all --check`, and `git diff --check` passed. No Cargo
features or dependencies were added. The current compiled MCP catalog again
matched all 29 pre-refactor tool declarations.

The Python follow-up reran `npm run check:python` against all 170 first-party
Python files. All 13 check groups passed: Ruff, formatting, Pyright standard
(zero errors or warnings), and Mypy with unannotated-body/import checking.
The existing Python fixes remain unchanged; no diagnostic suppression or weaker
checking was added. All 285 non-document unit tests passed in `.venv-media`,
and all four document tests passed in `.venv-inference`. The fresh report is
`data/python-checks/8ef867bd-1848-4eb4-b8c4-53406614c627/report.json`.
