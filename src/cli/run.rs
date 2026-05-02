#![forbid(unsafe_code)]
#![allow(clippy::too_many_arguments)]

use crate::config::{Config, ConflictMode};
use crate::error::{ForgError, Result};
use crate::metadata::exif;
use crate::output::{human, json, OutputMode, RunSummary};
use crate::pattern::Pattern;
use crate::pipeline::{discover, executor, plan, FileRecord, FileStatus};
use crate::preset::PresetStore;
use crate::progress::ProgressTracker;
use parking_lot::Mutex;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::Semaphore;

const CHUNK_SIZE: usize = 1000;

pub async fn handle_run(
    source: String,
    dest: Option<String>,
    pattern: Option<String>,
    folder: Option<String>,
    preset: Option<String>,
    dry_run: bool,
    recursive: bool,
    copy: bool,
    on_conflict: Option<String>,
    threads: Option<usize>,
    io_concurrency: Option<usize>,
    chunk_size: Option<usize>,
    _undo_log: Option<String>,
    no_progress: bool,
) -> Result<()> {
    // Create progress tracker (disabled if --no-progress)
    let progress_enabled = !no_progress;
    let progress = Arc::new(ProgressTracker::new(progress_enabled));
    
    // Load config
    let config = Config::load()?;

    // Load preset if specified
    let (pattern_override, folder_override, dest_override, conflict_override) = if let Some(preset_name) = preset {
        let preset = PresetStore::load(&preset_name)
            .map_err(|e| ForgError::PathNotFound(format!("Failed to load preset '{}': {}", preset_name, e)))?;
        (Some(preset.pattern), Some(preset.folder), preset.dest, preset.on_conflict)
    } else {
        (None, None, None, None)
    };

    // Set thread count if specified (before any rayon usage)
    if let Some(n) = threads {
        if n > 0 {
            rayon::ThreadPoolBuilder::new()
                .num_threads(n)
                .build_global()
                .map_err(|e| ForgError::Fatal(format!("Failed to set thread count: {}", e)))?;
        }
    }

    // Resolve destination (preset > CLI > config > current dir)
    let dest = dest_override
        .or(dest)
        .map(|d| expand_tilde(&d))
        .unwrap_or_else(|| std::env::current_dir().unwrap().to_string_lossy().to_string());

    let dest_path = PathBuf::from(&dest);
    if !dest_path.exists() {
        return Err(ForgError::PathNotFound(format!("Destination not found: {}", dest)));
    }

    // Resolve source
    let source_path = PathBuf::from(&source);
    if !source_path.exists() {
        return Err(ForgError::PathNotFound(format!("Source not found: {}", source)));
    }

    // Discover files
    progress.start_scan();
    let files = discover::discover(&source_path, recursive, &progress)?;
    let total_files = files.len() as u64;
    progress.finish_scan(total_files);
    if files.is_empty() {
        eprintln!("No supported image files found in source directory");
        return Ok(());
    }

    // OPTIMIZATION #5: Parse patterns ONCE before chunk loop (not per-chunk)
    let pattern_str = pattern_override
        .or(pattern)
        .unwrap_or_else(|| config.default_pattern.clone());
    let folder_str = folder_override
        .or(folder)
        .unwrap_or_else(|| config.default_folder.clone());

    let filename_pattern = Arc::new(Pattern::parse(&pattern_str)?);
    let folder_pattern = Arc::new(Pattern::parse(&folder_str)?);

    // Resolve conflict mode (preset > CLI > config)
    let conflict_mode = if let Some(cm) = conflict_override {
        cm
    } else if let Some(oc) = on_conflict {
        parse_conflict_mode(&oc)?
    } else {
        ConflictMode::default()
    };

    // Process files in chunks for constant memory usage
    let chunk_size = chunk_size.unwrap_or(CHUNK_SIZE);
    let io_limit = io_concurrency.unwrap_or(4);

    // OPTIMIZATION #2 & #3: Use tokio semaphore for efficient I/O limiting
    // and pipelined processing for better throughput
    let io_semaphore = Arc::new(Semaphore::new(io_limit));
    let start_time = Instant::now();

    // Accumulators for final summary (thread-safe)
    let total_processed = Arc::new(Mutex::new(0usize));
    let total_skipped = Arc::new(Mutex::new(0usize));
    let total_errors = Arc::new(Mutex::new(0usize));
    let all_error_details = Arc::new(Mutex::new(Vec::new()));
    let all_records = Arc::new(Mutex::new(Vec::new()));

    // OPTIMIZATION #5: Pipelined chunk processing with overlapping phases
    // Use channels to decouple metadata extraction, planning, and execution
    // This allows chunk N+1 metadata to run while chunk N is executing
    let (tx_metadata, mut rx_metadata) = tokio::sync::mpsc::channel(2);
    let (tx_plan, mut rx_plan) = tokio::sync::mpsc::channel(2);
    
    let total_chunks = (files.len() + chunk_size - 1) / chunk_size;
    
    // Spawn metadata extraction task
    let metadata_task = {
        let files = files.clone();
        let progress = Arc::clone(&progress);
        tokio::spawn(async move {
            for (chunk_idx, chunk) in files.chunks(chunk_size).enumerate() {
                if total_chunks > 1 {
                    eprintln!("Extracting metadata for chunk {}/{} ({} files)...",
                        chunk_idx + 1, total_chunks, chunk.len());
                }
                let chunk: Vec<PathBuf> = chunk.iter().cloned().collect();
                progress.start_plan(chunk.len() as u64);
                let records = process_chunk_metadata_rayon(chunk, Arc::clone(&progress));
                progress.finish_plan();
                let _ = tx_metadata.send((chunk_idx, records)).await;
            }
        })
    };
    
    // Spawn planning task
    let planning_task = {
        let filename_pattern = filename_pattern.clone();
        let folder_pattern = folder_pattern.clone();
        let dest_path = dest_path.clone();
        let conflict_mode = conflict_mode.clone();
        let tx_plan = tx_plan;
        tokio::spawn(async move {
            while let Some((chunk_idx, mut records)) = rx_metadata.recv().await {
                if let Err(e) = plan::build_plan(&mut records, &filename_pattern, &folder_pattern, &dest_path, conflict_mode.clone()) {
                    eprintln!("Error planning chunk {}: {}", chunk_idx, e);
                    continue;
                }
                let _ = tx_plan.send((chunk_idx, records)).await;
            }
        })
    };
    
    // Main execution loop: consume planned chunks and execute
    while let Some((_chunk_idx, mut records)) = rx_plan.recv().await {
        let files_to_process = records.iter().filter(|r| r.status != FileStatus::Error).count() as u64;
        progress.start_exec(files_to_process);
        
        let summary = executor::execute(
            &mut records, 
            dry_run, 
            copy, 
            &progress, 
            Arc::clone(&io_semaphore)
        ).await?;
        
        progress.finish_exec();

        // Accumulate results
        *total_processed.lock() += summary.processed;
        *total_skipped.lock() += summary.skipped;
        *total_errors.lock() += summary.errors;
        all_error_details.lock().extend(summary.error_details);
        all_records.lock().extend(records);
    }
    
    // Wait for background tasks to complete
    let _ = metadata_task.await;
    let _ = planning_task.await;

    // Build final summary
    let duration_secs = start_time.elapsed().as_secs_f64();
    let throughput = if duration_secs > 0.0 {
        (*total_processed.lock() as f64 / duration_secs) * 60.0
    } else {
        0.0
    };

    let final_summary = RunSummary {
        total_discovered: total_files as usize,
        processed: *total_processed.lock(),
        skipped: *total_skipped.lock(),
        errors: *total_errors.lock(),
        dry_run,
        duration_secs,
        throughput_files_per_min: throughput,
        error_details: all_error_details.lock().clone(),
    };

    // Output summary
    match config.output {
        OutputMode::Human => human::print_summary(&final_summary),
        OutputMode::Json => json::print_summary(&final_summary, &all_records.lock()),
    }

    // Return appropriate exit code
    if final_summary.errors > 0 {
        progress.abandon();
        Err(ForgError::PartialSuccess)
    } else {
        Ok(())
    }
}

