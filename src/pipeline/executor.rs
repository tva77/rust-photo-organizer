#![forbid(unsafe_code)]
#![allow(clippy::redundant_closure)]
#![allow(clippy::print_literal)]

use crate::error::{ForgError, Result};
use crate::output::RunSummary;
use crate::pipeline::{FileRecord, FileStatus};
use crate::progress::ProgressTracker;
use rayon::prelude::*;
use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

pub fn execute(records: &mut Vec<FileRecord>, dry_run: bool, copy_mode: bool, progress: &Arc<ProgressTracker>) -> Result<RunSummary> {
    let start = Instant::now();
    let total_discovered = records.len();
    let mut processed = 0;
    let mut skipped = 0;
    let mut errors = 0;
    let mut error_details = Vec::new();

    if dry_run {
        // Print diff table
        println!("Dry run - planned operations:");
        println!("{:<50} -> {}", "Source", "Destination");
        println!("{}", "-".repeat(100));
        for record in records.iter() {
            if let Some(ref dest) = record.dest {
                println!("{:<50} -> {}", record.source.display(), dest.display());
            }
        }
        
        // Mark all as skipped for dry run
        for record in records.iter_mut() {
            record.status = FileStatus::Skipped;
        }
        
        skipped = total_discovered;
    } else {
        // Execute in parallel
        records.par_iter_mut().for_each(|record| {
            if let Some(ref dest) = record.dest {
                progress.inc_exec(&record.source.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "unknown".to_string()));
                // Create parent directory if needed
                if let Some(parent) = dest.parent() {
                    if let Err(e) = fs::create_dir_all(parent) {
                        record.status = FileStatus::Error;
                        record.error = Some(format!("Failed to create directory: {}", e));
                        return;
                    }
                }

                // Check if same device
                let same_device = is_same_device(&record.source, dest);

                let result = if copy_mode {
                    // Copy mode
                    copy_file(&record.source, dest)
                } else if same_device {
                    // Same device: use rename
                    rename_file(&record.source, dest)
                } else {
                    // Cross-device: copy then delete
                    copy_file(&record.source, dest).and_then(|_| {
                        fs::remove_file(&record.source)
                            .map_err(|e| ForgError::Io(e))
                    })
                };

                match result {
                    Ok(_) => {
                        record.status = if copy_mode { FileStatus::Copied } else { FileStatus::Moved };
                    }
                    Err(e) => {
                        record.status = FileStatus::Error;
                        record.error = Some(e.to_string());
                    }
                }
            } else {
                record.status = FileStatus::Skipped;
            }
        });

        // Count results
        for record in records.iter() {
            match record.status {
                FileStatus::Moved | FileStatus::Copied => processed += 1,
                FileStatus::Skipped => skipped += 1,
                FileStatus::Error => {
                    errors += 1;
                    if let Some(ref error) = record.error {
                        error_details.push(crate::output::FileError {
                            path: record.source.clone(),
                            reason: error.clone(),
                        });
                    }
                }
                FileStatus::Pending => {}
            }
        }
    }

    let duration_secs = start.elapsed().as_secs_f64();
    let throughput_files_per_min = if duration_secs > 0.0 {
        (processed as f64 / duration_secs) * 60.0
    } else {
        0.0
    };

    Ok(RunSummary {
        total_discovered,
        processed,
        skipped,
        errors,
        dry_run,
        duration_secs,
        throughput_files_per_min,
        error_details,
    })
}

fn is_same_device(source: &Path, dest: &Path) -> bool {
    // This is a simplified check - in production you'd compare device IDs
    // For now, assume cross-device if paths are on different roots
    source.ancestors().any(|p| p == dest) || dest.ancestors().any(|p| p == source)
}

fn rename_file(source: &Path, dest: &Path) -> Result<()> {
    fs::rename(source, dest).map_err(ForgError::Io)
}

fn copy_file(source: &Path, dest: &Path) -> Result<()> {
    // Atomic write: write to temp file first, then rename
    let temp_dest = dest.with_extension("tmp");
    
    fs::copy(source, &temp_dest).map_err(ForgError::Io)?;
    
    // Rename temp to final destination (atomic on most systems)
    fs::rename(&temp_dest, dest).map_err(ForgError::Io)?;
    
    Ok(())
}
