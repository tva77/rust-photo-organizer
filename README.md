# forg — File Organizer CLI

A fast, cross-platform command-line tool that renames and organizes photos and videos using EXIF metadata. Built in Rust for maximum performance.

## Features

- **EXIF-based organization** — Sort and rename files by date, camera model, lens, GPS, and more
- **Pattern engine** — Custom filename and folder structures using 21+ metadata fields
- **Presets** — Save and reuse common organization configurations
- **Dry-run mode** — Preview all changes before applying them
- **Parallel processing** — Handle thousands of files efficiently using all CPU cores
- **Undo support** — Full undo capability with operation logs
- **Video support** — Optional video metadata extraction (enable with `video` feature)
- **Cross-platform** — Works on macOS, Linux, and Windows

## System Dependencies (macOS)

The video feature requires FFmpeg libraries. Install with Homebrew:

```bash
brew install pkgconf ffmpeg
```

If the build still fails with header file not found errors, set the PKG_CONFIG_PATH environment variable:

```bash
export PKG_CONFIG_PATH="/opt/homebrew/lib/pkgconfig:/usr/local/lib/pkgconfig"
```

Then run the build command again.

## Installation

### From source (Cargo)

```bash
cargo install --path .
```

### With video support

```bash
cargo install --path . --features video
```

## Quick Start

```bash
# Organize photos by date into folders
forg run ./photos --dest ./organized --pattern "{YYYY}-{MM}-{DD}_{OriginalName}"

# Preview changes without applying them
forg run ./photos --dest ./organized --pattern "{YYYY}-{MM}-{DD}_{CameraModel}" --dry-run

# Use a preset (save your common configurations)
forg preset save date-original --folder "{YYYY}/{MM}" --pattern "{OriginalName}"
forg run ./photos --preset date-original --dest ./organized
forg preset save wedding --pattern "{YYYY}{MM}{DD}_{Seq}"
forg run ./wedding_photos --preset wedding --dest ./organized

# Show EXIF metadata for a file
forg info ./photo.jpg

# Undo last operation
forg undo
```

## Commands

### `run` — Organize files

```bash
forg run <source> [options]
```

**Options:**
- `-d, --dest <path>` — Destination directory (default: organized/)
- `-p, --pattern <pattern>` — Filename pattern
- `--folder <pattern>` — Folder structure pattern
- `--preset <name>` — Use a saved preset
- `--dry-run` — Preview changes without applying
- `-r, --recursive` — Process subdirectories
- `--copy` — Copy files instead of moving
- `--on-conflict <strategy>` — Conflict resolution: skip, rename, or overwrite
- `--threads <n>` — Number of CPU threads for parallel EXIF extraction (default: all cores)
- `--io-concurrency <n>` — Max concurrent file I/O operations (default: 4)
- `--chunk-size <n>` — Files per processing chunk (default: 1000)
- `--no-progress` — Disable progress bar output
- `--undo-log <path>` — Custom undo log location

### `info` — Show file metadata

```bash
forg info <file> [--output json|table]
```

### `preset` — Manage presets

```bash
forg preset save <name> [options]   # Save current configuration
forg preset list                    # List all presets
forg preset show <name>             # Show preset details
forg preset export <name>           # Export preset to JSON
forg preset import <file>           # Import preset from file
forg preset delete <name>           # Remove a preset
```

### `undo` — Revert operations

```bash
forg undo [--dry-run] [--undo-log <path>]
```

## Performance Tuning

The three parameters that most affect throughput are `--threads`, `--io-concurrency`, and `--chunk-size`. The right values depend on where your files live.

### External HDD via USB

USB drives have high seek latency. Keep threads low to avoid I/O contention and raise `io-concurrency` to hide latency.

```bash
forg run /Volumes/tvaext/fotos/Tenorshare1 \
  --preset date-original \
  --dest /Volumes/tvaext/fotos \
  -r \
  --chunk-size 1000 \
  --threads 2 \
  --io-concurrency 12
```

