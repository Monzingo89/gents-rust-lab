#![cfg(target_os = "macos")]
mod support;
use gents_local_mcp::{
    governance,
    repository::{entities::PublicCapture, Engine},
    service::audit::{AuditSink, SqliteAudit},
    Registry,
};
use serde_json::{json, Value};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
};

fn workspace(f: &support::Fixture) -> PathBuf {
    f.root
        .join("data/companies/fixture/runs")
        .join(f.scope.run.to_string())
        .join("workspace")
}

fn authorized_fixture() -> support::Fixture {
    let f = support::Fixture::new();
    let db = f.db();
    let mut policy = governance::load(&db, &f.scope.run.to_string())
        .unwrap()
        .unwrap();
    let old = policy.revision;
    policy.revision += 1;
    for access in [&mut policy.ceilings, &mut policy.grants] {
        for actor in ["Worker", "Reader", "Outsider"] {
            let tools = &mut access.get_mut(actor).unwrap().tools;
            tools.insert("image_asset:crop".into());
            if actor != "Reader" {
                tools.insert("image_asset:inspect".into());
            }
        }
        access.get_mut("Worker").unwrap().tools.extend([
            "public_capture:page".into(),
            "capture_read".into(),
            "item_batch".into(),
            "item_export".into(),
        ]);
    }
    governance::save(&db, &f.scope.run.to_string(), &policy, old).unwrap();
    std::fs::create_dir_all(workspace(&f)).unwrap();
    f
}

fn fixture(kind: &str) -> (support::Fixture, String, String) {
    let f = authorized_fixture();
    let db = f.db();
    let policy = governance::load(&db, &f.scope.run.to_string())
        .unwrap()
        .unwrap();
    let bytes = gents_local_mcp::service::document_worker::unhex("89504e470d0a1a0a0000000d49484452000000010000000108060000001f15c4890000000b49444154789c636000020000050001a5f645400000000049454e44ae426082").unwrap();
    std::fs::write(workspace(&f).join("source.png"), &bytes).unwrap();
    let sha = gents_local_mcp::digest(&bytes);
    // Synthetic canonical storage/receipt fixture, not a real browser capture.
    let id = uuid::Uuid::new_v4().to_string();
    let metadata = json!({"kind":kind,"url":"https://fixture.invalid/"}).to_string();
    let metadata_sha = gents_local_mcp::digest(metadata.as_bytes());
    let args = json!({"op":"page","url":"https://fixture.invalid/","output":"source.png"});
    let args_sha = gents_local_mcp::digest(args.to_string().as_bytes());
    let result = json!({"kind":kind,"capture_id":id,"source_tool":"public_capture","metadata_sha256":metadata_sha,
        "artifact":{"path":"source.png","sha256":sha},"url":"https://fixture.invalid/"});
    Engine::default()
        .repository::<PublicCapture>(&db)
        .insert(&PublicCapture {
            run_id: f.scope.run.to_string(),
            actor: f.scope.actor.clone(),
            id: id.clone(),
            epoch: policy.revision as i64,
            tool: "public_capture".into(),
            args_sha: args_sha.clone(),
            result_sha: gents_local_mcp::digest(result.to_string().as_bytes()),
            path: "source.png".into(),
            sha256: sha.clone(),
            metadata_json: metadata,
            metadata_sha,
            result_json: result.to_string(),
            created: 0,
        })
        .unwrap();
    let receipt = gents_local_mcp::service::rpc::native_receipt(
        &f.scope,
        "public_capture",
        &args_sha,
        &result,
        policy.revision,
        false,
    )
    .unwrap();
    SqliteAudit
        .record(&db, f.scope.run, "mcp_tool_call", &receipt)
        .unwrap();
    (f, id, sha)
}

fn crop(id: &str) -> Value {
    json!({"op":"crop","capture_id":id,"output":"crop.png","box":{"left":0,"top":0,"width":1,"height":1}})
}

// Synthetic canonical geometry fixture, not browser or item-identity evidence.
fn indexed_fixture() -> (support::Fixture, String, String) {
    let (f, id, sha) = fixture("page_screenshot");
    let metadata = json!({"kind":"page_screenshot","image_geometry":{"version":1,"coordinate_space":"screenshot_pixels","width":1,"height":1,"method":"browser_box_model","observations":"bracketed_not_atomic","occlusion_checked":false,"identity_verified":false},
        "image_candidates":[{"image_index":0,"dom_index":0,"bounds_bracketed":true,"box":{"left":0,"top":0,"width":1,"height":1},"alt":"synthetic fixture"}]});
    replace_metadata(&f, &id, &metadata);
    (f, id, sha)
}

