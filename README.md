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
- `--threads <n>` — Number of parallel threads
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
