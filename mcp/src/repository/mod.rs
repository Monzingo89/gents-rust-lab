//! Typed SQLite operations on the caller's connection/transaction. No pool,
//! schema installation, business decisions, implicit commit, retry or replay.
pub mod entities;
mod error;
pub use error::{ErrorKind, RepositoryError};
use rusqlite::{params_from_iter, Connection, Row, ToSql};
use std::{
    marker::PhantomData,
    sync::Arc,
    time::{Duration, Instant},
};

pub type Result<T> = std::result::Result<T, RepositoryError>;

/// Only first-party Rust mappings supply identifiers. Values are always bound.
/// Input and returned record can differ (for example an audit sequence number).
pub trait Mapping {
    type Input;
    type Record;
    const TABLE: &'static str;
    const COLUMNS: &'static [&'static str];
    const RETURNING: &'static [&'static str];
    fn values(input: &Self::Input) -> Vec<&dyn ToSql>;
    fn decode(row: &Row<'_>) -> rusqlite::Result<Self::Record>;
}
pub trait Upsert: Mapping {
    const CONFLICT: &'static [&'static str];
    const UPDATE: &'static [&'static str];
}
/// Preserve native delete-and-insert replacement semantics separately from upsert.
pub trait Replace: Mapping {}
pub trait Keyed: Mapping {
    type Key;
    const KEY: &'static [&'static str];
    fn key_values(key: &Self::Key) -> Vec<&dyn ToSql>;
}
/// Separate capability: an append-only mapping does not acquire delete.
pub trait Deletable: Keyed {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Insert,
    Upsert,
    Replace,
    Get,
    Require,
    Delete,
}
/// Instrumentation contains no SQL, keys, bodies or parameter values. It is
/// observational only; canonical execution auditing remains in AuditSink.
#[derive(Debug)]
pub struct Observation {
    pub table: &'static str,
    pub operation: Operation,
    pub elapsed: Duration,
    pub error: Option<ErrorKind>,
}
pub trait Observer: Send + Sync {
    fn observe(&self, observation: Observation);
}
#[derive(Clone, Default)]
pub struct Engine {
    observer: Option<Arc<dyn Observer>>,
}
impl Engine {
    pub fn observed(observer: Arc<dyn Observer>) -> Self {
        Self {
            observer: Some(observer),
        }
    }
    pub fn repository<'a, M: Mapping>(&'a self, db: &'a Connection) -> Repository<'a, M> {
        Repository {
            db,
            engine: self,
            mapping: PhantomData,
        }
    }
    fn perform<M: Mapping, T>(
        &self,
        operation: Operation,
        call: impl FnOnce() -> rusqlite::Result<T>,
    ) -> Result<T> {
        let start = Instant::now();
        let result = call().map_err(|source| RepositoryError::new(M::TABLE, operation, source));
        if let Some(observer) = &self.observer {
            observer.observe(Observation {
                table: M::TABLE,
                operation,
                elapsed: start.elapsed(),
                error: result.as_ref().err().map(|e| e.kind),
            });
        }
        result
    }
}
pub struct Repository<'a, M: Mapping> {
    db: &'a Connection,
    engine: &'a Engine,
    mapping: PhantomData<M>,
}
fn identifier(value: &str) -> String {
    assert!(
        !value.is_empty()
            && value.bytes().enumerate().all(|(i, c)| c == b'_'
                || c.is_ascii_alphabetic()
                || (i > 0 && c.is_ascii_digit())),
        "invalid trusted repository identifier"
    );
    format!("\"{value}\"")
}
fn columns(names: &[&str]) -> String {
    names
        .iter()
        .map(|name| identifier(name))
        .collect::<Vec<_>>()
        .join(",")
}
enum InsertMode {
    Add,
    Replace,
}
fn insert_sql<M: Mapping>(mode: InsertMode) -> String {
    assert!(
        !M::COLUMNS.is_empty() && !M::RETURNING.is_empty(),
        "repository mapping needs input and output columns"
    );
    format!(
        "{} INTO {} ({}) VALUES ({})",
        match mode {
            InsertMode::Add => "INSERT",
            InsertMode::Replace => "INSERT OR REPLACE",
        },
        identifier(M::TABLE),
        columns(M::COLUMNS),
        (1..=M::COLUMNS.len())
            .map(|n| format!("?{n}"))
            .collect::<Vec<_>>()
            .join(",")
    )
}
fn predicate<M: Keyed>() -> String {
    assert!(!M::KEY.is_empty(), "repository key cannot be empty");
    M::KEY
        .iter()
        .enumerate()
        .map(|(i, name)| format!("{}=?{}", identifier(name), i + 1))
        .collect::<Vec<_>>()
        .join(" AND ")
}
impl<M: Mapping> Repository<'_, M> {
    pub fn insert(&self, input: &M::Input) -> Result<M::Record> {
        self.write(
            Operation::Insert,
            format!(
                "{} RETURNING {}",
                insert_sql::<M>(InsertMode::Add),
                columns(M::RETURNING)
            ),
            input,
        )
    }
    fn write(&self, operation: Operation, sql: String, input: &M::Input) -> Result<M::Record> {
        self.engine.perform::<M, _>(operation, || {
            self.db
                .prepare_cached(&sql)?
                .query_one(params_from_iter(M::values(input)), M::decode)
        })
    }
}
impl<M: Upsert> Repository<'_, M> {
    pub fn upsert(&self, input: &M::Input) -> Result<M::Record> {
        assert!(
            !M::CONFLICT.is_empty() && !M::UPDATE.is_empty(),
            "upsert requires an explicit conflict target and update set"
        );
        assert!(
            M::CONFLICT
                .iter()
                .chain(M::UPDATE)
                .all(|name| M::COLUMNS.contains(name)),
            "upsert fields must be mapped input columns"
        );
        let updates = M::UPDATE
            .iter()
            .map(|name| {
                let name = identifier(name);
                format!("{name}=excluded.{name}")
            })
            .collect::<Vec<_>>()
            .join(",");
        self.write(
            Operation::Upsert,
            format!(
                "{} ON CONFLICT ({}) DO UPDATE SET {} RETURNING {}",
                insert_sql::<M>(InsertMode::Add),
                columns(M::CONFLICT),
                updates,
                columns(M::RETURNING)
            ),
            input,
        )
    }
}
impl<M: Replace> Repository<'_, M> {
    pub fn replace(&self, input: &M::Input) -> Result<M::Record> {
        self.write(
            Operation::Replace,
            format!(
                "{} RETURNING {}",
                insert_sql::<M>(InsertMode::Replace),
                columns(M::RETURNING)
            ),
            input,
        )
    }
}
impl<M: Keyed> Repository<'_, M> {
    fn lookup(&self, key: &M::Key, operation: Operation) -> Result<M::Record> {
        self.engine.perform::<M, _>(operation, || {
            self.db
                .prepare_cached(&format!(
                    "SELECT {} FROM {} WHERE {}",
                    columns(M::RETURNING),
                    identifier(M::TABLE),
                    predicate::<M>()
                ))?
                .query_one(params_from_iter(M::key_values(key)), M::decode)
        })
    }
    pub fn require(&self, key: &M::Key) -> Result<M::Record> {
        self.lookup(key, Operation::Require)
    }
    pub fn get(&self, key: &M::Key) -> Result<Option<M::Record>> {
        match self.lookup(key, Operation::Get) {
            Ok(value) => Ok(Some(value)),
            Err(error) if error.kind == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }
}
impl<M: Deletable> Repository<'_, M> {
    pub fn delete(&self, key: &M::Key) -> Result<usize> {
        self.engine.perform::<M, _>(Operation::Delete, || {
            self.db
                .prepare_cached(&format!(
                    "DELETE FROM {} WHERE {}",
                    identifier(M::TABLE),
                    predicate::<M>()
                ))?
                .execute(params_from_iter(M::key_values(key)))
        })
    }
}

/// Source identities include extracted persistence, just like shared services.
pub(crate) fn implementation_identity() -> String {
    crate::digest(
        concat!(
            include_str!("mod.rs"),
            include_str!("error.rs"),
            include_str!("entities.rs")
        )
        .as_bytes(),
    )
}
