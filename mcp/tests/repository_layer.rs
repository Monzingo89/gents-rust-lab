mod support;
use gents_local_mcp::repository::{
    entities::{AuditEntry, BindingArtifact, BindingSource, NewAudit},
    Engine, ErrorKind, Mapping, Observation, Observer, Upsert,
};
use rusqlite::{Connection, Row, ToSql};
use std::sync::{Arc, Mutex};
fn source(path: &str) -> BindingSource {
    BindingSource {
        run_id: "run".into(),
        policy_revision: 1,
        path: path.into(),
        actor: "Worker".into(),
        tool: "integer_arithmetic".into(),
        arguments_sha256: "args".into(),
        result_sha256: "result".into(),
        pointer: "/value".into(),
        value_json: "1".into(),
        value_sha256: "hash".into(),
        created: 1,
    }
}
fn artifact(path: &str) -> BindingArtifact {
    BindingArtifact {
        run_id: "run".into(),
        policy_revision: 1,
        path: path.into(),
        actor: "Worker".into(),
        op: "write".into(),
        arguments_sha256: "args".into(),
        result_sha256: "result".into(),
        artifact_sha256: "hash".into(),
        created: 1,
    }
}
#[test]
fn two_real_entities_share_insert_upsert_and_scoped_lookup() {
    let f = support::Fixture::new();
    let db = f.db();
    let engine = Engine::default();
    let sources = engine.repository::<BindingSource>(&db);
    let artifacts = engine.repository::<BindingArtifact>(&db);
    assert_eq!(sources.insert(&source("a")).unwrap(), source("a"));
    assert_eq!(artifacts.insert(&artifact("a")).unwrap(), artifact("a"));
    let duplicate = sources.insert(&source("a")).unwrap_err();
    assert_eq!(duplicate.kind, ErrorKind::DuplicateKey);
    assert!(matches!(
        duplicate.database_error(),
        rusqlite::Error::SqliteFailure(..)
    ));
    let mut new_source = source("a");
    new_source.actor = "different actor".into();
    new_source.tool = "different tool".into();
    new_source.pointer = "/different".into();
    new_source.value_json = "2".into();
    new_source.result_sha256 = "next".into();
    new_source.created = 2;
    let persisted = sources.upsert(&new_source).unwrap();
    assert_eq!(persisted.actor, "Worker");
    assert_eq!(persisted.tool, "integer_arithmetic");
    assert_eq!(persisted.pointer, "/value");
    assert_eq!(persisted.value_json, "2");
    assert_eq!(persisted.created, 2);
    assert_eq!(
        sources.require(&("run".into(), 1, "a".into())).unwrap(),
        persisted
    );
    assert!(sources
        .get(&("foreign-run".into(), 1, "a".into()))
        .unwrap()
        .is_none());
    assert!(sources
        .get(&("run".into(), 2, "a".into()))
        .unwrap()
        .is_none());
    assert_eq!(
        sources
            .require(&("run".into(), 2, "a".into()))
            .unwrap_err()
            .kind,
        ErrorKind::NotFound
    );
    let mut changed = artifact("a");
    changed.actor = "other".into();
    changed.artifact_sha256 = "new hash".into();
    let saved = artifacts.upsert(&changed).unwrap();
    assert_eq!(saved.actor, "Worker");
    assert_eq!(saved.artifact_sha256, "new hash");
    changed.op = "read".into();
    assert_eq!(artifacts.upsert(&changed).unwrap().op, "read");
    assert_eq!(
        artifacts
            .require(&("run".into(), 1, "a".into(), "write".into()))
            .unwrap()
            .actor,
        "Worker"
    );
    assert_eq!(sources.upsert(&source("new")).unwrap(), source("new"));
}
#[test]
fn third_actual_mapping_returns_generated_audit_id_and_rolls_back_with_both_entities() {
    let f = support::Fixture::new();
    let mut db = f.db();
    let engine = Engine::default();
    let tx = db.transaction().unwrap();
    engine
        .repository::<BindingSource>(&tx)
        .insert(&source("rollback"))
        .unwrap();
    engine
        .repository::<BindingArtifact>(&tx)
        .upsert(&artifact("rollback"))
        .unwrap();
    let id = engine
        .repository::<AuditEntry>(&tx)
        .insert(&NewAudit {
            run_id: "run".into(),
            kind: "fixture".into(),
            body: "{}".into(),
            created: 1,
        })
        .unwrap();
    assert!(id > 0);
    assert_eq!(
        tx.query_row("SELECT seq FROM audit WHERE kind='fixture'", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        id
    );
    assert!(!tx.is_autocommit());
    tx.rollback().unwrap();
    assert!(engine
        .repository::<BindingSource>(&db)
        .get(&("run".into(), 1, "rollback".into()))
        .unwrap()
        .is_none());
    assert!(engine
        .repository::<BindingArtifact>(&db)
        .get(&("run".into(), 1, "rollback".into(), "write".into()))
        .unwrap()
        .is_none());
    assert_eq!(
        db.query_row("SELECT count(*) FROM audit WHERE kind='fixture'", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
}
#[derive(Default)]
struct Recorder(Mutex<Vec<Observation>>);
impl Observer for Recorder {
    fn observe(&self, event: Observation) {
        self.0.lock().unwrap().push(event);
    }
}
#[test]
fn instrumentation_and_errors_are_shared_without_logging_values_or_hiding_failures() {
    let f = support::Fixture::new();
    let db = f.db();
    let observer = Arc::new(Recorder::default());
    let engine = Engine::observed(observer.clone());
    let repository = engine.repository::<BindingSource>(&db);
    let mut input = source("private/path");
    input.value_json = "private body".into();
    repository.insert(&input).unwrap();
    let error = repository.insert(&input).unwrap_err();
    assert_eq!(error.kind, ErrorKind::DuplicateKey);
    let log = format!("{:?}", observer.0.lock().unwrap());
    assert!(!log.contains("private"));
    assert!(!error.to_string().contains("private"));
    assert_eq!(observer.0.lock().unwrap().len(), 2);
    db.execute_batch("DROP TABLE mcp_binding_sources_v1")
        .unwrap();
    assert_eq!(
        repository
            .get(&("run".into(), 1, "path".into()))
            .unwrap_err()
            .kind,
        ErrorKind::Other
    );
}
// A fourth mapping lives entirely outside the repository engine. Rust fields
// distinguish SQL NULL; the declared update set distinguishes omitted fields.
struct Nullable;
impl Mapping for Nullable {
    type Input = (i64, Option<String>, String);
    type Record = Self::Input;
    const TABLE: &'static str = "nullable";
    const COLUMNS: &'static [&'static str] = &["id", "note", "value"];
    const RETURNING: &'static [&'static str] = Self::COLUMNS;
    fn values(input: &Self::Input) -> Vec<&dyn ToSql> {
        vec![&input.0, &input.1, &input.2]
    }
    fn decode(row: &Row<'_>) -> rusqlite::Result<Self::Record> {
        Ok((row.get(0)?, row.get(1)?, row.get(2)?))
    }
}
impl Upsert for Nullable {
    const CONFLICT: &'static [&'static str] = &["id"];
    const UPDATE: &'static [&'static str] = &["note"];
}
#[test]
fn explicit_null_omitted_updates_and_database_constraints_remain_distinct() {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch("CREATE TABLE nullable(id INTEGER PRIMARY KEY,note TEXT,value TEXT NOT NULL CHECK(length(value)>0))").unwrap();
    let engine = Engine::default();
    let repository = engine.repository::<Nullable>(&db);
    repository
        .insert(&(1, Some("keep".into()), "original".into()))
        .unwrap();
    assert_eq!(
        repository.upsert(&(1, None, "replacement".into())).unwrap(),
        (1, None, "original".into())
    );
    assert_eq!(
        repository.insert(&(2, None, "".into())).unwrap_err().kind,
        ErrorKind::Constraint
    );
    assert_eq!(
        repository
            .insert(&(1, None, "valid".into()))
            .unwrap_err()
            .kind,
        ErrorKind::DuplicateKey
    );
    db.execute_batch("CREATE UNIQUE INDEX unique_note ON nullable(note)")
        .unwrap();
    repository
        .insert(&(2, Some("unique".into()), "second".into()))
        .unwrap();
    // A conflict on another unique key is not consumed by ON CONFLICT(id).
    assert_eq!(
        repository
            .upsert(&(1, Some("unique".into()), "valid".into()))
            .unwrap_err()
            .kind,
        ErrorKind::DuplicateKey
    );
    assert_eq!(
        db.query_row("SELECT note FROM nullable WHERE id=1", [], |row| row
            .get::<_, Option<String>>(0))
            .unwrap(),
        None
    );
}
#[test]
fn atomic_upsert_handles_competing_connections_without_check_then_insert() {
    let f = support::Fixture::new();
    drop(f.db());
    let path = f.root.join("data/companies/fixture/brain.sqlite3");
    let barrier = Arc::new(std::sync::Barrier::new(2));
    let threads = (0..2)
        .map(|n| {
            let path = path.clone();
            let barrier = barrier.clone();
            std::thread::spawn(move || {
                let db = Connection::open(path).unwrap();
                db.busy_timeout(std::time::Duration::from_secs(2)).unwrap();
                let engine = Engine::default();
                let repo = engine.repository::<BindingSource>(&db);
                barrier.wait();
                for i in 0..10 {
                    let mut value = source("race");
                    value.value_json = format!("{n}:{i}");
                    repo.upsert(&value).unwrap();
                }
            })
        })
        .collect::<Vec<_>>();
    for thread in threads {
        thread.join().unwrap();
    }
    assert_eq!(
        f.db()
            .query_row(
                "SELECT count(*) FROM mcp_binding_sources_v1 WHERE path='race'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
        1
    );
}
#[test]
fn busy_read_only_and_commit_rejection_do_not_turn_into_missing_or_success() {
    let f = support::Fixture::new();
    let mut db = f.db();
    let other = f.db();
    other.busy_timeout(std::time::Duration::ZERO).unwrap();
    let engine = Engine::default();
    let tx = db
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .unwrap();
    assert_eq!(
        engine
            .repository::<BindingSource>(&other)
            .insert(&source("busy"))
            .unwrap_err()
            .kind,
        ErrorKind::Busy
    );
    tx.rollback().unwrap();
    let path = f.root.join("data/companies/fixture/brain.sqlite3");
    let read_only =
        Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    assert_eq!(
        engine
            .repository::<BindingSource>(&read_only)
            .insert(&source("readonly"))
            .unwrap_err()
            .kind,
        ErrorKind::Connection
    );
    // RETURNING must be stepped through SQLITE_DONE. Otherwise a rejected
    // autocommit could be mistaken for a successful persisted record.
    db.commit_hook(Some(|| true)).unwrap();
    assert_eq!(
        engine
            .repository::<BindingSource>(&db)
            .insert(&source("rejected commit"))
            .unwrap_err()
            .kind,
        ErrorKind::Constraint
    );
    db.commit_hook(None::<fn() -> bool>).unwrap();
    assert!(engine
        .repository::<BindingSource>(&db)
        .get(&("run".into(), 1, "rejected commit".into()))
        .unwrap()
        .is_none());
}
#[test]
fn startup_injected_engine_is_used_by_real_memory_and_audit_services() {
    use gents_local_mcp::{service::audit::SqliteAudit, Registry};
    let f = support::Fixture::new();
    let observer = Arc::new(Recorder::default());
    let engine = Engine::observed(observer.clone());
    let registry = Registry::with_audit_and_repository(
        Arc::new(SqliteAudit::with_repository(engine.clone())),
        engine,
    );
    let receipt = registry
        .call(
            &f.authority,
            &f.scope,
            "memory_append",
            serde_json::json!({"kind":"fact","body":"bounded fixture"}),
        )
        .unwrap();
    assert_eq!(receipt["receipt"]["status"], "completed");
    let events = observer.0.lock().unwrap();
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].table, "mcp_memory");
    assert_eq!(events[1].table, "audit");
    assert!(events.iter().all(|e| e.error.is_none()));
}
#[test]
fn values_are_bound_even_when_they_look_like_sql_identifiers_or_statements() {
    let f = support::Fixture::new();
    let db = f.db();
    let engine = Engine::default();
    let repository = engine.repository::<BindingSource>(&db);
    let value = source("'; DROP TABLE audit; --");
    assert_eq!(repository.insert(&value).unwrap(), value);
    assert!(repository
        .get(&(value.run_id, 1, value.path))
        .unwrap()
        .is_some());
    assert!(db.prepare("SELECT seq FROM audit").is_ok());
}
#[test]
fn task_sources_use_shared_scoped_delete_and_do_not_delete_another_subject() {
    use gents_local_mcp::repository::entities::TaskSource;
    let mut db = Connection::open_in_memory().unwrap();
    let tx = db.transaction().unwrap();
    let engine = Engine::default();
    gents_local_mcp::task_engine::Repository::with_persistence(&tx, engine.clone()).unwrap();
    let repository = engine.repository::<TaskSource>(&tx);
    for subject in ["one", "two"] {
        repository
            .upsert(&TaskSource {
                tenant: "tenant".into(),
                subject: subject.into(),
                id: "same-id".into(),
                body: "{}".into(),
                sha256: "hash".into(),
            })
            .unwrap();
    }
    assert_eq!(
        repository
            .delete(&("foreign-tenant".into(), "one".into(), "same-id".into()))
            .unwrap(),
        0
    );
    assert_eq!(
        repository
            .delete(&("tenant".into(), "one".into(), "same-id".into()))
            .unwrap(),
        1
    );
    assert!(repository
        .get(&("tenant".into(), "two".into(), "same-id".into()))
        .unwrap()
        .is_some());
    tx.rollback().unwrap();
}
#[test]
fn native_not_null_constraints_and_corrupt_row_decode_remain_failures() {
    use gents_local_mcp::repository::entities::RustReadback;
    let f = support::Fixture::new();
    let db = f.db();
    let engine = Engine::default();
    // Same declared schema as rust_verification::install, with no changed gate.
    db.execute_batch("CREATE TABLE rust_source_readbacks(run_id TEXT NOT NULL,policy_revision INTEGER NOT NULL,actor TEXT NOT NULL,path TEXT NOT NULL,source_sha256 TEXT NOT NULL,arguments_sha256 TEXT NOT NULL,result_sha256 TEXT NOT NULL,PRIMARY KEY(run_id,policy_revision,actor,path))").unwrap();
    assert_eq!(
        engine
            .repository::<RustReadback>(&db)
            .upsert(&RustReadback {
                run_id: "run".into(),
                policy_revision: 1,
                actor: "Worker".into(),
                path: None,
                source_sha256: Some("hash".into()),
                arguments_sha256: "args".into(),
                result_sha256: "result".into()
            })
            .unwrap_err()
            .kind,
        ErrorKind::Constraint
    );
    let sources = engine.repository::<BindingSource>(&db);
    sources.insert(&source("corrupt")).unwrap();
    db.execute(
        "UPDATE mcp_binding_sources_v1 SET created='bad integer'",
        [],
    )
    .unwrap();
    assert_eq!(
        sources
            .get(&("run".into(), 1, "corrupt".into()))
            .unwrap_err()
            .kind,
        ErrorKind::Decode
    );
}
#[test]
fn native_cache_replacement_preserves_delete_cascades_and_trigger_semantics() {
    use gents_local_mcp::repository::entities::{RetrievalCache, TaskAnswer};
    let mut db = Connection::open_in_memory().unwrap();
    db.execute_batch("PRAGMA foreign_keys=ON; PRAGMA recursive_triggers=ON;")
        .unwrap();
    let engine = Engine::default();
    let tx = db.transaction().unwrap();
    gents_local_mcp::task_engine::Repository::with_persistence(&tx, engine.clone()).unwrap();
    tx.execute_batch("CREATE TABLE cache_children(tenant TEXT,subject TEXT,key TEXT,FOREIGN KEY(tenant,subject,key) REFERENCES task_answers_v1(tenant,subject,key) ON DELETE CASCADE);
        CREATE TABLE replacement_deletes(count INTEGER); INSERT INTO replacement_deletes VALUES(0);
        CREATE TRIGGER record_cache_delete AFTER DELETE ON task_answers_v1 BEGIN UPDATE replacement_deletes SET count=count+1; END;").unwrap();
    let answers = engine.repository::<TaskAnswer>(&tx);
    let mut value = TaskAnswer {
        tenant: "tenant".into(),
        subject: "owner".into(),
        key: "answer".into(),
        body: "original".into(),
        sha256: "hash".into(),
        created: 1,
        expires: 100,
    };
    assert_eq!(answers.replace(&value).unwrap(), value);
    tx.execute(
        "INSERT INTO cache_children VALUES('tenant','owner','answer')",
        [],
    )
    .unwrap();
    value.body = "replacement".into();
    value.created = 2;
    assert_eq!(answers.replace(&value).unwrap(), value);
    assert_eq!(
        tx.query_row("SELECT count(*) FROM cache_children", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        0
    );
    assert_eq!(
        tx.query_row("SELECT count FROM replacement_deletes", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        1
    );
    let retrieval = engine.repository::<RetrievalCache>(&tx);
    let mut cache = RetrievalCache {
        tenant: "tenant".into(),
        subject: "owner".into(),
        key: "retrieval".into(),
        body: "[]".into(),
        sha256: "first".into(),
        expires: 100,
    };
    retrieval.replace(&cache).unwrap();
    cache.sha256 = "second".into();
    cache.expires = 200;
    assert_eq!(retrieval.replace(&cache).unwrap(), cache);
    assert!(!tx.is_autocommit());
    tx.rollback().unwrap();
}
