//! Real persisted checkpoints with simulated models; no inference qualification.
use anyhow::Result;
use gents_local_mcp::task_engine::{
    adaptive::{self, Observer},
    checkpoint::{Checkpoint, Store},
    contracts::*,
    intake,
    resources::*,
    routing,
    workflows::*,
};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};

struct Disk {
    root: PathBuf,
    stop_after_receipt: AtomicBool,
    stop_before_transform: AtomicBool,
}
impl Disk {
    fn new() -> Self {
        let root =
            std::env::temp_dir().join(format!("gents-continuation-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&root).unwrap();
        Self {
            root,
            stop_after_receipt: AtomicBool::new(false),
            stop_before_transform: AtomicBool::new(false),
        }
    }
}
impl Drop for Disk {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}
impl Store for Disk {
    fn load(&self) -> Result<Option<Checkpoint>> {
        let path = self.root.join("checkpoint.json");
        if !path.exists() {
            return Ok(None);
        }
        Ok(Some(serde_json::from_slice(&std::fs::read(path)?)?))
    }
    fn save(&self, state: &Checkpoint) -> Result<()> {
        let path = self.root.join("checkpoint.tmp");
        std::fs::write(&path, serde_json::to_vec(state)?)?;
        std::fs::rename(path, self.root.join("checkpoint.json"))?;
        if state.receipts.len() == 1 && self.stop_after_receipt.swap(false, Ordering::Relaxed) {
            anyhow::bail!("injected loss after durable node receipt")
        }
        if state.attempts.contains_key("transform")
            && !state.receipts.contains_key("transform")
            && self.stop_before_transform.swap(false, Ordering::Relaxed)
        {
            anyhow::bail!("injected loss after reservation before model call")
        }
        Ok(())
    }
}
#[derive(Default)]
struct WorkerFixture {
    calls: Mutex<Vec<String>>,
    stall_peer: bool,
    insufficient: bool,
}
impl Worker for WorkerFixture {
    fn generate<'a>(
        &'a self,
        _model: &'a str,
        input: &'a StageInput,
        _tokens: u32,
        _cancel: &'a AtomicBool,
    ) -> FutureResult<'a, ModelOutput> {
        Box::pin(async move {
            assert_eq!(
                input.task.original_ask,
                "Assess the original local draft and retain uncertainty"
            );
            self.calls.lock().unwrap().push(input.node_id.clone());
            if self.stall_peer && input.node_id == "peer_b" {
                std::future::pending::<()>().await;
            }
            if self.insufficient {
                return Ok(ModelOutput { text:json!({"status":"insufficient","answer":"","citations":[],"missing_evidence":["SIMULATED unavailable evidence"],"tool":null}).to_string(), input_tokens:Some(10),output_tokens:Some(8),memory_bytes:None,generative_model_calls:Some(1) });
            }
            Ok(ModelOutput { text:json!({"status":"answer","answer":format!("Unverified {} draft",input.node_id),"citations":[],"missing_evidence":[],"tool":null}).to_string(),input_tokens:Some(10),output_tokens:Some(8),memory_bytes:Some(1024),generative_model_calls:Some(1) })
        })
    }
}
impl intake::IntakeWorker for WorkerFixture {
    fn analyze<'a>(
        &'a self,
        _model: &'a str,
        _packet: &'a intake::Packet,
        _tokens: u32,
        _cancel: &'a AtomicBool,
    ) -> FutureResult<'a, ModelOutput> {
        Box::pin(async { anyhow::bail!("intake must not repeat during continuation") })
    }
}
impl ReadTools for WorkerFixture {
    fn call<'a>(&'a self, _request: &'a ToolRequest) -> FutureResult<'a, Value> {
        Box::pin(async { anyhow::bail!("no read tools requested by these fixtures") })
    }
}
fn setup(
    template: &str,
) -> (
    TaskRequest,
    ExecutionPlan,
    ExecutionPolicy,
    BTreeMap<String, ResolvedModel>,
    Scheduler,
) {
    let request=TaskRequest::from_input(serde_json::from_value(json!({"original_ask":"Assess the original local draft and retain uncertainty","constraints":["No paid inference"]})).unwrap()).unwrap();
    let scope = AccessScope {
        tenant: "one".into(),
        subject: "alice".into(),
        effective_access_sha256: "current-access".into(),
        policy_revision: "v1".into(),
        profile_revision: "v1".into(),
        runtime_revision: "fixture-runtime".into(),
        conversation_sha256: "explicit".into(),
        allowed_sources: BTreeSet::new(),
    };
    let mut policy = ExecutionPolicy::read_only(scope, gents_local_mcp::now_ms());
    policy.max_model_calls = 16;
    policy.max_tokens = 8192;
    policy.max_depth = 2;
    policy.max_fan_out = 2;
    policy.max_concurrency = 2;
    policy.max_retries = 1;
    policy.deadline_ms = gents_local_mcp::now_ms() + 60000;
    let mut plan = routing::factory(&request, template, "general", Some("fixture")).unwrap();
    plan.resolved_models
        .insert("fixture".into(), "pinned-fixture".into());
    let models = BTreeMap::from([(
        "fixture".into(),
        ResolvedModel {
            id: "fixture".into(),
            identity: "pinned-fixture".into(),
            memory: MemoryEstimate {
                weights_bytes: 1,
                adapters_bytes: 0,
                kv_bytes: 1,
                context_bytes: 1,
                runtime_bytes: 1,
                headroom_bytes: 1,
                provenance: "fixture estimate".into(),
            },
            local: true,
            context_bytes: 64000,
            evaluated_profiles: routing::profiles().keys().cloned().collect(),
        },
    )]);
    (
        request,
        plan,
        policy,
        models,
        Scheduler::new(2, 8 * 1024 * 1024).unwrap(),
    )
}
fn executor<'a>(
    worker: &'a WorkerFixture,
    models: &'a BTreeMap<String, ResolvedModel>,
    scheduler: &'a Scheduler,
) -> Executor<'a> {
    Executor {
        worker,
        tools: worker,
        scheduler,
        models,
        limits: Limits {
            per_call_tokens: 128,
            ..Limits::default()
        },
        profiles: None,
        validators: None,
    }
}
fn budget(policy: &ExecutionPolicy) -> Budget {
    Budget::new(policy, 4, Arc::new(AtomicBool::new(false)))
}

