//! CEO requirement analysis reuses the quarantined task-intake contract.
//! It can ask an owner question, never select staffing, grant tools or finish work.
use super::*;
use crate::provider::{Model, Reply};
use gents_local_mcp::helpers::integrity::json_digest;
use gents_local_mcp::task_engine::{contracts::TaskRequest, intake as analysis, routing};
use std::sync::atomic::Ordering;

pub(super) const REPLY_TOKENS: u32 = 1024;
pub(super) enum Outcome {
    Plan,
    Finished,
}

pub(super) fn require_pending(db: &rusqlite::Connection, id: Uuid, body: &Value) -> Result<()> {
    let pending: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM ceo_planning WHERE id=?1 AND revision=?2 AND state='generating')",
        params![id.to_string(), body["revision"].as_i64()],
        |row| row.get(0),
    )?;
    ensure!(
        pending,
        "planning checkpoint changed; no next inference phase admitted"
    );
    Ok(())
}

fn packet(body: &Value, evidence: &Value) -> Result<(analysis::Packet, Value)> {
    let request: TaskRequest = serde_json::from_value(body["task_request"].clone())?;
    let hits = evidence["hits"]
        .as_array()
        .context("scoped evidence hits missing")?;
    let evidence = hits
        .iter()
        .map(|hit| serde_json::from_value(hit["evidence"].clone()))
        .collect::<serde_json::Result<Vec<_>>>()?;
    let packet = analysis::Packet::new(
        &request,
        routing::Hints::default(),
        routing::profiles().into_keys().collect(),
        evidence,
    )?;
    let mut wire = serde_json::to_value(&packet)?;
    let mut context = crate::architecture_review::planning_inputs(body);
    context
        .as_object_mut()
        .context("owner input metadata missing")?
        .remove("task_request");
    context["clarifications"] = json!(requirement_messages(body)
        .skip(1)
        .map(|m| m["message"].clone())
        .collect::<Vec<_>>());
    context["scope"] = json!("Actual retained owner clarifications and input identities, not model diagnostics, source contents, current access or grants. The original typed task input is retained unchanged in input.");
    wire["owner_context"] = context;
    wire["requirements_contract_version"] = json!(2);
    Ok((packet, wire))
}

fn validate(
    packet: &analysis::Packet,
    wire: &Value,
    reply: &Reply,
) -> std::result::Result<analysis::Proposal, &'static str> {
    crate::coordination::validate_receipt(reply).map_err(|_| "receipt_validation")?;
    if reply
        .local_execution
        .as_ref()
        .and_then(|r| r.task_input_sha256.as_ref())
        != Some(&crate::context::task_fingerprint(&wire.to_string()))
    {
        return Err("input_binding");
    }
    let proposal: analysis::Proposal =
        serde_json::from_str(&reply.text).map_err(|_| "json_contract")?;
    proposal
        .validate_requirements(packet)
        .map_err(|_| "proposal_contract")?;
    // A syntactically valid analysis must also fit the existing owner-question
    // transport before it can be committed as accepted protocol output.
    question(&proposal, &Value::Null).map_err(|_| "proposal_contract")?;
    Ok(proposal)
}

fn question(proposal: &analysis::Proposal, body: &Value) -> Result<Option<Value>> {
    if proposal.essential_questions.is_empty() {
        return Ok(None);
    }
    let text = proposal.essential_questions.join("\n");
    ensure!(
        !text.trim().is_empty() && text.len() <= 2000,
        "bounded essential owner questions required"
    );
    security::require_persistable(&text)?;
    let mut value = json!({"status":"question","question":text,"definition_of_done":[],"assignments":[],"native_contracts":{"sources":[],"artifacts":[]}});
    if let Some(constraints) = body.get("planning_constraints") {
        value["planning_constraints"] = constraints.clone();
    }
    Ok(Some(value))
}

fn finish(body: &mut Value, model: &Model, record: &Value) -> Result<bool> {
    body["understanding"] = record.clone();
    if record["accepted_protocol"] != true {
        body["status"] = json!("failed");
        body["error"] = json!("Local CEO requirement analysis failed; inspect its retained safe diagnostic. No execution-plan inference dispatched.");
        if record["inference_failure"]["inference_dispatched"] == false {
            body["generative_model_calls"] = json!(0);
        }
        if matches!(
            record["failure_kind"].as_str(),
            Some("json_contract" | "proposal_contract")
        ) {
            // Only a received, validated, non-cutoff reply reaches these kinds.
            // Keep the existing model-policy failure accounting; forged/missing
            // receipts and preflight denials cannot become quality observations.
            let reply: Reply = serde_json::from_value(record["response"].clone())?;
            body["local_execution"] = json!(reply.local_execution);
            body["usage"] = json!(reply.usage);
            body["latency_ms"] = json!(reply.latency_ms);
            body["model"] = json!(model.model);
            body["generative_model_calls"] = json!(1);
            body["validation_error"] = json!(
                "Validated local requirement analysis rejected by the fixed intake contract."
            );
        }
        return Ok(false);
    }
    let proposal: analysis::Proposal = serde_json::from_value(record["proposal"].clone())?;
    let Some(question) = question(&proposal, body)? else {
        return Ok(true);
    };
    let reply: Reply = serde_json::from_value(record["response"].clone())?;
    body["status"] = json!("question");
    body["generative_model_calls"] = json!(1);
    body["proposal"] = question.clone();
    body["proposed_artifact_bindings"] = json!([]);
    body["model"] = json!(model.model);
    body["local_execution"] = json!(reply.local_execution);
    body["latency_ms"] = json!(reply.latency_ms);
    body["planning_protocol"] = json!({"name":"task_understanding_question_v1","call_id":record["call_id"],"scope":"Host projection of validated CEO essential_questions only. No staffing, owner confirmation, execution or task acceptance."});
    body["messages"].as_array_mut().context("planning transcript missing")?.push(json!({"role":"ceo","message":question,"projection":"validated_understanding_question","source_call_id":record["call_id"],"model":model.model,"usage":reply.usage,"local_execution":reply.local_execution,"latency_ms":reply.latency_ms,"at_ms":crate::now_ms()}));
    Ok(false)
}

