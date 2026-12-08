#![cfg(target_os = "macos")]
mod support;
use gents_local_mcp::{governance, Registry};
use serde_json::json;
use std::{path::PathBuf, sync::Arc};

fn crop_fixture() -> (support::Fixture, PathBuf, String) {
    let f = support::Fixture::new();
    let db = f.db();
    let mut policy = governance::load(&db, &f.scope.run.to_string())
        .unwrap()
        .unwrap();
    let old = policy.revision;
    policy.revision += 1;
    for access in [&mut policy.ceilings, &mut policy.grants] {
        access
            .get_mut("Worker")
            .unwrap()
            .tools
            .extend(["image_asset:inspect".into(), "image_asset:crop".into()]);
    }
    governance::save(&db, &f.scope.run.to_string(), &policy, old).unwrap();
    let workspace = f
        .root
        .join("data/companies/fixture/runs")
        .join(f.scope.run.to_string())
        .join("workspace");
    std::fs::create_dir_all(&workspace).unwrap();
    let bytes = gents_local_mcp::service::document_worker::unhex("89504e470d0a1a0a0000000d49484452000000010000000108060000001f15c4890000000b49444154789c636000020000050001a5f645400000000049454e44ae426082").unwrap();
    std::fs::write(workspace.join("source.png"), &bytes).unwrap();
    (f, workspace, gents_local_mcp::digest(&bytes))
}

fn crop(hash: &str) -> serde_json::Value {
    json!({"op":"crop","path":"source.png","expected_sha256":hash,"output":"crop.png","box":{"left":0,"top":0,"width":1,"height":1}})
}

fn tool_audits(f: &support::Fixture) -> Vec<String> {
    f.db()
        .prepare("SELECT kind FROM audit WHERE kind LIKE 'mcp_tool_%' ORDER BY seq")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap()
}

#[test]
fn wrong_source_pin_is_rejected_before_crop_dispatch() {
    let (f, workspace, hash) = crop_fixture();
    let error = Registry::new()
        .call(&f.authority, &f.scope, "image_asset", crop(&"b".repeat(64)))
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "source SHA-256 does not match expected_sha256; no crop performed"
    );
    assert!(!workspace.join("crop.png").exists());
    assert_eq!(
        gents_local_mcp::digest(&std::fs::read(workspace.join("source.png")).unwrap()),
        hash
    );
    assert_eq!(tool_audits(&f), ["mcp_tool_rejected"]);
}

struct ChangeSourceAtDispatch(PathBuf);
impl gents_local_mcp::service::audit::AuditSink for ChangeSourceAtDispatch {
    fn record(
        &self,
        db: &rusqlite::Connection,
        run: uuid::Uuid,
        kind: &str,
        body: &serde_json::Value,
    ) -> anyhow::Result<()> {
        if kind == "mcp_tool_dispatch" {
            std::fs::write(&self.0, b"source replaced while pixels are being prepared")?;
        }
        gents_local_mcp::service::audit::SqliteAudit.record(db, run, kind, body)
    }
}

#[test]
fn source_changed_after_preparation_is_rejected_before_publication() {
    let (f, workspace, hash) = crop_fixture();
    let registry = Registry::with_audit(Arc::new(ChangeSourceAtDispatch(
        workspace.join("source.png"),
    )));
    let error = registry
        .call(&f.authority, &f.scope, "image_asset", crop(&hash))
        .unwrap_err();
    assert_eq!(error.to_string(), "source hash changed; no crop performed");
    assert!(!workspace.join("crop.png").exists());
    assert_eq!(tool_audits(&f), ["mcp_tool_dispatch", "mcp_tool_rejected"]);
}

struct FailCompletionAudit;
impl gents_local_mcp::service::audit::AuditSink for FailCompletionAudit {
    fn record(
        &self,
        db: &rusqlite::Connection,
        run: uuid::Uuid,
        kind: &str,
        body: &serde_json::Value,
    ) -> anyhow::Result<()> {
        if kind == "mcp_tool_call" {
            anyhow::bail!("fixture completion audit failure");
        }
        gents_local_mcp::service::audit::SqliteAudit.record(db, run, kind, body)
    }
}

