#![forbid(unsafe_code)]
#![allow(clippy::too_many_arguments)]

use crate::config::{Config, ConflictMode};
use crate::error::{ForgError, Result};
use crate::metadata::exif;
use crate::output::{human, json, OutputMode};
use crate::pattern::Pattern;
use crate::pipeline::{discover, executor, plan, FileRecord};
use crate::preset::PresetStore;
use crate::progress::ProgressTracker;
use std::path::PathBuf;
use std::sync::Arc;

pub fn handle_run(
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

    // Set thread count if specified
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

    // Extract metadata for all files (plan phase)
    progress.start_plan(total_files);
    let mut records: Vec<FileRecord> = files
        .into_iter()
        .map(|path| {
            progress.inc_plan();
            let mut record = FileRecord::new(path.clone());
            match exif::extract_exif(&path) {
                Ok(metadata) => record.metadata = Some(metadata),
                Err(e) => {
                    record.status = crate::pipeline::FileStatus::Error;
                    record.error = Some(e.to_string());
                }
            }
            record
        })
        .collect();
    progress.finish_plan();

    // Parse patterns (preset > CLI > config)
    let pattern_str = pattern_override
        .or(pattern)
        .unwrap_or_else(|| config.default_pattern.clone());
    let folder_str = folder_override
        .or(folder)
        .unwrap_or_else(|| config.default_folder.clone());

    let filename_pattern = Pattern::parse(&pattern_str)?;
    let folder_pattern = Pattern::parse(&folder_str)?;

    // Resolve conflict mode (preset > CLI > config)
    let conflict_mode = if let Some(cm) = conflict_override {
        cm
    } else if let Some(oc) = on_conflict {
        parse_conflict_mode(&oc)?
    } else {
        ConflictMode::default()
    };

    // Build plan
    plan::build_plan(&mut records, &filename_pattern, &folder_pattern, &dest_path, conflict_mode)?;

    // Execute
    let files_to_process = records.iter().filter(|r| r.status != crate::pipeline::FileStatus::Error).count() as u64;
    progress.start_exec(files_to_process);
    let summary = executor::execute(&mut records, dry_run, copy, &progress)?;

    // Finish progress and output summary
    progress.finish_exec();
    match config.output {
        OutputMode::Human => human::print_summary(&summary),
        OutputMode::Json => json::print_summary(&summary, &records),
    }

    // Return appropriate exit code
    if summary.errors > 0 {
        progress.abandon();
        Err(ForgError::PartialSuccess)
    } else {
        Ok(())
    }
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
