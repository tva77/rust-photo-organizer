# Tasks: File Organizer CLI (`forg`)

**Input**: Design documents from `specs/001-forg-cli/`
**Prerequisites**: plan.md ✅, spec.md ✅, research.md ✅, data-model.md ✅, contracts/ ✅, quickstart.md ✅

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies on incomplete tasks)
- **[Story]**: Which user story this task belongs to (US1–US6)
- Exact file paths included in every description

## Path Conventions

Single-project layout per `plan.md` — all source under `src/`, tests under `tests/`, benchmarks under `benches/`.

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Initialise the Rust project, pin the toolchain, configure CI quality gates, and establish the module skeleton so all subsequent tasks have concrete file targets.

- [ ] T001 Initialise Cargo binary project (`cargo init --name forg`) and add `rust-toolchain.toml` pinning `channel = "stable"` (≥ 1.75) with `components = ["clippy", "rustfmt"]`
- [ ] T002 Add all dependencies to `Cargo.toml`: `clap 4` (derive feature), `kamadak-exif 0.5` (bmff/canon_cr3 features), `ffmpeg-next 6.0`, `rayon 1.8`, `serde`, `serde_json`, `toml`, `anyhow`, `thiserror`, `indicatif`, `chrono`, `uuid`, `ctrlc`, `walkdir`
- [ ] T003 [P] Add `#![forbid(unsafe_code)]` to `src/main.rs` and create empty module files matching the source tree in `plan.md`: `src/cli/mod.rs`, `src/metadata/mod.rs`, `src/pattern/mod.rs`, `src/pipeline/mod.rs`, `src/preset/mod.rs`, `src/undo/mod.rs`, `src/output/mod.rs`, `src/config/mod.rs`, `src/error.rs`
- [ ] T004 [P] Configure `build.rs` for static FFmpeg link: emit `cargo:rustc-link-search` and `cargo:rustc-link-lib=static=avformat,avcodec,avutil` pointing at `PKG_CONFIG_PATH`; annotate `src/metadata/video.rs` with `#![allow(unsafe_code)]`
- [ ] T005 [P] Add `.cargo/config.toml` with release profile (`opt-level = 3`, `lto = true`, `codegen-units = 1`, `strip = "symbols"`) for ≤ 20 MB binary target
- [ ] T006 [P] Create `tests/integration/` directory with `mod.rs`; create `benches/throughput.rs` stub with `criterion_group!` and `criterion_main!`; add `criterion` to `[dev-dependencies]`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Core infrastructure shared by every user story — error types, config loading, clap command skeleton, output modes, and the `FileMetadata` / `FileRecord` structs. **No user story work begins until this phase is complete.**

- [ ] T007 Implement exit-code error enum in `src/error.rs` using `thiserror`: variants `PartialSuccess` (exit 1), `Fatal` (exit 2), `BadPattern` (exit 3), `PathNotFound` (exit 4); implement `Termination` to map variants to process exit codes
- [ ] T008 Implement `Config` and `ConflictMode` structs in `src/config/loader.rs` with `serde` derive; implement `Config::load()` merging `.forg.toml` (cwd) → `~/.config/forg/config.toml` → built-in defaults in that precedence order
- [ ] T009 [P] Implement `FileMetadata` and `DateTimeSource` structs in `src/metadata/mod.rs` with all fields from `data-model.md` (datetime, camera_make/model, lens_model, focal_length_mm, iso, aperture, shutter_speed, width_px, height_px, gps_lat/lon, codec, resolution_label, fps)
- [ ] T010 [P] Implement `FileRecord` and `FileStatus` structs in `src/pipeline/mod.rs` with fields: `source: PathBuf`, `metadata: Option<FileMetadata>`, `dest: Option<PathBuf>`, `status: FileStatus`, `error: Option<String>`
- [ ] T011 [P] Implement `RunSummary` and `FileError` structs in `src/output/mod.rs`
- [ ] T012 Define top-level `clap` `Commands` enum in `src/cli/mod.rs` with subcommand stubs: `Run`, `Info`, `Undo`, `Preset`; wire into `src/main.rs` dispatch with exit-code wrapper matching `error.rs` variants
- [ ] T013 [P] Implement `OutputMode` enum and `output::human` stub (writes to stderr) and `output::json` stub (writes to stdout) in `src/output/human.rs` and `src/output/json.rs`

