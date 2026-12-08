//! Company runtime adapter. Coordination submits candidates; a separate frozen
//! owner-approved local reviewer and transactional lifecycle gate may accept one.
use super::*;
use crate::{provider::Reply, App};
use std::{collections::BTreeMap, path::PathBuf, sync::Mutex};
use uuid::Uuid;

pub(super) struct CompanyAccess {
    root: PathBuf,
    company: String,
    owner: String,
    run: Uuid,
}
impl CompanyAccess {
    pub(super) fn new(root: PathBuf, company: String, owner: String, run: Uuid) -> Self {
        Self {
            root,
            company,
            owner,
            run,
        }
    }
}
impl AccessRepository for CompanyAccess {
    fn policy(&self) -> Result<crate::governance::Policy> {
        crate::company::governance(&self.root, &self.company, &self.owner, self.run)?
            .context("coordination policy missing")
    }
    fn subscribe(&self) -> Result<watch::Receiver<u64>> {
        crate::governance::subscribe(&self.company, self.run, self.policy()?.revision)
    }
}
pub(super) async fn inference_event(
    app: &App,
    ids: (Uuid, Uuid),
    actor: (&str, &str),
    kind: &str,
    message: &str,
    model: Option<String>,
    reply: Option<Reply>,
) -> Result<()> {
    crate::record(
        app,
        ids.0,
        crate::Event {
            company_id: None,
            run_id: Some(ids.0),
            seq: 0,
            timestamp_ms: 0,
            call_id: Some(ids.1),
            agent: actor.0.into(),
            role: actor.1.into(),
            room: "planning".into(),
            kind: kind.into(),
            message: message.into(),
            model,
            reply,
        },
    )
    .await
}
struct ObservedWorkers<'a> {
    root: &'a std::path::Path,
    native: native::NativeWorkers<'a>,
    app: &'a App,
    run: Uuid,
    active: Mutex<Option<(Uuid, String)>>,
}
impl ObservedWorkers<'_> {
    fn model(&self, turn: &Turn) -> Option<String> {
        self.app
            .config
            .agents
            .iter()
            .find(|a| a.id == turn.actor)
            .map(|a| format!("local / {}", a.worker.model))
    }
    async fn event(
        &self,
        id: Uuid,
        turn: &Turn,
        kind: &str,
        message: &str,
        reply: Option<Reply>,
    ) -> Result<()> {
        inference_event(
            self.app,
            (self.run, id),
            (&turn.actor, "coordination"),
            kind,
            message,
            self.model(turn),
            reply,
        )
        .await
    }
}
#[async_trait]
impl WorkerPort for ObservedWorkers<'_> {
    async fn complete(
        &self,
        turn: &Turn,
        packet: &Value,
        revision: u64,
        cancel: &AtomicBool,
    ) -> Result<Reply> {
        let id = Uuid::new_v4();
        crate::inference_budget::admit(
            self.app,
            self.root,
            self.run,
            id,
            (&turn.actor, "coordination"),
            ("planning", self.model(turn)),
            cancel,
        )
        .await?;
        *self
            .active
            .lock()
            .map_err(|_| anyhow::anyhow!("coordination telemetry lock failed"))? =
            Some((id, turn.actor.clone()));
        self.event(id,turn,"call_started",&json!({"turn":turn,"packet_sha256":crate::company_factory::digest(packet)?,"policy_revision":revision,"task_accepted":false}).to_string(),None).await?;
        let result = self.native.complete(turn, packet, revision, cancel).await;
        *self
            .active
            .lock()
            .map_err(|_| anyhow::anyhow!("coordination telemetry lock failed"))? = None;
        match result {
            Ok(reply) => {
                if crate::security::require_persistable(&reply.text).is_err() {
                    let safe = Reply {
                        text: "[Coordination reply rejected by data policy]".into(),
                        ..reply
                    };
                    self.event(
                        id,
                        turn,
                        "call_failed",
                        "Reply content blocked before persistence; pending turn retained",
                        Some(safe),
                    )
                    .await?;
                    anyhow::bail!("coordination reply failed data policy");
                }
                self.event(
                    id,
                    turn,
                    "call_completed",
                    &json!({"ordinal":turn.ordinal,"purpose":turn.purpose,"task_accepted":false})
                        .to_string(),
                    Some(reply.clone()),
                )
                .await?;
                Ok(reply)
            }
            Err(error) => {
                self.event(id,turn,"call_failed","Native inference failed; unobserved usage remains unknown. Pending turn cannot automatically replay.",None).await?;
                Err(error)
            }
        }
    }
    async fn cancel(&self, turn: &Turn, revision: u64) {
        self.native.cancel(turn, revision).await;
        let active = self.active.lock().ok().and_then(|mut v| v.take());
        if let Some((id, actor)) = active {
            if actor == turn.actor {
                let _ = self
                    .event(
                        id,
                        turn,
                        "policy_epoch_cancelled",
                        "Owner policy changed; native turn stopped and pending receipt retained",
                        None,
                    )
                    .await;
            }
        }
    }
}

