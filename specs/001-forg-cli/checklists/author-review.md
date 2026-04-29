# Author Self-Review Checklist: File Organizer CLI (`forg`)

**Purpose**: Lightweight author self-review — catch spec gaps before handing off to planning  
**Scope**: Free / open-source v1.0 only (Pro tier excluded)  
**Created**: 2026-04-28  
**Feature**: [spec.md](../spec.md)

---

## Requirement Completeness

- [x] **CHK001** — Does the spec define the *default* filename pattern used when `--pattern` is omitted? *(Addressed in PRD section 6.3: `[default: "{date:YYYY-MM-DD}_{seq:04d}"]`. Could be added as explicit FR for completeness.)*
- [x] **CHK002** — Does the spec state the default *folder* pattern used when `--folder` is omitted? *(Addressed in PRD section 6.3: `[default: "{date:YYYY}/{date:MM}"]`. Could be added as explicit FR for completeness.)*
- [x] **CHK003** — Is the behaviour of `--on-conflict rename` (auto-suffix strategy) defined? What suffix format is appended — e.g., `_001`, `(1)`, `_copy`? *(Addressed in data-model.md: `auto-suffix _1, _2, …`. Should be added to spec FR-008 for completeness.)*
- [x] **CHK004** — Does the spec cover what happens when `forg undo` is run after a `--copy` run (files were copied, not moved)? Should the copies be deleted? *(Addressed in FR-017: undo deletes copied files.)*
- [x] **CHK005** — Is the undo log storage location defined as a requirement (FR) rather than left as an open assumption? *(Addressed in Assumptions: "written to the destination directory". Could be promoted to explicit FR.)*
- [x] **CHK006** — Does the spec define what `forg preset show <NAME>` outputs — fields, format, whether it mirrors `forg info` style? *(Addressed in US3 scenario 6: human-readable format matching forg info style.)*
- [x] **CHK007** — Is the `forg preset import` behaviour defined when a preset with the same name already exists — overwrite silently, error, or prompt? *(Addressed in US3 scenario 7: error with code 4.)*
- [x] **CHK008** — Does FR-018 (project-level `.forg.toml`) specify the full config precedence chain: CLI flags > project `.forg.toml` > global `config.toml` > built-in defaults? *(Addressed in FR-018: full precedence chain specified.)*
- [x] **CHK009** — Are the 21 token names exhaustively listed in the spec (or referenced by name), or does the spec rely entirely on the PRD table? If the PRD is the source of truth, is that dependency stated? *(Addressed: Token Definitions section added to spec.)*

---

## Requirement Clarity

- [x] **CHK010** — FR-007 says "configurable fallback values" — is it clear *how* they are configured (global config file, per-run flag, or both)? *(Addressed: FR-007 specifies `[fallbacks]` table in global `~/.config/forg/config.toml` or project `.forg.toml`.)*
- [x] **CHK011** — FR-003 references "21 tokens defined in the PRD" — are the token names and their exact output formats normative requirements in the spec, or informative references? Specs should be self-contained. *(Addressed: Token Definitions section added to spec.)*
- [x] **CHK012** — FR-009 says the undo log is written "after every successful `forg run`" — does "successful" include partial-success runs (exit code `1`)? The undo log is most needed precisely when some files did move. *(Addressed: FR-009 explicitly states "including partial-success runs that exit with code `1`".)*
- [x] **CHK013** — FR-008 (`--on-conflict`) applies to destination collisions detected *before* the move — is the spec clear that collision detection must happen before any file I/O begins, not mid-stream? *(Addressed in FR-008: BEFORE any file operations begin.)*
- [x] **CHK014** — SC-004 ("complete a basic `forg run` within 5 minutes of installation") — is this scoped to a specific OS/package manager path, or all three distribution channels? *(Addressed in SC-004: all three distribution channels specified.)*
- [x] **CHK015** — Edge case: "What happens when source and destination are the same directory?" — the spec lists this as a question but provides no required behaviour. Should same-source-dest be an error, a no-op, or allowed with collision handling? *(Addressed in FR-024: error with code 4.)*
- [x] **CHK016** — Edge case: "How does the tool handle symbolic links?" — listed as a question with no required behaviour. Should symlinks be followed, skipped, or an error? *(Addressed in FR-025: skip with warning.)*

