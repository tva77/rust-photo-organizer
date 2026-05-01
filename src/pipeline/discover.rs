#![forbid(unsafe_code)]

use crate::error::Result;
use crate::progress::ProgressTracker;
use std::path::PathBuf;
use std::sync::Arc;
use walkdir::{DirEntry, WalkDir};

// Supported image extensions (from research.md §13)
const IMAGE_EXTENSIONS: &[&str] = &[
    "jpg", "jpeg", "jpe", "jfif",
    "cr2", "cr3", "nef", "arw", "orf", "raf", "rw2", "dng",
    "heic", "heif",
    "tif", "tiff",
    "png", "gif", "bmp", "webp",
];

pub fn discover(source: &PathBuf, recursive: bool, progress: &Arc<ProgressTracker>) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    let mut skipped_unknown = 0;

    let walker = if recursive {
        WalkDir::new(source).into_iter()
    } else {
        WalkDir::new(source).max_depth(1).into_iter()
    };

    for entry in walker {
        match entry {
            Ok(entry) => {
                if is_supported_image(&entry) {
                    files.push(entry.path().to_path_buf());
                    progress.inc_scan();
                } else if entry.file_type().is_file() {
                    skipped_unknown += 1;
                }
            }
            Err(_) => continue,
        }
    }

    if skipped_unknown > 0 {
        eprintln!("Skipped {} files with unsupported extensions", skipped_unknown);
    }

    Ok(files)
}

fn is_supported_image(entry: &DirEntry) -> bool {
    if !entry.file_type().is_file() {
        return false;
    }

    // Skip symlinks by default
    if entry.file_type().is_symlink() {
        return false;
    }

    let path = entry.path();
    
    // Skip macOS resource fork metadata files
    if let Some(file_name) = path.file_name() {
        if file_name.to_string_lossy().starts_with("._") {
            return false;
        }
    }

    if let Some(ext) = path.extension() {
        let ext_lower = ext.to_string_lossy().to_lowercase();
        IMAGE_EXTENSIONS.contains(&ext_lower.as_str())
    } else {
        false
    }
}
