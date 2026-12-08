use super::*;
use crate::{
    authority::Authority,
    governance,
    service::{
        audit::{AuditSink, SqliteAudit},
        inference_allowance,
    },
    test_support::Fixture,
    Scope,
};
use uuid::Uuid;

fn freeze(f: &Fixture, intake: &Value) {
    let encoded = intake.to_string();
    let sha = crate::digest(encoded.as_bytes());
    f.db()
        .execute(
            "UPDATE jobs SET intake=?1,digest=?2,approval=?3 WHERE run_id=?4",
            params![
                encoded,
                sha,
                json!({"owner":f.scope.owner,"sha256":sha,"type":"local_operator_approval"})
                    .to_string(),
                f.scope.run.to_string()
            ],
        )
        .unwrap();
}
fn file(f: &Fixture, name: &str) -> std::path::PathBuf {
    f.authority.workspace(&f.scope).unwrap().join(name)
}
fn fixture() -> (Fixture, Value) {
    let f = Fixture::new();
    let directory = file(&f, "");
    std::fs::create_dir_all(directory).unwrap();
    std::fs::write(
        file(&f, "source.mp4"),
        b"synthetic media; no decoder or inference",
    )
    .unwrap();
    let transcript =
        json!({"segments":[{"start_ms":10000,"end_ms":12000,"text":"Omega silver 00042"}]})
            .to_string();
    std::fs::write(file(&f, "transcript.json"), transcript).unwrap();
    // A historical profile need not remain installed to read native lineage.
    let intake = json!({"max_model_calls":4,"allowed_transcription_models":["retired-test-asr"],"transcription_profile_sha256":crate::digest(b"historical synthetic profile")});
    freeze(&f, &intake);
    let result = json!({"tool":"audio_transcribe","call_id":Uuid::new_v4(),"model_id":"retired-test-asr","model_sha256":crate::digest(b"synthetic checkpoint"),"profile_sha256":intake["transcription_profile_sha256"],
        "source_path":"source.mp4","source_sha256":crate::digest(&std::fs::read(file(&f,"source.mp4")).unwrap()),"artifact":{"path":"transcript.json","sha256":crate::digest(&std::fs::read(file(&f,"transcript.json")).unwrap())},
        "segments":1,"start_ms":10000,"requested_duration_ms":30000,"decoded_audio_ms":29983,"sample_rate":16000,"channels":1,"endpoint_tolerance_ms":20,"timestamp_estimates":true,"timestamp_basis":"source_media_ms",
        "source_provenance_verified":false,"source_capture":null,"source_text_accuracy_verified":false,"identity_verified":false,"generated_unverified":true,"model_calls":1});
    (f, result)
}
fn args(result: &Value) -> Value {
    json!({"path":result["source_path"],"expected_sha256":result["source_sha256"],"output":result["artifact"]["path"],"start_ms":result["start_ms"],"duration_ms":result["requested_duration_ms"],"model_id":result["model_id"]})
}
/// Synthetic native publication for boundary tests, never an inference claim.
fn publish(f: &Fixture, scope: &Scope, result: &Value) {
    let mut db = f.db();
    let tx = db.transaction().unwrap();
    inference_allowance::reserve_in(
        &tx,
        &scope.owner,
        scope.run,
        Uuid::parse_str(result["call_id"].as_str().unwrap()).unwrap(),
        (&scope.actor, "audio_transcribe"),
    )
    .unwrap()
    .unwrap();
    let policy = governance::load(&tx, &scope.run.to_string())
        .unwrap()
        .unwrap();
    let context = ToolContext {
        authority: &f.authority,
        scope,
        policy: &policy,
        db: &tx,
    };
    let args = args(result);
    retain(&Engine::default(), &context, &args, result).unwrap();
    let receipt = crate::service::rpc::native_receipt(
        scope,
        "audio_transcribe",
        &crate::digest(args.to_string().as_bytes()),
        result,
        policy.revision,
        false,
    )
    .unwrap();
    SqliteAudit
        .record(&tx, scope.run, "mcp_tool_call", &receipt)
        .unwrap();
    tx.commit().unwrap();
}
fn read(f: &Fixture, scope: &Scope, result: &Value) -> Result<Option<Value>> {
    let db = f.authority.open(scope)?;
    let policy = governance::load(&db, &scope.run.to_string())?.unwrap();
    let context = ToolContext {
        authority: &f.authority,
        scope,
        policy: &policy,
        db: &db,
    };
    let transcript = Transcript::from_json(&std::fs::read(file(f, "transcript.json"))?)?;
    for_artifact(
        &Engine::default(),
        &context,
        "transcript.json",
        result["artifact"]["sha256"].as_str().unwrap(),
        &transcript,
    )
}

