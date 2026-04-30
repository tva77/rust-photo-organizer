#![forbid(unsafe_code)]

use crate::output::RunSummary;
use crate::pipeline::FileRecord;
use serde::{Deserialize, Serialize};
use serde_json;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonReport {
    pub schema_version: String,
    pub summary: RunSummary,
    pub files: Vec<JsonFileRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonFileRecord {
    pub source: String,
    pub dest: Option<String>,
    pub status: String,
    pub error: Option<String>,
}

impl JsonReport {
    pub fn from_records(records: &[FileRecord], summary: RunSummary) -> Self {
        let files = records
            .iter()
            .map(|r| JsonFileRecord {
                source: r.source.to_string_lossy().to_string(),
                dest: r.dest.as_ref().map(|d| d.to_string_lossy().to_string()),
                status: format!("{:?}", r.status),
                error: r.error.clone(),
            })
            .collect();

        JsonReport {
            schema_version: "1".to_string(),
            summary,
            files,
        }
    }
}

pub fn print_summary(summary: &RunSummary, records: &[FileRecord]) {
    let report = JsonReport::from_records(records, summary.clone());
    println!("{}", serde_json::to_string_pretty(&report).unwrap());
}

// Legacy function for backward compatibility
#[allow(dead_code)]
pub fn print_summary_only(summary: &RunSummary) {
    println!("{}", serde_json::to_string_pretty(summary).unwrap());
}
