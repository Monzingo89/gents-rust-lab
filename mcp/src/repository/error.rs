use super::Operation;
use rusqlite::{ffi, Error, ErrorCode};
use std::fmt;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    NotFound,
    DuplicateKey,
    Constraint,
    Busy,
    Connection,
    Decode,
    Other,
}
#[derive(Debug)]
pub struct RepositoryError {
    pub table: &'static str,
    pub operation: Operation,
    pub kind: ErrorKind,
    source: Error,
}
impl RepositoryError {
    pub fn new(table: &'static str, operation: Operation, source: Error) -> Self {
        let kind = match &source {
            Error::QueryReturnedNoRows => ErrorKind::NotFound,
            Error::SqliteFailure(error, _)
                if matches!(
                    error.extended_code,
                    ffi::SQLITE_CONSTRAINT_UNIQUE
                        | ffi::SQLITE_CONSTRAINT_PRIMARYKEY
                        | ffi::SQLITE_CONSTRAINT_ROWID
                ) =>
            {
                ErrorKind::DuplicateKey
            }
            Error::SqliteFailure(error, _) => match error.code {
                ErrorCode::ConstraintViolation => ErrorKind::Constraint,
                ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked => ErrorKind::Busy,
                ErrorCode::CannotOpen
                | ErrorCode::SystemIoFailure
                | ErrorCode::NotADatabase
                | ErrorCode::DatabaseCorrupt
                | ErrorCode::ReadOnly
                | ErrorCode::PermissionDenied => ErrorKind::Connection,
                _ => ErrorKind::Other,
            },
            Error::FromSqlConversionFailure(..)
            | Error::IntegralValueOutOfRange(..)
            | Error::Utf8Error(..)
            | Error::InvalidColumnType(..) => ErrorKind::Decode,
            _ => ErrorKind::Other,
        };
        Self {
            table,
            operation,
            kind,
            source,
        }
    }
    pub fn database_error(&self) -> &Error {
        &self.source
    }
}
impl fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "repository {:?} on {} failed ({:?})",
            self.operation, self.table, self.kind
        )
    }
}
impl std::error::Error for RepositoryError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}
