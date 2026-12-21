//! Small, read-only local answers. Anything that might need tools goes through
//! the existing CEO planning/approval path; routing never grants permissions.
use crate::{owner, provider::Model, ApiError, Shared};
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use gents_local_mcp::host_memory::{NativeMemoryProbe, Snapshot};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};
use tokio::sync::Mutex;
use uuid::Uuid;

const SYSTEM: &str = "LOCAL_QUICK_ANSWER: /no_think Answer the supplied prompt directly and briefly from knowledge only. You cannot read files, inspect accounts, use tools, execute code or retrieve current information. Do not claim to have done so. If the request needs external evidence or action, say it needs a reviewed task. Return only the final user-facing answer, no private reasoning.";
const TTL: Duration = Duration::from_secs(10 * 60);
const DEADLINE: Duration = Duration::from_secs(10 * 60);
const GIB: u64 = 1 << 30;
const MAX_JOBS: usize = 24;
const OUTPUT: u32 = 512;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Request {
    prompt: String,
    #[serde(default)]
    definition_of_done: Vec<String>,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
enum Route {
    Direct,
    Reviewed,
    Research,
}
#[derive(Clone)]
struct Job {
    who: String,
    id: Uuid,
    model: String,
    cache_key: String,
    updated: Instant,
    cancel: Arc<AtomicBool>,
    status: &'static str,
    summary: &'static str,
    answer: Option<String>,
}
impl Job {
    fn view(&self, cached: bool) -> Value {
        json!({"id":self.id,"route":Route::Direct,"status":self.status,
          "model":self.model,"cached":cached,"reason":"Short, knowledge-only prompt.",
          "summary":if cached {"Reused this device session's exact answer."} else { self.summary },
          "answer":self.answer})
    }
}
#[derive(Default)]
pub(crate) struct Service {
    jobs: Mutex<HashMap<Uuid, Job>>,
}
impl Service {
    pub(crate) async fn stop_all(&self) {
        for job in self.jobs.lock().await.values() {
            job.cancel.store(true, Ordering::Relaxed);
        }
    }
    pub(crate) async fn busy(&self) -> bool {
        self.jobs
            .lock()
            .await
            .values()
            .any(|job| job.status == "running" || job.status == "stopping")
    }
}
pub(crate) fn enabled(app: &crate::App) -> bool {
    app.auth.local
        && app.config.company_mode
        && app.config.company_tools
        && std::env::var("GENTS_LOCAL_ONLY").as_deref() != Ok("0")
}
async fn local_owner(app: &crate::App, h: &HeaderMap) -> Result<String, ApiError> {
    if !enabled(app) {
        return Err((
            StatusCode::FORBIDDEN,
            "Local tasks require the local-only company runtime.".into(),
        ));
    }
    owner(app, h).await
}

fn route(prompt: &str, criteria: &[String], available: Option<u64>) -> (Route, &'static str) {
    let lower = prompt.to_lowercase();
    let words = lower.split_whitespace().count();
    let tool_words = [
        "live",
        "latest",
        "recent",
        "today",
        "current",
        "news",
        "check",
        "look up",
        "search",
        "research",
        "benchmark",
        "evaluate",
        "compare",
        "test",
        "plan",
        "build",
        "write",
        "review",
        "fix",
        "run",
        "install",
        "deploy",
        "download",
        "delete",
        "send",
        "read",
        "connect",
        "execute",
        "update",
        "publish",
        "my",
        "repo",
        "files",
        "account",
        "find",
        "open",
        "http",
        "mcp",
        "script",
    ];
    let terms = lower
        .split(|c: char| !c.is_alphanumeric())
        .collect::<Vec<_>>();
    let research = criteria.len() >= 4
        || words >= 95
        || ["research", "benchmark", "compare", "evaluate"]
            .iter()
            .any(|term| terms.contains(term));
    let quick_shape = [
        "what is ",
        "what are ",
        "what does ",
        "define ",
        "explain ",
        "summarize the concept of ",
        "how many ",
    ]
    .iter()
    .any(|p| lower.starts_with(p));
    if criteria.is_empty()
        && !research
        && words <= 32
        && prompt.len() <= 400
        && !prompt.contains(['\n', '\r', '`', '@'])
        && prompt.matches('?').count() <= 1
        && quick_shape
        && !tool_words.iter().any(|term| {
            if term.contains(' ') {
                lower.contains(term)
            } else {
                terms.contains(term)
            }
        })
    {
        (Route::Direct, "Short, knowledge-only prompt.")
    } else if research && available.is_some_and(|bytes| bytes >= 8 * GIB) {
        (Route::Research, "The request warrants multiple research perspectives. The plan must still pass the existing approval and capacity gates.")
    } else if research {
        (Route::Reviewed, "Research may be needed, but the observed free memory does not support recommending concurrent models. Plan in sequence.")
    } else {
        (
            Route::Reviewed,
            "This request needs a reviewed plan before any tools or changes.",
        )
    }
}

fn quick_model(path: &str, label: &str) -> Model {
    Model {
        provider: "local".into(),
        model: label.into(),
        path: Some(path.into()),
        url: None,
        key_env: None,
        adapter: None,
        context_tokens: Some(4096),
        local_reasoning_tokens: None,
        local_final_tokens: None,
    }
}

fn candidate_models(app: &crate::App) -> Vec<Model> {
    let mut candidates = vec![
        quick_model(
            "models/qwen3.5-4b-router/Qwen3.5-4B-Q4_K_M.gguf",
            "Qwen3.5-4B",
        ),
        quick_model(
            "models/qwen2.5-1.5b-instruct/qwen2.5-1.5b-instruct-q4_k_m.gguf",
            "Qwen2.5-1.5B-Instruct",
        ),
    ];
    for configured in app
        .config
        .agents
        .iter()
        .flat_map(|agent| [&agent.worker, &agent.planner])
    {
        if configured.provider == "local" {
            if let Some(path) = configured.path.as_deref() {
                let model = quick_model(path, &configured.model);
                if !candidates.iter().any(|known| known.path == model.path) {
                    candidates.push(model);
                }
            }
        }
    }
    candidates
}

// Weight size is an estimate, not a claim of native fit. Reserve at least
// 2 GiB for the runtime/context and keep heavy code models out of quick chat.
fn fits(available: u64, weights: u64) -> bool {
    weights > 0 && weights <= 5 * GIB && weights.saturating_add(2 * GIB) <= available
}
fn select(app: &crate::App, available: u64) -> Option<(Model, std::fs::Metadata)> {
    candidate_models(app).into_iter().find_map(|model| {
        let file = app
            .gateway
            .local
            .resolve_owned_weights(model.path.as_deref()?)
            .ok()?;
        let metadata = file.metadata().ok()?;
        (metadata.is_file() && fits(available, metadata.len())).then_some((model, metadata))
    })
}

fn reviewed(route: Route, reason: &'static str) -> Json<Value> {
    Json(json!({"route":route,"status":"requires_plan","reason":reason,"summary":reason}))
}
fn digest(value: &[u8]) -> String {
    format!("{:x}", Sha256::digest(value))
}
pub(crate) fn answer_content(text: &str) -> Option<&str> {
    let text = text.trim();
    let lower = text.to_ascii_lowercase();
    (!text.is_empty()
        && text.len() <= 16_000
        && !lower.contains("<think")
        && !lower.contains("</think")
        && crate::security::require_persistable(text).is_ok())
    .then_some(text)
}

pub(crate) async fn submit(
    State(app): State<Shared>,
    headers: HeaderMap,
    Json(request): Json<Request>,
) -> Result<Json<Value>, ApiError> {
    let who = local_owner(&app, &headers).await?;
    if app.shutting_down.load(Ordering::Relaxed) {
        return Err((
            StatusCode::SERVICE_UNAVAILABLE,
            "The local office is stopping.".into(),
        ));
    }
    let prompt = request.prompt.trim();
    if prompt.is_empty()
        || prompt.len() > 12_000
        || request.definition_of_done.len() > 8
        || request
            .definition_of_done
            .iter()
            .any(|c| c.trim().is_empty() || c.len() > 1000)
    {
        return Err((
            StatusCode::BAD_REQUEST,
            "Provide a prompt and at most eight nonempty criteria.".into(),
        ));
    }
    if std::iter::once(prompt)
        .chain(request.definition_of_done.iter().map(String::as_str))
        .any(|value| crate::security::require_persistable(value).is_err())
    {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "Remove secrets or sensitive identifiers from the request before submitting it.".into(),
        ));
    }
    let available = Snapshot::capture(&NativeMemoryProbe)
        .ok()
        .and_then(|snapshot| snapshot.effective_available_bytes);
    let (route, reason) = route(prompt, &request.definition_of_done, available);
    if !matches!(route, Route::Direct) {
        return Ok(reviewed(route, reason));
    }
    let Some((model, metadata)) = available.and_then(|bytes| select(&app, bytes)) else {
        return Ok(reviewed(Route::Reviewed, "No installed quick-answer model fits the observed memory budget. Check local model setup before starting."));
    };
    let weight_mtime = metadata
        .modified()
        .ok()
        .and_then(|v| v.duration_since(std::time::UNIX_EPOCH).ok());
    let cache_key = digest(
        &serde_json::to_vec(&json!([
            SYSTEM,
            model,
            metadata.len(),
            weight_mtime,
            prompt
        ]))
        .expect("cache identity serialization"),
    );
    // Prefer a foreground task over the observer; generation and cleanup still
    // pass through the existing exclusive native runtime capacity lease.
    let mut jobs = app.local_tasks.jobs.lock().await;
    jobs.retain(|_, job| {
        matches!(job.status, "running" | "stopping") || job.updated.elapsed() < TTL
    });
    if let Some(hit) = jobs.values().find(|job| {
        job.who == who && job.cache_key == cache_key && matches!(job.status, "running" | "done")
    }) {
        return Ok(Json(hit.view(hit.status == "done")));
    }
    if jobs
        .values()
        .any(|job| matches!(job.status, "running" | "stopping"))
    {
        return Err((StatusCode::TOO_MANY_REQUESTS, "A quick answer is already using the local capacity. Stop it or wait before sending another.".into()));
    }
    if jobs.len() >= MAX_JOBS {
        if let Some(oldest) = jobs
            .values()
            .min_by_key(|job| job.updated)
            .map(|job| job.id)
        {
            jobs.remove(&oldest);
        }
    }
    let job = Job {
        who,
        id: Uuid::new_v4(),
        model: model.model.clone(),
        cache_key,
        updated: Instant::now(),
        cancel: Arc::new(AtomicBool::new(false)),
        status: "running",
        summary: "Waiting for local model capacity, then generating a final answer.",
        answer: None,
    };
    let response = job.view(false);
    jobs.insert(job.id, job.clone());
    drop(jobs);
    app.office.cancel.store(true, Ordering::Relaxed);
    let prompt = prompt.to_owned();
    tokio::spawn(run(app, job, model, prompt));
    Ok(Json(response))
}

