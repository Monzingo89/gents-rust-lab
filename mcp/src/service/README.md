# MCP service ownership

Rust uses composition and explicit ownership for dependency injection. Traits
describe dependencies that need an alternate implementation; constructors take
those dependencies. An inheritance hierarchy or runtime DI container is not needed.

```rust
use std::sync::Arc;
use gents_local_mcp::{Registry, service::audit::{AuditSink, SqliteAudit}};

let audit: Arc<dyn AuditSink> = Arc::new(SqliteAudit);
let registry = Registry::with_audit(audit);
```

The stdio entrypoint and HTTP host construct this dependency once. Existing
`Registry::new()` and `Default` retain the same default composition for callers.
Tests inject a failing audit sink to verify rollback and uncertain-effect handling.

| C# lifetime | Rust equivalent used here |
| --- | --- |
| Singleton | `Arc<dyn AuditSink>` owned by one process's `Registry`. No mutable global or shared cross-company database connection. |
| Scoped | `DetachedCall<'a>` borrows the registry, authority and process scope for one call. Its database transactions are explicit and short-lived. |
| Transient | Owned values and each output reader's `JoinHandle`; cleanup follows Rust ownership/`Drop`. |
| Stateless helper | Integrity, failure classification, schemas and RPC encoding are functions with explicit inputs. They need no registration or artificial interface. |

## Implementations

- `audit.rs`: the durable audit metadata owner, delegating insertion to the
  shared typed [repository](../repository/README.md). The caller supplies its
  current connection/transaction. The sink never opens another connection,
  commits, retries, or writes to protocol stdout. Startup can inject the shared
  engine through `SqliteAudit::with_repository`; the unit sink remains compatible.
- `detached.rs`: shared .NET/Angular dispatch, release of the writer lock during
  execution, epoch/approval revalidation, result/receipt commit and failure audit.
  SDK-specific preparation, sandbox execution and finish callbacks are injected.
  Image cropping reuses this lifecycle for pure pixel computation and marks the
  first possible workspace publication explicitly. Precondition failures remain
  rejections; failures after that boundary retain uncertain-write handling. The
  SDK callers retain their conservative dispatch boundary.
- `failure.rs`: rejection versus uncertain external effects and write/rename
  error context. Original causes remain available through `anyhow::Error`.
- `rpc.rs`: native receipts, JSON-RPC/tool response encoding, error conversion
  and bounded response admission. Session state, HTTP authentication and actual
  I/O remain in the existing transport/client modules.
- `integrity.rs`: canonical lowercase SHA-256 encoding and validation. File
  confinement, source custody and metadata checks remain with their owners.
- `process_output.rs`: bounded retained output while draining pipes to EOF.
  Interrupted reads retry; other read errors propagate instead of being mistaken
  for a complete stream. Runner limits and process deadlines are unchanged.
- `process_group.rs`: existing macOS SDK process-group and parent-death cleanup,
  formerly hosted by the .NET sandbox and already consumed by Angular too.
- `verification.rs`: shared diagnostic schema constraints that never grant
  qualification, promotion, authority or model spending from build results.

`implementation_identity()` includes these service sources. Verifier observation
identities include that digest so moving code out of a verifier cannot leave its
cache blind to later shared-service changes. This conservatively invalidates old
observations; it does not edit historical receipts or qualify new results.

## Boundaries to preserve

Use `Result` and `?` for failure propagation; keep the condition that denies a
tool next to the policy or domain invariant being checked. Do not replace every
validation with a generic exception catcher. Rollback, post-dispatch uncertainty
and best-effort failure bookkeeping have intentionally different semantics.

Pure tools do not need a logger injected into every function. Logging file/SQL
format changes belong in the audit implementation; callers specify the actual
event and metadata. An alternate audit sink must honor the durable transaction
contract. A console logger is not a replacement for canonical audit receipts.

The existing authority, workspace, task repository, backend and tool interfaces
remain authoritative. Services grant no tool capabilities, model selection,
policy installation, retries or cloud fallback.
