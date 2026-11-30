# Shared persistence extraction

The new layer is [`mcp/src/repository`](../mcp/src/repository/README.md). Inspection
started from clean branch `codex/feature/public-research-view`, commit
`2059b1112c917db7461a64891309d6ae61eac94a`, in the existing monorepo root. No
workspace members, database library/dependencies, Git metadata, database files,
model configuration, source qualification records or Python code were changed.

## Database and ownership inspection

MCP uses `rusqlite 0.41.1` with bundled SQLite and hooks. It has no ORM or pool.
`authority::SqliteAuthority` is constructed at startup; it opens the approved
company journal per scope, rejects unsafe paths, verifies owner/job approval,
sets its existing busy timeout and foreign-key/trusted-schema settings, and
retains its schema initialization. Registry owns tool admission and its
transaction; detached SDK calls retain their two short transactions around
out-of-lock execution. The task repository still requires a caller transaction.

Harness company journals and its separate run store have different ownership
and durability contracts. The existing run-store mutex/file lock was not
replaced or expanded into a pool mutex. Python's `local_sqlite.py` keeps its
owned native Rust bridge, error classes and no-reconnect/no-replay boundary.
All existing schema/DDL/migration strings and connection settings are retained.

The installed library already provides prepared statements, bound values,
row decoding, extended errors and `RETURNING`; those capabilities are reused.
The extracted engine adds shared trusted-mapping SQL generation, capability
selection, typed inputs/results, consistent errors and optional metadata-only
observations. It does not implement another query language or transaction manager.

## Migrated operations

The first batch migrated binding source and artifact inserts/upserts to the same
implementation and added database regressions. The next batch extended shared
operations to eight entities; all 733 then-current workspace tests passed. A
third batch migrated four native cache replacements and compatible chunk/record
operations, bringing the total to fourteen typed mappings:

| Entity | Shared operations | Entity-specific rules retained |
| --- | --- | --- |
| Binding source | Insert/upsert; typed lookup available | Run/epoch/path conflict key; actor/tool/pointer remain unchanged on update; approved projections and receipt checks stay in their owners. |
| Binding artifact | Insert/upsert; typed lookup available | Run/epoch/path/operation conflict key; actor is preserved; writer grants and canonical receipt joins remain explicit. |
| Task source | Upsert, optional lookup, scoped delete | Tenant/subject/id key; revision, capacity, integrity, source indexing and chunk deletion remain one caller transaction. |
| Python custody | Upsert | Exact run/actor/epoch/path/hash/operation/offset key; only arguments/result update; read coverage and audit acceptance remain explicit. |
| Rust readback | Upsert | Exact run/epoch/actor/path key; only the three hash fields update; native source/acceptance admission remains explicit. |
| Native worker lease | Upsert, optional lookup | Existing singleton key/constraint, lease limits, serialization and expiration checks remain unchanged. |
| Memory record | Insert | Append-only; host-generated ID, scope/sender authorization, hashing and reference validation stay with the tool. |
| Audit entry | Insert with generated row ID | Append-only; service assembles canonical metadata and uses the caller transaction; no generic-operation observer replaces the execution audit. |
| Task chunk | Insert | Existing paragraph/tokenization, byte bounds, source snapshot and ordered retrieval remain with indexing. |
| Task record | Insert, optional lookup | Frozen request/result serialization, current-source visibility and active-job retention remain with the task service. |
| Answer cache | Replace, optional lookup | Eligibility, full request key, timestamps, evidence freshness and scope validation remain unchanged. |
| Retrieval cache | Replace | Current-source keys, TTL filters, result hashes and bounded retention remain explicit. |
| Embedding cache | Replace, optional lookup | Existing feature identity/content hash, dimension/finite-value checks and capacity remain explicit. |
| Reviewed semantic entry | Replace | Owner approval, invariant guards, exact scope/alias key and bounded expiry remain explicit. |

