//! Explicit simulated model receipts; not native task competence evidence.
use super::*;

#[tokio::test]
async fn review_admission_retains_normalized_owner_context_and_input_identities() {
    let root = std::env::temp_dir().join(format!("review-inputs-{}", Uuid::new_v4()));
    crate::company::operation(
        &root,
        "fixture",
        "owner",
        &json!({"op":"register","name":"SIMULATED input handoff"}),
    )
    .unwrap();
    let mut config: crate::Config = serde_json::from_slice(
        &std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../config/mock.json"),
        )
        .unwrap(),
    )
    .unwrap();
    config.planning_model_policy = Some(serde_json::from_value(json!({"failures_before_next":2,"candidates":[{"id":"first","model":{"provider":"local","model":"SIMULATED missing CEO","path":"models/not-present-ceo.gguf"},"sha256":"b".repeat(64),"minimum_memory_mib":512},{"id":"judge","model":{"provider":"local","model":"SIMULATED missing judge","path":"models/not-present-judge.gguf"},"sha256":"c".repeat(64),"minimum_memory_mib":512}]})).unwrap());
    let planning = Uuid::new_v4();
    let task = gents_local_mcp::task_engine::contracts::TaskRequest::from_input(serde_json::from_value(json!({"original_ask":"Summarize the supplied memo","supplied_context":{"memo":"Synthetic retained owner context"},"proposed_acceptance":["Keep the owner's criterion"],"constraints":["Use only the memo"]})).unwrap()).unwrap();
    let session = json!({"id":planning,"revision":1,"status":"ready","task_request":task,"messages":[{"role":"user","message":"Summarize the supplied memo"},{"role":"user","kind":"planning_repair","message":"SIMULATED diagnostic, not an owner fact"}],"planning_constraints":{"tool_ceiling":[]},"source_inputs":[{"id":"input","tool":"table_read_json","arguments":{"private":"RAW_SOURCE_VALUE"}}],"source_files":[{"id":"memo","path":"memo.json","sha256":"d".repeat(64),"bytes":8}],"owned_invocations":[],"proposal":{"status":"ready","question":"","definition_of_done":["Keep the owner's criterion"],"assignments":[{"actor":config.agents[0].id,"task":"Summarize supplied text","tools":[],"acceptance":["Keep the owner's criterion"]}],"native_contracts":{"sources":[],"artifacts":[]}}});
    let db = crate::company::connect(&root, "fixture", "owner", false).unwrap();
    db.execute_batch(
        "CREATE TABLE ceo_planning(id TEXT PRIMARY KEY,revision INTEGER,state TEXT,body TEXT)",
    )
    .unwrap();
    db.execute(
        "INSERT INTO ceo_planning VALUES(?1,1,'ready',?2)",
        rusqlite::params![planning.to_string(), session.to_string()],
    )
    .unwrap();
    let app = crate::ceo_planning::test_app(&root, &config);
    let result = assess(
        &app,
        &root,
        "fixture",
        "owner",
        planning,
        Uuid::new_v4(),
        json!({"expected_revision":1,"speed":"patient","maximum_elapsed_seconds":300}),
    )
    .await
    .unwrap();
    assert_eq!(
        result["status"], "failed",
        "missing model cannot become a simulated success"
    );
    assert_eq!(
        result["context"]["planning_inputs"]["task_request"],
        crate::ceo_planning::task_context(&session)
    );
    assert_eq!(
        result["context"]["planning_inputs"]["source_files"],
        session["source_files"]
    );
    assert_eq!(
        result["context"]["planning_inputs"]["planning_constraints"],
        session["planning_constraints"]
    );
    assert_eq!(
        result["context"]["planning_inputs"]["source_inputs"][0]["arguments_sha256"],
        gents_local_mcp::digest(
            session["source_inputs"][0]["arguments"]
                .to_string()
                .as_bytes()
        )
    );
    assert!(!result["context"].to_string().contains("RAW_SOURCE_VALUE"));
    assert_eq!(result["context"]["user_brief"].as_array().unwrap().len(), 1);
    assert!(result["receipts"].as_object().unwrap().is_empty());
    assert_eq!(result["execution_authorized"], false);
    drop(app);
    drop(db);
    std::fs::remove_dir_all(root).unwrap();
}
use std::sync::{
    atomic::{AtomicU64, AtomicUsize, Ordering},
    Arc,
};

#[test]
fn review_brief_uses_owner_requirements_and_excludes_repair_diagnostics() {
    let original = "Use these exact inputs:\n    A = 2\n    B = 3";
    let clarification = "Publish only allocation.json. Report in the final message.";
    let session = json!({"messages":[
        {"role":"user","message":original},
        {"role":"ceo","message":{"status":"ready","question":"","invented":"not owner facts"}},
        {"role":"user","kind":"planning_repair","message":"Rejected old staffing needs a producer."},
        {"role":"user","kind":"requirements","message":clarification},
        {"role":"user","kind":"planning_repair","message":"Fix the prior native projection."}
    ]});
    assert_eq!(
        crate::ceo_contracts::owner_facts(&session),
        format!("{original}\n{clarification}")
    );
    assert_eq!(
        user_brief(&session),
        json!([{"role":"user","message":original},{"role":"user","message":clarification}])
    );
    let planning = crate::ceo_planning::planning_conversation(&session);
    assert_eq!(planning[1]["kind"], "planning_repair");
    assert_eq!(
        planning[1]["message"],
        "Rejected old staffing needs a producer."
    );
}