#[tokio::test]
async fn reopened_checkpoint_consumes_completed_prefix_without_repeating_model_calls() {
    let (request, plan, mut policy, models, scheduler) = setup("pipeline/v1");
    policy.max_model_calls = 3;
    policy.max_tokens = 384;
    let disk = Disk::new();
    disk.stop_after_receipt.store(true, Ordering::Relaxed);
    let first = WorkerFixture::default();
    let interrupted = executor(&first, &models, &scheduler)
        .execute_checkpointed(
            &request,
            &plan,
            &policy,
            vec![],
            &budget(&policy),
            Some(&disk),
        )
        .await
        .unwrap();
    assert!(interrupted.answer.is_none());
    assert_eq!(first.calls.lock().unwrap().as_slice(), ["draft"]);
    let bytes = std::fs::read(disk.root.join("checkpoint.json")).unwrap();
    let reopened: Checkpoint = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(reopened.request.input, request.input);
    assert_eq!(reopened.receipts.len(), 1);
    let after_restart = WorkerFixture::default();
    let outcome = executor(&after_restart, &models, &scheduler)
        .execute_checkpointed(
            &request,
            &plan,
            &policy,
            vec![],
            &budget(&policy),
            Some(&disk),
        )
        .await
        .unwrap();
    assert_eq!(
        after_restart.calls.lock().unwrap().as_slice(),
        ["transform", "final"]
    );
    assert_eq!(outcome.consumption.reserved_calls, 3);
    assert_eq!(outcome.receipts.len(), 3);
    assert_eq!(outcome.verification_state, "generation_only_unverified");
    assert!(outcome.answer.is_some());
}

