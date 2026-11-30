//! SIMULATED stored native records exercise host recovery, not model competence.
use super::*;

#[tokio::test]
async fn v2_still_answers_exact_owner_sources_before_any_model_admission() {
    let mut f = Fixture::new();
    let ask = "When is the synthetic v2 checkpoint?";
    f.input = json!({"message":ask,"expected_revision":0,"initial_planning":"adaptive"});
    let now = crate::now_ms();
    let runtime = crate::company_factory::digest(&json!(&f.config)).unwrap();
    crate::task_frontdoor::operation(&f.root,"fixture","owner",&runtime,serde_json::from_value(json!({"op":"ingest","source":{"source_id":"v2-note","revision":"fixture-v1","title":"SIMULATED exact source","domain":"fixture","language":"en","text":"Thursday","observed_at_ms":now,"valid_until_ms":now+60000,"lookups":[{"exact_ask":ask,"temporal_scope":"","context_independent":true,"start_byte":0,"end_byte":8}]}})).unwrap()).unwrap();
    let app = f.app();
    let command = json!({"op":"plan","version":2,"turn":f.input});
    let result = operation(&app, &f.root, "fixture", "owner", f.planning, &command)
        .await
        .unwrap();
    assert_eq!(result["status"], "answered");
    assert_eq!(result["task_result"]["answer"], "Thursday");
    assert_eq!(
        result["task_result"]["measurements"]["generative_model_calls"],
        0
    );
    assert_eq!(result["intake"]["version"], 2);
    assert_eq!(result["continuation"]["status"], "answered");
    assert!(!f.audits().iter().any(
        |(kind, _)| kind == "ceo_understanding_requested" || kind == "ceo_inference_requested"
    ));
    let before = f.audits();
    operation(&app, &f.root, "fixture", "owner", f.planning, &command)
        .await
        .unwrap();
    assert_eq!(f.audits(), before);
}

#[tokio::test]
async fn committed_understanding_does_not_replay_a_pending_planning_turn() {
    let f = Fixture::new();
    let admitted = admit(
        &f.root, "fixture", "owner", f.planning, &f.input, &f.config, 2,
    )
    .unwrap();
    crate::ceo_planning::begin(&f.root, "fixture", "owner", f.planning, &f.input).unwrap();
    let db = db(&f.root, "fixture", "owner").unwrap();
    let record = json!({"version":1,"revision":1,"call_id":"SIMULATED completed analysis","accepted_protocol":true,"proposal":{"ambiguity":"clear"},"scope":"SIMULATED receipt only; not model competence"});
    repair::audit(
        &db,
        f.planning,
        "ceo_understanding_requested",
        &json!({"revision":1,"call_id":record["call_id"]}),
    )
    .unwrap();
    repair::audit(&db, f.planning, "ceo_understanding_completed", &record).unwrap();
    drop(db);
    let app = f.app();
    let command = json!({"op":"resume_planning","assessment_id":admitted["assessment_id"]});
    let result = operation(&app, &f.root, "fixture", "owner", f.planning, &command)
        .await
        .unwrap();
    assert_eq!(result["status"], "generating");
    assert_eq!(
        result["continuation"]["status"],
        "planning_inspection_required"
    );
    assert_eq!(result["understanding"], record);
    let before = f.audits();
    operation(&app, &f.root, "fixture", "owner", f.planning, &command)
        .await
        .unwrap();
    assert_eq!(f.audits(), before);
    assert!(!f
        .audits()
        .iter()
        .any(|(kind, _)| kind == "ceo_inference_requested"));
}