fn replace_metadata(f: &support::Fixture, id: &str, metadata: &Value) {
    let db = f.db();
    let mut capture = Engine::default()
        .repository::<PublicCapture>(&db)
        .require(&(
            f.scope.run.to_string(),
            f.scope.actor.clone(),
            id.to_owned(),
        ))
        .unwrap();
    let mut published: Value = serde_json::from_str(&capture.result_json).unwrap();
    capture.metadata_json = metadata.to_string();
    capture.metadata_sha = gents_local_mcp::digest(capture.metadata_json.as_bytes());
    published["metadata_sha256"] = json!(capture.metadata_sha);
    published["width"] = json!(1);
    published["height"] = json!(1);
    capture.result_json = published.to_string();
    capture.result_sha = gents_local_mcp::digest(capture.result_json.as_bytes());
    db.execute("UPDATE mcp_public_captures_v1 SET metadata_json=?1,metadata_sha=?2,result_json=?3,result_sha=?4 WHERE id=?5",rusqlite::params![capture.metadata_json,capture.metadata_sha,capture.result_json,capture.result_sha,id]).unwrap();
    db.execute("DELETE FROM audit WHERE kind='mcp_tool_call'", [])
        .unwrap();
    let receipt = gents_local_mcp::service::rpc::native_receipt(
        &f.scope,
        "public_capture",
        &capture.args_sha,
        &published,
        capture.epoch as u64,
        false,
    )
    .unwrap();
    SqliteAudit
        .record(&db, f.scope.run, "mcp_tool_call", &receipt)
        .unwrap();
}

#[test]
fn native_image_index_resolves_retained_geometry_without_caller_coordinates() {
    let (f, id, sha) = indexed_fixture();
    let registry = Registry::new();
    let metadata = registry
        .call(
            &f.authority,
            &f.scope,
            "capture_read",
            json!({"capture_id":id,"section":"image_candidates"}),
        )
        .unwrap();
    assert_eq!(metadata["value"]["entries"][0]["image_index"], 0);
    let args = json!({"op":"crop","capture_id":id,"image_index":0,"output":"indexed.png"});
    let result = registry
        .call(&f.authority, &f.scope, "image_asset", args.clone())
        .unwrap();
    assert_eq!(result["value"]["source_sha256"], sha);
    assert_eq!(result["value"]["source_image_index"], 0);
    assert_eq!(result["value"]["width"], 1);
    assert_eq!(result["value"]["height"], 1);
    assert_eq!(result["value"]["semantic_identity_verified"], false);
    let record = record_lineage(&f, &registry, &args, &result);
    assert_eq!(record["value"]["source_provenance_verified"], true);
    assert_eq!(record["value"]["identity_verified"], false);
}

#[test]
fn image_index_keeps_current_sharing_and_publication_rechecks() {
    let (f, id, _) = indexed_fixture();
    let args = json!({"op":"crop","capture_id":id,"source_actor":"Worker","image_index":0,"output":"shared-index.png"});
    let registry = Registry::new();
    assert!(registry
        .call(
            &f.authority,
            &f.actor("Reader"),
            "capture_read",
            json!({"capture_id":id,"actor":"Worker"})
        )
        .is_err());
    let shared = registry
        .call(
            &f.authority,
            &f.actor("Reader"),
            "image_asset",
            args.clone(),
        )
        .unwrap();
    assert_eq!(shared["value"]["source_capture"]["actor"], "Worker");
    assert_eq!(shared["value"]["source_image_index"], 0);
    let mut other = args.clone();
    other["output"] = json!("other.png");
    assert!(registry
        .call(&f.authority, &f.actor("Outsider"), "image_asset", other)
        .unwrap_err()
        .to_string()
        .contains("not shared"));
    let mut pending = args;
    pending["output"] = json!("pending.png");
    assert!(Registry::with_audit(Arc::new(ChangeCaptureAtDispatch))
        .call(&f.authority, &f.scope, "image_asset", pending)
        .unwrap_err()
        .to_string()
        .contains("capture integrity"));
    assert!(!workspace(&f).join("pending.png").exists());
}