#[tokio::test]
async fn uncertain_reservations_are_not_refunded_and_usage_stays_unknown() {
    let (request, plan, policy, models, scheduler) = setup("pipeline/v1");
    let disk = Disk::new();
    disk.stop_before_transform.store(true, Ordering::Relaxed);
    let first = WorkerFixture::default();
    let _ = executor(&first, &models, &scheduler)
        .execute_checkpointed(
            &request,
            &plan,
            &policy,
            vec![],
            &budget(&policy),
            Some(&disk),
        )
        .await
        .unwrap();
    assert_eq!(first.calls.lock().unwrap().as_slice(), ["draft"]);
    assert_eq!(disk.load().unwrap().unwrap().consumption.reserved_calls, 2);
    let after_restart = WorkerFixture::default();
    let outcome = executor(&after_restart, &models, &scheduler)
        .execute_checkpointed(
            &request,
            &plan,
            &policy,
            vec![],
            &budget(&policy),
            Some(&disk),
        )
        .await
        .unwrap();
    assert_eq!(outcome.consumption.reserved_calls, 4);
    let recovered = outcome
        .receipts
        .iter()
        .find(|r| r.node == "transform")
        .unwrap();
    assert_eq!(recovered.attempts, 2);
    assert_eq!(recovered.generative_model_calls, None);
    assert_eq!(recovered.input_tokens, None);
    assert_eq!(recovered.output_tokens, None);
}

