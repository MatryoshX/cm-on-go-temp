use crate::install::InstallError;
use crate::vault::VaultError;
use std::fmt;

/// Why an action was not carried out, in words the window can show.
#[derive(Debug)]
pub struct AppError {
    pub message: String,
}

impl AppError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    pub fn locked() -> Self {
        Self::new("vault is locked")
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl From<VaultError> for AppError {
    fn from(e: VaultError) -> Self {
        Self::new(e.to_string())
    }
}

impl From<InstallError> for AppError {
    fn from(e: InstallError) -> Self {
        Self::new(e.to_string())
    }
}