---

## Requirement Consistency

- [x] **CHK017** — US6 (undo) acceptance scenario 2 says the tool exits with code `2` when no undo log exists, but exit code `2` is defined as "Fatal error — no files processed". Is reusing code `2` for "no undo log" intentional and consistent? *(Addressed: Fixed to use code 4 in US6 scenario 2.)*
- [x] **CHK018** — FR-011 says patterns without a uniqueness-guaranteeing token exit with code `3`. US2 acceptance scenario 2 says the same. Confirm these are identical and not accidentally diverged. *(Confirmed: Both specify exit code 3 for invalid patterns.)*
- [x] **CHK019** — FR-009 writes the undo log "after every successful run"; FR-017 says `forg undo` reverses "the most recent run". If multiple runs are performed, only one log exists — is there a requirement to manage/rotate prior undo logs, or is it explicitly one-log-at-a-time? *(Addressed in FR-009: one-log-at-a-time, new run overwrites existing.)*
- [x] **CHK020** — SC-005 says dry-run output must *exactly* match the live run. FR-006 uses parallel processing. Confirm the spec doesn't implicitly require deterministic ordering of the dry-run diff table (which parallel processing could break). *(Addressed in SC-005: parallel processing must not break deterministic ordering.)*

---

## Data Safety (Risk Area 1)