**Checkpoint**: `cargo build` succeeds; `forg --help` shows all subcommands; exit-code plumbing compiles.

---

## Phase 3: User Story 1 — Basic EXIF Rename & Move (Priority: P1) 🎯 MVP

**Goal**: `forg run <SOURCE> --dest <DEST>` reads EXIF from JPEG/RAW files, resolves the default filename pattern, and moves files into `YYYY/MM/` subdirectories. `--dry-run` prints the plan without touching files.

**Independent Test**: `cargo test --test run_basic` — point at a directory of synthetic JPEG + CR3 fixtures; verify renamed paths, folder creation, and summary counts. Run `forg run ~/DCIM --dest ~/Photos --dry-run` manually and confirm zero filesystem mutations.

### Implementation for User Story 1

- [ ] T014 [P] [US1] Implement EXIF extraction in `src/metadata/exif.rs`: parse JPEG/HEIC/RAW using `kamadak-exif`; populate `FileMetadata`; fall back to filesystem `mtime` when `DateTimeOriginal` absent; set `DateTimeSource` accordingly
- [ ] T015 [P] [US1] Implement file discovery in `src/pipeline/discover.rs`: `discover(source: &Path, recursive: bool) -> Vec<PathBuf>`; filter by supported image extensions (list from `research.md §13`); skip unsymlinked symlinks by default; count skipped-unknown-extension files
- [ ] T016 [US1] Implement `Pattern` struct, `PatternSegment`, `Token`, `TokenName` in `src/pattern/parser.rs`; implement `Pattern::parse(raw: &str) -> Result<Pattern, ForgError>` with uniqueness-token gate (exit 3 if absent)
- [ ] T017 [US1] Implement `TokenResolver` in `src/pattern/resolver.rs`: resolve all 21 tokens from `FileMetadata`; sanitise illegal chars (`/ \ : * ? " < > |` → `-`); enforce 255-byte rendered filename limit (skip file on violation)
- [ ] T018 [US1] Implement `{seq}` counter in `src/pattern/resolver.rs`: `HashMap<PathBuf, u64>` keyed by dest folder, pre-assigned during single-threaded plan phase; handle counter > pad width by emitting unpaded digits + warning
- [ ] T019 [US1] Implement plan phase in `src/pipeline/plan.rs`: `build_plan(records: &mut Vec<FileRecord>, pattern: &Pattern, folder: &Pattern, dest: &Path, conflict: ConflictMode) -> Result<()>`; assign `dest` on each `FileRecord`; detect collisions and apply conflict mode (skip/overwrite/rename with `_1` suffix loop)
- [ ] T020 [US1] Implement parallel executor in `src/pipeline/executor.rs` using `rayon::par_iter`: detect same-device (`dev()` stat) → `fs::rename`; cross-device → `fs::copy` + `fs::remove_file`; collect per-file errors without aborting batch; return `RunSummary`
- [ ] T021 [US1] Implement atomic temp-then-rename write pattern in `src/pipeline/executor.rs` for cross-device moves: write to `<dest>.tmp`, rename to `<dest>`, delete source
- [ ] T022 [US1] Implement `--dry-run` path in `src/pipeline/executor.rs`: iterate plan, print diff table to stdout (source → dest), return `RunSummary` with zero mutations
- [ ] T023 [US1] Implement `forg run` CLI handler in `src/cli/run.rs`: parse all flags from `contracts/cli-schema.md` (`--dest`, `--pattern`, `--folder`, `--dry-run`, `--recursive`, `--copy`, `--on-conflict`, `--threads`, `--undo-log`); wire discovery → EXIF → plan → execute pipeline
- [ ] T024 [US1] Implement human-readable progress bar in `src/output/human.rs` using `indicatif`: show file count + throughput (files/sec); write to stderr; suppress with `--quiet`; print summary table after run
- [ ] T025 [US1] Write integration test `tests/integration/run_basic.rs` covering all four US-1 acceptance scenarios (valid EXIF batch, dry-run no mutations, missing EXIF date fallback, unknown extension skip)

**Checkpoint**: `cargo test --test run_basic` passes; `forg run` on a real DCIM folder moves files correctly; `--dry-run` prints table and exits 0 with no file mutations.

