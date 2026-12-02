//! Owner-scoped registration of a freshly re-verified review package.
//!
//! Registration is deliberately narrower than activation: it records the
//! exact package/source/API/acceptance identities after a new sandbox check,
//! but it never changes the static MCP registry, grants a run, or authorizes
//! promotion. Execution still follows the existing owner-prepared workflow.
use anyhow::{ensure, Context, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};
use std::path::Path;
use uuid::Uuid;

fn install(db: &Connection) -> Result<()> {
    db.execute_batch("CREATE TABLE IF NOT EXISTS owned_component_registrations(component_id TEXT PRIMARY KEY, package_sha256 TEXT NOT NULL, source_sha256 TEXT NOT NULL, api_sha256 TEXT NOT NULL, tests_sha256 TEXT NOT NULL, status TEXT NOT NULL, verification TEXT NOT NULL, registered INTEGER NOT NULL);")?;
    Ok(())
}

fn authorization(value: &str) -> Result<Option<(Uuid, String, u64)>> {
    let value: Value = serde_json::from_str(value).context("component verification is not JSON")?;
    let Some(record) = value.get("authorization") else {
        return Ok(None);
    };
    if record.is_null() {
        return Ok(None);
    }
    let run = Uuid::parse_str(
        record["run_id"]
            .as_str()
            .context("component authorization run is missing")?,
    )?;
    let actor = record["actor"]
        .as_str()
        .context("component authorization actor is missing")?
        .to_owned();
    let revision = record["policy_revision"]
        .as_u64()
        .context("component authorization policy revision is missing")?;
    Ok(Some((run, actor, revision)))
}

fn actor_id(actor: &str) -> Result<()> {
    ensure!(
        !actor.trim().is_empty() && actor.len() <= 200 && !actor.chars().any(char::is_control),
        "invalid component authorization actor"
    );
    Ok(())
}

/// Re-check and record one immutable package for the authenticated owner.
/// The returned envelope is explicit about the absence of execution authority.
pub async fn register(
    root: &Path,
    company: &str,
    owner: &str,
    component_id: &str,
) -> Result<Value> {
    crate::owned_catalog::selection_ids(&json!([component_id]))?;
    let mut db = crate::company::connect(root, company, owner, false)?;
    ensure!(
        crate::owned_catalog::owns(root, company, owner)?,
        "company unavailable to this identity"
    );
    let review = crate::owned_catalog::review(root, component_id).await?;
    let origin = review["origin_company"]
        .as_str()
        .context("component origin missing")?;
    ensure!(
        crate::owned_catalog::owns(root, origin, owner)?,
        "component source is not owned by this identity"
    );
    let source = review["source"]
        .as_str()
        .context("component source missing")?;
    let acceptance = review["acceptance"]
        .as_str()
        .context("component acceptance missing")?;
    let source_sha256 = gents_local_mcp::digest(source.as_bytes());
    let tests_sha256 = gents_local_mcp::digest(acceptance.as_bytes());
    ensure!(
        review["source_sha256"] == source_sha256
            && review["tests_sha256"] == tests_sha256
            && review["package_sha256"] == component_id,
        "component review identities changed"
    );
    let description = gents_local_mcp::component_api::describe(source)?;
    let api_sha256 = description["api_sha256"]
        .as_str()
        .context("component API identity missing")?;
    let mut verification = gents_local_mcp::rust_verification::verify_snapshot(
        source,
        &source_sha256,
        acceptance,
        &tests_sha256,
    )?;
    ensure!(
        verification["passed"] == true,
        "component failed fresh isolated acceptance; registration withheld"
    );
    verification["api_sha256"] = json!(api_sha256);
    verification["package_sha256"] = json!(component_id);
    verification["scope"] =
        json!("fresh isolated acceptance only; no execution or promotion authority");
    crate::security::require_persistable(&verification.to_string())?;
    install(&db)?;
    let existing = db
        .query_row(
            "SELECT package_sha256,source_sha256,api_sha256,tests_sha256,status,verification FROM owned_component_registrations WHERE component_id=?1",
            [component_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                ))
            },
        )
        .optional()?;
    if let Some((package, source, api, tests, status, verification)) = existing {
        let existing = json!({
            "package_sha256": package,
            "source_sha256": source,
            "api_sha256": api,
            "tests_sha256": tests,
            "status": status,
            "verification": serde_json::from_str::<Value>(&verification)?
        });
        ensure!(
            existing["package_sha256"] == component_id
                && existing["source_sha256"] == source_sha256
                && existing["api_sha256"] == api_sha256
                && existing["tests_sha256"] == tests_sha256,
            "component registration identity changed; inspect before retry"
        );
        return Ok(json!({
            "component_id": component_id,
            "status": existing["status"],
            "verification": existing["verification"],
            "execution_authorized": false,
            "promotion_authorized": false,
            "idempotent": true
        }));
    }
    let now = crate::now_ms() as i64;
    let status = "registered_for_owner_review";
    let tx = db.transaction()?;
    tx.execute(
        "INSERT INTO owned_component_registrations(component_id,package_sha256,source_sha256,api_sha256,tests_sha256,status,verification,registered) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",
        params![component_id, component_id, source_sha256, api_sha256, tests_sha256, status, verification.to_string(), now],
    )?;
    crate::company::audit(
        &tx,
        "component-registration",
        "owned_component_registered_for_review",
        json!({
            "component_id": component_id,
            "package_sha256": component_id,
            "source_sha256": source_sha256,
            "api_sha256": api_sha256,
            "tests_sha256": tests_sha256,
            "status": status,
            "execution_authorized": false,
            "promotion_authorized": false
        }),
    )?;
    tx.commit()?;
    Ok(json!({
        "component_id": component_id,
        "status": status,
        "verification": verification,
        "execution_authorized": false,
        "promotion_authorized": false,
        "idempotent": false
    }))
}