fn download_parent(f: &Fixture, scope: &Scope, result: &mut Value) {
    use crate::repository::entities::PublicCapture;
    let db = f.db();
    let policy = governance::load(&db, &scope.run.to_string())
        .unwrap()
        .unwrap();
    let metadata = json!({"synthetic_fixture":true}).to_string();
    let metadata_sha = crate::digest(metadata.as_bytes());
    let id = Uuid::new_v4().to_string();
    let args_sha = crate::digest(b"synthetic public download request");
    let published = json!({"capture_id":id,"source_tool":"public_media","kind":"media_download","url":"https://example.org/synthetic.mp4","metadata_sha256":metadata_sha,"artifact":{"path":result["source_path"],"sha256":result["source_sha256"]}});
    let result_sha = crate::digest(published.to_string().as_bytes());
    Engine::default()
        .repository::<PublicCapture>(&db)
        .insert(&PublicCapture {
            run_id: scope.run.to_string(),
            actor: scope.actor.clone(),
            id: id.clone(),
            epoch: policy.revision as i64,
            tool: "public_media".into(),
            args_sha: args_sha.clone(),
            result_sha: result_sha.clone(),
            path: result["source_path"].as_str().unwrap().into(),
            sha256: result["source_sha256"].as_str().unwrap().into(),
            metadata_json: metadata,
            metadata_sha,
            result_json: published.to_string(),
            created: 0,
        })
        .unwrap();
    let receipt = crate::service::rpc::native_receipt(
        scope,
        "public_media",
        &args_sha,
        &published,
        policy.revision,
        false,
    )
    .unwrap();
    SqliteAudit
        .record(&db, scope.run, "mcp_tool_call", &receipt)
        .unwrap();
    result["source_capture"] =
        json!({"actor":scope.actor,"capture_id":id,"result_sha256":result_sha});
    result["source_provenance_verified"] = json!(true);
}

#[test]
fn current_native_download_parent_is_required_for_public_source_attribution() {
    for fault in ["none", "receipt", "reference", "unshared"] {
        let (f, mut result) = fixture();
        let parent_scope = if fault == "unshared" {
            f.actor("Outsider")
        } else {
            f.scope.clone()
        };
        download_parent(&f, &parent_scope, &mut result);
        if fault == "reference" {
            result["source_capture"]["result_sha256"] = json!("0".repeat(64));
        }
        publish(&f, &f.scope, &result);
        if fault == "receipt" {
            f.db()
                .execute(
                    "DELETE FROM audit WHERE json_extract(body,'$.tool')='public_media'",
                    [],
                )
                .unwrap();
        }
        let found = read(&f, &f.actor("Reader"), &result);
        if fault == "none" {
            let value = found.unwrap().unwrap();
            assert_eq!(value["source_provenance_verified"], true);
            assert_eq!(
                value["source_capture"]["url"],
                "https://example.org/synthetic.mp4"
            );
            assert_eq!(value["source_capture"]["sha256"], result["source_sha256"]);
            assert_eq!(value["source_text_accuracy_verified"], false);
            assert_eq!(value["identity_verified"], false);
        } else {
            assert!(found.is_err(), "{fault}");
        }
    }
}

