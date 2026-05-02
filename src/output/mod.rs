pub mod human;
pub mod json;

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OutputMode {
    Human,
    Json,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunSummary {
    pub total_discovered: usize,
    pub processed: usize,
    pub skipped: usize,
    pub errors: usize,
    pub dry_run: bool,
    pub duration_secs: f64,
    pub throughput_files_per_min: f64,
    pub error_details: Vec<FileError>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileError {
    pub path: PathBuf,
    pub reason: String,
}
