use crate::install::InstallError;
use crate::vault::VaultError;
use std::fmt;

/// What kind of problem it was, so a front end can react without reading the message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    /// The input cannot be carried out.
    Invalid,
    /// The vault is locked, or the master password is wrong.
    Denied,
    NotFound,
    /// Something with that name is already there.
    Conflict,
    /// Waiting out the delay after wrong master passwords.
    Throttled,
    /// The computer or the drive could not do it.
    Failed,
}

#[derive(Debug)]
pub struct AppError {
    pub kind: ErrorKind,
    pub message: String,
}

impl AppError {
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub fn invalid(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Invalid, message)
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Conflict, message)
    }

    pub fn failed(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Failed, message)
    }

    pub fn locked() -> Self {
        Self::new(ErrorKind::Denied, "vault is locked")
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl From<VaultError> for AppError {
    fn from(e: VaultError) -> Self {
        let kind = match e {
            VaultError::WrongPasswordOrCorrupt => ErrorKind::Denied,
            VaultError::EntryNotFound(_) => ErrorKind::NotFound,
            VaultError::EntryExists(_) | VaultError::AlreadyExists(_) => ErrorKind::Conflict,
            VaultError::InvalidEntry(_) | VaultError::NotABackup => ErrorKind::Invalid,
            VaultError::TooManyAttempts(_) => ErrorKind::Throttled,
            _ => ErrorKind::Failed,
        };
        Self::new(kind, e.to_string())
    }
}

/// A request that cannot be carried out is a mistake in the input; a failing drive is not.
impl From<InstallError> for AppError {
    fn from(e: InstallError) -> Self {
        let kind = match e {
            InstallError::Rejected(_) => ErrorKind::Invalid,
            InstallError::Failed(_) => ErrorKind::Failed,
        };
        Self::new(kind, e.to_string())
    }
}