---

## Phase 4: User Story 2 — Custom Filename Pattern Engine (Priority: P2)

**Goal**: `--pattern` and `--folder` flags accept any valid token combination; uniqueness validation rejects patterns with no `{date:*}`, `{time:*}`, or `{seq:*}`; illegal chars sanitised; 255-byte limit enforced per file.

**Independent Test**: `cargo test --test run_pattern` — pass a multi-token `--pattern` string against a fixture file with full EXIF; verify each token resolves correctly and illegal chars become `-`. Test exit-3 on a pattern with no uniqueness token. No presets or video required.

### Implementation for User Story 2

- [ ] T026 [P] [US2] Extend `src/pattern/parser.rs` to parse all 21 tokens from `contracts/cli-schema.md` token reference table; add error messages identifying the unknown token name for exit 3
- [ ] T027 [P] [US2] Implement folder pattern resolution in `src/pattern/resolver.rs`: resolve folder template (e.g., `{date:YYYY}/{date:MM-MMMM}`) to a relative path; use `std::path::Path` for cross-platform join — no hardcoded `/` or `\`
- [ ] T028 [US2] Add date/time format spec parsing in `src/pattern/resolver.rs`: implement `YYYY`, `MM`, `DD`, `HH`, `MM` (minute), `SS`, `MMMM` (month name) format atoms using `chrono`; compose arbitrary format strings
- [ ] T029 [US2] Add integer format spec parsing (zero-pad `04d` style) in `src/pattern/resolver.rs` for `{seq}`, `{iso}`, `{focal_length}`, `{fps}`
- [ ] T030 [US2] Write integration test `tests/integration/run_pattern.rs` covering all four US-2 acceptance scenarios (multi-token pattern, exit-3 on no uniqueness token, 255-byte skip, folder pattern with month name)

**Checkpoint**: `cargo test --test run_pattern` passes; `forg run --pattern "{date:YYYY-MM-DD}_{camera_model}_{lens_model}_{seq:04d}"` on fixture files produces correct output; invalid pattern exits 3 before touching any files.

---

## Phase 5: User Story 3 — Preset Management (Priority: P3)

**Goal**: `forg preset save/list/show/export/import/delete` commands; saved presets override `--pattern`/`--dest` when passed to `forg run --preset <NAME>`.

**Independent Test**: `cargo test --test presets` — save a preset via API, run with `--preset`, confirm pattern and dest are applied; list/delete cycle; export round-trip. No video or undo required.

### Implementation for User Story 3

- [ ] T031 [P] [US3] Implement `Preset` struct and `ConflictMode` serde in `src/preset/model.rs` with all fields from `data-model.md §4`; implement tilde expansion for `dest` field using `std::env::var("HOME")`
- [ ] T032 [P] [US3] Implement `PresetStore` in `src/preset/store.rs`: `save`, `load`, `list`, `delete`, `export` (print TOML to stdout) operating on `~/.config/forg/presets/<name>.toml`; validate name regex `[a-zA-Z0-9_-]+`; validate embedded pattern on load (warn + exclude from list on failure)
- [ ] T033 [US3] Implement `forg preset` subcommand handlers in `src/cli/preset.rs`: `save`, `list`, `show`, `export`, `import`, `delete`; map to `PresetStore` methods; return correct exit codes (0/3/4) per CLI contract
- [ ] T034 [US3] Extend `forg run` handler in `src/cli/run.rs` to load and apply `--preset <NAME>`: preset pattern + dest override CLI `--pattern`/`--dest`; load error → exit 4
- [ ] T035 [US3] Write integration test `tests/integration/presets.rs` covering all five US-3 acceptance scenarios (save to TOML path, apply via --preset, list, export, delete)

**Checkpoint**: `cargo test --test presets` passes; full `forg preset save` → `forg run --preset` → `forg preset delete` lifecycle works end-to-end.

---

## Phase 6: User Story 4 — Video Metadata Extraction (Priority: P4)

**Goal**: `forg run` against MOV/MP4/MTS/AVI/M4V files extracts codec, resolution label, fps, and creation date via `ffmpeg-next`; video tokens (`{codec}`, `{resolution}`, `{fps}`) resolve correctly in patterns.

**Independent Test**: Run `forg run` on a directory of synthetic MP4/MOV fixtures with `--pattern "{date:YYYY-MM-DD}_{codec}_{resolution}_{seq:04d}"`; verify tokens resolve; verify graceful fallback to empty string when metadata extraction fails.

### Implementation for User Story 4

- [ ] T036 [P] [US4] Implement video metadata extraction in `src/metadata/video.rs` using `ffmpeg-next`: open container, read first video stream, extract codec name, width×height, frame rate (as rational → round to int), container creation_time; populate `FileMetadata`; mark file as `#![allow(unsafe_code)]`
- [ ] T037 [P] [US4] Implement `resolution_label` mapping in `src/metadata/video.rs`: 3840+ wide → `"4K"`, 2560+ → `"1440p"`, 1920+ → `"1080p"`, 1280+ → `"720p"`, else `"<width>x<height>"`
- [ ] T038 [US4] Extend metadata dispatch in `src/metadata/mod.rs`: detect video extensions (`.mov`, `.mp4`, `.mts`, `.avi`, `.m4v`) and route to `video.rs`; image extensions route to `exif.rs`; on `ffmpeg-next` extraction failure set video tokens to `None` (resolves to empty string in pattern) and continue
- [ ] T039 [US4] Add video-specific extensions to file discovery filter in `src/pipeline/discover.rs`

