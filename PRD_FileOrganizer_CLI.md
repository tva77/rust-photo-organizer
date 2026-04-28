# Product Requirements Document
## File Organizer CLI — EXIF-based File Renaming & Sorting Tool

| Field | Value |
|---|---|
| Version | 1.0 |
| Status | Draft |
| Date | April 28, 2026 |
| Platform | macOS · Linux · Windows |
| Distribution | Homebrew · Cargo · GitHub Releases |
| Pricing Model | Open Source (MIT) + optional Pro binary |

---

## Table of Contents

1. [Executive Summary](#1-executive-summary)
2. [Problem Statement](#2-problem-statement)
3. [Goals & Non-Goals](#3-goals--non-goals)
4. [Target Users](#4-target-users)
5. [Feature Requirements](#5-feature-requirements)
6. [CLI Interface Specification](#6-cli-interface-specification)
7. [Filename Pattern Engine](#7-filename-pattern-engine)
8. [Supported File Formats](#8-supported-file-formats)
9. [Technical Architecture](#9-technical-architecture)
10. [Configuration & Presets](#10-configuration--presets)
11. [Distribution Strategy](#11-distribution-strategy)
12. [Success Metrics](#12-success-metrics)
13. [Release Plan](#13-release-plan)
14. [Risks & Mitigations](#14-risks--mitigations)
15. [Open Questions](#15-open-questions)

---

## 1. Executive Summary

**File Organizer CLI** (`forg`) is a cross-platform command-line tool written in Rust that eliminates post-shoot file management for photographers, videographers, and content creators. It reads EXIF metadata embedded in photos and video files, then automatically renames and sorts them into structured folder hierarchies based on user-defined patterns.

Unlike GUI-based alternatives, `forg` is a single static binary with zero runtime dependencies. It runs on macOS, Linux, and Windows, integrates natively into shell scripts and CI pipelines, and processes large batches at maximum speed using parallel file I/O.

The tool is distributed as open-source (MIT) via Homebrew, Cargo, and GitHub Releases. A paid Pro binary unlocks advanced features such as GPS reverse-geocoding and unlimited presets.

> **Core promise:** drop a folder of 1,000 RAW files in, get a perfectly organized archive out — in under 10 seconds.

---

## 2. Problem Statement

### 2.1 The Core Pain

Professional photographers and videographers produce hundreds to thousands of files per session — RAW images, JPEGs, HEIC, MOV, and MP4 files from multiple camera bodies. Organizing these manually is slow, error-prone, and inconsistent across projects.

### 2.2 Existing Workarounds & Their Gaps

| Workaround | Problem |
|---|---|
| Manual rename in Finder/Explorer | No metadata awareness, doesn't scale |
| Adobe Lightroom import | Subscription required, overkill for organization only |
| Hazel / Automator scripts | Fragile, no EXIF support, macOS-only |
| ExifTool (CLI) | Powerful but complex syntax; no preset system |
| Cloud services (Google Photos, iCloud) | Not suitable for RAW workflows or offline use |

### 2.3 Opportunity

ExifTool is the closest existing CLI tool, but its syntax is notoriously difficult, it has no preset management, and it offers no guided UX. There is a clear opportunity for a modern, ergonomic CLI with sensible defaults, human-readable pattern syntax, and a robust preset system — all delivered as a single installable binary.

---

## 3. Goals & Non-Goals

### 3.1 Goals

- Reduce post-shoot file organization time by ≥ 90% compared to manual methods
- Support all major RAW formats from Canon, Nikon, Sony, Fuji, Olympus, Panasonic, and Leica
- Deliver a single static binary with zero runtime dependencies
- Enable custom filename patterns using up to 21 EXIF and metadata components
- Run on macOS, Linux, and Windows from the same codebase
- Process ≥ 500 files/minute on modern hardware using parallel I/O
- Provide a `--dry-run` mode so users can preview changes before committing
- Be scriptable and pipeline-friendly (stdin/stdout, exit codes, JSON output)

### 3.2 Non-Goals

- No graphical user interface of any kind
- No photo editing, retouching, or RAW development
- No cloud sync or backup features
- No DAM (Digital Asset Management) database or catalog
- No face recognition or AI-based content tagging
- No direct Lightroom or Capture One integration at launch

---

## 4. Target Users

### 4.1 Primary Personas

**Persona 1 — Professional Photographer**
Wedding, commercial, or event photographer shooting 500–3,000 files per session across multiple camera bodies. Runs `forg` as part of an ingestion shell script immediately after card dump. Needs fast, consistent organization by date, camera model, and file type. Values presets they can reuse per client.

**Persona 2 — Videographer / Video Editor**
Freelance or agency editor managing multiple concurrent projects. Needs to organize footage by resolution, codec, and frame rate. Values consistent folder naming across a team, achieved by committing a shared `.forg.toml` config to the project repo.

**Persona 3 — DevOps / Power User**
Developer or sysadmin who automates media workflows in shell scripts or CI pipelines. Needs reliable exit codes, JSON-structured output (`--output json`), and predictable behavior so `forg` can be composed with other tools.

### 4.2 Secondary Personas

- Hobbyist photographers managing family trip archives
- Drone pilots sorting GEO-tagged footage by location
- Product photography studios organizing SKU-based shoots

---

## 5. Feature Requirements

### 5.1 Priority Matrix

| ID | Feature | Description | Priority | Effort |
|---|---|---|---|---|
| F-01 | EXIF parsing (images) | Read date, camera, lens, ISO, GPS from JPEG/HEIC/RAW via `kamadak-exif` | P0 | M |
| F-02 | Video metadata | Extract date, codec, resolution, FPS from MOV/MP4/MTS via `ffmpeg-next` | P0 | M |
| F-03 | Filename pattern engine | 21-component token system for custom rename patterns | P0 | L |
| F-04 | Folder creation | Create destination folder hierarchy from pattern rules | P0 | S |
| F-05 | Dry-run mode | Preview all rename/move operations without touching files | P0 | S |
| F-06 | Parallel processing | Process files concurrently using `rayon` thread pool | P0 | S |
| F-07 | Preset management | Save, list, apply, and delete named rule presets | P1 | M |
| F-08 | EXIF fallback | Apply configurable defaults when EXIF fields are missing | P1 | S |
| F-09 | Progress display | Live progress bar with file count and throughput (files/sec) | P1 | S |
| F-10 | JSON output | `--output json` flag for machine-readable results | P1 | S |
| F-11 | Duplicate detection | Skip or flag files that already exist at destination | P1 | M |
| F-12 | Undo log | Write a `.forg-undo.json` log so operations can be reversed | P2 | M |
| F-13 | GPS reverse-geocoding | Resolve lat/lon EXIF to place name (Pro feature) | P2 | L |
| F-14 | Watch mode | Watch a directory and auto-organize new files as they arrive | P2 | L |

**Priority Legend:**
- `P0` — Must have for v1.0 launch
- `P1` — Should have for v1.0; deferrable to v1.1 under time pressure
- `P2` — Planned for v1.x

---

## 6. CLI Interface Specification

### 6.1 Binary Name

```
forg
```

### 6.2 Top-Level Commands

```
forg <COMMAND> [OPTIONS]

Commands:
  run       Organize files from a source path
  preset    Manage saved presets
  info      Show metadata for a single file
  undo      Reverse the last run using its undo log
  help      Print help for a command
```

### 6.3 `forg run`

```
forg run <SOURCE> [OPTIONS]

Arguments:
  <SOURCE>    Path to source directory or file(s)

Options:
  -d, --dest <PATH>         Destination root directory [default: same as source]
  -p, --pattern <PATTERN>   Filename pattern string [default: "{date:YYYY-MM-DD}_{seq:04d}"]
  -P, --preset <NAME>       Apply a saved preset (overrides --pattern and --dest)
      --folder <PATTERN>    Folder naming pattern [default: "{date:YYYY}/{date:MM}"]
      --dry-run             Preview changes without moving any files
      --copy                Copy files instead of moving them
      --on-conflict <MODE>  How to handle duplicates: skip | overwrite | rename [default: skip]
      --output <FORMAT>     Output format: text | json [default: text]
      --threads <N>         Number of parallel threads [default: number of CPU cores]
  -r, --recursive           Process subdirectories recursively
  -v, --verbose             Show per-file details
  -q, --quiet               Suppress all output except errors
  -h, --help                Print help
```

**Example usage:**

```bash
# Basic run — organize by date and sequence
forg run ~/Desktop/DCIM --dest ~/Photos

# Custom filename pattern
forg run ~/Desktop/DCIM \
  --pattern "{date:YYYY-MM-DD}_{camera_model}_{seq:04d}" \
  --folder "{date:YYYY}/{date:MM-MMMM}" \
  --dest ~/Photos

# Preview changes without touching files
forg run ~/Desktop/DCIM --dry-run

# Use a saved preset
forg run ~/Desktop/DCIM --preset wedding-client

# Copy instead of move, output JSON for scripting
forg run ~/Desktop/DCIM --copy --output json | jq '.summary'

# Recursive with conflict handling
forg run ~/Desktop/DCIM -r --on-conflict rename
```

### 6.4 `forg preset`

```
forg preset <SUBCOMMAND>

Subcommands:
  list              List all saved presets
  show <NAME>       Print details of a preset
  save <NAME>       Save current --pattern and --dest as a named preset
  delete <NAME>     Delete a saved preset
  export <NAME>     Print preset as TOML to stdout
  import <FILE>     Import a preset from a TOML file
```

**Example usage:**

```bash
# Save current settings as a preset
forg preset save wedding-client \
  --pattern "{date:YYYY-MM-DD}_{camera_model}_{lens_model}_{seq:04d}" \
  --dest ~/Clients/Weddings

# List all presets
forg preset list

# Share a preset with a teammate
forg preset export wedding-client > wedding-client.toml
forg preset import wedding-client.toml
```

### 6.5 `forg info`

```
forg info <FILE> [OPTIONS]

Options:
  --output <FORMAT>   text | json [default: text]
```

**Example output:**

```
File:          IMG_4821.CR3
Date/Time:     2024-10-15 14:30:22
Camera Make:   Canon
Camera Model:  EOS R5
Lens:          RF 24-70mm f/2.8L IS USM
Focal Length:  35mm
ISO:           1600
Aperture:      f/2.8
Shutter:       1/2000s
GPS:           35.6762° N, 139.6503° E
File Size:     42.3 MB
```

### 6.6 Exit Codes

| Code | Meaning |
|---|---|
| `0` | Success — all files processed |
| `1` | Partial success — some files had errors (see stderr) |
| `2` | Fatal error — no files processed |
| `3` | Invalid arguments or pattern |
| `4` | Source path not found |

### 6.7 JSON Output Schema (`--output json`)

```json
{
  "summary": {
    "total": 347,
    "processed": 345,
    "skipped": 2,
    "errors": 0,
    "duration_ms": 4821,
    "throughput_files_per_sec": 71.5
  },
  "files": [
    {
      "source": "/tmp/DCIM/IMG_4821.CR3",
      "destination": "/Photos/2024/10/2024-10-15_EOS-R5_0001.CR3",
      "status": "moved",
      "error": null
    }
  ]
}
```

---

## 7. Filename Pattern Engine

The pattern engine is the core differentiator of the product. Users compose a filename template using named tokens enclosed in `{}`. At runtime, each token is resolved against the file's EXIF metadata.

### 7.1 Token Reference

| Token | Example Output | Source | Fallback |
|---|---|---|---|
| `{date:YYYY-MM-DD}` | `2024-10-15` | EXIF DateTimeOriginal | File creation date |
| `{date:YYYY}` | `2024` | EXIF DateTimeOriginal | File creation year |
| `{date:MM}` | `10` | EXIF DateTimeOriginal | File creation month |
| `{date:DD}` | `15` | EXIF DateTimeOriginal | File creation day |
| `{date:MM-MMMM}` | `10-October` | EXIF DateTimeOriginal | — |
| `{time:HHmmss}` | `143022` | EXIF DateTimeOriginal | File creation time |
| `{camera_make}` | `Canon` | EXIF Make | `UnknownMake` |
| `{camera_model}` | `EOS-R5` | EXIF Model | `UnknownCamera` |
| `{lens_model}` | `RF-24-70mm` | EXIF LensModel | `UnknownLens` |
| `{focal_length}` | `35mm` | EXIF FocalLength | `0mm` |
| `{iso}` | `1600` | EXIF ISOSpeedRatings | `ISO0` |
| `{aperture}` | `f2.8` | EXIF FNumber | `f0` |
| `{shutter}` | `1_2000s` | EXIF ExposureTime | `0s` |
| `{gps_lat}` | `35.6762N` | EXIF GPSLatitude | *(empty)* |
| `{gps_lon}` | `139.6503E` | EXIF GPSLongitude | *(empty)* |
| `{gps_place}` | `Tokyo` | Reverse geocode (Pro) | *(empty)* |
| `{codec}` | `H264` | FFmpeg video stream | *(empty for images)* |
| `{resolution}` | `4K` | FFmpeg video stream | *(empty for images)* |
| `{fps}` | `30fps` | FFmpeg video stream | *(empty for images)* |
| `{ext}` | `CR3` | File extension (uppercase) | Original extension |
| `{seq:04d}` | `0042` | Auto-increment per batch | Required |
| `{text:MyProject}` | `MyProject` | User-defined literal | — |

### 7.2 Pattern Examples

```bash
# Date + camera + sequence (default)
{date:YYYY-MM-DD}_{camera_model}_{seq:04d}
→ 2024-10-15_EOS-R5_0001.CR3

# Full EXIF detail
{date:YYYY-MM-DD}_{time:HHmmss}_{camera_model}_{lens_model}_{focal_length}_ISO{iso}_{seq:04d}
→ 2024-10-15_143022_EOS-R5_RF-24-70mm_35mm_ISO1600_0001.CR3

# Video-optimized
{date:YYYY-MM-DD}_{codec}_{resolution}_{fps}_{seq:04d}
→ 2024-10-15_H264_4K_30fps_0001.MP4

# Client project
{text:WeddingSmith}_{date:YYYY-MM-DD}_{seq:04d}
→ WeddingSmith_2024-10-15_0001.CR3

# Folder pattern: year / month-name
{date:YYYY}/{date:MM-MMMM}
→ 2024/10-October/
```

### 7.3 Validation Rules

- Patterns must include at least one unique component (`{date:*}`, `{time:*}`, or `{seq:*}`) to prevent filename collisions
- Illegal filename characters (`/`, `\`, `:`, `*`, `?`, `"`, `<`, `>`, `|`) are automatically sanitized to `-` in resolved values
- Maximum rendered filename length: 255 bytes (filesystem limit)
- Pattern validation happens at startup before any files are touched — invalid patterns exit with code `3` and a descriptive error message

---

## 8. Supported File Formats

### 8.1 Image Formats

| Category | Extensions | Metadata Crate |
|---|---|---|
| JPEG | JPG, JPEG, JPE, JFIF | `kamadak-exif` |
| Apple Formats | HEIC, HEIF | `kamadak-exif` |
| Canon RAW | CR2, CR3 | `kamadak-exif` |
| Nikon RAW | NEF | `kamadak-exif` |
| Sony RAW | ARW | `kamadak-exif` |
| Fujifilm RAW | RAF | `kamadak-exif` |
| Olympus RAW | ORF | `kamadak-exif` |
| Panasonic RAW | RW2 | `kamadak-exif` |
| Adobe DNG | DNG | `kamadak-exif` |
| TIFF | TIF, TIFF | `kamadak-exif` |
| PNG / BMP | PNG, BMP, GIF | `kamadak-exif` (partial) |

### 8.2 Video Formats

| Category | Extensions | Metadata Crate |
|---|---|---|
| Apple QuickTime | MOV, M4V | `ffmpeg-next` |
| MPEG-4 | MP4, MPEG | `ffmpeg-next` |
| AVCHD | MTS, M2TS | `ffmpeg-next` |
| AVI | AVI | `ffmpeg-next` |

---

## 9. Technical Architecture

### 9.1 Crate Dependencies

```toml
[dependencies]
# Core
clap          = { version = "4", features = ["derive"] }   # CLI parsing
kamadak-exif  = "0.5"                                       # EXIF from images
ffmpeg-next   = "6.0"                                       # Video metadata
rayon         = "1.8"                                       # Parallel processing

# UX
indicatif     = "0.17"    # Progress bars
colored       = "2.0"     # Terminal colors

# Config & serialization
serde         = { version = "1", features = ["derive"] }
toml          = "0.8"
serde_json    = "1"

# Utilities
walkdir       = "2"       # Recursive directory traversal
chrono        = "0.4"     # Date/time formatting
anyhow        = "1"       # Error handling
thiserror     = "1"       # Custom error types
```

### 9.2 Processing Pipeline

```
Input path(s)
     │
     ▼
 File Discovery (walkdir, filtered by extension)
     │
     ▼
 Metadata Extraction (rayon parallel)
 ├── Images → kamadak-exif
 └── Videos → ffmpeg-next
     │
     ▼
 Pattern Resolution (per file)
 ├── Token substitution
 ├── Fallback application
 └── Filename collision check
     │
     ▼
 Dry-run? ──Yes──▶ Print diff table → Exit
     │No
     ▼
 File Operations (rayon parallel)
 ├── Create destination directories
 ├── Move or copy files
 └── Write undo log (.forg-undo.json)
     │
     ▼
 Results Output (text or JSON)
```

### 9.3 Key Technical Constraints

- **Single static binary** — no runtime dependencies; link FFmpeg statically for distribution builds
- **Zero unsafe code** in core logic (enforced via `#![forbid(unsafe_code)]` outside of FFI crates)
- **Memory target** — peak heap usage under 50MB during processing of 1,000-file batches
- **Throughput target** — ≥ 500 files/minute on a 4-core machine; ≥ 1,500 files/minute on Apple Silicon M-series
- **Atomicity** — file operations write to a temp path first, then rename atomically; partial batches never corrupt the destination
- **Cross-platform paths** — use `std::path::Path` throughout; never hardcode `/` or `\` separators
- **Exit on first fatal error** only; per-file errors are collected and reported in the summary

### 9.4 Config File Location

```
macOS/Linux:  ~/.config/forg/config.toml
Windows:      %APPDATA%\forg\config.toml
```

---

## 10. Configuration & Presets

### 10.1 Global Config (`config.toml`)

```toml
[defaults]
pattern       = "{date:YYYY-MM-DD}_{camera_model}_{seq:04d}"
folder        = "{date:YYYY}/{date:MM}"
on_conflict   = "skip"       # skip | overwrite | rename
threads       = 0            # 0 = auto (CPU core count)
output_format = "text"       # text | json

[pro]
api_key       = ""           # Required for GPS reverse-geocoding
```

### 10.2 Preset File (`~/.config/forg/presets/`)

Each preset is a standalone `.toml` file:

```toml
# ~/.config/forg/presets/wedding-client.toml

name        = "wedding-client"
description = "Full EXIF pattern for wedding shoots"
pattern     = "{date:YYYY-MM-DD}_{camera_model}_{lens_model}_{seq:04d}"
folder      = "{date:YYYY}/{text:Weddings}/{date:YYYY-MM-DD}"
dest        = "~/Clients/Weddings"
on_conflict = "rename"
```

### 10.3 Project-Level Config

If a `.forg.toml` file exists in the current working directory, it takes precedence over the global config. This enables teams to commit a shared config to a project repository:

```toml
# .forg.toml (committed to project repo)
pattern = "{date:YYYY-MM-DD}_{codec}_{resolution}_{seq:04d}"
folder  = "{date:YYYY}/{text:ProjectAlpha}"
```

---

## 11. Distribution Strategy

### 11.1 Free / Open Source Tier (MIT)

| Channel | Command |
|---|---|
| **Homebrew** (macOS/Linux) | `brew install forg` |
| **Cargo** (all platforms) | `cargo install forg` |
| **GitHub Releases** | Pre-built binaries for macOS (arm64/x86_64), Linux (x86_64), Windows (x86_64) |
| **AUR** (Arch Linux) | `yay -S forg` |

All core features (F-01 through F-11) are free and open source.

### 11.2 Pro Tier

Pro is a separately distributed binary (`forg-pro`) — same codebase, compiled with the `pro` feature flag enabled. Distributed via a license-keyed download page.

| Feature | Free | Pro |
|---|---|---|
| EXIF parsing & organizing | ✅ | ✅ |
| Pattern engine (all 21 tokens) | ✅ | ✅ |
| Preset management | ✅ | ✅ |
| Parallel processing | ✅ | ✅ |
| Dry-run & undo log | ✅ | ✅ |
| GPS reverse-geocoding | ❌ | ✅ |
| Watch mode | ❌ | ✅ |
| Priority support | ❌ | ✅ |

**Pro pricing:** $9.99 one-time purchase. No subscription.

---

## 12. Success Metrics

| Metric | Definition | Target (6mo) | Target (12mo) |
|---|---|---|---|
| GitHub Stars | Cumulative stars on main repo | 500 | 2,000 |
| Homebrew Installs | Cumulative `brew install forg` | 1,000 | 5,000 |
| Cargo Downloads | Cumulative `cargo install forg` | 800 | 3,000 |
| Pro Conversion Rate | Free users who purchase Pro | 6% | 10% |
| Processing Throughput | Files/minute on 4-core machine | ≥ 500 | ≥ 800 |
| Open Issues (bugs) | Open bug reports at any time | < 10 | < 5 |
| Crash Rate | Runs ending with unexpected panic | < 0.1% | < 0.05% |

---

## 13. Release Plan

| Version | Timeline | Scope |
|---|---|---|
| **v0.1 — Alpha** | Month 1 | Core pipeline: JPEG/RAW EXIF parsing, basic rename + move, single hardcoded pattern, dry-run |
| **v0.2** | Month 2 | Full pattern engine (all tokens), EXIF fallbacks, `--recursive`, parallel processing with `rayon` |
| **v0.3** | Month 3 | Video metadata via `ffmpeg-next`, progress bar, JSON output, duplicate detection |
| **v1.0 — Launch** | Month 4 | Preset system, undo log, `forg info`, project-level config, Homebrew formula, GitHub Release CI |
| **v1.1** | Month 5–6 | Watch mode, `forg undo` command, Windows binary, AUR package |
| **v1.2 — Pro** | Month 7–8 | GPS reverse-geocoding, Pro binary distribution, license key validation |

---

## 14. Risks & Mitigations

| Risk | Severity | Mitigation |
|---|---|---|
| `kamadak-exif` doesn't support a specific RAW format (e.g. new Canon R-series) | High | Maintain an escape hatch: shell out to `exiftool` if installed and the crate returns no data |
| FFmpeg static linking increases binary size beyond 20MB | Medium | Use a minimal FFmpeg build with only the required demuxers; document dynamic linking as an alternative |
| Pattern engine allows filename collisions on edge cases | Medium | Always append a collision counter suffix before overwriting; document guaranteed-unique token combos |
| Rust compile times slow down contributor onboarding | Low | Use `sccache` in CI; provide a pre-built dev binary for non-Rust contributors to test with |
| ExifTool already solves this; perceived redundancy | Low | Differentiate on UX: human-readable patterns, preset management, sane defaults, and a single installable binary |

---

## 15. Open Questions

- Should `{seq}` reset per destination folder or be global across the entire batch?
- Should the undo log be stored alongside the destination files or in a central `~/.config/forg/logs/` directory?
- Is watch mode (F-14) better implemented as a daemon (`forg daemon start`) or as a blocking foreground process?
- Should GPS reverse-geocoding use an online API (requires internet) or a bundled offline database (increases binary size by ~300MB)?
- Is a Windows installer (`.msi` via `cargo-wix`) necessary for v1.0, or is a `.zip` binary sufficient?
- Should the Pro license be per-machine (tied to hardware ID) or per-user (tied to email + key)?

---

*— End of Document —*

*PRD · File Organizer CLI · v1.0 · April 28, 2026*