#[tokio::test]
async fn versioned_understanding_is_frozen_without_migrating_legacy_admissions() {
    let legacy = Fixture::new();
    let original = legacy.admit();
    assert_eq!(original["version"], 1);
    assert!(original.get("maximum_native_requests").is_none());
    let before = legacy.audits();
    assert!(admit(
        &legacy.root,
        "fixture",
        "owner",
        legacy.planning,
        &legacy.input,
        &legacy.config,
        2
    )
    .is_err());
    assert_eq!(legacy.audits(), before);
    let mut fresh = Fixture::new();
    fresh.config.admin_judge = Some(
        fresh
            .config
            .planning_model_policy
            .as_ref()
            .unwrap()
            .candidates[0]
            .model
            .clone(),
    );
    let admitted = admit(
        &fresh.root,
        "fixture",
        "owner",
        fresh.planning,
        &fresh.input,
        &fresh.config,
        2,
    )
    .unwrap();
    assert_eq!(admitted["version"], 2);
    assert_eq!(admitted["maximum_understanding_calls"], 1);
    assert_eq!(admitted["maximum_native_requests"], 13);
    let id = serde_json::from_value(admitted["assessment_id"].clone()).unwrap();
    assert_eq!(
        resume_admission(
            &fresh.root,
            "fixture",
            "owner",
            fresh.planning,
            id,
            &fresh.config
        )
        .unwrap(),
        admitted
    );
    let before = fresh.audits();
    for version in [0, 1, 3] {
        assert!(admit(
            &fresh.root,
            "fixture",
            "owner",
            fresh.planning,
            &fresh.input,
            &fresh.config,
            version
        )
        .is_err());
    }
    assert_eq!(fresh.audits(), before);
    let app = fresh.app();
    let result = operation(
        &app,
        &fresh.root,
        "fixture",
        "owner",
        fresh.planning,
        &json!({"op":"plan","version":2,"turn":fresh.input}),
    )
    .await
    .unwrap();
    assert_eq!(result["status"], "failed");
    assert_eq!(result["continuation"]["status"], "planning_failed");
    assert!(!fresh
        .audits()
        .iter()
        .any(|(kind, _)| kind == "ceo_understanding_requested"));
}

