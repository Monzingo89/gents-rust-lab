//! Opt-in real native ASR/event/UI integration; not a CEO task or speech oracle.
use super::*;
use axum::{
    extract::{Path as ApiPath, State},
    http::{HeaderMap, StatusCode},
    routing::{get, post},
    Json, Router,
};
use std::{collections::HashMap, sync::Arc};
use tokio::sync::Mutex;

async fn company_read(
    State(app): State<crate::Shared>,
    headers: HeaderMap,
    ApiPath(company): ApiPath<String>,
    Json(input): Json<Value>,
) -> std::result::Result<Json<Value>, crate::ApiError> {
    let known = app
        .runs
        .lock()
        .await
        .values()
        .any(|r| r.company_id.as_deref() == Some(&company));
    if !known || input["op"] != "status" {
        return Err((
            StatusCode::FORBIDDEN,
            "Read-only component observation fixture".into(),
        ));
    }
    crate::company_operation(State(app), headers, ApiPath(company), Json(input)).await
}
async fn usage_read(
    State(app): State<crate::Shared>,
    headers: HeaderMap,
    ApiPath(company): ApiPath<String>,
    Json(input): Json<Value>,
) -> std::result::Result<Json<Value>, crate::ApiError> {
    let known = app
        .runs
        .lock()
        .await
        .values()
        .any(|r| r.company_id.as_deref() == Some(&company));
    if !known || input["op"] != "usage" {
        return Err((
            StatusCode::FORBIDDEN,
            "Read-only component observation fixture".into(),
        ));
    }
    crate::task_operation(
        State(app),
        headers,
        ApiPath(company),
        Json(
            serde_json::from_value(input)
                .map_err(|_| (StatusCode::BAD_REQUEST, "Invalid usage observation".into()))?,
        ),
    )
    .await
}