#[tokio::test]
async fn changed_authority_or_corrupt_receipts_cannot_dispatch_a_new_model() {
    let (request, plan, policy, models, scheduler) = setup("pipeline/v1");
    let disk = Disk::new();
    disk.stop_after_receipt.store(true, Ordering::Relaxed);
    let first = WorkerFixture::default();
    let _ = executor(&first, &models, &scheduler)
        .execute_checkpointed(
            &request,
            &plan,
            &policy,
            vec![],
            &budget(&policy),
            Some(&disk),
        )
        .await
        .unwrap();
    let restarted = WorkerFixture::default();
    let mut revoked = policy.clone();
    revoked.scope.effective_access_sha256 = "revoked".into();
    assert!(executor(&restarted, &models, &scheduler)
        .execute_checkpointed(
            &request,
            &plan,
            &revoked,
            vec![],
            &budget(&revoked),
            Some(&disk)
        )
        .await
        .is_err());
    let mut state = disk.load().unwrap().unwrap();
    state.receipts.get_mut("draft").unwrap().model = "foreign-model".into();
    disk.save(&state).unwrap();
    assert!(executor(&restarted, &models, &scheduler)
        .execute_checkpointed(
            &request,
            &plan,
            &policy,
            vec![],
            &budget(&policy),
            Some(&disk)
        )
        .await
        .is_err());
    assert!(restarted.calls.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_parallel_completion_is_durable_while_another_model_is_pending() {
    let (request, plan, policy, models, scheduler) = setup("peer/v1");
    let disk = Disk::new();
    let first = WorkerFixture {
        stall_peer: true,
        ..Default::default()
    };
    let engine = executor(&first, &models, &scheduler);
    let limits = budget(&policy);
    assert!(tokio::time::timeout(
        Duration::from_millis(30),
        engine.execute_checkpointed(&request, &plan, &policy, vec![], &limits, Some(&disk))
    )
    .await
    .is_err());
    let checkpoint = disk.load().unwrap().unwrap();
    assert!(checkpoint.receipts.contains_key("peer_a"));
    assert!(!checkpoint.receipts.contains_key("peer_b"));
    let after_restart = WorkerFixture::default();
    let outcome = executor(&after_restart, &models, &scheduler)
        .execute_checkpointed(
            &request,
            &plan,
            &policy,
            vec![],
            &budget(&policy),
            Some(&disk),
        )
        .await
        .unwrap();
    assert!(!after_restart
        .calls
        .lock()
        .unwrap()
        .iter()
        .any(|node| node == "peer_a"));
    assert_eq!(outcome.receipts.len(), 5);
    assert_eq!(outcome.consumption.reserved_calls, 6);
}
#[tokio::test]
async fn a_persisted_node_deadline_does_not_restart_its_clock() {
    let (request, plan, policy, models, scheduler) = setup("pipeline/v1");
    let disk = Disk::new();
    disk.stop_before_transform.store(true, Ordering::Relaxed);
    let first = WorkerFixture::default();
    let _ = executor(&first, &models, &scheduler)
        .execute_checkpointed(
            &request,
            &plan,
            &policy,
            vec![],
            &budget(&policy),
            Some(&disk),
        )
        .await
        .unwrap();
    let mut state = disk.load().unwrap().unwrap();
    state.deadlines.insert("transform".into(), 1);
    disk.save(&state).unwrap();
    let restarted = WorkerFixture::default();
    let outcome = executor(&restarted, &models, &scheduler)
        .execute_checkpointed(
            &request,
            &plan,
            &policy,
            vec![],
            &budget(&policy),
            Some(&disk),
        )
        .await
        .unwrap();
    assert!(outcome.answer.is_none());
    assert!(restarted.calls.lock().unwrap().is_empty());
    assert_eq!(outcome.consumption.reserved_calls, 2);
}

struct Recovered<'a> {
    disk: &'a Disk,
}
impl Observer for Recovered<'_> {
    fn checkpoints(&self) -> Option<&dyn Store> {
        Some(self.disk)
    }
    fn restore<'a>(&'a self) -> FutureResult<'a, Option<adaptive::ResumeState>> {
        Box::pin(async move {
            Ok(Some(adaptive::ResumeState {
                checkpoint: self.disk.load()?.unwrap(),
                analysis: None,
                intake: Some(adaptive::IntakeReceipt {
                    model: "fixture".into(),
                    proposal: None,
                    errors: vec![],
                    attempts: 1,
                    generative_model_calls: Some(1),
                    input_tokens: None,
                    output_tokens: None,
                    memory_bytes: None,
                    elapsed_micros: 1,
                }),
                seen: BTreeSet::from([("direct/v1".into(), "fixture".into())]),
                replans: 1,
                trigger: Some(StopReason::ProviderUnavailable),
            }))
        })
    }
    fn plan<'a>(
        &'a self,
        _request: &'a TaskRequest,
        _plan: &'a ExecutionPlan,
        _analysis: Option<&'a TaskAnalysis>,
        _trigger: Option<&'a StopReason>,
        _consumption: &'a Consumption,
    ) -> FutureResult<'a, ()> {
        Box::pin(async { anyhow::bail!("already-admitted plan must not be inserted again") })
    }
}

