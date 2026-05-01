# Implementation Plan: Visual Progress Feedback

**Branch**: `002-visual-progress` | **Date**: 2026-05-01 | **Spec**: [spec.md](spec.md)  
**Input**: Feature specification from `specs/002-visual-progress/spec.md`

## Summary

Add a 3-phase visual progress display (scan → plan → execute) to all `forg run` operations using the already-present `indicatif 0.17` crate. A new `src/progress/mod.rs` module owns the `ProgressTracker` struct, which is threaded through `discover`, metadata extraction, and `executor`. Progress is rendered to **stderr** so `--output json` stdout remains clean. Non-TTY environments receive no output (handled automatically by `indicatif`).

## Technical Context

**Language/Version**: Rust stable (rust-toolchain.toml — current stable)  
**Primary Dependencies**: `indicatif 0.17` (already in Cargo.toml), `rayon 1.8`, `clap 4`, `anyhow 1.0`  
**Storage**: N/A (no persistent state for progress)  
**Testing**: `cargo test` (unit), integration tests in `tests/integration/`  
**Target Platform**: macOS (arm64, x86_64), Linux (x86_64), Windows (x86_64)  
**Project Type**: CLI tool  
**Performance Goals**: Progress overhead ≤ 1% of total run time; no throughput regression below 500 files/min  
**Constraints**: No new runtime dependencies; progress output only to stderr; zero stdout pollution  
**Scale/Scope**: 10–10,000 files per run; single binary; no heap growth from progress tracking

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Principle | Status | Notes |
|-----------|--------|-------|
| I. Single Static Binary | ✅ PASS | `indicatif` is a pure-Rust crate; no new native dependencies |
| II. CLI-First, Scriptable | ✅ PASS | Progress to stderr; stdout contract unchanged; `--no-progress` flag for scripts |
| III. Safe-by-Default File Ops | ✅ PASS | No file mutations in this feature |
| IV. Parallel Processing | ✅ PASS | `ProgressBar` is `Send + Sync`; `rayon` integration is thread-safe |
| V. Pattern Engine Correctness | ✅ PASS | No changes to pattern engine |
| VI. Memory Safety & Code Quality | ✅ PASS | `#![forbid(unsafe_code)]` maintained; `clippy -D warnings` required |

**Post-design re-check**: ✅ All gates pass. No violations to justify.

## Project Structure

### Documentation (this feature)

```text
specs/002-visual-progress/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/
│   └── progress-api.md  # Phase 1 output
└── tasks.md             # Phase 2 output (/speckit.tasks — NOT created here)
```

### Source Code (repository root)

```text
src/
├── cli/
│   ├── mod.rs           # Add --no-progress flag to Commands::Run
│   └── run.rs           # Wire ProgressTracker through pipeline phases
├── pipeline/
│   ├── discover.rs      # Accept Arc<ProgressTracker>, call inc_scan() per file
│   └── executor.rs      # Accept Arc<ProgressTracker>, call inc_exec() per file
└── progress/
    └── mod.rs           # NEW: ProgressTracker, ProgressConfig

tests/
└── integration/
    └── progress.rs      # NEW: smoke tests for progress output behaviour
```

**Structure Decision**: Single-project layout (Option 1). New `src/progress/` module added. All other modules receive a thin `Arc<ProgressTracker>` parameter; no structural changes beyond that.

## Complexity Tracking

> No Constitution violations — table omitted.