**Checkpoint**: `forg run` on a folder of MP4 fixtures with video tokens in pattern produces correctly named files; failed-extraction files still rename using non-video tokens.

---

## Phase 7: User Story 5 — Machine-Readable Output & Exit Codes (Priority: P5)

**Goal**: `--output json` emits a schema-v1 JSON report to stdout matching `contracts/json-output-schema.json`; all five exit codes fire under the correct conditions; `jq .summary` round-trips cleanly.

**Independent Test**: `cargo test --test json_output` — run with `--output json`, parse stdout, validate against JSON Schema; assert each exit code for each trigger condition.

### Implementation for User Story 5

- [ ] T040 [P] [US5] Implement `JsonReport` serialisation in `src/output/json.rs`: serialize `RunSummary` + per-file records into the schema-v1 structure from `contracts/json-output-schema.json`; write to stdout after all operations complete
- [ ] T041 [P] [US5] Implement `forg info` JSON output path in `src/cli/info.rs`: parse single file metadata → `FileMetadata`; print as pretty JSON to stdout with `--output json`; print human table with `--output human`
- [ ] T042 [US5] Audit all command handlers and ensure exit codes 0–4 are emitted precisely under the conditions documented in `contracts/cli-schema.md`; add integration assertions in `tests/integration/json_output.rs`
- [ ] T043 [US5] Write integration test `tests/integration/json_output.rs` covering all five US-5 acceptance scenarios (schema-valid JSON, exit 0 on success, exit 1 on partial, exit 3 on bad pattern, exit 4 on bad path)

**Checkpoint**: `cargo test --test json_output` passes; `forg run ~/DCIM --output json | jq '.summary.processed'` returns correct integer; each exit code scenario verified.

---

## Phase 8: User Story 6 — Undo Last Run (Priority: P6)

**Goal**: `forg undo` reads `.forg-undo.json` and reverses all file operations; undo log written after every successful mutating run; log marked `consumed: true` after use.

**Independent Test**: `cargo test --test undo` — run, then undo, verify all files back at original paths; verify consumed flag; verify exit 4 when no log present.

### Implementation for User Story 6

- [ ] T044 [P] [US6] Implement `UndoLog` and `FileOp` structs with serde in `src/undo/log.rs` (including `partial: bool` field per data-model.md); implement `UndoLog::write(path, ops)` using a temp-then-rename atomic write; implement `UndoLog::read(path)` returning `Err` on missing/consumed log (exit 4)
- [ ] T045 [US6] Integrate undo log write into `src/pipeline/executor.rs`: after all operations complete (and at least one succeeded), call `UndoLog::write` with operations in execution order; on `--dry-run` do not write log
- [ ] T046 [US6] Implement `forg undo` handler in `src/cli/undo.rs`: load log → validate not consumed → reverse `operations` slice → move/copy each file back → set `consumed: true` → write log back; on any file reversal error: continue, collect errors, exit 1; log missing or consumed → exit 4; support `--dry-run` flag (print planned reversals, no mutations); support `--output json` (emit JSON reversal report to stdout per contracts/cli-schema.md)
- [ ] T047 [US6] Implement Ctrl-C handler in `src/main.rs` using `ctrlc` crate: on SIGINT, signal rayon workers to drain, write partial undo log (marking it as partial via a `partial: true` field), exit 1
- [ ] T048 [US6] Write integration test `tests/integration/undo.rs` covering both US-6 acceptance scenarios (full reversal with consumed flag, exit 4 on missing log)