#[test]
fn image_index_rejects_unknown_mixed_old_and_inconsistent_geometry() {
    let (f, id, _) = indexed_fixture();
    let registry = Registry::new();
    for extra in [
        json!({"image_index":1}),
        json!({"image_index":24}),
        json!({"box":{"left":0,"top":0,"width":1,"height":1}}),
        json!({"path":"source.png"}),
    ] {
        let mut args = json!({"op":"crop","capture_id":id,"image_index":0,"output":"bad.png"});
        args.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        assert!(registry
            .call(&f.authority, &f.scope, "image_asset", args)
            .is_err());
        assert!(!workspace(&f).join("bad.png").exists());
    }
    let (old, old_id, _) = fixture("page_screenshot");
    // Pre-geometry native results already carried actual PNG dimensions.
    replace_metadata(&old, &old_id, &json!({"kind":"page_screenshot"}));
    let error = registry
        .call(
            &old.authority,
            &old.scope,
            "image_asset",
            json!({"op":"crop","capture_id":old_id,"image_index":0,"output":"old.png"}),
        )
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("image region geometry unavailable"),
        "{error}"
    );
    for (pointer, value) in [
        ("/kind", json!("video_frame")),
        ("/image_geometry/version", json!(2)),
        ("/image_geometry/width", json!(2)),
        ("/image_geometry/coordinate_space", json!("css_pixels")),
        ("/image_geometry/observations", json!("atomic")),
        ("/image_candidates/0/image_index", json!(1)),
        ("/image_candidates/0/dom_index", json!(128)),
        ("/image_candidates/0/bounds_bracketed", json!(false)),
        ("/image_candidates/0/box/width", json!(0)),
        ("/image_candidates/0/box/width", json!(u64::MAX)),
        ("/image_candidates/0/box/left", json!(1)),
        ("/image_candidates/0/box/top", json!(-1)),
    ] {
        let (f, id, _) = indexed_fixture();
        let db = f.db();
        let text: String = db
            .query_row(
                "SELECT metadata_json FROM mcp_public_captures_v1 WHERE id=?1",
                [&id],
                |row| row.get(0),
            )
            .unwrap();
        let mut metadata: Value = serde_json::from_str(&text).unwrap();
        *metadata.pointer_mut(pointer).unwrap() = value;
        replace_metadata(&f, &id, &metadata);
        let error = registry
            .call(
                &f.authority,
                &f.scope,
                "image_asset",
                json!({"op":"crop","capture_id":id,"image_index":0,"output":"bad.png"}),
            )
            .unwrap_err();
        assert!(
            error.to_string().contains("image region"),
            "{pointer}: {error}"
        );
        assert!(!workspace(&f).join("bad.png").exists());
    }
}

#[test]
fn capture_reference_resolves_exact_pixels_and_preserves_literal_source_callers() {
    let (f, id, sha) = fixture("page_screenshot");
    let registry = Registry::new();
    let result = registry
        .call(&f.authority, &f.scope, "image_asset", crop(&id))
        .unwrap();
    assert_eq!(result["value"]["source_path"], "source.png");
    assert_eq!(result["value"]["source_sha256"], sha);
    assert_eq!(result["value"]["source_capture"]["capture_id"], id);
    assert_eq!(result["value"]["width"], 1);
    assert_eq!(result["value"]["height"], 1);
    assert_eq!(result["value"]["semantic_identity_verified"], false);
    assert_eq!(
        result["value"]["artifact"]["sha256"],
        gents_local_mcp::digest(&std::fs::read(workspace(&f).join("crop.png")).unwrap())
    );
    registry.call(&f.authority,&f.scope,"image_asset",json!({"op":"crop","path":"source.png","expected_sha256":sha,"output":"legacy.png","box":{"left":0,"top":0,"width":1,"height":1}})).unwrap();
    assert!(workspace(&f).join("legacy.png").is_file());
    let mut shared = crop(&id);
    shared["source_actor"] = json!("Worker");
    shared["output"] = json!("shared.png");
    registry
        .call(&f.authority, &f.actor("Reader"), "image_asset", shared)
        .unwrap();
    assert!(workspace(&f).join("shared.png").is_file());
}

