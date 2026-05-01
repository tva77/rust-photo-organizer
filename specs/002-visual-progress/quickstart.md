# Quickstart: Visual Progress Feedback

**Branch**: `002-visual-progress` | **Date**: 2026-05-01

---

## What's Being Built

A `progress` module (`src/progress/mod.rs`) that wraps `indicatif` and provides a clean 3-phase progress display (scan → plan → execute) for all `forg run` operations.

---

## Integration Steps

### 1. Add the module

Create `src/progress/mod.rs`. Register it in `src/main.rs` as `mod progress;`.

### 2. Wire into `src/cli/run.rs`

```rust
// Determine if progress should be enabled
let progress_enabled = config.output != OutputMode::Json
    || std::io::IsTerminal::is_terminal(&std::io::stderr());
// In practice: always enable if stderr is a TTY; indicatif handles the rest
let tracker = Arc::new(ProgressTracker::new(/*enabled=*/true));

// Phase: Scan
tracker.start_scan();
let files = discover::discover_with_progress(&source_path, recursive, Arc::clone(&tracker))?;
tracker.finish_scan(files.len() as u64);

// Phase: Plan (metadata + path resolution)
tracker.start_plan(files.len() as u64);
// ... existing metadata extraction loop calls tracker.inc_plan() per file ...
tracker.finish_plan();

// Phase: Execute
tracker.start_exec(records.len() as u64);
// ... executor calls tracker.inc_exec(filename) per file ...
tracker.finish_exec();
```

### 3. Update `discover::discover`

Pass an `Arc<ProgressTracker>` and call `tracker.inc_scan()` per discovered file.

### 4. Update `pipeline::executor::execute`

Accept an `Arc<ProgressTracker>` and call `tracker.inc_exec(filename)` inside the `par_iter_mut` closure (thread-safe via `indicatif`'s internal atomics).

### 5. Add `--no-progress` flag to `Commands::Run`

```rust
#[arg(long)]
no_progress: bool,
```

Pass `!no_progress` to `ProgressTracker::new()`.

---

## Display Format

| Phase | Style | Template |
|-------|-------|----------|
| Scan | Spinner | `{spinner} Scanning... {pos} files found` |
| Plan | Bar | `Planning  [{bar:40.cyan/blue}] {pos}/{len}` |
| Execute | Bar | `Organizing [{bar:40.green/blue}] {pos}/{len} · {msg}` |

Final line after `finish_exec`: `"✓ {N} files organized in {elapsed}"` printed via `println!` (not the bar).

---

## Testing

```bash
# Basic smoke test - should see all 3 phases
./target/release/forg run ./test_photos --dest /tmp/organized --dry-run

# Disable progress with --no-progress flag
./target/release/forg run ./test_photos --dest /tmp/organized --dry-run --no-progress

# Non-TTY: progress bars automatically disabled (indicatif handles this)
./target/release/forg run ./test_photos --dest /tmp/organized --dry-run | cat
```

---

## Success Criteria Mapping

| SC | Verification |
|----|--------------|
| SC-001 (visible within 100ms) | `start_scan()` called before `discover()` begins |
| SC-002 (updates ≥ 1/sec) | `indicatif` default refresh rate is 20 Hz |
| SC-003 (count accuracy) | `inc_exec()` called exactly once per `FileRecord` processed |
| SC-004 (macOS/Linux terminals) | Tested with iTerm2, Terminal.app, gnome-terminal |
| SC-005 (no artifacts after completion) | `finish_exec()` uses `finish_and_clear()` |