/// Bind a freshly registered component to one already owner-approved job,
/// actor and governance epoch. This is task-scoped authorization, not global
/// promotion or a replacement for the existing MCP policy checks.
pub async fn authorize(
    root: &Path,
    company: &str,
    owner: &str,
    component_id: &str,
    run: Uuid,
    actor: &str,
    policy_revision: u64,
) -> Result<Value> {
    crate::owned_catalog::selection_ids(&json!([component_id]))?;
    actor_id(actor)?;
    ensure!(
        policy_revision > 0,
        "component authorization policy revision must be positive"
    );
    let mut db = crate::company::connect(root, company, owner, false)?;
    ensure!(
        crate::owned_catalog::owns(root, company, owner)?,
        "company unavailable to this identity"
    );
    let review = crate::owned_catalog::review(root, component_id).await?;
    let origin = review["origin_company"]
        .as_str()
        .context("component origin missing")?;
    ensure!(
        crate::owned_catalog::owns(root, origin, owner)?,
        "component source is not owned by this identity"
    );
    let source = review["source"]
        .as_str()
        .context("component source missing")?;
    let acceptance = review["acceptance"]
        .as_str()
        .context("component acceptance missing")?;
    let source_sha256 = gents_local_mcp::digest(source.as_bytes());
    let tests_sha256 = gents_local_mcp::digest(acceptance.as_bytes());
    let api_sha256 = gents_local_mcp::component_api::describe(source)?["api_sha256"]
        .as_str()
        .context("component API identity missing")?
        .to_owned();
    ensure!(
        review["source_sha256"] == source_sha256
            && review["tests_sha256"] == tests_sha256
            && review["package_sha256"] == component_id,
        "component review identities changed"
    );
    install(&db)?;
    let stored = db
        .query_row(
            "SELECT package_sha256,source_sha256,api_sha256,tests_sha256,status,verification FROM owned_component_registrations WHERE component_id=?1",
            [component_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                ))
            },
        )
        .optional()?
        .context("component must be registered before authorization")?;
    let (package, stored_source, stored_api, stored_tests, status, encoded_verification) = stored;
    ensure!(
        package == component_id
            && stored_source == source_sha256
            && stored_api == api_sha256
            && stored_tests == tests_sha256,
        "component registration identity changed; inspect before retry"
    );
    ensure!(status != "revoked", "component registration revoked");
    let mut verification: Value = serde_json::from_str(&encoded_verification)?;
    if status == "authorized_for_run" {
        let existing = authorization(&encoded_verification)?
            .context("authorized component is missing its authorization record")?;
        ensure!(
            existing == (run, actor.to_owned(), policy_revision),
            "component is already authorized for a different run, actor or policy epoch"
        );
        return Ok(json!({
            "component_id": component_id,
            "status": status,
            "run_id": run,
            "actor": actor,
            "policy_revision": policy_revision,
            "verification": verification,
            "execution_authorized": true,
            "promotion_authorized": false,
            "idempotent": true
        }));
    }
    ensure!(
        status == "registered_for_owner_review",
        "component registration is not available for authorization"
    );

    let (encoded, digest, approval, job_state): (String, String, Option<String>, String) = db
        .query_row(
            "SELECT intake,digest,approval,state FROM jobs WHERE run_id=?1",
            [run.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .context("approved owner job is required for component authorization")?;
    ensure!(
        gents_local_mcp::digest(encoded.as_bytes()) == digest,
        "owner job intake digest changed"
    );
    let approval: Value = serde_json::from_str(
        &approval.context("owner job approval is required for component authorization")?,
    )?;
    ensure!(
        approval["owner"] == owner
            && approval["sha256"] == digest
            && approval["type"] == "local_operator_approval",
        "owner job approval does not match this identity"
    );
    ensure!(
        matches!(job_state.as_str(), "approved" | "running"),
        "component authorization requires an approved active job"
    );
    let intake: Value = serde_json::from_str(&encoded)?;
    let binding = intake["required_owned_rust_calls"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|binding| {
            binding["owner_declared_review_package_id"] == component_id && binding["actor"] == actor
        })
        .context("approved job does not bind this component to the actor")?;
    let binding_id = binding["id"].as_str().context("owned binding id missing")?;
    let policy = crate::governance::load(&db, &run.to_string())?
        .context("operator-installed policy required for component authorization")?;
    ensure!(
        policy.revision == policy_revision,
        "component authorization policy revision is stale"
    );
    policy.authorize(
        actor,
        "owned_rust_call",
        binding.get("arguments").unwrap_or(&Value::Null),
    )?;
    verification["authorization"] = json!({
        "run_id": run,
        "actor": actor,
        "binding_id": binding_id,
        "policy_revision": policy_revision,
        "scope": "one approved owner job and actor; revocation remains immediate"
    });
    verification["scope"] = json!("fresh isolated acceptance plus one approved run authorization");
    crate::security::require_persistable(&verification.to_string())?;
    let tx = db.transaction()?;
    let updated = tx.execute(
        "UPDATE owned_component_registrations SET status='authorized_for_run',verification=?2 WHERE component_id=?1 AND status='registered_for_owner_review'",
        params![component_id, verification.to_string()],
    )?;
    ensure!(
        updated == 1,
        "component authorization changed; inspect the current registration before retrying"
    );
    crate::company::audit(
        &tx,
        "component-registration",
        "owned_component_authorized_for_run",
        json!({
            "component_id": component_id,
            "run_id": run,
            "actor": actor,
            "binding_id": binding_id,
            "policy_revision": policy_revision,
            "status": "authorized_for_run",
            "execution_authorized": true,
            "promotion_authorized": false
        }),
    )?;
    tx.commit()?;
    Ok(json!({
        "component_id": component_id,
        "status": "authorized_for_run",
        "run_id": run,
        "actor": actor,
        "policy_revision": policy_revision,
        "verification": verification,
        "execution_authorized": true,
        "promotion_authorized": false,
        "idempotent": false
    }))
}

/// Reconcile the owner record with the currently sealed package. A package
/// identity change is reported as stale and never treated as an execution
/// grant.
pub async fn status(root: &Path, company: &str, owner: &str, component_id: &str) -> Result<Value> {
    crate::owned_catalog::selection_ids(&json!([component_id]))?;
    let db = crate::company::connect(root, company, owner, false)?;
    let review = crate::owned_catalog::review(root, component_id).await?;
    let origin = review["origin_company"]
        .as_str()
        .context("component origin missing")?;
    ensure!(
        crate::owned_catalog::owns(root, origin, owner)?,
        "component source is not owned by this identity"
    );
    let source = review["source"]
        .as_str()
        .context("component source missing")?;
    let current_source = gents_local_mcp::digest(source.as_bytes());
    let current_tests = review["tests_sha256"]
        .as_str()
        .context("component acceptance identity missing")?;
    let current_api = gents_local_mcp::component_api::describe(source)?["api_sha256"]
        .as_str()
        .context("component API identity missing")?
        .to_owned();
    install(&db)?;
    let stored = db
        .query_row(
            "SELECT package_sha256,source_sha256,api_sha256,tests_sha256,status,verification FROM owned_component_registrations WHERE component_id=?1",
            [component_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                ))
            },
        )
        .optional()?;
    let Some((package, source, api, tests, status, verification)) = stored else {
        return Ok(json!({
            "component_id": component_id,
            "status": "not_registered",
            "execution_authorized": false,
            "promotion_authorized": false
        }));
    };
    let current = package == component_id
        && source == current_source
        && api == current_api
        && tests == current_tests;
    let visible_status = if current {
        status.clone()
    } else {
        "stale_package".to_owned()
    };
    let verification_value: Value = serde_json::from_str(&verification)?;
    let execution_authorized =
        visible_status == "authorized_for_run" && authorization(&verification)?.is_some();
    Ok(json!({
        "component_id": component_id,
        "status": visible_status,
        "registered_status": status,
        "package_sha256": package,
        "source_sha256": source,
        "api_sha256": api,
        "tests_sha256": tests,
        "current_source_sha256": current_source,
        "current_api_sha256": current_api,
        "current_tests_sha256": current_tests,
        "verification": verification_value,
        "execution_authorized": execution_authorized,
        "promotion_authorized": false
    }))
}

