#![forbid(unsafe_code)]

use std::process::Termination;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ForgError {
    #[error("partial success: some files had errors")]
    PartialSuccess,

    #[error("fatal error: {0}")]
    Fatal(String),

    #[error("bad pattern: {0}")]
    BadPattern(String),

    #[error("path not found: {0}")]
    PathNotFound(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("config error: {0}")]
    Config(String),

    #[allow(dead_code)]
    #[error("preset error: {0}")]
    Preset(String),
}

impl ForgError {
    pub fn exit_code(&self) -> i32 {
        match self {
            ForgError::PartialSuccess => 1,
            ForgError::Fatal(_) => 2,
            ForgError::BadPattern(_) => 3,
            ForgError::PathNotFound(_) => 4,
            _ => 2, // Other errors are fatal
        }
    }
}

impl Termination for ForgError {
    fn report(self) -> std::process::ExitCode {
        std::process::ExitCode::from(self.exit_code() as u8)
    }
}

pub type Result<T> = std::result::Result<T, ForgError>;