pub async fn maybe_execute(
    app: &App,
    id: Uuid,
    task: &str,
    criteria: &[String],
    cancel: &AtomicBool,
) -> Result<Option<crate::judges::Outcome>> {
    let (company, owner) = {
        let runs = app.runs.lock().await;
        let run = runs.get(&id).context("run missing")?;
        (
            run.company_id.clone().context("company missing")?,
            run.owner.clone(),
        )
    };
    let root = std::env::current_dir()?;
    let db = crate::company::connect(&root, &company, &owner, false)?;
    let encoded: String = db.query_row(
        "SELECT intake FROM jobs WHERE run_id=?1",
        [id.to_string()],
        |r| r.get(0),
    )?;
    let intake: Value = serde_json::from_str(&encoded)?;
    drop(db);
    let Some(contract) = admission::from_intake(&intake)? else {
        return Ok(None);
    };
    crate::architecture_review::validate_intake(&root, &company, &owner, &intake)?;
    crate::company_factory::preparation::validate_execution(&app.config, &intake)?;
    let review_contract = review::contract::from_intake(&intake)?;
    if let Some(contract) = &review_contract {
        review::contract::validate_config(&app.config, contract)?;
    }
    ensure!(
        task == contract.objective && criteria == contract.definition_of_done,
        "coordination start differs from owner contract"
    );
    {
        let runs = app.runs.lock().await;
        let events = &runs.get(&id).context("run missing")?.events;
        crate::inference_budget::check_resume(&root, &company, &owner, id, events)?;
    }
    let mut models = BTreeMap::new();
    for role in &contract.roles {
        let agent = app
            .config
            .agents
            .iter()
            .find(|a| a.id == role.actor)
            .context("coordination actor not configured")?;
        models.insert(role.actor.clone(), agent.worker.clone());
    }
    let workers = ObservedWorkers {
        root: &root,
        native: native::NativeWorkers::new(
            &root,
            &app.gateway.local,
            &app.model_pins,
            &contract,
            models,
            &format!("{company}:{id}"),
        )?,
        app,
        run: id,
        active: Mutex::new(None),
    };
    let access = CompanyAccess::new(root.clone(), company.clone(), owner.clone(), id);
    let mut journal = journal::SqliteJournal::open(&root, &company, &owner, id)?;
    let mut engine = Engine {
        workers: &workers,
        access: &access,
        journal: &mut journal,
    };
    let candidate = engine.run(&contract, cancel).await?;
    crate::emit(
        app,
        id,
        ("Company Factory", "coordination"),
        ("planning", "coordination_candidate_submitted"),
        &candidate.to_string(),
        None,
        None,
    )
    .await?;
    if let Some(review_contract) = review_contract {
        let scope = format!("{company}:{id}");
        let reviewer = review::observed::ObservedReviewer {
            native: review::native::NativeReviewer {
                root: &root,
                runtime: &app.gateway.local,
                pins: &app.model_pins,
                contract: &review_contract,
                scope: &scope,
            },
            app,
            run: id,
            active: std::sync::Mutex::new(None),
        };
        let result = review::ReviewEngine {
            reviewer: &reviewer,
            access: &access,
            journal: &mut journal,
        }
        .run(
            &review_contract,
            candidate["policy_revision"]
                .as_u64()
                .context("candidate policy missing")?,
            cancel,
        )
        .await?;
        review::contract::validate_config(&app.config, &review_contract)?;
        crate::company_factory::preparation::validate_execution(&app.config, &intake)?;
        crate::emit(
            app,
            id,
            ("Company Factory", "reasoning_acceptance"),
            ("planning", "coordination_independent_review"),
            &result.to_string(),
            None,
            None,
        )
        .await?;
        return Ok(Some(crate::judges::Outcome {
            status:if result["accepted"]==true {"completed"}else{"incomplete"},
            output:json!({"deliverable":candidate["candidate"]["deliverable"],"candidate":candidate,"independent_review":result}).to_string(),
        }));
    }
    Ok(Some(crate::judges::Outcome {
        status: "candidate_submitted",
        output: candidate.to_string(),
    }))
}

