//! Owner-scoped advisory records; pending inference never expires into replay.
use super::*;
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};

pub struct SqliteJournal {
    db: Connection,
    id: Uuid,
    planning: Option<Uuid>,
}
fn install(db: &Connection) -> Result<()> {
    db.execute_batch("CREATE TABLE IF NOT EXISTS architecture_assessments(id TEXT PRIMARY KEY,planning_id TEXT NOT NULL,state TEXT NOT NULL,body TEXT NOT NULL,sha256 TEXT NOT NULL);")?;
    Ok(())
}
fn stored(db: &Connection, id: Uuid) -> Result<Option<Value>> {
    let row: Option<(String, String)> = db
        .query_row(
            "SELECT body,sha256 FROM architecture_assessments WHERE id=?1",
            [id.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    row.map(|(body, sha)| {
        ensure!(
            gents_local_mcp::digest(body.as_bytes()) == sha,
            "architecture record integrity failed"
        );
        Ok(serde_json::from_str(&body)?)
    })
    .transpose()
}
pub fn read(root: &Path, company: &str, owner: &str, id: Uuid) -> Result<Value> {
    let db = crate::company::connect(root, company, owner, false)?;
    install(&db)?;
    stored(&db, id)?.context("architecture assessment missing")
}

/// Advisory feedback for an explicit repair of this exact prior proposal.
/// Reads existing records only; no review, model selection or grant is created.
pub fn repair_feedback(
    root: &Path,
    company: &str,
    owner: &str,
    planning: Uuid,
    revision: u64,
    proposal: &Value,
    policy_sha256: &str,
) -> Result<Option<Value>> {
    let db = crate::company::connect(root, company, owner, false)?;
    let installed: bool = db.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='architecture_assessments')", [], |row| row.get(0))?;
    if !installed {
        return Ok(None);
    }
    let hash = crate::company_factory::digest(proposal)?;
    let mut query = db.prepare("SELECT id,state,body,sha256 FROM architecture_assessments WHERE planning_id=?1 AND state IN ('review_required','staffing_review_required','media_plan_review_required','missing_capability','ready_for_owner_review') ORDER BY rowid DESC LIMIT 16")?;
    for row in query.query_map([planning.to_string()], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
        ))
    })? {
        let (id, state, encoded, sha) = row?;
        ensure!(
            gents_local_mcp::digest(encoded.as_bytes()) == sha,
            "architecture feedback record integrity failed"
        );
        let record: Value = serde_json::from_str(&encoded)?;
        ensure!(
            record["id"] == id
                && record["planning_id"] == planning.to_string()
                && record["status"] == state,
            "architecture feedback record identity changed"
        );
        if record["request"]["expected_revision"] != revision
            || record["context"]["proposal_sha256"] != hash
            || record["models"]["policy_sha256"] != policy_sha256
        {
            continue;
        }
        if state == "ready_for_owner_review" {
            return Ok(None);
        }
        ensure!(
            record["context"]["proposal"] == *proposal
                && record["execution_authorized"] == false
                && record["task_accepted"] == false,
            "architecture feedback input or authority changed"
        );
        let available = record["context"]["available_actors"]
            .as_array()
            .context("architecture feedback roster missing")?
            .len();
        let choice: Choice = serde_json::from_value(record["recommendation"].clone())?;
        choice.validate(available)?;
        let review: Review = serde_json::from_value(record["review"].clone())?;
        review.validate(&choice, available)?;
        contracts::requires_coverage(&record["context"])?;
        review.coverage_complete(proposal)?;
        for (role, field) in [("ceo", "recommendation"), ("judge", "review")] {
            ensure!(
                record["receipts"][role]["accepted_protocol"] == true,
                "architecture feedback protocol not accepted"
            );
            let reply: Reply = serde_json::from_value(record["receipts"][role]["reply"].clone())?;
            crate::coordination::validate_receipt(&reply)?;
            ensure!(
                serde_json::from_str::<Value>(&reply.text)? == record[field]
                    && reply
                        .local_execution
                        .as_ref()
                        .and_then(|native| native.task_input_sha256.as_ref())
                        == record["dispatch"][role]["packet_sha256"]
                            .as_str()
                            .map(String::from)
                            .as_ref(),
                "architecture feedback reply or input binding changed"
            );
        }
        ensure!(
            record["models"]["ceo"]["sha256"]
                .as_str()
                .is_some_and(gents_local_mcp::service::integrity::is_sha256)
                && record["models"]["judge"]["sha256"]
                    .as_str()
                    .is_some_and(gents_local_mcp::service::integrity::is_sha256)
                && record["models"]["ceo"]["sha256"] != record["models"]["judge"]["sha256"],
            "architecture feedback needs distinct pinned local weights"
        );
        return Ok(Some(
            json!({"assessment_id":id,"assessment_sha256":sha,"planning_revision":revision,"proposal_sha256":hash,"status":state,"previous_proposal":proposal,"ceo_recommendation":record["recommendation"],"independent_review":record["review"],"plan_review":record["plan_review"],"execution_authorized":false,"authority":"Retained local model opinions and prior unverified proposal for repair only. These are not owner requirements, facts, grants, task acceptance or mandatory staffing. Preserve the original owner criteria and choose the next proposal independently."}),
        ));
    }
    Ok(None)
}

