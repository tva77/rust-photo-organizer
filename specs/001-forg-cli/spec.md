# Feature Specification: File Organizer CLI (`forg`)

**Feature Branch**: `001-forg-cli`  
**Created**: 2026-04-28  
**Status**: Draft  
**Input**: User description: "File Organizer CLI — EXIF-based file renaming & sorting tool for photographers, videographers, and content creators"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Basic EXIF-based Rename & Move (Priority: P1)

A photographer dumps a card full of RAW and JPEG files into a staging folder and runs `forg run` against it. The tool reads each file's EXIF metadata, applies the default filename pattern, and moves all files into a structured date-based folder hierarchy under a chosen destination. They can preview the exact outcome first with `--dry-run` before any files are touched.

**Why this priority**: This is the single core value proposition — without it, the tool does nothing. Every other feature builds on this pipeline.

**Independent Test**: Can be fully tested by pointing `forg run` at a directory of real or synthetic JPEG/RAW files and verifying renamed output paths, folder creation, and a clean summary; delivers a fully usable basic organizer even without presets or video support.

**Acceptance Scenarios**:

1. **Given** a directory of 100 JPEG and CR3 files with valid EXIF, **When** `forg run ~/DCIM --dest ~/Photos` is executed, **Then** all files are moved to `~/Photos/YYYY/MM/` subdirectories and renamed according to the default pattern `{date:YYYY-MM-DD}_{camera_model}_{seq:04d}`.
2. **Given** the same directory, **When** `forg run ~/DCIM --dest ~/Photos --dry-run` is executed, **Then** a diff table of planned renames is printed to stdout and no files are moved or created.
3. **Given** a file with no EXIF date field, **When** processed, **Then** the tool falls back to the file's filesystem creation date and notes the fallback in the summary.
4. **Given** an invalid or unrecognised file extension, **When** encountered during a run, **Then** the file is skipped without aborting the batch, and the skip count is reflected in the summary.

---

### User Story 2 - Custom Filename Pattern Engine (Priority: P2)

A professional photographer wants to encode camera model, lens, ISO, and a sequential counter into every filename. They compose a pattern string using named tokens and pass it via `--pattern`. They can also set a custom folder hierarchy with `--folder`.

**Why this priority**: Patterns are the primary differentiator versus manual renaming. Without flexible patterns the tool covers only the most basic workflow; with them it covers every persona described in the PRD.

**Independent Test**: Can be tested by passing a custom `--pattern` string with multiple tokens and verifying each token resolves correctly in the output filenames; no presets or video support required.

**Acceptance Scenarios**:

1. **Given** a valid pattern `{date:YYYY-MM-DD}_{camera_model}_{lens_model}_{seq:04d}`, **When** applied to a file with full EXIF data, **Then** the output filename contains each token resolved to the correct metadata value with illegal characters sanitised to `-`.
2. **Given** a pattern with no uniqueness-guaranteeing component (no `{date:*}`, `{time:*}`, or `{seq:*}`), **When** `forg run` is invoked, **Then** the tool exits immediately with code `3` and a descriptive error before touching any files.
3. **Given** a pattern whose resolved filename exceeds 255 bytes for a specific file, **When** processed, **Then** that file is skipped with an error logged, and the rest of the batch continues.
4. **Given** the folder pattern `{date:YYYY}/{date:MM-MMMM}`, **When** applied, **Then** files are organised into subdirectories like `2024/10-October/`.

---

### User Story 3 - Preset Management (Priority: P3)

A wedding photographer saves their favourite pattern + destination combination as a named preset (`wedding-client`), then reapplies it instantly on future shoots with `--preset wedding-client`. They can list, inspect, export, import, and delete presets.

**Why this priority**: Presets turn a one-off tool into a repeatable workflow. They are valuable but not needed to deliver the core promise of the tool.

**Independent Test**: Can be tested by saving a preset via `forg preset save`, then applying it via `forg run --preset` and confirming the expected pattern and destination are used; fully independent of video support.

**Acceptance Scenarios**:

1. **Given** `forg preset save wedding-client --pattern "..." --dest ~/Clients/Weddings`, **When** executed, **Then** a TOML file is written to `~/.config/forg/presets/wedding-client.toml` containing the specified pattern and destination.
2. **Given** a saved preset `wedding-client`, **When** `forg run ~/DCIM --preset wedding-client` is executed, **Then** the preset's pattern and destination override any `--pattern` or `--dest` flags and the run proceeds accordingly.
3. **Given** `forg preset list`, **When** executed, **Then** all preset names are printed, one per line.
4. **Given** `forg preset export wedding-client`, **When** executed, **Then** the preset TOML is printed to stdout and can be piped to a file for sharing.
5. **Given** `forg preset delete wedding-client`, **When** executed, **Then** the preset file is removed and the preset no longer appears in `forg preset list`.