/// OPTIMIZATION #4: Process metadata in parallel with rayon (CPU-bound EXIF parsing)
/// Uses the global rayon thread pool configured by --threads
fn process_chunk_metadata_rayon(
    chunk: Vec<PathBuf>,
    progress: Arc<ProgressTracker>,
) -> Vec<FileRecord> {
    use rayon::prelude::*;
    
    chunk.into_par_iter()
        .map(|path| {
            progress.inc_plan();
            
            let mut record = FileRecord::new(path.clone());
            
            // Extract metadata synchronously (blocking I/O in rayon thread pool)
            match exif::extract_exif(&path) {
                Ok(metadata) => record.metadata = Some(metadata),
                Err(e) => {
                    record.status = FileStatus::Error;
                    record.error = Some(e.to_string());
                }
            }
            
            record
        })
        .collect()
}

/// Process chunk metadata with async I/O limiting (legacy, kept for compatibility)
#[allow(dead_code)]
async fn process_chunk_metadata(
    chunk: Vec<PathBuf>,
    io_semaphore: Arc<Semaphore>,
    progress: Arc<ProgressTracker>,
) -> Vec<FileRecord> {
    use tokio::task::JoinSet;
    
    let mut join_set = JoinSet::new();
    let mut records = Vec::with_capacity(chunk.len());
    
    for path in chunk {
        let sem = Arc::clone(&io_semaphore);
        let prog = Arc::clone(&progress);
        
        join_set.spawn(async move {
            // Acquire I/O permit
            let _permit = sem.acquire().await.unwrap();
            
            prog.inc_plan();
            
            let mut record = FileRecord::new(path.clone());
            
            // Extract metadata with async file I/O
            match exif::extract_exif_async(&path).await {
                Ok(metadata) => record.metadata = Some(metadata),
                Err(e) => {
                    record.status = FileStatus::Error;
                    record.error = Some(e.to_string());
                }
            }
            
            // Permit is automatically released when _permit is dropped
            record
        });
    }
    
    // Collect all results as they complete
    while let Some(result) = join_set.join_next().await {
        records.push(result.unwrap());
    }
    
    records
}

fn expand_tilde(path: &str) -> String {
    if path.starts_with('~') {
        if let Ok(home) = std::env::var("HOME") {
            return path.replacen('~', &home, 1);
        }
    }
    path.to_string()
}

fn parse_conflict_mode(s: &str) -> Result<ConflictMode> {
    match s {
        "overwrite" => Ok(ConflictMode::Overwrite),
        "rename" => Ok(ConflictMode::Rename),
        "skip" => Ok(ConflictMode::Skip),
        _ => Err(ForgError::BadPattern(format!("Invalid conflict mode: {}", s))),
    }
}
