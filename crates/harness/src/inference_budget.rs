//! Owner-frozen attempt ceilings. Crashes and failed preparation never refund
//! reservations; changing models or restarting cannot renew a run's allowance.
use anyhow::{ensure, Context, Result};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde_json::Value;
use std::{
    collections::HashSet,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};
use uuid::Uuid;

pub use gents_local_mcp::service::inference_allowance::{validate, Exhausted};
const LEGACY: &str = "Legacy reasoning allowance requires reconciliation: recorded or pending attempts lack matching durable reservations. No new inference was dispatched; retain the original run and receipts. Automatic backfill, refunds and allowance renewal are forbidden.";

fn table_exists(db: &Connection, name: &str) -> Result<bool> {
    Ok(db
        .query_row(
            "SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1",
            [name],
            |_| Ok(()),
        )
        .optional()?
        .is_some())
}

// Check host dispatch intents, never model-provided usage or generated output.
// Old uncharged reasoning runs fail closed rather than receiving a fresh cap.
fn reasoning_started(event: &crate::Event) -> bool {
    event.kind == "call_started"
        && matches!(event.role.as_str(), "coordination" | "reasoning_acceptance")
}

fn verify_history(
    db: &Connection,
    company: &str,
    run: Uuid,
    events: &[crate::Event],
) -> Result<[usize; 2]> {
    let mut calls = HashSet::new();
    let mut counts = [0, 0];
    for event in events.iter().filter(|e| reasoning_started(e)) {
        let call = event.call_id.context(LEGACY)?;
        ensure!(
            event.company_id.as_deref() == Some(company)
                && event.run_id == Some(run)
                && !call.is_nil()
                && !event.agent.trim().is_empty()
                && event.timestamp_ms > 0
                && calls.insert(call),
            "{LEGACY}"
        );
        ensure!(
            table_exists(db, "inference_attempt_reservations")?,
            "{LEGACY}"
        );
        let recorded:Option<(String,String)> = db.query_row("SELECT actor,phase FROM inference_attempt_reservations WHERE run_id=?1 AND call_id=?2",params![run.to_string(),call.to_string()],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;
        ensure!(
            recorded
                .as_ref()
                .is_some_and(|(actor, phase)| actor == &event.agent && phase == &event.role),
            "{LEGACY}"
        );
        counts[usize::from(event.role == "reasoning_acceptance")] += 1;
    }
    Ok(counts)
}

/// Run before opening a reasoning journal for execution, including cached
/// completed turns. An old pending row without an event is also uncertain.
pub fn check_resume(
    root: &Path,
    company: &str,
    owner: &str,
    run: Uuid,
    events: &[crate::Event],
) -> Result<()> {
    let mut db = crate::company::connect(root, company, owner, false)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if gents_local_mcp::service::inference_allowance::approved_intake(&tx, owner, run)?.is_none() {
        return Ok(());
    }
    let counts = verify_history(&tx, company, run, events)?;
    for (index, table) in ["coordination_turns", "coordination_reviews"]
        .into_iter()
        .enumerate()
    {
        if table_exists(&tx, table)? {
            // Table names are fixed host constants, never packet input.
            let rows: i64 = tx.query_row(
                &format!("SELECT COUNT(*) FROM {table} WHERE run_id=?1"),
                [run.to_string()],
                |r| r.get(0),
            )?;
            ensure!(usize::try_from(rows)? <= counts[index], "{LEGACY}");
        }
    }
    Ok(())
}

pub fn reserve(
    root: &Path,
    company: &str,
    owner: &str,
    run: Uuid,
    call: Uuid,
    actor: (&str, &str),
) -> Result<Option<Value>> {
    // Native task/vision callers have their own dispatch journals. Preserve
    // their existing API; company observers additionally bind run events.
    reserve_recorded(root, company, owner, run, call, actor, &[])
}

fn reserve_recorded(
    root: &Path,
    company: &str,
    owner: &str,
    run: Uuid,
    call: Uuid,
    actor: (&str, &str),
    events: &[crate::Event],
) -> Result<Option<Value>> {
    let mut db = crate::company::connect(root, company, owner, false)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let result =
        gents_local_mcp::service::inference_allowance::reserve_in(&tx, owner, run, call, actor)?;
    if result.is_some() {
        verify_history(&tx, company, run, events)?;
    }
    tx.commit()?;
    Ok(result)
}

/// Shared company dispatch boundary. Reserve before provider preparation or a
/// call-start event; failure after commitment cannot refund the attempt.
pub async fn admit(
    app: &crate::App,
    root: &Path,
    run: Uuid,
    call: Uuid,
    actor: (&str, &str),
    location: (&str, Option<String>),
    cancel: &AtomicBool,
) -> Result<()> {
    ensure!(!cancel.load(Ordering::Relaxed), "cancelled before call");
    let (tenant, events) = {
        let runs = app.runs.lock().await;
        let state = runs.get(&run).context("budgeted run missing")?;
        (
            state
                .company_id
                .as_ref()
                .map(|company| (company.clone(), state.owner.clone())),
            state
                .events
                .iter()
                .filter(|e| reasoning_started(e))
                .cloned()
                .collect::<Vec<_>>(),
        )
    };
    let Some((company, owner)) = tenant else {
        return Ok(());
    };
    let result = reserve_recorded(root, &company, &owner, run, call, actor, &events);
    let (kind, message) = match &result {
        Ok(Some(reservation)) => ("inference_attempt_reserved", reservation.to_string()),
        Ok(None) => return Ok(()),
        Err(error) => {
            if let Some(exhausted) = error.downcast_ref::<Exhausted>() {
                let mut runs = app.runs.lock().await;
                runs.get_mut(&run)
                    .context("budgeted run missing")?
                    .inference_budget_stop = Some(exhausted.clone());
                // Stop every branch sharing this run's token. Typed state
                // distinguishes budget exhaustion from operator cancellation.
                cancel.store(true, Ordering::Relaxed);
            }
            ("inference_budget_denied", error.to_string())
        }
    };
    crate::record(
        app,
        run,
        crate::Event {
            company_id: None,
            run_id: Some(run),
            seq: 0,
            timestamp_ms: 0,
            call_id: Some(call),
            agent: actor.0.into(),
            role: actor.1.into(),
            room: location.0.into(),
            kind: kind.into(),
            message,
            model: location.1,
            reply: None,
        },
    )
    .await?;
    result.map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    struct HistoryFixture {
        root: std::path::PathBuf,
        run: Uuid,
    }
    impl HistoryFixture {
        fn new(maximum: Option<u64>) -> Self {
            let root =
                std::env::temp_dir().join(format!("gents-budget-history-{}", Uuid::new_v4()));
            std::fs::create_dir(&root).unwrap();
            let run = Uuid::new_v4();
            crate::company::operation(
                &root,
                "fixture",
                "owner",
                &json!({"op":"register","name":"Synthetic attempt history"}),
            )
            .unwrap();
            let mut intake = json!({"idea":"Synthetic historical dispatch accounting","acceptance":"Keep consumed attempts","exclusions":"Actual inference","timeline":"Fixture","company_signer":"Owner","provider_signer":"Fixture","budget_usd":0});
            if let Some(maximum) = maximum {
                intake["max_model_calls"] = json!(maximum);
            }
            let frozen = crate::company::operation(
                &root,
                "fixture",
                "owner",
                &json!({"op":"intake","run_id":run,"intake":intake}),
            )
            .unwrap();
            crate::company::operation(
                &root,
                "fixture",
                "owner",
                &json!({"op":"approve","run_id":run,"digest":frozen["jobs"][0]["digest"]}),
            )
            .unwrap();
            Self { root, run }
        }
        fn event(&self, call: Uuid, actor: &str, phase: &str) -> crate::Event {
            serde_json::from_value(json!({"company_id":"fixture","run_id":self.run,"seq":0,"timestamp_ms":crate::now_ms(),"call_id":call,"agent":actor,"role":phase,"room":"planning","kind":"call_started","message":"Explicitly simulated host dispatch intent, no native execution","model":null,"reply":null})).unwrap()
        }
        fn db(&self) -> Connection {
            crate::company::connect(&self.root, "fixture", "owner", false).unwrap()
        }
    }
    impl Drop for HistoryFixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn legacy_attempts_fail_closed_while_recorded_attempts_share_the_ceiling() {
        let f = HistoryFixture::new(Some(3));
        let worker = Uuid::new_v4();
        let mut events = vec![f.event(worker, "Worker", "coordination")];
        assert!(check_resume(&f.root, "fixture", "owner", f.run, &events)
            .unwrap_err()
            .to_string()
            .contains("requires reconciliation"));
        assert!(reserve_recorded(
            &f.root,
            "fixture",
            "owner",
            f.run,
            Uuid::new_v4(),
            ("Reviewer", "reasoning_acceptance"),
            &events
        )
        .unwrap_err()
        .to_string()
        .contains("requires reconciliation"));
        assert!(!table_exists(&f.db(), "inference_attempt_reservations").unwrap());
        // Simulate an originally committed attempt, not migration/backfill.
        reserve(
            &f.root,
            "fixture",
            "owner",
            f.run,
            worker,
            ("Worker", "coordination"),
        )
        .unwrap();
        assert!(check_resume(&f.root, "fixture", "owner", f.run, &events).is_ok());
        let reviewer = Uuid::new_v4();
        reserve_recorded(
            &f.root,
            "fixture",
            "owner",
            f.run,
            reviewer,
            ("Reviewer", "reasoning_acceptance"),
            &events,
        )
        .unwrap();
        events.push(f.event(reviewer, "Reviewer", "reasoning_acceptance"));
        assert!(check_resume(&f.root, "fixture", "owner", f.run, &events).is_ok());
        reserve(
            &f.root,
            "fixture",
            "owner",
            f.run,
            Uuid::new_v4(),
            ("Native actor", "native_task"),
        )
        .unwrap();
        // A fresh connection/restart and different model cannot renew usage.
        let error = reserve_recorded(
            &f.root,
            "fixture",
            "owner",
            f.run,
            Uuid::new_v4(),
            ("Other model", "coordination"),
            &events,
        )
        .unwrap_err();
        let exhausted = error.downcast_ref::<Exhausted>().unwrap();
        assert_eq!((exhausted.used, exhausted.maximum), (3, 3));
        assert_eq!(
            f.db()
                .query_row(
                    "SELECT COUNT(*) FROM inference_attempt_reservations",
                    [],
                    |r| r.get::<_, i64>(0)
                )
                .unwrap(),
            3
        );
        assert!(reserve(
            &f.root,
            "fixture",
            "owner",
            f.run,
            worker,
            ("Worker", "coordination")
        )
        .is_err());
        assert!(check_resume(&f.root, "fixture", "another-owner", f.run, &events).is_err());
        let mut forged = events.clone();
        forged[0].run_id = Some(Uuid::new_v4());
        assert!(check_resume(&f.root, "fixture", "owner", f.run, &forged).is_err());
        forged = events.clone();
        forged[0].company_id = Some("another-company".into());
        assert!(check_resume(&f.root, "fixture", "owner", f.run, &forged).is_err());
        forged = events.clone();
        forged[0].agent = "Another worker".into();
        assert!(check_resume(&f.root, "fixture", "owner", f.run, &forged).is_err());
        forged = events.clone();
        forged[0].role = "reasoning_acceptance".into();
        assert!(check_resume(&f.root, "fixture", "owner", f.run, &forged).is_err());
        forged = events.clone();
        forged[0].call_id = None;
        assert!(check_resume(&f.root, "fixture", "owner", f.run, &forged).is_err());
        forged = events.clone();
        forged[0].timestamp_ms = 0;
        assert!(check_resume(&f.root, "fixture", "owner", f.run, &forged).is_err());
        events.push(events[0].clone());
        assert!(check_resume(&f.root, "fixture", "owner", f.run, &events).is_err());
    }

    #[test]
    fn uncertain_or_completed_reasoning_rows_without_dispatch_history_cannot_resume() {
        let f = HistoryFixture::new(Some(8));
        drop(
            crate::coordination::journal::SqliteJournal::open(&f.root, "fixture", "owner", f.run)
                .unwrap(),
        );
        let db = f.db();
        // Deliberately incomplete legacy journals. None is native evidence.
        db.execute("INSERT INTO coordination_turns(run_id,ordinal,turn,packet_sha256,state) VALUES(?1,0,'{}','synthetic','pending')",[f.run.to_string()]).unwrap();
        assert!(check_resume(&f.root, "fixture", "owner", f.run, &[]).is_err());
        db.execute("UPDATE coordination_turns SET state='completed'", [])
            .unwrap();
        assert!(check_resume(&f.root, "fixture", "owner", f.run, &[]).is_err());
        db.execute(
            "UPDATE coordination_turns SET run_id=?1",
            [Uuid::new_v4().to_string()],
        )
        .unwrap();
        assert!(check_resume(&f.root, "fixture", "owner", f.run, &[]).is_ok());
        db.execute("INSERT INTO coordination_reviews(run_id,state,snapshot,snapshot_sha256) VALUES(?1,'pending','{}','synthetic')",[f.run.to_string()]).unwrap();
        assert!(check_resume(&f.root, "fixture", "owner", f.run, &[]).is_err());
        assert!(!table_exists(&db, "inference_attempt_reservations").unwrap());
    }

    #[test]
    fn absent_explicit_allowance_keeps_the_legacy_unbudgeted_contract() {
        let f = HistoryFixture::new(None);
        let events = [f.event(Uuid::new_v4(), "Worker", "coordination")];
        assert!(reserve_recorded(
            &f.root,
            "fixture",
            "owner",
            f.run,
            Uuid::new_v4(),
            ("Reviewer", "reasoning_acceptance"),
            &events
        )
        .unwrap()
        .is_none());
        assert!(check_resume(&f.root, "fixture", "owner", f.run, &events).is_ok());
        assert!(!table_exists(&f.db(), "inference_attempt_reservations").unwrap());
    }
    #[test]
    fn malformed_or_model_created_limits_cannot_silently_become_unlimited() {
        assert!(validate(&json!({})).is_ok());
        for v in [
            json!(null),
            json!(true),
            json!(0),
            json!(-1),
            json!(1.5),
            json!("16"),
            json!(1025),
        ] {
            assert!(validate(&json!({"max_model_calls":v})).is_err());
        }
        assert_eq!(
            gents_local_mcp::service::inference_allowance::limit(&json!({"max_model_calls":16}))
                .unwrap(),
            Some(16)
        );
    }
    #[test]
    fn concurrent_attempts_and_restarts_share_the_frozen_ceiling() {
        let root = std::env::temp_dir().join(format!("gents-inference-budget-{}", Uuid::new_v4()));
        std::fs::create_dir(&root).unwrap();
        let run = Uuid::new_v4();
        crate::company::operation(
            &root,
            "budget-test",
            "owner",
            &json!({"op":"register","name":"Budget test"}),
        )
        .unwrap();
        let frozen=crate::company::operation(&root,"budget-test","owner",&json!({"op":"intake","run_id":run,"intake":{"idea":"Synthetic reservation fixture","acceptance":"Two attempts maximum","exclusions":"External calls","timeline":"Test","company_signer":"Owner","provider_signer":"Local","budget_usd":0,"max_model_calls":2}})).unwrap();
        let digest = &frozen["jobs"][0]["digest"];
        assert!(reserve(
            &root,
            "budget-test",
            "owner",
            run,
            Uuid::new_v4(),
            ("Worker", "worker")
        )
        .is_err());
        crate::company::operation(
            &root,
            "budget-test",
            "owner",
            &json!({"op":"approve","run_id":run,"digest":digest}),
        )
        .unwrap();
        let threads: Vec<_> = (0..8)
            .map(|_| {
                let root = root.clone();
                std::thread::spawn(move || {
                    reserve(
                        &root,
                        "budget-test",
                        "owner",
                        run,
                        Uuid::new_v4(),
                        ("Worker", "worker"),
                    )
                    .is_ok()
                })
            })
            .collect();
        assert_eq!(
            threads
                .into_iter()
                .map(|thread| thread.join().unwrap())
                .filter(|accepted| *accepted)
                .count(),
            2
        );
        let exhausted = reserve(
            &root,
            "budget-test",
            "owner",
            run,
            Uuid::new_v4(),
            ("Other model", "judge"),
        )
        .unwrap_err();
        let stop = exhausted.downcast_ref::<Exhausted>().unwrap();
        assert_eq!((stop.used, stop.maximum), (2, 2));
        assert!(reserve(
            &root,
            "budget-test",
            "other-owner",
            run,
            Uuid::new_v4(),
            ("Worker", "worker")
        )
        .is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
}