Twenty direct persistence call sites were replaced: two binding upserts, three
task-source operations, custody/readback upserts, two worker-lease operations,
memory/audit inserts, chunk/record inserts, four cache replaces and three exact
record/answer/embedding lookups. The shared engine contains one insert generator,
one upsert implementation and one distinct native replacement implementation.
Existing domain methods retain their workflow logic; no entity-specific generic
Add/Upsert method was introduced.

Startup injects one engine into Registry and the repository-backed audit sink.
Builtin construction supplies it to memory/task adapters; capture code receives
it explicitly. Existing public default constructors/functions remain compatible.
The README documents associated-type extension points and shows constructor
wiring. A fourth mapping defined only in the integration test demonstrates
extension without editing or registering with the engine.

## Preserved distinctions and explicit consequences

Optional lookup, required lookup, duplicate key, NOT NULL/CHECK/other constraint,
busy/locked, connection/storage and decode failures remain distinguishable.
Native SQLite causes/extended codes remain inspectable. Public MCP envelopes,
tool declarations and domain result schemas remain separate from repository
errors; storage failure diagnostic text now includes operation/table/category
without printing parameter values. Typed exact-key reads validate their mapped
columns; incompatible stored column types are rejected as decode errors, even
where a former narrower projection did not inspect that column.

The engine supports explicit mapped update sets, not an arbitrary JSON patch.
A null value is not treated as an omitted column. Existing `OR IGNORE`,
compare-and-swap/state updates, specialized joins, scope filters and retention
queries remain explicit: their replacement/trigger/authorization
semantics differ from this upsert contract. Four cache replaces now share a
distinct `Replace` capability that retains the exact native delete/insert
semantics; they were not converted to ordinary upsert. No missing record is
manufactured, and no error triggers reconnection or replay.

`RETURNING` is consumed through statement completion, including commit-hook
failures. Generic observations are not proof of an outer transaction commit.
Full mapped records may be decoded on writes; this change makes no throughput
or lower-allocation claim. Shared repository source changes invalidate verifier
observations; historical qualification/source hashes remain historical.

## Validation

The unchanged baseline MCP suite passed 292 tests with ten existing opt-in
checks ignored. Focused database tests cover the two real binding entities,
upsert insert/update paths and immutable fields, scoped keys and deletion,
additional unique-key conflicts, NOT NULL/CHECK failures, generated audit IDs,
three-entity transaction rollback, competing connections, explicit NULL versus
omitted update fields, SQL-looking bound values, corrupt-row decoding,
busy/read-only databases, commit-hook rejection, safe instrumentation and actual
startup injection into memory/audit services. An additional real-SQLite regression
checks replacement cascades and delete triggers using the actual answer-cache
mapping, independently of ordinary upsert behavior.

Final verification:

- `cargo test --workspace --offline --locked -- --test-threads=1`: 734 passed,
  zero failed, 34 existing opt-in tests ignored; includes eleven new repository
  database integration tests. All forty original MCP test/support files remain
  byte-identical.
- Strict offline workspace Clippy for all targets, `cargo fmt --all --check`
  and `git diff --check` passed. Cargo manifests/lockfile, DDL and connection
  settings remain unchanged.
- Current compiled MCP implementation catalog matches all 29 original tool
  declarations.
- All eleven bounded `python3 scripts/local_evaluate.py` checks passed, including
  real control-plane startup/shutdown, cache/scope/routing, native stdio/SSE and
  building-screen fixtures. Report:
  `data/local-evaluation/a8467904-d612-48cb-bc86-eb249992bf11/report.json`.
- `npm run check:python`: all thirteen groups pass for the unchanged 170
  first-party Python files. The eleven `test_local_sqlite.py` tests passed
  against the actual owned native bridge.

Fresh final commands and outcomes are recorded in
[the extraction evidence](evidence/repository-layer-2026-11-21.json). The bounded
integration checks use real control-plane/MCP transports with explicitly mocked
workers; they do not establish live-model or installed-SDK qualification. No
production company restart or model download is required for this refactor.
