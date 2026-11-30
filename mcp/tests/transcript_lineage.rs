#![cfg(target_os = "macos")]
mod support;
use gents_local_mcp::{authority::Authority, governance, Registry};
use serde_json::{json, Value};
use std::path::Path;

#[test]
#[ignore = "explicit one-call local ASR/public-download lineage trial, not a CEO or accuracy qualification"]
fn real_download_asr_matching_checkpoint_and_export_share_current_source_lineage() {
    let model =
        std::env::var("GENTS_ASR_TRIAL_MODEL").expect("explicit installed ASR model required");
    let f = support::Fixture::new();
    let registry = Registry::new();
    let db = f.db();
    let mut policy = governance::load(&db, &f.scope.run.to_string())
        .unwrap()
        .unwrap();
    let old = policy.revision;
    policy.revision += 1;
    for access in [&mut policy.ceilings, &mut policy.grants] {
        access.get_mut("Worker").unwrap().tools.extend(
            [
                "public_media:download",
                "audio_transcribe",
                "transcription_models",
                "item_batch",
                "item_export",
                "table_document",
            ]
            .map(str::to_owned),
        );
        access
            .get_mut("Reader")
            .unwrap()
            .tools
            .extend(["transcript_match", "item_batch", "item_export"].map(str::to_owned));
    }
    governance::save(&db, &f.scope.run.to_string(), &policy, old).unwrap();
    let models = registry
        .call(&f.authority, &f.scope, "transcription_models", json!({}))
        .unwrap();
    assert!(models["value"]["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .any(|p| p["model_id"] == model
            && p["checkpoint_present"] == true
            && p["runtime_present"] == true));
    let intake = json!({"max_model_calls":1,"allowed_transcription_models":[model],"transcription_profile_sha256":models["value"]["profile_sha256"]});
    let encoded = intake.to_string();
    let digest = gents_local_mcp::digest(encoded.as_bytes());
    db.execute(
        "UPDATE jobs SET intake=?1,digest=?2,approval=?3 WHERE run_id=?4",
        rusqlite::params![
            encoded,
            digest,
            json!({"owner":f.scope.owner,"sha256":digest,"type":"local_operator_approval"})
                .to_string(),
            f.scope.run.to_string()
        ],
    )
    .unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let evidence = root
        .join("data/transcript-lineage-trials")
        .join(uuid::Uuid::new_v4().to_string());
    std::fs::create_dir_all(&evidence).unwrap();
    let workspace = f.authority.workspace(&f.scope).unwrap();
    std::fs::create_dir_all(&workspace).unwrap();
    let download = json!({"op":"download","url":"https://media.w3.org/2010/05/sintel/trailer.mp4","direct":true,"format":"mp4","max_bytes":8*1024*1024,"output":"source.mp4"});
    // This is a generic speech-lead fixture, not an item identity oracle.
    let csv = b"Query,Serial\nsomeone,00042\n";
    std::fs::write(workspace.join("inventory.csv"), csv).unwrap();
    let sources = [
        "mcp/tests/transcript_lineage.rs",
        "mcp/src/transcription.rs",
        "mcp/src/transcription/lineage.rs",
        "mcp/src/functions/transcript_match.rs",
        "mcp/src/public_capture.rs",
        "mcp/src/repository/entities.rs",
        "mcp/src/service/inference_allowance.rs",
        "mcp/media/transcribe.py",
        "scripts/public-media.mjs",
        "scripts/public-network.mjs",
        "config/transcription.local.json",
    ]
    .into_iter()
    .map(|p| {
        (
            p,
            gents_local_mcp::digest(&std::fs::read(root.join(p)).unwrap()),
        )
    })
    .collect::<std::collections::BTreeMap<_, _>>();
    save(
        &evidence,
        "criteria",
        &json!({"scope":"real public download, local ASR and deterministic matching in synthetic native control plane; no CEO execution or speech/item accuracy qualification","intake":intake,"policy":policy,"sources":sources,"test_binary_sha256":gents_local_mcp::digest(&std::fs::read(std::env::current_exe().unwrap()).unwrap()),"download":download,"expected_source_sha256":"b670602fa00934ca27c4351bb0efe7ea7a07fae57284e44226025eeed7c51254","inventory_sha256":gents_local_mcp::digest(csv),"start_ms":10000,"duration_ms":30000,"max_model_calls":1,"outer_deadline_seconds":300,"automatic_retry":false,"criteria":["current public download bytes match frozen source","one actual local ASR call, four native phases and one reservation","absolute nonzero-offset timestamps inside decoded media window","shared consumer obtains current native ASR and public-download lineage","legacy caption provenance flag stays false","ranking retains all supplied attributes as required and no identity/accuracy promotion","unresolved checkpoint and XLSX readback retain original serial"],"model_downloads":0,"cloud_inference_calls":0,"provider_cost_usd":0}),
    );
    eprintln!("Transcript lineage evidence: {}", evidence.display());
    let call = |scope: &gents_local_mcp::Scope, tool: &str, args: Value, label: &str| {
        let outcome = registry.call(&f.authority, scope, tool, args);
        save_audit(&f, &evidence);
        match outcome {
            Ok(value) => {
                save(&evidence, label, &value);
                value
            }
            Err(error) => {
                save(
                    &evidence,
                    &format!("{label}.failure"),
                    &json!({"error":error.to_string(),"automatic_retry":false}),
                );
                panic!("{label} failed: {error}");
            }
        }
    };
    let source = call(&f.scope, "public_media", download, "download");
    assert_eq!(source["value"]["kind"], "media_download");
    assert_eq!(
        source["value"]["artifact"]["sha256"],
        "b670602fa00934ca27c4351bb0efe7ea7a07fae57284e44226025eeed7c51254"
    );
    let asr = call(
        &f.scope,
        "audio_transcribe",
        json!({"path":"source.mp4","expected_sha256":source["value"]["artifact"]["sha256"],"model_id":model,"output":"transcript.json","start_ms":10000,"duration_ms":30000,"language":"en"}),
        "asr",
    );
    assert_eq!(asr["value"]["source_provenance_verified"], true);
    assert_eq!(
        asr["value"]["source_capture"]["capture_id"],
        source["value"]["capture_id"]
    );
    let transcript = std::fs::read(workspace.join("transcript.json")).unwrap();
    std::fs::write(evidence.join("transcript.json"), &transcript).unwrap();
    assert_eq!(
        gents_local_mcp::digest(&transcript),
        asr["value"]["artifact"]["sha256"]
    );
    let parsed: Value = serde_json::from_slice(&transcript).unwrap();
    let segments = parsed["segments"].as_array().unwrap();
    assert!(!segments.is_empty());
    let decoded_end = 10000 + asr["value"]["decoded_audio_ms"].as_u64().unwrap();
    assert!(segments
        .iter()
        .all(|s| s["start_ms"].as_u64().unwrap() >= 10000
            && s["end_ms"].as_u64().unwrap() <= decoded_end));
    call(
        &f.scope,
        "item_batch",
        json!({"op":"create","batch":"inventory","path":"inventory.csv","expected_sha256":gents_local_mcp::digest(csv)}),
        "inventory",
    );
    let reader = f.actor("Reader");
    let leads = call(
        &reader,
        "transcript_match",
        json!({"batch":"inventory","creator":"Worker","row_index":0,"path":"transcript.json","expected_sha256":asr["value"]["artifact"]["sha256"],"fields":["Query"]}),
        "leads",
    );
    assert_eq!(leads["value"]["transcript_native_lineage_verified"], true);
    assert_eq!(leads["value"]["transcript_provenance_verified"], false);
    assert_eq!(
        leads["value"]["transcript_lineage"]["source_provenance_verified"],
        true
    );
    assert_eq!(
        leads["value"]["transcript_lineage"]["source_capture"]["url"],
        source["value"]["url"]
    );
    assert_eq!(
        leads["value"]["transcript_lineage"]["call_id"],
        asr["value"]["call_id"]
    );
    assert_eq!(leads["value"]["identity_verified"], false);
    assert_eq!(leads["value"]["source_text_accuracy_verified"], false);
    assert_eq!(
        leads["value"]["all_supplied_attributes_still_required"],
        true
    );
    assert!(!leads["value"]["matches"].as_array().unwrap().is_empty());
    let claimed = call(
        &reader,
        "item_batch",
        json!({"op":"claim","batch":"inventory","creator":"Worker"}),
        "claim",
    );
    call(
        &reader,
        "item_batch",
        json!({"op":"record","batch":"inventory","creator":"Worker","row_index":0,"token":claimed["value"]["token"],"state":"unresolved","observed":{"Query":"someone","Serial":"00042"},"note":"Real ASR speech leads do not establish item identity or serial; no item image searched in this component trial.","evidence":[]}),
        "checkpoint",
    );
    let exported = call(
        &reader,
        "item_export",
        json!({"batch":"inventory","creator":"Worker","output":"results.xlsx"}),
        "export",
    );
    let table = call(
        &f.scope,
        "table_document",
        json!({"op":"read","path":"results.xlsx","expected_sha256":exported["value"]["artifact"]["sha256"]}),
        "readback",
    );
    let input: Value =
        serde_json::from_str(table["value"]["rows"][0]["input_preview"].as_str().unwrap()).unwrap();
    assert_eq!(input["Serial"], "00042");
    assert_eq!(
        table["value"]["rows"][0]["source_sha256"],
        gents_local_mcp::digest(csv)
    );
    assert_eq!(table["value"]["rows"][0]["state"], "unresolved");
    assert_eq!(table["value"]["rows"][0]["identity_verified"], false);
    assert_eq!(
        db.query_row(
            "SELECT COUNT(*) FROM inference_attempt_reservations",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        1
    );
    assert_eq!(
        db.query_row(
            "SELECT COUNT(*) FROM audit WHERE kind='native_inference_progress'",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        4
    );
    std::fs::copy(
        workspace.join("results.xlsx"),
        evidence.join("results.xlsx"),
    )
    .unwrap();
    save(
        &evidence,
        "passed",
        &json!({"passed":true,"actual_asr_calls":1,"reservation_count":1,"provider_cost_usd":0,"speech_accuracy_qualified":false,"identity_verified":false,"ceo_trial":false,"youtube_trial":false,"automatic_retry":false}),
    );
}

fn save(evidence: &Path, label: &str, value: &Value) {
    std::fs::write(
        evidence.join(format!("{label}.json")),
        serde_json::to_vec_pretty(value).unwrap(),
    )
    .unwrap();
}
fn save_audit(f: &support::Fixture, evidence: &Path) {
    let db = f.db();
    let mut statement = db
        .prepare("SELECT seq,kind,body FROM audit ORDER BY seq")
        .unwrap();
    let rows = statement.query_map([],|r|Ok(json!({"seq":r.get::<_,i64>(0)?,"kind":r.get::<_,String>(1)?,"body":serde_json::from_str::<Value>(&r.get::<_,String>(2)?).unwrap()}))).unwrap().collect::<Result<Vec<_>,_>>().unwrap();
    save(evidence, "audit", &json!(rows));
}