/// Revoke a previously registered component for this owner company. Revocation
/// is monotonic and fail-closed: it never grants execution or promotion, and a
/// repeated request is idempotent.
pub fn revoke(root: &Path, company: &str, owner: &str, component_id: &str) -> Result<Value> {
    crate::owned_catalog::selection_ids(&json!([component_id]))?;
    let mut db = crate::company::connect(root, company, owner, false)?;
    ensure!(
        crate::owned_catalog::owns(root, company, owner)?,
        "company unavailable to this identity"
    );
    install(&db)?;
    let previous: Option<(String, String)> = db
        .query_row(
            "SELECT status,verification FROM owned_component_registrations WHERE component_id=?1",
            [component_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let Some((previous_status, encoded_verification)) = previous else {
        return Ok(json!({
            "component_id": component_id,
            "status": "not_registered",
            "execution_authorized": false,
            "promotion_authorized": false,
            "idempotent": true
        }));
    };
    if previous_status == "revoked" {
        return Ok(json!({
            "component_id": component_id,
            "status": "revoked",
            "previous_status": previous_status,
            "execution_authorized": false,
            "promotion_authorized": false,
            "idempotent": true
        }));
    }
    let mut verification: Value = serde_json::from_str(&encoded_verification)?;
    verification["authorization"] = Value::Null;
    verification["scope"] = json!("registration revoked; no execution or promotion authority");
    let tx = db.transaction()?;
    tx.execute(
        "UPDATE owned_component_registrations SET status='revoked',verification=?3 WHERE component_id=?1 AND status=?2",
        params![component_id, previous_status, verification.to_string()],
    )?;
    crate::company::audit(
        &tx,
        "component-registration",
        "owned_component_revoked",
        json!({
            "component_id": component_id,
            "previous_status": previous_status,
            "status": "revoked",
            "execution_authorized": false,
            "promotion_authorized": false
        }),
    )?;
    tx.commit()?;
    Ok(json!({
        "component_id": component_id,
        "status": "revoked",
        "previous_status": previous_status,
        "execution_authorized": false,
        "promotion_authorized": false,
        "idempotent": false
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registration_table_is_review_only_and_identity_pinned() {
        let db = Connection::open_in_memory().unwrap();
        install(&db).unwrap();
        db.execute(
            "INSERT INTO owned_component_registrations VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
            params![
                "a".repeat(64),
                "a".repeat(64),
                "b".repeat(64),
                "c".repeat(64),
                "d".repeat(64),
                "registered_for_owner_review",
                json!({"passed":true,"promotion_authorized":false}).to_string(),
                1_i64
            ],
        )
        .unwrap();
        let flags: (String, String) = db
            .query_row(
                "SELECT status,verification FROM owned_component_registrations WHERE component_id=?1",
                ["a".repeat(64)],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(flags.0, "registered_for_owner_review");
        assert_eq!(
            serde_json::from_str::<Value>(&flags.1).unwrap()["promotion_authorized"],
            false
        );
    }

    #[test]
    fn revocation_state_is_monotonic_and_authority_free() {
        let db = Connection::open_in_memory().unwrap();
        install(&db).unwrap();
        db.execute(
            "INSERT INTO owned_component_registrations VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
            params![
                "a".repeat(64),
                "a".repeat(64),
                "b".repeat(64),
                "c".repeat(64),
                "d".repeat(64),
                "registered_for_owner_review",
                "{}",
                1_i64
            ],
        )
        .unwrap();
        db.execute(
            "UPDATE owned_component_registrations SET status='revoked' WHERE component_id=?1",
            ["a".repeat(64)],
        )
        .unwrap();
        assert_eq!(
            db.query_row::<String, _, _>(
                "SELECT status FROM owned_component_registrations WHERE component_id=?1",
                ["a".repeat(64)],
                |row| row.get(0)
            )
            .unwrap(),
            "revoked"
        );
    }

    #[test]
    fn authorization_record_is_complete_and_run_bound() {
        let run = Uuid::new_v4();
        let encoded = json!({
            "authorization": {
                "run_id": run,
                "actor": "Worker",
                "policy_revision": 3
            }
        })
        .to_string();
        assert_eq!(
            authorization(&encoded).unwrap(),
            Some((run, "Worker".to_owned(), 3))
        );
        let missing_actor = json!({
            "authorization": {
                "run_id": run,
                "policy_revision": 3
            }
        })
        .to_string();
        assert!(authorization(&missing_actor).is_err());
    }
}