/// One negative review per completed native planning revision. Reassessing an
/// unchanged revision cannot manufacture further failures or permission.
pub fn reviewed_revisions(
    root: &Path,
    company: &str,
    owner: &str,
    planning: Uuid,
    start: u64,
    policy: &crate::planning_models::Policy,
) -> Result<Vec<Value>> {
    let db = crate::company::connect(root, company, owner, false)?;
    let mut query = db.prepare(
        "SELECT body FROM audit WHERE run_id=?1 AND kind='ceo_planning_completed' ORDER BY seq",
    )?;
    let policy_sha = policy.digest()?;
    let mut seen = std::collections::BTreeSet::new();
    let mut calls = std::collections::BTreeSet::new();
    let mut evidence = Vec::new();
    for row in query.query_map([planning.to_string()], |row| row.get::<_, String>(0))? {
        let audit: Value = serde_json::from_str(&row?)?;
        let Some(revision) = audit["revision"]
            .as_u64()
            .filter(|r| *r >= start && *r <= 9)
        else {
            continue;
        };
        if audit["status"] != "ready"
            || audit["planning_model_selection"]["policy_sha256"] != policy_sha
        {
            continue;
        }
        let Some(candidate) = policy.candidates.iter().find(|candidate| {
            audit["planning_model_selection"]["candidate_id"] == candidate.id
                && audit["planning_model_selection"]["weight_sha256"] == candidate.sha256
                && audit["model"] == candidate.model.model
        }) else {
            continue;
        };
        let proposal = &audit["response"]["message"];
        if !proposal.is_object() {
            continue;
        }
        let usage = if audit["usage"].is_object() {
            &audit["usage"]
        } else {
            &audit["response"]["usage"]
        };
        let native = if audit["local_execution"].is_object() {
            &audit["local_execution"]
        } else {
            &audit["response"]["local_execution"]
        };
        let Ok(reply) = serde_json::from_value::<Reply>(
            json!({"text":proposal.to_string(),"usage":usage,"latency_ms":audit["latency_ms"],"local_execution":native}),
        ) else {
            continue;
        };
        if crate::coordination::validate_receipt(&reply).is_err() {
            continue;
        }
        if let Some(feedback) = repair_feedback(
            root,
            company,
            owner,
            planning,
            revision,
            proposal,
            &policy_sha,
        )? {
            let native = reply
                .local_execution
                .as_ref()
                .context("planning receipt missing")?;
            let identity = json!([
                native.backend_pid,
                native.dispatched_at_ms,
                native.received_at_ms,
                native.task_input_sha256
            ])
            .to_string();
            if seen.insert(revision) && calls.insert(identity) {
                evidence.push(json!({"planning_revision":revision,"proposal_sha256":feedback["proposal_sha256"],"assessment_id":feedback["assessment_id"],"assessment_sha256":feedback["assessment_sha256"],"candidate_id":candidate.id,"weight_sha256":candidate.sha256}));
            }
        }
    }
    Ok(evidence)
}
impl SqliteJournal {
    pub fn open(
        root: &Path,
        company: &str,
        owner: &str,
        id: Uuid,
        request: &Request,
    ) -> Result<(Self, Option<Value>)> {
        let db = crate::company::connect(root, company, owner, false)?;
        install(&db)?;
        let previous = stored(&db, id)?;
        if let Some(body) = &previous {
            ensure!(
                body["request"] == json!(request),
                "assessment ID belongs to a different request"
            );
            ensure!(
                !matches!(
                    body["status"].as_str(),
                    Some("pending_ceo" | "pending_judge" | "ceo_received" | "review_received")
                ),
                "unresolved assessment retained; inspect without automatic replay"
            );
        }
        Ok((
            Self {
                db,
                id,
                planning: None,
            },
            previous,
        ))
    }
    pub fn bind(&mut self, planning: Uuid, body: &Value) -> Result<()> {
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let count: i64 = tx.query_row(
            "SELECT COUNT(*) FROM architecture_assessments WHERE planning_id=?1",
            [planning.to_string()],
            |r| r.get(0),
        )?;
        ensure!(
            count < 16,
            "architecture assessment budget exhausted for this planning session"
        );
        let (revision, state): (i64, String) = tx.query_row(
            "SELECT revision,state FROM ceo_planning WHERE id=?1",
            [planning.to_string()],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        ensure!(
            state == "ready"
                && Some(u64::try_from(revision)?) == body["request"]["expected_revision"].as_u64(),
            "planning changed before architecture admission"
        );
        let encoded = body.to_string();
        let sha = gents_local_mcp::digest(encoded.as_bytes());
        tx.execute(
            "INSERT INTO architecture_assessments VALUES(?1,?2,'pending_ceo',?3,?4)",
            params![self.id.to_string(), planning.to_string(), encoded, sha],
        )?;
        tx.commit()?;
        self.planning = Some(planning);
        Ok(())
    }
}
impl JournalPort for SqliteJournal {
    fn save(&mut self, state: &str, body: &Value) -> Result<()> {
        ensure!(
            body["id"] == self.id.to_string()
                && body["status"] == state
                && body["execution_authorized"] == false,
            "architecture journal identity/state changed"
        );
        // Scan untrusted task/model content, not typed native provenance.
        // Millisecond timestamps can satisfy Luhn by accident. Scanning the
        // entire receipt loses observed usage and leaves a dispatched review
        // pending even though inference has returned. Choices are separately
        // schema/receipt validated by run; rejected raw replies are withheld.
        for field in ["context", "recommendation", "review"] {
            if !body[field].is_null() {
                crate::security::require_persistable(&body[field].to_string())?;
            }
        }
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let prior = stored(&tx, self.id)?.context("architecture assessment missing")?;
        for field in ["planning_id", "request", "context", "models"] {
            ensure!(
                body[field] == prior[field],
                "frozen architecture input changed"
            );
        }
        let encoded = body.to_string();
        let sha = gents_local_mcp::digest(encoded.as_bytes());
        tx.execute(
            "UPDATE architecture_assessments SET state=?2,body=?3,sha256=?4 WHERE id=?1",
            params![self.id.to_string(), state, encoded, sha],
        )?;
        let calls: Vec<Value> = ["ceo", "output_judge", "judge"].into_iter().filter(|role| body["dispatch"][role].is_object()).map(|role| {
            let receipt = &body["receipts"][role]["reply"]["local_execution"];
            json!({"agent":role,"model":body["models"][if role=="ceo" {"ceo"} else {"judge"}]["candidate_id"],"requested_at_ms":body["dispatch"][role]["started_at_ms"],"inference":{
                "backend_pid":receipt["backend_pid"],"dispatched_at_ms":receipt["dispatched_at_ms"],"received_at_ms":receipt["received_at_ms"],"finish_reason":receipt["finish_reason"]}})
        }).collect();
        tx.execute("INSERT INTO audit(run_id,kind,body,created) VALUES(?1,'architecture_assessment_checkpoint',?2,?3)",params![self.id.to_string(),json!({"status":state,"body_sha256":sha,"execution_authorized":false,"planning_id":body["planning_id"],"calls":calls}).to_string(),crate::now_ms() as i64])?;
        tx.commit()?;
        Ok(())
    }
    fn current_revision(&self) -> Result<u64> {
        let revision: i64 = self.db.query_row(
            "SELECT revision FROM ceo_planning WHERE id=?1",
            [self
                .planning
                .context("architecture journal not bound")?
                .to_string()],
            |r| r.get(0),
        )?;
        Ok(u64::try_from(revision)?)
    }
}
