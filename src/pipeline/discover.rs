#![forbid(unsafe_code)]

use crate::error::Result;
use crate::progress::ProgressTracker;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use jwalk::{WalkDir, Parallelism};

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

    // OPTIMIZATION #8: Use Rayon global pool instead of fixed-size new pool
    let walker = WalkDir::new(source)
        .parallelism(Parallelism::RayonDefaultPool {
            busy_timeout: std::time::Duration::from_millis(10),
        })
        .skip_hidden(true);

    let walker = if recursive {
        walker.into_iter()
    } else {
        walker.max_depth(1).into_iter()
    };

    for entry in walker {
        match entry {
            Ok(entry) => {
                if is_supported_image(&entry.path(), &entry.file_type()) {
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

fn is_supported_image(path: &Path, file_type: &std::fs::FileType) -> bool {
    if !file_type.is_file() {
        return false;
    }

    // Skip symlinks by default
    if file_type.is_symlink() {
        return false;
    }

    // Skip macOS resource fork metadata files
    if let Some(file_name) = path.file_name() {
        if file_name.to_string_lossy().starts_with("._") {
            return false;
        }
    }

    if let Some(ext) = path.extension() {
        // OPTIMIZATION #10: Case-insensitive comparison without allocation
        let ext_bytes = ext.as_encoded_bytes();
        IMAGE_EXTENSIONS.iter().any(|&supported| {
            if ext_bytes.len() != supported.len() {
                return false;
            }
            ext_bytes.iter().zip(supported.bytes()).all(|(a, b)| {
                // ASCII case-insensitive comparison
                a.to_ascii_lowercase() == b.to_ascii_lowercase()
            })
        })
    } else {
        false
    }
}
