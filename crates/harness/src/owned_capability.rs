//! Host-controlled capability acquisition for an existing CEO planning task.
//!
//! This is deliberately a small orchestration service rather than a generic
//! dependency-injection container. It joins the already separated custody,
//! registration and CEO planning boundaries while keeping execution and
//! promotion authority on the existing approval path.
use anyhow::{ensure, Context, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};
use std::path::Path;
use uuid::Uuid;

#[derive(Clone, Debug)]
struct Request {
    report_directory: String,
    owned_argument_data: Option<Value>,
}

#[derive(Clone, Debug)]
struct Fork {
    parent: Uuid,
    child: Uuid,
    report_directory: String,
    component_id: String,
    argument_data_sha256: String,
    state: String,
    envelope: Value,
}

fn valid_data_key(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 40
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

fn parse_request(input: &Value) -> Result<Request> {
    let object = input
        .as_object()
        .context("capability acquisition requires a JSON object")?;
    ensure!(
        (1..=2).contains(&object.len())
            && object.contains_key("report_directory")
            && object
                .keys()
                .all(|key| matches!(key.as_str(), "report_directory" | "owned_argument_data")),
        "capability acquisition accepts report_directory and optional owned_argument_data"
    );
    let report_directory = object["report_directory"]
        .as_str()
        .context("report_directory must be a string")?
        .to_owned();
    if let Some(data) = object.get("owned_argument_data") {
        let data_object = data
            .as_object()
            .context("owned_argument_data must be an object")?;
        ensure!(
            !data_object.is_empty()
                && data_object.len() <= 16
                && data_object.keys().all(|key| valid_data_key(key))
                && data.to_string().len() <= 8192,
            "owned_argument_data exceeds its bounded owner-input contract"
        );
        crate::security::require_persistable(&data.to_string())?;
    }
    Ok(Request {
        report_directory,
        owned_argument_data: object.get("owned_argument_data").cloned(),
    })
}

fn argument_data_sha256(data: Option<&Value>) -> Result<String> {
    let bytes = serde_json::to_vec(data.unwrap_or(&Value::Object(Default::default())))?;
    Ok(gents_local_mcp::digest(&bytes))
}

fn install(db: &Connection) -> Result<()> {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS owned_capability_forks(
            parent_planning_id TEXT PRIMARY KEY,
            child_planning_id TEXT NOT NULL UNIQUE,
            report_directory TEXT NOT NULL,
            component_id TEXT NOT NULL,
            argument_data_sha256 TEXT NOT NULL,
            state TEXT NOT NULL,
            envelope TEXT NOT NULL,
            created INTEGER NOT NULL
        );",
    )?;
    Ok(())
}

fn lookup(db: &Connection, planning_id: Uuid) -> Result<Option<Fork>> {
    install(db)?;
    db.query_row(
        "SELECT parent_planning_id,child_planning_id,report_directory,component_id,argument_data_sha256,state,envelope
         FROM owned_capability_forks
         WHERE parent_planning_id=?1 OR child_planning_id=?1",
        [planning_id.to_string()],
        |row| {
            Ok(Fork {
                parent: Uuid::parse_str(&row.get::<_, String>(0)?).map_err(|_| rusqlite::Error::InvalidQuery)?,
                child: Uuid::parse_str(&row.get::<_, String>(1)?).map_err(|_| rusqlite::Error::InvalidQuery)?,
                report_directory: row.get(2)?,
                component_id: row.get(3)?,
                argument_data_sha256: row.get(4)?,
                state: row.get(5)?,
                envelope: serde_json::from_str(&row.get::<_, String>(6)?).map_err(|_| rusqlite::Error::InvalidQuery)?,
            })
        },
    )
    .optional()
    .map_err(Into::into)
}

fn insert(
    db: &mut Connection,
    parent: Uuid,
    child: Uuid,
    report_directory: &str,
    component_id: &str,
    argument_data_sha256: &str,
    envelope: &Value,
) -> Result<()> {
    install(db)?;
    let tx = db.transaction()?;
    tx.execute(
        "INSERT INTO owned_capability_forks(parent_planning_id,child_planning_id,report_directory,component_id,argument_data_sha256,state,envelope,created)
         VALUES(?1,?2,?3,?4,?5,'started',?6,?7)",
        params![
            parent.to_string(),
            child.to_string(),
            report_directory,
            component_id,
            argument_data_sha256,
            envelope.to_string(),
            crate::now_ms() as i64
        ],
    )?;
    crate::company::audit(
        &tx,
        &parent.to_string(),
        "owned_capability_fork_started",
        json!({
            "parent_planning_id": parent,
            "child_planning_id": child,
            "component_id": component_id,
            "report_directory": report_directory,
            "argument_data_sha256": argument_data_sha256,
            "execution_authorized": false,
            "promotion_authorized": false
        }),
    )?;
    tx.commit()?;
    Ok(())
}

