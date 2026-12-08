//! Owner-requested, journal-backed strategic repair. Existing native turn and
//! assessment records own dispatch; this module cannot approve or execute a job.
use super::*;
use rusqlite::OptionalExtension;
use std::sync::atomic::Ordering;

const MESSAGE: &str = "Reconsider the retained independent architecture feedback and prior unverified proposal against the original complete task. Preserve every original acceptance criterion and owner constraint. Choose sufficient agents, local models, capabilities and ordering through the existing policy. Feedback is advice, not a new requirement or grant. Return a complete revised proposal; do not claim execution or acceptance.";
pub(super) const MAX_REPAIRS: u64 = 2;

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Binding {
    pub id: Uuid,
    pub sha256: String,
}
impl Binding {
    pub(super) fn validate(&self) -> Result<()> {
        ensure!(
            !self.id.is_nil() && gents_local_mcp::service::integrity::is_sha256(&self.sha256),
            "invalid retained review binding"
        );
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(tag = "op", deny_unknown_fields)]
enum Command {
    #[serde(rename = "repair")]
    Repair {
        expected_revision: u64,
        assessment_id: Uuid,
    },
    #[serde(rename = "continue")]
    Continue {
        expected_revision: u64,
        assessment_id: Uuid,
    },
    #[serde(rename = "stop_continuation")]
    Stop { assessment_id: Uuid },
}

fn digest(value: &Value) -> Result<String> {
    crate::company_factory::digest(value)
}
fn requirements(session: &Value) -> Value {
    json!(requirement_messages(session)
        .map(|m| json!({"role":"user","message":m["message"]}))
        .collect::<Vec<_>>())
}
pub(super) fn contract(session: &Value) -> Value {
    let mut frozen = json!({"requirements":requirements(session)});
    for field in [
        "task_request",
        "planning_mode",
        "planning_constraints",
        "source_inputs",
        "source_files",
        "owned_component_catalog",
        "owned_invocations",
        "owned_argument_data",
        "accepted_owned_selection",
    ] {
        frozen[field] = session[field].clone();
    }
    // Keep retained legacy continuation hashes stable. The new optional
    // protocol is frozen only in conversations that actually selected it.
    if let Some(mode) = session.get("initial_planning") {
        frozen["initial_planning"] = mode.clone();
    }
    frozen
}
pub(super) fn audit(db: &Connection, planning: Uuid, kind: &str, body: &Value) -> Result<()> {
    db.execute(
        "INSERT INTO audit(run_id,kind,body,created) VALUES(?1,?2,?3,?4)",
        params![
            planning.to_string(),
            kind,
            body.to_string(),
            crate::now_ms() as i64
        ],
    )?;
    Ok(())
}
pub(super) fn command_record(
    db: &Connection,
    planning: Uuid,
    assessment: Uuid,
    kind: &str,
) -> Result<Option<Value>> {
    let mut query=db.prepare("SELECT body FROM audit WHERE run_id=?1 AND kind=?2 AND json_extract(body,'$.assessment_id')=?3 ORDER BY seq")?;
    let rows = query
        .query_map(
            params![planning.to_string(), kind, assessment.to_string()],
            |r| r.get::<_, String>(0),
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    ensure!(rows.len() <= 1, "ambiguous strategic continuation command");
    rows.first()
        .map(|s| serde_json::from_str(s).map_err(Into::into))
        .transpose()
}
pub(super) fn stopped(
    root: &Path,
    company: &str,
    owner: &str,
    planning: Uuid,
    assessment: Uuid,
) -> Result<bool> {
    Ok(command_record(
        &db(root, company, owner)?,
        planning,
        assessment,
        "ceo_continuation_stop_requested",
    )?
    .is_some())
}

pub(super) fn feedback(
    root: &Path,
    company: &str,
    owner: &str,
    planning: Uuid,
    source: &Value,
    policy: &str,
) -> Result<Value> {
    let revision = source["request"]["expected_revision"]
        .as_u64()
        .context("review revision missing")?;
    ensure!(
        source["planning_id"] == planning.to_string(),
        "review belongs to another planning session"
    );
    let feedback = crate::architecture_review::repair_feedback(
        root,
        company,
        owner,
        planning,
        revision,
        &source["context"]["proposal"],
        policy,
    )?
    .context("current native negative architecture feedback required")?;
    ensure!(
        feedback["assessment_id"] == source["id"],
        "requested review was superseded"
    );
    Ok(feedback)
}

enum Prepared {
    Dispatch(Value),
    Recorded { session: Value, revision: u64 },
}
fn prepare(
    root: &Path,
    company: &str,
    owner: &str,
    planning: Uuid,
    source: &Value,
    policy: &str,
) -> Result<Prepared> {
    let feedback = feedback(root, company, owner, planning, source, policy)?;
    let assessment: Uuid = serde_json::from_value(source["id"].clone())?;
    let revision = source["request"]["expected_revision"]
        .as_u64()
        .context("review revision missing")?;
    let session = read(root, company, owner, planning)?;
    let db = db(root, company, owner)?;
    let mut query=db.prepare("SELECT body FROM audit WHERE run_id=?1 AND kind='ceo_planning_started' AND json_extract(body,'$.repair_assessment.id')=?2 ORDER BY seq")?;
    let rows = query
        .query_map(params![planning.to_string(), assessment.to_string()], |r| {
            r.get::<_, String>(0)
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    ensure!(rows.len() <= 1, "review repair was admitted more than once");
    if let Some(row) = rows.first() {
        let admitted: Value = serde_json::from_str(row)?;
        ensure!(
            admitted["revision"] == revision + 1
                && admitted["repair_assessment"]["sha256"] == feedback["assessment_sha256"]
                && session["revision"].as_u64().is_some_and(|r| r > revision),
            "retained repair identity changed"
        );
        return Ok(Prepared::Recorded {
            session,
            revision: revision + 1,
        });
    }
    ensure!(
        session["status"] == "ready"
            && session["revision"] == revision
            && session["proposal"] == source["context"]["proposal"]
            && requirements(&session) == source["context"]["user_brief"],
        "review differs from the current owner requirements or ready revision"
    );
    ensure!(revision < 9, "planning revision allowance exhausted");
    Ok(Prepared::Dispatch(
        json!({"expected_revision":revision,"message_kind":"planning_repair","message":MESSAGE,"repair_assessment":{"id":assessment,"sha256":feedback["assessment_sha256"]}}),
    ))
}

async fn apply(
    app: &crate::Shared,
    root: &Path,
    company: &str,
    owner: &str,
    planning: Uuid,
    source: &Value,
    policy: &str,
) -> Result<(Value, u64)> {
    match prepare(root, company, owner, planning, source, policy)? {
        Prepared::Recorded { session, revision } => Ok((session, revision)),
        Prepared::Dispatch(input) => {
            let revision = input["expected_revision"]
                .as_u64()
                .context("repair revision missing")?
                + 1;
            Ok((
                turn(app, root, company, owner, planning, &input).await?,
                revision,
            ))
        }
    }
}

pub(super) fn assessment_id(
    planning: Uuid,
    initial: Uuid,
    source: Uuid,
    revision: u64,
) -> Result<Uuid> {
    let hash = digest(&json!([
        "ceo-continuation/v1",
        planning,
        initial,
        source,
        revision
    ]))?;
    Ok(Uuid::parse_str(&hash[..32])?)
}
pub(super) fn existing_assessment(
    root: &Path,
    company: &str,
    owner: &str,
    id: Uuid,
) -> Result<bool> {
    let db = db(root, company, owner)?;
    let installed: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE name='architecture_assessments')",
        [],
        |r| r.get(0),
    )?;
    if !installed {
        return Ok(false);
    }
    Ok(db
        .query_row(
            "SELECT 1 FROM architecture_assessments WHERE id=?1",
            [id.to_string()],
            |_| Ok(()),
        )
        .optional()?
        .is_some())
}
pub(super) fn checkpoint(
    root: &Path,
    company: &str,
    owner: &str,
    ids: (Uuid, Uuid),
    status: &str,
    repairs: Option<u64>,
    review: &Value,
) -> Result<Value> {
    let (planning, initial) = ids;
    let state = json!({"assessment_id":initial,"status":status,"repairs":repairs,"latest_assessment":review.get("id"),"execution_authorized":false,"task_accepted":false,"scope":"Retained strategic planning checkpoint only. Model reviews do not approve or execute a task; in-flight native replies cannot be replayed."});
    let db = db(root, company, owner)?;
    let prior:Option<String>=db.query_row("SELECT body FROM audit WHERE run_id=?1 AND kind='ceo_continuation_checkpoint' AND json_extract(body,'$.assessment_id')=?2 ORDER BY seq DESC LIMIT 1",params![planning.to_string(),initial.to_string()],|r|r.get(0)).optional()?;
    if prior.as_deref() != Some(state.to_string().as_str()) {
        audit(&db, planning, "ceo_continuation_checkpoint", &state)?;
    }
    let mut session = read(root, company, owner, planning)?;
    session["continuation"] = state;
    session["architecture_assessment"] = review.clone();
    Ok(session)
}

pub(super) fn start(
    root: &Path,
    company: &str,
    owner: &str,
    planning: Uuid,
    source: &Value,
    config: &crate::Config,
    policy: &str,
) -> Result<Value> {
    let revision = source["request"]["expected_revision"]
        .as_u64()
        .context("review revision missing")?;
    let initial = serde_json::from_value(source["id"].clone())?;
    let source_feedback = feedback(root, company, owner, planning, source, policy)?;
    ensure!(
        (1..9).contains(&revision),
        "continuation revision allowance exhausted"
    );
    let config = digest(&json!(config))?;
    let current = read(root, company, owner, planning)?;
    let start = {
        let mut db = db(root, company, owner)?;
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let prior = command_record(&tx, planning, initial, "ceo_continuation_started")?;
        let start = if let Some(prior) = prior {
            prior
        } else {
            ensure!(
                (1..9).contains(&revision)
                    && current["revision"] == revision
                    && current["status"] == "ready",
                "continuation needs a current ready revision with remaining allowance"
            );
            let start = json!({"version":1,"assessment_id":initial,"source_sha256":source_feedback["assessment_sha256"],"expected_revision":revision,"maximum_repairs":MAX_REPAIRS.min(9-revision),"contract_sha256":digest(&contract(&current))?,"config_sha256":config,"policy_sha256":policy,"execution_authorized":false});
            audit(&tx, planning, "ceo_continuation_started", &start)?;
            start
        };
        ensure!(
            start["version"] == 1
                && start["expected_revision"] == revision
                && start["source_sha256"] == source_feedback["assessment_sha256"]
                && start["contract_sha256"] == digest(&contract(&current))?
                && start["config_sha256"] == config
                && start["policy_sha256"] == policy
                && start["execution_authorized"] == false,
            "frozen continuation inputs or configuration changed"
        );
        tx.commit()?;
        start
    };
    Ok(start)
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
        // Stop between bounded phases. This does not pretend that a native
        // response already in flight has been cancelled or its usage observed.
        let mut db = db(root, company, owner)?;
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        ensure!(
            command_record(&tx, planning, assessment_id, "ceo_continuation_started")?.is_some(),
            "continuation command missing"
        );
        if command_record(
            &tx,
            planning,
            assessment_id,
            "ceo_continuation_stop_requested",
        )?
        .is_none()
        {
            audit(
                &tx,
                planning,
                "ceo_continuation_stop_requested",
                &json!({"assessment_id":assessment_id,"inflight_may_continue":true,"execution_authorized":false}),
            )?;
        }
        tx.commit()?;
        return checkpoint(
            root,
            company,
            owner,
            (planning, assessment_id),
            "stop_requested",
            None,
            &Value::Null,
        );
    }
    let (revision, initial, continuous) = match command {
        Command::Repair {
            expected_revision,
            assessment_id,
        } => (expected_revision, assessment_id, false),
        Command::Continue {
            expected_revision,
            assessment_id,
        } => (expected_revision, assessment_id, true),
        Command::Stop { .. } => unreachable!(),
    };
    // The initial review's existing OS controller fence also serializes repair
    // commands. Ordinary turns retain their SQL revision/state admission.
    let _lease = crate::workflow::ControllerLease::acquire(root, company, owner, initial)?;
    let _foreground = app.office.foreground();
    let policy = app
        .config
        .planning_model_policy
        .as_ref()
        .context("owner-listed native planning policy required")?
        .digest()?;
    let initial_review = crate::architecture_review::read(root, company, owner, initial)?;
    ensure!(
        initial_review["request"]["expected_revision"] == revision,
        "continuation revision differs from source review"
    );
    feedback(root, company, owner, planning, &initial_review, &policy)?;
    if !continuous {
        let (session, _) = apply(
            app,
            root,
            company,
            owner,
            planning,
            &initial_review,
            &policy,
        )
        .await?;
        return Ok(session);
    }
    let start = start(
        root,
        company,
        owner,
        planning,
        &initial_review,
        &app.config,
        &policy,
    )?;
    let maximum = start["maximum_repairs"]
        .as_u64()
        .filter(|n| *n > 0 && *n <= MAX_REPAIRS && *n <= 9 - revision)
        .context("invalid remaining continuation allowance")?;
    let mut source = initial_review;
    for used in 0..maximum {
        ensure!(
            !app.shutting_down.load(Ordering::Relaxed),
            "planner stopping; inspect retained continuation before resume"
        );
        if stopped(root, company, owner, planning, initial)? {
            return checkpoint(
                root,
                company,
                owner,
                (planning, initial),
                "stopped",
                None,
                &source,
            );
        }
        let session = read(root, company, owner, planning)?;
        ensure!(
            digest(&contract(&session))? == start["contract_sha256"],
            "owner contract changed during continuation"
        );
        let (_, next) = apply(app, root, company, owner, planning, &source, &policy).await?;
        if stopped(root, company, owner, planning, initial)? {
            return checkpoint(
                root,
                company,
                owner,
                (planning, initial),
                "stopped",
                None,
                &source,
            );
        }
        let session = read(root, company, owner, planning)?;
        let source_id = serde_json::from_value(source["id"].clone())?;
        let review_id = assessment_id(planning, initial, source_id, next)?;
        let review = if existing_assessment(root, company, owner, review_id)? {
            crate::architecture_review::read(root, company, owner, review_id)?
        } else {
            let state = match session["status"].as_str() {
                Some("generating") => Some("pending_planning_inspection"),
                Some("question" | "selection_review") => Some("awaiting_owner_input"),
                Some("failed") => Some("planning_failed"),
                Some("ready") => None,
                _ => Some("planning_inspection_required"),
            };
            if let Some(state) = state {
                return checkpoint(
                    root,
                    company,
                    owner,
                    (planning, initial),
                    state,
                    Some(used + 1),
                    &source,
                );
            }
            ensure!(
                session["revision"] == next,
                "planning revision changed outside this continuation"
            );
            checkpoint(
                root,
                company,
                owner,
                (planning, initial),
                "assessing",
                Some(used + 1),
                &json!({"id":review_id}),
            )?;
            ensure!(
                !app.shutting_down.load(Ordering::Relaxed),
                "planner stopping before assessment; retained intent can be inspected"
            );
            if stopped(root, company, owner, planning, initial)? {
                return checkpoint(
                    root,
                    company,
                    owner,
                    (planning, initial),
                    "stopped",
                    None,
                    &source,
                );
            }
            let mut request = source["request"].clone();
            request["expected_revision"] = json!(next);
            crate::architecture_review::assess(
                app, root, company, owner, planning, review_id, request,
            )
            .await?
        };
        ensure!(
            review["planning_id"] == planning.to_string()
                && review["request"]["expected_revision"] == next
                && review["execution_authorized"] == false
                && review["task_accepted"] == false,
            "continuation assessment binding changed"
        );
        if stopped(root, company, owner, planning, initial)? {
            return checkpoint(
                root,
                company,
                owner,
                (planning, initial),
                "stopped",
                None,
                &review,
            );
        }
        if matches!(
            review["status"].as_str(),
            Some("review_required" | "staffing_review_required" | "media_plan_review_required")
        ) && review["review"]["verdict"] == "clarify"
            && command_record(
                &db(root, company, owner)?,
                planning,
                initial,
                "ceo_intake_started",
            )?
            .is_some_and(|record| record["version"] == 1)
        {
            feedback(root, company, owner, planning, &review, &policy)?;
            return checkpoint(
                root,
                company,
                owner,
                (planning, initial),
                "awaiting_owner_input",
                Some(used + 1),
                &review,
            );
        }
        match review["status"].as_str() {
            Some("ready_for_owner_review") => {
                ensure!(
                    read(root, company, owner, planning)?["revision"] == next,
                    "accepted architecture belongs to an older planning revision"
                );
                return checkpoint(
                    root,
                    company,
                    owner,
                    (planning, initial),
                    "ready_for_owner_review",
                    Some(used + 1),
                    &review,
                );
            }
            Some("review_required" | "staffing_review_required" | "media_plan_review_required") => {
                source = review
            }
            Some("missing_capability") => {
                return checkpoint(
                    root,
                    company,
                    owner,
                    (planning, initial),
                    "missing_capability",
                    Some(used + 1),
                    &review,
                )
            }
            _ => {
                return checkpoint(
                    root,
                    company,
                    owner,
                    (planning, initial),
                    "assessment_inspection_required",
                    Some(used + 1),
                    &review,
                )
            }
        }
    }
    checkpoint(
        root,
        company,
        owner,
        (planning, initial),
        "repair_allowance_exhausted",
        Some(maximum),
        &source,
    )
}

#[cfg(test)]
mod tests;
