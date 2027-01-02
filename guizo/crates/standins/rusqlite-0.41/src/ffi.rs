// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The error of SQLite itself.

use std::ffi::c_int;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorCode {
    InternalMalfunction,
    PermissionDenied,
    OperationAborted,
    DatabaseBusy,
    DatabaseLocked,
    OutOfMemory,
    ReadOnly,
    OperationInterrupted,
    SystemIoFailure,
    DatabaseCorrupt,
    NotFound,
    DiskFull,
    CannotOpen,
    FileLockingProtocolFailed,
    SchemaChanged,
    TooBig,
    ConstraintViolation,
    TypeMismatch,
    ApiMisuse,
    NoLargeFileSupport,
    AuthorizationForStatementDenied,
    ParameterOutOfRange,
    NotADatabase,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Error {
    pub code: ErrorCode,
    pub extended_code: c_int,
}

impl Error {
    pub fn new(result_code: c_int) -> Error {
        // The numbers are the primary result codes of SQLite.
        let code = match result_code & 0xff {
            2 => ErrorCode::InternalMalfunction,
            3 => ErrorCode::PermissionDenied,
            4 => ErrorCode::OperationAborted,
            5 => ErrorCode::DatabaseBusy,
            6 => ErrorCode::DatabaseLocked,
            7 => ErrorCode::OutOfMemory,
            8 => ErrorCode::ReadOnly,
            9 => ErrorCode::OperationInterrupted,
            10 => ErrorCode::SystemIoFailure,
            11 => ErrorCode::DatabaseCorrupt,
            12 => ErrorCode::NotFound,
            13 => ErrorCode::DiskFull,
            14 => ErrorCode::CannotOpen,
            15 => ErrorCode::FileLockingProtocolFailed,
            17 => ErrorCode::SchemaChanged,
            18 => ErrorCode::TooBig,
            19 => ErrorCode::ConstraintViolation,
            20 => ErrorCode::TypeMismatch,
            21 => ErrorCode::ApiMisuse,
            22 => ErrorCode::NoLargeFileSupport,
            23 => ErrorCode::AuthorizationForStatementDenied,
            25 => ErrorCode::ParameterOutOfRange,
            26 => ErrorCode::NotADatabase,
            _ => ErrorCode::Unknown,
        };
        Error { code, extended_code: result_code }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = rusqlite_rustc::code_text(self.extended_code);
        write!(f, "Error code {}: {text}", self.extended_code)
    }
}

impl std::error::Error for Error {}