#[test]
fn capture_reference_rejects_missing_sharing_mixed_selectors_and_cross_run_sources() {
    let (f, id, _) = fixture("page_screenshot");
    let registry = Registry::new();
    let mut args = crop(&id);
    args["source_actor"] = json!("Worker");
    let error = registry
        .call(&f.authority, &f.actor("Outsider"), "image_asset", args)
        .unwrap_err();
    assert!(error.to_string().contains("not shared"));
    let mut mixed = crop(&id);
    mixed["path"] = json!("source.png");
    mixed["expected_sha256"] = json!("a".repeat(64));
    assert!(registry
        .call(&f.authority, &f.scope, "image_asset", mixed)
        .is_err());
    let other_run = uuid::Uuid::new_v4().to_string();
    f.db()
        .execute("UPDATE mcp_public_captures_v1 SET run_id=?1", [other_run])
        .unwrap();
    assert!(registry
        .call(&f.authority, &f.scope, "image_asset", crop(&id))
        .is_err());
    assert!(!workspace(&f).join("crop.png").exists());
}

#[test]
fn capture_reference_rechecks_source_epoch_and_canonical_receipt() {
    for mutation in ["pixels", "epoch", "receipt"] {
        let (f, id, _) = fixture("page_screenshot");
        let db = f.db();
        match mutation {
            "pixels" => {
                std::fs::write(workspace(&f).join("source.png"), b"changed pixels").unwrap()
            }
            "epoch" => {
                let mut policy = governance::load(&db, &f.scope.run.to_string())
                    .unwrap()
                    .unwrap();
                let old = policy.revision;
                policy.revision += 1;
                governance::save(&db, &f.scope.run.to_string(), &policy, old).unwrap();
            }
            "receipt" => {
                db.execute("DELETE FROM audit WHERE kind='mcp_tool_call'", [])
                    .unwrap();
            }
            _ => unreachable!(),
        }
        let error = Registry::new()
            .call(&f.authority, &f.scope, "image_asset", crop(&id))
            .unwrap_err();
        let expected = match mutation {
            "pixels" => "captured image changed or is missing",
            "epoch" => "earlier policy epoch",
            "receipt" => "canonical public capture receipt missing",
            _ => unreachable!(),
        };
        assert!(error.to_string().contains(expected), "{mutation}: {error}");
        assert!(!workspace(&f).join("crop.png").exists());
    }
}

struct ChangeCaptureAtDispatch;
impl AuditSink for ChangeCaptureAtDispatch {
    fn record(
        &self,
        db: &rusqlite::Connection,
        run: uuid::Uuid,
        kind: &str,
        body: &Value,
    ) -> anyhow::Result<()> {
        if kind == "mcp_tool_dispatch" {
            db.execute("UPDATE mcp_public_captures_v1 SET metadata_json='{}'", [])?;
        }
        SqliteAudit.record(db, run, kind, body)
    }
}

#[test]
fn capture_reference_is_revalidated_before_crop_publication() {
    let (f, id, _) = fixture("page_screenshot");
    let error = Registry::with_audit(Arc::new(ChangeCaptureAtDispatch))
        .call(&f.authority, &f.scope, "image_asset", crop(&id))
        .unwrap_err();
    assert!(error.to_string().contains("capture integrity"));
    assert!(!workspace(&f).join("crop.png").exists());
}

#[test]
fn reference_accepts_frames_but_not_other_source_kinds_or_frozen_cancelled_writes() {
    let (f, id, _) = fixture("video_frame");
    Registry::new()
        .call(&f.authority, &f.scope, "image_asset", crop(&id))
        .unwrap();
    let (f, id, _) = fixture("captions");
    let error = Registry::new()
        .call(&f.authority, &f.scope, "image_asset", crop(&id))
        .unwrap_err();
    assert!(error.to_string().contains("page screenshot or video frame"));
    assert!(!workspace(&f).join("crop.png").exists());
    let (f, id, _) = fixture("page_screenshot");
    f.db()
        .execute(
            "UPDATE jobs SET intake=?1",
            [json!({"ceo_source_files":[{"path":"crop.png"}]}).to_string()],
        )
        .unwrap();
    assert!(Registry::new()
        .call(&f.authority, &f.scope, "image_asset", crop(&id))
        .unwrap_err()
        .to_string()
        .contains("frozen owner input"));
    f.db()
        .execute("UPDATE jobs SET intake='{}',state='cancelled'", [])
        .unwrap();
    assert!(Registry::new()
        .call(&f.authority, &f.scope, "image_asset", crop(&id))
        .is_err());
    assert!(!workspace(&f).join("crop.png").exists());
}