**Checkpoint**: `cargo test --test undo` passes; full run-then-undo lifecycle restores all files; undo log present after run, absent-or-consumed after undo; `forg undo --dry-run` prints planned reversals without mutating files.

---

## Phase 9: Polish & Cross-Cutting Concerns

**Purpose**: Throughput benchmark, memory validation, `forg info` human output, config hierarchy edge cases, and final quality gates.

- [ ] T049 [P] Implement full `forg info` human-readable output in `src/cli/info.rs`: print labelled table of all non-None metadata fields to stdout; exit 4 if file not found
- [ ] T049b [P] Write integration test `tests/integration/info.rs` covering: human output for a file with full EXIF, JSON output (`--output json`) matches expected schema, exit 4 on non-existent file, graceful output for a file with no parseable metadata
- [ ] T050 [P] Implement throughput benchmark in `benches/throughput.rs`: generate 500 synthetic JPEG files with valid EXIF in a temp dir; measure `forg run` pipeline via `criterion`; assert ≥ 500 files/min (CI regression gate)
- [ ] T051 [P] Add `--threads` flag wiring in `src/cli/run.rs` to `rayon::ThreadPoolBuilder::new().num_threads(n).build_global()` before pipeline starts; `0` → rayon default
- [ ] T052 Implement `forg run --copy` mode in `src/pipeline/executor.rs`: skip delete-source step; write `op: "copy"` in undo log entries
- [ ] T052b Write integration test in `tests/integration/copy_undo.rs` covering: `--copy` run verifies source file is not deleted and dest file exists; `forg undo` after a `--copy` run deletes the destination copy and marks log consumed; exit 0 for both
- [ ] T053 [P] Validate config hierarchy in `src/config/loader.rs`: write unit tests confirming `.forg.toml` (cwd) overrides global config, and CLI flags override both; add `#[cfg(test)]` module in `src/config/loader.rs`
- [ ] T054 [P] Handle malformed preset TOML gracefully in `src/preset/store.rs`: `load` returns `Err` with descriptive message; `list` skips and logs warning; integration test in `tests/integration/presets.rs`
- [ ] T055 Validate edge cases from spec: same-dir source/dest warning (not abort), `{seq}` overflow (emit unpaded + warn), filesystem-full mid-batch error collection, 255-byte filename skip — add `#[cfg(test)]` units in relevant modules
- [ ] T056 [P] Run final quality gates: `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check`, `cargo bench --bench throughput` (manual); fix all warnings and format issues
- [ ] T058 [P] Create CI workflow file (`.github/workflows/ci.yml` or equivalent) with jobs: `test` (`cargo test --all`), `lint` (`cargo clippy -- -D warnings`, `cargo fmt --check`), `bench` (run `cargo bench --bench throughput` on a 500-file synthetic batch and fail if throughput < 500 files/min); pin Rust toolchain version from `rust-toolchain.toml`
- [ ] T057 [P] Update `quickstart.md` with any MSRV or build flag changes discovered during implementation; verify all commands in `quickstart.md` work against the built binary

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: No dependencies — start immediately
- **Foundational (Phase 2)**: Requires Phase 1 complete — **blocks all user stories**
- **US1 (Phase 3)**: Requires Phase 2 — no other story dependency
- **US2 (Phase 4)**: Requires Phase 2 + Phase 3 pattern parser (T016) — extends pattern engine
- **US3 (Phase 5)**: Requires Phase 2 + Phase 3 `forg run` handler (T023) — adds preset layer
- **US4 (Phase 6)**: Requires Phase 2 + Phase 3 pipeline (T020, T023) — adds video metadata source
- **US5 (Phase 7)**: Requires Phase 2 + Phase 3 executor (T020) — adds output serialisation
- **US6 (Phase 8)**: Requires Phase 3 executor (T020) — adds undo log write
- **Polish (Phase 9)**: Requires all desired user stories complete

