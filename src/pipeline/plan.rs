#![forbid(unsafe_code)]
#![allow(clippy::ptr_arg)]
#![allow(clippy::needless_borrow)]
#![allow(clippy::let_and_return)]

use crate::config::ConflictMode;
use crate::error::Result;
use crate::metadata::FileMetadata;
use crate::pattern::{Pattern, TokenResolver};
use crate::pipeline::{FileRecord, FileStatus};
use std::collections::HashSet;
use std::path::PathBuf;

pub fn build_plan(
    records: &mut Vec<FileRecord>,
    pattern: &Pattern,
    folder_pattern: &Pattern,
    dest: &PathBuf,
    conflict_mode: ConflictMode,
) -> Result<()> {
    use rayon::prelude::*;
    
    // OPTIMIZATION #10: Parallelize destination resolution (independent per record)
    // Phase 1: Resolve all destinations in parallel
    let resolved_dests: Vec<std::result::Result<PathBuf, String>> = records
        .par_iter()
        .map(|record| {
            let mut resolver = TokenResolver::new();
            let default_metadata = FileMetadata::default();
            let metadata = record.metadata.as_ref().unwrap_or(&default_metadata);
            
            // Resolve folder pattern
            let folder_path = resolver
                .resolve(folder_pattern, metadata, &record.source, dest)
                .map_err(|e| format!("Failed to resolve folder: {}", e))?;

            let full_dest = dest.join(&folder_path);

            // Resolve filename pattern
            let filename = resolver
                .resolve(pattern, metadata, &record.source, &full_dest)
                .map_err(|e| format!("Failed to resolve filename: {}", e))?;

            Ok(full_dest.join(&filename))
        })
        .collect();
    
    // Phase 2: Handle conflicts serially (requires mutable state)
    let mut used_destinations: HashSet<PathBuf> = HashSet::with_capacity(records.len());
    
    for (record, resolved_dest) in records.iter_mut().zip(resolved_dests.iter()) {
        let dest_path = match resolved_dest {
            Ok(path) => path.clone(),
            Err(e) => {
                record.status = FileStatus::Error;
                record.error = Some(e.clone());
                continue;
            }
        };

        // Handle conflicts
        let final_dest = if used_destinations.contains(&dest_path) {
            match conflict_mode {
                ConflictMode::Skip => {
                    record.status = FileStatus::Skipped;
                    record.error = Some("Destination already exists".to_string());
                    continue;
                }
                ConflictMode::Overwrite => dest_path.clone(),
                ConflictMode::Rename => {
                    let renamed = find_available_name(&dest_path, &used_destinations);
                    renamed
                }
            }
        } else {
            dest_path.clone()
        };

        record.dest = Some(final_dest.clone());
        used_destinations.insert(final_dest);
    }

    Ok(())
}

fn find_available_name(dest: &PathBuf, used: &HashSet<PathBuf>) -> PathBuf {
    let mut counter = 1;
    loop {
        let stem = dest.file_stem().unwrap().to_string_lossy().to_string();
        let ext = dest.extension().and_then(|e| e.to_str()).unwrap_or("");
        let parent = dest.parent().unwrap();
        
        let new_name = format!("{}_{}.{}", stem, counter, ext);
        let new_path = parent.join(&new_name);
        
        if !used.contains(&new_path) {
            return new_path;
        }
        
        counter += 1;
    }
}