async fn run(app: Shared, job: Job, model: Model, prompt: String) {
    let session = format!("quick-answer:{}", digest(job.who.as_bytes()));
    let input = json!({"prompt":prompt}).to_string();
    let work =
        app.gateway
            .local
            .complete_scoped(&model, SYSTEM, &input, OUTPUT, &job.cancel, &session);
    let result = tokio::time::timeout(DEADLINE, work).await;
    // Do not keep a stopped/expired model resident. A successful same-owner
    // quick session may stay warm; the runtime destroys KV across sessions.
    let cancelled = job.cancel.load(Ordering::Relaxed);
    if cancelled || !matches!(&result, Ok(Ok(_))) {
        app.gateway.local.stop_session(&session).await;
    }
    let mut jobs = app.local_tasks.jobs.lock().await;
    let Some(state) = jobs.get_mut(&job.id) else {
        return;
    };
    state.updated = Instant::now();
    if cancelled || state.cancel.load(Ordering::Relaxed) {
        state.status = "cancelled";
        state.summary = "Stopped. No partial answer was retained.";
    } else if let Ok(Ok(reply)) = result {
        if let Some(answer) = answer_content(&reply.text) {
            state.status = "done";
            state.summary =
                "Final answer generated on the local computer. No tools or cloud models ran.";
            state.answer = Some(answer.to_owned());
        } else {
            state.status = "unavailable";
            state.summary = "The local model did not return a complete, safe final answer.";
        }
    } else {
        state.status = "unavailable";
        state.summary = "The local model was unavailable or reached the maximum quick-answer duration. Nothing was sent to a cloud provider.";
    }
}