struct Fixture {
    root: std::path::PathBuf,
    planning: Uuid,
    input: Value,
    config: crate::Config,
}
impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("intake-fixture-{}", Uuid::new_v4()));
        company::operation(
            &root,
            "fixture",
            "owner",
            &json!({"op":"register","name":"SIMULATED intake"}),
        )
        .unwrap();
        let mut config: crate::Config = serde_json::from_slice(
            &std::fs::read(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../config/mock.json"),
            )
            .unwrap(),
        )
        .unwrap();
        config.planning_model_policy=Some(serde_json::from_value(json!({"failures_before_next":2,"candidates":[{"id":"first","model":{"provider":"local","model":"SIMULATED missing CEO","path":"models/missing-first.gguf"},"sha256":"b".repeat(64),"minimum_memory_mib":512},{"id":"judge","model":{"provider":"local","model":"SIMULATED missing judge","path":"models/missing-judge.gguf"},"sha256":"c".repeat(64),"minimum_memory_mib":512}]})).unwrap());
        let input = json!({"message":"Synthetic original task","expected_revision":0,"initial_planning":"adaptive","planning_mode":"reasoning","task_input":{"original_ask":"Synthetic original task","proposed_acceptance":["Keep the owner criterion"]}});
        Self {
            root,
            planning: Uuid::new_v4(),
            input,
            config,
        }
    }
    fn app(&self) -> crate::Shared {
        crate::ceo_planning::test_app(&self.root, &self.config)
    }
    fn admit(&self) -> Value {
        admit(
            &self.root,
            "fixture",
            "owner",
            self.planning,
            &self.input,
            &self.config,
            1,
        )
        .unwrap()
    }
    fn state(&self) -> Value {
        read(&self.root, "fixture", "owner", self.planning).unwrap()
    }
    fn command(&self) -> Value {
        json!({"op":"plan","turn":self.input})
    }
    fn audits(&self) -> Vec<(String, String)> {
        let db = db(&self.root, "fixture", "owner").unwrap();
        let mut query = db
            .prepare("SELECT kind,body FROM audit ORDER BY seq")
            .unwrap();
        let rows = query
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        rows
    }
    fn initial(&self, status: &str) -> Value {
        let mut session =
            crate::ceo_planning::begin(&self.root, "fixture", "owner", self.planning, &self.input)
                .unwrap();
        session["status"] = json!(status);
        session["proposal"] = json!({"status":"ready","question":"","definition_of_done":["Keep the owner criterion"],"assignments":[{"actor":self.config.agents[0].id,"task":"SIMULATED bounded contribution","tools":[],"acceptance":["Keep the owner criterion"]}],"native_contracts":{"sources":[],"artifacts":[]}});
        if status == "question" {
            session["proposal"] = json!({"status":"question","question":"Which supplied source should be used?","definition_of_done":[],"assignments":[],"native_contracts":{"sources":[],"artifacts":[]}});
        }
        crate::ceo_planning::commit_turn(
            &self.root,
            "fixture",
            "owner",
            self.planning,
            session,
            1024,
        )
        .unwrap()
    }
    fn review(&self, admission: &Value, session: &Value, status: &str) -> Value {
        let ceo =
            json!({"architecture":"ordered","agent_count":1,"rationale":"SIMULATED CEO opinion"});
        let review = json!({"verdict":if status=="ready_for_owner_review" {"accept"}else{"revise"},"architecture":"ordered","agent_count":1,"rationale":"SIMULATED independent opinion","coverage":[{"criterion":0,"stages":if status=="ready_for_owner_review" {json!([0])}else{json!([])},"status":if status=="ready_for_owner_review" {"covered"}else{"unclear"}}]});
        let reply = |v: &Value| json!({"text":v.to_string(),"usage":{"input":1,"output":1,"cost_usd":0,"source":"SIMULATED receipt, not task evidence"},"latency_ms":1,"local_execution":{"finish_reason":"stop","task_input_sha256":"d".repeat(64),"backend_pid":1,"port":1,"dispatched_at_ms":1,"received_at_ms":2}});
        let record = json!({"id":admission["assessment_id"],"planning_id":self.planning,"request":admission["review_request"],"status":status,"context":{"review_contract_version":2,"user_brief":requirement_messages(session).map(|m|json!({"role":"user","message":m["message"]})).collect::<Vec<_>>(),"planning_inputs":crate::architecture_review::planning_inputs(session),"proposal":session["proposal"],"proposal_sha256":crate::company_factory::digest(&session["proposal"]).unwrap(),"available_actors":self.config.agents.iter().map(|a|&a.id).collect::<Vec<_>>()},"models":{"ceo":{"sha256":"b".repeat(64)},"judge":{"sha256":"c".repeat(64)},"policy_sha256":admission["policy_sha256"]},"recommendation":ceo,"review":review,"dispatch":{"ceo":{"packet_sha256":"d".repeat(64)},"judge":{"packet_sha256":"d".repeat(64)}},"receipts":{"ceo":{"accepted_protocol":true,"reply":reply(&ceo)},"judge":{"accepted_protocol":true,"reply":reply(&review)}},"execution_authorized":false,"task_accepted":false});
        self.store(&record);
        record
    }
    fn store(&self, record: &Value) {
        let db = db(&self.root, "fixture", "owner").unwrap();
        db.execute_batch("CREATE TABLE IF NOT EXISTS architecture_assessments(id TEXT PRIMARY KEY,planning_id TEXT NOT NULL,state TEXT NOT NULL,body TEXT NOT NULL,sha256 TEXT NOT NULL)").unwrap();
        let encoded = record.to_string();
        db.execute(
            "INSERT OR REPLACE INTO architecture_assessments VALUES(?1,?2,?3,?4,?5)",
            params![
                record["id"].as_str(),
                self.planning.to_string(),
                record["status"].as_str(),
                encoded,
                gents_local_mcp::digest(encoded.as_bytes())
            ],
        )
        .unwrap();
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

#[tokio::test]
async fn completed_initial_review_recovers_without_a_new_turn_review_or_grant() {
    let f = Fixture::new();
    let admission = f.admit();
    let session = f.initial("ready");
    bind(
        &f.root, "fixture", "owner", f.planning, &admission, &session,
    )
    .unwrap();
    f.review(&admission, &session, "ready_for_owner_review");
    let app = f.app();
    let result = operation(&app, &f.root, "fixture", "owner", f.planning, &f.command())
        .await
        .unwrap();
    assert_eq!(result["continuation"]["status"], "ready_for_owner_review");
    assert_eq!(result["continuation"]["repairs"], 0);
    assert_eq!(
        result["task_request"]["input"]["proposed_acceptance"],
        json!(["Keep the owner criterion"])
    );
    assert_eq!(
        result["architecture_assessment"]["execution_authorized"],
        false
    );
    let before = f.audits();
    let replay = operation(
        &app,
        &f.root,
        "fixture",
        "owner",
        f.planning,
        &json!({"op":"resume_planning","assessment_id":admission["assessment_id"]}),
    )
    .await
    .unwrap();
    assert_eq!(replay, result);
    assert_eq!(f.audits(), before);
    let db = db(&f.root, "fixture", "owner").unwrap();
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM jobs", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        0
    );
}