---

### User Story 4 - Video Metadata Extraction (Priority: P4)

A videographer runs `forg` against a folder containing MOV and MP4 files. The tool extracts codec, resolution, and frame-rate metadata from the video container and applies video-specific tokens (`{codec}`, `{resolution}`, `{fps}`) in the pattern.

**Why this priority**: Valuable for videographer personas but requires an additional external dependency (`ffmpeg-next`); deferrable to v0.3 without breaking the core photographer workflow.

**Independent Test**: Can be tested by running `forg run` against a directory of MOV/MP4 files with a pattern including `{codec}` and `{resolution}` and verifying the tokens resolve correctly.

**Acceptance Scenarios**:

1. **Given** an MP4 file with embedded metadata (H.264, 3840×2160, 30fps), **When** processed, **Then** `{codec}` resolves to `H264`, `{resolution}` resolves to `4K`, and `{fps}` resolves to `30fps`.
2. **Given** a video file where metadata extraction fails, **When** processed, **Then** video-specific tokens resolve to their documented empty-string fallback and the file is still renamed using the non-video tokens.

---

### User Story 5 - Machine-Readable Output & Scripting (Priority: P5)

A DevOps engineer integrates `forg` into a CI pipeline. They pass `--output json` to receive a structured JSON report they can pipe to `jq` or ingest into a monitoring system. They rely on well-defined exit codes to detect partial failures.

**Why this priority**: Critical for DevOps persona but does not change the user-facing rename behaviour; deferrable if needed.

**Independent Test**: Can be tested by running `forg run --output json` and validating the JSON schema of stdout, plus verifying each documented exit code fires under the correct condition.

**Acceptance Scenarios**:

1. **Given** `forg run ~/DCIM --output json`, **When** run successfully, **Then** stdout is a valid JSON object matching the documented schema with `summary` and `files` keys.
2. **Given** all files processed successfully, **When** the run completes, **Then** the process exits with code `0`.
3. **Given** some files encounter per-file errors, **When** the run completes, **Then** the process exits with code `1` and `errors` in the summary is greater than zero.
4. **Given** an invalid pattern string, **When** `forg run` is invoked, **Then** the process exits with code `3` before processing any files.
5. **Given** a non-existent source path, **When** `forg run` is invoked, **Then** the process exits with code `4`.

---

### User Story 6 - Undo Last Run (Priority: P6)

A photographer accidentally moves files without `--dry-run`. They run `forg undo` to reverse all file operations from the most recent run using the automatically written undo log.

**Why this priority**: Safety net that dramatically reduces the cost of mistakes; planned for v1.0 but could defer to v1.1.

**Independent Test**: Can be tested by running a `forg run`, then running `forg undo` and verifying all files are back at their original paths.

**Acceptance Scenarios**:

1. **Given** a completed `forg run` that moved 50 files, **When** `forg undo` is executed, **Then** all 50 files are moved back to their original paths and the undo log is marked consumed.
2. **Given** no undo log exists, **When** `forg undo` is executed, **Then** the tool prints a human-readable error and exits with code `2`.

---

### Edge Cases

- What happens when the source and destination are the same directory?
- How does the tool handle symbolic links in the source tree?
- What happens if two files in the same batch resolve to the same destination filename (`--on-conflict` modes: skip, overwrite, rename)?
- What happens when the destination filesystem is full mid-batch?
- How are files with entirely missing EXIF (e.g., screenshots, PNGs without metadata) handled?
- What happens when `{seq}` would produce a number longer than the specified zero-pad width (e.g., `{seq:04d}` with more than 9999 files)?
- What happens if a preset file on disk is malformed TOML?
- How does the tool behave if interrupted (Ctrl-C) mid-run — are partial moves rolled back or logged?

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The tool MUST read EXIF metadata (date/time, camera make/model, lens model, focal length, ISO, aperture, shutter speed, GPS) from JPEG, HEIC, and all listed RAW formats using an embedded EXIF library.
- **FR-002**: The tool MUST extract video metadata (codec, resolution, frame rate, creation date) from MOV, MP4, MTS, AVI, and M4V files.
- **FR-003**: The tool MUST support a token-based filename pattern engine with the 21 tokens defined in the PRD, resolving each token from file metadata at runtime.
- **FR-004**: The tool MUST create the destination folder hierarchy from the resolved folder pattern before moving or copying any files.
- **FR-005**: The tool MUST support a `--dry-run` flag that prints a preview of all planned renames and folder creations without modifying the filesystem.
- **FR-006**: The tool MUST process files in parallel using all available CPU cores by default, with a configurable `--threads` override.
- **FR-007**: The tool MUST apply configurable fallback values for EXIF fields that are absent, using filesystem dates/times as the primary fallback for date/time fields.
- **FR-008**: The tool MUST detect filename collisions at the destination and handle them according to the `--on-conflict` mode: `skip` (default), `overwrite`, or `rename` (auto-suffix).
- **FR-009**: The tool MUST write a `.forg-undo.json` log after every successful `forg run`, recording the source and destination path of every moved or copied file.
- **FR-010**: The tool MUST support saving, listing, showing, applying, exporting, importing, and deleting named presets stored as TOML files.
- **FR-011**: The tool MUST validate all patterns at startup, rejecting patterns with no uniqueness-guaranteeing token and exiting with code `3` and a descriptive message before any file I/O.
- **FR-012**: The tool MUST sanitise illegal filesystem characters in resolved token values by replacing them with `-`.
- **FR-013**: The tool MUST support `--output json` to emit a structured JSON report to stdout as specified in the PRD JSON schema.
- **FR-014**: The tool MUST emit well-defined exit codes (0–4) as documented, enabling reliable use in shell scripts and CI pipelines.
- **FR-015**: The tool MUST display a live progress bar showing file count processed and throughput (files/sec) during runs, suppressible with `--quiet`.
- **FR-016**: The tool MUST support a `forg info <FILE>` command that prints all parseable metadata for a single file in text or JSON format.
- **FR-017**: The tool MUST support a `forg undo` command that reverses all file operations from the most recent run using the undo log.
- **FR-018**: The tool MUST respect a project-level `.forg.toml` file in the current working directory, giving it precedence over the global config.
- **FR-019**: Users MUST be able to process subdirectories recursively via `-r` / `--recursive`.
- **FR-020**: The tool MUST support `--copy` mode to copy files to the destination rather than moving them.