#[test]
fn failed_receipt_after_crop_retains_uncertain_effect_and_actual_file() {
    let (f, workspace, hash) = crop_fixture();
    let error = Registry::with_audit(Arc::new(FailCompletionAudit))
        .call(&f.authority, &f.scope, "image_asset", crop(&hash))
        .unwrap_err();
    assert!(error
        .to_string()
        .contains("inspect the workspace path and hash before retrying"));
    assert_eq!(
        error.root_cause().to_string(),
        "fixture completion audit failure"
    );
    assert!(workspace.join("crop.png").is_file());
    assert_eq!(tool_audits(&f).last().unwrap(), "mcp_tool_effect_uncertain");
    assert!(!tool_audits(&f).iter().any(|kind| kind == "mcp_tool_call"));
}

#[test]
fn crop_cannot_publish_to_frozen_owner_input_and_inspect_remains_read_only() {
    let (f, workspace, hash) = crop_fixture();
    let db = f.db();
    db.execute(
        "UPDATE jobs SET intake=?1",
        [json!({"ceo_source_files":[{"path":"crop.png"}]}).to_string()],
    )
    .unwrap();
    let error = Registry::new()
        .call(&f.authority, &f.scope, "image_asset", crop(&hash))
        .unwrap_err();
    assert!(error.to_string().contains("frozen owner input"));
    assert!(!workspace.join("crop.png").exists());
    db.execute("UPDATE jobs SET state='cancelled'", []).unwrap();
    Registry::new()
        .call(
            &f.authority,
            &f.scope,
            "image_asset",
            json!({"op":"inspect","path":"source.png","expected_sha256":hash}),
        )
        .unwrap();
    assert!(Registry::new()
        .call(&f.authority, &f.scope, "image_asset", crop(&hash))
        .is_err());
}

#[test]
fn real_local_pixels_are_inspected_cropped_and_never_overwritten() {
    let f = support::Fixture::new();
    let db = f.db();
    let mut policy = governance::load(&db, &f.scope.run.to_string())
        .unwrap()
        .unwrap();
    let old = policy.revision;
    policy.revision += 1;
    for access in [&mut policy.ceilings, &mut policy.grants] {
        access
            .get_mut("Worker")
            .unwrap()
            .tools
            .extend(["image_asset:inspect".into(), "image_asset:crop".into()]);
    }
    governance::save(&db, &f.scope.run.to_string(), &policy, old).unwrap();
    let workspace = f
        .root
        .join("data/companies/fixture/runs")
        .join(f.scope.run.to_string())
        .join("workspace");
    std::fs::create_dir_all(&workspace).unwrap();
    // Decode this ordinary 1x1 PNG fixture, not a generated product image.
    let encoded="89504e470d0a1a0a0000000d49484452000000010000000108060000001f15c4890000000b49444154789c636000020000050001a5f645400000000049454e44ae426082";
    let bytes = gents_local_mcp::service::document_worker::unhex(encoded).unwrap();
    std::fs::write(workspace.join("source.png"), &bytes).unwrap();
    let hash = gents_local_mcp::digest(&bytes);
    let registry = Registry::new();
    let inspect = registry
        .call(
            &f.authority,
            &f.scope,
            "image_asset",
            json!({"op":"inspect","path":"source.png"}),
        )
        .unwrap();
    assert_eq!(inspect["value"]["source_width"], 1);
    let value=registry.call(&f.authority,&f.scope,"image_asset",json!({"op":"crop","path":"source.png","expected_sha256":hash,"output":"crop.png","box":{"left":0,"top":0,"width":1,"height":1}})).unwrap();
    assert_eq!(value["value"]["width"], 1);
    assert_eq!(value["value"]["semantic_identity_verified"], false);
    assert!(workspace.join("crop.png").is_file());
    assert!(registry.call(&f.authority,&f.scope,"image_asset",json!({"op":"crop","path":"source.png","expected_sha256":hash,"output":"outside.png","box":{"left":1,"top":0,"width":1,"height":1}})).is_err());
    assert!(!workspace.join("outside.png").exists());
    assert!(registry.call(&f.authority,&f.scope,"image_asset",json!({"op":"crop","path":"source.png","expected_sha256":hash,"output":"source.png","box":{"left":0,"top":0,"width":1,"height":1}})).is_err());
    assert_eq!(std::fs::read(workspace.join("source.png")).unwrap(), bytes);
}

