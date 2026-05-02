# Research: File Organizer CLI (`forg`)

**Phase**: 0 — Resolve all NEEDS CLARIFICATION from Technical Context  
**Branch**: `001-forg-cli` | **Date**: 2026-04-28

---

## 1. EXIF Library: `kamadak-exif` vs Alternatives

**Decision**: Use `kamadak-exif 0.5` (pure Rust, no C deps)  
**Rationale**: Mandated by constitution. Zero unsafe surface for image metadata; decodes JPEG, HEIC (via BMFF reader), TIFF-based RAWs. Canon CR3 requires the `bmff` feature flag. No runtime linking needed — critical for static binary goal.  
**Alternatives considered**:
- `rexiv2`: wraps `libexiv2` (C++) — violates single static binary principle.
- `exiftool` (subprocess): adds runtime Perl dep — violates Principle I.
- `little-exif`: pure Rust but limited RAW format coverage vs kamadak.

**Open item resolved**: CR3 support requires `kamadak-exif` with feature `"canon_cr3"` or `"bmff"`. Fuji RAF and Sony ARW are TIFF-based and work without extra features.

---

## 2. Video Metadata: `ffmpeg-next` Static Linking

**Decision**: Use `ffmpeg-next 6.0` with static link via `pkg-config` pointing to a minimal FFmpeg build  
**Rationale**: Constitution mandates `ffmpeg-next`; extraction of codec/resolution/fps/creation-date from MOV, MP4, MTS, AVI, M4V requires a real demuxer. Static link keeps the binary self-contained.  
**Alternatives considered**:
- `mp4parse` (pure Rust): covers MP4/ISOBMFF only; no MOV, MTS, AVI support.
- `gstreamer` Rust bindings: large C dep tree, hard to statically link under 20 MB.
- `ffprobe` subprocess: requires FFmpeg on host — violates Principle I for distribution builds.

**Binary size mitigation**: Build FFmpeg with `--disable-everything --enable-demuxer=mov,mp4,matroska,avi --enable-decoder=none --enable-protocol=file`. Expected size contribution ≈ 8–12 MB; total binary target ≤ 20 MB is achievable.  

**FFI isolation**: `metadata/video.rs` is the only crate allowed to use `unsafe`. Mark crate root `#![allow(unsafe_code)]` in that file only; all other crates keep `#![forbid(unsafe_code)]`.

---

## 3. Parallel Pipeline: `rayon` Work-Stealing

**Decision**: `rayon 1.8` with `par_iter` over the `FileRecord` collection  
**Rationale**: Constitution-mandated. Work-stealing thread pool automatically uses all CPU cores. EXIF parsing is CPU-bound (deserialise bytes → struct); file move is I/O-bound. Rayon handles both via adaptive work-stealing.  
**Alternatives considered**:
- `tokio` async: Better for high-concurrency network I/O; adds complexity for local FS moves with no clear throughput benefit over rayon.
- Manual thread pool: Unnecessary given rayon's maturity.

**Heap bounding strategy**: Process files in chunks of 256; do not hold all `FileRecord` structs in memory simultaneously. Estimated per-record heap: ~2 KB (paths + metadata strings) → 256 × 2 KB = 512 KB per chunk, well within 50 MB limit for 1,000 files.

---

## 4. Atomic File Move Strategy

**Decision**: Temp-then-rename within same filesystem volume; cross-volume copies use write-then-rename-then-delete-original  
**Rationale**: `std::fs::rename` is atomic on POSIX within same mount point. Cross-volume moves (source and dest on different disks) require copy-then-delete. The executor must detect this case.  
**Implementation**:
1. Compute destination path.
2. If same device (compare `std::fs::metadata.dev()` on Linux/macOS): `fs::rename(src, dest)`.
3. If different device: `fs::copy(src, tmp_dest)` → verify checksum (optional, `--verify` flag) → `fs::rename(tmp_dest, dest)` → `fs::remove_file(src)`.

---

## 5. Token Pattern Grammar

**Decision**: Token syntax: `{token_name}` or `{token_name:format_spec}`  
**Rationale**: Spec defines 21 tokens. Format specs are date format strings (e.g., `YYYY-MM-DD`) or zero-pad integers (e.g., `04d`).  
**Grammar (EBNF)**:
```
pattern    ::= (literal | token)*
token      ::= '{' name (':' format_spec)? '}'
name       ::= [a-z_]+
format_spec::= date_fmt | int_fmt | [^\}]+
```
**Token inventory** (from spec + PRD):

| Token | Source | Format spec |
|-------|--------|-------------|
| `{date}` | EXIF DateTimeOriginal | `YYYY-MM-DD` (default) |
| `{time}` | EXIF DateTimeOriginal | `HH-MM-SS` (default) |
| `{year}` | EXIF DateTimeOriginal | 4-digit |
| `{month}` | EXIF DateTimeOriginal | 2-digit |
| `{day}` | EXIF DateTimeOriginal | 2-digit |
| `{camera_make}` | EXIF Make | — |
| `{camera_model}` | EXIF Model | — |
| `{lens_model}` | EXIF LensModel | — |
| `{focal_length}` | EXIF FocalLength | mm integer |
| `{iso}` | EXIF ISO | integer |
| `{aperture}` | EXIF FNumber | f/N.N |
| `{shutter}` | EXIF ExposureTime | 1/N |
| `{width}` | EXIF / video | pixels |
| `{height}` | EXIF / video | pixels |
| `{gps_lat}` | EXIF GPSLatitude | decimal |
| `{gps_lon}` | EXIF GPSLongitude | decimal |
| `{codec}` | ffmpeg video stream | string |
| `{resolution}` | video width×height | 4K/1080p/etc. |
| `{fps}` | video frame rate | integer |
| `{seq}` | per-folder counter | `04d` (default) |
| `{ext}` | file extension | lowercase |