fn record_lineage(
    f: &support::Fixture,
    registry: &Registry,
    args: &Value,
    cropped: &Value,
) -> Value {
    let csv = b"Item\nnative-reference-probe\n";
    std::fs::write(workspace(f).join("inventory.csv"), csv).unwrap();
    registry.call(&f.authority,&f.scope,"item_batch",json!({"op":"create","batch":"trial","path":"inventory.csv","expected_sha256":gents_local_mcp::digest(csv)})).unwrap();
    let claim = registry
        .call(
            &f.authority,
            &f.scope,
            "item_batch",
            json!({"op":"claim","batch":"trial"}),
        )
        .unwrap();
    registry.call(&f.authority,&f.scope,"item_batch",json!({"op":"record","batch":"trial","row_index":0,"token":claim["value"]["token"],"state":"unresolved","note":"Native source-reference API probe; no item finding or identity verification performed.","observed":{"Item":null},"evidence":[{"arguments":args,"value":cropped["value"],"receipt":cropped["receipt"]}]})).unwrap()
}

#[test]
fn reference_crop_receipt_retains_native_capture_lineage_in_inventory_outcomes() {
    let (f, id, _) = fixture("page_screenshot");
    let registry = Registry::new();
    let args = crop(&id);
    let cropped = registry
        .call(&f.authority, &f.scope, "image_asset", args.clone())
        .unwrap();
    let record = record_lineage(&f, &registry, &args, &cropped);
    assert_eq!(record["value"]["source_provenance_verified"], true);
    assert_eq!(record["value"]["identity_verified"], false);
    registry
        .call(
            &f.authority,
            &f.scope,
            "item_export",
            json!({"batch":"trial","output":"results.csv"}),
        )
        .unwrap();
    let output = std::fs::read_to_string(workspace(&f).join("results.csv")).unwrap();
    assert!(output.contains(&id));
    assert!(output.contains("unresolved"));
}

#[derive(Default)]
struct CaptureReads(AtomicUsize);
impl gents_local_mcp::repository::Observer for CaptureReads {
    fn observe(&self, observation: gents_local_mcp::repository::Observation) {
        if observation.table == "mcp_public_captures_v1"
            && observation.operation == gents_local_mcp::repository::Operation::Require
        {
            self.0.fetch_add(1, Ordering::Relaxed);
        }
    }
}

#[test]
fn reference_lookups_use_the_callers_repository_service_for_both_phases() {
    let (f, id, _) = fixture("page_screenshot");
    let reads = Arc::new(CaptureReads::default());
    let registry =
        Registry::with_audit_and_repository(Arc::new(SqliteAudit), Engine::observed(reads.clone()));
    registry
        .call(&f.authority, &f.scope, "image_asset", crop(&id))
        .unwrap();
    assert!(reads.0.load(Ordering::Relaxed) >= 2);
}

