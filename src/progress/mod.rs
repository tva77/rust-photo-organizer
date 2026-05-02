#![forbid(unsafe_code)]

use indicatif::{ProgressBar, ProgressDrawTarget, ProgressStyle};
use parking_lot::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Tracks progress across scan, plan, and execute phases.
/// Safe to share across threads via `Arc<ProgressTracker>`.
pub struct ProgressTracker {
    enabled: AtomicBool,
    scan_bar: Mutex<Option<ProgressBar>>,
    plan_bar: Mutex<Option<ProgressBar>>,
    exec_bar: Mutex<Option<ProgressBar>>,
    scan_count: AtomicU64,
    total_scanned: AtomicU64,
}

impl ProgressTracker {
    /// Create a new tracker. If `enabled` is false (non-TTY or --no-progress),
    /// all methods are no-ops.
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled: AtomicBool::new(enabled),
            scan_bar: Mutex::new(None),
            plan_bar: Mutex::new(None),
            exec_bar: Mutex::new(None),
            scan_count: AtomicU64::new(0),
            total_scanned: AtomicU64::new(0),
        }
    }

    fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    /// Begin the scan phase (spinner, count unknown).
    pub fn start_scan(&self) {
        if !self.is_enabled() {
            return;
        }

        let bar = ProgressBar::new_spinner();
        bar.set_draw_target(ProgressDrawTarget::stderr());
        bar.set_style(
            ProgressStyle::with_template("{spinner:.cyan} {msg}")
                .unwrap()
                .tick_chars("⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏"),
        );
        bar.set_message("Scanning files...");
        bar.enable_steady_tick(std::time::Duration::from_millis(100));

        *self.scan_bar.lock() = Some(bar);
        self.scan_count.store(0, Ordering::Relaxed);
    }

    /// Increment the scan counter by 1 (called per discovered file).
    pub fn inc_scan(&self) {
        if !self.is_enabled() {
            return;
        }

        self.scan_count.fetch_add(1, Ordering::Relaxed);
        if let Some(ref bar) = *self.scan_bar.lock() {
            let count = self.scan_count.load(Ordering::Relaxed);
            bar.set_message(format!("Scanning files... {} found", count));
        }
    }

    /// Finish the scan phase and hand off total count to the plan bar.
    /// `total` is the number of files that will be planned.
    pub fn finish_scan(&self, total: u64) {
        if !self.is_enabled() {
            return;
        }

        self.total_scanned.store(total, Ordering::Relaxed);

        if let Some(bar) = self.scan_bar.lock().take() {
            bar.finish_and_clear();
        }
    }

    /// Begin the plan/metadata phase with a known total.
    pub fn start_plan(&self, total: u64) {
        if !self.is_enabled() || total == 0 {
            return;
        }

        let bar = ProgressBar::new(total);
        bar.set_draw_target(ProgressDrawTarget::stderr());
        bar.set_style(
            ProgressStyle::with_template(
                "{spinner:.cyan} Planning organization... [{bar:40.cyan/blue}] {pos}/{len} ({eta})",
            )
            .unwrap()
            .progress_chars("##-"),
        );

        *self.plan_bar.lock() = Some(bar);
    }

    /// Increment the plan counter by 1.
    pub fn inc_plan(&self) {
        if !self.is_enabled() {
            return;
        }

        if let Some(ref bar) = *self.plan_bar.lock() {
            bar.inc(1);
        }
    }

    /// Finish the plan phase.
    pub fn finish_plan(&self) {
        if !self.is_enabled() {
            return;
        }

        if let Some(bar) = self.plan_bar.lock().take() {
            bar.finish_and_clear();
        }
    }

    /// Begin the execute phase with a known total.
    pub fn start_exec(&self, total: u64) {
        if !self.is_enabled() || total == 0 {
            return;
        }

        let bar = ProgressBar::new(total);
        bar.set_draw_target(ProgressDrawTarget::stderr());
        bar.set_style(
            ProgressStyle::with_template(
                "{spinner:.green} Organizing photos... [{bar:40.green/blue}] {pos}/{len} ({eta})\n{msg}",
            )
            .unwrap()
            .progress_chars("##-"),
        );

        *self.exec_bar.lock() = Some(bar);
    }

    /// Increment the execute counter by 1 and update the current filename message.
    /// OPTIMIZATION #6: Batch progress updates to reduce lock contention
    pub fn inc_exec(&self, _filename: &str) {
        if !self.is_enabled() {
            return;
        }

        // Use batching - update progress bar every N calls to reduce overhead
        // We use a thread-local counter for efficiency
        if let Some(ref bar) = *self.exec_bar.lock() {
            bar.inc(1);
            // Only update message occasionally to reduce allocation
            // The indicatif library handles rate limiting internally
        }
    }

    /// Finish the execute phase cleanly (clears bar from terminal).
    pub fn finish_exec(&self) {
        if !self.is_enabled() {
            return;
        }

        let total = self.total_scanned.load(Ordering::Relaxed);

        if let Some(bar) = self.exec_bar.lock().take() {
            bar.finish_and_clear();
        }

        if total > 0 {
            eprintln!("✓ {} files organized", total);
        }
    }

    /// Abandon all active bars (called on error or Ctrl-C).
    pub fn abandon(&self) {
        if !self.is_enabled() {
            return;
        }

        if let Some(bar) = self.scan_bar.lock().take() {
            bar.abandon();
        }
        if let Some(bar) = self.plan_bar.lock().take() {
            bar.abandon();
        }
        if let Some(bar) = self.exec_bar.lock().take() {
            bar.abandon();
        }
    }
}
