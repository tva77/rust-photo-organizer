#![forbid(unsafe_code)]
#![allow(clippy::redundant_closure)]
#![allow(clippy::print_literal)]

use crate::error::{ForgError, Result};
use crate::output::RunSummary;
use crate::pipeline::{FileRecord, FileStatus};
use crate::progress::ProgressTracker;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;
use tokio::fs;
use tokio::sync::Semaphore;
use uuid::Uuid;

pub async fn execute(
    records: &mut Vec<FileRecord>,
    dry_run: bool,
    copy_mode: bool,
    progress: &Arc<ProgressTracker>,
    io_semaphore: Arc<Semaphore>,
) -> Result<RunSummary> {
    let start = Instant::now();
    let total_discovered = records.len();
    let processed = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let skipped = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let errors = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let error_details = Arc::new(tokio::sync::Mutex::new(Vec::new()));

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
        
        skipped.store(total_discovered, std::sync::atomic::Ordering::Relaxed);
    } else {
        // Execute in parallel with controlled I/O concurrency using shared semaphore
        use tokio::task::JoinSet;
        
        let mut join_set = JoinSet::new();
        let mut record_indices = Vec::new();
        
        for (idx, record) in records.iter_mut().enumerate() {
            let sem = Arc::clone(&io_semaphore);
            let prog = Arc::clone(progress);
            let proc = Arc::clone(&processed);
            let skip = Arc::clone(&skipped);
            let err = Arc::clone(&errors);
            let err_details = Arc::clone(&error_details);
            let copy_mode_flag = copy_mode;
            
            let source = record.source.clone();
            let dest = record.dest.clone();
            
            join_set.spawn(async move {
                // Acquire I/O permit
                let _permit = sem.acquire().await.unwrap();
                
                if let Some(ref dest_path) = dest {
                    // OPTIMIZATION #6: Avoid string allocation for progress
                    let filename = source.file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| "unknown".to_string());
                    prog.inc_exec(&filename);
                    
                    // Create parent directory if needed
                    if let Some(parent) = dest_path.parent() {
                        if let Err(e) = fs::create_dir_all(parent).await {
                            return Err((
                                FileStatus::Error, 
                                Some(format!("Failed to create directory: {}", e))
                            ));
                        }
                    }

                    let result = if copy_mode_flag {
                        // Copy mode: always copy
                        copy_file_buffered(&source, dest_path).await
                    } else {
                        // Move mode: try rename first (cheap on same device),
                        // fall back to copy+delete on EXDEV (cross-device)
                        move_file(&source, dest_path).await
                    };

                    match result {
                        Ok(_) => {
                            proc.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            return Ok(if copy_mode_flag { FileStatus::Copied } else { FileStatus::Moved });
                        }
                        Err(e) => {
                            err.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            err_details.lock().await.push(crate::output::FileError {
                                path: source.clone(),
                                reason: e.to_string(),
                            });
                            return Err((FileStatus::Error, Some(e.to_string())));
                        }
                    }
                } else {
                    skip.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    return Ok(FileStatus::Skipped);
                }
            });
            
            record_indices.push(idx);
        }
        
        // Collect results and update records as they complete
        let mut result_map = std::collections::HashMap::new();
        while let Some(result) = join_set.join_next().await {
            if let Ok(task_result) = result {
                // Store result for later mapping back to record
                result_map.insert(result_map.len(), task_result);
            }
        }
        
        // Apply results back to records in order
        for (i, idx) in record_indices.iter().enumerate() {
            if let Some(task_result) = result_map.remove(&i) {
                match task_result {
                    Ok(status) => {
                        records[*idx].status = status;
                    }
                    Err((status, error)) => {
                        records[*idx].status = status;
                        records[*idx].error = error;
                    }
                }
            }
        }
    }
    
    // Extract final counts
    let processed = processed.load(std::sync::atomic::Ordering::Relaxed);
    let skipped = skipped.load(std::sync::atomic::Ordering::Relaxed);
    let errors = errors.load(std::sync::atomic::Ordering::Relaxed);
    let error_details = error_details.lock().await.clone();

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

/// OPTIMIZATION #9: Use tokio::fs::copy which leverages kernel copy mechanisms
/// (reflink on APFS/btrfs, copy_file_range on Linux, CopyFileEx on Windows)
async fn copy_file_buffered(source: &Path, dest: &Path) -> Result<()> {
    // Use atomic write pattern: copy to temp file, then rename
    // This ensures partial copies don't overwrite valid destinations
    let temp_dest = {
        let parent = dest.parent().unwrap_or_else(|| Path::new("."));
        let file_name = dest.file_name().unwrap_or_default();
        let unique_id = Uuid::new_v4();
        parent.join(format!(".{}.{}.tmp", file_name.to_string_lossy(), unique_id))
    };
    
    // Use tokio::fs::copy which delegates to std::fs::copy
    // This uses reflink/copy_file_range/CopyFileEx under the hood
    fs::copy(source, &temp_dest).await.map_err(ForgError::Io)?;
    
    // Rename temp to final destination (atomic on most systems)
    fs::rename(&temp_dest, dest).await.map_err(ForgError::Io)?;
    
    Ok(())
}

/// Move a file: try rename first (cheap on same device),
/// fall back to copy+delete on EXDEV (cross-device move)
async fn move_file(source: &Path, dest: &Path) -> Result<()> {
    match fs::rename(source, dest).await {
        Ok(()) => Ok(()),
        Err(e) => {
            // Check if this is a cross-device error (EXDEV on Unix)
            #[cfg(unix)]
            {
                if e.raw_os_error() == Some(libc::EXDEV) {
                    // Cross-device: copy then delete
                    copy_file_buffered(source, dest).await?;
                    fs::remove_file(source).await.map_err(ForgError::Io)?;
                    return Ok(());
                }
            }
            // On Windows or other errors, try copy+delete as fallback
            #[cfg(not(unix))]
            {
                copy_file_buffered(source, dest).await?;
                fs::remove_file(source).await.map_err(ForgError::Io)?;
                return Ok(());
            }
            Err(ForgError::Io(e))
        }
    }
}
