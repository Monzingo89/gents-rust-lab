//! One owner-admitted task turn, independent review and existing bounded repair.
//! Native turn/review journals retain dispatch ownership across lost observers.
use super::*;
use std::sync::atomic::Ordering;

#[derive(Deserialize)]
#[serde(tag = "op", deny_unknown_fields)]
enum Command {
    #[serde(rename = "plan")]
    Plan {
        turn: Value,
        #[serde(default = "legacy_version")]
        version: u64,
    },
    #[serde(rename = "resume_planning")]
    Resume { assessment_id: Uuid },
    #[serde(rename = "stop_planning")]
    Stop { assessment_id: Uuid },
}

fn legacy_version() -> u64 {
    1
}

fn identity(planning: Uuid, turn: &Value) -> Result<(Uuid, u64, String)> {
    let revision = turn["expected_revision"]
        .as_u64()
        .context("expected_revision required")?;
    ensure!(revision < 9, "planning revision allowance exhausted");
    ensure!(
        turn["message_kind"].is_null() || turn["message_kind"] == "requirements",
        "task intake requires owner requirements, not repair feedback"
    );
    ensure!(
        turn.get("repair_assessment").is_none(),
        "repair bindings use the retained continuation command"
    );
    let hash = crate::company_factory::digest(turn)?;
    Ok((assessment_id(planning, revision, &hash)?, revision, hash))
}

fn assessment_id(planning: Uuid, revision: u64, hash: &str) -> Result<Uuid> {
    let id =
        crate::company_factory::digest(&json!(["ceo-task-intake/v1", planning, revision, hash]))?;
    Ok(Uuid::parse_str(&id[..32])?)
}

fn controller_id(planning: Uuid) -> Result<Uuid> {
    let hash = crate::company_factory::digest(&json!(["ceo-intake-controller/v1", planning]))?;
    Ok(Uuid::parse_str(&hash[..32])?)
}

fn admission_fields(
    planning: Uuid,
    revision: u64,
    hash: &str,
    config: &crate::Config,
    version: u64,
) -> Result<Value> {
    ensure!(matches!(version, 1 | 2), "unsupported task intake version");
    ensure!(
        revision < 9 && gents_local_mcp::service::integrity::is_sha256(hash),
        "invalid retained intake identity"
    );
    let assessment = assessment_id(planning, revision, hash)?;
    let policy = config
        .planning_model_policy
        .as_ref()
        .context("native planning/review policy required")?;
    policy.validate()?;
    let request = crate::architecture_review::contracts::Request {
        expected_revision: revision + 1,
        speed: crate::architecture_review::contracts::Speed::Patient,
        maximum_elapsed_seconds: config.max_run_seconds,
    };
    request.validate()?;
    let repairs = repair::MAX_REPAIRS.min(8 - revision);
    let mut fields = json!({"version":version,"assessment_id":assessment,"expected_revision":revision,"input_sha256":hash,"review_request":request,"config_sha256":crate::company_factory::digest(&json!(config))?,"policy_sha256":policy.digest()?,"maximum_repairs":repairs,"execution_authorized":false,"task_accepted":false});
    if version == 2 {
        fields["maximum_understanding_calls"] = json!(1);
        fields["understanding_reply_tokens"] = json!(super::understanding::REPLY_TOKENS);
        fields["maximum_native_requests"] = json!(5 + 4 * repairs);
    }
    Ok(fields)
}

fn session_exists(db: &Connection, planning: Uuid) -> Result<bool> {
    Ok(db
        .query_row(
            "SELECT 1 FROM ceo_planning WHERE id=?1",
            [planning.to_string()],
            |_| Ok(()),
        )
        .optional()?
        .is_some())
}