#[cfg(test)]
mod budget_tests {
    use super::*;
    use crate::coordination::review::{contract::ReviewContract, ReviewerPort};
    use std::sync::atomic::Ordering;

    // No inference is possible: every model path is deliberately missing.
    // This exercises the actual company observers, ledger and durable events.
    struct Fixture {
        root: PathBuf,
        company: String,
        run: Uuid,
        app: App,
    }
    impl Fixture {
        fn new() -> Self {
            let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../..")
                .canonicalize()
                .unwrap();
            let company = format!("budget-observer-{}", Uuid::new_v4());
            let run = Uuid::new_v4();
            crate::company::operation(
                &root,
                &company,
                "owner",
                &json!({"op":"register","name":"Synthetic budget observer fixture"}),
            )
            .unwrap();
            let frozen = crate::company::operation(&root, &company, "owner", &json!({"op":"intake","run_id":run,"intake":{"idea":"Synthetic dispatch budget fixture","acceptance":"One committed attempt maximum","exclusions":"All actual inference","timeline":"Test","company_signer":"Owner","provider_signer":"Fixture","budget_usd":0,"max_model_calls":1}})).unwrap();
            crate::company::operation(
                &root,
                &company,
                "owner",
                &json!({"op":"approve","run_id":run,"digest":frozen["jobs"][0]["digest"]}),
            )
            .unwrap();
            let state = serde_json::from_value(json!({"company_id":company,"owner":"owner","task":"Synthetic budget fixture","events":[],"status":"running","created_at_ms":crate::now_ms(),"updated_at_ms":crate::now_ms(),"idempotency_key":null,"request_digest":"synthetic"})).unwrap();
            let port = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
            let model_port = port.local_addr().unwrap().port();
            drop(port);
            let app = App {
                shutting_down: AtomicBool::new(false),
                restart_requested: AtomicBool::new(false),
                restart_notify: tokio::sync::Notify::new(),
                config: serde_json::from_slice(
                    &std::fs::read(root.join("config/mock.json")).unwrap(),
                )
                .unwrap(),
                runs: tokio::sync::Mutex::new(std::collections::HashMap::from([(run, state)])),
                gateway: crate::provider::Gateway {
                    client: reqwest::Client::new(),
                    local: crate::runtime_pool::RuntimePool::serial_at_port(
                        root.clone(),
                        model_port,
                    )
                    .unwrap(),
                },
                auth: crate::auth::Auth::new(true).unwrap(),
                store: crate::store::Store::open(":memory:").unwrap(),
                recent_starts: tokio::sync::Mutex::new(std::collections::HashMap::new()),
                training_cancels: tokio::sync::Mutex::new(std::collections::HashMap::new()),
                office: crate::office_activity::Service::new(
                    crate::company::directory(&root, &company)
                        .unwrap()
                        .join("office"),
                )
                .unwrap(),
                task_answers: crate::task_answers::Service::default(),
                model_pins: crate::model_pins::ModelPins::default(),
                task_workflows: crate::task_workflows::Service::default(),
            };
            Self {
                root,
                company,
                run,
                app,
            }
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(
                crate::company::directory(&self.root, &self.company).unwrap(),
            );
        }
    }

