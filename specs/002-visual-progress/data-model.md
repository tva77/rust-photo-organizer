# Data Model: Visual Progress Feedback

**Branch**: `002-visual-progress` | **Date**: 2026-05-01

---

## Entities

### `ProgressTracker`

Owns the `indicatif` handles for all pipeline phases. Created once per `forg run` invocation and passed (as `Arc`) into each pipeline stage. Dropped at the end of the run, which finalizes all bars.

| Field | Type | Description |
|-------|------|-------------|
| `multi` | `Arc<MultiProgress>` | `indicatif` multi-progress container; renders all bars to stderr |
| `scan_bar` | `ProgressBar` | Spinner shown during file discovery (total unknown upfront) |
| `plan_bar` | `ProgressBar` | Determinate bar shown during metadata extraction + plan build |
| `exec_bar` | `ProgressBar` | Determinate bar shown during file execution |

**Invariants**:
- Only one phase bar is active (not finished) at a time.
- All bars write to stderr; stdout is never touched.
- When not a TTY, all `ProgressBar` methods are no-ops (handled by `indicatif`).

---

### `ProgressPhase` (enum)

Tracks which pipeline phase is currently active. Used to set the correct message prefix.

```
Scan       – file discovery via walkdir
Plan       – metadata extraction + destination path resolution
Execute    – actual file move/copy operations
```

---

### `ProgressConfig`

Thin configuration struct derived at call-site from CLI flags. Determines whether progress is emitted at all.

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `enabled` | `bool` | `true` | `false` when stdout/stderr is not a TTY (auto-detected) or when `--no-progress` flag is set |
| `output_mode` | `OutputMode` | `Human` | Progress is always shown regardless of output mode (stderr/stdout separation) |

---

## State Transitions

```
[Created] → scan_bar active → scan_bar finished
                                       ↓
                             plan_bar active → plan_bar finished
                                                       ↓
                                           exec_bar active → exec_bar finished/abandoned
                                                                       ↓
                                                            [Dropped / run complete]
```

If the run is aborted (Ctrl-C or fatal error), all active bars call `abandon()` which clears them from the terminal.

---

## Placement in Source Tree

```
src/
└── progress/
    └── mod.rs      # ProgressTracker, ProgressConfig, phase helpers
```

The module is wired into the pipeline via `src/cli/run.rs`. No other modules take a direct dependency on `indicatif`; all progress calls go through `ProgressTracker`.