fn admit(
    root: &Path,
    company: &str,
    owner: &str,
    planning: Uuid,
    turn: &Value,
    config: &crate::Config,
    version: u64,
) -> Result<Value> {
    let (assessment, revision, hash) = identity(planning, turn)?;
    let expected = admission_fields(planning, revision, &hash, config, version)?;
    let mut db = db(root, company, owner)?;
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let current: Option<Value> = tx
        .query_row(
            "SELECT body FROM ceo_planning WHERE id=?1",
            [planning.to_string()],
            |r| r.get::<_, String>(0),
        )
        .optional()?
        .map(|s| serde_json::from_str(&s))
        .transpose()?;
    ensure!(
        version == 1
            || turn["initial_planning"] == "adaptive"
            || current
                .as_ref()
                .is_some_and(|s| s["initial_planning"] == "adaptive"),
        "understanding intake requires the explicit adaptive protocol"
    );
    let prior = repair::command_record(&tx, planning, assessment, "ceo_intake_started")?;
    let admitted = if let Some(prior) = prior {
        for (key, value) in expected.as_object().unwrap() {
            ensure!(
                prior.get(key) == Some(value),
                "frozen task intake or configuration changed"
            );
        }
        prior
    } else {
        ensure!(
            match &current {
                None => revision == 0,
                Some(session) =>
                    session["revision"] == revision
                        && matches!(
                            session["status"].as_str(),
                            Some("question" | "selection_review" | "failed" | "ready")
                        ),
            },
            "new intake requires the current available revision"
        );
        let mut record = expected;
        record["prior_contract_sha256"] = json!(current
            .as_ref()
            .map(|s| crate::company_factory::digest(&repair::contract(s)))
            .transpose()?);
        repair::audit(&tx, planning, "ceo_intake_started", &record)?;
        record
    };
    tx.commit()?;
    Ok(admitted)
}

fn resume_admission(
    root: &Path,
    company: &str,
    owner: &str,
    planning: Uuid,
    assessment: Uuid,
    config: &crate::Config,
) -> Result<Value> {
    let db = db(root, company, owner)?;
    let record = repair::command_record(&db, planning, assessment, "ceo_intake_started")?
        .context("task intake command missing")?;
    let expected = admission_fields(
        planning,
        record["expected_revision"]
            .as_u64()
            .context("intake revision missing")?,
        record["input_sha256"]
            .as_str()
            .context("intake fingerprint missing")?,
        config,
        record["version"]
            .as_u64()
            .context("intake version missing")?,
    )?;
    ensure!(
        expected["assessment_id"] == assessment.to_string(),
        "intake identity changed"
    );
    for (key, value) in expected.as_object().unwrap() {
        ensure!(
            record.get(key) == Some(value),
            "frozen task intake or configuration changed"
        );
    }
    Ok(record)
}

/// A committed native-turn admission precedes inference. Missing both the row
/// and that admission means the original turn never reached model dispatch.
fn turn_recorded(
    root: &Path,
    company: &str,
    owner: &str,
    planning: Uuid,
    admission: &Value,
) -> Result<bool> {
    let db = db(root, company, owner)?;
    let revision = admission["expected_revision"]
        .as_u64()
        .context("intake revision missing")?;
    let mut query = db.prepare("SELECT kind,body FROM audit WHERE run_id=?1 AND kind IN ('ceo_planning_started','ceo_task_answered') ORDER BY seq")?;
    let mut matches = 0;
    for row in query.query_map([planning.to_string()], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
    })? {
        let (kind, encoded) = row?;
        let record: Value = serde_json::from_str(&encoded)?;
        if (kind == "ceo_task_answered" && revision == 0) || record["revision"] == revision + 1 {
            ensure!(
                record["input_sha256"] == admission["input_sha256"],
                "planning turn belongs to a different intake"
            );
            matches += 1;
        }
    }
    ensure!(matches <= 1, "ambiguous task turn admission");
    Ok(matches == 1)
}

fn bind(
    root: &Path,
    company: &str,
    owner: &str,
    planning: Uuid,
    admission: &Value,
    session: &Value,
) -> Result<Value> {
    let id: Uuid = serde_json::from_value(admission["assessment_id"].clone())?;
    let mut db = db(root, company, owner)?;
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let bound = if let Some(record) = repair::command_record(&tx, planning, id, "ceo_intake_bound")?
    {
        record
    } else {
        ensure!(
            session["revision"] == admission["review_request"]["expected_revision"]
                && session["status"] != "generating",
            "initial turn is unresolved; inspect without replay"
        );
        let record = json!({"assessment_id":id,"status":session["status"],"contract_sha256":crate::company_factory::digest(&repair::contract(session))?,"proposal_sha256":crate::company_factory::digest(&session["proposal"])?});
        repair::audit(&tx, planning, "ceo_intake_bound", &record)?;
        record
    };
    ensure!(
        bound["contract_sha256"] == crate::company_factory::digest(&repair::contract(session))?,
        "owner task/context changed after intake"
    );
    tx.commit()?;
    Ok(bound)
}

fn check_stopping(
    app: &crate::Shared,
    root: &Path,
    company: &str,
    owner: &str,
    planning: Uuid,
    assessment: Uuid,
) -> Result<bool> {
    ensure!(
        !app.shutting_down.load(Ordering::Relaxed),
        "planner stopping; inspect retained intake before resume"
    );
    repair::stopped(root, company, owner, planning, assessment)
}