    #[tokio::test]
    async fn failed_worker_preparation_consumes_the_shared_review_allowance() {
        let f = Fixture::new();
        let model: crate::provider::Model = serde_json::from_value(json!({"provider":"local","model":"SIMULATED missing model","path":"models/budget-fixture-does-not-exist.gguf"})).unwrap();
        let program: Contract = serde_json::from_value(json!({"version":1,"coordination":"ordered","objective":"Synthetic dispatch budget fixture","definition_of_done":["No real inference"],"input":{},"roles":[{"actor":"Worker","assignment":"Fixture only","model_sha256":"a".repeat(64)}],"max_delegations":1,"peer_rounds":1})).unwrap();
        let turn = program::next(&program, &[]).unwrap().unwrap();
        let workers = ObservedWorkers {
            root: &f.root,
            native: native::NativeWorkers::new(
                &f.root,
                &f.app.gateway.local,
                &f.app.model_pins,
                &program,
                BTreeMap::from([("Worker".into(), model.clone())]),
                "synthetic-budget-observer",
            )
            .unwrap(),
            app: &f.app,
            run: f.run,
            active: Mutex::new(None),
        };
        let cancel = f.app.runs.lock().await.get(&f.run).unwrap().cancel.clone();
        assert!(workers
            .complete(&turn, &json!({"fixture":true}), 1, &cancel)
            .await
            .is_err());
        let db = crate::company::connect(&f.root, &f.company, "owner", false).unwrap();
        assert_eq!(
            db.query_row(
                "SELECT COUNT(*) FROM inference_attempt_reservations WHERE run_id=?1",
                [f.run.to_string()],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
            1
        );
        let contract:ReviewContract = serde_json::from_value(json!({"version":1,"coordination_sha256":program.sha256().unwrap(),"model_policy_sha256":"c".repeat(64),"reviewer":{"id":"fixture-reviewer","model":model,"sha256":"b".repeat(64),"minimum_memory_mib":512},"candidate_from":["Worker"],"maximum_calls":1})).unwrap();
        let reviewer = review::observed::ObservedReviewer {
            native: review::native::NativeReviewer {
                root: &f.root,
                runtime: &f.app.gateway.local,
                pins: &f.app.model_pins,
                contract: &contract,
                scope: "synthetic-budget-observer",
            },
            app: &f.app,
            run: f.run,
            active: Mutex::new(None),
        };
        let error = reviewer
            .complete(&json!({"fixture":true}), 1, &cancel)
            .await
            .err()
            .expect("shared allowance must stop review");
        assert!(error
            .downcast_ref::<crate::inference_budget::Exhausted>()
            .is_some());
        assert!(cancel.load(Ordering::Relaxed));
        let runs = f.app.runs.lock().await;
        let run = &runs[&f.run];
        assert_eq!(run.inference_budget_stop.as_ref().unwrap().used, 1);
        assert_eq!(
            run.events
                .iter()
                .filter(|e| e.kind == "call_started")
                .count(),
            1
        );
        assert_eq!(
            run.events
                .iter()
                .filter(|e| e.kind == "inference_attempt_reserved")
                .count(),
            1
        );
        assert_eq!(
            run.events
                .iter()
                .filter(|e| e.kind == "inference_budget_denied")
                .count(),
            1
        );
        assert!(run.events.iter().all(|e| e.reply.is_none()));
        assert!(workers.active.lock().unwrap().is_none());
        assert!(reviewer.active.lock().unwrap().is_none());
    }
}