#[test]
fn derivation_insert_obeys_the_existing_callers_rollback() {
    let (f, result) = fixture();
    let mut db = f.db();
    let tx = db.transaction().unwrap();
    let policy = governance::load(&tx, &f.scope.run.to_string())
        .unwrap()
        .unwrap();
    let context = ToolContext {
        authority: &f.authority,
        scope: &f.scope,
        policy: &policy,
        db: &tx,
    };
    retain(&Engine::default(), &context, &args(&result), &result).unwrap();
    assert_eq!(
        tx.query_row("SELECT COUNT(*) FROM mcp_transcriptions_v1", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        1
    );
    tx.rollback().unwrap();
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM mcp_transcriptions_v1", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
}

#[test]
fn historical_authorized_lineage_is_read_without_model_load_or_extra_reservation() {
    let (f, result) = fixture();
    publish(&f, &f.scope, &result);
    let found = read(&f, &f.actor("Reader"), &result).unwrap().unwrap();
    assert_eq!(found["native_binding_verified"], true);
    assert_eq!(found["start_ms"], 10000);
    assert_eq!(found["timestamp_basis"], "source_media_ms");
    assert_eq!(found["generated_unverified"], true);
    assert_eq!(found["source_provenance_verified"], false);
    assert_eq!(found["source_text_accuracy_verified"], false);
    assert_eq!(found["identity_verified"], false);
    assert!(found["source_capture"].is_null());
    assert_eq!(
        f.db()
            .query_row(
                "SELECT COUNT(*) FROM inference_attempt_reservations",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
        1
    );
}

#[test]
fn newer_unshared_producer_does_not_mask_accessible_lineage() {
    let (f, result) = fixture();
    publish(&f, &f.scope, &result);
    let mut other = result.clone();
    other["call_id"] = json!(Uuid::new_v4());
    publish(&f, &f.actor("Outsider"), &other);
    f.db()
        .execute(
            "UPDATE mcp_transcriptions_v1 SET created=created+1000 WHERE actor='Outsider'",
            [],
        )
        .unwrap();
    let found = read(&f, &f.actor("Reader"), &result).unwrap().unwrap();
    assert_eq!(found["actor"], "Worker");
    assert_eq!(found["call_id"], result["call_id"]);
    let db = f.db();
    db.execute(
        "DELETE FROM mcp_transcriptions_v1 WHERE actor='Outsider'",
        [],
    )
    .unwrap();
    assert!(read(&f, &f.actor("Outsider"), &result).unwrap().is_none());
}

#[test]
fn known_lineage_requires_unchanged_bytes_receipt_reservation_and_owner_intake() {
    for fault in [
        "source",
        "transcript",
        "result_hash",
        "receipt",
        "reservation",
        "intake",
        "approval",
        "model_scope",
    ] {
        let (f, result) = fixture();
        publish(&f, &f.scope, &result);
        let db = f.db();
        match fault {
            "source" => std::fs::write(file(&f, "source.mp4"), b"changed").unwrap(),
            "transcript" => std::fs::write(
                file(&f, "transcript.json"),
                br#"{"segments":[{"start_ms":10000,"end_ms":12000,"text":"altered content"}]}"#,
            )
            .unwrap(),
            "result_hash" => {
                db.execute("UPDATE mcp_transcriptions_v1 SET result_json='{}'", [])
                    .unwrap();
            }
            "receipt" => {
                db.execute("DELETE FROM audit WHERE kind='mcp_tool_call'", [])
                    .unwrap();
            }
            "reservation" => {
                db.execute("DELETE FROM inference_attempt_reservations", [])
                    .unwrap();
            }
            "intake" => {
                db.execute("UPDATE jobs SET intake='{}'", []).unwrap();
            }
            "approval" => {
                db.execute("UPDATE jobs SET approval=NULL", []).unwrap();
            }
            "model_scope" => freeze(
                &f,
                &json!({"max_model_calls":4,"allowed_transcription_models":[],"transcription_profile_sha256":result["profile_sha256"]}),
            ),
            _ => unreachable!(),
        }
        assert!(read(&f, &f.scope, &result).is_err(), "{fault}");
    }
}

#[test]
fn recomputed_record_hash_cannot_replace_the_canonical_result_receipt() {
    let (f, mut result) = fixture();
    publish(&f, &f.scope, &result);
    result["start_ms"] = json!(9999);
    let encoded = result.to_string();
    f.db()
        .execute(
            "UPDATE mcp_transcriptions_v1 SET result_json=?1,result_sha=?2",
            params![encoded, crate::digest(encoded.as_bytes())],
        )
        .unwrap();
    assert!(read(&f, &f.scope, &result)
        .unwrap_err()
        .to_string()
        .contains("canonical ASR"));
}

#[test]
fn new_policy_epoch_and_other_runs_do_not_adopt_old_lineage() {
    let (f, result) = fixture();
    publish(&f, &f.scope, &result);
    let db = f.db();
    let mut policy = governance::load(&db, &f.scope.run.to_string())
        .unwrap()
        .unwrap();
    let old = policy.revision;
    policy.revision += 1;
    governance::save(&db, &f.scope.run.to_string(), &policy, old).unwrap();
    assert!(read(&f, &f.scope, &result).unwrap().is_none());
    let scope = Scope {
        run: Uuid::new_v4(),
        ..f.scope.clone()
    };
    db.execute("INSERT INTO jobs(run_id,digest,approval,state,intake) SELECT ?1,digest,approval,state,intake FROM jobs WHERE run_id=?2",params![scope.run.to_string(),f.scope.run.to_string()]).unwrap();
    policy.revision = 1;
    governance::save(&db, &scope.run.to_string(), &policy, 0).unwrap();
    assert!(read(&f, &scope, &result).unwrap().is_none());
}

#[test]
fn absolute_source_timestamps_are_validated_without_adding_the_offset_twice() {
    let (f, result) = fixture();
    let original = std::fs::read(file(&f, "transcript.json")).unwrap();
    let transcript = Transcript::from_json(&original).unwrap();
    validate_window(&args(&result), &result, &transcript).unwrap();
    assert_eq!(transcript.segments[0].start_ms, 10000);
    for changed in [
        json!({"segments":[{"start_ms":0,"end_ms":2000,"text":"relative time is invalid here"}]}),
        json!({"segments":[{"start_ms":39980,"end_ms":40000,"text":"past actual decoded endpoint"}]}),
        json!({"segments":[]}),
    ] {
        let transcript = Transcript::from_json(changed.to_string().as_bytes()).unwrap();
        assert!(validate_window(&args(&result), &result, &transcript).is_err());
    }
    for (key, value) in [
        ("decoded_audio_ms", json!(0)),
        ("decoded_audio_ms", json!(30021)),
        ("sample_rate", json!(8000)),
        ("channels", json!(2)),
        ("timestamp_estimates", json!(false)),
    ] {
        let mut invalid = result.clone();
        invalid[key] = value;
        assert!(
            validate_window(&args(&result), &invalid, &transcript).is_err(),
            "{key}"
        );
    }
}

#[cfg(target_os = "macos")]
#[test]
fn scoped_inventory_matching_reports_asr_lineage_separately_from_public_captions() {
    let (f, result) = fixture();
    let db = f.db();
    let mut policy = governance::load(&db, &f.scope.run.to_string())
        .unwrap()
        .unwrap();
    let old = policy.revision;
    policy.revision += 1;
    for access in [&mut policy.ceilings, &mut policy.grants] {
        for actor in ["Worker", "Reader", "Outsider"] {
            access
                .get_mut(actor)
                .unwrap()
                .tools
                .extend(["item_batch".into(), "transcript_match".into()]);
        }
    }
    governance::save(&db, &f.scope.run.to_string(), &policy, old).unwrap();
    publish(&f, &f.scope, &result);
    let registry = crate::Registry::new();
    let csv = b"Name,Serial\nOmega silver,00042\n";
    std::fs::write(file(&f, "inventory.csv"), csv).unwrap();
    for actor in ["Worker", "Outsider"] {
        registry.call(&f.authority,&f.actor(actor),"item_batch",json!({"op":"create","batch":"inventory","path":"inventory.csv","expected_sha256":crate::digest(csv)})).unwrap();
    }
    let args = json!({"batch":"inventory","creator":"Worker","row_index":0,"path":"transcript.json","expected_sha256":result["artifact"]["sha256"]});
    let found = registry
        .call(
            &f.authority,
            &f.actor("Reader"),
            "transcript_match",
            args.clone(),
        )
        .unwrap();
    let value = &found["value"];
    assert_eq!(value["matches"][0]["start_ms"], 10000);
    assert_eq!(value["transcript_provenance_verified"], false);
    assert!(value["transcript_capture"].is_null());
    assert_eq!(value["transcript_native_lineage_verified"], true);
    assert_eq!(value["transcript_lineage"]["kind"], "local_asr");
    assert_eq!(value["model_calls"], 0);
    assert_eq!(value["identity_verified"], false);
    assert_eq!(value["source_text_accuracy_verified"], false);
    assert_eq!(value["all_supplied_attributes_still_required"], true);
    assert!(registry
        .call(
            &f.authority,
            &f.actor("Outsider"),
            "transcript_match",
            args.clone()
        )
        .is_err());
    let mut own = args;
    own["creator"] = json!("Outsider");
    let unshared = registry
        .call(&f.authority, &f.actor("Outsider"), "transcript_match", own)
        .unwrap();
    assert_eq!(
        unshared["value"]["transcript_native_lineage_verified"],
        false
    );
    assert_eq!(
        unshared["value"]["transcript_lineage"]["kind"],
        "unverified_file"
    );
    assert_eq!(
        f.db()
            .query_row(
                "SELECT COUNT(*) FROM inference_attempt_reservations",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
        1
    );
}