pub(crate) async fn read(
    State(app): State<Shared>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let who = local_owner(&app, &headers).await?;
    app.local_tasks
        .jobs
        .lock()
        .await
        .get(&id)
        .filter(|job| {
            job.who == who
                && (matches!(job.status, "running" | "stopping") || job.updated.elapsed() < TTL)
        })
        .map(|job| Json(job.view(false)))
        .ok_or((StatusCode::NOT_FOUND, "Quick answer not found.".into()))
}

pub(crate) async fn cancel(
    State(app): State<Shared>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let who = local_owner(&app, &headers).await?;
    let mut jobs = app.local_tasks.jobs.lock().await;
    let job = jobs
        .get_mut(&id)
        .filter(|job| job.who == who && job.updated.elapsed() < TTL)
        .ok_or((StatusCode::NOT_FOUND, "Quick answer not found.".into()))?;
    if job.status == "running" {
        job.cancel.store(true, Ordering::Relaxed);
        job.status = "stopping";
        job.summary = "Stopping local inference…";
    }
    Ok(Json(job.view(false)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn simple_vs_reviewed_vs_research_depends_on_task_and_observed_ram() {
        assert!(matches!(
            route("What is an LLM?", &[], Some(12 * GIB)).0,
            Route::Direct
        ));
        for prompt in [
            "What is my Azure spend?",
            "What is the latest AI news?",
            "Explain then run the patch.",
            "Summarize the concept of tax\nWhat is a bank?",
        ] {
            assert!(matches!(
                route(prompt, &[], Some(30 * GIB)).0,
                Route::Reviewed
            ));
        }
        assert!(matches!(
            route("What is an LLC?", &["show a slide".into()], Some(12 * GIB)).0,
            Route::Reviewed
        ));
        assert!(matches!(
            route("Research alternate routing methods", &[], Some(12 * GIB)).0,
            Route::Research
        ));
        assert!(matches!(
            route("Research alternate routing methods", &[], None).0,
            Route::Reviewed
        ));
    }
    #[test]
    fn budget_and_final_content_are_fail_closed() {
        assert!(fits(8 * GIB, 2 * GIB));
        assert!(!fits(3 * GIB, 2 * GIB));
        assert!(!fits(20 * GIB, 8 * GIB));
        assert_eq!(answer_content("A local model."), Some("A local model."));
        assert_eq!(answer_content("<THINK>private notes</THINK>Final."), None);
        assert_eq!(answer_content("   "), None);
    }
}