#[tokio::test]
async fn native_negative_review_reuses_the_existing_question_checkpoint_without_replay() {
    let f = Fixture::new();
    let admission = f.admit();
    let session = f.initial("ready");
    bind(
        &f.root, "fixture", "owner", f.planning, &admission, &session,
    )
    .unwrap();
    let review = f.review(&admission, &session, "review_required");
    repair::start(
        &f.root,
        "fixture",
        "owner",
        f.planning,
        &review,
        &f.config,
        admission["policy_sha256"].as_str().unwrap(),
    )
    .unwrap();
    let input = json!({"expected_revision":1,"message_kind":"planning_repair","message":"SIMULATED retained diagnostic","repair_assessment":{"id":admission["assessment_id"],"sha256":gents_local_mcp::digest(review.to_string().as_bytes())}});
    let mut question =
        crate::ceo_planning::begin(&f.root, "fixture", "owner", f.planning, &input).unwrap();
    question["status"] = json!("question");
    crate::ceo_planning::commit_turn(&f.root, "fixture", "owner", f.planning, question, 1024)
        .unwrap();
    let app = f.app();
    let result = operation(&app, &f.root, "fixture", "owner", f.planning, &f.command())
        .await
        .unwrap();
    assert_eq!(result["continuation"]["status"], "awaiting_owner_input");
    assert_eq!(result["continuation"]["repairs"], 1);
    assert_eq!(result["revision"], 2);
    assert_eq!(result["task_request"], session["task_request"]);
    let before = f.audits();
    operation(&app, &f.root, "fixture", "owner", f.planning, &f.command())
        .await
        .unwrap();
    assert_eq!(f.audits(), before);
}

