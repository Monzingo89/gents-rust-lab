#![cfg(target_os = "macos")]
mod support;
use gents_local_mcp::{governance, Registry};
use serde_json::{json, Value};

fn grant(f: &support::Fixture) {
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
            .extend(["audio_transcribe".into(), "transcription_models".into()]);
    }
    governance::save(&db, &f.scope.run.to_string(), &policy, old).unwrap();
}
fn freeze(f: &support::Fixture, intake: Value) {
    let encoded = intake.to_string();
    let digest = gents_local_mcp::digest(encoded.as_bytes());
    f.db()
        .execute(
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
}
fn args() -> Value {
    json!({"path":"input.mp4","expected_sha256":gents_local_mcp::digest(b"synthetic decoder fixture"),"model_id":"whisper-tiny-cpu","output":"transcript.json","start_ms":0,"duration_ms":1000})
}
#[test]
fn discovery_and_transcription_require_current_separate_grants_and_frozen_ceilings() {
    let f = support::Fixture::new();
    let registry = Registry::new();
    assert!(registry
        .call(&f.authority, &f.scope, "transcription_models", json!({}))
        .is_err());
    assert!(registry
        .call(&f.authority, &f.scope, "audio_transcribe", args())
        .is_err());
    grant(&f);
    let models = registry
        .call(&f.authority, &f.scope, "transcription_models", json!({}))
        .unwrap();
    assert_eq!(models["value"]["loads_models"], false);
    assert_eq!(models["value"]["execution_authorized"], false);
    assert!(
        registry
            .runtime_requirements("audio_transcribe")
            .unwrap()
            .exclusive_local_model
    );
    assert!(
        !registry
            .runtime_requirements("transcription_models")
            .unwrap()
            .exclusive_local_model
    );
    let error = registry
        .call(&f.authority, &f.scope, "audio_transcribe", args())
        .unwrap_err();
    assert!(error.to_string().contains("owner-frozen"));
    let mut unknown = args();
    unknown["model_id"] = json!("model-created-profile");
    assert!(registry
        .call(&f.authority, &f.scope, "audio_transcribe", unknown)
        .unwrap_err()
        .to_string()
        .contains("unknown installed"));
    let mut injected = args();
    injected["python"] = json!("/arbitrary");
    assert!(registry
        .call(&f.authority, &f.scope, "audio_transcribe", injected)
        .is_err());
    assert_eq!(
        f.db()
            .query_row(
                "SELECT COUNT(*) FROM audit WHERE kind='mcp_tool_dispatch'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
        0
    );
}
#[test]
fn changed_sources_existing_or_frozen_outputs_and_unapproved_models_do_not_dispatch() {
    let f = support::Fixture::new();
    grant(&f);
    let registry = Registry::new();
    let models = registry
        .call(&f.authority, &f.scope, "transcription_models", json!({}))
        .unwrap();
    let intake = json!({"allowed_transcription_models":["whisper-tiny-cpu"],"transcription_profile_sha256":models["value"]["profile_sha256"],"max_model_calls":1});
    freeze(&f, intake.clone());
    let folder = f
        .root
        .join("data/companies/fixture/runs")
        .join(f.scope.run.to_string())
        .join("workspace");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("input.mp4"), b"changed source").unwrap();
    assert!(registry
        .call(&f.authority, &f.scope, "audio_transcribe", args())
        .unwrap_err()
        .to_string()
        .contains("source changed"));
    std::fs::write(folder.join("transcript.json"), b"preserve existing").unwrap();
    assert!(registry
        .call(&f.authority, &f.scope, "audio_transcribe", args())
        .unwrap_err()
        .to_string()
        .contains("exists"));
    std::fs::remove_file(folder.join("transcript.json")).unwrap();
    let mut frozen = intake.clone();
    frozen["ceo_source_files"] = json!([{"path":"transcript.json"}]);
    freeze(&f, frozen);
    assert!(registry
        .call(&f.authority, &f.scope, "audio_transcribe", args())
        .unwrap_err()
        .to_string()
        .contains("frozen owner"));
    let mut denied = intake.clone();
    denied["allowed_transcription_models"] = json!([]);
    freeze(&f, denied);
    assert!(registry
        .call(&f.authority, &f.scope, "audio_transcribe", args())
        .unwrap_err()
        .to_string()
        .contains("owner-frozen"));
    assert_eq!(
        f.db()
            .query_row(
                "SELECT COUNT(*) FROM audit WHERE kind='mcp_tool_dispatch'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
        0
    );
}

#[test]
#[ignore = "one explicit frozen real local ASR trial; requires cached checkpoint/runtime and source environment"]
fn real_offline_asr_one_frozen_attempt() {
    let source = std::path::PathBuf::from(
        std::env::var_os("GENTS_ASR_TRIAL_SOURCE").expect("explicit source required"),
    );
    let bytes = std::fs::read(&source).unwrap();
    let sha = gents_local_mcp::digest(&bytes);
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let evidence = root
        .join("data/transcription-trials")
        .join(uuid::Uuid::new_v4().to_string());
    std::fs::create_dir_all(&evidence).unwrap();
    let f = support::Fixture::new();
    grant(&f);
    let registry = Registry::new();
    let models = registry
        .call(&f.authority, &f.scope, "transcription_models", json!({}))
        .unwrap();
    let intake = json!({"allowed_transcription_models":["whisper-tiny-cpu"],"transcription_profile_sha256":models["value"]["profile_sha256"],"max_model_calls":1});
    let criteria = json!({"scope":"One actual offline ASR operation on an existing public-source video, not a CEO trial or accuracy qualification","source_sha256":sha,"source_bytes":bytes.len(),"model_id":"whisper-tiny-cpu","intake":intake,"start_ms":0,"duration_ms":30000,"criteria":["nonempty validated timestamp transcript","all four actual worker phases retained","one durable run-wide model reservation","new artifact hash matches native receipt","generated_unverified and accuracy false"],"expected_inference_calls":1,"maximum_attempts":1,"cloud_calls":0,"downloads":0});
    std::fs::write(
        evidence.join("criteria.json"),
        serde_json::to_vec_pretty(&criteria).unwrap(),
    )
    .unwrap();
    freeze(&f, intake);
    let folder = f
        .root
        .join("data/companies/fixture/runs")
        .join(f.scope.run.to_string())
        .join("workspace");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("input.mp4"), bytes).unwrap();
    let request = json!({"path":"input.mp4","expected_sha256":sha,"model_id":"whisper-tiny-cpu","output":"transcript.json","start_ms":0,"duration_ms":30000,"language":"en"});
    let outcome = registry.call(&f.authority, &f.scope, "audio_transcribe", request);
    let db = f.db();
    let mut statement = db
        .prepare("SELECT kind,body FROM audit ORDER BY seq")
        .unwrap();
    let audit=statement.query_map([],|r|Ok(json!({"kind":r.get::<_,String>(0)?,"body":serde_json::from_str::<Value>(&r.get::<_,String>(1)?).unwrap()}))).unwrap().collect::<Result<Vec<_>,_>>().unwrap();
    std::fs::write(
        evidence.join("audit.json"),
        serde_json::to_vec_pretty(&audit).unwrap(),
    )
    .unwrap();
    eprintln!("ASR trial evidence: {}", evidence.display());
    let receipt = match outcome {
        Ok(value) => value,
        Err(error) => {
            std::fs::write(
                evidence.join("failure.json"),
                json!({"error":error.to_string(),"automatic_retry":false}).to_string(),
            )
            .unwrap();
            panic!("ASR trial failed: {error}");
        }
    };
    std::fs::write(
        evidence.join("receipt.json"),
        serde_json::to_vec_pretty(&receipt).unwrap(),
    )
    .unwrap();
    let transcript = std::fs::read(folder.join("transcript.json")).unwrap();
    assert_eq!(
        gents_local_mcp::digest(&transcript),
        receipt["value"]["artifact"]["sha256"]
    );
    let progress = audit
        .iter()
        .filter(|event| event["kind"] == "native_inference_progress")
        .collect::<Vec<_>>();
    assert_eq!(progress.len(), 4);
    assert_eq!(progress[0]["body"]["stage"], "decode_started");
    assert_eq!(progress[3]["body"]["stage"], "inference_completed");
    assert_eq!(
        db.query_row(
            "SELECT COUNT(*) FROM inference_attempt_reservations",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        1
    );
    assert_eq!(receipt["value"]["generated_unverified"], true);
    assert_eq!(receipt["value"]["source_text_accuracy_verified"], false);
    assert!(receipt["value"]["segments"].as_u64().unwrap() > 0);
    std::fs::write(evidence.join("transcript.json"), transcript).unwrap();
    std::fs::write(evidence.join("passed.json"),json!({"passed":true,"model_calls":1,"provider_cost_usd":0,"accuracy_qualified":false,"ceo_trial":false}).to_string()).unwrap();
}
