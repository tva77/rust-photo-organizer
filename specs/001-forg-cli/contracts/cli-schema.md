# CLI Contract: `forg`

**Phase**: 1 — Design  
**Branch**: `001-forg-cli` | **Date**: 2026-04-28  
**Status**: Authoritative contract — changes require spec update + MAJOR/MINOR version bump per exit-code and preset stability rules.

---

## Global Flags

| Flag | Type | Default | Description |
|------|------|---------|-------------|
| `--output <FORMAT>` | `human\|json` | `human` | Output format for all commands |
| `--quiet` | bool | false | Suppress progress bar and non-error stdout |
| `--version` | — | — | Print `forg <version>` and exit 0 |
| `--help` | — | — | Print help and exit 0 |

---

## Commands

### `forg run <SOURCE>`

Organise files from `<SOURCE>` into `--dest`.

```
forg run <SOURCE> [OPTIONS]
```

| Argument/Flag | Type | Default | Description |
|---------------|------|---------|-------------|
| `<SOURCE>` | path | *required* | Source directory |
| `--dest <PATH>` | path | *required* (or from config/preset) | Destination directory |
| `--pattern <STR>` | string | `{date:YYYY-MM-DD}_{camera_model}_{seq:04d}` | Filename pattern |
| `--folder <STR>` | string | `{date:YYYY}/{date:MM}` | Folder hierarchy pattern |
| `--preset <NAME>` | string | — | Load pattern+dest from named preset (overrides --pattern/--dest) |
| `--dry-run` | bool | false | Preview renames without touching files |
| `--recursive` / `-r` | bool | false | Walk source subdirectories |
| `--copy` | bool | false | Copy files instead of moving |
| `--on-conflict <MODE>` | `skip\|overwrite\|rename` | `skip` | Collision handling |
| `--threads <N>` | uint | 0 (all cores) | Worker thread count |
| `--undo-log <PATH>` | path | `<dest>/.forg-undo.json` | Override undo log path |

**Exit codes**:
- `0` — All files processed successfully
- `1` — Partial success (some files errored or skipped)
- `3` — Invalid `--pattern` (fails validation before any I/O)
- `4` — `<SOURCE>` or `--dest` path does not exist

---

### `forg info <FILE>`

Print all parseable metadata for a single file.

```
forg info <FILE> [--output human|json]
```

| Argument/Flag | Type | Default | Description |
|---------------|------|---------|-------------|
| `<FILE>` | path | *required* | File to inspect |
| `--output` | `human\|json` | `human` | Output format |

**Exit codes**:
- `0` — Metadata extracted (possibly partial)
- `4` — File not found

---

### `forg undo`

Reverse all file operations from the most recent run.

```
forg undo [--undo-log <PATH>] [--dry-run] [--output human|json]
```

| Flag | Type | Default | Description |
|------|------|---------|-------------|
| `--undo-log <PATH>` | path | `<cwd>/.forg-undo.json` | Explicit undo log path |
| `--dry-run` | bool | false | Print planned reversals without executing them |
| `--output` | `human\|json` | `human` | Output format |

**Exit codes**:
- `0` — All operations reversed
- `1` — Partial reversal (some files already moved/deleted)
- `4` — No undo log found at the expected path, log already consumed, or explicit `--undo-log` path not found

---

### `forg preset save <NAME>`

Save a named preset.

```
forg preset save <NAME> [OPTIONS]
```

| Argument/Flag | Type | Default | Description |
|---------------|------|---------|-------------|
| `<NAME>` | string | *required* | Preset name (`[a-zA-Z0-9_-]+`) |
| `--pattern <STR>` | string | — | Filename pattern to save |
| `--folder <STR>` | string | — | Folder pattern to save |
| `--dest <PATH>` | path | — | Destination path to save |
| `--on-conflict <MODE>` | `skip\|overwrite\|rename` | — | Conflict mode to save |

**Exit codes**: `0` success, `3` invalid pattern.

---

### `forg preset list`

Print all preset names, one per line.

```
forg preset list
```

**Exit codes**: `0` always (empty output if no presets).

---

### `forg preset show <NAME>`

Print the TOML content of a preset.

```
forg preset show <NAME>
```

**Exit codes**: `0` success, `4` preset not found.

---

### `forg preset export <NAME>`

Print preset TOML to stdout (pipeable to file).

```
forg preset export <NAME>
```

**Exit codes**: `0` success, `4` preset not found.

---

### `forg preset import <FILE>`

Import a preset from a TOML file.

```
forg preset import <FILE>
```

**Exit codes**: `0` success, `3` invalid pattern in file, `4` file not found.

---

### `forg preset delete <NAME>`

Delete a named preset.

```
forg preset delete <NAME>
```

**Exit codes**: `0` success, `4` preset not found.

---

## Exit Code Reference (Public Contract)

| Code | Meaning |
|------|---------|
| `0` | Success — all operations completed |
| `1` | Partial success — some files had per-file errors |
| `2` | Fatal error — unrecoverable batch failure (e.g., destination filesystem unavailable, executor panic) |
| `3` | Bad arguments — invalid pattern or missing uniqueness token |
| `4` | Path not found — source, dest, preset, undo log, or import file path missing or not found |

> **Stability**: Exit codes are a public contract. Adding or changing codes is a MAJOR version bump.

---

## Token Reference (Pattern Engine)

| Token | Description | Format spec | Example output |
|-------|-------------|-------------|----------------|
| `{date}` | Shot date | `YYYY-MM-DD` | `2024-04-28` |
| `{time}` | Shot time | `HH-MM-SS` | `14-30-00` |
| `{year}` | Year | 4-digit | `2024` |
| `{month}` | Month | `01`–`12` | `04` |
| `{day}` | Day | `01`–`31` | `28` |
| `{camera_make}` | Camera brand | — | `Canon` |
| `{camera_model}` | Camera model | — | `EOS-R5` |
| `{lens_model}` | Lens name | — | `RF50mm-F1-2L` |
| `{focal_length}` | Focal length | mm | `50mm` |
| `{iso}` | ISO speed | integer | `400` |
| `{aperture}` | Aperture | f/N | `f2-8` |
| `{shutter}` | Shutter speed | 1/N | `1-500` |
| `{width}` | Image width | pixels | `8192` |
| `{height}` | Image height | pixels | `5464` |
| `{gps_lat}` | GPS latitude | decimal | `48-8567` |
| `{gps_lon}` | GPS longitude | decimal | `11-5797` |
| `{codec}` | Video codec | string | `H264` |
| `{resolution}` | Video resolution label | — | `4K` |
| `{fps}` | Frame rate | integer | `30fps` |
| `{seq}` | Sequence counter (per-folder) | `04d` | `0001` |
| `{ext}` | File extension | lowercase | `cr3` |

**Illegal character sanitisation**: `/`, `\`, `:`, `*`, `?`, `"`, `<`, `>`, `|` → `-`  
**Fallback for missing values**: empty string (token omitted from filename) unless configured otherwise in the `[fallbacks]` table in `.forg.toml` or `~/.config/forg/config.toml`.  
**`--on-conflict rename` suffix format**: When auto-suffix is applied, the suffix `_1`, `_2`, … (incrementing integer, no zero-padding) is appended to the filename stem before the extension (e.g., `2024-04-28_EOS-R5_0001.cr3` → `2024-04-28_EOS-R5_0001_1.cr3`). This format is a public contract — changes require a MINOR version bump.  
**`ConflictMode` canonical definition**: The `skip | overwrite | rename` values correspond to the `ConflictMode` enum defined in `data-model.md §4`.
