//! Read-only, host-call-bound views of native inference phase journals. These
//! metadata observations are neither tool results nor completion/token receipts.
use crate::{contracts::ToolContracts, governance, Scope};
use anyhow::{ensure, Context, Result};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub struct Progress {
    pub call_id: Uuid,
    pub source_audit_seq: i64,
    pub actor: String,
    pub tool: String,
    pub model_id: String,
    pub stage: String,
    pub elapsed_ms: u64,
    pub policy_revision: u64,
    pub generated_unverified: bool,
    pub task_completion_established: bool,
}

#[derive(Deserialize)]
struct Record {
    call_id: Uuid,
    actor: String,
    phase: crate::Phase,
    tool: String,
    arguments_sha256: String,
    model_id: String,
    stage: String,
    elapsed_ms: u64,
    policy_revision: u64,
    provider_cost_usd: u64,
}

pub struct Cursor {
    scope: Scope,
    call_id: Uuid,
    arguments: Value,
    arguments_sha256: String,
    approval: String,
    revision: u64,
    after: i64,
    next_stage: usize,
    elapsed_ms: u64,
}

fn authorize(db: &Connection, scope: &Scope, args: &Value) -> Result<(String, u64)> {
    scope.validate()?;
    crate::contracts::EmbeddedContracts.validate("audio_transcribe", args)?;
    let owner: String = db.query_row("SELECT owner FROM company LIMIT 1", [], |r| r.get(0))?;
    ensure!(owner == scope.owner, "native progress owner scope changed");
    let (state, approval): (String, Option<String>) = db.query_row(
        "SELECT state,approval FROM jobs WHERE run_id=?1",
        [scope.run.to_string()],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    ensure!(
        matches!(state.as_str(), "approved" | "running"),
        "native progress job is inactive"
    );
    let policy =
        governance::load(db, &scope.run.to_string())?.context("native progress policy removed")?;
    ensure!(
        scope.phase == crate::Phase::Worker
            && scope.expected_revision.is_none_or(|r| r == policy.revision),
        "native progress phase/epoch changed"
    );
    policy.authorize(&scope.actor, "audio_transcribe", args)?;
    crate::transcription::allowance(db, scope, args["model_id"].as_str().unwrap())?;
    Ok((
        approval.context("native progress approval missing")?,
        policy.revision,
    ))
}

impl Cursor {
    /// Caller supplies its existing scoped connection. No schema, reservation,
    /// approval, tool permission, runtime or inference is created by this view.
    pub fn new(db: &Connection, scope: &Scope, call_id: Uuid, args: &Value) -> Result<Self> {
        ensure!(!call_id.is_nil(), "native progress call identity missing");
        let tx = db.unchecked_transaction()?;
        let (approval, revision) = authorize(&tx, scope, args)?;
        let after = tx.query_row(
            "SELECT COALESCE(MAX(seq),0) FROM audit WHERE run_id=?1",
            [scope.run.to_string()],
            |r| r.get(0),
        )?;
        tx.commit()?;
        Ok(Self {
            scope: scope.clone(),
            call_id,
            arguments: args.clone(),
            arguments_sha256: crate::digest(&serde_json::to_vec(args)?),
            approval,
            revision,
            after,
            next_stage: 0,
            elapsed_ms: 0,
        })
    }
    pub fn complete(&self) -> bool {
        self.next_stage == crate::transcription::STAGES.len()
    }

    pub fn read(&mut self, db: &Connection) -> Result<Vec<Progress>> {
        let tx = db.unchecked_transaction()?;
        let (approval, revision) = authorize(&tx, &self.scope, &self.arguments)?;
        ensure!(
            approval == self.approval && revision == self.revision,
            "native progress authority changed; old phases cannot be revived"
        );
        let ledger: bool = tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='inference_attempt_reservations')",[],|r|r.get(0))?;
        if !ledger {
            return Ok(vec![]);
        }
        let reservation: Option<(String,String)> = tx.query_row("SELECT actor,phase FROM inference_attempt_reservations WHERE run_id=?1 AND call_id=?2",params![self.scope.run.to_string(),self.call_id.to_string()],|r|Ok((r.get(0)?,r.get(1)?))).optional()?;
        let Some((actor, phase)) = reservation else {
            return Ok(vec![]);
        };
        ensure!(
            actor == self.scope.actor && phase == "audio_transcribe",
            "native progress reservation scope mismatch"
        );
        let mut statement = tx.prepare("SELECT seq,body,created FROM audit WHERE run_id=?1 AND kind='native_inference_progress' AND seq>?2 AND json_extract(CASE WHEN json_valid(body) THEN body ELSE '{}' END,'$.call_id')=?3 ORDER BY seq LIMIT 8")?;
        let rows = statement
            .query_map(
                params![
                    self.scope.run.to_string(),
                    self.after,
                    self.call_id.to_string()
                ],
                |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, i64>(2)?,
                    ))
                },
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        drop(statement);
        let (mut next, mut elapsed, mut after) = (self.next_stage, self.elapsed_ms, self.after);
        let mut output = Vec::new();
        for (seq, encoded, timestamp) in rows {
            ensure!(
                encoded.len() <= 4096 && timestamp >= 0,
                "native progress metadata exceeds bounds"
            );
            let row: Record = serde_json::from_str(&encoded)?;
            ensure!(
                row.call_id == self.call_id
                    && row.actor == self.scope.actor
                    && row.phase == self.scope.phase
                    && row.tool == "audio_transcribe"
                    && row.arguments_sha256 == self.arguments_sha256
                    && row.model_id == self.arguments["model_id"]
                    && row.policy_revision == self.revision
                    && row.provider_cost_usd == 0,
                "native progress binding mismatch"
            );
            ensure!(
                crate::transcription::STAGES
                    .get(next)
                    .is_some_and(|s| *s == row.stage)
                    && row.elapsed_ms >= elapsed
                    && row.elapsed_ms <= 180000,
                "native progress sequence invalid"
            );
            next += 1;
            elapsed = row.elapsed_ms;
            after = seq;
            output.push(Progress {
                call_id: self.call_id,
                source_audit_seq: seq,
                actor: row.actor,
                tool: row.tool,
                model_id: row.model_id,
                stage: row.stage,
                elapsed_ms: row.elapsed_ms,
                policy_revision: self.revision,
                generated_unverified: true,
                task_completion_established: false,
            });
        }
        tx.commit()?;
        (self.next_stage, self.elapsed_ms, self.after) = (next, elapsed, after);
        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        service::{
            audit::{AuditSink, SqliteAudit},
            inference_allowance,
        },
        test_support::Fixture,
    };
    use serde_json::json;

    fn fixture() -> (Fixture, Value) {
        let f = Fixture::new();
        let db = f.db();
        let mut policy = governance::load(&db, &f.scope.run.to_string())
            .unwrap()
            .unwrap();
        let old = policy.revision;
        policy.revision += 1;
        for access in [&mut policy.ceilings, &mut policy.grants] {
            access
                .get_mut(&f.scope.actor)
                .unwrap()
                .tools
                .insert("audio_transcribe".into());
        }
        governance::save(&db, &f.scope.run.to_string(), &policy, old).unwrap();
        let models = crate::transcription::models().unwrap();
        let id = models["profiles"][0]["model_id"].clone();
        let intake = json!({"allowed_transcription_models":[id],"transcription_profile_sha256":models["profile_sha256"],"max_model_calls":4});
        freeze(&db, &f.scope, &intake);
        let args = json!({"path":"input.mp4","expected_sha256":"a".repeat(64),"model_id":id,"output":"transcript.json","start_ms":0,"duration_ms":1000});
        (f, args)
    }
    fn freeze(db: &Connection, scope: &Scope, intake: &Value) {
        let encoded = intake.to_string();
        let digest = crate::digest(encoded.as_bytes());
        db.execute(
            "UPDATE jobs SET intake=?1,digest=?2,approval=?3 WHERE run_id=?4",
            params![
                encoded,
                digest,
                json!({"owner":scope.owner,"sha256":digest,"type":"local_operator_approval"})
                    .to_string(),
                scope.run.to_string()
            ],
        )
        .unwrap();
    }
    fn reserve(db: &Connection, scope: &Scope, call: Uuid) {
        let tx = db.unchecked_transaction().unwrap();
        inference_allowance::reserve_in(
            &tx,
            &scope.owner,
            scope.run,
            call,
            (&scope.actor, "audio_transcribe"),
        )
        .unwrap()
        .unwrap();
        tx.commit().unwrap();
    }
    fn row(scope: &Scope, call: Uuid, args: &Value, stage: &str, elapsed: u64) -> Value {
        json!({"call_id":call,"actor":scope.actor,"phase":scope.phase,"tool":"audio_transcribe","arguments_sha256":crate::digest(&serde_json::to_vec(args).unwrap()),"model_id":args["model_id"],"stage":stage,"elapsed_ms":elapsed,"policy_revision":2,"provider_cost_usd":0})
    }
    fn append(db: &Connection, scope: &Scope, value: &Value) {
        SqliteAudit
            .record(db, scope.run, "native_inference_progress", value)
            .unwrap();
    }

    #[test]
    fn observation_is_read_only_and_requires_its_existing_owner_actor_job_and_allowance() {
        let (f, args) = fixture();
        let db = f.db();
        let tables = || {
            db.query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table'",
                [],
                |r| r.get::<_, i64>(0),
            )
            .unwrap()
        };
        let before = tables();
        let mut cursor = Cursor::new(&db, &f.scope, Uuid::new_v4(), &args).unwrap();
        assert!(cursor.read(&db).unwrap().is_empty());
        assert!(!cursor.complete());
        assert_eq!(before, tables());
        assert!(Cursor::new(&db, &f.actor("Reader"), Uuid::new_v4(), &args).is_err());
        for scope in [
            Scope {
                owner: "other".into(),
                ..f.scope.clone()
            },
            Scope {
                run: Uuid::new_v4(),
                ..f.scope.clone()
            },
            Scope {
                phase: crate::Phase::Planner,
                ..f.scope.clone()
            },
        ] {
            assert!(Cursor::new(&db, &scope, Uuid::new_v4(), &args).is_err());
        }
        assert_eq!(
            db.query_row(
                "SELECT COUNT(*) FROM audit WHERE kind='native_inference_progress'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
            0
        );
    }

    #[test]
    fn only_new_reserved_call_phases_are_forwarded_once_and_private_extra_fields_are_discarded() {
        let (f, args) = fixture();
        let db = f.db();
        let call = Uuid::new_v4();
        append(
            &db,
            &f.scope,
            &row(&f.scope, call, &args, "decode_started", 0),
        );
        let mut cursor = Cursor::new(&db, &f.scope, call, &args).unwrap();
        reserve(&db, &f.scope, call);
        append(
            &db,
            &f.scope,
            &row(&f.scope, Uuid::new_v4(), &args, "inference_started", 999),
        );
        let mut first = row(&f.scope, call, &args, "decode_started", 0);
        first["transcript"] = json!("private fixture caption");
        append(&db, &f.scope, &first);
        let a = cursor.read(&db).unwrap();
        assert_eq!(a.len(), 1);
        assert!(!serde_json::to_string(&a).unwrap().contains("private"));
        assert!(cursor.read(&db).unwrap().is_empty());
        assert!(!cursor.complete());
        for (index, stage) in crate::transcription::STAGES.iter().enumerate().skip(1) {
            append(
                &db,
                &f.scope,
                &row(&f.scope, call, &args, stage, index as u64 * 10),
            );
        }
        let b = cursor.read(&db).unwrap();
        assert_eq!(b.len(), 3);
        assert!(cursor.complete());
        assert!(b.iter().all(|p| p.call_id == call
            && p.generated_unverified
            && !p.task_completion_established
            && p.source_audit_seq > a[0].source_audit_seq));
        assert!(cursor.read(&db).unwrap().is_empty());
    }

    #[test]
    fn native_clock_metadata_does_not_enter_the_content_projection_or_relax_privacy_checks() {
        let clock = 1_795_564_639_106_i64;
        assert!(crate::safety::require_persistable(
            &json!({"source_timestamp_ms":clock}).to_string()
        )
        .is_err());
        let (f, args) = fixture();
        let db = f.db();
        let call = Uuid::new_v4();
        let mut cursor = Cursor::new(&db, &f.scope, call, &args).unwrap();
        reserve(&db, &f.scope, call);
        append(
            &db,
            &f.scope,
            &row(&f.scope, call, &args, "decode_started", 0),
        );
        db.execute(
            "UPDATE audit SET created=?1 WHERE kind='native_inference_progress'",
            [clock],
        )
        .unwrap();
        let projected = serde_json::to_string(&cursor.read(&db).unwrap()).unwrap();
        assert!(crate::safety::require_persistable(&projected).is_ok());
        assert!(!projected.contains(&clock.to_string()));
    }

    #[test]
    fn revoked_regranted_or_changed_approval_intake_and_job_cannot_revive_old_phases() {
        for change in [
            "regrant",
            "approval",
            "intake",
            "tampered_intake",
            "state",
            "owner",
        ] {
            let (f, args) = fixture();
            let db = f.db();
            let call = Uuid::new_v4();
            let mut cursor = Cursor::new(&db, &f.scope, call, &args).unwrap();
            reserve(&db, &f.scope, call);
            append(
                &db,
                &f.scope,
                &row(&f.scope, call, &args, "decode_started", 0),
            );
            assert_eq!(cursor.read(&db).unwrap().len(), 1);
            match change {
                "regrant" => {
                    let mut policy = governance::load(&db, &f.scope.run.to_string())
                        .unwrap()
                        .unwrap();
                    let old = policy.revision;
                    policy.revision += 1;
                    let tools = policy.grants.get_mut(&f.scope.actor).unwrap().tools.clone();
                    policy.grants.get_mut(&f.scope.actor).unwrap().tools.clear();
                    governance::save(&db, &f.scope.run.to_string(), &policy, old).unwrap();
                    let old = policy.revision;
                    policy.revision += 1;
                    policy.grants.get_mut(&f.scope.actor).unwrap().tools = tools;
                    governance::save(&db, &f.scope.run.to_string(), &policy, old).unwrap();
                }
                "approval" => {
                    let value: String = db
                        .query_row("SELECT approval FROM jobs", [], |r| r.get(0))
                        .unwrap();
                    let mut value: Value = serde_json::from_str(&value).unwrap();
                    value["changed"] = json!(true);
                    db.execute("UPDATE jobs SET approval=?1", [value.to_string()])
                        .unwrap();
                }
                "intake" => {
                    let encoded: String = db
                        .query_row("SELECT intake FROM jobs", [], |r| r.get(0))
                        .unwrap();
                    let mut intake: Value = serde_json::from_str(&encoded).unwrap();
                    intake["max_model_calls"] = json!(3);
                    freeze(&db, &f.scope, &intake);
                }
                "tampered_intake" => {
                    db.execute("UPDATE jobs SET intake='{}'", []).unwrap();
                }
                "state" => {
                    db.execute("UPDATE jobs SET state='cancelled'", []).unwrap();
                }
                "owner" => {
                    db.execute("UPDATE company SET owner='other'", []).unwrap();
                }
                _ => unreachable!(),
            }
            append(
                &db,
                &f.scope,
                &row(&f.scope, call, &args, "model_loading", 10),
            );
            assert!(cursor.read(&db).is_err(), "{change}");
        }
    }

    #[test]
    fn forged_binding_sequence_time_and_reservation_rows_are_denied_atomically() {
        for patch in [
            json!({"actor":"Reader"}),
            json!({"phase":"planner"}),
            json!({"tool":"image_review"}),
            json!({"arguments_sha256":"b".repeat(64)}),
            json!({"model_id":"unapproved"}),
            json!({"policy_revision":3}),
            json!({"provider_cost_usd":1}),
            json!({"stage":"inference_started"}),
            json!({"elapsed_ms":180001}),
            json!({"private":"x".repeat(4096)}),
        ] {
            let (f, args) = fixture();
            let db = f.db();
            let call = Uuid::new_v4();
            let mut cursor = Cursor::new(&db, &f.scope, call, &args).unwrap();
            reserve(&db, &f.scope, call);
            let mut value = row(&f.scope, call, &args, "decode_started", 0);
            value
                .as_object_mut()
                .unwrap()
                .extend(patch.as_object().unwrap().clone());
            append(&db, &f.scope, &value);
            assert!(cursor.read(&db).is_err(), "{patch}");
            assert!(!cursor.complete());
        }
        let (f, args) = fixture();
        let db = f.db();
        let call = Uuid::new_v4();
        let mut cursor = Cursor::new(&db, &f.scope, call, &args).unwrap();
        reserve(&db, &f.scope, call);
        append(
            &db,
            &f.scope,
            &row(&f.scope, call, &args, "decode_started", 10),
        );
        append(
            &db,
            &f.scope,
            &row(&f.scope, call, &args, "model_loading", 9),
        );
        assert!(cursor.read(&db).is_err());
        assert_eq!(cursor.next_stage, 0);
        db.execute(
            "UPDATE inference_attempt_reservations SET actor='Reader'",
            [],
        )
        .unwrap();
        assert!(cursor.read(&db).is_err());
    }
}
