# Research: Visual Progress Feedback

**Branch**: `002-visual-progress` | **Date**: 2026-05-01  
**Resolves**: All NEEDS CLARIFICATION items from Technical Context

---

## Decision 1: Progress Bar Library

- **Decision**: Use `indicatif 0.17` (already in `Cargo.toml`)
- **Rationale**: `indicatif` is the de-facto Rust progress bar library. It provides `ProgressBar` and `MultiProgress`, supports in-place terminal refresh via ANSI codes, and auto-detects non-TTY output to suppress rendering (falling back to no-op). The crate is already declared as a dependency.
- **Alternatives considered**:
  - `pbr` — older, less maintained
  - Custom ANSI cursor control — unnecessary complexity when `indicatif` already handles TTY detection, Unicode width, and refresh rate throttling

---

## Decision 2: Integration Point in the Pipeline

- **Decision**: Introduce a `src/progress/mod.rs` module that owns a `ProgressBar` handle, and thread it through the three pipeline phases: `discover`, `plan`, and `executor`.
- **Rationale**: The pipeline in `src/cli/run.rs` has three distinct long-running phases (discover → plan → execute). Each phase should display its own labelled progress bar. `indicatif::MultiProgress` allows stacking multiple bars cleanly.
- **Alternatives considered**:
  - Placing progress logic inside `executor.rs` only — misses the discover/plan phases that can be slow on large directories.
  - Global mutable progress singleton — violates Rust ownership and is not thread-safe without `Arc<Mutex<...>>` indirection.

---

## Decision 3: TTY Detection / Graceful Degradation

- **Decision**: Use `indicatif`'s built-in TTY detection. When stdout/stderr is not a TTY (e.g., redirected), `indicatif` renders no output; the progress module is a no-op in that case. No additional detection code is needed.
- **Rationale**: `indicatif`'s `ProgressBar::new()` already checks `is_terminal()` for stderr internally; when not a TTY, `println!`/`eprintln!` output is unaffected and progress output is suppressed automatically.
- **Alternatives considered**:
  - Manual `atty` / `is-terminal` crate check — unnecessary, `indicatif` already handles this.

---

## Decision 4: Interaction with `--output json`

- **Decision**: Progress bars are always rendered to **stderr**. The `--output json` flag controls stdout output only. When json mode is active, the progress module still writes to stderr (unless non-TTY), keeping stdout clean for machine consumers.
- **Rationale**: Constitution §II requires stdout for results and stderr for errors. Progress feedback is operational status, not results data — stderr is the correct channel.
- **Alternatives considered**:
  - Suppressing progress when `--output json` is set — would remove useful feedback during long runs in CI environments; unnecessary given stderr/stdout separation.

---

## Decision 5: Ctrl-C Handling During Progress Display

- **Decision**: Use the existing `ctrlc` crate (already in `Cargo.toml`) to set a flag. The progress bar's `abandon()` method clears it cleanly on the next tick. No additional cleanup is needed beyond what the existing Ctrl-C handler provides.
- **Rationale**: `indicatif` calls `abandon()` automatically when a `ProgressBar` is dropped; combining with `ctrlc` ensures no leftover cursor artifacts.
- **Alternatives considered**:
  - Custom signal handler calling `progress.finish_and_clear()` directly — more invasive than needed.

---

## Decision 6: Rayon + indicatif Thread Safety

- **Decision**: Wrap `ProgressBar` in an `Arc` and clone the `Arc` into the `rayon::par_iter()` closure. Each thread calls `pb.inc(1)` after processing a file. `indicatif` uses internal atomic counters so this is safe without additional locking.
- **Rationale**: `indicatif::ProgressBar` is `Clone + Send + Sync` via `Arc` internally; per-thread `inc(1)` calls are thread-safe and low-overhead.
- **Alternatives considered**:
  - `Mutex<ProgressBar>` — unnecessary, `indicatif` is already internally synchronized.

---

## Decision 7: Progress Display Format

- **Decision**: Three phases with distinct templates:
  1. **Scan** — spinner + `"Scanning {msg}..."` + elapsed
  2. **Plan** — bar + `"Planning [{bar:40}] {pos}/{len} files"` + ETA
  3. **Execute** — bar + `"Organizing [{bar:40}] {pos}/{len} {msg}"` + ETA
- **Rationale**: Matches FR-003 (phase descriptions) and gives users concrete counts (FR-002).
- **Alternatives considered**:
  - Single bar for all phases — confuses users about which phase is running.