#[tokio::test]
async fn pending_turn_and_pending_assessment_are_inspected_not_dispatched_again() {
    let f = Fixture::new();
    let admission = f.admit();
    crate::ceo_planning::begin(&f.root, "fixture", "owner", f.planning, &f.input).unwrap();
    let app = f.app();
    let result = operation(&app, &f.root, "fixture", "owner", f.planning, &f.command())
        .await
        .unwrap();
    assert_eq!(
        result["continuation"]["status"],
        "planning_inspection_required"
    );
    assert_eq!(f.state()["status"], "generating");
    let mut completed = f.state();
    completed["status"] = json!("ready");
    completed["proposal"] = json!({"status":"ready","question":"","definition_of_done":["Keep the owner criterion"],"assignments":[{"actor":f.config.agents[0].id,"task":"SIMULATED","tools":[],"acceptance":["Keep the owner criterion"]}],"native_contracts":{"sources":[],"artifacts":[]}});
    crate::ceo_planning::commit_turn(&f.root, "fixture", "owner", f.planning, completed, 1024)
        .unwrap();
    let session = f.state();
    bind(
        &f.root, "fixture", "owner", f.planning, &admission, &session,
    )
    .unwrap();
    let mut pending = f.review(&admission, &session, "pending_ceo");
    pending["receipts"] = json!({});
    f.store(&pending);
    let result = operation(&app, &f.root, "fixture", "owner", f.planning, &f.command())
        .await
        .unwrap();
    assert_eq!(
        result["continuation"]["status"],
        "assessment_inspection_required"
    );
    assert_eq!(result["architecture_assessment"]["status"], "pending_ceo");
    let before = f.audits();
    operation(&app, &f.root, "fixture", "owner", f.planning, &f.command())
        .await
        .unwrap();
    assert_eq!(f.audits(), before);
}

#[tokio::test]
async fn stop_scope_configuration_and_owner_changes_do_not_renew_intake() {
    let f = Fixture::new();
    let admission = f.admit();
    crate::ceo_planning::begin(&f.root, "fixture", "owner", f.planning, &f.input).unwrap();
    let app = f.app();
    assert!(
        operation(&app, &f.root, "fixture", "other", f.planning, &f.command())
            .await
            .is_err()
    );
    let stopped = operation(
        &app,
        &f.root,
        "fixture",
        "owner",
        f.planning,
        &json!({"op":"stop_planning","assessment_id":admission["assessment_id"]}),
    )
    .await
    .unwrap();
    assert_eq!(stopped["continuation"]["status"], "stop_requested");
    let result = operation(&app, &f.root, "fixture", "owner", f.planning, &f.command())
        .await
        .unwrap();
    assert_eq!(result["continuation"]["status"], "stopped");
    assert_eq!(f.state()["status"], "generating");
    let mut config = f.config.clone();
    config.max_tokens += 1;
    assert!(admit(&f.root, "fixture", "owner", f.planning, &f.input, &config, 1).is_err());
    let mut changed = f.input.clone();
    changed["message"] = json!("Different owner requirement");
    assert!(admit(&f.root, "fixture", "owner", f.planning, &changed, &f.config, 1).is_err());
    for extra in ["maximum_repairs", "model", "execution_authorized"] {
        let mut request = f.command();
        request[extra] = json!(true);
        assert!(
            operation(&app, &f.root, "fixture", "owner", f.planning, &request)
                .await
                .is_err()
        );
    }
    let separate_job =
        crate::workflow::ControllerLease::acquire(&f.root, "fixture", "owner", f.planning).unwrap();
    assert!(
        operation(&app, &f.root, "fixture", "owner", f.planning, &f.command())
            .await
            .is_ok()
    );
    let held = crate::workflow::ControllerLease::acquire(
        &f.root,
        "fixture",
        "owner",
        controller_id(f.planning).unwrap(),
    )
    .unwrap();
    assert!(
        operation(&app, &f.root, "fixture", "owner", f.planning, &f.command())
            .await
            .is_err()
    );
    drop(held);
    drop(separate_job);
}

