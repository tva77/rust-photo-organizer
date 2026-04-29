# Data Model: File Organizer CLI (`forg`)

**Phase**: 1 — Design  
**Branch**: `001-forg-cli` | **Date**: 2026-04-28

---

## Entities

### 1. `FileRecord`

Represents a single file discovered during a run. Immutable after construction; the pipeline attaches resolved fields as it proceeds.

```rust
pub struct FileRecord {
    /// Absolute path on the source filesystem
    pub source: PathBuf,

    /// Parsed metadata (None if extraction failed)
    pub metadata: Option<FileMetadata>,

    /// Resolved destination path (None until pattern resolved)
    pub dest: Option<PathBuf>,

    /// Processing outcome
    pub status: FileStatus,

    /// Per-file error, if any
    pub error: Option<String>,
}

pub enum FileStatus {
    Pending,
    Moved,
    Copied,
    Skipped,
    Error,
}
```

**Validation rules**:
- `source` must exist and be a file (not symlink followed by default, per edge-case handling).
- `dest` must not exceed 255 bytes in the filename component (FR: resolved filename limit).
- If `metadata` is `None`, date/time tokens fall back to filesystem mtime.

**State transitions**:
```
Pending → [metadata extraction] → Pending (with metadata)
       → [pattern resolve]      → Pending (with dest)
       → [execute/dry-run]      → Moved | Copied | Skipped | Error
```

---

### 2. `FileMetadata`

Normalised metadata extracted from either EXIF or video container. Unified struct used by pattern resolver regardless of source format.

```rust
pub struct FileMetadata {
    // Date/time
    pub datetime: Option<DateTime<Utc>>,         // DateTimeOriginal (EXIF) or creation_time (video)
    pub datetime_source: DateTimeSource,

    // Camera / image
    pub camera_make: Option<String>,
    pub camera_model: Option<String>,
    pub lens_model: Option<String>,
    pub focal_length_mm: Option<f32>,
    pub iso: Option<u32>,
    pub aperture: Option<f32>,                   // f-number
    pub shutter_speed: Option<(u32, u32)>,       // numerator/denominator → "1/500"
    pub width_px: Option<u32>,
    pub height_px: Option<u32>,
    pub gps_lat: Option<f64>,
    pub gps_lon: Option<f64>,

    // Video-specific (None for images)
    pub codec: Option<String>,                   // e.g., "H264"
    pub resolution_label: Option<String>,        // e.g., "4K", "1080p"
    pub fps: Option<u32>,
}

pub enum DateTimeSource {
    Exif,           // DateTimeOriginal tag present
    ExifFallback,   // DateTimeDigitized or DateTime tag used
    VideoContainer, // creation_time from container
    Filesystem,     // mtime fallback; noted in summary
}
```

---

### 3. `Pattern`

Validated, compiled representation of a user-supplied filename or folder template string.

```rust
pub struct Pattern {
    /// Raw template string (stored for display/export)
    pub raw: String,

    /// Parsed sequence of segments
    pub segments: Vec<PatternSegment>,

    /// True if pattern contains at least one uniqueness-guarantee token
    pub has_uniqueness_token: bool,
}

pub enum PatternSegment {
    Literal(String),
    Token(Token),
}

pub struct Token {
    pub name: TokenName,
    pub format_spec: Option<String>,
}

pub enum TokenName {
    Date, Time, Year, Month, Day,
    CameraMake, CameraModel, LensModel,
    FocalLength, Iso, Aperture, Shutter,
    Width, Height, GpsLat, GpsLon,
    Codec, Resolution, Fps,
    Seq, Ext,
}
```

**Validation rules** (all enforced at startup before any I/O):
1. All `{token_name}` references must match a known `TokenName` — unknown tokens → exit 3.
2. Pattern must contain at least one of `{date:*}`, `{time:*}`, `{seq:*}` → exit 3 if absent.
3. Resolved filenames must fit in 255 bytes — checked per file, file skipped on violation.

---

### 4. `Preset`

Persisted configuration bundle. Stored as TOML under `~/.config/forg/presets/<name>.toml`.