### NAS (network-attached storage, SMB/NFS)

NAS throughput is dominated by network latency. High `io-concurrency` pipelines requests while earlier ones are in-flight. Keep threads moderate.

```bash
forg run /Volumes/nas/photos \
  --preset date-original \
  --dest /Volumes/nas/organized \
  -r \
  --chunk-size 500 \
  --threads 4 \
  --io-concurrency 32
```

### Network drive / cloud-mounted (e.g. rclone mount, S3FS)

Cloud-mounted filesystems have very high latency per operation. Maximize concurrency and use smaller chunks so progress is visible earlier.

```bash
forg run /mnt/cloud/photos \
  --preset date-original \
  --dest /mnt/cloud/organized \
  -r \
  --chunk-size 200 \
  --threads 2 \
  --io-concurrency 64
```

### Local SSD (internal drive)

Fast random I/O means you can use all CPU cores and a large chunk size.

```bash
forg run ~/Pictures \
  --preset date-original \
  --dest ~/Organized \
  -r \
  --chunk-size 2000 \
  --io-concurrency 8
```

### Large archive (300K+ files), any drive

Add `--no-progress` to eliminate progress bar overhead and let the pipelined stages run at full speed.

```bash
forg run /path/to/archive \
  --preset date-original \
  --dest /path/to/dest \
  -r \
  --chunk-size 1000 \
  --threads 4 \
  --io-concurrency 16 \
  --no-progress
```

### Parameter Reference

| Parameter | Default | Slow/high-latency drive | Fast local SSD |
|-----------|---------|------------------------|----------------|
| `--threads` | all cores | 2–4 | all cores |
| `--io-concurrency` | 4 | 12–64 | 8–16 |
| `--chunk-size` | 1000 | 500–1000 | 1000–2000 |

> **Tip:** Run with `--dry-run` first to validate your pattern and destination before moving 350K files.

## Pattern Syntax

Use placeholders in patterns to include metadata:

| Placeholder | Description | Example |
|-------------|-------------|---------|
| `{YYYY}` | 4-digit year | 2024 |
| `{MM}` | 2-digit month | 01 |
| `{DD}` | 2-digit day | 15 |
| `{HH}` | Hour (24h) | 14 |
| `{NN}` | Minutes | 30 |
| `{SS}` | Seconds | 45 |
| `{OriginalName}` | Original filename | IMG_1234 |
| `{CameraModel}` | Camera model | Canon EOS R5 |
| `{LensModel}` | Lens model | RF 24-70mm |
| `{Seq}` | Auto-incrementing sequence | 0001 |

### Examples

```bash
# Date-based folders with camera model in filename
forg run ./photos --folder "{YYYY}/{MM}" --pattern "{DD}_{CameraModel}_{Seq}"

# Flat structure with full timestamp
forg run ./photos --pattern "{YYYY}{MM}{DD}_{HH}{NN}{SS}_{OriginalName}"
```

## Configuration

Configuration and presets are stored in:

- **macOS/Linux**: `~/.config/forg/config.toml`
- **Windows**: `%APPDATA%\forg\config.toml`

## Supported Formats

- **Photos**: JPEG, HEIC, TIFF, PNG, and major RAW formats (CR2, CR3, NEF, ARW, RAF, ORF, RW2, DNG)
- **Video**: MP4, MOV, AVI, MKV (with `video` feature enabled)

## Building

```bash
# Standard build
cargo build --release

# With video support
cargo build --release --features video

# Run tests
cargo test

# Run benchmarks
cargo bench
```

## License

MIT License — See [LICENSE](./LICENSE) for details.

## Contributing

Contributions welcome! Please ensure:
- Code follows the existing style
- All tests pass (`cargo test`)
- New features include tests
- Unsafe code is not used (`#![forbid(unsafe_code)]`)
