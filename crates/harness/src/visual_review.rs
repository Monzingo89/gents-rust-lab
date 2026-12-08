//! Existing image-review orchestration, now sharing model pins and owner budgets.
use anyhow::{ensure, Context, Result};
use gents_local_mcp::{vision_profiles::Profile, Scope};
use serde_json::{json, Value};
use std::{path::Path, sync::atomic::AtomicBool};
use uuid::Uuid;

/// The existing harness broker owns execution; this is not an MCP child tool
/// or a read-only native artifact source. Inspection grants no model authority.
pub(crate) fn descriptor() -> Value {
    use gents_local_mcp::contracts::ToolContracts;
    let descriptions: Value =
        serde_json::from_str(include_str!("../../../config/company-tools.json"))
            .expect("compiled tool descriptions");
    json!({"name":"image_review","description":descriptions["image_review"],"source":file!(),
        "inputSchema":gents_local_mcp::contracts::EmbeddedContracts.input_schema("image_review").expect("compiled image review schema"),
        "read_only":false,"deterministic":false,"external_effects":true,
        "data_input_fields":[],"file_input_fields":["paths"],"phases":["worker"],
        "runtime_requirements":{"harness_owned_service":true,"isolation_supported":cfg!(target_os="macos")},
        "provider_cost_usd":0,"execution_boundary":"existing harness visual_review service; current owner approval, policy, image/model pins, shared pool and call allowance"})
}