fn update(db: &Connection, child: Uuid, state: &str) -> Result<()> {
    db.execute(
        "UPDATE owned_capability_forks SET state=?2 WHERE child_planning_id=?1",
        params![child.to_string(), state],
    )?;
    Ok(())
}

fn planning_state(body: &Value) -> &'static str {
    if body["status"] == "failed" {
        "planning_failed"
    } else {
        "planned"
    }
}

fn response_status(state: &str) -> &'static str {
    match state {
        "planned" => "child_planning_completed",
        "planning_failed" => "child_planning_failed",
        _ => "child_planning_started",
    }
}

fn parent_task_input(parent: &Value) -> Result<(String, Value)> {
    ensure!(
        matches!(
            parent["status"].as_str(),
            Some("question" | "selection_review" | "capability_needed" | "ready" | "failed")
        ),
        "capability acquisition requires a non-running CEO planning checkpoint"
    );
    ensure!(
        parent["policy_installed"] != true && parent["tools_executed"] != true,
        "capability acquisition is unavailable after execution authority or tools are active"
    );
    let task_request = parent["task_request"]
        .as_object()
        .context("planning checkpoint has no retained task request")?;
    let message = task_request["original_ask"]
        .as_str()
        .context("planning checkpoint has no retained original ask")?
        .to_owned();
    let task_input = task_request
        .get("input")
        .cloned()
        .context("planning checkpoint has no retained task input")?;
    ensure!(
        task_input.is_object() && !message.trim().is_empty(),
        "retained task request is incomplete"
    );
    Ok((message, task_input))
}

fn child_input(parent: &Value, component_id: &str, data: Option<&Value>) -> Result<Value> {
    let (message, task_input) = parent_task_input(parent)?;
    if parent["planning_mode"] == "implementation" {
        ensure!(
            data.is_none(),
            "implementation planning cannot combine owned argument data with a capability fork"
        );
    }
    let mut input = json!({
        "message": message,
        "expected_revision": 0,
        "task_input": task_input,
        "owned_component_ids": [component_id]
    });
    if let Some(value) = data {
        input["owned_argument_data"] = value.clone();
    }
    for field in ["planning_mode", "planning_constraints", "initial_planning"] {
        if let Some(value) = parent.get(field).filter(|value| !value.is_null()) {
            input[field] = value.clone();
        }
    }
    crate::security::require_persistable(&input.to_string())?;
    Ok(input)
}

fn existing_response(root: &Path, company: &str, owner: &str, fork: Fork) -> Result<Value> {
    let child = crate::ceo_planning::read(root, company, owner, fork.child)?;
    let state = if child["status"] == "failed" {
        "planning_failed"
    } else {
        fork.state.as_str()
    };
    if state != fork.state {
        let db = crate::company::connect(root, company, owner, false)?;
        update(&db, fork.child, state)?;
    }
    let mut response = fork.envelope;
    response["parent_planning_id"] = json!(fork.parent);
    response["child_planning_id"] = json!(fork.child);
    response["component_id"] = json!(fork.component_id);
    response["state"] = json!(state);
    response["status"] = json!(response_status(state));
    response["idempotent"] = json!(true);
    response["child_planning"] = child;
    Ok(response)
}

pub(crate) struct RegisteredCapability {
    pub component_id: String,
    pub report_directory: String,
    pub acquisition: Value,
    pub registration: Value,
    pub owned_argument_data: Option<Value>,
    pub provenance: String,
}