- [x] **CHK021** — Does the spec require atomic file operations (write-to-temp then rename) so a Ctrl-C or crash mid-batch leaves no half-written destination files? *(Addressed in PRD section 9.3: "Atomicity — file operations write to a temp path first, then rename atomically". Should be in spec.)*
- [x] **CHK022** — Does the spec define the required behaviour on Ctrl-C interruption: stop immediately, log partial state to undo log, or attempt rollback? *(Addressed in FR-022: stop immediately, log partial state, exit with code 1.)*
- [x] **CHK023** — Does the spec require the undo log to be written *before* or *after* the file operations it records? (Write-before guarantees the log is usable even if a crash occurs mid-batch.) *(Addressed in FR-009: written BEFORE any file operations begin.)*
- [x] **CHK024** — Does the spec cover what happens when the destination filesystem runs out of space mid-batch: stop and report, or skip remaining files and summarise? *(Addressed in FR-026: stop immediately, report error, exit with code 1.)*
- [x] **CHK025** — FR-009 requires writing the undo log for moved *and* copied files. Does `forg undo` after a `--copy` run delete the copies, restore originals (which weren't moved), or decline with an informative message? *(Addressed in FR-017: undo deletes copied files.)*

---

## Pattern Engine Correctness (Risk Area 2)

- [x] **CHK026** — Is "uniqueness-guaranteeing component" formally defined? The spec says `{date:*}`, `{time:*}`, or `{seq:*}` qualify — does any date/time sub-format qualify, or only specific ones? *(Addressed: FR-011 and data-model.md define this. Any date/time token qualifies.)*
- [x] **CHK027** — The spec says illegal characters are replaced with `-`. Does it define the full set of illegal characters per OS (Windows has a larger set than POSIX)? Should sanitisation be OS-aware or use the union of all OS illegal characters? *(Addressed in FR-012: union of all OS illegal characters.)*
- [x] **CHK028** — Does the spec define `{seq}` counter scope — per-destination-folder or global across the batch? The Assumptions section defers this; it should be a requirement before planning. *(Addressed in Assumptions and data-model.md: "per-destination-folder reset".)*
- [x] **CHK029** — Does the spec define what happens when `{seq:04d}` overflows (> 9,999 files in the same folder/batch)? Silently expand to 5 digits, error, or truncate? *(Addressed in FR-023: silently expand width.)*
- [x] **CHK030** — Does the spec define the exact output format for tokens like `{aperture}` (`f2.8`) and `{shutter}` (`1_2000s`) so implementors produce consistent filenames across camera brands? *(Addressed in PRD section 7.1. Should be in spec for self-containment.)*

---

## Scripting Contract (Risk Area 3)

- [x] **CHK031** — Does the spec define whether `--output json` suppresses the progress bar automatically, or requires `--quiet` in addition? *(Addressed in FR-013: automatically suppresses progress bar.)*
- [x] **CHK032** — Is it specified that the JSON schema (keys, types, nullable fields) is stable across minor versions — i.e., is it a versioned contract or best-effort? *(Addressed in FR-013: stable across minor versions.)*
- [x] **CHK033** — Does the spec define whether per-file errors in `--output json` mode are written to `stderr`, embedded only in the `files[].error` field, or both? *(Addressed in FR-013: both stderr and files[].error field.)*
- [x] **CHK034** — Does the spec confirm that exit codes are *mutually exclusive* (a run can only exit with one code), and define the precedence rule when multiple error conditions occur simultaneously (e.g., invalid pattern AND source not found)? *(Addressed in FR-014: mutually exclusive with precedence rules.)*
- [x] **CHK035** — Is `-v` / `--verbose` output sent to `stdout` or `stderr`? Mixing verbose text with JSON on stdout would break downstream `jq` parsing. *(Addressed in FR-014: verbose to stderr.)*

---

## Scenario Coverage

- [x] **CHK036** — US4 (video metadata) has only 2 acceptance scenarios. Is there a scenario covering mixed batches (images + videos in the same source directory and run)? *(Addressed: Added scenario 3 to US4.)*
- [x] **CHK037** — No user story or acceptance scenario covers `forg info` with `--output json`. Is the JSON schema for `forg info` defined anywhere in the spec? *(Addressed: Added scenario 6 to US5.)*
- [x] **CHK038** — No scenario covers the config precedence chain (CLI > `.forg.toml` > `config.toml` > defaults). Should there be an explicit acceptance scenario for FR-018? *(Addressed: Added scenario 6 to US1.)*
- [x] **CHK039** — No scenario covers the `--recursive` flag (FR-019). Should there be an acceptance scenario confirming subdirectory files are discovered and processed? *(Addressed: Added scenario 5 to US1.)*
- [x] **CHK040** — No scenario covers a `--copy` run followed by `forg undo`. This is an important safety flow that should have a defined expected outcome. *(Addressed: Added scenario 3 to US6.)*

---

## Performance & Success Criteria Completeness

- [x] **CHK041** — SC-001 and SC-002 specify throughput benchmarks against "a modern 4-core machine" — is the hardware reference (RAM, storage type: SSD vs HDD, OS) defined precisely enough to be reproducible in a benchmark suite? *(Addressed in SC-001: 4-core CPU, 16GB RAM, SSD.)*
- [x] **CHK042** — SC-003 caps peak memory at 50 MB for 1,000 files — does the spec define what counts toward that cap (resident set size, heap only)? Is this measurable with a standard profiling tool on all three target OSes? *(Addressed in SC-003: RSS specified.)*
- [x] **CHK043** — SC-002 lists a separate ≥ 1,500 files/minute target for Apple Silicon M-series — is the specific chip generation (M1, M2, M3) or minimum core count specified? "M-series" is ambiguous for a testable benchmark. *(Addressed in SC-002: M1 or newer.)*
- [x] **CHK044** — SC-004 says "within 5 minutes of installation" — does this include download time, or only the time from binary available on PATH to first successful `forg run` output? The clock start and stop must be defined for this to be measurable. *(Addressed in SC-004: clock starts when binary on PATH, stops at first successful run.)*

---

## Preset System Completeness

- [x] **CHK045** — US3 acceptance scenario 4 covers `forg preset export` (stdout), but there is no scenario for `forg preset import <FILE>` succeeding — does the spec define the expected output and exit code of a successful import? *(Addressed: Added scenario 7 to US3.)*
- [x] **CHK046** — FR-010 lists "saving, listing, showing, applying, exporting, importing, and deleting" — are all eight operations (`save`, `list`, `show`, `apply`, `export`, `import`, `delete`) described in at least one acceptance scenario? `show` and `import` appear to have no scenario. *(GAP: `show` and `import` have no scenarios.)*
- [x] **CHK047** — The preset storage path is defined as `~/.config/forg/presets/<NAME>.toml` (US3 scenario 1). Does the spec address behaviour on platforms where `~/.config` does not follow XDG conventions (e.g., macOS prefers `~/Library/Application Support`)? Is XDG baseline required? *(Addressed in FR-029: XDG-compliant paths for all platforms.)*
- [x] **CHK048** — The spec says a malformed preset TOML is an edge case — but provides no required behaviour. Should the tool skip the preset and warn, or abort with an error code? This gap affects `forg preset list` and `forg run --preset` alike. *(Addressed in data-model.md: "malformed preset logs warning, is excluded from `list`".)*

---

## Distribution & Platform Completeness

- [x] **CHK049** — SC-010 requires the binary to run "without installing any additional runtime dependencies" on macOS, Linux, and Windows — does this requirement extend to `ffmpeg-next` (FR-002), which the Assumptions say "depends on a bundled or statically linked FFmpeg build"? The spec should state whether static FFmpeg linkage is a hard requirement or an option. *(Addressed in FR-021: "Distribution builds...MUST statically link FFmpeg".)*
- [x] **CHK050** — The spec covers three distribution channels implicitly (SC-004 mentions "all three distribution channels"). Are those channels explicitly named and enumerated as a requirement? The distribution targets affect binary size, CI/CD pipelines, and installer tests. *(GAP: Channels not enumerated in spec.)*
- [x] **CHK051** — SC-010 mentions Windows but Assumptions state no `.msi` is needed. Does the spec define the expected installation method on Windows (e.g., `.zip` extract and manual PATH configuration, winget, scoop) so SC-004's 5-minute target is testable on Windows? *(GAP: Windows installation method not defined.)*

---

## `forg info` Command Completeness

- [x] **CHK052** — FR-016 defines `forg info <FILE>` but does not specify the text output format — is there a defined field ordering, label format (e.g., `ISO: 200` vs `iso = 200`), or width/alignment requirement for human-readable output? *(Addressed in PRD section 6.5 with example format. Should be in spec.)*
- [x] **CHK053** — FR-016 says `forg info` supports "text or JSON format" but doesn't name the flag that switches between them. Is it `--output json` (shared with `forg run`) or a different flag? Naming consistency is a spec-level decision. *(Addressed in PRD section 6.5: `--output <FORMAT>`. Should be in spec.)*
- [x] **CHK054** — Does the spec define what `forg info` outputs for a file with no parseable metadata at all (e.g., a `.txt` file)? Should it error, print an empty metadata block, or print a warning? *(GAP: Not defined.)*

---

## Undo System Depth

- [x] **CHK055** — FR-009 says the undo log is written "after every successful `forg run`" and FR-017 says undo reverses "the most recent run" — but the log filename `.forg-undo.json` is singular. Does the spec define what happens to the previous log when a new run overwrites it, or is that intentionally one-log-at-a-time with no history? *(GAP: Not defined.)*
- [x] **CHK056** — US6 acceptance scenario 1 says the undo log is "marked consumed" after `forg undo` — does the spec define what "consumed" means concretely? Is the file deleted, renamed, or a flag written inside it? *(Addressed in data-model.md: `consumed: bool` flag. Should be in spec.)*
- [x] **CHK057** — Does the spec require `forg undo` to verify that the destination files still exist at their post-run paths before attempting to move them back? If a file was manually deleted after the run, should undo skip it, error, or abort the entire undo? *(GAP: Not defined.)*

---

## Conflict Resolution Completeness

- [x] **CHK058** — FR-008 defines three `--on-conflict` modes: `skip`, `overwrite`, `rename`. Does the spec define the default mode explicitly as a functional requirement (FR or acceptance scenario), or only via example? Default behaviour must be normative. *(Addressed: FR-008 states "skip (default)".)*
- [x] **CHK059** — In `rename` mode, FR-008 implies auto-suffix is appended — but does the spec define whether the suffix is applied to the stem only, or could it affect the extension (e.g., `file_001.jpg` vs `file.jpg_001`)? Format of the suffix must be a requirement. *(GAP: Not precisely defined in spec. Data-model shows `_1, _2` but stem vs extension not specified.)*
- [x] **CHK060** — Does the spec define collision detection scope for `--recursive` runs: are collisions checked per-subdirectory in isolation, or globally across the entire destination tree? *(GAP: Not defined.)*
