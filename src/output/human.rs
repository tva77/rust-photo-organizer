#![forbid(unsafe_code)]

use crate::output::RunSummary;
use indicatif::{ProgressBar, ProgressStyle};
use std::io::{self, Write};

pub fn print_summary(summary: &RunSummary) {
    let stderr = io::stderr();
    let mut handle = stderr.lock();

    writeln!(handle, "\nSummary:").unwrap();
    writeln!(handle, "  Total discovered: {}", summary.total_discovered).unwrap();
    writeln!(handle, "  Processed: {}", summary.processed).unwrap();
    writeln!(handle, "  Skipped: {}", summary.skipped).unwrap();
    writeln!(handle, "  Errors: {}", summary.errors).unwrap();
    writeln!(handle, "  Dry run: {}", summary.dry_run).unwrap();
    writeln!(handle, "  Duration: {:.2}s", summary.duration_secs).unwrap();
    writeln!(handle, "  Throughput: {:.0} files/min", summary.throughput_files_per_min).unwrap();

    if !summary.error_details.is_empty() {
        writeln!(handle, "\nErrors:").unwrap();
        for err in &summary.error_details {
            writeln!(handle, "  {}: {}", err.path.display(), err.reason).unwrap();
        }
    }
}

#[allow(dead_code)]
pub fn create_progress_bar(total: usize) -> ProgressBar {
    let bar = ProgressBar::new(total as u64);
    bar.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] [{wide_bar:.cyan/blue}] {pos}/{len} ({eta})")
            .unwrap()
            .progress_chars("#>-"),
    );
    bar
}
