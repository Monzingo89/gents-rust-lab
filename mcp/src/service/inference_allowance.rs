//! Owner-approved model-attempt ledger, shared by harness and native tools.
use anyhow::{ensure, Context, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::Value;
use uuid::Uuid;
/// A verified owner allowance was consumed. Unlike preparation/provider errors,
/// retrying cannot resolve this condition, and reservations are never refunded.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Exhausted {
    pub used: u64,
    pub maximum: u64,
}
impl std::fmt::Display for Exhausted {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter,"Owner-frozen model-call budget exhausted ({}/{}); no provider was called. Preserve the run and inspect its evidence before any new task.",self.used,self.maximum)
    }
}
impl std::error::Error for Exhausted {}

pub fn limit(intake: &Value) -> Result<Option<u64>> {
    intake
        .get("max_model_calls")
        .map(|value| {
            value
                .as_u64()
                .filter(|n| (1..=1024).contains(n))
                .context("max_model_calls must be an owner-frozen integer in 1..1024")
        })
        .transpose()
}
pub fn validate(intake: &Value) -> Result<()> {
    limit(intake).map(|_| ())
}

/// Verify the immutable owner intake without reserving another attempt.
pub fn approved_intake(tx: &Connection, owner: &str, run: Uuid) -> Result<Option<Value>> {
    let frozen: Option<(String, String, Option<String>)> = tx
        .query_row(
            "SELECT intake,digest,approval FROM jobs WHERE run_id=?1",
            [run.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    // Pre-intake CEO conversations have no frozen job allowance. This function
    // cannot create one or turn its absence into task-execution permission.
    let Some((encoded, digest, approval)) = frozen else {
        return Ok(None);
    };
    let intake: Value = serde_json::from_str(&encoded)?;
    let Some(_) = limit(&intake)? else {
        return Ok(None);
    };
    verify_approval(
        &encoded,
        &digest,
        &approval.context("Budgeted inference requires approved intake")?,
        owner,
    )?;
    Ok(Some(intake))
}

/// Shared immutable intake binding; call ceilings and job/tool admission remain
/// the caller's responsibility, including legacy unbudgeted approved jobs.
pub fn verify_approval(encoded: &str, digest: &str, approval: &str, owner: &str) -> Result<()> {
    let approved: Value = serde_json::from_str(approval)?;
    ensure!(
        crate::digest(encoded.as_bytes()) == digest
            && approved["owner"] == owner
            && approved["sha256"] == digest
            && approved["type"] == "local_operator_approval",
        "Model-call allowance is not owner-approved"
    );
    Ok(())
}

/// The caller owns an immediate transaction and commits it with dispatch intent.
/// A later preparation/provider failure must never refund a committed attempt.
pub fn reserve_in(
    tx: &Connection,
    owner: &str,
    run: Uuid,
    call: Uuid,
    actor: (&str, &str),
) -> Result<Option<Value>> {
    let Some(intake) = approved_intake(tx, owner, run)? else {
        return Ok(None);
    };
    let maximum = limit(&intake)?.context("approved model allowance missing")?;
    tx.execute_batch("CREATE TABLE IF NOT EXISTS inference_attempt_reservations(run_id TEXT NOT NULL,call_id TEXT NOT NULL,actor TEXT NOT NULL,phase TEXT NOT NULL,created INTEGER NOT NULL,PRIMARY KEY(run_id,call_id));")?;
    let prior: Option<i64> = tx
        .query_row(
            "SELECT 1 FROM inference_attempt_reservations WHERE run_id=?1 AND call_id=?2",
            params![run.to_string(), call.to_string()],
            |row| row.get(0),
        )
        .optional()?;
    ensure!(
        prior.is_none(),
        "Inference attempt was already reserved; inspect before retrying"
    );
    let used: i64 = tx.query_row(
        "SELECT COUNT(*) FROM inference_attempt_reservations WHERE run_id=?1",
        [run.to_string()],
        |row| row.get(0),
    )?;
    if used as u64 >= maximum {
        return Err(Exhausted {
            used: used as u64,
            maximum,
        }
        .into());
    }
    tx.execute(
        "INSERT INTO inference_attempt_reservations VALUES(?1,?2,?3,?4,?5)",
        params![
            run.to_string(),
            call.to_string(),
            actor.0,
            actor.1,
            crate::now_ms() as i64
        ],
    )?;
    Ok(Some(
        serde_json::json!({"reserved_attempt":used+1,"maximum":maximum,
        "call_id":call,"scope":"Owner-frozen run-wide reservation, including failed preparation and uncertain attempts. Not actual token usage, permission, provider execution or task acceptance."}),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::service::detached::{Description, DetachedCall};
    use serde_json::json;

    #[test]
    fn failed_detached_execution_does_not_refund_its_committed_parent_allowance() {
        let f = crate::test_support::Fixture::new();
        let encoded = json!({"max_model_calls":1}).to_string();
        let digest = crate::digest(encoded.as_bytes());
        let mut db = f.db();
        db.execute(
            "UPDATE jobs SET intake=?1,digest=?2,approval=?3",
            params![
                encoded,
                digest,
                json!({"owner":f.scope.owner,"sha256":digest,"type":"local_operator_approval"})
                    .to_string()
            ],
        )
        .unwrap();
        let registry = crate::Registry::new();
        let call = Uuid::new_v4();
        let result = DetachedCall::new(
            &registry,
            &f.authority,
            &f.scope,
            "integer_arithmetic",
            json!({"calculations":[{"id":"one","values":[1],"subtract":0}]}),
            Description {
                domain: "BUDGET FIXTURE",
                effect: "simulated failed operation, no provider",
                failure_reason: "fixture_failed",
            },
        )
        .execute(
            |context, _| {
                reserve_in(
                    context.db,
                    &f.scope.owner,
                    f.scope.run,
                    call,
                    (&f.scope.actor, "fixture"),
                )
            },
            |_| -> Result<()> { anyhow::bail!("simulated provider preparation failure") },
            |_, _, _, _| Ok(json!({})),
        );
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("simulated provider"));
        assert_eq!(
            db.query_row(
                "SELECT COUNT(*) FROM inference_attempt_reservations",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
            1
        );
        let tx = db
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
            .unwrap();
        assert!(reserve_in(
            &tx,
            &f.scope.owner,
            f.scope.run,
            call,
            (&f.scope.actor, "fixture")
        )
        .unwrap_err()
        .to_string()
        .contains("already reserved"));
        let exhausted = reserve_in(
            &tx,
            &f.scope.owner,
            f.scope.run,
            Uuid::new_v4(),
            (&f.scope.actor, "other model"),
        )
        .unwrap_err();
        assert_eq!(exhausted.downcast_ref::<Exhausted>().unwrap().maximum, 1);
        tx.rollback().unwrap();
        db.execute(
            "UPDATE jobs SET intake=?1",
            [json!({"max_model_calls":2}).to_string()],
        )
        .unwrap();
        assert!(approved_intake(&db, &f.scope.owner, f.scope.run)
            .unwrap_err()
            .to_string()
            .contains("not owner-approved"));
    }
}