/// Continue one owner-scoped CEO planning task after a component has already
/// passed the acquisition and registration gates.  Generated capabilities use
/// the same child-planning path as owner-supplied packages; the provenance
/// envelope is retained and no execution or promotion authority is inferred.
pub(crate) async fn plan_registered_component(
    app: &crate::Shared,
    root: &Path,
    company: &str,
    owner: &str,
    parent_id: Uuid,
    capability: RegisteredCapability,
) -> Result<Value> {
    ensure!(
        capability.acquisition["execution_authorized"] == false
            && capability.acquisition["promotion_authorized"] == false,
        "capability acquisition returned authority unexpectedly"
    );
    ensure!(
        capability.registration["execution_authorized"] == false
            && capability.registration["promotion_authorized"] == false,
        "component registration returned authority unexpectedly"
    );
    ensure!(
        !capability.component_id.is_empty() && capability.report_directory.starts_with("data/"),
        "registered capability provenance is incomplete"
    );
    let RegisteredCapability {
        component_id,
        report_directory,
        acquisition,
        registration,
        owned_argument_data,
        provenance,
    } = capability;
    let parent = crate::ceo_planning::read(root, company, owner, parent_id)?;
    let data_sha256 = argument_data_sha256(owned_argument_data.as_ref())?;
    let mut db = crate::company::connect(root, company, owner, false)?;
    if let Some(existing) = lookup(&db, parent_id)? {
        ensure!(
            existing.report_directory == report_directory
                && existing.component_id == component_id
                && existing.argument_data_sha256 == data_sha256,
            "this planning task already has a different capability fork; inspect the retained child"
        );
        return existing_response(root, company, owner, existing);
    }
    drop(db);

    let child_id = Uuid::new_v4();
    let child_request = child_input(&parent, &component_id, owned_argument_data.as_ref())?;
    let envelope = json!({
        "status": "child_planning_started",
        "parent_planning_id": parent_id,
        "child_planning_id": child_id,
        "component_id": component_id,
        "report_directory": report_directory,
        "acquisition": acquisition,
        "registration": registration,
        "provenance": provenance,
        "execution_authorized": false,
        "promotion_authorized": false,
        "argument_data_sha256": data_sha256,
        "task_request_sha256": gents_local_mcp::digest(parent["task_request"].to_string().as_bytes()),
        "scope": "owner-scoped capability acquisition and CEO planning only; existing approval, policy and independent execution gates remain required"
    });
    crate::security::require_persistable(&envelope.to_string())?;
    db = crate::company::connect(root, company, owner, false)?;
    insert(
        &mut db,
        parent_id,
        child_id,
        &report_directory,
        &component_id,
        &data_sha256,
        &envelope,
    )?;

    let child = match crate::ceo_planning::turn(app, root, company, owner, child_id, &child_request)
        .await
    {
        Ok(child) => child,
        Err(error) => {
            let db = crate::company::connect(root, company, owner, false)?;
            update(&db, child_id, "planning_failed")?;
            return Err(error)
                .context("CEO capability fork planning failed; child checkpoint retained");
        }
    };
    let state = planning_state(&child);
    let db = crate::company::connect(root, company, owner, false)?;
    update(&db, child_id, state)?;
    let mut response = envelope;
    response["status"] = json!(response_status(state));
    response["state"] = json!(state);
    response["idempotent"] = json!(false);
    response["child_planning"] = child;
    Ok(response)
}

/// Acquire a verified owner component, register it for owner review, then
/// hand the unchanged task request back to the real local CEO planner.
/// Neither acquisition nor this child planning session grants execution.
pub(crate) async fn acquire_and_plan(
    app: &crate::Shared,
    root: &Path,
    company: &str,
    owner: &str,
    parent_id: Uuid,
    input: &Value,
) -> Result<Value> {
    let request = parse_request(input)?;
    let data_sha256 = argument_data_sha256(request.owned_argument_data.as_ref())?;
    let db = crate::company::connect(root, company, owner, false)?;
    if let Some(existing) = lookup(&db, parent_id)? {
        ensure!(
            existing.report_directory == request.report_directory
                && existing.argument_data_sha256 == data_sha256,
            "this planning task already has a different capability fork; inspect the retained child"
        );
        return existing_response(root, company, owner, existing);
    }
    drop(db);

    let acquisition =
        crate::owned_catalog::acquire(root, company, owner, &request.report_directory).await?;
    ensure!(
        acquisition["execution_authorized"] == false
            && acquisition["promotion_authorized"] == false,
        "capability acquisition returned authority unexpectedly"
    );
    let component_id = acquisition["component_id"]
        .as_str()
        .context("capability acquisition did not return a component id")?
        .to_owned();
    let registration =
        crate::owned_registration::register(root, company, owner, &component_id).await?;
    ensure!(
        registration["execution_authorized"] == false
            && registration["promotion_authorized"] == false,
        "component registration returned authority unexpectedly"
    );
    plan_registered_component(
        app,
        root,
        company,
        owner,
        parent_id,
        RegisteredCapability {
            component_id,
            report_directory: request.report_directory,
            acquisition,
            registration,
            owned_argument_data: request.owned_argument_data,
            provenance: "owner_supplied_verified_package".into(),
        },
    )
    .await
}