#[tokio::test]
async fn real_cache_path_answers_without_native_models_or_an_initial_review() {
    let mut f = Fixture::new();
    let ask = "When is the synthetic checkpoint?";
    f.input = json!({"message":ask,"expected_revision":0,"initial_planning":"adaptive"});
    let now = crate::now_ms();
    let source = json!({"op":"ingest","source":{"source_id":"fixture-note","revision":"fixture-v1","title":"Synthetic source","domain":"fixture","language":"en","text":"Thursday","observed_at_ms":now,"valid_until_ms":now+60000,"lookups":[{"exact_ask":ask,"temporal_scope":"","context_independent":true,"start_byte":0,"end_byte":8}]}});
    let runtime = crate::company_factory::digest(&json!(&f.config)).unwrap();
    crate::task_frontdoor::operation(
        &f.root,
        "fixture",
        "owner",
        &runtime,
        serde_json::from_value(source).unwrap(),
    )
    .unwrap();
    let app = f.app();
    let result = operation(&app, &f.root, "fixture", "owner", f.planning, &f.command())
        .await
        .unwrap();
    assert_eq!(result["status"], "answered");
    assert_eq!(result["task_result"]["answer"], "Thursday");
    assert_eq!(
        result["task_result"]["measurements"]["generative_model_calls"],
        0
    );
    assert_eq!(result["continuation"]["status"], "answered");
    assert!(!repair::existing_assessment(
        &f.root,
        "fixture",
        "owner",
        serde_json::from_value(result["intake"]["assessment_id"].clone()).unwrap()
    )
    .unwrap());
    let before = f.audits();
    operation(&app, &f.root, "fixture", "owner", f.planning, &f.command())
        .await
        .unwrap();
    assert_eq!(f.audits(), before);
}

#[tokio::test]
async fn an_initial_question_stays_owner_input_and_a_changed_contract_stops_old_intake() {
    let f = Fixture::new();
    f.admit();
    let initial = f.initial("question");
    let app = f.app();
    let result = operation(&app, &f.root, "fixture", "owner", f.planning, &f.command())
        .await
        .unwrap();
    assert_eq!(result["continuation"]["status"], "awaiting_owner_input");
    assert_eq!(result["task_request"], initial["task_request"]);
    let mut clarified = crate::ceo_planning::begin(
        &f.root,
        "fixture",
        "owner",
        f.planning,
        &json!({"expected_revision":1,"message":"New actual owner clarification"}),
    )
    .unwrap();
    clarified["status"] = json!("question");
    crate::ceo_planning::commit_turn(&f.root, "fixture", "owner", f.planning, clarified, 1024)
        .unwrap();
    let before = f.audits();
    assert!(
        operation(&app, &f.root, "fixture", "owner", f.planning, &f.command())
            .await
            .is_err()
    );
    assert_eq!(f.audits(), before);
}

#[tokio::test]
async fn missing_native_model_fails_without_a_simulated_reply_or_review() {
    let mut f = Fixture::new();
    f.config.admin_judge = Some(
        f.config.planning_model_policy.as_ref().unwrap().candidates[0]
            .model
            .clone(),
    );
    let app = f.app();
    let result = operation(&app, &f.root, "fixture", "owner", f.planning, &f.command())
        .await
        .unwrap();
    assert_eq!(result["status"], "failed");
    assert_eq!(result["continuation"]["status"], "planning_failed");
    assert_eq!(result["policy_installed"], false);
    assert_eq!(result["tools_executed"], false);
    assert_eq!(result["continuation"]["execution_authorized"], false);
    assert!(!repair::existing_assessment(
        &f.root,
        "fixture",
        "owner",
        serde_json::from_value(result["intake"]["assessment_id"].clone()).unwrap()
    )
    .unwrap());
}

