# Implementation Plan: File Organizer CLI (`forg`)

**Branch**: `001-forg-cli` | **Date**: 2026-04-28 | **Spec**: [spec.md](./spec.md)
**Input**: Feature specification from `specs/001-forg-cli/spec.md`

## Summary

Build `forg`, a single-binary CLI tool written in Rust that reads EXIF/video metadata from photo and video files and renames + organizes them into a configurable destination folder hierarchy. Core pipeline: discover files → parse metadata (EXIF via `kamadak-exif`, video via `ffmpeg-next`) → resolve token-based filename pattern → validate destination uniqueness → move/copy atomically via `rayon`-powered parallel workers. Secondary features: named presets (TOML), `--dry-run`, undo log (`.forg-undo.json`), structured JSON output, and well-defined exit codes for CI scripting.

## Technical Context

**Language/Version**: Rust stable (MSRV ~1.75, to be pinned at project init)  
**Primary Dependencies**: `clap 4` (CLI), `kamadak-exif 0.5` (image EXIF), `ffmpeg-next 6.0` (video metadata), `rayon 1.8` (parallel pipeline), `serde + toml + serde_json` (config/output), `anyhow` + `thiserror` (error handling), `indicatif` (progress bar)  
**Storage**: Local filesystem only — TOML preset files under `~/.config/forg/presets/`, JSON undo log (`.forg-undo.json`) written to destination dir  
**Testing**: `cargo test` (unit + integration), criterion benchmarks for throughput regression gate  
**Target Platform**: macOS (arm64, x86_64), Linux (x86_64), Windows (x86_64) — distributed as single static binary  
**Project Type**: CLI tool (binary crate, no lib re-export required for v1.0)  
**Performance Goals**: ≥ 500 files/min on 4-core x86_64; ≥ 1,500 files/min on Apple Silicon M-series; 1,000 RAW files in < 10 s  
**Constraints**: Peak heap ≤ 50 MB during 1,000-file batch; distributed binary ≤ 20 MB after static FFmpeg link; `#![forbid(unsafe_code)]` outside explicit FFI boundary crates  
**Scale/Scope**: Single-user local tool; batch sizes expected 10–10,000 files per run; no network I/O in free tier

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| # | Principle | Status | Notes |
|---|-----------|--------|-------|
| I | Single static binary, zero runtime deps, ≤ 20 MB, ≤ 50 MB heap | ✅ PASS | Static FFmpeg link planned; heap bounded by streaming architecture |
| II | CLI-first: stdout results, stderr errors, deterministic exit codes 0–4, `--output json` everywhere | ✅ PASS | `clap 4` handles all commands; exit codes defined in spec FR-014 |
| III | Safe-by-default: `--dry-run` on every mutating command, atomic writes, skip-default conflict, undo log | ✅ PASS | `--dry-run` required before mutating path merges per workflow rules |
| IV | Parallel pipeline via `rayon`, per-file errors non-fatal, throughput targets | ✅ PASS | `rayon` is mandated dependency |
| V | Pattern validation at startup (exit 3), uniqueness guarantee, character sanitisation, 255-byte limit | ✅ PASS | FR-011, FR-012 directly implement this |
| VI | `#![forbid(unsafe_code)]` outside FFI, clippy -D warnings, `anyhow`/`thiserror`, `std::path::Path` | ✅ PASS | Enforced in constitution; `ffmpeg-next` is the only FFI boundary crate |

**Gate result**: ✅ All six principles satisfied. No complexity tracking entries required.

## Project Structure

### Documentation (this feature)

```text
specs/001-forg-cli/
├── plan.md              # This file
├── research.md          # Phase 0 output
├── data-model.md        # Phase 1 output
├── quickstart.md        # Phase 1 output
├── contracts/           # Phase 1 output
│   ├── cli-schema.md    # Command/flag contract
│   └── json-output-schema.json
└── tasks.md             # Phase 2 output (via /speckit.tasks)
```

### Source Code (repository root)

```text
src/
├── main.rs              # Entry point: clap dispatch, exit-code wrapper
├── cli/
│   ├── mod.rs           # Clap app definition (Commands enum)
│   ├── run.rs           # `forg run` handler
│   ├── info.rs          # `forg info` handler
│   ├── undo.rs          # `forg undo` handler
│   └── preset.rs        # `forg preset *` handlers
├── metadata/
│   ├── mod.rs
│   ├── exif.rs          # kamadak-exif extraction → FileMetadata
│   └── video.rs         # ffmpeg-next extraction → FileMetadata (FFI boundary)
├── pattern/
│   ├── mod.rs
│   ├── parser.rs        # Token parsing & validation
│   └── resolver.rs      # Token → string resolution + sanitisation
├── pipeline/
│   ├── mod.rs
│   ├── discover.rs      # Walkdir file discovery
│   ├── plan.rs          # Build FileRecord list (dry-run safe)
│   ├── executor.rs      # Rayon parallel move/copy (atomic)
│   └── conflict.rs      # Collision detection & --on-conflict logic
├── preset/
│   ├── mod.rs
│   ├── store.rs         # TOML read/write under ~/.config/forg/presets/
│   └── model.rs         # Preset struct (serde)
├── undo/
│   ├── mod.rs
│   └── log.rs           # .forg-undo.json write/read/consume
├── output/
│   ├── mod.rs
│   ├── human.rs         # Progress bar (indicatif) + summary table
│   └── json.rs          # JSON report serialisation
├── config/
│   ├── mod.rs
│   └── loader.rs        # .forg.toml (cwd) > ~/.config/forg/config.toml > defaults
└── error.rs             # Exit-code-mapped error enum (thiserror)

tests/
├── integration/
│   ├── run_basic.rs     # US-1 acceptance scenarios
│   ├── run_pattern.rs   # US-2 acceptance scenarios
│   ├── presets.rs       # US-3 acceptance scenarios
│   ├── json_output.rs   # US-5 acceptance scenarios
│   └── undo.rs          # US-6 acceptance scenarios
└── unit/                # Per-module unit tests (co-located in src/ via #[cfg(test)])

benches/
└── throughput.rs        # Criterion benchmark: 500-file synthetic batch
```

**Structure Decision**: Single Rust binary crate (`src/main.rs` + `src/lib.rs` not needed for v1.0). Modules map 1-to-1 to domain concerns identified in spec Key Entities. FFI is isolated to `metadata/video.rs` to contain the `ffmpeg-next` unsafe surface.

## Complexity Tracking

> No constitution violations — table omitted.