#[test]
#[ignore = "explicit bounded public native capture-reference probe; no CEO, models, accounts or item-identity claim"]
fn actual_public_capture_reference_crop_and_inventory_lineage() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
    let evidence = root
        .join("data/capture-reference-trials")
        .join(uuid::Uuid::new_v4().to_string());
    std::fs::create_dir_all(&evidence).unwrap();
    let url =
        std::env::var("GENTS_CAPTURE_REFERENCE_URL").expect("GENTS_CAPTURE_REFERENCE_URL required");
    let capture_args = json!({"op":"page","url":url,"output":"page.png"});
    // A fixed small corner checks the API and pixels, not item localization.
    let crop_box = json!({"left":0,"top":0,"width":64,"height":64});
    let sources = [
        "mcp/src/functions/image_asset.rs",
        "mcp/src/public_capture.rs",
        "mcp/src/service/detached.rs",
        "mcp/src/item_research/mod.rs",
        "config/company-tool-inputs.json",
        "scripts/research-browser.mjs",
        "mcp/tests/capture_image.rs",
    ]
    .into_iter()
    .map(|name| {
        (
            name,
            gents_local_mcp::digest(&std::fs::read(root.join(name)).unwrap()),
        )
    })
    .collect::<std::collections::BTreeMap<_, _>>();
    let f = authorized_fixture();
    let registry = Registry::new();
    std::fs::write(evidence.join("freeze.json"),json!({"scope":"Actual native capture-reference source selection, crop and unresolved inventory export only. Not a CEO task or item localization/identity qualification.","run_id":f.scope.run,"actor":f.scope.actor,"capture_arguments":capture_args,"box":crop_box,"source_sha256":sources,"test_binary_sha256":gents_local_mcp::digest(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),"supervisor_deadline_seconds":240,"max_capture_calls":1,"max_crop_calls":1,"model_calls":0,"provider_cost_usd":0,"accounts":false}).to_string()).unwrap();
    let save = |name: &str, value: &Value| {
        std::fs::write(
            evidence.join(format!("{name}.json")),
            serde_json::to_vec_pretty(value).unwrap(),
        )
        .unwrap();
    };
    let attempted = registry.call(&f.authority, &f.scope, "public_capture", capture_args);
    if let Err(error) = &attempted {
        std::fs::write(evidence.join("failure.txt"), error.to_string()).unwrap();
    }
    let captured = attempted.unwrap();
    save("capture", &captured);
    std::fs::copy(workspace(&f).join("page.png"), evidence.join("page.png")).unwrap();
    assert_eq!(captured["value"]["page_status"], 200);
    let args = json!({"op":"crop","capture_id":captured["value"]["capture_id"],"output":"crop.png","box":crop_box});
    let cropped = registry
        .call(&f.authority, &f.scope, "image_asset", args.clone())
        .unwrap();
    save("crop", &cropped);
    std::fs::copy(workspace(&f).join("crop.png"), evidence.join("crop.png")).unwrap();
    assert_eq!(
        cropped["value"]["source_sha256"],
        captured["value"]["artifact"]["sha256"]
    );
    assert_eq!(cropped["value"]["width"], 64);
    assert_eq!(cropped["value"]["height"], 64);
    assert_eq!(cropped["value"]["semantic_identity_verified"], false);
    let recorded = record_lineage(&f, &registry, &args, &cropped);
    save("record", &recorded);
    assert_eq!(recorded["value"]["source_provenance_verified"], true);
    assert_eq!(recorded["value"]["identity_verified"], false);
    let exported = registry
        .call(
            &f.authority,
            &f.scope,
            "item_export",
            json!({"batch":"trial","output":"results.csv"}),
        )
        .unwrap();
    save("export", &exported);
    for name in ["inventory.csv", "results.csv"] {
        std::fs::copy(workspace(&f).join(name), evidence.join(name)).unwrap();
    }
    f.db()
        .execute_batch("PRAGMA wal_checkpoint(TRUNCATE)")
        .unwrap();
    std::fs::copy(
        f.root.join("data/companies/fixture/brain.sqlite3"),
        evidence.join("brain.sqlite3"),
    )
    .unwrap();
    std::fs::write(evidence.join("report.json"),json!({"passed":true,"scope":"Native source-reference API only; no CEO/model/item-finding qualification.","identity_verified":false,"model_calls":0,"provider_cost_usd":0}).to_string()).unwrap();
    println!(
        "{}",
        json!({"passed":true,"native_reference_evidence":evidence})
    );
}

