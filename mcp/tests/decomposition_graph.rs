//! Proposed task graphs execute through the current kernel; models are fixtures.
use anyhow::Result;
use gents_local_mcp::task_engine::{
    adaptive::{self, Coordinator, NoopObserver},
    contracts::*,
    intake::{self, IntakeWorker, Packet, Proposal},
    resources::*,
    routing::{self, Hints},
    workflows::*,
};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc, Mutex,
    },
};

fn request() -> TaskRequest {
    TaskRequest::from_input(serde_json::from_value(json!({
        "original_ask":"Combine two independent local outlines, compare them, then summarize the comparison.",
        "constraints":["No paid inference; preserve uncertainty"],
        "proposed_acceptance":["Retain both original outlines and the comparison"]
    })).unwrap()).unwrap()
}
fn proposal() -> Proposal {
    serde_json::from_value(json!({"domain":"general","task_type":"answer","ambiguity":"clear","difficulty":"complex","evidence_required":false,"decomposition_useful":true,"work_shape":"decomposition",
        "subtasks":[
            {"id":"first","objective":"Create the first local outline","dependencies":[]},
            {"id":"second","objective":"Create the second independent local outline","dependencies":[]},
            {"id":"compare","objective":"Compare both retained outlines","dependencies":["first","second"]},
            {"id":"summarize","objective":"Summarize the comparison without claiming acceptance","dependencies":["compare"]}
        ],"relevant_literals":[],"environment_requirements":[],"assumptions":[],"essential_questions":[],"routing_justification":"Two independent roots followed by a dependent comparison and summary"})).unwrap()
}
fn packet(request: &TaskRequest) -> Packet {
    Packet::new(request, Hints::default(), vec!["general".into()], vec![]).unwrap()
}
fn graph(request: &TaskRequest) -> ExecutionPlan {
    let mut plan = intake::apply(
        request,
        &Hints::default(),
        &proposal(),
        &packet(request),
        &routing::profiles(),
        true,
    )
    .unwrap()
    .proposed_plan;
    for node in &mut plan.nodes {
        node.provider_model = Some("fixture".into());
    }
    plan.resolved_models
        .insert("fixture".into(), "fixture@pinned".into());
    plan
}
fn policy() -> ExecutionPolicy {
    let scope = AccessScope {
        tenant: "one".into(),
        subject: "owner".into(),
        effective_access_sha256: "access".into(),
        policy_revision: "1".into(),
        profile_revision: "1".into(),
        runtime_revision: "fixture".into(),
        conversation_sha256: "explicit".into(),
        allowed_sources: BTreeSet::new(),
    };
    let mut policy = ExecutionPolicy::read_only(scope, gents_local_mcp::now_ms());
    policy.evidence_required = false;
    policy.max_model_calls = 8;
    policy.max_tokens = 1024;
    policy.max_concurrency = 2;
    policy.max_depth = 2;
    policy.max_fan_out = 2;
    policy.deadline_ms = gents_local_mcp::now_ms() + 30_000;
    policy
}
fn models() -> BTreeMap<String, ResolvedModel> {
    BTreeMap::from([(
        "fixture".into(),
        ResolvedModel {
            id: "fixture".into(),
            identity: "fixture@pinned".into(),
            memory: MemoryEstimate {
                weights_bytes: 1,
                adapters_bytes: 0,
                kv_bytes: 1,
                context_bytes: 1,
                runtime_bytes: 1,
                headroom_bytes: 1,
                provenance: "fixture".into(),
            },
            local: true,
            context_bytes: 65536,
            evaluated_profiles: BTreeSet::from(["general".into(), "intake".into()]),
        },
    )])
}
#[derive(Default)]
struct Fixture {
    calls: Mutex<Vec<StageInput>>,
    intake_calls: AtomicUsize,
    roots: Option<tokio::sync::Barrier>,
    invalid_first: bool,
}
fn output(value: Value) -> ModelOutput {
    ModelOutput {
        text: value.to_string(),
        input_tokens: Some(10),
        output_tokens: Some(10),
        memory_bytes: Some(6),
        generative_model_calls: Some(0),
    }
}
impl IntakeWorker for Fixture {
    fn analyze<'a>(
        &'a self,
        _model: &'a str,
        input: &'a Packet,
        _tokens: u32,
        _cancel: &'a AtomicBool,
    ) -> FutureResult<'a, ModelOutput> {
        Box::pin(async move {
            assert_eq!(input.input, request().input);
            self.intake_calls.fetch_add(1, Ordering::SeqCst);
            Ok(output(serde_json::to_value(proposal())?))
        })
    }
}
impl Worker for Fixture {
    fn generate<'a>(
        &'a self,
        _model: &'a str,
        input: &'a StageInput,
        _tokens: u32,
        _cancel: &'a AtomicBool,
    ) -> FutureResult<'a, ModelOutput> {
        Box::pin(async move {
            assert_eq!(input.task.input, request().input);
            self.calls.lock().unwrap().push(input.clone());
            if input.node_id == "work_first" || input.node_id == "work_second" {
                if let Some(roots) = &self.roots {
                    tokio::time::timeout(std::time::Duration::from_secs(1), roots.wait()).await?;
                }
            }
            if self.invalid_first && input.node_id == "work_first" {
                return Ok(output(json!({"invalid":"fixture only"})));
            }
            Ok(output(
                json!({"status":"answer","answer":format!("Unverified {}",input.node_id),"citations":[],"missing_evidence":[],"tool":null}),
            ))
        })
    }
}
impl ReadTools for Fixture {
    fn call<'a>(&'a self, _request: &'a ToolRequest) -> FutureResult<'a, Value> {
        Box::pin(async { anyhow::bail!("This graph grants no tools") })
    }
}
fn executor<'a>(
    fixture: &'a Fixture,
    models: &'a BTreeMap<String, ResolvedModel>,
    scheduler: &'a Scheduler,
) -> Executor<'a> {
    Executor {
        worker: fixture,
        tools: fixture,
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

#[tokio::test]
async fn intake_graph_reaches_workers_with_exact_objectives_and_only_declared_dependencies(
) -> Result<()> {
    let request = request();
    let initial = routing::factory(&request, "direct/v1", "general", Some("fixture"))?;
    let fixture = Fixture {
        roots: Some(tokio::sync::Barrier::new(2)),
        ..Default::default()
    };
    let models = models();
    let scheduler = Scheduler::new(2, 8 * 1024 * 1024)?;
    let engine = executor(&fixture, &models, &scheduler);
    let coordinator = Coordinator {
        executor: &engine,
        intake_worker: &fixture,
        observer: &NoopObserver,
        settings: adaptive::Settings {
            intake: Some(adaptive::IntakeSettings {
                model: "fixture".into(),
                tokens: 128,
                max_repairs: 0,
            }),
            max_replans: 0,
            rules: vec![],
        },
        allow_parametric: true,
    };
    let result = coordinator
        .run(
            &request,
            &initial,
            Hints::default(),
            &policy(),
            vec![],
            Arc::new(AtomicBool::new(false)),
            false,
        )
        .await?;
    assert!(result.answer.is_some(), "{:?}", result.blockers);
    assert_eq!(fixture.intake_calls.load(Ordering::SeqCst), 1);
    assert_eq!(result.consumption.reserved_calls, 6);
    assert_eq!(result.consumption.reserved_generation_tokens, 768);
    assert_eq!(result.verification_state, "generation_only_unverified");
    let plan = &result.attempts[0].plan;
    assert_eq!(plan.template, routing::DECOMPOSITION);
    assert_eq!(plan.coordination, Coordination::TaskGraph);
    assert_eq!(
        plan.nodes.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(),
        [
            "work_first",
            "work_second",
            "work_compare",
            "work_summarize",
            "final"
        ]
    );
    assert_eq!(plan.previous_plan, Some(initial.plan_id));
    assert_eq!(plan.revision, 2);
    let calls = fixture.calls.lock().unwrap();
    assert_eq!(calls.len(), 5);
    for subtask in proposal().subtasks {
        let call = calls
            .iter()
            .find(|c| c.node_id == format!("work_{}", subtask.id))
            .unwrap();
        assert_eq!(call.node_objective, Some(subtask.objective));
        assert_eq!(
            call.dependencies.keys().cloned().collect::<BTreeSet<_>>(),
            subtask
                .dependencies
                .iter()
                .map(|id| format!("work_{id}"))
                .collect()
        );
        assert!(call.allowed_tools.is_empty());
    }
    let finalizer = calls.last().unwrap();
    assert_eq!(finalizer.node_id, "final");
    assert_eq!(
        finalizer
            .dependencies
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["work_summarize"]
    );
    assert_eq!(finalizer.node_objective, None);
    Ok(())
}

#[tokio::test]
async fn graph_identity_scope_budgets_validators_and_parallel_width_are_not_model_grants(
) -> Result<()> {
    let request = request();
    let admitted = graph(&request);
    let mut policy = policy();
    let mut models = models();
    let scheduler = Scheduler::new(2, 8 * 1024 * 1024)?;
    let fixture = Fixture::default();
    policy.max_model_calls = 4;
    assert!(executor(&fixture, &models, &scheduler)
        .execute(
            &request,
            &admitted,
            &policy,
            vec![],
            Arc::new(AtomicBool::new(false))
        )
        .await
        .is_err());
    policy.max_model_calls = 8;
    policy.max_fan_out = 1;
    assert!(executor(&fixture, &models, &scheduler)
        .execute(
            &request,
            &admitted,
            &policy,
            vec![],
            Arc::new(AtomicBool::new(false))
        )
        .await
        .is_err());
    policy.max_fan_out = 2;
    let mut bad = admitted.clone();
    bad.nodes[2].dependencies.push("work_compare".into());
    assert!(executor(&fixture, &models, &scheduler)
        .execute(
            &request,
            &bad,
            &policy,
            vec![],
            Arc::new(AtomicBool::new(false))
        )
        .await
        .is_err());
    let mut bad = admitted.clone();
    bad.nodes[0].validators.clear();
    assert!(executor(&fixture, &models, &scheduler)
        .execute(
            &request,
            &bad,
            &policy,
            vec![],
            Arc::new(AtomicBool::new(false))
        )
        .await
        .is_err());
    let mut bad = admitted.clone();
    bad.nodes[0].tools.push("workspace_read".into());
    assert!(executor(&fixture, &models, &scheduler)
        .execute(
            &request,
            &bad,
            &policy,
            vec![],
            Arc::new(AtomicBool::new(false))
        )
        .await
        .is_err());
    let mut bad = admitted.clone();
    bad.original_objective_sha256 = "changed".into();
    assert!(executor(&fixture, &models, &scheduler)
        .execute(
            &request,
            &bad,
            &policy,
            vec![],
            Arc::new(AtomicBool::new(false))
        )
        .await
        .is_err());
    models.get_mut("fixture").unwrap().local = false;
    let denied = executor(&fixture, &models, &scheduler)
        .execute(
            &request,
            &admitted,
            &policy,
            vec![],
            Arc::new(AtomicBool::new(false)),
        )
        .await?;
    assert!(denied.answer.is_none());
    assert_eq!(denied.status, "blocked");
    assert_eq!(denied.consumption.reserved_calls, 0);
    assert!(denied
        .blockers
        .iter()
        .any(|message| message.contains("inference locality denied")));
    assert!(fixture.calls.lock().unwrap().is_empty());
    Ok(())
}

#[tokio::test]
async fn graph_failure_uses_an_authorized_existing_replan_without_refunding_work() -> Result<()> {
    let request = request();
    let mut initial = routing::factory(&request, "direct/v1", "general", Some("fixture"))?;
    initial
        .resolved_models
        .insert("fixture".into(), "fixture@pinned".into());
    let fixture = Fixture {
        invalid_first: true,
        ..Default::default()
    };
    let models = models();
    let scheduler = Scheduler::new(2, 8 * 1024 * 1024)?;
    let engine = executor(&fixture, &models, &scheduler);
    let coordinator = Coordinator {
        executor: &engine,
        intake_worker: &fixture,
        observer: &NoopObserver,
        settings: adaptive::Settings {
            intake: Some(adaptive::IntakeSettings {
                model: "fixture".into(),
                tokens: 128,
                max_repairs: 0,
            }),
            max_replans: 1,
            rules: vec![adaptive::Escalation {
                on: StopReason::InvalidOutput,
                template: "critique/v1".into(),
                model: None,
            }],
        },
        allow_parametric: true,
    };
    let result = coordinator
        .run(
            &request,
            &initial,
            Hints::default(),
            &policy(),
            vec![],
            Arc::new(AtomicBool::new(false)),
            false,
        )
        .await?;
    assert_eq!(result.attempts.len(), 2);
    assert!(result.answer.is_some());
    assert_eq!(result.attempts[0].plan.template, routing::DECOMPOSITION);
    assert_eq!(result.attempts[1].plan.template, "critique/v1");
    assert_eq!(
        result.attempts[1].plan.previous_plan,
        Some(result.attempts[0].plan.plan_id)
    );
    assert_eq!(result.attempts[1].plan.revision, 3);
    assert_eq!(result.consumption.reserved_calls, 6);
    assert_eq!(result.request.input, request.input);
    assert_eq!(fixture.intake_calls.load(Ordering::SeqCst), 1);
    Ok(())
}

#[test]
fn proposed_graph_rejects_cycles_duplicate_edges_unbounded_objectives_and_erased_legacy_packets() {
    let request = request();
    let mut p = proposal();
    p.subtasks[0].dependencies = vec!["summarize".into()];
    assert!(intake::apply(
        &request,
        &Hints::default(),
        &p,
        &packet(&request),
        &routing::profiles(),
        true
    )
    .is_err());
    let mut p = proposal();
    p.subtasks[2].dependencies.push("first".into());
    assert!(intake::apply(
        &request,
        &Hints::default(),
        &p,
        &packet(&request),
        &routing::profiles(),
        true
    )
    .is_err());
    let mut p = proposal();
    p.subtasks[0].objective = "x".repeat(601);
    assert!(intake::apply(
        &request,
        &Hints::default(),
        &p,
        &packet(&request),
        &routing::profiles(),
        true
    )
    .is_err());
    let plan = routing::factory(&request, "direct/v1", "general", Some("fixture")).unwrap();
    let node = &plan.nodes[0];
    assert!(serde_json::to_value(node)
        .unwrap()
        .get("objective")
        .is_none());
    let input = StageInput::for_node(
        &request,
        node,
        &routing::profiles()["general"],
        &[],
        BTreeMap::new(),
        false,
    );
    assert!(serde_json::to_value(input)
        .unwrap()
        .get("node_objective")
        .is_none());
    let mut plan = plan;
    plan.nodes[0].objective = Some("Replace the original request".into());
    assert!(routing::validate_plan(
        &request,
        &plan,
        &policy(),
        &BTreeSet::from(["fixture".into()])
    )
    .is_err());
}