pub(super) async fn analyze(
    app: &crate::Shared,
    root: &Path,
    company: &str,
    owner: &str,
    id: Uuid,
    body: &mut Value,
    model: &Model,
) -> Result<Outcome> {
    let admission = read(root, company, owner, id)?["intake"].clone();
    ensure!(
        admission["version"] == 2
            && admission["expected_revision"]
                .as_u64()
                .is_some_and(|r| body["revision"] == r + 1)
            && admission["maximum_understanding_calls"] == 1
            && admission["understanding_reply_tokens"] == REPLY_TOKENS
            && body["initial_planning"] == "adaptive",
        "requirement analysis needs its exact frozen v2 admission"
    );
    let assessment: Uuid = serde_json::from_value(admission["assessment_id"].clone())?;
    if app.shutting_down.load(Ordering::Relaxed)
        || repair::stopped(root, company, owner, id, assessment)?
    {
        body["status"] = json!("failed");
        body["error"] = json!("Planning stopped before requirement analysis.");
        return Ok(Outcome::Finished);
    }
    let evidence = if body["planning_mode"] == "reasoning" {
        json!({"hits":[]})
    } else {
        let runtime = json_digest(&app.config)?;
        match crate::task_frontdoor::operation(
            root,
            company,
            owner,
            &runtime,
            crate::task_frontdoor::Operation::Search {
                query: body["task_request"]["original_ask"]
                    .as_str()
                    .context("original task missing")?
                    .into(),
                domain: None,
            },
        ) {
            Ok(evidence) => evidence,
            Err(_) => {
                body["status"] = json!("failed");
                body["error"] = json!("Owner evidence preparation failed before requirement analysis; inspect current scope and integrity.");
                return Ok(Outcome::Finished);
            }
        }
    };
    let (typed, wire) = packet(body, &evidence)?;
    let input_sha = crate::context::task_fingerprint(&wire.to_string());
    let call_id = crate::company_factory::digest(&json!([
        "ceo-understanding/v1",
        id,
        body["revision"],
        input_sha
    ]))?;
    {
        let mut db = db(root, company, owner)?;
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        require_pending(&tx, id, body)?;
        let existing: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM audit WHERE run_id=?1 AND kind='ceo_understanding_requested' AND json_extract(body,'$.revision')=?2)",params![id.to_string(),body["revision"].as_i64()],|r|r.get(0))?;
        ensure!(
            !existing,
            "requirement analysis already admitted; inspect without replay"
        );
        repair::audit(
            &tx,
            id,
            "ceo_understanding_requested",
            &json!({"revision":body["revision"],"call_id":call_id,"model":model.model,"requested_task_input_sha256":input_sha,"reply_tokens":REPLY_TOKENS,"status":"queued_for_local_runtime"}),
        )?;
        tx.commit()?;
    }
    let selection = body["planning_model_selection"]
        .as_object()
        .map(|_| &body["planning_model_selection"]);
    let scope = format!(
        "{}:understanding:{}",
        crate::planning_models::cache_scope(&inference_scope(company, owner, id), selection),
        body["revision"]
    );
    let instruction = analysis::requirements_instruction();
    let mut record = json!({"version":2,"revision":body["revision"],"call_id":call_id,"model":model.model,"requested_task_input_sha256":input_sha,"accepted_protocol":false,"execution_authorized":false,"task_accepted":false});
    match app
        .gateway
        .local
        .complete_scoped(
            model,
            &instruction,
            &wire.to_string(),
            REPLY_TOKENS,
            &AtomicBool::new(false),
            &scope,
        )
        .await
    {
        Ok(reply) => {
            record["output_sha256"] = json!(gents_local_mcp::digest(reply.text.as_bytes()));
            match validate(&typed, &wire, &reply) {
                Ok(proposal) => {
                    record["proposal"] = json!(proposal);
                    record["accepted_protocol"] = json!(true);
                    record["response"] = json!(reply);
                    record["status"] = json!(if proposal.essential_questions.is_empty() {
                        "understood"
                    } else {
                        "awaiting_owner_input"
                    });
                }
                Err(kind) => {
                    let safe = Reply {
                        text: "[Rejected requirement analysis withheld]".into(),
                        ..reply
                    };
                    record["response"] = json!(safe);
                    record["failure_kind"] = json!(kind);
                    record["status"] = json!("failed");
                }
            }
        }
        Err(error) => {
            record["inference_failure"] = crate::local_generation::planning_failure(&error);
            record["failure_kind"] = json!("native_inference");
            record["status"] = json!("failed");
        }
    }
    repair::audit(
        &db(root, company, owner)?,
        id,
        "ceo_understanding_completed",
        &record,
    )?;
    require_pending(&db(root, company, owner)?, id, body)?;
    if !finish(body, model, &record)? {
        return Ok(Outcome::Finished);
    }
    if app.shutting_down.load(Ordering::Relaxed)
        || repair::stopped(root, company, owner, id, assessment)?
    {
        body["status"] = json!("failed");
        body["error"] = json!(
            "Planning stopped after requirement analysis; no execution-plan inference dispatched."
        );
        body["generative_model_calls"] = json!(1);
        return Ok(Outcome::Finished);
    }
    Ok(Outcome::Plan)
}

#[cfg(test)]
mod tests;