### Key Entities

- **File Record**: Represents a single input file; carries its source path, parsed metadata, resolved destination path, and processing status (pending / moved / copied / skipped / error).
- **Pattern**: A user-supplied template string composed of named tokens; validated and compiled once at startup into a resolved sequence.
- **Token**: A named placeholder in a pattern (e.g., `{date:YYYY-MM-DD}`); resolved from file metadata or a fallback value at runtime.
- **Preset**: A named, persisted configuration bundle containing a pattern, folder pattern, destination path, and conflict mode; stored as a TOML file.
- **Undo Log**: A JSON file written after each run listing every file operation in reverse-applicable order; consumed by `forg undo`.
- **Run Summary**: Aggregated statistics for a completed run: total, processed, skipped, error counts, duration, and throughput.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A batch of 1,000 RAW files is fully organised (renamed and sorted into folders) in under 10 seconds on a modern 4-core machine.
- **SC-002**: Processing throughput reaches ≥ 500 files/minute on a 4-core machine and ≥ 1,500 files/minute on Apple Silicon M-series hardware.
- **SC-003**: Peak memory usage during a 1,000-file batch does not exceed 50 MB.
- **SC-004**: A user with no prior knowledge of the tool can complete a basic `forg run` successfully within 5 minutes of installation, aided only by `forg help`.
- **SC-005**: 100% of planned renames in `--dry-run` mode exactly match the renames executed in the live run for the same input.
- **SC-006**: `forg undo` restores all moved files to their original paths with 0 data loss after a completed run.
- **SC-007**: The tool exits with the correct documented exit code (0–4) for every defined success and failure condition.
- **SC-008**: The JSON output (`--output json`) is schema-valid and parseable by `jq` on every successful and partial-success run.
- **SC-009**: All EXIF tokens resolve correctly for at least one real file from each supported camera brand (Canon, Nikon, Sony, Fuji, Olympus, Panasonic, Leica).
- **SC-010**: The distributed binary runs without installing any additional runtime dependencies on a clean macOS, Linux, and Windows machine.

## Assumptions

- Users are running the tool on a machine with filesystem permissions to read the source directory and write to the destination directory.
- The tool is invoked from a command-line terminal; no GUI or browser interface is in scope.
- EXIF metadata embedded in files is assumed to be well-formed where present; the tool tolerates absent fields via fallbacks but does not attempt to repair corrupt EXIF.
- Video metadata extraction depends on a bundled or statically linked FFmpeg build; dynamic FFmpeg linking is an alternative for non-distribution builds but is not the primary target.
- GPS reverse-geocoding (`{gps_place}` token) is a Pro-only feature and is out of scope for the free open-source binary.
- Watch mode (`forg daemon` / background watching) is out of scope for v1.0 and targeted for v1.1/Pro.
- The undo log is written to the destination directory (alongside the organised files) unless overridden; central log storage is an open question deferred to implementation planning.
- Windows installer (`.msi`) is not required for v1.0; a `.zip` binary is sufficient.
- The `{seq}` counter scope (per-folder vs. global batch) is an open question; the default assumption is per-destination-folder reset, as this produces more predictable numbering within each date folder.
- Mobile platform support (iOS, Android) is out of scope entirely.