#[tokio::test]
async fn independent_clarification_waits_without_fabricating_owner_input_or_spending_repairs() {
    let f = Fixture::new();
    let admission = f.admit();
    let session = f.initial("ready");
    bind(
        &f.root, "fixture", "owner", f.planning, &admission, &session,
    )
    .unwrap();
    let mut review = f.review(&admission, &session, "review_required");
    review["review"]["verdict"] = json!("clarify");
    review["receipts"]["judge"]["reply"]["text"] = json!(review["review"].to_string());
    f.store(&review);
    let app = f.app();
    let result = operation(&app, &f.root, "fixture", "owner", f.planning, &f.command())
        .await
        .unwrap();
    assert_eq!(result["continuation"]["status"], "awaiting_owner_input");
    assert_eq!(result["continuation"]["repairs"], 0);
    assert_eq!(result["revision"], 1);
    assert_eq!(result["messages"], session["messages"]);
    assert_eq!(result["task_request"], session["task_request"]);
    let before = f.audits();
    operation(
        &app,
        &f.root,
        "fixture",
        "owner",
        f.planning,
        &json!({"op":"resume_planning","assessment_id":admission["assessment_id"]}),
    )
    .await
    .unwrap();
    assert_eq!(f.audits(), before);
    review["receipts"]["judge"]["accepted_protocol"] = json!(false);
    f.store(&review);
    assert!(
        operation(&app, &f.root, "fixture", "owner", f.planning, &f.command())
            .await
            .is_err()
    );
}

#[tokio::test]
async fn resume_before_committed_turn_requires_inspection_and_never_invents_the_missing_request() {
    let f = Fixture::new();
    let admission = f.admit();
    let app = f.app();
    let before = f.audits();
    let result = operation(
        &app,
        &f.root,
        "fixture",
        "owner",
        f.planning,
        &json!({"op":"resume_planning","assessment_id":admission["assessment_id"]}),
    )
    .await
    .unwrap();
    assert_eq!(result["status"], "intake_inspection_required");
    assert_eq!(result["execution_authorized"], false);
    assert_eq!(f.audits(), before);
    assert!(!session_exists(&db(&f.root, "fixture", "owner").unwrap(), f.planning).unwrap());
}

#[tokio::test]
async fn a_later_independent_clarification_keeps_the_second_repair_allowance_unspent() {
    let f = Fixture::new();
    let admission = f.admit();
    let session = f.initial("ready");
    bind(
        &f.root, "fixture", "owner", f.planning, &admission, &session,
    )
    .unwrap();
    let first = f.review(&admission, &session, "review_required");
    repair::start(
        &f.root,
        "fixture",
        "owner",
        f.planning,
        &first,
        &f.config,
        admission["policy_sha256"].as_str().unwrap(),
    )
    .unwrap();
    let input = json!({"expected_revision":1,"message_kind":"planning_repair","message":"SIMULATED first repair","repair_assessment":{"id":admission["assessment_id"],"sha256":gents_local_mcp::digest(first.to_string().as_bytes())}});
    let mut next =
        crate::ceo_planning::begin(&f.root, "fixture", "owner", f.planning, &input).unwrap();
    next["status"] = json!("ready");
    next["proposal"] = session["proposal"].clone();
    let next =
        crate::ceo_planning::commit_turn(&f.root, "fixture", "owner", f.planning, next, 1024)
            .unwrap();
    let initial: Uuid = serde_json::from_value(admission["assessment_id"].clone()).unwrap();
    let id = repair::assessment_id(f.planning, initial, initial, 2).unwrap();
    let mut second = admission.clone();
    second["assessment_id"] = json!(id);
    second["review_request"]["expected_revision"] = json!(2);
    let mut review = f.review(&second, &next, "review_required");
    review["review"]["verdict"] = json!("clarify");
    review["receipts"]["judge"]["reply"]["text"] = json!(review["review"].to_string());
    f.store(&review);
    let app = f.app();
    let result = operation(&app, &f.root, "fixture", "owner", f.planning, &f.command())
        .await
        .unwrap();
    assert_eq!(result["continuation"]["status"], "awaiting_owner_input");
    assert_eq!(result["continuation"]["repairs"], 1);
    assert_eq!(result["revision"], 2);
    assert_eq!(result["architecture_assessment"]["id"], id.to_string());
    let before = f.audits();
    operation(
        &app,
        &f.root,
        "fixture",
        "owner",
        f.planning,
        &json!({"op":"resume_planning","assessment_id":initial}),
    )
    .await
    .unwrap();
    assert_eq!(f.audits(), before);
}