struct Admitted {
    approval: String,
    epoch: Option<u64>,
    images: Vec<(String, String)>,
}
fn prepare(root: &Path, scope: &Scope, args: &Value) -> Result<Admitted> {
    use gents_local_mcp::contracts::ToolContracts;
    scope.validate()?;
    gents_local_mcp::contracts::EmbeddedContracts.validate("image_review", args)?;
    let db = crate::company::connect_readonly(root, &scope.company, &scope.owner)?;
    let (encoded, digest, approval, state): (String, String, Option<String>, String) = db
        .query_row(
            "SELECT intake,digest,approval,state FROM jobs WHERE run_id=?1",
            [scope.run.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )?;
    let approval = approval.context("vision requires approved intake")?;
    ensure!(
        matches!(state.as_str(), "approved" | "running"),
        "vision job is not active"
    );
    gents_local_mcp::service::inference_allowance::verify_approval(
        &encoded,
        &digest,
        &approval,
        &scope.owner,
    )?;
    let intake: Value = serde_json::from_str(&encoded)?;
    let (selected, _) = gents_local_mcp::vision_profiles::select(args["model_id"].as_str())?;
    gents_local_mcp::vision_profiles::admit(&intake, args, &selected)?;
    let policy = crate::governance::load(&db, &scope.run.to_string())?;
    if let Some(policy) = &policy {
        policy.authorize(&scope.actor, "image_review", args)?;
    }
    let epoch = policy.as_ref().map(|policy| policy.revision);
    ensure!(
        scope
            .expected_revision
            .is_none_or(|expected| epoch == Some(expected)),
        "vision source policy epoch changed"
    );
    let folder = crate::company::directory(root, &scope.company)?
        .join("runs")
        .join(scope.run.to_string())
        .join("workspace");
    let directory = gents_local_mcp::workspace::open(&folder, false)?;
    let mut images = Vec::new();
    for path in args["paths"].as_array().context("image paths required")? {
        let path = path.as_str().context("image path must be text")?;
        let bytes = directory.read_bytes_complete(path, 10 * 1024 * 1024)?;
        let sha = gents_local_mcp::digest(&bytes);
        if let Some(expected) = args.get("expected_sha256") {
            ensure!(expected[path] == sha, "vision image source changed");
        }
        images.push((path.to_owned(), sha));
    }
    Ok(Admitted {
        approval,
        epoch,
        images,
    })
}
fn revalidate(root: &Path, scope: &Scope, args: &Value, prior: &Admitted) -> Result<()> {
    let current = prepare(root, scope, args)?;
    ensure!(
        current.approval == prior.approval
            && current.epoch == prior.epoch
            && current.images == prior.images,
        "vision authority or image bytes changed during execution"
    );
    Ok(())
}
async fn verify_pins(app: &crate::App, root: &Path, profile: &Profile) -> Result<()> {
    for (relative, sha) in [
        (&profile.model, &profile.sha256),
        (&profile.projector, &profile.projector_sha256),
    ] {
        let model: crate::provider::Model = serde_json::from_value(
            json!({"provider":"local","model":profile.model_id,"path":format!("models/{relative}")}),
        )?;
        app.model_pins
            .verify(root, &model, Some(sha), None, "")
            .await?;
    }
    let configured = std::fs::read(root.join("config/vision.local.json"))?;
    ensure!(
        gents_local_mcp::digest(&configured) == gents_local_mcp::vision_profiles::digest(),
        "vision configuration differs from compiled profile; rebuild required"
    );
    Ok(())
}

pub(crate) async fn review(
    app: &crate::App,
    root: &Path,
    scope: &Scope,
    args: &Value,
    cancel: &AtomicBool,
) -> Result<Value> {
    ensure!(
        !cancel.load(std::sync::atomic::Ordering::Relaxed),
        "vision cancelled before admission"
    );
    let id = scope.run;
    let admitted = prepare(root, scope, args)?;
    let (profile_id, profile) =
        gents_local_mcp::vision_profiles::select(args["model_id"].as_str())?;
    let call_id = Uuid::new_v4();
    let reservation = crate::inference_budget::reserve(
        root,
        &scope.company,
        &scope.owner,
        id,
        call_id,
        (&scope.actor, "vision"),
    )?;
    let event = |kind: &str, message: &str, reply: Option<crate::provider::Reply>| crate::Event {
        company_id: None,
        run_id: Some(id),
        seq: 0,
        timestamp_ms: 0,
        call_id: Some(call_id),
        agent: scope.actor.clone(),
        role: "worker".into(),
        room: "testing".into(),
        kind: kind.into(),
        message: message.into(),
        model: Some(format!("local / {}", profile.model_id)),
        reply,
    };
    crate::record(
        app,
        id,
        event(
            "call_started",
            "Local image review queued on the shared inference lease",
            None,
        ),
    )
    .await?;
    let result = app
        .gateway
        .local
        .operation(async {
            #[cfg(unix)]
            let _media = gents_local_mcp::service::media_lease::acquire(root)?;
            revalidate(root, scope, args, &admitted)?;
            let memory = gents_local_mcp::host_memory::Snapshot::capture(
                &gents_local_mcp::host_memory::NativeMemoryProbe,
            )?;
            ensure!(
                memory
                    .effective_available_bytes
                    .is_some_and(|available| available >= profile.minimum_available_bytes),
                "insufficient observed local memory for selected vision profile"
            );
            verify_pins(app, root, &profile).await?;
            revalidate(root, scope, args, &admitted)?;
            let stop=AtomicBool::new(cancel.load(std::sync::atomic::Ordering::Relaxed));
            let invocation =
                crate::autonomy::broker(&scope.company, id, "image_review", args, &stop);
            tokio::pin!(invocation);
            let mut timer = tokio::time::interval(std::time::Duration::from_millis(250));
            let mut invalidated=None;
            let mut result = loop {
                tokio::select! {
                    value=&mut invocation=>{
                        if let Some(error)=invalidated{return Err(error);}
                        break value?;
                    },
                    _=timer.tick()=>{
                        if invalidated.is_none() {
                            if cancel.load(std::sync::atomic::Ordering::Relaxed) {
                                invalidated=Some(anyhow::anyhow!("vision cancelled during execution"));
                            }else if let Err(error)=revalidate(root,scope,args,&admitted) {
                                invalidated=Some(error);
                            }
                            if invalidated.is_some(){stop.store(true,std::sync::atomic::Ordering::Relaxed);}
                        }
                    }
                }
            };
            ensure!(!cancel.load(std::sync::atomic::Ordering::Relaxed),"vision cancelled before delivery");
            revalidate(root, scope, args, &admitted)?;
            verify_pins(app, root, &profile).await?;
            if result["ok"] == true {
                ensure!(
                    result["result"]["selected_model_id"] == profile_id
                        && result["result"]["profile_sha256"]
                            == gents_local_mcp::vision_profiles::digest(),
                    "vision result differs from admitted profile"
                );
                let expected = admitted
                    .images
                    .iter()
                    .map(|(path, sha)| json!({"path":path,"sha256":sha}))
                    .collect::<Vec<_>>();
                let observed = result["result"]["images"]
                    .as_array()
                    .context("vision image bindings missing")?
                    .iter()
                    .map(|image| json!({"path":image["path"],"sha256":image["sha256"]}))
                    .collect::<Vec<_>>();
                ensure!(
                    expected == observed,
                    "vision observations detached from admitted images"
                );
                result["result"]["model_sha256"] = json!(profile.sha256);
                result["result"]["projector_sha256"] = json!(profile.projector_sha256);
                result["result"]["model_pins_verified"] = json!(true);
                result["result"]["call_id"] = json!(call_id);
                result["result"]["reservation"] = json!(reservation);
            }
            Ok::<Value, anyhow::Error>(result)
        })
        .await;
    let mut result = match result {
        Ok(value) => value,
        Err(error) => json!({"ok":false,"error":error.to_string()}),
    };
    if !crate::security::assess(&result.to_string()).persisted {
        result = json!({"ok":false,"error":"Sensitive visual-model output discarded before persistence","payload_logged":false});
    }
    let reply = if result["ok"] == true {
        Some(crate::provider::Reply {
            text: result["result"]["observation"]
                .as_str()
                .unwrap_or("")
                .into(),
            latency_ms: result["result"]["latency_ms"].as_u64().unwrap_or(0),
            response_id: None,
            local_execution: None,
            usage: crate::provider::Usage {
                cost_usd: Some(0.0),
                source: "local vision CLI; exact token counts unavailable, electricity excluded"
                    .into(),
                ..Default::default()
            },
        })
    } else {
        None
    };
    crate::record(
        app,
        id,
        event(
            if reply.is_some() {
                "call_completed"
            } else {
                "call_failed"
            },
            if reply.is_some() {
                "Hash-bound image observations received; not final QA"
            } else {
                "Local visual review failed; see the controlled tool result"
            },
            reply,
        ),
    )
    .await?;
    Ok(result)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    fn freeze(root: &Path, scope: &Scope, intake: &Value) {
        let encoded = intake.to_string();
        let digest = gents_local_mcp::digest(encoded.as_bytes());
        let db = crate::company::connect_readonly(root, &scope.company, &scope.owner).unwrap();
        drop(db);
        let db = crate::company::connect(root, &scope.company, &scope.owner, false).unwrap();
        db.execute(
            "UPDATE jobs SET intake=?1,digest=?2,approval=?3 WHERE run_id=?4",
            rusqlite::params![
                encoded,
                digest,
                json!({"owner":scope.owner,"sha256":digest,"type":"local_operator_approval"})
                    .to_string(),
                scope.run.to_string()
            ],
        )
        .unwrap();
    }

    #[test]
    fn current_images_owner_approval_job_and_grants_are_rechecked_before_accepting_vision() {
        for change in ["image", "approval", "policy", "cancel", "intake"] {
            let f = crate::native_fixture::Fixture::new();
            let root = f.root.canonicalize().unwrap();
            let mut scope = f.scope.clone();
            let db = f.db();
            let mut policy = crate::governance::load(&db, &scope.run.to_string())
                .unwrap()
                .unwrap();
            let prior = policy.revision;
            policy.revision += 1;
            for access in [&mut policy.ceilings, &mut policy.grants] {
                access
                    .get_mut(&scope.actor)
                    .unwrap()
                    .tools
                    .insert("image_review".into());
            }
            crate::governance::save(&db, &scope.run.to_string(), &policy, prior).unwrap();
            scope.expected_revision = Some(policy.revision);
            let (id, _) = gents_local_mcp::vision_profiles::select(None).unwrap();
            let intake = json!({"max_model_calls":1,"allowed_vision_models":[id],"vision_profile_sha256":gents_local_mcp::vision_profiles::digest()});
            freeze(&root, &scope, &intake);
            let folder = root
                .join("data/companies/fixture/runs")
                .join(scope.run.to_string())
                .join("workspace");
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(
                folder.join("image.png"),
                b"synthetic source-binding bytes, no inference",
            )
            .unwrap();
            let sha = gents_local_mcp::digest(b"synthetic source-binding bytes, no inference");
            let args = json!({"model_id":id,"paths":["image.png"],"expected_sha256":{"image.png":sha},"question":"fixture only"});
            let admitted = prepare(&root, &scope, &args).unwrap();
            match change {
                "image" => std::fs::write(folder.join("image.png"), b"changed").unwrap(),
                "approval" => {
                    db.execute("UPDATE jobs SET approval=?1",[json!({"owner":scope.owner,"sha256":gents_local_mcp::digest(intake.to_string().as_bytes()),"type":"local_operator_approval","changed":true}).to_string()]).unwrap();
                }
                "policy" => {
                    let old = policy.revision;
                    policy.revision += 1;
                    crate::governance::save(&db, &scope.run.to_string(), &policy, old).unwrap();
                }
                "cancel" => {
                    db.execute("UPDATE jobs SET state='cancelled'", []).unwrap();
                }
                "intake" => {
                    db.execute("UPDATE jobs SET intake='{}'", []).unwrap();
                }
                _ => unreachable!(),
            }
            assert!(
                revalidate(&root, &scope, &args, &admitted).is_err(),
                "{change}"
            );
        }
    }

    #[tokio::test]
    #[ignore = "explicit one-operation local multimodal trial with cached installed weights"]
    async fn real_selected_vision_review_uses_the_shared_pool_admission_and_allowance() {
        use std::collections::HashMap;
        use tokio::sync::Mutex;
        // This ignored probe is run alone with --exact. Cargo otherwise starts
        // it in the crate directory, while the real broker starts at repo root.
        struct RestoreDirectory(std::path::PathBuf);
        impl Drop for RestoreDirectory {
            fn drop(&mut self) {
                let _ = std::env::set_current_dir(&self.0);
            }
        }
        let _restore = RestoreDirectory(std::env::current_dir().unwrap());
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .canonicalize()
            .unwrap();
        std::env::set_current_dir(&root).unwrap();
        let source = std::path::PathBuf::from(
            std::env::var_os("GENTS_VISION_TRIAL_IMAGE")
                .expect("explicit actual source image required"),
        );
        let pixels = std::fs::read(&source).unwrap();
        let sha = gents_local_mcp::digest(&pixels);
        let trial = Uuid::new_v4();
        let evidence = root.join("data/vision-trials").join(trial.to_string());
        std::fs::create_dir_all(&evidence).unwrap();
        let company = format!("vision-trial-{trial}");
        let owner = "vision-test-operator";
        let run = Uuid::new_v4();
        let actor = "Vision trial reviewer";
        let (model_id, profile) = gents_local_mcp::vision_profiles::select(None).unwrap();
        let intake = json!({"idea":"Inspect the actual frozen public-source crop; no CEO/identity/marketplace qualification","acceptance":"One local selected-model operation, pinned pixels/models, shared lease and one durable allowance reservation; independently score visible rank/suit JSON","exclusions":"Network, cloud, downloads, other inference, account access and identity approval","timeline":"One bounded trial","company_signer":"Local operator","provider_signer":"Local runtime","budget_usd":0,"max_model_calls":1,"allowed_vision_models":[model_id],"vision_profile_sha256":gents_local_mcp::vision_profiles::digest()});
        let args = json!({"model_id":model_id,"paths":["image.png"],"expected_sha256":{"image.png":sha},"max_tokens":256,"question":"Return JSON only with keys cards and uncertain. cards is an array with one object per visibly distinct playing card, left to right: rank is the printed rank as text; suit is clubs, diamonds, hearts, spades, or unreadable. uncertain is an array of unreadable details. Report only visible markings; do not guess hidden information. No commentary."});
        let expected = json!({"cards":[{"rank":"A","suit":"spades"},{"rank":"2","suit":"diamonds"},{"rank":"3","suit":"spades"},{"rank":"4","suit":"hearts"},{"rank":"5","suit":"clubs"}],"uncertain":[]});
        let criteria = json!({"scope":"Actual local visual operation with synthetic control-plane scaffolding; not a CEO or exact-item trial","intake":intake,"request":args,"source_sha256":sha,"expected_visible_markings":expected,"maximum_inference_operations":1,"operation_deadline_seconds":180,"provider_cost_usd":0,"model_sha256":profile.sha256,"projector_sha256":profile.projector_sha256,"accuracy_scope":"Single manually inspected public crop; no identity or general OCR claim"});
        std::fs::write(
            evidence.join("criteria.json"),
            serde_json::to_vec_pretty(&criteria).unwrap(),
        )
        .unwrap();
        crate::company::operation(
            &root,
            &company,
            owner,
            &json!({"op":"register","name":"Disposable real vision trial"}),
        )
        .unwrap();
        let frozen = crate::company::operation(
            &root,
            &company,
            owner,
            &json!({"op":"intake","run_id":run,"intake":intake}),
        )
        .unwrap();
        crate::company::operation(
            &root,
            &company,
            owner,
            &json!({"op":"approve","run_id":run,"digest":frozen["jobs"][0]["digest"]}),
        )
        .unwrap();
        let access = json!({"tools":["image_review"],"skills":[],"memory_from":[]});
        let policy = json!({"revision":1,"master":actor,"ceilings":{(actor):access},"grants":{(actor):access}});
        crate::company::operation(
            &root,
            &company,
            owner,
            &json!({"op":"governance_install","run_id":run,"expected_revision":0,"policy":policy}),
        )
        .unwrap();
        let scope = Scope {
            company: company.clone(),
            owner: owner.into(),
            run,
            actor: actor.into(),
            phase: gents_local_mcp::Phase::Worker,
            expected_revision: Some(1),
        };
        let folder = crate::company::directory(&root, &company)
            .unwrap()
            .join("runs")
            .join(run.to_string())
            .join("workspace");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("image.png"), pixels).unwrap();
        let local_model = json!({"provider":"local","model":profile.model_id,"path":format!("models/{}",profile.model)});
        let config:crate::Config=serde_json::from_value(json!({"company_mode":true,"company_tools":true,"max_steps":1,"max_tokens":256,"max_run_seconds":240,"agents":[{"id":actor,"assignment":"One real visual test only","planner":local_model,"worker":local_model}]})).unwrap();
        config.validate().unwrap();
        let state:crate::Run=serde_json::from_value(json!({"company_id":company,"owner":owner,"task":"Frozen actual visual trial","events":[],"status":"running","created_at_ms":crate::now_ms(),"updated_at_ms":crate::now_ms(),"idempotency_key":null,"request_digest":gents_local_mcp::digest(criteria.to_string().as_bytes())})).unwrap();
        let app = crate::App {
            shutting_down: AtomicBool::new(false),
            restart_requested: AtomicBool::new(false),
            restart_notify: tokio::sync::Notify::new(),
            config,
            runs: Mutex::new(HashMap::from([(run, state)])),
            gateway: crate::provider::Gateway {
                client: reqwest::Client::new(),
                local: crate::runtime_pool::RuntimePool::new(root.clone()).unwrap(),
            },
            auth: crate::auth::Auth::new(true).unwrap(),
            store: crate::store::Store::open(evidence.join("run-events.sqlite3").to_str().unwrap())
                .unwrap(),
            recent_starts: Mutex::new(HashMap::new()),
            training_cancels: Mutex::new(HashMap::new()),
            office: crate::office_activity::Service::new(evidence.clone()).unwrap(),
            task_answers: crate::task_answers::Service::default(),
            model_pins: crate::model_pins::ModelPins::default(),
            task_workflows: crate::task_workflows::Service::default(),
        };
        let outcome = tokio::time::timeout(
            std::time::Duration::from_secs(180),
            review(&app, &root, &scope, &args, &AtomicBool::new(false)),
        )
        .await
        .unwrap_or_else(|_| {
            Err(anyhow::anyhow!(
                "frozen visual trial operation deadline exceeded"
            ))
        });
        let result = outcome.unwrap_or_else(|error| json!({"ok":false,"error":error.to_string()}));
        std::fs::write(
            evidence.join("result.json"),
            serde_json::to_vec_pretty(&result).unwrap(),
        )
        .unwrap();
        let events = app.runs.lock().await.get(&run).unwrap().events.clone();
        std::fs::write(
            evidence.join("events.json"),
            serde_json::to_vec_pretty(&events).unwrap(),
        )
        .unwrap();
        let db = crate::company::connect_readonly(&root, &company, owner).unwrap();
        let reservations: i64 = db
            .query_row(
                "SELECT COUNT(*) FROM inference_attempt_reservations WHERE run_id=?1",
                [run.to_string()],
                |row| row.get(0),
            )
            .unwrap();
        let text = result["result"]["observation"].as_str().unwrap_or("");
        let trimmed = text
            .trim()
            .trim_start_matches("```json")
            .trim_start_matches("```")
            .trim_end_matches("```")
            .trim();
        let observed = serde_json::from_str::<Value>(trimmed).ok();
        let content_passed = observed.as_ref() == Some(&expected);
        let passed = json!({"execution_passed":result["ok"]==true && result["result"]["model_pins_verified"]==true && reservations==1,"content_oracle_passed":content_passed,"observed_json":observed,"reservations":reservations,"company":company,"run_id":run,"ceo_trial":false,"identity_verified":false,"fixture_company_database_retained":true});
        std::fs::write(
            evidence.join("assessment.json"),
            serde_json::to_vec_pretty(&passed).unwrap(),
        )
        .unwrap();
        eprintln!("Real vision evidence: {}", evidence.display());
        assert_eq!(
            passed["execution_passed"], true,
            "real vision execution failed; retain evidence without automatic retry"
        );
        // Preserve a failed content oracle as a real failed quality check.
        assert!(
            content_passed,
            "visible-marking oracle failed; transport success is not accuracy"
        );
        assert!(events.iter().all(|event| event.agent == actor));
    }
}