/// Attach durable capability-fork lineage to the owner-only planning view.
pub(crate) fn attach(
    root: &Path,
    company: &str,
    owner: &str,
    planning_id: Uuid,
    body: &mut Value,
) -> Result<()> {
    let db = crate::company::connect(root, company, owner, false)?;
    if let Some(fork) = lookup(&db, planning_id)? {
        let child = crate::ceo_planning::read(root, company, owner, fork.child)?;
        body["capability_fork"] = json!({
            "parent_planning_id": fork.parent,
            "child_planning_id": fork.child,
            "report_directory": fork.report_directory,
            "component_id": fork.component_id,
            "argument_data_sha256": fork.argument_data_sha256,
            "state": fork.state,
            "execution_authorized": false,
            "promotion_authorized": false,
            "child_planning": child
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_rejects_unknown_fields_and_empty_owner_data() {
        assert!(parse_request(&json!({"report_directory":"data/mcp-workflow-check/00000000-0000-4000-8000-000000000001","extra":true})).is_err());
        assert!(parse_request(&json!({"report_directory":"data/mcp-workflow-check/00000000-0000-4000-8000-000000000001","owned_argument_data":{}})).is_err());
    }

    #[test]
    fn child_request_preserves_parent_task_request_and_constraints() {
        let parent = json!({
            "status":"question",
            "policy_installed":false,
            "tools_executed":false,
            "planning_mode":"reasoning",
            "planning_constraints":{"separate_source_writers":true},
            "initial_planning":"adaptive",
            "task_request":{"original_ask":"Keep this exact ask","input":{"original_ask":"Keep this exact ask","proposed_acceptance":["criterion"]}}
        });
        let input = child_input(&parent, &"a".repeat(64), Some(&json!({"value":"7"}))).unwrap();
        assert_eq!(input["message"], "Keep this exact ask");
        assert_eq!(input["task_input"], parent["task_request"]["input"]);
        assert_eq!(
            input["planning_constraints"],
            parent["planning_constraints"]
        );
        assert_eq!(input["owned_argument_data"], json!({"value":"7"}));
    }

    #[test]
    fn argument_data_digest_is_stable_and_distinguishes_values() {
        let first = argument_data_sha256(Some(&json!({"value":"7"}))).unwrap();
        let second = argument_data_sha256(Some(&json!({"value":"7"}))).unwrap();
        let changed = argument_data_sha256(Some(&json!({"value":"8"}))).unwrap();
        assert_eq!(first, second);
        assert_ne!(first, changed);
    }

    #[test]
    fn failed_child_checkpoint_never_maps_to_completion() {
        assert_eq!(
            planning_state(&json!({"status":"failed"})),
            "planning_failed"
        );
        assert_eq!(planning_state(&json!({"status":"question"})), "planned");
        assert_eq!(response_status("planning_failed"), "child_planning_failed");
        assert_eq!(response_status("planned"), "child_planning_completed");
    }

    #[test]
    fn fork_storage_is_durable_and_parent_scoped() {
        let mut db = Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE audit(run_id TEXT NOT NULL, kind TEXT NOT NULL, body TEXT NOT NULL, created INTEGER NOT NULL);",
        )
        .unwrap();
        let parent = Uuid::new_v4();
        let child = Uuid::new_v4();
        let envelope = json!({"execution_authorized":false,"promotion_authorized":false});
        insert(
            &mut db,
            parent,
            child,
            "data/mcp-workflow-check/00000000-0000-4000-8000-000000000001",
            &"a".repeat(64),
            "digest",
            &envelope,
        )
        .unwrap();
        let stored = lookup(&db, parent).unwrap().unwrap();
        assert_eq!(stored.child, child);
        assert_eq!(stored.argument_data_sha256, "digest");
        assert!(insert(
            &mut db,
            parent,
            Uuid::new_v4(),
            "data/mcp-workflow-check/00000000-0000-4000-8000-000000000001",
            &"b".repeat(64),
            "different",
            &envelope,
        )
        .is_err());
    }
}
