#![forbid(unsafe_code)]

pub mod discover;
pub mod executor;
pub mod plan;

use crate::metadata::FileMetadata;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum FileStatus {
    Pending,
    Moved,
    Copied,
    Skipped,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileRecord {
    pub source: PathBuf,
    pub metadata: Option<FileMetadata>,
    pub dest: Option<PathBuf>,
    pub status: FileStatus,
    pub error: Option<String>,
}

impl FileRecord {
    pub fn new(source: PathBuf) -> Self {
        FileRecord {
            source,
            metadata: None,
            dest: None,
            status: FileStatus::Pending,
            error: None,
        }
    }
}