#[test]
fn repair_feedback_requires_current_proposal_policy_owner_and_native_bindings() {
    let root = std::env::temp_dir().join(format!("architecture-feedback-{}", Uuid::new_v4()));
    crate::company::operation(
        &root,
        "fixture",
        "owner",
        &json!({"op":"register","name":"Feedback fixture"}),
    )
    .unwrap();
    let planning = Uuid::new_v4();
    let id = Uuid::new_v4();
    let model_policy:crate::planning_models::Policy=serde_json::from_value(json!({"failures_before_next":2,"candidates":[{"id":"first","model":{"provider":"local","model":"first","path":"models/first.gguf"},"sha256":"b".repeat(64),"minimum_memory_mib":512},{"id":"second","model":{"provider":"local","model":"second","path":"models/second.gguf"},"sha256":"c".repeat(64),"minimum_memory_mib":512}]})).unwrap();
    let policy = model_policy.digest().unwrap();
    let proposal = json!({"status":"ready","question":"","definition_of_done":["Preserve the full original objective"],"assignments":[{"actor":"A","tools":[],"task":"Unverified previous plan","acceptance":["Original criterion"]}]});
    assert!(
        repair_feedback(&root, "fixture", "owner", planning, 2, &proposal, &policy)
            .unwrap()
            .is_none()
    );
    let db = crate::company::connect(&root, "fixture", "owner", false).unwrap();
    let installed: bool = db
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE name='architecture_assessments')",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(!installed);
    db.execute_batch("CREATE TABLE architecture_assessments(id TEXT PRIMARY KEY,planning_id TEXT,state TEXT,body TEXT,sha256 TEXT)").unwrap();
    let recommendation =
        json!({"architecture":"ordered","agent_count":1,"rationale":"SIMULATED recommendation"});
    let review = json!({"verdict":"revise","architecture":"ordered","agent_count":2,"rationale":"SIMULATED diagnostic: reconsider the evidence producer order"});
    let reply = |value: &Value| json!({"text":value.to_string(),"usage":{"input":10,"output":5,"cost_usd":0.0,"source":"SIMULATED"},"latency_ms":1,"local_execution":{"finish_reason":"stop","task_input_sha256":"d".repeat(64),"backend_pid":1,"port":1,"dispatched_at_ms":1,"received_at_ms":2}});
    let original = json!({"id":id,"planning_id":planning,"status":"review_required","request":{"expected_revision":2},"context":{"proposal":proposal,"proposal_sha256":crate::company_factory::digest(&proposal).unwrap(),"available_actors":["A","B"]},"models":{"policy_sha256":policy,"ceo":{"sha256":"b".repeat(64)},"judge":{"sha256":"c".repeat(64)}},"recommendation":recommendation,"review":review,"dispatch":{"ceo":{"packet_sha256":"d".repeat(64)},"judge":{"packet_sha256":"d".repeat(64)}},"receipts":{"ceo":{"accepted_protocol":true,"reply":reply(&recommendation)},"judge":{"accepted_protocol":true,"reply":reply(&review)}},"execution_authorized":false,"task_accepted":false});
    let store = |record: &Value| {
        let encoded = record.to_string();
        db.execute(
            "INSERT OR REPLACE INTO architecture_assessments VALUES(?1,?2,?3,?4,?5)",
            rusqlite::params![
                id.to_string(),
                planning.to_string(),
                record["status"].as_str(),
                encoded,
                gents_local_mcp::digest(encoded.as_bytes())
            ],
        )
        .unwrap();
    };
    store(&original);
    let feedback = repair_feedback(&root, "fixture", "owner", planning, 2, &proposal, &policy)
        .unwrap()
        .unwrap();
    assert_eq!(feedback["assessment_id"], id.to_string());
    assert_eq!(feedback["previous_proposal"], proposal);
    assert_eq!(feedback["independent_review"], review);
    assert_eq!(feedback["execution_authorized"], false);
    assert!(repair_feedback(&root, "fixture", "other", planning, 2, &proposal, &policy).is_err());
    for (p, r, spec, pin) in [
        (Uuid::new_v4(), 2, proposal.clone(), policy.clone()),
        (planning, 3, proposal.clone(), policy.clone()),
        (planning, 2, json!({"different":"proposal"}), policy.clone()),
        (planning, 2, proposal.clone(), "f".repeat(64)),
    ] {
        assert!(
            repair_feedback(&root, "fixture", "owner", p, r, &spec, &pin)
                .unwrap()
                .is_none()
        );
    }
    let planning_call = json!({"revision":2,"status":"ready","model":"first","planning_model_selection":{"policy_sha256":policy,"candidate_id":"first","weight_sha256":"b".repeat(64)},"response":{"message":proposal},"usage":original["receipts"]["ceo"]["reply"]["usage"],"latency_ms":1,"local_execution":original["receipts"]["ceo"]["reply"]["local_execution"]});
    for _ in 0..2 {
        db.execute(
            "INSERT INTO audit(run_id,kind,body,created) VALUES(?1,'ceo_planning_completed',?2,1)",
            rusqlite::params![planning.to_string(), planning_call.to_string()],
        )
        .unwrap();
    }
    let evidence =
        reviewed_revisions(&root, "fixture", "owner", planning, 1, &model_policy).unwrap();
    assert_eq!(evidence.len(), 1);
    assert_eq!(evidence[0]["planning_revision"], 2);
    assert!(
        reviewed_revisions(&root, "fixture", "owner", planning, 3, &model_policy)
            .unwrap()
            .is_empty()
    );
    let next_id = Uuid::new_v4();
    let mut next_review = original.clone();
    next_review["id"] = json!(next_id);
    next_review["request"]["expected_revision"] = json!(3);
    let encoded = next_review.to_string();
    db.execute(
        "INSERT INTO architecture_assessments VALUES(?1,?2,'review_required',?3,?4)",
        rusqlite::params![
            next_id.to_string(),
            planning.to_string(),
            encoded,
            gents_local_mcp::digest(encoded.as_bytes())
        ],
    )
    .unwrap();
    let mut next_call = planning_call.clone();
    next_call["revision"] = json!(3);
    db.execute(
        "INSERT INTO audit(run_id,kind,body,created) VALUES(?1,'ceo_planning_completed',?2,1)",
        rusqlite::params![planning.to_string(), next_call.to_string()],
    )
    .unwrap();
    let next_seq = db.last_insert_rowid();
    assert_eq!(
        reviewed_revisions(&root, "fixture", "owner", planning, 1, &model_policy)
            .unwrap()
            .len(),
        1,
        "A copied native call cannot count as a new planning failure"
    );
    next_call["local_execution"]["dispatched_at_ms"] = json!(3);
    next_call["local_execution"]["received_at_ms"] = json!(4);
    db.execute(
        "UPDATE audit SET body=?1 WHERE seq=?2",
        rusqlite::params![next_call.to_string(), next_seq],
    )
    .unwrap();
    assert_eq!(
        reviewed_revisions(&root, "fixture", "owner", planning, 1, &model_policy)
            .unwrap()
            .len(),
        2,
        "Distinct completed native revisions may count even when their proposals repeat"
    );
    assert_eq!(
        reviewed_revisions(&root, "fixture", "owner", planning, 3, &model_policy)
            .unwrap()
            .len(),
        1,
        "The current native phase excludes earlier reviewed revisions"
    );
    db.execute(
        "DELETE FROM architecture_assessments WHERE id=?1",
        [next_id.to_string()],
    )
    .unwrap();
    db.execute("DELETE FROM audit WHERE kind='ceo_planning_completed'", [])
        .unwrap();
    let mut retained = planning_call.clone();
    retained["usage"] = Value::Null;
    retained["response"]["usage"] = planning_call["usage"].clone();
    retained["local_execution"] = Value::Null;
    retained["response"]["local_execution"] = planning_call["local_execution"].clone();
    db.execute(
        "INSERT INTO audit(run_id,kind,body,created) VALUES(?1,'ceo_planning_completed',?2,1)",
        rusqlite::params![planning.to_string(), retained.to_string()],
    )
    .unwrap();
    assert_eq!(
        reviewed_revisions(&root, "fixture", "owner", planning, 1, &model_policy)
            .unwrap()
            .len(),
        1
    );
    assert!(reviewed_revisions(&root, "fixture", "other", planning, 1, &model_policy).is_err());
    let mut changed_policy = model_policy.clone();
    changed_policy.failures_before_next = 1;
    assert!(
        reviewed_revisions(&root, "fixture", "owner", planning, 1, &changed_policy)
            .unwrap()
            .is_empty()
    );
    let mut accepted = original.clone();
    accepted["status"] = json!("ready_for_owner_review");
    store(&accepted);
    assert!(
        repair_feedback(&root, "fixture", "owner", planning, 2, &proposal, &policy)
            .unwrap()
            .is_none()
    );
    assert!(
        reviewed_revisions(&root, "fixture", "owner", planning, 1, &model_policy)
            .unwrap()
            .is_empty()
    );
    store(&original);
    for pointer in [
        "/receipts/judge/accepted_protocol",
        "/execution_authorized",
        "/task_accepted",
        "/review/rationale",
        "/dispatch/judge/packet_sha256",
        "/receipts/judge/reply/local_execution/finish_reason",
        "/models/judge/sha256",
    ] {
        let mut bad = original.clone();
        *bad.pointer_mut(pointer).unwrap() = match pointer {
            "/receipts/judge/accepted_protocol" => json!(false),
            "/execution_authorized" | "/task_accepted" => json!(true),
            "/models/judge/sha256" => json!("b".repeat(64)),
            _ => json!("changed"),
        };
        store(&bad);
        assert!(
            repair_feedback(&root, "fixture", "owner", planning, 2, &proposal, &policy).is_err(),
            "{pointer}"
        );
    }
    store(&original);
    db.execute("UPDATE architecture_assessments SET sha256='corrupt'", [])
        .unwrap();
    assert!(repair_feedback(&root, "fixture", "owner", planning, 2, &proposal, &policy).is_err());
    store(&original);
    let mut pending = original.clone();
    pending["status"] = json!("pending_judge");
    store(&pending);
    assert!(
        repair_feedback(&root, "fixture", "owner", planning, 2, &proposal, &policy)
            .unwrap()
            .is_none()
    );
    let jobs: i64 = db
        .query_row("SELECT count(*) FROM jobs", [], |r| r.get(0))
        .unwrap();
    assert_eq!(jobs, 0);
    drop(db);
    std::fs::remove_dir_all(root).unwrap();
}

