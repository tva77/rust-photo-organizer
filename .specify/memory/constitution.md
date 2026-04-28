<!--
SYNC IMPACT REPORT
==================
Version change: (new) → 1.0.0
Modified principles: N/A (initial population from template)
Added sections:
  - Core Principles (I–VI)
  - Technical Constraints
  - Development Workflow
  - Governance
Removed sections: N/A
Templates requiring updates:
  - .specify/templates/plan-template.md ✅ aligned (Constitution Check gates match principles)
  - .specify/templates/spec-template.md ✅ aligned (no mandatory sections removed)
  - .specify/templates/tasks-template.md ✅ aligned (observability, testing, versioning task types intact)
Follow-up TODOs: none
-->

# File Organizer CLI (forg) Constitution

## Core Principles

### I. Single Static Binary (NON-NEGOTIABLE)

`forg` MUST be distributed as a single static binary with zero runtime dependencies on every
supported platform (macOS, Linux, Windows). Feature work MUST NOT introduce shared-library
runtime requirements. FFmpeg MUST be linked statically for distribution builds. Peak heap
usage during a 1,000-file batch MUST remain below 50 MB.

**Rationale**: The core product promise — "install and run anywhere" — collapses the moment
users must manage runtime dependencies. This constraint also keeps CI and scripting integrations
simple and reliable.

### II. CLI-First, Scriptable Interface (NON-NEGOTIABLE)

All functionality MUST be accessible via the `forg` CLI. Every command MUST:

- Accept structured input via arguments and flags (no interactive-only flows).
- Write results to stdout; write errors to stderr.
- Return deterministic exit codes (0 success, 1 partial, 2 fatal, 3 bad args, 4 path not found).
- Support `--output json` for machine-readable output wherever human-readable output is provided.

No graphical user interface of any kind is in scope for this project.

**Rationale**: Target users (photographers, videographers, DevOps engineers) embed `forg` in
shell scripts and CI pipelines. Predictable I/O contracts are a hard requirement, not a nice-to-have.

### III. Safe-by-Default File Operations (NON-NEGOTIABLE)

All file operations MUST be non-destructive by default:

- `--dry-run` MUST be available on every command that mutates files; this flag MUST be the
  recommended first step in all documentation.
- File writes MUST use an atomic temp-then-rename pattern; partial batches MUST never corrupt
  the destination directory.
- Duplicate handling MUST default to `skip`; overwrite behaviour MUST be opt-in via
  `--on-conflict overwrite`.
- An undo log (`.forg-undo.json`) MUST be written for every mutating run so operations can
  be reversed.

**Rationale**: Photographers' original files are irreplaceable. A single silent overwrite or
interrupted rename can destroy years of work. Safety mechanisms are non-negotiable.

### IV. Parallel Processing & Performance

The processing pipeline MUST use parallel file I/O via `rayon`. Throughput targets are:

- ≥ 500 files/minute on a 4-core x86_64 machine.
- ≥ 1,500 files/minute on Apple Silicon M-series.

Per-file errors MUST be collected and reported in the summary; the run MUST NOT abort on a
single file failure unless the error is fatal to the entire batch.

**Rationale**: The core promise — "1,000 RAW files in under 10 seconds" — requires parallel I/O.
Sequential processing would make `forg` objectively worse than ExifTool for large batches.

### V. Pattern Engine Correctness & Validation

The filename pattern engine MUST:

- Validate every pattern at startup, before touching any files; invalid patterns MUST exit
  with code `3` and a descriptive error message.
- Guarantee uniqueness by requiring at least one of `{date:*}`, `{time:*}`, or `{seq:*}` in
  every pattern.
- Sanitize illegal filename characters (`/ \ : * ? " < > |`) to `-` in resolved token values.
- Respect the 255-byte rendered filename limit.

Fallback values for missing EXIF fields MUST be configurable and documented. The pattern engine
MUST be covered by unit tests for every token type and every fallback scenario.

**Rationale**: Incorrect patterns silently producing wrong or colliding filenames would be
catastrophic for users. Upfront validation and comprehensive tests are the only acceptable
mitigation.

### VI. Memory Safety & Code Quality (NON-NEGOTIABLE)

- `#![forbid(unsafe_code)]` MUST be enforced in all crates outside of explicit FFI boundary
  crates (e.g., `ffmpeg-next` bindings).
- All new modules MUST pass `cargo clippy -- -D warnings` with no suppressions in business
  logic.
- The codebase MUST use `anyhow` for application error propagation and `thiserror` for
  library error types.
- Cross-platform path handling MUST use `std::path::Path` throughout; hardcoded `/` or `\`
  separators are forbidden.

**Rationale**: Memory safety is a baseline expectation for a Rust project. Clippy and consistent
error-handling patterns prevent the class of subtle bugs that would erode user trust.

## Technical Constraints

The following constraints are non-negotiable and MUST be validated in CI:

- **Language**: Rust (stable toolchain, current MSRV to be defined per release).
- **Core crates**: `clap 4` (CLI), `kamadak-exif 0.5` (image metadata), `ffmpeg-next 6.0`
  (video metadata), `rayon 1.8` (parallelism), `serde + toml + serde_json` (config/output).
- **Binary size**: Distribution binary MUST be ≤ 20 MB after static FFmpeg linking (use
  minimal FFmpeg build with only required demuxers if needed).
- **Supported platforms**: macOS (arm64, x86_64), Linux (x86_64), Windows (x86_64).
- **Config hierarchy**: project `.forg.toml` > global `~/.config/forg/config.toml` > built-in
  defaults. This order MUST be respected by all command implementations.
- **Free vs Pro boundary**: GPS reverse-geocoding (`{gps_place}` token) and watch mode are
  Pro-only features, gated by the `pro` Cargo feature flag. The free binary MUST NOT ship
  Pro code paths.

## Development Workflow

- **Dry-run first**: All new file-mutating features MUST implement `--dry-run` before the
  mutating path is merged.
- **Throughput regression gate**: CI MUST run a benchmark on a synthetic 500-file batch and
  fail if throughput drops below 500 files/minute on the CI runner.
- **Pattern engine changes**: Any change to token parsing or resolution MUST include
  corresponding unit tests covering the new/changed token, its fallback, and at least one
  collision scenario.
- **Exit code stability**: Exit code semantics (0–4) are a public contract. Adding or changing
  exit codes is a MAJOR version bump and requires a migration note in the changelog.
- **Preset compatibility**: Preset TOML format changes that drop existing keys are breaking
  changes and MUST be avoided in MINOR releases; add new optional keys instead.
- **Undo log format**: The `.forg-undo.json` schema is a public contract. Breaking schema
  changes require a MAJOR version bump.

## Governance

This constitution supersedes all other development guidelines. Any deviation requires an
amendment approved by the project maintainer(s) and documented here.

**Amendment procedure**:
1. Open a pull request against `main` modifying this file.
2. State the principle being amended, the rationale, and the migration plan for existing code.
3. Bump `CONSTITUTION_VERSION` according to semantic versioning:
   - MAJOR: removal or backward-incompatible redefinition of a principle.
   - MINOR: new principle or materially expanded guidance.
   - PATCH: clarifications, wording, typo fixes.
4. Merge only after at least one maintainer approval.

All pull requests MUST include a "Constitution Check" confirming no principles are violated.
If a violation is necessary, it MUST be justified in the PR description and a complexity entry
added to the implementation plan.

**Version**: 1.0.0 | **Ratified**: 2026-04-28 | **Last Amended**: 2026-04-28