```rust
#[derive(Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    pub pattern: String,
    pub folder: Option<String>,
    pub dest: Option<String>,          // tilde-expanded at load time
    pub on_conflict: Option<ConflictMode>,
    pub threads: Option<usize>,        // 0 = all cores
}

pub enum ConflictMode {
    Skip,       // default
    Overwrite,
    Rename,     // auto-suffix _1, _2, …
}
```

**Validation rules**:
- `name` must match `[a-zA-Z0-9_-]+` (safe as filename).
- `pattern` validated as `Pattern` on load; malformed preset logs warning, is excluded from `list`.
- Missing TOML file → non-fatal error on `forg run --preset`; exit code 4 (path not found).

---

### 5. `UndoLog`

Written to `<dest>/.forg-undo.json` (or path from `--undo-log`) after every successful run.

```rust
#[derive(Serialize, Deserialize)]
pub struct UndoLog {
    pub schema_version: u8,           // currently 1
    pub run_id: String,               // UUIDv4
    pub timestamp: DateTime<Utc>,
    pub consumed: bool,
    pub partial: bool,                // true if log was written after Ctrl-C interruption
    pub operations: Vec<FileOp>,
}

#[derive(Serialize, Deserialize)]
pub struct FileOp {
    pub op: FileOpKind,
    pub src: PathBuf,
    pub dest: PathBuf,
}

pub enum FileOpKind {
    Move,
    Copy,
}
```

**Invariants**:
- `consumed` starts `false`; set to `true` by `forg undo` on success.
- `operations` ordered in execution order; `forg undo` reverses this slice.
- Schema changes that remove or reinterpret fields require a MAJOR version bump (constitution).

---

### 6. `RunSummary`

Aggregated statistics emitted after every run (human table or JSON).

```rust
pub struct RunSummary {
    pub total_discovered: usize,
    pub processed: usize,            // moved or copied
    pub skipped: usize,
    pub errors: usize,
    pub dry_run: bool,
    pub duration_secs: f64,
    pub throughput_files_per_min: f64,
    pub error_details: Vec<FileError>,
}

pub struct FileError {
    pub path: PathBuf,
    pub reason: String,
}
```

---

### 7. `Config`

Merged configuration from project `.forg.toml` + global `~/.config/forg/config.toml` + defaults.

```rust
#[derive(Serialize, Deserialize)]
pub struct Config {
    pub default_pattern: String,
    pub default_folder: String,       // e.g., "{date:YYYY}/{date:MM}"
    pub on_conflict: ConflictMode,
    pub threads: usize,               // 0 = rayon default (all cores)
    pub quiet: bool,
    pub output: OutputMode,
    pub fallbacks: TokenFallbacks,    // [fallbacks] table in TOML
}

/// Per-token fallback strings used when metadata is absent.
/// Each field defaults to an empty string if not configured.
pub struct TokenFallbacks {
    pub camera_make: String,
    pub camera_model: String,
    pub lens_model: String,
    pub focal_length: String,
    pub iso: String,
    pub aperture: String,
    pub shutter: String,
    pub codec: String,
    pub resolution: String,
    pub fps: String,
}

pub enum OutputMode {
    Human,
    Json,
}
```

---

## Relationships

```
Config ◄────────── loaded by ──────────── RunContext
Pattern ◄──────────── part of ─────────── RunContext
         ◄──────────── stored in ─────────► Preset
FileRecord ─── has ──► FileMetadata
           ─── has ──► Pattern (resolved dest)
           ─── part of ─► RunSummary (counts)
UndoLog ────── aggregates ──────────────── FileOp[]
```

---

## Key Invariants

1. **No file I/O before pattern validation.** `Pattern::validate()` must succeed before `pipeline::discover` is called.
2. **`FileRecord` is immutable post-construction** except for `status` and `error`, updated atomically by the rayon executor.
3. **`UndoLog` is written only if at least one file was successfully moved/copied** (no empty logs for zero-op runs).
4. **`{seq}` counter is per-destination-folder.** The plan phase pre-assigns sequence numbers deterministically before parallel execution to avoid races.
5. **Preset loaded pattern is validated at load time.** Malformed presets are reported but do not abort other preset operations.