struct Hardware(AtomicUsize);

struct CoverageModels(Option<Value>);
#[async_trait]
impl ModelPort for CoverageModels {
    async fn complete(&self, judge: bool, packet: &Value) -> Result<Reply> {
        let models = Models {
            calls: AtomicUsize::new(0),
            mismatch: false,
            revision: None,
        };
        let mut reply = models.complete(judge, packet).await?;
        if judge && packet["output_intent_only"] != true {
            let mut content: Value = serde_json::from_str(&reply.text)?;
            content.as_object_mut().unwrap().remove("coverage");
            if let Some(coverage) = &self.0 {
                content["coverage"] = coverage.clone();
            }
            reply.text = content.to_string();
        }
        Ok(reply)
    }
}

#[tokio::test]
async fn architecture_agreement_without_criterion_coverage_requires_review() {
    let mut journal = Memory {
        revision: Arc::new(AtomicU64::new(2)),
        states: vec![],
    };
    let mut input = body();
    input["context"]["proposal"]["definition_of_done"] =
        json!(["Perform the requested independent work and retain its receipts"]);
    let frozen = input["context"].clone();
    let result = run(
        &CoverageModels(None),
        &Hardware(AtomicUsize::new(0)),
        &mut journal,
        input,
    )
    .await
    .unwrap();
    assert_eq!(result["status"], "review_required");
    assert_eq!(result["context"], frozen);
    assert_eq!(result["review"]["verdict"], "accept");
    assert_eq!(result["receipts"]["judge"]["reply"]["usage"]["input"], 10);
    assert_eq!(result["execution_authorized"], false);
    assert_eq!(result["task_accepted"], false);
}

