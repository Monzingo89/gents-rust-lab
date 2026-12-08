#![cfg(any(target_os = "macos", target_os = "linux"))]
mod support;
use anyhow::{bail, Result};
use gents_local_mcp::{
    authority::Authority,
    service::audit::{AuditSink, SqliteAudit},
    Registry,
};
use rusqlite::Connection;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

#[derive(Default)]
struct FailCompletion {
    kinds: Mutex<Vec<String>>,
}
impl AuditSink for FailCompletion {
    fn record(&self, db: &Connection, run: Uuid, kind: &str, body: &Value) -> Result<()> {
        self.kinds.lock().unwrap().push(kind.into());
        if kind == "mcp_tool_call" {
            bail!("injected durable sink unavailable");
        }
        SqliteAudit.record(db, run, kind, body)
    }
}
#[test]
fn injected_audit_failure_never_claims_completion_or_replays_an_external_write() {
    let f = support::Fixture::new();
    support::install_files(&f);
    let sink = Arc::new(FailCompletion::default());
    let registry = Registry::with_audit(sink.clone());
    let content = "bounded private fixture body";
    let error = registry
        .call(
            &f.authority,
            &f.scope,
            "files",
            json!({"op":"write","path":"uncertain.txt","content":content}),
        )
        .unwrap_err();
    assert_eq!(
        error.root_cause().to_string(),
        "injected durable sink unavailable"
    );
    assert!(error.to_string().contains("audit receipt failed"));
    assert_eq!(
        std::fs::read_to_string(
            f.authority
                .workspace(&f.scope)
                .unwrap()
                .join("uncertain.txt")
        )
        .unwrap(),
        content
    );
    assert_eq!(
        *sink.kinds.lock().unwrap(),
        ["mcp_tool_call", "mcp_tool_effect_uncertain"]
    );
    let db = f.db();
    let (kind, body): (String, String) = db
        .query_row(
            "SELECT kind,body FROM audit WHERE kind LIKE 'mcp_tool_%'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(kind, "mcp_tool_effect_uncertain");
    assert!(!body.contains(content));
    assert_eq!(
        serde_json::from_str::<Value>(&body).unwrap()["payload_logged"],
        false
    );
}