### User Story Dependencies (summary)

- **US1 → US2**: US2 extends the pattern parser built in US1 (T016, T017)
- **US1 → US3**: US3 applies presets through the `forg run` handler (T023)
- **US1 → US4**: US4 adds a new metadata source to the pipeline (T020)
- **US1 → US5**: US5 adds a JSON serialiser over the `RunSummary` produced in US1
- **US1 → US6**: US6 writes undo log from the executor's operation list

### Within Each User Story

- Models/structs before services
- Parser before resolver (US2: T026 before T028)
- Pipeline plan before executor (US1: T019 before T020)
- Executor before undo log write (US6: T020 before T044–T046)
- Implementation before integration test (each story's test task is last)

### Parallel Opportunities

- T003, T004, T005, T006 — all Phase 1 setup, different files
- T009, T010, T011, T013 — foundational structs in different modules
- T014, T015 — EXIF extraction and file discovery are independent
- T026, T027, T028, T029 — different pattern resolver concerns (US2)
- T031, T032 — model and store are independent (US3)
- T036, T037 — video extraction and resolution mapping are independent (US4)
- T040, T041 — JSON report and info JSON output are independent (US5)
- T044 — undo log struct/write is independent of executor changes (US6)

---

## Parallel Example: User Story 1

```bash
# Simultaneously implement (different files, no shared state):
Task T014: "Implement EXIF extraction in src/metadata/exif.rs"
Task T015: "Implement file discovery in src/pipeline/discover.rs"

# Then sequentially:
Task T016: "Implement Pattern parser in src/pattern/parser.rs"
Task T017: "Implement TokenResolver in src/pattern/resolver.rs"   # needs T016
Task T018: "Implement {seq} counter in src/pattern/resolver.rs"  # needs T016
Task T019: "Implement plan phase in src/pipeline/plan.rs"        # needs T016, T017
Task T020: "Implement parallel executor in src/pipeline/executor.rs"  # needs T019
```

## Parallel Example: User Story 2

```bash
# Simultaneously:
Task T026: "Extend parser for all 21 tokens in src/pattern/parser.rs"
Task T027: "Implement folder pattern resolution in src/pattern/resolver.rs"

# Then:
Task T028: "Add date/time format spec parsing in src/pattern/resolver.rs"
Task T029: "Add integer format spec parsing in src/pattern/resolver.rs"
Task T030: "Write integration tests/integration/run_pattern.rs"
```

---

## Implementation Strategy

### MVP First (User Story 1 Only)

1. Complete Phase 1: Setup
2. Complete Phase 2: Foundational — **do not skip**
3. Complete Phase 3: User Story 1
4. **STOP and VALIDATE**: `cargo test --test run_basic` + manual DCIM test
5. Ship/demo MVP

### Incremental Delivery

1. Setup + Foundational → compiles, subcommand help works
2. + US1 → core rename/move with EXIF; `--dry-run` preview; undo log
3. + US2 → full 21-token pattern engine; custom folder hierarchies
4. + US3 → preset save/apply/manage workflow
5. + US4 → video files (MOV/MP4) supported
6. + US5 → JSON output + verified exit codes for CI integration
7. + US6 → `forg undo` safety net

### Parallel Team Strategy

After Phase 2 completes:
- **Dev A**: US1 (core pipeline) — blocks others, highest priority
- Once T020 (executor) lands: **Dev B** → US5 (JSON); **Dev C** → US2 (pattern engine)
- Once T016 (parser) lands: US3 and US4 can start in parallel

---

## Notes

- `[P]` tasks = different files, no incomplete-task dependencies — safe to parallelise
- `[USn]` label maps each task to its user story for traceability
- Each user story ends with an integration test task that validates it independently
- The undo log schema (`schema_version: 1`) is a public contract — do not change without MAJOR bump
- Exit codes 0–4 are a public contract — do not add/change without MAJOR bump
- `#![forbid(unsafe_code)]` must be in every `src/` file except `src/metadata/video.rs`
- Commit after each checkpoint to enable clean rollback