#[test]
fn escalated_planner_keeps_an_independent_distinct_weight_architecture_judge() {
    let policy:crate::planning_models::Policy=serde_json::from_value(json!({"failures_before_next":2,"candidates":[{"id":"a","model":{"provider":"local","model":"a","path":"models/a.gguf"},"sha256":"a".repeat(64),"minimum_memory_mib":512},{"id":"b","model":{"provider":"local","model":"b","path":"models/b.gguf"},"sha256":"b".repeat(64),"minimum_memory_mib":512}]})).unwrap();
    let legacy = review_candidates(&policy, &json!({})).unwrap();
    assert_eq!(legacy[0].id, "a");
    assert_eq!(legacy[1].id, "b");
    let mut session = json!({"model":"b","proposal":{"status":"ready"},"planning_model_selection":{"policy_sha256":policy.digest().unwrap(),"candidate_id":"b","weight_sha256":"b".repeat(64)},"usage":{"input":10,"output":5,"cost_usd":0.0,"source":"SIMULATED"},"latency_ms":1,"local_execution":{"finish_reason":"stop","task_input_sha256":"c".repeat(64),"backend_pid":1,"port":1,"dispatched_at_ms":1,"received_at_ms":2}});
    let mut retained = session.clone();
    retained["usage"] = Value::Null;
    retained["messages"] = json!([{"role":"ceo","usage":session["usage"]}]);
    assert_eq!(review_candidates(&policy, &retained).unwrap()[0].id, "b");
    let selected = review_candidates(&policy, &session).unwrap();
    assert_eq!(selected[0].id, "b");
    assert_eq!(selected[1].id, "a");
    assert_ne!(selected[0].sha256, selected[1].sha256);
    session["planning_model_selection"]["weight_sha256"] = json!("a".repeat(64));
    assert!(review_candidates(&policy, &session).is_err());
    session["planning_model_selection"]["weight_sha256"] = json!("b".repeat(64));
    session["local_execution"]["finish_reason"] = json!("length");
    assert!(review_candidates(&policy, &session).is_err());
}
#[async_trait]
impl HardwarePort for Hardware {
    async fn capture(&self) -> Result<Value> {
        Ok(json!({"observation":self.0.fetch_add(1,Ordering::SeqCst),"gpu_memory_bytes":null}))
    }
}
struct Models {
    calls: AtomicUsize,
    mismatch: bool,
    revision: Option<Arc<AtomicU64>>,
}
fn simulated_coverage(packet: &Value) -> Value {
    json!(packet["context"]["proposal"]["definition_of_done"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .map(|(index, _)| json!({"criterion":index,"stages":[0],"status":"covered"}))
        .collect::<Vec<_>>())
}

#[test]
fn bound_review_decoder_keeps_all_stage_subsets_and_independent_judgments() {
    for criterion_count in 1..=8 {
        for stage_count in 1..=4 {
            let proposal = json!({"definition_of_done":vec!["SIMULATED criterion";criterion_count],
                "assignments":vec![json!({"actor":"SIMULATED stage"});stage_count]});
            let schema = contracts::bound_review_schema(&proposal).unwrap();
            assert_eq!(
                schema["properties"]["verdict"],
                contracts::schema(true)["properties"]["verdict"]
            );
            let coverage = &schema["properties"]["coverage"];
            assert_eq!(coverage["minItems"], criterion_count);
            assert_eq!(coverage["maxItems"], criterion_count);
            assert!(coverage.get("items").is_none());
            let entries = coverage["prefixItems"].as_array().unwrap();
            assert_eq!(entries.len(), criterion_count);
            for (criterion, entry) in entries.iter().enumerate() {
                for (branch, statuses) in entry["oneOf"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .zip([&["covered"][..], &["missing", "unclear"][..]])
                {
                    assert_eq!(branch["properties"]["criterion"]["const"], criterion);
                    if statuses == ["covered"] {
                        assert_eq!(branch["properties"]["status"]["const"], "covered");
                    } else {
                        assert_eq!(branch["properties"]["status"]["enum"], json!(statuses));
                    }
                    let choices = branch["properties"]["stages"]["enum"].as_array().unwrap();
                    assert_eq!(
                        choices.len(),
                        (1 << stage_count) - usize::from(statuses == ["covered"])
                    );
                    let represented: std::collections::BTreeSet<_> = choices
                        .iter()
                        .map(|choice| {
                            let indices: Vec<usize> =
                                serde_json::from_value(choice.clone()).unwrap();
                            let unique: std::collections::BTreeSet<_> =
                                indices.iter().copied().collect();
                            assert_eq!(indices.len(), unique.len());
                            assert!(indices.iter().all(|index| *index < stage_count));
                            indices
                                .iter()
                                .fold(0usize, |mask, index| mask | (1 << index))
                        })
                        .collect();
                    let expected: std::collections::BTreeSet<_> =
                        (usize::from(statuses == ["covered"])..(1 << stage_count)).collect();
                    assert_eq!(represented, expected);
                    for status in statuses {
                        for stages in choices {
                            let mut mapping =
                                simulated_coverage(&json!({"context":{"proposal":proposal}}));
                            mapping[criterion] =
                                json!({"criterion":criterion,"stages":stages,"status":status});
                            for verdict in ["accept", "revise", "clarify"] {
                                let review: Review = serde_json::from_value(json!({"verdict":verdict,"architecture":"ordered","agent_count":1,"rationale":"SIMULATED independent opinion","coverage":mapping})).unwrap();
                                let choice: Choice = serde_json::from_value(json!({"architecture":"ordered","agent_count":1,"rationale":"SIMULATED recommendation"})).unwrap();
                                review.validate(&choice, 4).unwrap();
                                assert_eq!(
                                    review.coverage_complete(&proposal).unwrap(),
                                    *status == "covered"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    for (criteria, stages) in [(0, 1), (9, 1), (1, 0), (1, 5)] {
        assert!(contracts::bound_review_schema(&json!({"definition_of_done":vec!["criterion";criteria],"assignments":vec![json!({});stages]})).is_err());
    }
}
#[async_trait]
impl ModelPort for Models {
    async fn complete(&self, judge: bool, packet: &Value) -> Result<Reply> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if !judge {
            if let Some(rev) = &self.revision {
                rev.store(3, Ordering::SeqCst);
            }
        }
        let mut content = json!({"architecture":"ordered","agent_count":1,"rationale":"SIMULATED minimal known steps"});
        if packet["output_intent_only"] == true {
            content = json!({"modalities":packet["user_brief"]["SIMULATED_modalities"].as_array().cloned().unwrap_or_else(||vec![json!("text")])});
        } else if judge {
            content["verdict"] = json!("accept");
            content["coverage"] = simulated_coverage(packet);
            if self.mismatch {
                content["agent_count"] = json!(2);
            }
        }
        Ok(serde_json::from_value(
            json!({"text":content.to_string(),"usage":{"input":10,"output":5,"cost_usd":0.0,"source":"SIMULATED"},"latency_ms":1,"local_execution":{"finish_reason":"stop","task_input_sha256":crate::company_factory::digest(packet)?,"backend_pid":1,"port":1,"dispatched_at_ms":1,"received_at_ms":2}}),
        )?)
    }
}
struct Memory {
    revision: Arc<AtomicU64>,
    states: Vec<String>,
}
impl JournalPort for Memory {
    fn save(&mut self, state: &str, _: &Value) -> Result<()> {
        self.states.push(state.into());
        Ok(())
    }
    fn current_revision(&self) -> Result<u64> {
        Ok(self.revision.load(Ordering::SeqCst))
    }
}
fn body() -> Value {
    json!({"id":Uuid::new_v4(),"planning_id":Uuid::new_v4(),"request":{"expected_revision":2,"speed":"patient","maximum_elapsed_seconds":1209600},"context":{"review_contract_version":contracts::REVIEW_CONTRACT_VERSION,"available_actors":["A","B"],"proposal":{"definition_of_done":["SIMULATED frozen criterion"],"assignments":[{"actor":"A","task":"SIMULATED proposed work","tools":[],"acceptance":["SIMULATED stage criterion"]}]},"configured_max_run_seconds":3600,"architecture_menu":[{"coordination":"ordered","executor":"actual-flow"}]},"status":"pending_ceo","hardware_observations":{},"dispatch":{},"receipts":{},"execution_authorized":false,"task_accepted":false})
}

#[tokio::test]
async fn criterion_coverage_is_bound_complete_and_still_not_execution_evidence() {
    let mut input = body();
    input["context"]["proposal"]["definition_of_done"] = json!([
        "Perform the requested work and retain receipts",
        "Independently check the requested result"
    ]);
    let complete = json!([
        {"criterion":1,"stages":[0],"status":"covered"},
        {"criterion":0,"stages":[0],"status":"covered"}
    ]);
    let mut cases = vec![(complete.clone(), "ready_for_owner_review")];
    for status in ["missing", "unclear"] {
        let mut coverage = complete.clone();
        coverage[0]["status"] = json!(status);
        coverage[0]["stages"] = json!([]);
        cases.push((coverage, "review_required"));
    }
    let mut duplicate = complete.clone();
    duplicate[0]["criterion"] = json!(0);
    let mut unknown_criterion = complete.clone();
    unknown_criterion[0]["criterion"] = json!(2);
    let mut unknown_stage = complete.clone();
    unknown_stage[0]["stages"] = json!([1]);
    let mut duplicate_stage = complete.clone();
    duplicate_stage[0]["stages"] = json!([0, 0]);
    let mut absent_stage = complete.clone();
    absent_stage[0]["stages"] = json!([]);
    for invalid in [
        json!([]),
        json!([complete[0]]),
        duplicate,
        unknown_criterion,
        unknown_stage,
        duplicate_stage,
        absent_stage,
    ] {
        cases.push((invalid, "failed"));
    }
    for (coverage, expected) in cases {
        let mut journal = Memory {
            revision: Arc::new(AtomicU64::new(2)),
            states: vec![],
        };
        let frozen = input["context"].clone();
        let result = run(
            &CoverageModels(Some(coverage.clone())),
            &Hardware(AtomicUsize::new(0)),
            &mut journal,
            input.clone(),
        )
        .await
        .unwrap();
        assert_eq!(result["status"], expected, "{coverage}");
        assert_eq!(result["context"], frozen);
        assert_eq!(result["execution_authorized"], false);
        assert_eq!(result["task_accepted"], false);
        assert_eq!(result["receipts"]["judge"]["reply"]["usage"]["output"], 5);
        if expected != "failed" {
            assert_eq!(result["review"]["coverage"], coverage);
            assert_eq!(result["plan_review"]["coverage_required"], true);
            assert_eq!(
                result["plan_review"]["coverage_complete"],
                expected == "ready_for_owner_review"
            );
        } else {
            assert_eq!(result["receipts"]["judge"]["accepted_protocol"], false);
            assert_eq!(
                result["receipts"]["judge"]["failure_kind"],
                "criterion_coverage"
            );
            assert_eq!(
                result["receipts"]["judge"]["reply"]["text"],
                "[Rejected architecture output withheld]"
            );
        }
    }
}

#[tokio::test]
async fn retained_legacy_reviews_keep_their_contract_and_unknown_versions_fail_closed() {
    let mut input = body();
    input["context"]
        .as_object_mut()
        .unwrap()
        .remove("review_contract_version");
    let mut journal = Memory {
        revision: Arc::new(AtomicU64::new(2)),
        states: vec![],
    };
    let result = run(
        &CoverageModels(None),
        &Hardware(AtomicUsize::new(0)),
        &mut journal,
        input.clone(),
    )
    .await
    .unwrap();
    assert_eq!(result["status"], "ready_for_owner_review");
    assert_eq!(result["plan_review"]["coverage_required"], false);
    assert_eq!(result["plan_review"]["coverage_complete"], false);
    assert!(result["review"].get("coverage").is_none());
    for version in [json!(1), json!(3), json!(null), json!("2")] {
        input["context"]["review_contract_version"] = version;
        journal.states.clear();
        assert!(run(
            &CoverageModels(None),
            &Hardware(AtomicUsize::new(0)),
            &mut journal,
            input.clone()
        )
        .await
        .is_err());
        assert!(
            journal.states.is_empty(),
            "unknown versions dispatch nothing"
        );
    }
}

#[test]
fn criterion_review_schema_is_local_and_does_not_change_the_ceo_choice_contract() {
    let ceo = contracts::schema(false);
    assert!(ceo["properties"].get("coverage").is_none());
    let judge = contracts::schema(true);
    assert!(judge["required"]
        .as_array()
        .unwrap()
        .contains(&json!("coverage")));
    assert_eq!(judge["properties"]["coverage"]["maxItems"], 8);
    assert!(contracts::instruction(true).contains("zero-based definition_of_done index"));
}
#[tokio::test]
async fn two_opinions_refresh_hardware_without_granting_execution_or_inventing_speed() {
    let hardware = Hardware(AtomicUsize::new(0));
    let models = Models {
        calls: AtomicUsize::new(0),
        mismatch: false,
        revision: None,
    };
    let mut journal = Memory {
        revision: Arc::new(AtomicU64::new(2)),
        states: vec![],
    };
    let result = run(&models, &hardware, &mut journal, body()).await.unwrap();
    assert_eq!(result["status"], "ready_for_owner_review");
    assert_eq!(models.calls.load(Ordering::SeqCst), 3);
    assert_eq!(hardware.0.load(Ordering::SeqCst), 2);
    assert_eq!(result["execution_authorized"], false);
    assert_eq!(result["recommended_agent_count"], 1);
    assert!(result["speed_assessment"]["task_seconds_estimate"].is_null());
    assert_eq!(result["long_run_configuration_required"], true);
}
#[tokio::test]
async fn stale_planning_stops_judge_and_mismatched_acceptance_retains_usage() {
    let hardware = Hardware(AtomicUsize::new(0));
    let revision = Arc::new(AtomicU64::new(2));
    let models = Models {
        calls: AtomicUsize::new(0),
        mismatch: false,
        revision: Some(revision.clone()),
    };
    let mut journal = Memory {
        revision,
        states: vec![],
    };
    let result = run(&models, &hardware, &mut journal, body()).await.unwrap();
    assert_eq!(result["status"], "stale");
    assert_eq!(models.calls.load(Ordering::SeqCst), 1);
    let models = Models {
        calls: AtomicUsize::new(0),
        mismatch: true,
        revision: None,
    };
    journal.revision.store(2, Ordering::SeqCst);
    let result = run(&models, &hardware, &mut journal, body()).await.unwrap();
    assert_eq!(result["status"], "failed");
    assert_eq!(result["receipts"]["judge"]["reply"]["usage"]["input"], 10);
    assert_eq!(result["receipts"]["judge"]["accepted_protocol"], false);
    assert_eq!(
        result["receipts"]["judge"]["failure_kind"],
        "review_contract"
    );
}
#[test]
fn sqlite_records_are_owner_scoped_immutable_and_pending_is_not_replayed() {
    let root = std::env::temp_dir().join(format!("arch-review-{}", Uuid::new_v4()));
    crate::company::operation(
        &root,
        "fixture",
        "owner",
        &json!({"op":"register","name":"Fixture"}),
    )
    .unwrap();
    let mut b = body();
    let id = Uuid::parse_str(b["id"].as_str().unwrap()).unwrap();
    let planning = Uuid::parse_str(b["planning_id"].as_str().unwrap()).unwrap();
    let request: Request = serde_json::from_value(b["request"].clone()).unwrap();
    let db = crate::company::connect(&root, "fixture", "owner", false).unwrap();
    db.execute_batch(
        "CREATE TABLE ceo_planning(id TEXT PRIMARY KEY,revision INTEGER,state TEXT,body TEXT)",
    )
    .unwrap();
    db.execute(
        "INSERT INTO ceo_planning VALUES(?1,2,'ready','{}')",
        [planning.to_string()],
    )
    .unwrap();
    let (mut journal, prior) =
        journal::SqliteJournal::open(&root, "fixture", "owner", id, &request).unwrap();
    assert!(prior.is_none());
    journal.bind(planning, &b).unwrap();
    assert!(journal::SqliteJournal::open(&root, "fixture", "owner", id, &request).is_err());
    assert!(read(&root, "fixture", "wrong", id).is_err());
    let mut changed = b.clone();
    changed["request"]["speed"] = json!("fast");
    assert!(journal.save("pending_ceo", &changed).is_err());
    b["status"] = json!("failed");
    // A valid wall-clock timestamp can accidentally satisfy Luhn. System
    // receipt metadata is typed provenance, not user-supplied payment data.
    b["receipts"]["ceo"]["reply"]["local_execution"]["received_at_ms"] = json!(1794578007004_u64);
    assert!(!crate::security::assess(&b.to_string()).persisted);
    journal.save("failed", &b).unwrap();
    let mut restricted = b.clone();
    restricted["recommendation"] = json!({"rationale":"Card 4111111111111111"});
    assert!(journal.save("failed", &restricted).is_err());
    drop(journal);
    let (_, prior) = journal::SqliteJournal::open(&root, "fixture", "owner", id, &request).unwrap();
    assert_eq!(prior.unwrap()["status"], "failed");
    db.execute("UPDATE architecture_assessments SET sha256='corrupt'", [])
        .unwrap();
    assert!(read(&root, "fixture", "owner", id).is_err());
    drop(db);
    std::fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn factory_preparation_binds_the_canonical_review_and_rejects_a_forged_reference() {
    let root = std::env::temp_dir().join(format!("arch-factory-{}", Uuid::new_v4()));
    crate::company::operation(
        &root,
        "fixture",
        "owner",
        &json!({"op":"register","name":"Fixture"}),
    )
    .unwrap();
    let model = json!({"provider":"local","model":"fixture","path":"models/not-installed.gguf"});
    let policy = json!({"failures_before_next":2,"candidates":[{"id":"ceo","model":model,"sha256":"a".repeat(64),"minimum_memory_mib":512},{"id":"judge","model":{"provider":"local","model":"judge fixture","path":"models/other-not-installed.gguf"},"sha256":"b".repeat(64),"minimum_memory_mib":512}]});
    let config:crate::Config=serde_json::from_value(json!({"company_mode":true,"company_tools":true,"agents":[{"id":"A","assignment":"Fixture","planner":model,"worker":model}],"planning_model_policy":policy,"max_steps":1,"max_tokens":256})).unwrap();
    let mut b = body();
    let id = Uuid::parse_str(b["id"].as_str().unwrap()).unwrap();
    let planning = Uuid::parse_str(b["planning_id"].as_str().unwrap()).unwrap();
    let proposal = json!({"status":"ready","question":"","definition_of_done":["Return a concise synthetic summary"],"assignments":[{"actor":"A","task":"Summarize supplied text","tools":[],"acceptance":["Concise summary"]}]});
    b["context"]["proposal"] = proposal.clone();
    b["context"]["proposal_sha256"] = json!(crate::company_factory::digest(&proposal).unwrap());
    b["models"] = json!({"ceo":{"sha256":"a".repeat(64)},"judge":{"sha256":"b".repeat(64)},"policy_sha256":config.planning_model_policy.as_ref().unwrap().digest().unwrap()});
    let db = crate::company::connect(&root, "fixture", "owner", false).unwrap();
    db.execute_batch(
        "CREATE TABLE ceo_planning(id TEXT PRIMARY KEY,revision INTEGER,state TEXT,body TEXT)",
    )
    .unwrap();
    db.execute(
        "INSERT INTO ceo_planning VALUES(?1,2,'ready',?2)",
        rusqlite::params![
            planning.to_string(),
            json!({"id":planning,"status":"ready","revision":2,"proposal":proposal}).to_string()
        ],
    )
    .unwrap();
    let request: Request = serde_json::from_value(b["request"].clone()).unwrap();
    let (mut journal, _) =
        journal::SqliteJournal::open(&root, "fixture", "owner", id, &request).unwrap();
    journal.bind(planning, &b).unwrap();
    let models = Models {
        calls: AtomicUsize::new(0),
        mismatch: false,
        revision: None,
    };
    let result = run(&models, &Hardware(AtomicUsize::new(0)), &mut journal, b)
        .await
        .unwrap();
    assert_eq!(result["status"], "ready_for_owner_review");
    drop(journal);
    let policy_sha = config
        .planning_model_policy
        .as_ref()
        .unwrap()
        .digest()
        .unwrap();
    let mut negative = body();
    let negative_id = Uuid::parse_str(negative["id"].as_str().unwrap()).unwrap();
    negative["planning_id"] = json!(planning);
    negative["context"] = result["context"].clone();
    negative["models"] = result["models"].clone();
    let (mut negative_journal, _) =
        journal::SqliteJournal::open(&root, "fixture", "owner", negative_id, &request).unwrap();
    negative_journal.bind(planning, &negative).unwrap();
    let negative = run(
        &CoverageModels(Some(
            json!([{"criterion":0,"stages":[],"status":"missing"}]),
        )),
        &Hardware(AtomicUsize::new(0)),
        &mut negative_journal,
        negative,
    )
    .await
    .unwrap();
    assert_eq!(negative["status"], "review_required");
    drop(negative_journal);
    let feedback = repair_feedback(
        &root,
        "fixture",
        "owner",
        planning,
        2,
        &proposal,
        &policy_sha,
    )
    .unwrap()
    .unwrap();
    assert_eq!(feedback["previous_proposal"], proposal);
    assert_eq!(
        feedback["independent_review"]["coverage"][0]["status"],
        "missing"
    );
    assert_eq!(feedback["plan_review"]["coverage_complete"], false);
    assert_eq!(feedback["execution_authorized"], false);
    for coverage in [
        Value::Null,
        json!([{"criterion":0,"stages":[],"status":"unclear"}]),
    ] {
        let mut forged_ready = result.clone();
        forged_ready["review"]["coverage"] = coverage;
        assert!(
            validate_selected(
                &forged_ready,
                planning,
                2,
                &proposal,
                crate::company_factory::contracts::Coordination::Ordered,
            )
            .is_err(),
            "a ready label cannot bypass criterion review at preparation or execution admission"
        );
    }
    let audit: String = db.query_row("SELECT body FROM audit WHERE run_id=?1 AND kind='architecture_assessment_checkpoint' ORDER BY seq DESC LIMIT 1", [id.to_string()], |row| row.get(0)).unwrap();
    let metadata: Value = serde_json::from_str(&audit).unwrap();
    assert_eq!(metadata["planning_id"], planning.to_string());
    assert_eq!(metadata["calls"].as_array().unwrap().len(), 3);
    assert_eq!(metadata["calls"][0]["inference"]["backend_pid"], 1);
    assert!(!audit.contains("SIMULATED minimal known steps"));
    assert!(!audit.contains("Summarize supplied text"));
    let input = json!({"expected_revision":2,"specification":{"version":1,"objective":"Summarize a synthetic note","inputs":["Supplied synthetic text"],"outputs":["Concise text summary"],"definition_of_done":proposal["definition_of_done"],"exclusions":["Remote services"],"coordination":"ordered","data_classification":"synthetic","control_profiles":["local_baseline"],"required_capabilities":[]},"input":{"text":"Synthetic note"},"model_sha256":{"A":"a".repeat(64)},"max_delegations":1,"peer_rounds":1,"architecture_assessment":id});
    let prepared = crate::company_factory::preparation::prepare(
        &root,
        "fixture",
        "owner",
        planning,
        &config,
        input.clone(),
    )
    .unwrap();
    let mut intake = prepared["intake_patch"].clone();
    intake["ceo_plan"] = proposal;
    validate_intake(&root, "fixture", "owner", &intake).unwrap();
    intake["factory_binding"]["assessment_sha256"] = json!("0".repeat(64));
    assert!(validate_intake(&root, "fixture", "owner", &intake).is_err());
    let mut wrong = input;
    wrong["architecture_assessment"] = json!(Uuid::new_v4());
    assert!(crate::company_factory::preparation::prepare(
        &root, "fixture", "owner", planning, &config, wrong
    )
    .is_err());
    drop(db);
    std::fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn inferred_media_needs_configured_engine_and_frozen_staffing_without_new_authority() {
    for (mode, configured, assigned, expected) in [
        ("image", true, true, "ready_for_owner_review"),
        ("audio", true, true, "ready_for_owner_review"),
        ("image", true, false, "media_plan_review_required"),
        ("video", false, false, "missing_capability"),
    ] {
        let hardware = Hardware(AtomicUsize::new(0));
        let models = Models {
            calls: AtomicUsize::new(0),
            mismatch: false,
            revision: None,
        };
        let mut journal = Memory {
            revision: Arc::new(AtomicU64::new(2)),
            states: vec![],
        };
        let mut input = body();
        input["context"]["user_brief"] = json!({"SIMULATED_modalities":[mode]});
        let tool = format!("{mode}_generate");
        input["context"]["media_capabilities"] = json!([{"tool":tool,"configured":configured}]);
        input["context"]["proposal"]["assignments"][0]["tools"] =
            if assigned { json!([tool]) } else { json!([]) };
        let frozen = input["context"].clone();
        let result = run(&models, &hardware, &mut journal, input).await.unwrap();
        assert_eq!(result["context"], frozen);
        assert_eq!(result["status"], expected);
        assert_eq!(result["media_routing"]["modalities"], json!([mode]));
        assert_eq!(result["execution_authorized"], false);
        assert_eq!(result["task_accepted"], false);
    }
}

struct GuidedModels(crate::company_factory::contracts::Coordination);

struct OutputModels(Value);
#[async_trait]
impl ModelPort for OutputModels {
    async fn complete(&self, judge: bool, packet: &Value) -> Result<Reply> {
        let mut content = json!({"architecture":"ordered","agent_count":1,"rationale":"SIMULATED output-origin routing"});
        if packet["output_intent_only"] == true {
            content = self.0.clone();
        } else if judge {
            content["verdict"] = json!("accept");
            content["coverage"] = simulated_coverage(packet);
        }
        Ok(serde_json::from_value(
            json!({"text":content.to_string(),"usage":{"input":10,"output":5,"cost_usd":0.0,"source":"SIMULATED"},"latency_ms":1,"local_execution":{"finish_reason":"stop","task_input_sha256":crate::company_factory::digest(packet)?,"backend_pid":1,"port":1,"dispatched_at_ms":1,"received_at_ms":2}}),
        )?)
    }
}

#[tokio::test]
async fn source_media_keeps_its_modality_without_requiring_a_generator_or_granting_tools() {
    for (mode, tool, expected) in [
        ("image", "public_capture:page", "ready_for_owner_review"),
        ("image", "public_capture:video", "ready_for_owner_review"),
        ("image", "image_asset:crop", "ready_for_owner_review"),
        ("image", "image_asset:inspect", "media_plan_review_required"),
        ("image", "image_generate", "media_plan_review_required"),
        ("video", "public_media:download", "ready_for_owner_review"),
        (
            "video",
            "public_media:captions",
            "media_plan_review_required",
        ),
        ("audio", "public_media:download", "ready_for_owner_review"),
        ("audio", "audio_generate", "media_plan_review_required"),
    ] {
        let mut input = body();
        input["context"]["proposal"]["assignments"][0]["tools"] = json!([tool]);
        input["context"]["media_capabilities"] = json!([{"tool":"image_generate","configured":true},{"tool":"audio_generate","configured":true}]);
        let context = input["context"].clone();
        let models = OutputModels(json!({"modalities":[mode],"generated_modalities":[]}));
        let mut journal = Memory {
            revision: Arc::new(AtomicU64::new(2)),
            states: vec![],
        };
        let result = run(&models, &Hardware(AtomicUsize::new(0)), &mut journal, input)
            .await
            .unwrap();
        assert_eq!(result["status"], expected, "{mode} {tool}");
        assert_eq!(result["media_routing"]["modalities"], json!([mode]));
        assert_eq!(result["media_routing"]["required_tools"], json!([]));
        assert_eq!(result["execution_authorized"], false);
        assert_eq!(result["task_accepted"], false);
        assert_eq!(result["context"], context);
    }
}

#[tokio::test]
async fn attached_image_root_satisfies_source_provenance_without_acquisition_stage() {
    let mut input = body();
    input["context"]["planning_inputs"] =
        json!({"source_files":[{"format":"jpeg","id":"image-1"}]});
    input["context"]["proposal"]["assignments"][0]["tools"] = json!(["image_asset:inspect"]);
    let mut journal = Memory {
        revision: Arc::new(AtomicU64::new(2)),
        states: vec![],
    };
    let result = run(
        &OutputModels(json!({"modalities":["text","image"],"generated_modalities":[]})),
        &Hardware(AtomicUsize::new(0)),
        &mut journal,
        input,
    )
    .await
    .unwrap();
    assert_eq!(result["status"], "ready_for_owner_review");
    assert_eq!(
        result["media_routing"]["bound_source_modalities"],
        json!(["image"])
    );
    assert!(result["media_routing"]["unplanned_source_modalities"]
        .as_array()
        .unwrap()
        .is_empty());
    assert_eq!(result["execution_authorized"], false);
}

#[tokio::test]
async fn generated_media_still_requires_the_requested_engine_not_a_source_capture() {
    let mut input = body();
    input["context"]["proposal"]["assignments"][0]["tools"] = json!(["public_capture:page"]);
    input["context"]["media_capabilities"] = json!([{"tool":"image_generate","configured":true}]);
    let mut journal = Memory {
        revision: Arc::new(AtomicU64::new(2)),
        states: vec![],
    };
    let result = run(
        &OutputModels(json!({"modalities":["image"],"generated_modalities":["image"]})),
        &Hardware(AtomicUsize::new(0)),
        &mut journal,
        input,
    )
    .await
    .unwrap();
    assert_eq!(result["status"], "media_plan_review_required");
    assert_eq!(
        result["media_routing"]["required_tools"],
        json!(["image_generate"])
    );
    assert_eq!(result["execution_authorized"], false);
}

struct BadOutput(&'static str);
#[async_trait]
impl ModelPort for BadOutput {
    async fn complete(&self, judge: bool, packet: &Value) -> Result<Reply> {
        let mut reply = OutputModels(json!({"modalities":["text"],"generated_modalities":[]}))
            .complete(judge, packet)
            .await?;
        if packet["output_intent_only"] == true {
            match self.0 {
                "receipt_validation" => reply.usage.cost_usd = Some(1.0),
                "input_binding" => {
                    reply.local_execution.as_mut().unwrap().task_input_sha256 = Some("a".repeat(64))
                }
                "json_contract" => reply.text = "MODEL_INVALID_JSON_FIXTURE".into(),
                "intent_contract" => {
                    reply.text =
                        json!({"modalities":["image"],"generated_modalities":["audio"]}).to_string()
                }
                _ => unreachable!(),
            }
        }
        Ok(reply)
    }
}
#[tokio::test]
async fn classification_rejections_record_only_a_safe_category_and_retain_usage_without_replay() {
    for kind in [
        "receipt_validation",
        "input_binding",
        "json_contract",
        "intent_contract",
    ] {
        let mut journal = Memory {
            revision: Arc::new(AtomicU64::new(2)),
            states: vec![],
        };
        let result = run(
            &BadOutput(kind),
            &Hardware(AtomicUsize::new(0)),
            &mut journal,
            body(),
        )
        .await
        .unwrap();
        let receipt = &result["receipts"]["output_judge"];
        assert_eq!(result["status"], "failed");
        assert_eq!(receipt["failure_kind"], kind);
        assert_eq!(receipt["accepted_protocol"], false);
        assert_eq!(
            receipt["reply"]["text"],
            "[Rejected routing output withheld]"
        );
        assert_eq!(receipt["reply"]["usage"]["output"], 5);
        assert_eq!(
            receipt["rejected_output_sha256"].as_str().unwrap().len(),
            64
        );
        assert_eq!(
            journal
                .states
                .iter()
                .filter(|s| s.as_str() == "pending_output_judge")
                .count(),
            1
        );
        assert!(!journal.states.iter().any(|s| s == "pending_judge"));
        assert_eq!(result["execution_authorized"], false);
        assert!(!result.to_string().contains("MODEL_INVALID_JSON_FIXTURE"));
    }
}
#[async_trait]
impl ModelPort for GuidedModels {
    async fn complete(&self, judge: bool, packet: &Value) -> Result<Reply> {
        let count = packet["context"]["proposal"]["assignments"]
            .as_array()
            .map_or(0, Vec::len);
        let mut content = if packet["output_intent_only"] == true {
            json!({"modalities":["text"]})
        } else {
            json!({"architecture":self.0,"agent_count":count,"rationale":"SIMULATED architecture for preparation safety tests"})
        };
        if judge && packet["output_intent_only"] != true {
            content["verdict"] = json!("accept");
            content["coverage"] = simulated_coverage(packet);
        }
        Ok(serde_json::from_value(
            json!({"text":content.to_string(),"usage":{"input":10,"output":5,"cost_usd":0.0,"source":"SIMULATED"},"latency_ms":1,"local_execution":{"finish_reason":"stop","task_input_sha256":crate::company_factory::digest(packet)?,"backend_pid":1,"port":1,"dispatched_at_ms":1,"received_at_ms":2}}),
        )?)
    }
}

#[tokio::test]
async fn guided_factory_preserves_scope_and_has_no_authority_for_all_installed_patterns() {
    use crate::company_factory::{contracts::Coordination, guided};
    for (coordination, native) in [
        (Coordination::Ordered, false),
        (Coordination::AdaptiveDelegation, false),
        (Coordination::PeerReview, false),
        (Coordination::Ordered, true),
        (Coordination::AdaptiveDelegation, true),
    ] {
        let root = std::env::temp_dir().join(format!("guided-factory-{}", Uuid::new_v4()));
        crate::company::operation(
            &root,
            "fixture",
            "owner",
            &json!({"op":"register","name":"Synthetic guided safety fixture"}),
        )
        .unwrap();
        std::fs::create_dir_all(root.join("models")).unwrap();
        let model_bytes = b"SIMULATED weights: hash admission only, never inference";
        std::fs::write(root.join("models/worker.gguf"), model_bytes).unwrap();
        let sha = gents_local_mcp::digest(model_bytes);
        let model =
            json!({"provider":"local","model":"SIMULATED worker","path":"models/worker.gguf"});
        let policy = json!({"failures_before_next":2,"candidates":[{"id":"ceo","model":model,"sha256":sha,"minimum_memory_mib":512},{"id":"judge","model":{"provider":"local","model":"SIMULATED judge","path":"models/judge.gguf"},"sha256":"b".repeat(64),"minimum_memory_mib":512}]});
        let config:crate::Config=serde_json::from_value(json!({"company_mode":true,"company_tools":true,"agents":[{"id":"A","assignment":"Draft","planner":model,"worker":model},{"id":"B","assignment":"Review","planner":model,"worker":model}],"planning_model_policy":policy,"max_steps":1,"max_tokens":256})).unwrap();
        let tools = if native {
            json!(["integer_arithmetic"])
        } else {
            json!([])
        };
        let proposal = json!({"status":"ready","question":"","definition_of_done":["Return the requested synthetic result"],"assignments":[{"actor":"A","task":"Draft the result","tools":tools,"acceptance":["Frozen criteria"]},{"actor":"B","task":"Review the result","tools":[],"acceptance":["Frozen criteria"]}]});
        let mut b = body();
        let id = Uuid::parse_str(b["id"].as_str().unwrap()).unwrap();
        let planning = Uuid::parse_str(b["planning_id"].as_str().unwrap()).unwrap();
        let prompt = "Use this exact sample:\n    A = 2\n    B = 3";
        let session = json!({"id":planning,"status":"ready","revision":2,"planning_mode":if native {Value::Null}else{json!("reasoning")},"messages":[{"role":"user","message":prompt},{"role":"user","kind":"planning_repair","message":"Internal repair must not become the objective"}],"proposal":proposal});
        b["context"]["proposal"] = proposal.clone();
        b["context"]["proposal_sha256"] = json!(crate::company_factory::digest(&proposal).unwrap());
        b["context"]["architecture_menu"] =
            json!([{"coordination":coordination,"executor":"SIMULATED installed descriptor"}]);
        b["models"] = json!({"ceo":{"sha256":sha},"judge":{"sha256":"b".repeat(64)},"policy_sha256":config.planning_model_policy.as_ref().unwrap().digest().unwrap()});
        let db = crate::company::connect(&root, "fixture", "owner", false).unwrap();
        db.execute_batch(
            "CREATE TABLE ceo_planning(id TEXT PRIMARY KEY,revision INTEGER,state TEXT,body TEXT)",
        )
        .unwrap();
        db.execute(
            "INSERT INTO ceo_planning VALUES(?1,2,'ready',?2)",
            rusqlite::params![planning.to_string(), session.to_string()],
        )
        .unwrap();
        let request: Request = serde_json::from_value(b["request"].clone()).unwrap();
        let (mut journal, _) =
            journal::SqliteJournal::open(&root, "fixture", "owner", id, &request).unwrap();
        journal.bind(planning, &b).unwrap();
        let result = run(
            &GuidedModels(coordination),
            &Hardware(AtomicUsize::new(0)),
            &mut journal,
            b,
        )
        .await
        .unwrap();
        assert_eq!(result["status"], "ready_for_owner_review");
        drop(journal);
        let counts = ["jobs", "audit", "run_governance"].map(|table| {
            db.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| {
                r.get::<_, i64>(0)
            })
            .unwrap()
        });
        let input = json!({"expected_revision":2,"architecture_assessment":id,"data_classification":"synthetic","artifact_bindings":[]});
        let mut frozen = None;
        let prepare =
            |input: Value| guided::prepare(&root, "fixture", "owner", planning, &config, input);
        if native && coordination != Coordination::Ordered {
            assert!(prepare(input)
                .unwrap_err()
                .to_string()
                .contains("tool-enabled hub/peer"));
        } else {
            let prepared = prepare(input.clone()).unwrap();
            assert_eq!(prepared["execution_authorized"], false);
            assert_eq!(prepared["candidate_only"], false);
            assert_eq!(
                !prepared["draft"]["intake"]["reasoning_acceptance"].is_null(),
                !native
            );
            assert_eq!(prepared["draft"]["task"], prompt);
            assert_eq!(
                prepared["blueprint"]["architecture"]["coordination"],
                json!(coordination)
            );
            assert_eq!(prepared["draft"]["intake"]["ceo_plan"], proposal);
            let mut public = input.clone();
            public["data_classification"] = json!("public");
            prepare(public).unwrap();
            let intake = &prepared["draft"]["intake"];
            frozen = Some(prepared["draft"].clone());
            guided::validate_frozen(intake).unwrap();
            if native {
                guided::validate_execution(&root, "fixture", "owner", &config, intake).unwrap();
                let mut changed = intake.clone();
                changed["native_factory_binding"]["model_sha256"]["B"] = json!("invalid");
                assert!(guided::validate_frozen(&changed).is_err());
                std::fs::write(root.join("models/worker.gguf"), b"Changed weights").unwrap();
                assert!(
                    guided::validate_execution(&root, "fixture", "owner", &config, intake).is_err()
                );
            } else {
                assert_eq!(
                    intake["coordination_contract"]["input"]["user_conversation"],
                    json!([prompt])
                );
                assert_eq!(
                    prepared["draft"]["policy"]["grants"]["A"]["tools"],
                    json!([])
                );
                crate::company_factory::preparation::validate_execution(&config, intake).unwrap();
                let mut changed = input.clone();
                changed["artifact_bindings"] = json!([{}]);
                assert!(prepare(changed).is_err());
            }
            for (key, value) in [
                ("expected_revision", json!(3)),
                ("architecture_assessment", json!(Uuid::new_v4())),
                ("data_classification", json!("regulated")),
                ("data_classification", json!("confidential")),
                ("architecture", json!("ordered")),
                ("model_sha256", json!({"A":"0".repeat(64)})),
            ] {
                let mut changed = input.clone();
                changed[key] = value;
                assert!(prepare(changed).is_err(), "accepted changed {key}");
            }
            assert!(
                guided::prepare(&root, "fixture", "other", planning, &config, input.clone())
                    .is_err()
            );
            let mut changed_config = config.clone();
            changed_config.agents[0].worker.model = "Changed worker config".into();
            assert!(
                guided::prepare(&root, "fixture", "owner", planning, &changed_config, input)
                    .is_err()
            );
        }
        assert_eq!(
            crate::ceo_planning::read(&root, "fixture", "owner", planning).unwrap(),
            session
        );
        for (table, count) in ["jobs", "audit", "run_governance"].into_iter().zip(counts) {
            assert_eq!(
                db.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r
                    .get::<_, i64>(0))
                    .unwrap(),
                count
            );
        }
        if let Some(draft) = frozen {
            let run = Uuid::new_v4();
            // This verifies integration with the ordinary frozen approval path,
            // without starting a model or executing the synthetic task.
            crate::company::operation(
                &root,
                "fixture",
                "owner",
                &json!({"op":"intake","run_id":run,"intake":draft["intake"]}),
            )
            .unwrap();
            let (state, encoded, digest): (String, String, String) = db
                .query_row(
                    "SELECT state,intake,digest FROM jobs WHERE run_id=?1",
                    [run.to_string()],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .unwrap();
            assert_eq!(state, "draft");
            let actual: Value = serde_json::from_str(&encoded).unwrap();
            assert_eq!(actual["idea"], prompt);
            crate::company::operation(
                &root,
                "fixture",
                "owner",
                &json!({"op":"approve","run_id":run,"digest":digest}),
            )
            .unwrap();
            crate::company::operation(&root,"fixture","owner",&json!({"op":"governance_install","run_id":run,"expected_revision":0,"policy":draft["policy"]})).unwrap();
            let policy = crate::company::governance(&root, "fixture", "owner", run)
                .unwrap()
                .unwrap();
            if !native {
                crate::coordination::admission::validate_policy(&actual, &policy).unwrap();
            }
        }
        drop(db);
        std::fs::remove_dir_all(root).unwrap();
    }
}
