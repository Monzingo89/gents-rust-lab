//! Forward actual native phase journals through the existing run event owner.
//! No model selection, grants, inference receipts or second runtime are created.
use anyhow::{ensure, Context, Result};
use gents_local_mcp::{
    service::inference_progress::{Cursor, Progress},
    Scope,
};
use serde_json::{json, Value};
use std::{
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};
use uuid::Uuid;

fn event(scope: &Scope, call_id: Uuid, model: &str, kind: &str, message: String) -> crate::Event {
    crate::Event {
        company_id: None,
        run_id: Some(scope.run),
        seq: 0,
        timestamp_ms: 0,
        call_id: Some(call_id),
        agent: scope.actor.clone(),
        role: "worker".into(),
        room: "workshop".into(),
        kind: kind.into(),
        message,
        model: Some(format!("local / {model}")),
        reply: None,
    }
}

pub async fn invoke(
    app: &crate::App,
    root: &Path,
    scope: &Scope,
    name: &str,
    args: &Value,
    cancel: &AtomicBool,
) -> Result<Value> {
    if name != "audio_transcribe" {
        return gents_local_mcp::client::invoke(root, scope, name, args, cancel).await;
    }
    let call = Uuid::new_v4();
    let cursor = {
        let (root, scope, args) = (root.to_path_buf(), scope.clone(), args.clone());
        tokio::task::spawn_blocking(move || {
            let db = crate::company::connect_readonly(&root, &scope.company, &scope.owner)?;
            Cursor::new(&db, &scope, call, &args)
        })
        .await
        .context("native progress admission interrupted")??
    };
    let outcome = monitor(app, root, scope, args, cancel, call, cursor).await;
    if !matches!(&outcome,Ok(result) if result["ok"] == true) {
        // Host-owned terminal bookkeeping after a stopped exchange. Never read
        // revoked phase/source payloads or turn cancellation into completion.
        let body = json!({"tool":name,"status":if cancel.load(Ordering::Relaxed){"cancelled"}else{"stopped"},"payload_logged":false,"task_completion_established":false}).to_string();
        crate::record(
            app,
            scope.run,
            event(
                scope,
                call,
                args["model_id"].as_str().unwrap(),
                "native_inference_stopped",
                body,
            ),
        )
        .await?;
    }
    outcome
}

async fn monitor(
    app: &crate::App,
    root: &Path,
    scope: &Scope,
    args: &Value,
    cancel: &AtomicBool,
    call: Uuid,
    mut cursor: Cursor,
) -> Result<Value> {
    let invocation = gents_local_mcp::client::invoke_with_call_id(
        root,
        scope,
        "audio_transcribe",
        args,
        cancel,
        call,
    );
    tokio::pin!(invocation);
    let mut timer = tokio::time::interval(Duration::from_millis(200));
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        let outcome = tokio::select! {value=&mut invocation=>Some(value),_=timer.tick()=>None};
        ensure!(
            !cancel.load(Ordering::Relaxed),
            "native inference cancelled; inspect retained receipts before replay"
        );
        let (root, owned_scope) = (root.to_path_buf(), scope.clone());
        let (next, rows) =
            tokio::task::spawn_blocking(move || -> Result<(Cursor, Vec<Progress>)> {
                let db = crate::company::connect_readonly(
                    &root,
                    &owned_scope.company,
                    &owned_scope.owner,
                )?;
                let rows = cursor.read(&db)?;
                Ok((cursor, rows))
            })
            .await
            .context("native progress read interrupted")??;
        cursor = next;
        ensure!(
            !cancel.load(Ordering::Relaxed),
            "native inference cancelled before forwarding phase metadata"
        );
        for row in rows {
            let body = serde_json::to_string(&row)?;
            crate::security::require_persistable(&body)?;
            crate::record(
                app,
                scope.run,
                event(
                    scope,
                    call,
                    &row.model_id,
                    "native_inference_progress",
                    body,
                ),
            )
            .await?;
        }
        if let Some(outcome) = outcome {
            let result = outcome?;
            ensure!(result["ok"] != true || cursor.complete(), "native operation returned without its complete phase journal; inspect receipts before replay");
            return Ok(result);
        }
    }
}

#[cfg(all(test, target_os = "macos"))]
#[path = "native_inference_tests.rs"]
mod tests;