**Uniqueness guarantee tokens**: `{date:*}`, `{time:*}`, `{seq:*}` — at least one required.

---

## 6. `{seq}` Counter Scope

**Decision**: Per-destination-folder, reset per run  
**Rationale**: Spec assumption §Assumptions explicitly states "per-destination-folder reset produces more predictable numbering within each date folder." Global counter would produce sparse, context-free numbering.  
**Implementation**: Build a `HashMap<PathBuf, AtomicU64>` keyed by dest folder during the plan phase; the plan phase is single-threaded to sequence deterministically before rayon takes over for I/O.

---

## 7. Conflict Handling Modes

**Decision**: `--on-conflict skip|overwrite|rename` with `skip` as default  
**Rationale**: FR-008, Principle III. "rename" auto-appends `_1`, `_2`, … suffix before extension until no collision.  
**Edge case**: `{seq}` counter overflow (e.g., `{seq:04d}` with > 9999 files in one folder) — produce `{seq}` value without zero-padding (e.g., `10000`) and log a warning. Filename byte limit check (255 bytes) still applies.

---

## 8. Undo Log Schema

**Decision**: `.forg-undo.json` written to destination dir root (overridable via `--undo-log`)  
**Rationale**: Spec FR-009; assumption §Assumptions (central storage deferred).  
**Schema** (public contract per constitution — breaking changes require MAJOR bump):
```json
{
  "schema_version": 1,
  "run_id": "<uuid>",
  "timestamp": "<RFC 3339>",
  "consumed": false,
  "operations": [
    {
      "op": "move" | "copy",
      "src": "/original/path/file.CR3",
      "dest": "/dest/path/2024/04/2024-04-28_Canon_0001.CR3"
    }
  ]
}
```
`forg undo` processes `operations` in reverse order. Sets `consumed: true` on completion.

---

## 9. Config Hierarchy

**Decision**: `.forg.toml` (cwd) > `~/.config/forg/config.toml` > built-in defaults  
**Rationale**: Constitution Technical Constraints mandate this order.  
**Implementation**: `config/loader.rs` merges TOML structs using serde's `#[serde(default)]` + manual layer merge. CLI flags always win over config file values.

---

## 10. Preset Storage & Format

**Decision**: `~/.config/forg/presets/<name>.toml` (one file per preset)  
**Rationale**: FR-010; spec acceptance scenario US-3.1 specifies this exact path.  
**Preset schema**:
```toml
name = "wedding-client"
pattern = "{date:YYYY-MM-DD}_{camera_model}_{seq:04d}"
folder = "{date:YYYY}/{date:MM}"
dest = "~/Clients/Weddings"
on_conflict = "skip"  # optional
threads = 0           # optional; 0 = all cores
```
Breaking changes to this schema require MAJOR version bump (constitution).

---

## 11. Progress Bar & Output Modes

**Decision**: `indicatif` for human-readable progress; suppressed by `--quiet`; replaced by JSON stream with `--output json`  
**Rationale**: FR-015, FR-013. `indicatif` writes to stderr so stdout remains clean for JSON piping.  
**JSON output timing**: Emit final JSON report to stdout only after all file operations complete. Do not stream per-file events (simplifies schema version 1).

---

## 12. Interrupt Handling (Ctrl-C)

**Decision**: Catch SIGINT/SIGTERM via `ctrlc` crate; drain rayon pool, write partial undo log, exit with code `1`  
**Rationale**: Spec edge case — "are partial moves rolled back or logged?" Decision: logged (not rolled back), consistent with Principle III non-destructive baseline. `--dry-run` is the recommended prevention.  
**Alternatives considered**: Full rollback on interrupt — complex cross-volume semantics make this unreliable; undo log is a simpler and auditable substitute.

---

## 13. Supported File Extensions

**Images (EXIF)**: `.jpg`, `.jpeg`, `.heic`, `.heif`, `.tif`, `.tiff`, `.cr2`, `.cr3` (Canon), `.nef` (Nikon), `.arw` (Sony), `.raf` (Fuji), `.orf` (Olympus), `.rw2` (Panasonic), `.dng`, `.rwl` (Leica)  
**Video**: `.mov`, `.mp4`, `.mts`, `.avi`, `.m4v`  
**Unknown extensions**: skipped silently, counted in summary (FR-001/US-1.4)

---

## 14. Minimum Rust Version (MSRV)

**Decision**: Rust 1.75 (stable, released Nov 2023)  
**Rationale**: `clap 4.4` requires 1.74; `kamadak-exif 0.5.5` compiles on 1.65+; `rayon 1.8` requires 1.63+. 1.75 provides `impl Trait` in function pointer types needed for clean `clap` derive usage.  
**CI**: Pin via `rust-toolchain.toml` with `channel = "stable"` and `components = ["clippy", "rustfmt"]`.