#[tokio::test]
#[ignore = "explicit one-call installed ASR trial with live persisted events and a read-only browser observer"]
async fn real_native_transcription_forwards_phases_to_the_office() {
    struct RestoreDirectory(std::path::PathBuf);
    impl Drop for RestoreDirectory {
        fn drop(&mut self) {
            let _ = std::env::set_current_dir(&self.0);
        }
    }
    let _restore = RestoreDirectory(std::env::current_dir().unwrap());
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    std::env::set_current_dir(&root).unwrap();
    assert_ne!(std::env::var("GENTS_OFFICE_ACTIVITY").as_deref(), Ok("1"));
    let source = std::path::PathBuf::from(
        std::env::var_os("GENTS_ASR_TRIAL_SOURCE").expect("explicit source required"),
    );
    let model =
        std::env::var("GENTS_ASR_TRIAL_MODEL").expect("explicit installed model ID required");
    let models = gents_local_mcp::transcription::models().unwrap();
    let profile = models["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["model_id"] == model)
        .expect("configured profile required");
    assert_eq!(profile["checkpoint_present"], true);
    assert_eq!(profile["runtime_present"], true);
    let bytes = std::fs::read(source).unwrap();
    let source_sha = gents_local_mcp::digest(&bytes);
    let trial = Uuid::new_v4();
    let company = format!("native-progress-{trial}");
    let owner = "local-developer";
    let actor = "Engineer Gent";
    let run = Uuid::new_v4();
    let evidence = root
        .join("data/native-progress-trials")
        .join(trial.to_string());
    std::fs::create_dir_all(&evidence).unwrap();
    let intake = json!({"idea":"Component-only real native transcription and phase observation; not a CEO mission","acceptance":"Four actual native phases and one native result reach the existing event owner and read-only browser; no task-completion or speech-accuracy claim","exclusions":"Other inference, account access, network, downloads, email and retries","timeline":"One bounded component trial","company_signer":"Local test operator","provider_signer":"Installed local ASR","budget_usd":0,"max_model_calls":1,"allowed_transcription_models":[model],"transcription_profile_sha256":models["profile_sha256"]});
    let args = json!({"path":"input.mp4","expected_sha256":source_sha,"model_id":model,"output":"transcript.json","start_ms":0,"duration_ms":50000,"language":"en"});
    let criteria = json!({"scope":"One real native ASR call with synthetic control-plane scaffolding, existing actual event handlers and a read-only live UI; not CEO/task/identity/speech qualification","source_sha256":source_sha,"source_bytes":bytes.len(),"request":args,"intake":intake,"profile":profile,"maximum_model_calls":1,"maximum_retries":0,"downloads":0,"paid_calls":0,"test_binary_sha256":crate::company::file_hash(&std::env::current_exe().unwrap()).unwrap(),"native_binary_sha256":crate::company::file_hash(&root.join("target/debug/gents-local-mcp")).unwrap(),"test_source_sha256":crate::company::file_hash(&root.join("crates/harness/src/native_inference_tests.rs")).unwrap(),"browser_source_sha256":crate::company::file_hash(&root.join("scripts/native-progress-browser-smoke.mjs")).unwrap(),"operation_deadline_seconds":210,"criteria":["All four actual phases bind one call/model/actor/run and ordered native audit rows","Phase events are persisted while native operation remains pending","One durable reservation and exact exported transcript hash match the native result","Actual live UI renders the actor working from an ASR phase, then resting after the component stops","Terminal log phase projections contain no caption/source payloads","No language-model reply or verified task completion is fabricated"]});
    std::fs::write(
        evidence.join("criteria.json"),
        serde_json::to_vec_pretty(&criteria).unwrap(),
    )
    .unwrap();
    println!("{}", json!({"phase":"frozen","evidence":evidence}));
    crate::company::operation(
        &root,
        &company,
        owner,
        &json!({"op":"register","name":"Native phase observation component trial"}),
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
    let access = json!({"tools":["audio_transcribe"],"skills":[],"memory_from":[]});
    crate::company::operation(&root,&company,owner,&json!({"op":"governance_install","run_id":run,"expected_revision":0,"policy":{"revision":1,"master":actor,"ceilings":{(actor):access},"grants":{(actor):access}}})).unwrap();
    let scope = Scope {
        company: company.clone(),
        owner: owner.into(),
        run,
        actor: actor.into(),
        phase: gents_local_mcp::Phase::Worker,
        expected_revision: Some(1),
    };
    let workspace = crate::company::directory(&root, &company)
        .unwrap()
        .join("runs")
        .join(run.to_string())
        .join("workspace");
    std::fs::create_dir_all(&workspace).unwrap();
    std::fs::write(workspace.join("input.mp4"), bytes).unwrap();
    let config: crate::Config =
        serde_json::from_slice(&std::fs::read(root.join("config/company.local.json")).unwrap())
            .unwrap();
    config.validate().unwrap();
    let state:crate::Run=serde_json::from_value(json!({"company_id":company,"owner":owner,"task":"Component-only native ASR event observation; no CEO task completion","events":[],"status":"running","created_at_ms":crate::now_ms(),"updated_at_ms":crate::now_ms(),"idempotency_key":null,"request_digest":gents_local_mcp::digest(criteria.to_string().as_bytes())})).unwrap();
    let reservation = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
    let model_port = reservation.local_addr().unwrap().port();
    drop(reservation);
    let app = Arc::new(crate::App {
        shutting_down: AtomicBool::new(false),
        restart_requested: AtomicBool::new(false),
        restart_notify: tokio::sync::Notify::new(),
        config,
        runs: Mutex::new(HashMap::from([(run, state)])),
        gateway: crate::provider::Gateway {
            client: reqwest::Client::new(),
            local: crate::runtime_pool::RuntimePool::serial_at_port(root.clone(), model_port)
                .unwrap(),
        },
        auth: crate::auth::Auth::new(true).unwrap(),
        store: crate::store::Store::open(evidence.join("events.sqlite3").to_str().unwrap())
            .unwrap(),
        recent_starts: Mutex::new(HashMap::new()),
        training_cancels: Mutex::new(HashMap::new()),
        office: crate::office_activity::Service::new(evidence.clone()).unwrap(),
        task_answers: crate::task_answers::Service::default(),
        model_pins: crate::model_pins::ModelPins::default(),
        task_workflows: crate::task_workflows::Service::default(),
    });
    let listener = tokio::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let addr = listener.local_addr().unwrap();
    let origin = format!("http://{addr}");
    let router = Router::new()
        .route("/api/config", get(crate::public_config))
        .route("/api/office/activity", get(crate::office_snapshot))
        .route("/api/runs", get(crate::history))
        .route("/api/runs/{id}", get(crate::snapshot))
        .route(
            "/api/runs/{id}/observability",
            get(crate::observability_snapshot),
        )
        .route("/api/runs/{id}/attention", get(crate::run_attention))
        .route("/api/companies/{company}", post(company_read))
        .route("/api/companies/{company}/tasks", post(usage_read))
        .route(
            "/api/companies/{company}/planning",
            get(crate::ceo_plan_list),
        )
        .fallback_service(
            tower_http::services::ServeDir::new(root.join("web"))
                .append_index_html_on_directories(true),
        )
        .layer(axum::middleware::from_fn_with_state(
            Some(crate::local_ingress::LocalIngress::new(addr, &[]).unwrap()),
            crate::local_ingress::enforce,
        ))
        .with_state(app.clone());
    let server = tokio::spawn(async move { axum::serve(listener, router).await });
    let mut browser = tokio::process::Command::new("node")
        .arg("scripts/native-progress-browser-smoke.mjs")
        .args([
            &origin,
            &company,
            &run.to_string(),
            evidence.to_str().unwrap(),
        ])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .unwrap();
    let operation: Result<Value> = async {
        let ready = std::time::Instant::now();
        while !evidence.join("browser-ready.json").is_file() {
            ensure!(
                ready.elapsed() < Duration::from_secs(60),
                "browser readiness expired before inference; no replay"
            );
            ensure!(
                browser.try_wait()?.is_none(),
                "browser stopped before inference; inspect its report"
            );
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        let pending = AtomicBool::new(true);
        let observed = AtomicBool::new(false);
        let native = async {
            let result = app
                .gateway
                .local
                .operation(invoke(
                    &app,
                    &root,
                    &scope,
                    "audio_transcribe",
                    &args,
                    &AtomicBool::new(false),
                ))
                .await;
            pending.store(false, Ordering::Relaxed);
            result
        };
        let observe = async {
            while pending.load(Ordering::Relaxed) {
                if app.runs.lock().await[&run]
                    .events
                    .iter()
                    .any(|e| e.kind == "native_inference_progress")
                {
                    observed.store(true, Ordering::Relaxed);
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        };
        let (result, ()) = tokio::time::timeout(Duration::from_secs(210), async {
            tokio::join!(native, observe)
        })
        .await
        .context("frozen native operation deadline exceeded")?;
        let result = result?;
        ensure!(
            result["ok"] == true,
            "native operation failed; inspect retained result"
        );
        ensure!(
            observed.load(Ordering::Relaxed),
            "no phase was observed before operation returned"
        );
        Ok(result)
    }
    .await;
    let result = operation.unwrap_or_else(|e| json!({"ok":false,"error":e.to_string()}));
    std::fs::write(
        evidence.join("result.json"),
        serde_json::to_vec_pretty(&result).unwrap(),
    )
    .unwrap();
    crate::record(&app,run,crate::Event{company_id:None,run_id:Some(run),seq:0,timestamp_ms:0,call_id:None,agent:actor.into(),role:"worker".into(),room:"workshop".into(),kind:"tool_result".into(),message:json!({"action":"audio_transcribe","result":{"ok":result["ok"]},"native_result_sha256":gents_local_mcp::digest(result.to_string().as_bytes()),"component_trial_only":true,"task_completion_established":false}).to_string(),model:None,reply:None}).await.unwrap();
    {
        let mut runs = app.runs.lock().await;
        let state = runs.get_mut(&run).unwrap();
        state.status = "interrupted".into();
        state.updated_at_ms = crate::now_ms();
        crate::persist(&app, run, state).await.unwrap();
    }
    let browser_output =
        tokio::time::timeout(Duration::from_secs(45), browser.wait_with_output()).await;
    server.abort();
    let _ = server.await;
    app.gateway.local.stop_owned().await;
    let events = app.runs.lock().await[&run].events.clone();
    std::fs::write(
        evidence.join("events.json"),
        serde_json::to_vec_pretty(&events).unwrap(),
    )
    .unwrap();
    let db = crate::company::connect_readonly(&root, &company, owner).unwrap();
    let reservation_result = db.query_row(
        "SELECT COUNT(*) FROM inference_attempt_reservations WHERE run_id=?1",
        [run.to_string()],
        |r| r.get::<_, i64>(0),
    );
    let reservations = reservation_result.as_ref().ok().copied();
    let mut query=db.prepare("SELECT seq,body FROM audit WHERE run_id=?1 AND kind='native_inference_progress' ORDER BY seq").unwrap();
    let audit=query.query_map([run.to_string()],|r|Ok(json!({"seq":r.get::<_,i64>(0)?,"body":serde_json::from_str::<Value>(&r.get::<_,String>(1)?).unwrap()}))).unwrap().collect::<rusqlite::Result<Vec<_>>>().unwrap();
    std::fs::write(
        evidence.join("audit.json"),
        serde_json::to_vec_pretty(&audit).unwrap(),
    )
    .unwrap();
    let phases = events
        .iter()
        .filter(|e| e.kind == "native_inference_progress")
        .collect::<Vec<_>>();
    let ordered = phases
        .iter()
        .filter_map(|e| serde_json::from_str::<Value>(&e.message).ok())
        .map(|v| v["stage"].as_str().unwrap_or("").to_owned())
        .collect::<Vec<_>>()
        == [
            "decode_started",
            "model_loading",
            "inference_started",
            "inference_completed",
        ];
    let browser_ok = match browser_output {
        Ok(Ok(output)) => {
            std::fs::write(evidence.join("browser.stdout"), output.stdout).unwrap();
            std::fs::write(evidence.join("browser.stderr"), output.stderr).unwrap();
            output.status.success()
        }
        _ => false,
    };
    let exact_hash = result["result"]["artifact"]["sha256"]
        .as_str()
        .is_some_and(|sha| {
            crate::company::file_hash(&workspace.join("transcript.json"))
                .is_ok_and(|current| current == sha)
        });
    let correlated = phases.len() == 4
        && phases.iter().all(|e| {
            e.agent == actor
                && e.run_id == Some(run)
                && e.call_id == phases[0].call_id
                && e.reply.is_none()
        });
    let passed = result["ok"] == true
        && ordered
        && reservations == Some(1)
        && correlated
        && exact_hash
        && browser_ok;
    std::fs::write(evidence.join("report.json"),serde_json::to_vec_pretty(&json!({"passed":passed,"scope":"actual native ASR and live read-only UI; synthetic control-plane fixture, not CEO/task/speech qualification","ordered":ordered,"correlated":correlated,"reservations":reservations,"reservation_read_error":reservation_result.err().map(|e|e.to_string()),"native_artifact_hash_matches":exact_hash,"browser_passed":browser_ok,"provider_fees_usd":0,"token_usage":null,"full_goal_qualified":false})).unwrap()).unwrap();
    println!("{}", json!({"evidence":evidence,"passed":passed}));
    assert!(passed, "inspect retained native progress trial evidence");
}