#[tokio::test]
async fn adaptive_continuation_does_not_repeat_intake_or_renew_replanning() {
    let (request, mut plan, policy, mut models, scheduler) = setup("pipeline/v1");
    models
        .get_mut("fixture")
        .unwrap()
        .evaluated_profiles
        .insert("intake".into());
    let initial = routing::factory(&request, "direct/v1", "general", Some("fixture")).unwrap();
    plan.previous_plan = Some(initial.plan_id);
    plan.revision = 2;
    let mut serial = policy.clone();
    serial.max_concurrency = 1;
    let disk = Disk::new();
    disk.stop_after_receipt.store(true, Ordering::Relaxed);
    let first = WorkerFixture::default();
    let original_budget = budget(&serial);
    original_budget.reserve_call(128).unwrap();
    let _ = executor(&first, &models, &scheduler)
        .execute_checkpointed(
            &request,
            &plan,
            &serial,
            vec![],
            &original_budget,
            Some(&disk),
        )
        .await
        .unwrap();
    let restarted = WorkerFixture {
        insufficient: true,
        ..Default::default()
    };
    let engine = executor(&restarted, &models, &scheduler);
    let observer = Recovered { disk: &disk };
    let coordinator = adaptive::Coordinator {
        executor: &engine,
        intake_worker: &restarted,
        observer: &observer,
        settings: adaptive::Settings {
            intake: Some(adaptive::IntakeSettings {
                model: "fixture".into(),
                tokens: 128,
                max_repairs: 0,
            }),
            max_replans: 1,
            rules: vec![adaptive::Escalation {
                on: StopReason::EvidenceInsufficient,
                template: "critique/v1".into(),
                model: None,
            }],
        },
        allow_parametric: true,
    };
    let outcome = coordinator
        .run(
            &request,
            &initial,
            Default::default(),
            &policy,
            vec![],
            Arc::new(AtomicBool::new(false)),
            false,
        )
        .await
        .unwrap();
    assert_eq!(outcome.attempts.len(), 1);
    assert_eq!(outcome.attempts[0].plan.plan_id, plan.plan_id);
    assert_eq!(outcome.intake.unwrap().attempts, 1);
    assert_eq!(restarted.calls.lock().unwrap().as_slice(), ["transform"]);
    assert_eq!(outcome.consumption.reserved_calls, 3);
    assert!(outcome.answer.is_none());
}

#[tokio::test]
async fn declarative_node_objectives_and_receipts_survive_restart_without_prefix_replay() {
    let (request, _, mut policy, models, scheduler) = setup("pipeline/v1");
    policy.max_model_calls = 3;
    policy.max_tokens = 384;
    let tasks = serde_json::from_value::<Vec<AtomicSubtask>>(json!([
        {"id":"first","objective":"Assess the original local draft","dependencies":[]},
        {"id":"second","objective":"Retain uncertainties from the first assessment","dependencies":["first"]}
    ])).unwrap();
    let mut plan = routing::decomposition_with_profiles(
        &request,
        &tasks,
        "general",
        Some("fixture"),
        &routing::profiles(),
    )
    .unwrap();
    plan.resolved_models
        .insert("fixture".into(), "pinned-fixture".into());
    let disk = Disk::new();
    disk.stop_after_receipt.store(true, Ordering::Relaxed);
    let first = WorkerFixture::default();
    let stopped = executor(&first, &models, &scheduler)
        .execute_checkpointed(
            &request,
            &plan,
            &policy,
            vec![],
            &budget(&policy),
            Some(&disk),
        )
        .await
        .unwrap();
    assert!(stopped.answer.is_none());
    assert_eq!(first.calls.lock().unwrap().as_slice(), ["work_first"]);
    let frame = disk.load().unwrap().unwrap();
    assert_eq!(
        frame.plan.nodes[0].objective.as_deref(),
        Some("Assess the original local draft")
    );
    let restarted = WorkerFixture::default();
    let mut changed = plan.clone();
    changed.nodes[1].objective = Some("Replace the admitted work objective".into());
    assert!(executor(&restarted, &models, &scheduler)
        .execute_checkpointed(
            &request,
            &changed,
            &policy,
            vec![],
            &budget(&policy),
            Some(&disk)
        )
        .await
        .is_err());
    assert!(restarted.calls.lock().unwrap().is_empty());
    let outcome = executor(&restarted, &models, &scheduler)
        .execute_checkpointed(
            &request,
            &plan,
            &policy,
            vec![],
            &budget(&policy),
            Some(&disk),
        )
        .await
        .unwrap();
    assert_eq!(
        restarted.calls.lock().unwrap().as_slice(),
        ["work_second", "final"]
    );
    assert_eq!(outcome.consumption.reserved_calls, 3);
    assert_eq!(outcome.consumption.reserved_generation_tokens, 384);
    assert_eq!(outcome.verification_state, "generation_only_unverified");
    assert!(outcome.answer.is_some());
}
