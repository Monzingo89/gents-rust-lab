//! Explicitly simulated native records. These tests exercise durable control
//! flow and denial, never local-model capability or actual task completion.
use super::*;
use std::path::PathBuf;

#[test]
fn optional_initial_protocol_does_not_rehash_retained_legacy_continuations() {
    let mut session =
        json!({"messages":[],"task_request":{"original_ask":"Retained owner request"}});
    let legacy = contract(&session);
    assert!(legacy.get("initial_planning").is_none());
    session["initial_planning"] = json!("adaptive");
    let adaptive = contract(&session);
    assert_eq!(adaptive["initial_planning"], "adaptive");
    assert_ne!(digest(&legacy).unwrap(), digest(&adaptive).unwrap());
}

struct Fixture {
    root: PathBuf,
    planning: Uuid,
    initial: Uuid,
    config: crate::Config,
}
impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!("ceo-continuation-{}", Uuid::new_v4()));
        std::fs::create_dir(&root).unwrap();
        company::operation(
            &root,
            "fixture",
            "owner",
            &json!({"op":"register","name":"SIMULATED continuation fixture"}),
        )
        .unwrap();
        let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut config: crate::Config =
            serde_json::from_slice(&std::fs::read(repo.join("config/mock.json")).unwrap()).unwrap();
        config.planning_model_policy=Some(serde_json::from_value(json!({"failures_before_next":2,"candidates":[{"id":"first","model":{"provider":"local","model":"SIMULATED first","path":"models/fixture-missing-first.gguf"},"sha256":"b".repeat(64),"minimum_memory_mib":512},{"id":"second","model":{"provider":"local","model":"SIMULATED second","path":"models/fixture-missing-second.gguf"},"sha256":"c".repeat(64),"minimum_memory_mib":512}]})).unwrap());
        let f = Self {
            root,
            planning: Uuid::new_v4(),
            initial: Uuid::new_v4(),
            config,
        };
        let mut session=super::super::begin(&f.root,"fixture","owner",f.planning,&json!({"expected_revision":0,"message":"Synthetic original task","planning_mode":"reasoning","task_input":{"original_ask":"Synthetic original task","proposed_acceptance":["Preserve the original criterion"]}})).unwrap();
        session["status"] = json!("ready");
        session["proposal"] = Self::proposal();
        super::super::commit_turn(&f.root, "fixture", "owner", f.planning, session, 1024).unwrap();
        f.store_review(f.initial, 1, true, "review_required");
        f
    }
    fn proposal() -> Value {
        json!({"status":"ready","question":"","native_contracts":{"sources":[],"artifacts":[]},"definition_of_done":["Preserve the original criterion"],"assignments":[{"actor":"Worker","task":"SIMULATED bounded contribution","tools":[],"acceptance":["Original criterion"]}]})
    }
    fn policy(&self) -> String {
        self.config
            .planning_model_policy
            .as_ref()
            .unwrap()
            .digest()
            .unwrap()
    }
    fn db(&self) -> Connection {
        db(&self.root, "fixture", "owner").unwrap()
    }
    fn session(&self) -> Value {
        read(&self.root, "fixture", "owner", self.planning).unwrap()
    }
    fn source(&self, id: Uuid) -> Value {
        crate::architecture_review::read(&self.root, "fixture", "owner", id).unwrap()
    }
    fn command(&self, op: &str) -> Value {
        json!({"op":op,"expected_revision":1,"assessment_id":self.initial})
    }
    fn admit(&self) -> Value {
        start(
            &self.root,
            "fixture",
            "owner",
            self.planning,
            &self.source(self.initial),
            &self.config,
            &self.policy(),
        )
        .unwrap()
    }
    fn store_review(&self, id: Uuid, revision: u64, negative: bool, state: &str) {
        let proposal = Self::proposal();
        let recommendation =
            json!({"architecture":"ordered","agent_count":1,"rationale":"SIMULATED CEO opinion"});
        let review = json!({"verdict":if negative {"revise"} else {"accept"},"architecture":"ordered","agent_count":1,"rationale":"SIMULATED independent opinion","coverage":[{"criterion":0,"stages":[0],"status":"covered"}]});
        let reply = |value: &Value| json!({"text":value.to_string(),"usage":{"input":10,"output":5,"cost_usd":0.0,"source":"SIMULATED receipt; no inference"},"latency_ms":1,"local_execution":{"finish_reason":"stop","task_input_sha256":"d".repeat(64),"backend_pid":1,"port":1,"dispatched_at_ms":1,"received_at_ms":2}});
        let record = json!({"id":id,"planning_id":self.planning,"status":state,"request":{"expected_revision":revision,"speed":"patient","maximum_elapsed_seconds":300},"context":{"review_contract_version":2,"proposal":proposal,"proposal_sha256":digest(&proposal).unwrap(),"available_actors":["Worker","Critic"],"user_brief":requirements(&self.session())},"models":{"policy_sha256":self.policy(),"ceo":{"sha256":"b".repeat(64)},"judge":{"sha256":"c".repeat(64)}},"recommendation":recommendation,"review":review,"dispatch":{"ceo":{"packet_sha256":"d".repeat(64)},"judge":{"packet_sha256":"d".repeat(64)}},"receipts":{"ceo":{"accepted_protocol":true,"reply":reply(&recommendation)},"judge":{"accepted_protocol":true,"reply":reply(&review)}},"execution_authorized":false,"task_accepted":false});
        self.write_review(&record);
    }
    fn write_review(&self, record: &Value) {
        let db = self.db();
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
    fn begin_repair(&self, source: Uuid) -> Value {
        let Prepared::Dispatch(input) = prepare(
            &self.root,
            "fixture",
            "owner",
            self.planning,
            &self.source(source),
            &self.policy(),
        )
        .unwrap() else {
            panic!("fixture needs a fresh bounded repair");
        };
        assert_eq!(input["message_kind"], "planning_repair");
        assert_eq!(input["message"], MESSAGE);
        super::super::begin(&self.root, "fixture", "owner", self.planning, &input).unwrap()
    }
    fn finish_repair(&self, source: Uuid, negative: bool, state: &str) -> Uuid {
        let mut session = self.begin_repair(source);
        let revision = session["revision"].as_u64().unwrap();
        session["status"] = json!("ready");
        session["proposal"] = Self::proposal();
        super::super::commit_turn(&self.root, "fixture", "owner", self.planning, session, 1024)
            .unwrap();
        let id = assessment_id(self.planning, self.initial, source, revision).unwrap();
        self.store_review(id, revision, negative, state);
        id
    }
    fn count(&self, kind: &str) -> i64 {
        self.db()
            .query_row(
                "SELECT COUNT(*) FROM audit WHERE run_id=?1 AND kind=?2",
                params![self.planning.to_string(), kind],
                |r| r.get(0),
            )
            .unwrap()
    }
    fn app(&self) -> crate::Shared {
        crate::ceo_planning::test_app(&self.root, &self.config)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

#[tokio::test]
async fn replay_recovers_the_review_chain_without_renewing_attempts_or_approving_execution() {
    let f = Fixture::new();
    let original = contract(&f.session());
    let start = f.admit();
    let first = f.finish_repair(f.initial, true, "review_required");
    let final_review = f.finish_repair(first, false, "ready_for_owner_review");
    let turns = f.count("ceo_planning_started");
    let app = f.app();
    let result = operation(
        &app,
        &f.root,
        "fixture",
        "owner",
        f.planning,
        &f.command("continue"),
    )
    .await
    .unwrap();
    assert_eq!(result["revision"], 3);
    assert_eq!(result["continuation"]["status"], "ready_for_owner_review");
    assert_eq!(
        result["architecture_assessment"]["id"],
        final_review.to_string()
    );
    assert_eq!(result["continuation"]["execution_authorized"], false);
    assert_eq!(result["continuation"]["task_accepted"], false);
    assert_eq!(contract(&f.session()), original);
    assert_eq!(f.count("ceo_planning_started"), turns);
    let checkpoints = f.count("ceo_continuation_checkpoint");
    let recovered = operation(
        &f.app(),
        &f.root,
        "fixture",
        "owner",
        f.planning,
        &f.command("continue"),
    )
    .await
    .unwrap();
    assert_eq!(recovered["continuation"], result["continuation"]);
    assert_eq!(f.count("ceo_continuation_checkpoint"), checkpoints);
    assert_eq!(f.admit(), start);
    assert_eq!(f.count("ceo_continuation_started"), 1);
    assert_eq!(f.count("ceo_planning_started"), turns);
}

#[tokio::test]
async fn rejected_review_chain_cannot_reset_its_frozen_repair_allowance() {
    let f = Fixture::new();
    f.admit();
    let first = f.finish_repair(f.initial, true, "review_required");
    f.finish_repair(first, true, "review_required");
    let turns = f.count("ceo_planning_started");
    for _ in 0..2 {
        let result = operation(
            &f.app(),
            &f.root,
            "fixture",
            "owner",
            f.planning,
            &f.command("continue"),
        )
        .await
        .unwrap();
        assert_eq!(
            result["continuation"]["status"],
            "repair_allowance_exhausted"
        );
        assert_eq!(result["continuation"]["repairs"], 2);
        assert_eq!(f.count("ceo_planning_started"), turns);
    }
    let mut extra = f.command("continue");
    extra["maximum_repairs"] = json!(8);
    assert!(
        operation(&f.app(), &f.root, "fixture", "owner", f.planning, &extra)
            .await
            .is_err()
    );
    assert_eq!(f.count("ceo_continuation_started"), 1);
}

#[tokio::test]
async fn pending_planning_and_pending_assessments_are_inspected_without_replay() {
    let f = Fixture::new();
    f.admit();
    f.begin_repair(f.initial);
    let turns = f.count("ceo_planning_started");
    let result = operation(
        &f.app(),
        &f.root,
        "fixture",
        "owner",
        f.planning,
        &f.command("continue"),
    )
    .await
    .unwrap();
    assert_eq!(
        result["continuation"]["status"],
        "pending_planning_inspection"
    );
    assert_eq!(result["status"], "generating");
    let again = operation(
        &f.app(),
        &f.root,
        "fixture",
        "owner",
        f.planning,
        &f.command("continue"),
    )
    .await
    .unwrap();
    assert_eq!(again["continuation"], result["continuation"]);
    assert_eq!(f.count("ceo_planning_started"), turns);

    let f = Fixture::new();
    f.admit();
    f.finish_repair(f.initial, true, "pending_judge");
    let turns = f.count("ceo_planning_started");
    let result = operation(
        &f.app(),
        &f.root,
        "fixture",
        "owner",
        f.planning,
        &f.command("continue"),
    )
    .await
    .unwrap();
    assert_eq!(
        result["continuation"]["status"],
        "assessment_inspection_required"
    );
    assert_eq!(f.count("ceo_planning_started"), turns);
}

#[tokio::test]
async fn owner_stop_and_clarification_or_config_changes_prevent_the_next_phase() {
    let f = Fixture::new();
    f.admit();
    let stop = json!({"op":"stop_continuation","assessment_id":f.initial});
    let result = operation(&f.app(), &f.root, "fixture", "owner", f.planning, &stop)
        .await
        .unwrap();
    assert_eq!(result["continuation"]["status"], "stop_requested");
    assert!(result["continuation"]["repairs"].is_null());
    let result = operation(
        &f.app(),
        &f.root,
        "fixture",
        "owner",
        f.planning,
        &f.command("continue"),
    )
    .await
    .unwrap();
    assert_eq!(result["continuation"]["status"], "stopped");
    assert_eq!(f.count("ceo_planning_started"), 1);

    let f = Fixture::new();
    f.admit();
    let mut session = super::super::begin(
        &f.root,
        "fixture",
        "owner",
        f.planning,
        &json!({"expected_revision":1,"message":"Owner supplied a new substantive requirement"}),
    )
    .unwrap();
    session["status"] = json!("question");
    super::super::commit_turn(&f.root, "fixture", "owner", f.planning, session, 1024).unwrap();
    assert!(operation(
        &f.app(),
        &f.root,
        "fixture",
        "owner",
        f.planning,
        &f.command("continue")
    )
    .await
    .is_err());
    assert_eq!(f.count("ceo_planning_started"), 2);

    let mut f = Fixture::new();
    f.admit();
    f.config.max_run_seconds += 1;
    assert!(operation(
        &f.app(),
        &f.root,
        "fixture",
        "owner",
        f.planning,
        &f.command("continue")
    )
    .await
    .is_err());
    assert_eq!(f.count("ceo_planning_started"), 1);
}

#[test]
fn canonical_native_review_and_exact_scope_are_required_before_constructing_repair() {
    let f = Fixture::new();
    let source = f.source(f.initial);
    assert!(prepare(
        &f.root,
        "fixture",
        "other",
        f.planning,
        &source,
        &f.policy()
    )
    .is_err());
    assert!(prepare(
        &f.root,
        "fixture",
        "owner",
        Uuid::new_v4(),
        &source,
        &f.policy()
    )
    .is_err());
    assert!(prepare(
        &f.root,
        "fixture",
        "owner",
        f.planning,
        &source,
        &"f".repeat(64)
    )
    .is_err());
    let mut changed = source.clone();
    changed["receipts"]["judge"]["reply"]["local_execution"]["finish_reason"] = json!("length");
    f.write_review(&changed);
    assert!(prepare(
        &f.root,
        "fixture",
        "owner",
        f.planning,
        &changed,
        &f.policy()
    )
    .is_err());
    assert_eq!(f.count("ceo_planning_started"), 1);
    f.write_review(&source);
    let Prepared::Dispatch(input) = prepare(
        &f.root,
        "fixture",
        "owner",
        f.planning,
        &source,
        &f.policy(),
    )
    .unwrap() else {
        panic!("fresh valid fixture should construct one repair");
    };
    assert_eq!(input["expected_revision"], 1);
    assert_eq!(input["message_kind"], "planning_repair");
    assert_eq!(input["repair_assessment"]["id"], f.initial.to_string());
    let mut requirements = input.clone();
    requirements["message_kind"] = json!("requirements");
    assert!(super::super::begin(&f.root, "fixture", "owner", f.planning, &requirements).is_err());
    let mut unknown = input;
    unknown["repair_assessment"]["unexpected"] = json!(true);
    assert!(super::super::begin(&f.root, "fixture", "owner", f.planning, &unknown).is_err());
    assert_eq!(f.count("ceo_planning_started"), 1);
}

#[test]
fn controller_fence_and_deterministic_assessment_identity_are_scoped() {
    let f = Fixture::new();
    let _lease =
        crate::workflow::ControllerLease::acquire(&f.root, "fixture", "owner", f.initial).unwrap();
    assert!(
        crate::workflow::ControllerLease::acquire(&f.root, "fixture", "owner", f.initial).is_err()
    );
    let a = assessment_id(f.planning, f.initial, f.initial, 2).unwrap();
    assert_eq!(
        a,
        assessment_id(f.planning, f.initial, f.initial, 2).unwrap()
    );
    assert_ne!(
        a,
        assessment_id(f.planning, Uuid::new_v4(), f.initial, 2).unwrap()
    );
    assert_ne!(
        a,
        assessment_id(Uuid::new_v4(), f.initial, f.initial, 2).unwrap()
    );
    assert_ne!(
        a,
        assessment_id(f.planning, f.initial, f.initial, 3).unwrap()
    );
}
