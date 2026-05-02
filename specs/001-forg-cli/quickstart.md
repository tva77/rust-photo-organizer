# Quickstart: Building & Running `forg`

**Branch**: `001-forg-cli` | **Date**: 2026-04-28

---

## Prerequisites

| Tool | Version | Purpose |
|------|---------|---------|
| Rust stable toolchain | ≥ 1.75 | Build |
| `cargo` | bundled with Rust | Build & test |
| FFmpeg static libs | 6.x (minimal build) | `ffmpeg-next` link target |
| `pkg-config` | any | FFmpeg lib discovery |

### Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup toolchain install stable
```

### Build FFmpeg (minimal static — macOS/Linux)

```bash
# Example minimal FFmpeg build (adapt prefix as needed)
./configure \
  --prefix=/opt/ffmpeg-static \
  --disable-everything \
  --enable-demuxer=mov,mp4,matroska,avi \
  --enable-protocol=file \
  --disable-programs \
  --disable-doc \
  --enable-static \
  --disable-shared
make -j$(nproc)
make install
export PKG_CONFIG_PATH=/opt/ffmpeg-static/lib/pkgconfig
```

---

## Build

```bash
# Clone (once the repo is initialised)
git clone <repo-url> forg
cd forg

# Development build
cargo build

# Release build (optimised, for benchmarking)
cargo build --release

# Binary location
./target/release/forg --version
```

---

## Run Tests

```bash
# All unit + integration tests
cargo test

# Specific integration suite
cargo test --test run_basic

# Throughput benchmark (requires release build environment)
cargo bench --bench throughput
```

---

## Basic Usage

### Preview what would happen (always start here)

```bash
forg run ~/DCIM --dest ~/Photos --dry-run
```

Prints a table of planned renames. No files are touched.

### Organise files with defaults

```bash
forg run ~/DCIM --dest ~/Photos
```

Moves files to `~/Photos/YYYY/MM/YYYY-MM-DD_CameraModel_0001.ext`.

### Custom pattern

```bash
forg run ~/DCIM --dest ~/Photos \
  --pattern "{date:YYYY-MM-DD}_{camera_model}_{lens_model}_{seq:04d}" \
  --folder "{date:YYYY}/{date:MM-MMMM}"
```

### Inspect a single file's metadata

```bash
forg info ~/DCIM/IMG_0001.CR3
forg info ~/DCIM/clip.mp4 --output json
```

### Save a preset

```bash
forg preset save wedding-client \
  --pattern "{date:YYYY-MM-DD}_{camera_model}_{seq:04d}" \
  --dest ~/Clients/Weddings

forg preset list
forg run ~/DCIM --preset wedding-client --dry-run
```

### Undo last run

```bash
forg undo
```

### JSON output for scripting

```bash
forg run ~/DCIM --dest ~/Photos --output json | jq '.summary'
```

---

## Config File

Place `.forg.toml` in your working directory for project-level defaults:

```toml
default_pattern = "{date:YYYY-MM-DD}_{camera_model}_{seq:04d}"
default_folder  = "{date:YYYY}/{date:MM}"
on_conflict     = "skip"
threads         = 0  # 0 = all cores
```

Global config lives at `~/.config/forg/config.toml` with the same schema.  
Precedence: `.forg.toml` (cwd) > `~/.config/forg/config.toml` > built-in defaults > CLI flags (always win).

---

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Success |
| `1` | Partial success (some files errored) |
| `2` | Fatal (no undo log, etc.) |
| `3` | Bad pattern / missing uniqueness token |
| `4` | Path not found |

---

## Linting & Quality Gates

```bash
# Clippy (zero warnings enforced)
cargo clippy -- -D warnings

# Format check
cargo fmt --check

# Run all checks (mirrors CI)
cargo test && cargo clippy -- -D warnings && cargo fmt --check
```