pub async fn operation(
    app: &crate::Shared,
    root: &Path,
    company: &str,
    owner: &str,
    planning: Uuid,
    input: &Value,
) -> Result<Value> {
    let command: Command = serde_json::from_value(input.clone())?;
    if let Command::Stop { assessment_id } = command {
        let mut db = db(root, company, owner)?;
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        ensure!(
            repair::command_record(&tx, planning, assessment_id, "ceo_intake_started")?.is_some(),
            "task intake command missing"
        );
        let latest: String = tx.query_row("SELECT json_extract(body,'$.assessment_id') FROM audit WHERE run_id=?1 AND kind='ceo_intake_started' ORDER BY seq DESC LIMIT 1", [planning.to_string()], |r| r.get(0))?;
        ensure!(
            latest == assessment_id.to_string(),
            "stop belongs to an older task intake"
        );
        if repair::command_record(
            &tx,
            planning,
            assessment_id,
            "ceo_continuation_stop_requested",
        )?
        .is_none()
        {
            repair::audit(
                &tx,
                planning,
                "ceo_continuation_stop_requested",
                &json!({"assessment_id":assessment_id,"inflight_may_continue":true,"execution_authorized":false}),
            )?;
        }
        tx.commit()?;
        if !session_exists(&db, planning)? {
            return Ok(
                json!({"planning_id":planning,"assessment_id":assessment_id,"status":"stop_requested","inflight_may_continue":true,"execution_authorized":false,"task_accepted":false}),
            );
        }
        return repair::checkpoint(
            root,
            company,
            owner,
            (planning, assessment_id),
            "stop_requested",
            None,
            &Value::Null,
        );
    }
    let _lease =
        crate::workflow::ControllerLease::acquire(root, company, owner, controller_id(planning)?)?;
    let _foreground = app.office.foreground();
    let (admission, input) = match command {
        Command::Plan { turn, version } => (
            admit(root, company, owner, planning, &turn, &app.config, version)?,
            Some(turn),
        ),
        Command::Resume { assessment_id } => (
            resume_admission(root, company, owner, planning, assessment_id, &app.config)?,
            None,
        ),
        Command::Stop { .. } => unreachable!(),
    };
    let assessment: Uuid = serde_json::from_value(admission["assessment_id"].clone())?;
    if check_stopping(app, root, company, owner, planning, assessment)? {
        if !session_exists(&db(root, company, owner)?, planning)? {
            return Ok(
                json!({"planning_id":planning,"assessment_id":assessment,"status":"stopped","execution_authorized":false,"task_accepted":false}),
            );
        }
        return repair::checkpoint(
            root,
            company,
            owner,
            (planning, assessment),
            "stopped",
            None,
            &Value::Null,
        );
    }
    if !turn_recorded(root, company, owner, planning, &admission)? {
        let current = if session_exists(&db(root, company, owner)?, planning)? {
            Some(read(root, company, owner, planning)?)
        } else {
            None
        };
        match current {
            Some(ref session) => ensure!(
                session["revision"] == admission["expected_revision"]
                    && crate::company_factory::digest(&repair::contract(session))?
                        == admission["prior_contract_sha256"],
                "task changed before the admitted turn"
            ),
            None => ensure!(
                admission["expected_revision"] == 0 && admission["prior_contract_sha256"].is_null(),
                "initial task state missing"
            ),
        }
        let Some(input) = input else {
            if session_exists(&db(root, company, owner)?, planning)? {
                return repair::checkpoint(
                    root,
                    company,
                    owner,
                    (planning, assessment),
                    "intake_inspection_required",
                    None,
                    &Value::Null,
                );
            }
            return Ok(
                json!({"planning_id":planning,"intake":admission,"status":"intake_inspection_required","execution_authorized":false,"task_accepted":false}),
            );
        };
        super::turn_with_understanding(
            app,
            root,
            company,
            owner,
            planning,
            &input,
            admission["version"] == 2,
        )
        .await?;
    }
    let session = read(root, company, owner, planning)?;
    if check_stopping(app, root, company, owner, planning, assessment)? {
        return repair::checkpoint(
            root,
            company,
            owner,
            (planning, assessment),
            "stopped",
            None,
            &Value::Null,
        );
    }
    if session["status"] == "generating" {
        return repair::checkpoint(
            root,
            company,
            owner,
            (planning, assessment),
            "planning_inspection_required",
            None,
            &Value::Null,
        );
    }
    let bound = bind(root, company, owner, planning, &admission, &session)?;
    if bound["status"] != "ready" {
        let status = match bound["status"].as_str() {
            Some("answered") => "answered",
            Some("question" | "selection_review") => "awaiting_owner_input",
            Some("failed") => "planning_failed",
            _ => "planning_inspection_required",
        };
        return repair::checkpoint(
            root,
            company,
            owner,
            (planning, assessment),
            status,
            Some(0),
            &Value::Null,
        );
    }
    let review = if repair::existing_assessment(root, company, owner, assessment)? {
        crate::architecture_review::read(root, company, owner, assessment)?
    } else {
        ensure!(
            session["revision"] == admission["review_request"]["expected_revision"]
                && session["status"] == "ready"
                && crate::company_factory::digest(&session["proposal"])?
                    == bound["proposal_sha256"],
            "initial ready proposal changed before review"
        );
        repair::checkpoint(
            root,
            company,
            owner,
            (planning, assessment),
            "assessing",
            Some(0),
            &json!({"id":assessment}),
        )?;
        if check_stopping(app, root, company, owner, planning, assessment)? {
            return repair::checkpoint(
                root,
                company,
                owner,
                (planning, assessment),
                "stopped",
                Some(0),
                &Value::Null,
            );
        }
        crate::architecture_review::assess(
            app,
            root,
            company,
            owner,
            planning,
            assessment,
            admission["review_request"].clone(),
        )
        .await?
    };
    ensure!(
        review["planning_id"] == planning.to_string()
            && review["request"] == admission["review_request"]
            && review["context"]["proposal_sha256"] == bound["proposal_sha256"]
            && review["models"]["policy_sha256"] == admission["policy_sha256"]
            && review["context"]["planning_inputs"]
                == crate::architecture_review::planning_inputs(&session)
            && review["execution_authorized"] == false
            && review["task_accepted"] == false,
        "initial assessment binding changed"
    );
    if check_stopping(app, root, company, owner, planning, assessment)? {
        return repair::checkpoint(
            root,
            company,
            owner,
            (planning, assessment),
            "stopped",
            None,
            &review,
        );
    }
    let continued = repair::command_record(
        &db(root, company, owner)?,
        planning,
        assessment,
        "ceo_continuation_started",
    )?
    .is_some();
    if session["revision"] != admission["review_request"]["expected_revision"] && !continued {
        return repair::checkpoint(
            root,
            company,
            owner,
            (planning, assessment),
            "assessment_inspection_required",
            None,
            &review,
        );
    }
    if !continued
        && matches!(
            review["status"].as_str(),
            Some("review_required" | "staffing_review_required" | "media_plan_review_required")
        )
        && review["review"]["verdict"] == "clarify"
    {
        // Missing owner information is not repaired by inventing an answer or
        // spending the architecture-repair allowance. Validate its native
        // provenance just as the existing repair path does, then wait.
        repair::feedback(
            root,
            company,
            owner,
            planning,
            &review,
            admission["policy_sha256"]
                .as_str()
                .context("intake policy missing")?,
        )?;
        return repair::checkpoint(
            root,
            company,
            owner,
            (planning, assessment),
            "awaiting_owner_input",
            Some(0),
            &review,
        );
    }
    match review["status"].as_str() {
        Some("ready_for_owner_review") => {
            crate::architecture_review::validate_selected(&review, planning, admission["review_request"]["expected_revision"].as_u64().unwrap(), &session["proposal"], serde_json::from_value(review["recommendation"]["architecture"].clone())?)?;
            ensure!(session["revision"] == admission["review_request"]["expected_revision"], "accepted initial assessment is stale");
            repair::checkpoint(root, company, owner, (planning, assessment), "ready_for_owner_review", Some(0), &review)
        }
        Some("review_required" | "staffing_review_required" | "media_plan_review_required") if admission["maximum_repairs"].as_u64().is_some_and(|n| n > 0) => {
            repair::operation(app, root, company, owner, planning, &json!({"op":"continue","expected_revision":admission["review_request"]["expected_revision"],"assessment_id":assessment})).await
        }
        Some("review_required" | "staffing_review_required" | "media_plan_review_required") => repair::checkpoint(root, company, owner, (planning, assessment), "repair_allowance_exhausted", Some(0), &review),
        Some("missing_capability") => repair::checkpoint(root, company, owner, (planning, assessment), "missing_capability", Some(0), &review),
        _ => repair::checkpoint(root, company, owner, (planning, assessment), "assessment_inspection_required", Some(0), &review),
    }
}

#[cfg(test)]
mod tests;