#[test]
#[ignore = "explicit bounded public image-index probe; no models, CEO, accounts or item-identity claim"]
fn actual_public_image_index_crop_and_inventory_lineage() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf();
    let evidence = root
        .join("data/image-region-trials")
        .join(uuid::Uuid::new_v4().to_string());
    std::fs::create_dir_all(&evidence).unwrap();
    let url =
        std::env::var("GENTS_CAPTURE_REFERENCE_URL").expect("GENTS_CAPTURE_REFERENCE_URL required");
    let f = authorized_fixture();
    let registry = Registry::new();
    let sources = [
        "scripts/research-browser.mjs",
        "mcp/src/public_capture.rs",
        "mcp/src/functions/image_asset.rs",
        "mcp/src/functions/public_capture.rs",
        "config/company-tool-inputs.json",
        "config/company-tools.json",
        "mcp/tests/capture_image.rs",
    ]
    .into_iter()
    .map(|path| {
        (
            path,
            gents_local_mcp::digest(&std::fs::read(root.join(path)).unwrap()),
        )
    })
    .collect::<std::collections::BTreeMap<_, _>>();
    let save = |name: &str, value: &Value| {
        std::fs::write(
            evidence.join(format!("{name}.json")),
            serde_json::to_vec_pretty(value).unwrap(),
        )
        .unwrap()
    };
    let policy = governance::load(&f.db(), &f.scope.run.to_string())
        .unwrap()
        .unwrap();
    save(
        "freeze",
        &json!({"scope":"Actual native spatial API, crop and unresolved export only; no item localization, identity, CEO or model qualification.","run_id":f.scope.run,"actor":f.scope.actor,"source_url":url,"image_index":0,"selection_rule":"First native area-ranked candidate, fixed before dispatch; no semantic selection or caller coordinates/hash.","source_sha256":sources,"test_binary_sha256":gents_local_mcp::digest(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),"policy_sha256":gents_local_mcp::digest(serde_json::to_string(&policy).unwrap().as_bytes()),"policy_revision":policy.revision,"supervisor_deadline_seconds":240,"max_capture_calls":1,"max_crop_calls":1,"max_export_calls":1,"model_calls":0,"account_actions":0,"provider_cost_usd":0}),
    );
    let attempted = registry.call(
        &f.authority,
        &f.scope,
        "public_capture",
        json!({"op":"page","url":url,"output":"page.png"}),
    );
    if let Err(error) = &attempted {
        std::fs::write(evidence.join("failure.txt"), error.to_string()).unwrap();
    }
    let captured = attempted.unwrap();
    save("capture", &captured);
    std::fs::copy(workspace(&f).join("page.png"), evidence.join("page.png")).unwrap();
    assert_eq!(captured["value"]["page_status"], 200);
    assert_eq!(
        captured["value"]["image_geometry"]["observations"],
        "bracketed_not_atomic"
    );
    let selected = &captured["value"]["image_candidates"][0];
    assert_eq!(selected["image_index"], 0);
    let args = json!({"op":"crop","capture_id":captured["value"]["capture_id"],"image_index":0,"output":"crop.png"});
    let cropped = registry
        .call(&f.authority, &f.scope, "image_asset", args.clone())
        .unwrap();
    save("crop", &cropped);
    std::fs::copy(workspace(&f).join("crop.png"), evidence.join("crop.png")).unwrap();
    assert_eq!(cropped["value"]["width"], selected["box"]["width"]);
    assert_eq!(cropped["value"]["height"], selected["box"]["height"]);
    assert_eq!(
        cropped["value"]["source_sha256"],
        captured["value"]["artifact"]["sha256"]
    );
    assert_eq!(cropped["value"]["source_image_index"], 0);
    assert_eq!(cropped["value"]["semantic_identity_verified"], false);
    let recorded = record_lineage(&f, &registry, &args, &cropped);
    save("record", &recorded);
    assert_eq!(recorded["value"]["source_provenance_verified"], true);
    assert_eq!(recorded["value"]["identity_verified"], false);
    let exported = registry
        .call(
            &f.authority,
            &f.scope,
            "item_export",
            json!({"batch":"trial","output":"results.csv"}),
        )
        .unwrap();
    save("export", &exported);
    for name in ["inventory.csv", "results.csv"] {
        std::fs::copy(workspace(&f).join(name), evidence.join(name)).unwrap();
    }
    f.db()
        .execute_batch("PRAGMA wal_checkpoint(TRUNCATE)")
        .unwrap();
    std::fs::copy(
        f.root.join("data/companies/fixture/brain.sqlite3"),
        evidence.join("brain.sqlite3"),
    )
    .unwrap();
    save(
        "report",
        &json!({"passed":true,"identity_verified":false,"model_calls":0,"provider_cost_usd":0,"scope":"Spatial API only; not item finding or CEO qualification."}),
    );
    println!(
        "{}",
        json!({"passed":true,"native_image_region_evidence":evidence})
    );
}

#[test]
fn crop_preconditions_reuse_canonical_capture_sharing_without_inspection_or_tool_execution() {
    let (f, id, sha) = indexed_fixture();
    let registry = Registry::new();
    let args = json!({"op":"crop","capture_id":id,"source_actor":"Worker","image_index":0,"output":"crop.png"});
    let before: i64 = f
        .db()
        .query_row("SELECT COUNT(*) FROM audit", [], |row| row.get(0))
        .unwrap();
    let observed = registry
        .image_crop_preconditions(&f.authority, &f.actor("Reader"), &args)
        .unwrap();
    assert_eq!(observed["passed"], true);
    assert_eq!(observed["source"]["sha256"], sha);
    assert!(registry
        .image_crop_preconditions(&f.authority, &f.actor("Outsider"), &args)
        .is_err());
    assert!(!workspace(&f).join("crop.png").exists());
    let after: i64 = f
        .db()
        .query_row("SELECT COUNT(*) FROM audit", [], |row| row.get(0))
        .unwrap();
    assert_eq!(after, before);
}