#[test]
fn current_crop_preconditions_follow_native_rejection_without_creating_or_auditing_a_crop() {
    let (f, workspace, hash) = crop_fixture();
    let registry = Registry::new();
    assert!(registry
        .call(&f.authority, &f.scope, "image_asset", crop(&"b".repeat(64)))
        .is_err());
    let audits = tool_audits(&f);
    assert!(registry
        .image_crop_preconditions(&f.authority, &f.scope, &crop(&"b".repeat(64)))
        .is_err());
    let args = crop(&hash);
    let observed = registry
        .image_crop_preconditions(&f.authority, &f.scope, &args)
        .unwrap();
    assert_eq!(observed["passed"], true);
    assert_eq!(observed["source"]["sha256"], hash);
    assert_eq!(observed["source"]["path"], "source.png");
    assert_eq!(
        observed["arguments_sha256"],
        gents_local_mcp::digest(args.to_string().as_bytes())
    );
    assert_eq!(observed["policy_revision"], 2);
    assert_eq!(observed["authority_granted"], false);
    assert_eq!(observed["execution_established"], false);
    assert!(observed.get("receipt").is_none());
    assert!(!observed.to_string().contains("source_hex"));
    assert_eq!(tool_audits(&f), audits);
    assert!(!workspace.join("crop.png").exists());
    let result = registry
        .call(&f.authority, &f.scope, "image_asset", args)
        .unwrap();
    assert_eq!(result["value"]["width"], 1);
    assert!(workspace.join("crop.png").is_file());
}

#[test]
fn crop_preconditions_deny_other_owner_actor_run_stale_epoch_revocation_and_stopped_job() {
    let (f, workspace, hash) = crop_fixture();
    let registry = Registry::new();
    let mut wrong_owner = f.scope.clone();
    wrong_owner.owner = "other".into();
    let mut wrong_run = f.scope.clone();
    wrong_run.run = uuid::Uuid::new_v4();
    let mut stale = f.scope.clone();
    stale.expected_revision = Some(1);
    for scope in [wrong_owner, wrong_run, stale, f.actor("Reader")] {
        assert!(registry
            .image_crop_preconditions(&f.authority, &scope, &crop(&hash))
            .is_err());
    }
    let db = f.db();
    let mut policy = governance::load(&db, &f.scope.run.to_string())
        .unwrap()
        .unwrap();
    let old = policy.revision;
    policy.revision += 1;
    policy
        .grants
        .get_mut("Worker")
        .unwrap()
        .tools
        .remove("image_asset:crop");
    governance::save(&db, &f.scope.run.to_string(), &policy, old).unwrap();
    assert!(registry
        .image_crop_preconditions(&f.authority, &f.scope, &crop(&hash))
        .is_err());
    let old = policy.revision;
    policy.revision += 1;
    policy
        .grants
        .get_mut("Worker")
        .unwrap()
        .tools
        .insert("image_asset:crop".into());
    governance::save(&db, &f.scope.run.to_string(), &policy, old).unwrap();
    db.execute(
        "UPDATE jobs SET state='cancelled' WHERE run_id=?1",
        [f.scope.run.to_string()],
    )
    .unwrap();
    assert!(registry
        .image_crop_preconditions(&f.authority, &f.scope, &crop(&hash))
        .is_err());
    assert!(tool_audits(&f).is_empty());
    assert!(!workspace.join("crop.png").exists());
}

#[test]
fn passing_crop_preconditions_do_not_survive_changed_source_or_new_destination() {
    for changed_source in [true, false] {
        let (f, workspace, hash) = crop_fixture();
        let registry = Registry::new();
        let args = crop(&hash);
        let observed = registry
            .image_crop_preconditions(&f.authority, &f.scope, &args)
            .unwrap();
        assert_eq!(observed["passed"], true);
        let changed = if changed_source {
            "source.png"
        } else {
            "crop.png"
        };
        std::fs::write(workspace.join(changed), b"changed after observation").unwrap();
        assert!(registry
            .call(&f.authority, &f.scope, "image_asset", args)
            .is_err());
        assert_eq!(
            std::fs::read(workspace.join(changed)).unwrap(),
            b"changed after observation"
        );
        assert_eq!(tool_audits(&f), ["mcp_tool_rejected"]);
        if changed_source {
            assert!(!workspace.join("crop.png").exists());
        }
    }
}

#[test]
fn crop_preconditions_neither_decode_pixels_nor_replace_native_rectangle_checks() {
    let (f, workspace, hash) = crop_fixture();
    let registry = Registry::new();
    let mut args = crop(&hash);
    args["box"]["left"] = json!(1);
    let observed = registry
        .image_crop_preconditions(&f.authority, &f.scope, &args)
        .unwrap();
    assert_eq!(observed["passed"], true);
    assert!(registry
        .call(&f.authority, &f.scope, "image_asset", args)
        .is_err());
    assert!(!workspace.join("crop.png").exists());
    assert_eq!(tool_audits(&f), ["mcp_tool_dispatch", "mcp_tool_rejected"]);
}
