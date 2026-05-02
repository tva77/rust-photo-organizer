# Contract: Progress Module Public API

**Branch**: `002-visual-progress` | **Date**: 2026-05-01  
**Module**: `src/progress/mod.rs`

This document defines the public interface exposed by the `progress` module to the rest of the codebase. Only the items listed here are `pub`; internals are private.

---

## Types

### `ProgressTracker`

```rust
pub struct ProgressTracker { /* private fields */ }
```

Created once per run. Safe to share across threads via `Arc<ProgressTracker>`.

---

## Constructor

```rust
impl ProgressTracker {
    /// Create a new tracker. If `enabled` is false (non-TTY or --no-progress),
    /// all methods are no-ops.
    pub fn new(enabled: bool) -> Self;
}
```

---

## Phase Lifecycle Methods

```rust
impl ProgressTracker {
    /// Begin the scan phase (spinner, count unknown).
    pub fn start_scan(&self);

    /// Increment the scan counter by 1 (called per discovered file).
    pub fn inc_scan(&self);

    /// Finish the scan phase and hand off total count to the plan bar.
    /// `total` is the number of files that will be planned.
    pub fn finish_scan(&self, total: u64);

    /// Begin the plan/metadata phase with a known total.
    pub fn start_plan(&self, total: u64);

    /// Increment the plan counter by 1.
    pub fn inc_plan(&self);

    /// Finish the plan phase.
    pub fn finish_plan(&self);

    /// Begin the execute phase with a known total.
    pub fn start_exec(&self, total: u64);

    /// Increment the execute counter by 1 and update the current filename message.
    pub fn inc_exec(&self, filename: &str);

    /// Finish the execute phase cleanly (clears bar from terminal).
    pub fn finish_exec(&self);

    /// Abandon all active bars (called on error or Ctrl-C).
    pub fn abandon(&self);
}
```

---

## Behaviour Contracts

| Scenario | Expected behaviour |
|---|---|
| stdout is not a TTY | All methods are no-ops; no output to stderr |
| `--no-progress` flag | `enabled = false`; all methods are no-ops |
| `--output json` | Progress bars still render to stderr; stdout unaffected |
| Ctrl-C during execute | Caller invokes `abandon()`; bars cleared, no artifacts remain |
| `finish_exec` called | Bar replaced with summary line: `"✓ N files organized"` |
| `total = 0` | Bars never shown; `finish_*` calls are no-ops |

---

## Stdout / Stderr Contract

All progress output MUST go to **stderr**. Callers MUST NOT redirect progress output to stdout. This is enforced by `indicatif`'s `ProgressDrawTarget::stderr()` configuration inside the module.
