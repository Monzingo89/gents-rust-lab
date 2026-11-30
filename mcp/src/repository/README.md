# Shared SQLite repository

`Engine` owns typed persistence operations. It uses the installed `rusqlite`
query/parameter, statement-cache, error-code and `RETURNING` support. It neither
opens connections nor installs schemas, starts transactions, commits, retries or
replays operations. There is no new database library, pool, DI framework or global
mutex. Existing authority/startup code still owns connection admission and tuning.

The reusable implementation is `Repository<M>`. `Mapping` supplies typed insert
input, returned record, trusted table/column identifiers, parameter binding and
row decoding. `Upsert` adds explicit conflict and update columns. `Replace`
separately enables native `INSERT OR REPLACE`. `Keyed` adds a
typed unique key and lookup; `Deletable` separately enables deletion. Unsupported
operations are absent from the Rust API. There is no per-entity repository
interface, JSON dispatch registry or growing entity match in the engine.

## Construction and transactions

Both MCP entrypoints construct the engine and inject it into the audit service,
Registry, memory tool and native task-tool constructors:

```rust
use std::sync::Arc;
use gents_local_mcp::{Registry, repository::Engine, service::audit::SqliteAudit};

let persistence = Engine::default();
let audit = SqliteAudit::with_repository(persistence.clone());
let registry = Registry::with_audit_and_repository(Arc::new(audit), persistence);
```

Registry passes that engine to binding/custody capture. Task tools pass it to
`task_engine::Repository::with_persistence`. The existing public constructors,
`functions::builtins`, unit `SqliteAudit`, capture/readback functions and worker
lease functions retain default compositions for existing callers. These defaults
share the same CRUD code; they do not open hidden connections. Procedural worker
lease APIs still receive their actual connection explicitly.

For a multi-write workflow, create the transaction in its existing owner and
pass `&tx` to `engine.repository::<YourMapping>(&tx)`. Perform all writes, then
commit or roll back once in that owner. The task repository still rejects an
autocommit connection. The audit sink still records on the exact caller-supplied
connection/transaction, including after an external effect becomes uncertain.

## Mappings and extension

Fourteen existing entities use the engine: native binding sources/artifacts,
task sources/chunks/records, Python custody, Rust readbacks, worker leases,
memory records, audit entries, answer/retrieval caches, embeddings and reviewed
semantic entries. The private `entity!` macro removes repeated typed
field binding/decoding for same-shaped inputs and records. `AuditEntry` instead
maps `NewAudit` to SQLite's generated integer row ID, which is the journal's
`seq` on the existing schema. It has neither upsert nor delete capability.

A new entity can implement these ordinary public traits in its own module;
there is no engine registration step. See `mcp/tests/repository_layer.rs`:
`Nullable` is defined outside the engine and uses its existing insert/upsert
implementation. The third actual mapping, `AuditEntry`, uses the same insert
implementation as both binding entities and participates in their rollback.
Only the table's existing schema/migration owner needs to create its table.

Inventory checkpoints add three mappings through the same engine: `ItemBatch`,
`ItemRow` and append-only `ItemObservation`. The domain module `item_research`
owns their source/actor checks, claim transitions, observer filtering and history;
`SqliteAuthority` installs the schema after its existing approval checks.
Checkpoint transitions remain explicit SQL inside Registry's existing transaction,
and export keeps filesystem publication separate from database commit.

Upsert is one SQLite `INSERT ... ON CONFLICT ... DO UPDATE ... RETURNING`
statement. Conflict keys and updated fields come from the mapping, not input.
Identifiers are validated/quoted; values always use native bound parameters.
The declared update set preserves omitted columns; `Option::None` on a mapped
updated column is an explicit SQL NULL. This is not an arbitrary patch API.
`query_one` drains `RETURNING` through completion, so a commit-hook rejection
cannot be reported as successful persistence after the first returned row.

## Errors and observations

Repository errors preserve the native SQLite error as their cause and expose
operation/table metadata plus distinct not-found, duplicate-key, constraint,
busy, connection/storage, decode and other categories. `get` maps only genuine
not-found to `None`; `require` keeps it an error. UNIQUE/PRIMARY KEY and other
constraint extended codes remain available through `database_error()`.
Connection-open/approval failures remain with the existing authority boundary.

`Engine::observed(Arc<dyn Observer>)` injects optional metadata instrumentation.
Events contain only trusted table names, operation, duration and outcome kind;
no SQL, keys, parameters, bodies or native error messages. Observers run once
per attempted operation and must remain nonblocking and non-reentrant. Missing
optional lookups are observed as not-found, even though `get` returns `Ok(None)`.
Observations describe statement outcomes inside a caller's transaction, not
committed workflow completion. Existing durable execution audits and UI events
retain their separate authority. The default engine emits no new logs.

Specialized authorization/receipt joins, source-integrity checks, cache eviction,
state transitions, compare-and-swap updates, migrations and `INSERT OR IGNORE`
remain explicit in their owners. Four cache writers share the separate native
replace operation; replacing that with ordinary upsert would change delete,
foreign-key and trigger behavior. Python keeps
using the existing owned Rust SQLite bridge; no second CRUD engine was cloned
into Python. Shared persistence source identity participates in verifier cache
invalidation; historical acceptance records are not rewritten.
