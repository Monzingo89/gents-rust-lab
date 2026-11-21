//! Transaction-aware durable metadata logging. Never opens another connection,
//! commits a caller's transaction, retries a write or prints payloads to stdout.
use anyhow::Result;
use rusqlite::{params, Connection};
use serde_json::Value;
use uuid::Uuid;

pub trait AuditSink: Send + Sync {
    fn record(&self, db: &Connection, run: Uuid, kind: &str, metadata: &Value) -> Result<()>;
}

/// One stateless sink can be shared for the process lifetime. The supplied
/// connection/transaction always belongs to the current call's scope.
#[derive(Default)]
pub struct SqliteAudit;
impl AuditSink for SqliteAudit {
    fn record(&self, db: &Connection, run: Uuid, kind: &str, metadata: &Value) -> Result<()> {
        db.execute(
            "INSERT INTO audit(run_id,kind,body,created) VALUES(?1,?2,?3,?4)",
            params![
                run.to_string(),
                kind,
                metadata.to_string(),
                crate::now_ms() as i64
            ],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn shares_the_callers_transaction_and_propagates_storage_failure() {
        let mut db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE audit(run_id TEXT,kind TEXT,body TEXT,created INTEGER)")
            .unwrap();
        let run = Uuid::new_v4();
        let tx = db.transaction().unwrap();
        SqliteAudit
            .record(
                &tx,
                run,
                "mcp_tool_call",
                &json!({"arguments_sha256":"identity"}),
            )
            .unwrap();
        assert_eq!(
            tx.query_row("SELECT run_id FROM audit", [], |r| r.get::<_, String>(0))
                .unwrap(),
            run.to_string()
        );
        tx.rollback().unwrap();
        assert_eq!(
            db.query_row("SELECT COUNT(*) FROM audit", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            0
        );
        db.execute_batch("DROP TABLE audit").unwrap();
        assert!(SqliteAudit
            .record(&db, run, "mcp_tool_call", &json!({}))
            .is_err());
    }
}
